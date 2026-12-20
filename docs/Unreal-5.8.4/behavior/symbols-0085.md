# Записи 84001–85000

[По модулям](README.md) · [Предыдущий том](symbols-0084.md) · [Следующий том](symbols-0086.md)

<a id="sym-84001"></a>

## FPhysicsControlComponentVisualizer::DrawVisualization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlComponentVisualizer.cpp, строка 7 · function

```
void FPhysicsControlComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 7–16

```
12 Если (const UPhysicsControlComponent* PCC = Cast<const UPhysicsControlComponent>(Component))
14   Вызывает PCC->DebugDraw(PDI)
```

<a id="sym-84002"></a>

## FPhysicsControlComponentVisualizer::DrawVisualization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlComponentVisualizer.h, строка 11 · prototype

```
UE_API void FPhysicsControlComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0085.md#sym-84001)

<a id="sym-84003"></a>

## FPhysicsControlEditorModule::StartupModule

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlEditorModule.cpp, строка 16 · function

```
void FPhysicsControlEditorModule::StartupModule()
```

AST · строки 16–43

```
18 Вызывает FEditorModeRegistry::Get().RegisterMode<FPhysicsControlAssetEditorEditMode>( FPhysicsControlAssetEditorEditMode::ModeName, LOCTEXT("PhysicsControlAssetEditorMode", "PhysicsControlAsset"), FSlateIcon(), false)
23 Если (GUnrealEd)
25   Объявляет — TSharedPtr<FPhysicsControlComponentVisualizer> Visualizer = MakeShared<FPhysicsControlComponentVisualizer>();
26   Вызывает GUnrealEd->RegisterComponentVisualizer(UPhysicsControlComponent::StaticClass()->GetFName(), Visualizer)
29   Вызывает Visualizer->OnRegister()
30   Вызывает VisualizersToUnregisterOnShutdown.Add(UPhysicsControlComponent::StaticClass()->GetFName())
33 Если (!EditorInterface)
35   Записывает в EditorInterface значение new FPhysicsControlOperatorViewer
38 Если (EditorInterface)
40   Вызывает EditorInterface->Startup()
41   Вызывает IModularFeatures::Get().RegisterModularFeature(IPhysicsControlOperatorViewerInterface::GetModularFeatureName(), EditorInterface)
```

<a id="sym-84004"></a>

## FPhysicsControlEditorModule::ShutdownModule

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlEditorModule.cpp, строка 46 · function

```
void FPhysicsControlEditorModule::ShutdownModule()
```

AST · строки 46–65

```
48 Если (EditorInterface)
50   Вызывает EditorInterface->Shutdown()
51   Вызывает IModularFeatures::Get().UnregisterModularFeature(IPhysicsControlOperatorViewerInterface::GetModularFeatureName(), EditorInterface)
52   Операция — delete EditorInterface
53   Записывает в EditorInterface значение nullptr
56 Вызывает FEditorModeRegistry::Get().UnregisterMode(FPhysicsControlAssetEditorEditMode::ModeName)
58 Если (GUnrealEd)
60   Перебор — for (const FName& Name : VisualizersToUnregisterOnShutdown)
62     Вызывает GUnrealEd->UnregisterComponentVisualizer(Name)
```

<a id="sym-84005"></a>

## FSkeletonTreePhysicsControlBodyItem::FSkeletonTreePhysicsControlBodyItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 11 · function

```
FSkeletonTreePhysicsControlBodyItem::FSkeletonTreePhysicsControlBodyItem(USkeletalBodySetup * InBodySetup,int32 InBodySetupIndex,const FName & InBoneName,bool bInHasBodySetup,bool bInHasShapes,class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 11–19

```
12 Инициализирует — : FSkeletonTreePhysicsControlItem(InPhysicsAsset, InSkeletonTree) , BodySetup(InBodySetup) , BodySetupIndex(InBodySetupIndex) , bHasBodySetup(bInHasBodySetup) , bHasShapes(bInHasShapes)
18 Записывает в DisplayName значение InBoneName
```

<a id="sym-84006"></a>

## FSkeletonTreePhysicsControlBodyItem::GetObject

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 21 · function

```
UObject * FSkeletonTreePhysicsControlBodyItem::GetObject() const
```

AST · строки 21–24

```
23 Возвращает BodySetup
```

<a id="sym-84007"></a>

## FSkeletonTreePhysicsControlBodyItem::OnToggleItemDisplayed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 26 · function

```
void FSkeletonTreePhysicsControlBodyItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

AST · строки 26–32

```
28 Если (FPhysicsAssetRenderSettings* RenderSettings = GetRenderSettings())
30   Вызывает RenderSettings->ToggleShowBody(BodySetupIndex)
```

<a id="sym-84008"></a>

## FSkeletonTreePhysicsControlBodyItem::IsItemDisplayed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 34 · function

```
ECheckBoxState FSkeletonTreePhysicsControlBodyItem::IsItemDisplayed() const
```

AST · строки 34–42

```
36 Если (FPhysicsAssetRenderSettings* RenderSettings = GetRenderSettings())
38   Возвращает RenderSettings->IsBodyHidden(BodySetupIndex) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
41 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-84009"></a>

## FSkeletonTreePhysicsControlBodyItem::GetBrush

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 44 · function

```
const FSlateBrush * FSkeletonTreePhysicsControlBodyItem::GetBrush() const
```

AST · строки 44–47

```
46 Возвращает BodySetup->PhysicsType == EPhysicsType::PhysType_Kinematic ? FAppStyle::GetBrush("PhysicsAssetEditor.Tree.KinematicBody") : FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Body")
```

<a id="sym-84010"></a>

## FSkeletonTreePhysicsControlBodyItem::GetTextColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 49 · function

```
FSlateColor FSkeletonTreePhysicsControlBodyItem::GetTextColor() const
```

AST · строки 49–58

```
51 Объявляет — FLinearColor Color(1.0f, 1.0f, 1.0f);
53 Если (FilterResult == ESkeletonTreeFilterResult::ShownDescendant)
55   Записывает в Color значение FLinearColor::Gray * 0.5f
57 Возвращает FSlateColor(Color)
```

<a id="sym-84011"></a>

## FSkeletonTreePhysicsControlBodyItem::GetNameColumnToolTip

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.cpp, строка 60 · function

```
FText FSkeletonTreePhysicsControlBodyItem::GetNameColumnToolTip() const
```

AST · строки 60–63

```
62 Возвращает FText::Format(LOCTEXT("BodyTooltip", "Aggregate physics body for bone '{0}'. Bodies can consist of multiple shapes."), FText::FromName(GetRowItemName()))
```

<a id="sym-84012"></a>

## FSkeletonTreePhysicsControlBodyItem::SKELETON_TREE_ITEM_TYPE

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 12 · prototype

```
FSkeletonTreePhysicsControlBodyItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsControlBodyItem,FSkeletonTreePhysicsControlItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-84013"></a>

## FSkeletonTreePhysicsControlBodyItem::FSkeletonTreePhysicsControlBodyItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 14 · prototype

```
FSkeletonTreePhysicsControlBodyItem::FSkeletonTreePhysicsControlBodyItem(class USkeletalBodySetup * InBodySetup,int32 InBodySetupIndex,const FName & InBoneName,bool bInHasBodySetup,bool bInHasShapes,class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

[Разбор связанной реализации](symbols-0085.md#sym-84005)

<a id="sym-84014"></a>

## FSkeletonTreePhysicsControlBodyItem::GetObject

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 16 · prototype

```
UObject * FSkeletonTreePhysicsControlBodyItem::GetObject() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84006)

<a id="sym-84015"></a>

## FSkeletonTreePhysicsControlBodyItem::GetBodySetupIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 19 · function

```
int32 FSkeletonTreePhysicsControlBodyItem::GetBodySetupIndex() const
```

AST · строки 19–19

```
19 Возвращает BodySetupIndex
```

<a id="sym-84016"></a>

## FSkeletonTreePhysicsControlBodyItem::OnToggleItemDisplayed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 22 · prototype

```
void FSkeletonTreePhysicsControlBodyItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0085.md#sym-84007)

Комментарий исходника

```
UI Callbacks
```

<a id="sym-84017"></a>

## FSkeletonTreePhysicsControlBodyItem::IsItemDisplayed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 23 · prototype

```
ECheckBoxState FSkeletonTreePhysicsControlBodyItem::IsItemDisplayed() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84008)

<a id="sym-84018"></a>

## FSkeletonTreePhysicsControlBodyItem::GetBrush

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 27 · prototype

```
const FSlateBrush * FSkeletonTreePhysicsControlBodyItem::GetBrush() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84009)

Комментарий исходника

```
Gets the icon to display for this body
```

<a id="sym-84019"></a>

## FSkeletonTreePhysicsControlBodyItem::GetTextColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 30 · prototype

```
FSlateColor FSkeletonTreePhysicsControlBodyItem::GetTextColor() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84010)

Комментарий исходника

```
Gets the color to display the item's text
```

<a id="sym-84020"></a>

## FSkeletonTreePhysicsControlBodyItem::GetNameColumnToolTip

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlBodyItem.h, строка 33 · prototype

```
FText FSkeletonTreePhysicsControlBodyItem::GetNameColumnToolTip() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84011)

Комментарий исходника

```
Gets the tool tip to display on hovering over the item's name
```

<a id="sym-84021"></a>

## FSkeletonTreePhysicsControlItem::FSkeletonTreePhysicsControlItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.cpp, строка 12 · function

```
FSkeletonTreePhysicsControlItem::FSkeletonTreePhysicsControlItem(class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 12–15

```
13 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , PhysicsAssetPathNameHash(UPhysicsAssetRenderUtilities::GetPathNameHash(InPhysicsAsset))
15 Пустое тело функции.
```

<a id="sym-84022"></a>

## FSkeletonTreePhysicsControlItem::GenerateWidgetForNameColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.cpp, строка 17 · function

```
void FSkeletonTreePhysicsControlItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 17–39

```
19 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 1.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GetBrush()) ]
28 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(this, &FSkeletonTreePhysicsControlItem::GetTextColor) .Text(FText::FromName(GetRowItemName())) .HighlightText(FilterText) .Font(FAppStyle::GetFontStyle("PhysicsAssetEditor.Tree.Font")) .ToolTipText(GetNameColumnToolTip()) ]
```

<a id="sym-84023"></a>

## FSkeletonTreePhysicsControlItem::GenerateWidgetForDataColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.cpp, строка 42 · function

```
TSharedRef<SWidget> FSkeletonTreePhysicsControlItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 42–66

```
44 Если (DataColumnName == ISkeletonTree::DebugVisualizationOptionsName())
47   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("SkeletonTreePhysicsItemVisibilityCheckBoxToolTip", "Click to toggle visibility of debug draw for this item")) .OnCheckStateChanged(this, &FSkeletonTreePhysicsControlItem::OnToggleItemDisplayed) .IsChecked(this, &FSkeletonTreePhysicsControlItem::IsItemDisplayed) .CheckedHoveredImage(FAppStyle::GetBrush("Level.VisibleIcon16x")) .CheckedImage(FAppStyle::GetBrush("Level.VisibleIcon16x")) .CheckedPressedImage(FAppStyle::GetBrush("Level.VisibleIcon16x")) .UncheckedHoveredImage(FAppStyle::GetBrush("Level.NotVisibleIcon16x")) .UncheckedImage(FAppStyle::GetBrush("Level.NotVisibleIcon16x")) .UncheckedPressedImage(FAppStyle::GetBrush("Level.NotVisibleIcon16x")) ]
65 Возвращает SNullWidget::NullWidget
```

<a id="sym-84024"></a>

## FSkeletonTreePhysicsControlItem::GetRenderSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.cpp, строка 69 · function

```
FPhysicsAssetRenderSettings * FSkeletonTreePhysicsControlItem::GetRenderSettings() const
```

Возвращает результат UPhysicsAssetRenderUtilities::GetSettings с аргументами PhysicsAssetPathNameHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает UPhysicsAssetRenderUtilities::GetSettings(PhysicsAssetPathNameHash)
```

<a id="sym-84025"></a>

## FSkeletonTreePhysicsControlItem::SKELETON_TREE_ITEM_TYPE

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 16 · prototype

```
FSkeletonTreePhysicsControlItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsControlItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-84026"></a>

## FSkeletonTreePhysicsControlItem::FSkeletonTreePhysicsControlItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 18 · prototype

```
FSkeletonTreePhysicsControlItem::FSkeletonTreePhysicsControlItem(class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

[Разбор связанной реализации](symbols-0085.md#sym-84021)

<a id="sym-84027"></a>

## FSkeletonTreePhysicsControlItem::GenerateWidgetForNameColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 21 · prototype

```
void FSkeletonTreePhysicsControlItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0085.md#sym-84022)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-84028"></a>

## FSkeletonTreePhysicsControlItem::GenerateWidgetForDataColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 22 · prototype

```
TSharedRef<SWidget> FSkeletonTreePhysicsControlItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0085.md#sym-84023)

<a id="sym-84029"></a>

## FSkeletonTreePhysicsControlItem::GetRowItemName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 23 · function

```
FName FSkeletonTreePhysicsControlItem::GetRowItemName() const
```

AST · строки 23–23

```
23 Возвращает DisplayName
```

<a id="sym-84030"></a>

## FSkeletonTreePhysicsControlItem::OnToggleItemDisplayed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 26 · prototype

```
void FSkeletonTreePhysicsControlItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84031"></a>

## FSkeletonTreePhysicsControlItem::IsItemDisplayed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 27 · prototype

```
ECheckBoxState FSkeletonTreePhysicsControlItem::IsItemDisplayed() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84032"></a>

## FSkeletonTreePhysicsControlItem::GetBrush

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 31 · prototype

```
const FSlateBrush * FSkeletonTreePhysicsControlItem::GetBrush() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84033"></a>

## FSkeletonTreePhysicsControlItem::GetTextColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 34 · prototype

```
FSlateColor FSkeletonTreePhysicsControlItem::GetTextColor() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84034"></a>

## FSkeletonTreePhysicsControlItem::GetNameColumnToolTip

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 37 · prototype

```
FText FSkeletonTreePhysicsControlItem::GetNameColumnToolTip() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84035"></a>

## FSkeletonTreePhysicsControlItem::GetRenderSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlItem.h, строка 41 · prototype

```
struct:FPhysicsAssetRenderSettings * FSkeletonTreePhysicsControlItem::GetRenderSettings() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84024)

Комментарий исходника

```
Gets the physics asset render settings for this physics item
```

<a id="sym-84036"></a>

## FSkeletonTreePhysicsControlShapeItem::FSkeletonTreePhysicsControlShapeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 13 · function

```
FSkeletonTreePhysicsControlShapeItem::FSkeletonTreePhysicsControlShapeItem(USkeletalBodySetup * InBodySetup,const FName & InBoneName,int32 InBodySetupIndex,EAggCollisionShape::Type InShapeType,int32 InShapeIndex,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 13–46

```
14 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , BodySetup(InBodySetup) , BodySetupIndex(InBodySetupIndex) , ShapeType(InShapeType) , ShapeIndex(InShapeIndex)
20 Выбор ветви — switch (ShapeType)
22   Ветка EAggCollisionShape::Sphere
23     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Sphere")
24     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("SphereLabel", "{0} Sphere {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
25     Выходит из ближайшего цикла или switch — break;
26   Ветка EAggCollisionShape::Box
27     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Box")
28     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("BoxLabel", "{0} Box {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EAggCollisionShape::Sphyl
31     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Sphyl")
32     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("CapsuleLabel", "{0} Capsule {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
33     Выходит из ближайшего цикла или switch — break;
34   Ветка EAggCollisionShape::Convex
35     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Convex")
36     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("ConvexLabel", "{0} Convex {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EAggCollisionShape::TaperedCapsule
39     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.TaperedCapsule")
40     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("TaperedCapsuleLabel", "{0} Tapered Capsule {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
41     Выходит из ближайшего цикла или switch — break;
42   Ветка default
43     Вызывает check(false)
44     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-84037"></a>

## FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForNameColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 48 · function

```
void FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 48–76

```
50 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 1.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(ShapeBrush) ]
59 Объявляет — TSharedRef<SInlineEditableTextBlock> InlineWidget = SNew(SInlineEditableTextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(this, &FSkeletonTreePhysicsControlShapeItem::GetNameAsText) .ToolTipText(this, &FSkeletonTreePhysicsControlShapeItem::GetNameAsText) .HighlightText(FilterText) .Font(FAppStyle::GetFontStyle("PhysicsAssetEditor.Tree.Font")) .OnTextCommitted(this, &FSkeletonTreePhysicsControlShapeItem::HandleTextCommitted) .IsSelected(InIsSelected);
68 Вызывает OnRenameRequested.BindSP(&InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
70 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) [ InlineWidget ]
```

<a id="sym-84038"></a>

## FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForDataColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 78 · function

```
TSharedRef<SWidget> FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 78–81

```
80 Возвращает SNullWidget::NullWidget
```

<a id="sym-84039"></a>

## FSkeletonTreePhysicsControlShapeItem::GetRowItemName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 83 · function

```
FName FSkeletonTreePhysicsControlShapeItem::GetRowItemName() const
```

AST · строки 83–87

```
85 Объявляет — FString NameAsString = GetNameAsString();
86 Возвращает *NameAsString
```

<a id="sym-84040"></a>

## FSkeletonTreePhysicsControlShapeItem::GetObject

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 89 · function

```
UObject * FSkeletonTreePhysicsControlShapeItem::GetObject() const
```

AST · строки 89–92

```
91 Возвращает BodySetup
```

<a id="sym-84041"></a>

## FSkeletonTreePhysicsControlShapeItem::CanRenameItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 94 · function

```
bool FSkeletonTreePhysicsControlShapeItem::CanRenameItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–97

```
96 Возвращает true
```

<a id="sym-84042"></a>

## FSkeletonTreePhysicsControlShapeItem::OnItemDoubleClicked

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 99 · function

```
void FSkeletonTreePhysicsControlShapeItem::OnItemDoubleClicked()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-84043"></a>

## FSkeletonTreePhysicsControlShapeItem::RequestRename

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 104 · function

```
void FSkeletonTreePhysicsControlShapeItem::RequestRename()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-84044"></a>

## FSkeletonTreePhysicsControlShapeItem::GetNameAsString

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 109 · function

```
FString FSkeletonTreePhysicsControlShapeItem::GetNameAsString() const
```

AST · строки 109–153

```
111 Объявляет — FString StringName;
113 Выбор ветви — switch (ShapeType)
115   Ветка EAggCollisionShape::Sphere
116     Если (BodySetup->AggGeom.SphereElems.IsValidIndex(ShapeIndex))
118       Записывает в StringName значение BodySetup->AggGeom.SphereElems[ShapeIndex].GetName().GetPlainNameString()
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EAggCollisionShape::Box
122     Если (BodySetup->AggGeom.BoxElems.IsValidIndex(ShapeIndex))
124       Записывает в StringName значение BodySetup->AggGeom.BoxElems[ShapeIndex].GetName().GetPlainNameString()
126     Выходит из ближайшего цикла или switch — break;
127   Ветка EAggCollisionShape::Sphyl
128     Если (BodySetup->AggGeom.SphylElems.IsValidIndex(ShapeIndex))
130       Записывает в StringName значение BodySetup->AggGeom.SphylElems[ShapeIndex].GetName().GetPlainNameString()
132     Выходит из ближайшего цикла или switch — break;
133   Ветка EAggCollisionShape::Convex
134     Если (BodySetup->AggGeom.ConvexElems.IsValidIndex(ShapeIndex))
136       Записывает в StringName значение BodySetup->AggGeom.ConvexElems[ShapeIndex].GetName().GetPlainNameString()
138     Выходит из ближайшего цикла или switch — break;
139   Ветка EAggCollisionShape::TaperedCapsule
140     Если (BodySetup->AggGeom.TaperedCapsuleElems.IsValidIndex(ShapeIndex))
142       Записывает в StringName значение BodySetup->AggGeom.TaperedCapsuleElems[ShapeIndex].GetName().GetPlainNameString()
144     Выходит из ближайшего цикла или switch — break;
147 Если (StringName.IsEmpty())
149   Записывает в StringName значение DefaultLabel.ToString()
152 Возвращает StringName
```

<a id="sym-84045"></a>

## FSkeletonTreePhysicsControlShapeItem::GetNameAsText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 155 · function

```
FText FSkeletonTreePhysicsControlShapeItem::GetNameAsText() const
```

AST · строки 155–158

```
157 Возвращает FText::FromString(GetNameAsString())
```

<a id="sym-84046"></a>

## FSkeletonTreePhysicsControlShapeItem::HandleTextCommitted

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.cpp, строка 160 · function

```
void FSkeletonTreePhysicsControlShapeItem::HandleTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 160–205

```
162 Если (!InText.IsEmpty())
164   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameShapeTransaction", "Rename Shape"));
166   Вызывает BodySetup->Modify()
168   Выбор ветви — switch (ShapeType)
170     Ветка EAggCollisionShape::Sphere
171       Если (BodySetup->AggGeom.SphereElems.IsValidIndex(ShapeIndex))
173         Вызывает BodySetup->AggGeom.SphereElems[ShapeIndex].SetName(*InText.ToString())
175       Выходит из ближайшего цикла или switch — break;
176     Ветка EAggCollisionShape::Box
177       Если (BodySetup->AggGeom.BoxElems.IsValidIndex(ShapeIndex))
179         Вызывает BodySetup->AggGeom.BoxElems[ShapeIndex].SetName(*InText.ToString())
181       Выходит из ближайшего цикла или switch — break;
182     Ветка EAggCollisionShape::Sphyl
183       Если (BodySetup->AggGeom.SphylElems.IsValidIndex(ShapeIndex))
185         Вызывает BodySetup->AggGeom.SphylElems[ShapeIndex].SetName(*InText.ToString())
187       Выходит из ближайшего цикла или switch — break;
188     Ветка EAggCollisionShape::Convex
189       Если (BodySetup->AggGeom.ConvexElems.IsValidIndex(ShapeIndex))
191         Вызывает BodySetup->AggGeom.ConvexElems[ShapeIndex].SetName(*InText.ToString())
193       Выходит из ближайшего цикла или switch — break;
194     Ветка EAggCollisionShape::TaperedCapsule
195       Если (BodySetup->AggGeom.TaperedCapsuleElems.IsValidIndex(ShapeIndex))
197         Вызывает BodySetup->AggGeom.TaperedCapsuleElems[ShapeIndex].SetName(*InText.ToString())
199       Выходит из ближайшего цикла или switch — break;
200     Ветка default
201       Вызывает check(false)
202       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-84047"></a>

## FSkeletonTreePhysicsControlShapeItem::SKELETON_TREE_ITEM_TYPE

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 19 · prototype

```
FSkeletonTreePhysicsControlShapeItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsControlShapeItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-84048"></a>

## FSkeletonTreePhysicsControlShapeItem::FSkeletonTreePhysicsControlShapeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 21 · prototype

```
FSkeletonTreePhysicsControlShapeItem::FSkeletonTreePhysicsControlShapeItem(USkeletalBodySetup * InBodySetup,const FName & InBoneName,int32 InBodySetupIndex,EAggCollisionShape::Type InShapeType,int32 InShapeIndex,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

[Разбор связанной реализации](symbols-0085.md#sym-84036)

<a id="sym-84049"></a>

## FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForNameColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 24 · prototype

```
void FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0085.md#sym-84037)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-84050"></a>

## FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForDataColumn

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 25 · prototype

```
TSharedRef<SWidget> FSkeletonTreePhysicsControlShapeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0085.md#sym-84038)

<a id="sym-84051"></a>

## FSkeletonTreePhysicsControlShapeItem::GetRowItemName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 26 · prototype

```
FName FSkeletonTreePhysicsControlShapeItem::GetRowItemName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84039)

<a id="sym-84052"></a>

## FSkeletonTreePhysicsControlShapeItem::GetObject

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 27 · prototype

```
UObject * FSkeletonTreePhysicsControlShapeItem::GetObject() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84040)

<a id="sym-84053"></a>

## FSkeletonTreePhysicsControlShapeItem::CanRenameItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 28 · prototype

```
bool FSkeletonTreePhysicsControlShapeItem::CanRenameItem() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84041)

<a id="sym-84054"></a>

## FSkeletonTreePhysicsControlShapeItem::RequestRename

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 29 · prototype

```
void FSkeletonTreePhysicsControlShapeItem::RequestRename()
```

[Разбор связанной реализации](symbols-0085.md#sym-84043)

<a id="sym-84055"></a>

## FSkeletonTreePhysicsControlShapeItem::OnItemDoubleClicked

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 30 · prototype

```
void FSkeletonTreePhysicsControlShapeItem::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-0085.md#sym-84042)

<a id="sym-84056"></a>

## FSkeletonTreePhysicsControlShapeItem::GetBodySetupIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 33 · function

```
int32 FSkeletonTreePhysicsControlShapeItem::GetBodySetupIndex() const
```

AST · строки 33–33

```
33 Возвращает BodySetupIndex
```

<a id="sym-84057"></a>

## FSkeletonTreePhysicsControlShapeItem::GetShapeType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 36 · function

```
EAggCollisionShape::Type FSkeletonTreePhysicsControlShapeItem::GetShapeType() const
```

AST · строки 36–36

```
36 Возвращает ShapeType
```

<a id="sym-84058"></a>

## FSkeletonTreePhysicsControlShapeItem::GetShapeIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 39 · function

```
int32 FSkeletonTreePhysicsControlShapeItem::GetShapeIndex() const
```

AST · строки 39–39

```
39 Возвращает ShapeIndex
```

<a id="sym-84059"></a>

## FSkeletonTreePhysicsControlShapeItem::GetNameAsText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 43 · prototype

```
FText FSkeletonTreePhysicsControlShapeItem::GetNameAsText() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84045)

Комментарий исходника

```
Get the text to display for this item
```

<a id="sym-84060"></a>

## FSkeletonTreePhysicsControlShapeItem::GetNameAsString

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 46 · prototype

```
FString FSkeletonTreePhysicsControlShapeItem::GetNameAsString() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84044)

Комментарий исходника

```
Get the text to display for this item
```

<a id="sym-84061"></a>

## FSkeletonTreePhysicsControlShapeItem::HandleTextCommitted

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 49 · prototype

```
void FSkeletonTreePhysicsControlShapeItem::HandleTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0085.md#sym-84046)

Комментарий исходника

```
Handle the shape being renamed
```

<a id="sym-84062"></a>

## FSkeletonTreePhysicsControlShapeItem::DECLARE_DELEGATE

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/SkeletonTreePhysicsControlShapeItem.h, строка 53 · prototype

```
FSkeletonTreePhysicsControlShapeItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-84063"></a>

## OperatorTreeItem::~OperatorTreeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 26 · prototype

```
OperatorTreeItem::~OperatorTreeItem()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84064"></a>

## OperatorTreeItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 38 · prototype

```
FText OperatorTreeItem::Name() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84065"></a>

## OperatorTreeItem::Description

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 39 · function

```
FText OperatorTreeItem::Description() const
```

Возвращает результат Name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Name()
```

<a id="sym-84066"></a>

## OperatorTreeItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 41 · prototype

```
TSharedRef<ITableRow> OperatorTreeItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84067"></a>

## OperatorTreeItem::OnDoubleClick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 42 · prototype

```
FReply OperatorTreeItem::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0084.md#sym-83608)

<a id="sym-84068"></a>

## OperatorTreeItem::MatchesFilterText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 43 · function

```
bool OperatorTreeItem::MatchesFilterText(const TArray<TArray<FString>> & FilterStructuredCriteria) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-84069"></a>

## OperatorTreeItem::HasTag

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 44 · function

```
bool OperatorTreeItem::HasTag(const FName Tag) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-84070"></a>

## OperatorTreeItem::IsExpandable

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 45 · function

```
bool OperatorTreeItem::IsExpandable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-84071"></a>

## OperatorTreeItem::IsExpanded

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 46 · function

```
bool OperatorTreeItem::IsExpanded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-84072"></a>

## OperatorTreeItem::AddChild

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 48 · function

```
void OperatorTreeItem::AddChild(OperatorTreeItemPtr ItemPtr)
```

Передаёт управление Children.Add с аргументами ItemPtr. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает Children.Add(ItemPtr)
```

<a id="sym-84073"></a>

## OperatorTreeItem::HasChildren

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 49 · function

```
bool OperatorTreeItem::HasChildren() const
```

AST · строки 49–49

```
49 Возвращает !Children.IsEmpty()
```

<a id="sym-84074"></a>

## OperatorTreeItem::GetType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 51 · function

```
OperatorTreeItemType OperatorTreeItem::GetType() const
```

Эта реализация явно возвращает None.

AST · строки 51–51

```
51 Возвращает None
```

<a id="sym-84075"></a>

## OperatorTreeItem::HasType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 52 · function

```
bool OperatorTreeItem::HasType(const OperatorTreeItemType InType) const
```

AST · строки 52–52

```
52 Возвращает InType == GetType()
```

<a id="sym-84076"></a>

## OperatorTreeControlItem::OperatorTreeControlItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 70 · function

```
OperatorTreeControlItem::OperatorTreeControlItem()
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-84077"></a>

## OperatorTreeControlItem::OperatorTreeControlItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 73 · prototype

```
OperatorTreeControlItem::OperatorTreeControlItem(const OperatorTreeControlItem &)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84078"></a>

## OperatorTreeControlItem::OperatorTreeControlItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 75 · function

```
OperatorTreeControlItem::OperatorTreeControlItem(const OperatorNameAndTags & InOperatorNameAndTags)
```

AST · строки 75–77

```
76 Инициализирует — : NameAndTags(InOperatorNameAndTags)
77 Пустое тело функции.
```

<a id="sym-84079"></a>

## OperatorTreeControlItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 79 · prototype

```
FText OperatorTreeControlItem::Name() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83609)

<a id="sym-84080"></a>

## OperatorTreeControlItem::Description

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 80 · prototype

```
FText OperatorTreeControlItem::Description() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83610)

<a id="sym-84081"></a>

## OperatorTreeControlItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 82 · prototype

```
TSharedRef<ITableRow> OperatorTreeControlItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83612)

<a id="sym-84082"></a>

## OperatorTreeControlItem::MatchesFilterText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 83 · prototype

```
bool OperatorTreeControlItem::MatchesFilterText(const TArray<TArray<FString>> & FilterStructuredCriteria) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83613)

<a id="sym-84083"></a>

## OperatorTreeControlItem::HasTag

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 84 · prototype

```
bool OperatorTreeControlItem::HasTag(const FName Tag) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83614)

<a id="sym-84084"></a>

## OperatorTreeControlItem::OperatorTypeName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 85 · prototype

```
FName OperatorTreeControlItem::OperatorTypeName() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83611)

<a id="sym-84085"></a>

## OperatorTreeControlItem::GetType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 87 · function

```
OperatorTreeItemType OperatorTreeControlItem::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает StaticType()
```

<a id="sym-84086"></a>

## OperatorTreeControlItem::StaticType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 88 · function

```
OperatorTreeItemType OperatorTreeControlItem::StaticType()
```

AST · строки 88–88

```
88 Возвращает OperatorTreeItem::ControlType
```

<a id="sym-84087"></a>

## operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 97 · function

```
bool operator ==(const OperatorTreeControlItem & Lhs,const OperatorTreeControlItem & Rhs)
```

AST · строки 97–100

```
99 Возвращает (Lhs.Name().ToString() == Rhs.Name().ToString()) && (Lhs.HasTag(FName("Modifier")) == Rhs.HasTag(FName("Modifier")))
```

<a id="sym-84088"></a>

## OperatorTreeNodeItem::OperatorTreeNodeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 108 · function

```
OperatorTreeNodeItem::OperatorTreeNodeItem()
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-84089"></a>

## OperatorTreeNodeItem::OperatorTreeNodeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 111 · prototype

```
OperatorTreeNodeItem::OperatorTreeNodeItem(const OperatorTreeNodeItem &)
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84090"></a>

## OperatorTreeNodeItem::OperatorTreeNodeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 113 · prototype

```
OperatorTreeNodeItem::OperatorTreeNodeItem(const UEdGraphNode * InNode,const FName & InName,const FString & InBlueprintName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83615)

<a id="sym-84091"></a>

## OperatorTreeNodeItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 115 · prototype

```
FText OperatorTreeNodeItem::Name() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83616)

<a id="sym-84092"></a>

## OperatorTreeNodeItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 117 · prototype

```
TSharedRef<ITableRow> OperatorTreeNodeItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83617)

<a id="sym-84093"></a>

## OperatorTreeNodeItem::OnDoubleClick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 118 · prototype

```
FReply OperatorTreeNodeItem::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0084.md#sym-83621)

<a id="sym-84094"></a>

## OperatorTreeNodeItem::GetType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 120 · function

```
OperatorTreeItemType OperatorTreeNodeItem::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает StaticType()
```

<a id="sym-84095"></a>

## OperatorTreeNodeItem::StaticType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 121 · function

```
OperatorTreeItemType OperatorTreeNodeItem::StaticType()
```

AST · строки 121–121

```
121 Возвращает OperatorTreeItem::NodeType
```

<a id="sym-84096"></a>

## OperatorTreeNodeItem::GraphNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 123 · function

```
const UEdGraphNode * OperatorTreeNodeItem::GraphNode() const
```

AST · строки 123–123

```
123 Возвращает Node
```

<a id="sym-84097"></a>

## OperatorTreeNodeItem::IsSelectedInGraph

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 124 · prototype

```
bool OperatorTreeNodeItem::IsSelectedInGraph() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83619)

<a id="sym-84098"></a>

## OperatorTreeNodeItem::ColorAndOpacity

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 125 · prototype

```
FSlateColor OperatorTreeNodeItem::ColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83620)

<a id="sym-84099"></a>

## operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 135 · prototype

```
bool operator ==(const OperatorTreeNodeItem & Lhs,const OperatorTreeNodeItem & Rhs)
```

[Разбор связанной реализации](symbols-0084.md#sym-83622)

<a id="sym-84100"></a>

## OperatorTreeMessageItem::OperatorTreeMessageItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 150 · prototype

```
OperatorTreeMessageItem::OperatorTreeMessageItem()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84101"></a>

## OperatorTreeMessageItem::OperatorTreeMessageItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 151 · prototype

```
OperatorTreeMessageItem::OperatorTreeMessageItem(const OperatorTreeMessageItem &)
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84102"></a>

## OperatorTreeMessageItem::OperatorTreeMessageItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 152 · prototype

```
OperatorTreeMessageItem::OperatorTreeMessageItem(const UEdGraphNode * InNode,const MessageType InType,const FText & InText)
```

[Разбор связанной реализации](symbols-0084.md#sym-83623)

<a id="sym-84103"></a>

## OperatorTreeMessageItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 154 · prototype

```
FText OperatorTreeMessageItem::Name() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83624)

<a id="sym-84104"></a>

## OperatorTreeMessageItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 156 · prototype

```
TSharedRef<ITableRow> OperatorTreeMessageItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83625)

<a id="sym-84105"></a>

## OperatorTreeMessageItem::GetType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 158 · function

```
OperatorTreeItemType OperatorTreeMessageItem::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает StaticType()
```

<a id="sym-84106"></a>

## OperatorTreeMessageItem::StaticType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 159 · function

```
OperatorTreeItemType OperatorTreeMessageItem::StaticType()
```

AST · строки 159–159

```
159 Возвращает OperatorTreeItem::MessageType
```

<a id="sym-84107"></a>

## OperatorTreeMessageItem::GraphNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 161 · function

```
const UEdGraphNode * OperatorTreeMessageItem::GraphNode() const
```

AST · строки 161–161

```
161 Возвращает Node
```

<a id="sym-84108"></a>

## operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 171 · function

```
bool operator ==(const OperatorTreeMessageItem & Lhs,const OperatorTreeMessageItem & Rhs)
```

AST · строки 171–174

```
173 Возвращает Lhs.Name().ToString() == Rhs.Name().ToString()
```

<a id="sym-84109"></a>

## StaticCastOperatorItemPtr

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 176 · function

```
TSharedPtr<DerivedType> StaticCastOperatorItemPtr(const TSharedPtr<OperatorTreeItem> InItem)
```

AST · строки 176–184

```
178 Если (InItem->GetType() == DerivedType::StaticType())
180   Возвращает StaticCastSharedPtr<DerivedType>(InItem)
183 Возвращает TSharedPtr<DerivedType>()
```

<a id="sym-84110"></a>

## IsEqual

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 186 · prototype

```
bool IsEqual(const TSharedPtr<OperatorTreeItem> Lhs,const TSharedPtr<OperatorTreeItem> Rhs)
```

[Разбор связанной реализации](symbols-0084.md#sym-83627)

<a id="sym-84111"></a>

## MatchSearchText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorTreeElements.h, строка 189 · prototype

```
bool MatchSearchText(const FString & TextToSearch,const TArray<TArray<FString>> & StructuredSearchCriteria)
```

[Разбор связанной реализации](symbols-0084.md#sym-83607)

Комментарий исходника

```
Returns true if the TextToSearch string matches the search criteria. Used to identify operator or set names that match user specified search strings in the editor.
```

<a id="sym-84112"></a>

## FPhysicsControlOperatorViewer::~FPhysicsControlOperatorViewer

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 17 · prototype

```
FPhysicsControlOperatorViewer::~FPhysicsControlOperatorViewer()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84113"></a>

## FPhysicsControlOperatorViewer::OpenOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 19 · prototype

```
void FPhysicsControlOperatorViewer::OpenOperatorNamesTab()
```

[Разбор связанной реализации](symbols-0084.md#sym-83630)

<a id="sym-84114"></a>

## FPhysicsControlOperatorViewer::CloseOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 20 · prototype

```
void FPhysicsControlOperatorViewer::CloseOperatorNamesTab()
```

[Разбор связанной реализации](symbols-0084.md#sym-83631)

<a id="sym-84115"></a>

## FPhysicsControlOperatorViewer::ToggleOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 21 · prototype

```
void FPhysicsControlOperatorViewer::ToggleOperatorNamesTab()
```

[Разбор связанной реализации](symbols-0084.md#sym-83632)

<a id="sym-84116"></a>

## FPhysicsControlOperatorViewer::IsOperatorNamesTabOpen

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 22 · prototype

```
bool FPhysicsControlOperatorViewer::IsOperatorNamesTabOpen()
```

[Разбор связанной реализации](symbols-0084.md#sym-83633)

<a id="sym-84117"></a>

## FPhysicsControlOperatorViewer::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 23 · prototype

```
void FPhysicsControlOperatorViewer::RequestRefresh()
```

[Разбор связанной реализации](symbols-0084.md#sym-83634)

<a id="sym-84118"></a>

## FPhysicsControlOperatorViewer::Startup

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 25 · prototype

```
void FPhysicsControlOperatorViewer::Startup()
```

[Разбор связанной реализации](symbols-0084.md#sym-83628)

<a id="sym-84119"></a>

## FPhysicsControlOperatorViewer::Shutdown

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 26 · prototype

```
void FPhysicsControlOperatorViewer::Shutdown()
```

[Разбор связанной реализации](symbols-0084.md#sym-83629)

<a id="sym-84120"></a>

## FPhysicsControlOperatorViewer::OnTabClosed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 28 · prototype

```
void FPhysicsControlOperatorViewer::OnTabClosed(TSharedRef<SDockTab> DockTab)
```

[Разбор связанной реализации](symbols-0084.md#sym-83637)

<a id="sym-84121"></a>

## FPhysicsControlOperatorViewer::OnCreateTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/OperatorViewer.h, строка 31 · prototype

```
TSharedRef<SDockTab> FPhysicsControlOperatorViewer::OnCreateTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0084.md#sym-83635)

<a id="sym-84122"></a>

## SOperatorTreeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 34 · function

```
SOperatorTreeWidget::SLATE_BEGIN_ARGS(SOperatorTreeWidget)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-84123"></a>

## SOperatorTreeWidget::SLATE_END_ARGS

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 35 · prototype

```
SOperatorTreeWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-84124"></a>

## SOperatorTreeWidget::Tick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 40 · prototype

```
void SOperatorTreeWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83643)

<a id="sym-84125"></a>

## SOperatorTreeWidget::GenerateItemRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 42 · prototype

```
TSharedRef<ITableRow> SOperatorTreeWidget::GenerateItemRow(ItemType InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0084.md#sym-83646)

<a id="sym-84126"></a>

## SOperatorTreeWidget::OnItemGetChildren

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 43 · prototype

```
void SOperatorTreeWidget::OnItemGetChildren(ItemType InItem,TArray<ItemType> & OutChildren)
```

[Разбор связанной реализации](symbols-0084.md#sym-83656)

<a id="sym-84127"></a>

## SOperatorTreeWidget::OnFilterBarFilterChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 44 · prototype

```
void SOperatorTreeWidget::OnFilterBarFilterChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83651)

<a id="sym-84128"></a>

## SOperatorTreeWidget::OnFilterTextChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 45 · prototype

```
void SOperatorTreeWidget::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0084.md#sym-83652)

<a id="sym-84129"></a>

## SOperatorTreeWidget::MatchesSearchAndFilter

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 47 · prototype

```
bool SOperatorTreeWidget::MatchesSearchAndFilter(const ItemType InItem) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83661)

<a id="sym-84130"></a>

## SOperatorTreeWidget::HasTag

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 49 · prototype

```
bool SOperatorTreeWidget::HasTag(const ItemType Item,const FName Tag)
```

[Разбор связанной реализации](symbols-0084.md#sym-83660)

<a id="sym-84131"></a>

## SOperatorTreeWidget::OnKeyDown

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 51 · prototype

```
FReply SOperatorTreeWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0084.md#sym-83649)

<a id="sym-84132"></a>

## SOperatorTreeWidget::OnItemDoubleClicked

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 53 · prototype

```
void SOperatorTreeWidget::OnItemDoubleClicked(ItemType InItem)
```

[Разбор связанной реализации](symbols-0084.md#sym-83650)

<a id="sym-84133"></a>

## SOperatorTreeWidget::CreateContextMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 54 · prototype

```
TSharedPtr<SWidget> SOperatorTreeWidget::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0084.md#sym-83645)

<a id="sym-84134"></a>

## SOperatorTreeWidget::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 56 · prototype

```
void SOperatorTreeWidget::RequestRefresh()
```

[Разбор связанной реализации](symbols-0084.md#sym-83653)

<a id="sym-84135"></a>

## SOperatorTreeWidget::CopySelectedItemsNamesToClipboard

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 58 · prototype

```
void SOperatorTreeWidget::CopySelectedItemsNamesToClipboard() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83647)

<a id="sym-84136"></a>

## SOperatorTreeWidget::CopySelectedItemsDescriptionsToClipboard

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 59 · prototype

```
void SOperatorTreeWidget::CopySelectedItemsDescriptionsToClipboard() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83648)

<a id="sym-84137"></a>

## SOperatorTreeWidget::Construct_Internal

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 63 · prototype

```
void SOperatorTreeWidget::Construct_Internal()
```

[Разбор связанной реализации](symbols-0084.md#sym-83644)

<a id="sym-84138"></a>

## SOperatorTreeWidget::CreateCustomFilters

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 64 · prototype

```
void SOperatorTreeWidget::CreateCustomFilters()
```

[Разбор связанной реализации](symbols-0084.md#sym-83657)

<a id="sym-84139"></a>

## SOperatorTreeWidget::Refresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorTreeWidget.h, строка 65 · prototype

```
void SOperatorTreeWidget::Refresh()
```

[Разбор связанной реализации](symbols-0084.md#sym-83654)

<a id="sym-84140"></a>

## SOperatorViewerTabWidget::SLATE_BEGIN_ARGS

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorViewerTabWidget.h, строка 16 · function

```
SOperatorViewerTabWidget::SLATE_BEGIN_ARGS(SOperatorViewerTabWidget)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-84141"></a>

## SOperatorViewerTabWidget::Construct

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorViewerTabWidget.h, строка 22 · prototype

```
void SOperatorViewerTabWidget::Construct(const FArguments & InArgs,int32 InTabIndex)
```

[Разбор связанной реализации](symbols-0084.md#sym-83662)

<a id="sym-84142"></a>

## SOperatorViewerTabWidget::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/OperatorViewer/SOperatorViewerTabWidget.h, строка 23 · prototype

```
void SOperatorViewerTabWidget::RequestRefresh()
```

[Разбор связанной реализации](symbols-0084.md#sym-83663)

<a id="sym-84143"></a>

## FPhysicsControlAssetApplicationMode::FPhysicsControlAssetApplicationMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetApplicationMode.h, строка 26 · prototype

```
UE_API FPhysicsControlAssetApplicationMode::FPhysicsControlAssetApplicationMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedPtr<ISkeletonTree> SkeletonTree,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-0084.md#sym-83664)

<a id="sym-84144"></a>

## FPhysicsControlAssetApplicationMode::RegisterTabFactories

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetApplicationMode.h, строка 32 · prototype

```
UE_API void FPhysicsControlAssetApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0084.md#sym-83665)

Комментарий исходника

```
FApplicationMode overrides.
```

<a id="sym-84145"></a>

## FPhysicsControlAssetEditor::InitAssetEditor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 49 · prototype

```
UE_API void FPhysicsControlAssetEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPhysicsControlAsset * InPhysicsControlAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83667)

Комментарий исходника

```
Initialize the asset editor. This will register the application mode, init the preview scene, etc.
```

<a id="sym-84146"></a>

## FPhysicsControlAssetEditor::GetEditorData

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 55 · prototype

```
UE_API TSharedPtr<FPhysicsControlAssetEditorData> FPhysicsControlAssetEditor::GetEditorData() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83668)

Комментарий исходника

```
Shared data accessor
```

<a id="sym-84147"></a>

## FPhysicsControlAssetEditor::RegisterTabSpawners

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 58 · prototype

```
UE_API void FPhysicsControlAssetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0084.md#sym-83721)

Комментарий исходника

```
FAssetEditorToolkit overrides.
```

<a id="sym-84148"></a>

## FPhysicsControlAssetEditor::UnregisterTabSpawners

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 59 · prototype

```
UE_API void FPhysicsControlAssetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0084.md#sym-83722)

<a id="sym-84149"></a>

## FPhysicsControlAssetEditor::GetToolkitFName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 60 · prototype

```
UE_API FName FPhysicsControlAssetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83723)

<a id="sym-84150"></a>

## FPhysicsControlAssetEditor::GetBaseToolkitName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 61 · prototype

```
UE_API FText FPhysicsControlAssetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83724)

<a id="sym-84151"></a>

## FPhysicsControlAssetEditor::GetToolkitName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 62 · prototype

```
UE_API FText FPhysicsControlAssetEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83725)

<a id="sym-84152"></a>

## FPhysicsControlAssetEditor::GetWorldCentricTabColorScale

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 63 · prototype

```
UE_API FLinearColor FPhysicsControlAssetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83726)

<a id="sym-84153"></a>

## FPhysicsControlAssetEditor::GetWorldCentricTabPrefix

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 64 · prototype

```
UE_API FString FPhysicsControlAssetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83727)

<a id="sym-84154"></a>

## FPhysicsControlAssetEditor::InitToolMenuContext

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 65 · prototype

```
UE_API void FPhysicsControlAssetEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0084.md#sym-83670)

<a id="sym-84155"></a>

## FPhysicsControlAssetEditor::GetReferencerName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 69 · function

```
FString FPhysicsControlAssetEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPhysicsControlAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает TEXT("FPhysicsControlAssetEditor")
```

<a id="sym-84156"></a>

## FPhysicsControlAssetEditor::AddReferencedObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 70 · prototype

```
UE_API void FPhysicsControlAssetEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0084.md#sym-83728)

<a id="sym-84157"></a>

## FPhysicsControlAssetEditor::Tick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 74 · prototype

```
UE_API void FPhysicsControlAssetEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83729)

Комментарий исходника

```
FTickableEditorObject overrides.
```

<a id="sym-84158"></a>

## FPhysicsControlAssetEditor::GetTickableTickType

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 75 · function

```
ETickableTickType FPhysicsControlAssetEditor::GetTickableTickType() const
```

AST · строки 75–75

```
75 Возвращает ETickableTickType::Always
```

<a id="sym-84159"></a>

## FPhysicsControlAssetEditor::GetStatId

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 76 · prototype

```
UE_API TStatId FPhysicsControlAssetEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83730)

<a id="sym-84160"></a>

## FPhysicsControlAssetEditor::GetPersonaToolkit

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 80 · prototype

```
UE_API TSharedRef<IPersonaToolkit> FPhysicsControlAssetEditor::GetPersonaToolkit() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83731)

Комментарий исходника

```
IHasPersonaToolkit overrides.
```

<a id="sym-84161"></a>

## FPhysicsControlAssetEditor::GetPersonaToolkitPointer

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 83 · function

```
IPersonaToolkit * FPhysicsControlAssetEditor::GetPersonaToolkitPointer() const
```

Возвращает результат PersonaToolkit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает PersonaToolkit.Get()
```

<a id="sym-84162"></a>

## FPhysicsControlAssetEditor::RefreshHierarchyTree

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 86 · prototype

```
UE_API void FPhysicsControlAssetEditor::RefreshHierarchyTree()
```

[Разбор связанной реализации](symbols-0084.md#sym-83737)

Комментарий исходника

```
Repopulates the hierarchy tree view
```

<a id="sym-84163"></a>

## FPhysicsControlAssetEditor::RefreshPreviewViewport

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 89 · prototype

```
UE_API void FPhysicsControlAssetEditor::RefreshPreviewViewport()
```

[Разбор связанной реализации](symbols-0084.md#sym-83738)

Комментарий исходника

```
Refreshes the preview viewport
```

<a id="sym-84164"></a>

## FPhysicsControlAssetEditor::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 92 · prototype

```
UE_API void FPhysicsControlAssetEditor::InvokeControlProfile(FName ProfileName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83739)

Комментарий исходника

```
Invokes the control profile with the name, assuming simulation is running
```

<a id="sym-84165"></a>

## FPhysicsControlAssetEditor::ReinvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 95 · prototype

```
UE_API void FPhysicsControlAssetEditor::ReinvokeControlProfile()
```

[Разбор связанной реализации](symbols-0084.md#sym-83740)

Комментарий исходника

```
Invokes the most recently invoked control profile
```

<a id="sym-84166"></a>

## FPhysicsControlAssetEditor::RecreateControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 98 · prototype

```
UE_API void FPhysicsControlAssetEditor::RecreateControlsAndModifiers()
```

[Разбор связанной реализации](symbols-0084.md#sym-83697)

Комментарий исходника

```
Destroys all existing controls modifiers and then recreates them from the control asset
```

<a id="sym-84167"></a>

## FPhysicsControlAssetEditor::GetSimulationToolTip

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 101 · prototype

```
UE_API FText FPhysicsControlAssetEditor::GetSimulationToolTip() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83671)

<a id="sym-84168"></a>

## FPhysicsControlAssetEditor::GetSimulationIcon

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 102 · prototype

```
UE_API FSlateIcon FPhysicsControlAssetEditor::GetSimulationIcon() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83672)

<a id="sym-84169"></a>

## FPhysicsControlAssetEditor::HandlePreviewSceneCreated

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 105 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0084.md#sym-83732)

Комментарий исходника

```
Preview scene setup.
```

<a id="sym-84170"></a>

## FPhysicsControlAssetEditor::HandleViewportCreated

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 106 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

[Разбор связанной реализации](symbols-0084.md#sym-83733)

<a id="sym-84171"></a>

## FPhysicsControlAssetEditor::HandleDetailsCreated

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 107 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-0084.md#sym-83735)

<a id="sym-84172"></a>

## FPhysicsControlAssetEditor::HandleSelectionChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 108 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0084.md#sym-83715)

<a id="sym-84173"></a>

## FPhysicsControlAssetEditor::HandleGetFilterLabel

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 109 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandleGetFilterLabel(TArray<FText> & InOutItems) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83718)

<a id="sym-84174"></a>

## FPhysicsControlAssetEditor::HandleExtendFilterMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 110 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandleExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83719)

<a id="sym-84175"></a>

## FPhysicsControlAssetEditor::HandleExtendContextMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 111 · prototype

```
UE_API void FPhysicsControlAssetEditor::HandleExtendContextMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83720)

<a id="sym-84176"></a>

## FPhysicsControlAssetEditor::OnFinishedChangingDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 112 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnFinishedChangingDetails(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0084.md#sym-83736)

<a id="sym-84177"></a>

## FPhysicsControlAssetEditor::ShowEmptyDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 113 · prototype

```
UE_API void FPhysicsControlAssetEditor::ShowEmptyDetails() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83734)

<a id="sym-84178"></a>

## FPhysicsControlAssetEditor::ExtendMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 115 · prototype

```
UE_API void FPhysicsControlAssetEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0084.md#sym-83669)

<a id="sym-84179"></a>

## FPhysicsControlAssetEditor::ExtendToolbar

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 116 · prototype

```
UE_API void FPhysicsControlAssetEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0084.md#sym-83673)

<a id="sym-84180"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 117 · prototype

```
UE_API void FPhysicsControlAssetEditor::ExtendViewportMenus()
```

[Разбор связанной реализации](symbols-0084.md#sym-83686)

<a id="sym-84181"></a>

## FPhysicsControlAssetEditor::BindCommands

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 118 · prototype

```
UE_API void FPhysicsControlAssetEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0084.md#sym-83712)

<a id="sym-84182"></a>

## FPhysicsControlAssetEditor::BuildMenuWidgetSelection

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 121 · prototype

```
UE_API void FPhysicsControlAssetEditor::BuildMenuWidgetSelection(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83714)

Комментарий исходника

```
Building the context menus
```

<a id="sym-84183"></a>

## FPhysicsControlAssetEditor::BuildMenuWidgetBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 122 · prototype

```
UE_API void FPhysicsControlAssetEditor::BuildMenuWidgetBody(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83713)

<a id="sym-84184"></a>

## FPhysicsControlAssetEditor::OnCompile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 125 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnCompile()
```

[Разбор связанной реализации](symbols-0084.md#sym-83694)

Комментарий исходника

```
Toolbar/menu commands
```

<a id="sym-84185"></a>

## FPhysicsControlAssetEditor::IsCompilationNeeded

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 126 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsCompilationNeeded()
```

[Разбор связанной реализации](symbols-0084.md#sym-83695)

<a id="sym-84186"></a>

## FPhysicsControlAssetEditor::OnToggleSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 127 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnToggleSimulation()
```

[Разбор связанной реализации](symbols-0084.md#sym-83696)

<a id="sym-84187"></a>

## FPhysicsControlAssetEditor::OnToggleSimulationNoGravity

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 128 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnToggleSimulationNoGravity()
```

[Разбор связанной реализации](symbols-0084.md#sym-83698)

<a id="sym-84188"></a>

## FPhysicsControlAssetEditor::IsNoGravitySimulationEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 129 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsNoGravitySimulationEnabled() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83699)

<a id="sym-84189"></a>

## FPhysicsControlAssetEditor::OnToggleSimulationFloorCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 130 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnToggleSimulationFloorCollision()
```

[Разбор связанной реализации](symbols-0084.md#sym-83700)

<a id="sym-84190"></a>

## FPhysicsControlAssetEditor::IsSimulationFloorCollisionEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 131 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsSimulationFloorCollisionEnabled() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83701)

<a id="sym-84191"></a>

## FPhysicsControlAssetEditor::OnMeshRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 132 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83702)

<a id="sym-84192"></a>

## FPhysicsControlAssetEditor::IsMeshRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 133 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83703)

<a id="sym-84193"></a>

## FPhysicsControlAssetEditor::OnCollisionRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 134 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83704)

<a id="sym-84194"></a>

## FPhysicsControlAssetEditor::IsCollisionRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 135 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83705)

<a id="sym-84195"></a>

## FPhysicsControlAssetEditor::OnConstraintRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 136 · prototype

```
UE_API void FPhysicsControlAssetEditor::OnConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83706)

<a id="sym-84196"></a>

## FPhysicsControlAssetEditor::IsConstraintRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 137 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83707)

<a id="sym-84197"></a>

## FPhysicsControlAssetEditor::ToggleDrawViolatedLimits

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 138 · prototype

```
UE_API void FPhysicsControlAssetEditor::ToggleDrawViolatedLimits()
```

[Разбор связанной реализации](symbols-0084.md#sym-83708)

<a id="sym-84198"></a>

## FPhysicsControlAssetEditor::IsDrawingViolatedLimits

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 139 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsDrawingViolatedLimits() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83709)

<a id="sym-84199"></a>

## FPhysicsControlAssetEditor::IsRunningSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 140 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsRunningSimulation() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83710)

<a id="sym-84200"></a>

## FPhysicsControlAssetEditor::IsNotRunningSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 141 · prototype

```
UE_API bool FPhysicsControlAssetEditor::IsNotRunningSimulation() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83711)

<a id="sym-84201"></a>

## FPhysicsControlAssetEditor::MakeConstraintScaleWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 144 · prototype

```
UE_API TSharedRef<SWidget> FPhysicsControlAssetEditor::MakeConstraintScaleWidget()
```

[Разбор связанной реализации](symbols-0084.md#sym-83678)

Комментарий исходника

```
Make the constraint scale widget
```

<a id="sym-84202"></a>

## FPhysicsControlAssetEditor::MakeCollisionOpacityWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditor.h, строка 147 · prototype

```
UE_API TSharedRef<SWidget> FPhysicsControlAssetEditor::MakeCollisionOpacityWidget()
```

[Разбор связанной реализации](symbols-0084.md#sym-83682)

Комментарий исходника

```
Make the collision opacity widget
```

<a id="sym-84203"></a>

## FPhysicsControlAssetEditorEditMode::FPhysicsControlAssetEditorEditMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 24 · prototype

```
UE_API FPhysicsControlAssetEditorEditMode::FPhysicsControlAssetEditorEditMode()
```

[Разбор связанной реализации](symbols-0084.md#sym-83831)

<a id="sym-84204"></a>

## FPhysicsControlAssetEditorEditMode::SetEditorData

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 26 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::SetEditorData(const TSharedRef<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor,TSharedPtr<FPhysicsControlAssetEditorData> InEditorData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83832)

<a id="sym-84205"></a>

## FPhysicsControlAssetEditorEditMode::GetCameraTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 31 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83833)

Комментарий исходника

```
IPersonaEditMode overrides.
```

<a id="sym-84206"></a>

## FPhysicsControlAssetEditorEditMode::GetAnimPreviewScene

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 32 · prototype

```
UE_API class IPersonaPreviewScene & FPhysicsControlAssetEditorEditMode::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83834)

<a id="sym-84207"></a>

## FPhysicsControlAssetEditorEditMode::GetOnScreenDebugInfo

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 33 · function

```
void FPhysicsControlAssetEditorEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-84208"></a>

## FPhysicsControlAssetEditorEditMode::Exit

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 34 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::Exit()
```

[Разбор связанной реализации](symbols-0084.md#sym-83835)

<a id="sym-84209"></a>

## FPhysicsControlAssetEditorEditMode::InputKey

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 38 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0084.md#sym-83848)

Комментарий исходника

```
FEdMode overrides.
```

<a id="sym-84210"></a>

## FPhysicsControlAssetEditorEditMode::InputAxis

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 39 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83849)

<a id="sym-84211"></a>

## FPhysicsControlAssetEditorEditMode::Tick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 40 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83837)

<a id="sym-84212"></a>

## FPhysicsControlAssetEditorEditMode::Render

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 41 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0084.md#sym-83836)

<a id="sym-84213"></a>

## FPhysicsControlAssetEditorEditMode::DrawHUD

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 42 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0084.md#sym-83838)

<a id="sym-84214"></a>

## FPhysicsControlAssetEditorEditMode::IsCompatibleWith

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 43 · function

```
bool FPhysicsControlAssetEditorEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-84215"></a>

## FPhysicsControlAssetEditorEditMode::AllowWidgetMove

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 44 · function

```
bool FPhysicsControlAssetEditorEditMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-84216"></a>

## FPhysicsControlAssetEditorEditMode::ShouldDrawWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 45 · function

```
bool FPhysicsControlAssetEditorEditMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-84217"></a>

## FPhysicsControlAssetEditorEditMode::UsesTransformWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 46 · function

```
bool FPhysicsControlAssetEditorEditMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-84218"></a>

## FPhysicsControlAssetEditorEditMode::UsesTransformWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 47 · function

```
bool FPhysicsControlAssetEditorEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-84219"></a>

## FPhysicsControlAssetEditorEditMode::HandleClick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 48 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0084.md#sym-83840)

<a id="sym-84220"></a>

## FPhysicsControlAssetEditorEditMode::ReceivedFocus

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 49 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0084.md#sym-83846)

<a id="sym-84221"></a>

## FPhysicsControlAssetEditorEditMode::LostFocus

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 50 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0084.md#sym-83847)

<a id="sym-84222"></a>

## FPhysicsControlAssetEditorEditMode::SimMousePress

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 55 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::SimMousePress(FEditorViewportClient * InViewportClient,FKey Key)
```

[Разбор связанной реализации](symbols-0084.md#sym-83850)

Комментарий исходника

```
Simulation mouse forces
```

<a id="sym-84223"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseMove

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 56 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::SimMouseMove(FEditorViewportClient * InViewportClient,float DeltaX,float DeltaY)
```

[Разбор связанной реализации](symbols-0084.md#sym-83851)

<a id="sym-84224"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseRelease

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 57 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::SimMouseRelease()
```

[Разбор связанной реализации](symbols-0084.md#sym-83852)

<a id="sym-84225"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseWheelUp

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 58 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::SimMouseWheelUp(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0084.md#sym-83853)

<a id="sym-84226"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseWheelDown

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 59 · prototype

```
UE_API bool FPhysicsControlAssetEditorEditMode::SimMouseWheelDown(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0084.md#sym-83854)

<a id="sym-84227"></a>

## FPhysicsControlAssetEditorEditMode::OpenBodyMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 61 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::OpenBodyMenu(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0084.md#sym-83842)

<a id="sym-84228"></a>

## FPhysicsControlAssetEditorEditMode::OpenSelectionMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 62 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::OpenSelectionMenu(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0084.md#sym-83844)

<a id="sym-84229"></a>

## FPhysicsControlAssetEditorEditMode::HitNothing

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlAssetEditorEditMode.h, строка 65 · prototype

```
UE_API void FPhysicsControlAssetEditorEditMode::HitNothing(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0084.md#sym-83839)

Комментарий исходника

```
Called when no scene proxy is hit, deselects everything
```

<a id="sym-84230"></a>

## FPhysicsControlEditorModule::StartupModule

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlEditorModule.h, строка 21 · prototype

```
void FPhysicsControlEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0085.md#sym-84003)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-84231"></a>

## FPhysicsControlEditorModule::ShutdownModule

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Public/PhysicsControlEditorModule.h, строка 22 · prototype

```
void FPhysicsControlEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0085.md#sym-84004)

<a id="sym-84232"></a>

## __anon245fffd60111::GetPhysicsAssetRenderInterface

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 49 · function

```
IPhysicsAssetRenderInterface * __anon245fffd60111::GetPhysicsAssetRenderInterface()
```

AST · строки 49–58

```
51 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
52 Объявляет — const FName FeatureName = IPhysicsAssetRenderInterface::GetModularFeatureName();
53 Если (!ModularFeatures.IsModularFeatureAvailable(FeatureName))
55   Возвращает nullptr
57 Возвращает &ModularFeatures.GetModularFeature<IPhysicsAssetRenderInterface>(FeatureName)
```

<a id="sym-84233"></a>

## UAnimGraphNode_RigidBodyWithControl::UAnimGraphNode_RigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 61 · function

```
UAnimGraphNode_RigidBodyWithControl::UAnimGraphNode_RigidBodyWithControl(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–64

```
62 Инициализирует — : Super(ObjectInitializer)
63 Пустое тело функции.
```

<a id="sym-84234"></a>

## UAnimGraphNode_RigidBodyWithControl::GetControllerDescription

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 66 · function

```
FText UAnimGraphNode_RigidBodyWithControl::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами  "AnimGraphNode_RigidBodyWithControl_ControllerDescription", "Rigid body simulation with Control for physics asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–71

```
68 Возвращает LOCTEXT( "AnimGraphNode_RigidBodyWithControl_ControllerDescription", "Rigid body simulation with Control for physics asset")
```

<a id="sym-84235"></a>

## UAnimGraphNode_RigidBodyWithControl::GetTooltipText

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 73 · function

```
FText UAnimGraphNode_RigidBodyWithControl::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами  "AnimGraphNode_RigidBodyWithControl_Tooltip", "This simulates based on the skeletal mesh component's physics asset with control options". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–78

```
75 Возвращает LOCTEXT( "AnimGraphNode_RigidBodyWithControl_Tooltip", "This simulates based on the skeletal mesh component's physics asset with control options")
```

<a id="sym-84236"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNodeTitle

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 80 · function

```
FText UAnimGraphNode_RigidBodyWithControl::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 80–83

```
82 Возвращает FText(LOCTEXT("AnimGraphNode_RigidBodyWithControl_NodeTitle", "RigidBodyWithControl"))
```

<a id="sym-84237"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNodeTitleColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 85 · function

```
FLinearColor UAnimGraphNode_RigidBodyWithControl::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FLinearColor(1.0f, 0.0f, 1.0f)
```

<a id="sym-84238"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNodeCategory

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 90 · function

```
FString UAnimGraphNode_RigidBodyWithControl::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Dynamics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает TEXT("Animation|Dynamics")
```

<a id="sym-84239"></a>

## UAnimGraphNode_RigidBodyWithControl::ValidateAnimNodeDuringCompilation

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 95 · function

```
void UAnimGraphNode_RigidBodyWithControl::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 95–99

```
98 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-84240"></a>

## UAnimGraphNode_RigidBodyWithControl::Draw

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 101 · function

```
void UAnimGraphNode_RigidBodyWithControl::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp,const bool bIsSelected,const bool bIsPoseWatchEnabled) const
```

AST · строки 101–143

```
107 Если (const FAnimNode_RigidBodyWithControl* const RuntimeRigidBodyNode = GetDebuggedAnimNode<FAnimNode_RigidBodyWithControl>())
110   Если (UPhysicsAsset* const PhysicsAsset = RuntimeRigidBodyNode->GetPhysicsAsset())
112     Объявляет — IPhysicsAssetRenderInterface* const PhysicsAssetRenderInterface = GetPhysicsAssetRenderInterface();
113     Если (!PhysicsAssetRenderInterface)
115       Завершает вызов без значения
119     Если (bIsSelected || (bIsPoseWatchEnabled && PoseWatchElementBodies.IsValid() && PoseWatchElementBodies->GetIsVisible()))
122       Объявляет — FColor PrimitiveColorOverride = FColor::Transparent;
125       Если (!bIsSelected)
127         Записывает в PrimitiveColorOverride значение PoseWatchElementBodies->GetColor()
128         Записывает в PrimitiveColorOverride.A значение 255
131       Вызывает PhysicsAssetRenderInterface->DebugDrawBodies( PreviewSkelMeshComp, PhysicsAsset, PDI, PrimitiveColorOverride)
136     Если (bIsSelected || (bIsPoseWatchEnabled && PoseWatchElementConstraints.IsValid() && PoseWatchElementConstraints->GetIsVisible()))
139       Вызывает PhysicsAssetRenderInterface->DebugDrawConstraints(PreviewSkelMeshComp, PhysicsAsset, PDI)
```

<a id="sym-84241"></a>

## UAnimGraphNode_RigidBodyWithControl::OnPoseWatchChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 145 · function

```
void UAnimGraphNode_RigidBodyWithControl::OnPoseWatchChanged(const bool IsPoseWatchEnabled,TObjectPtr<UPoseWatch> InPoseWatch,FEditorModeTools & InModeTools,FAnimNode_Base * InRuntimeNode)
```

AST · строки 145–177

```
151 Вызывает Super::OnPoseWatchChanged(IsPoseWatchEnabled, InPoseWatch, InModeTools, InRuntimeNode)
153 Объявляет — UPoseWatch* const PoseWatch = InPoseWatch.Get();
155 Если (PoseWatch)
158   Записывает в PoseWatchElementBodies значение InPoseWatch.Get()->FindOrAddElement(FText( LOCTEXT("PoseWatchElementLabel_RigidBodyWithControl_PhysicsBodies", "Physics Bodies")), TEXT("PhysicsAssetEditor.Tree.Body"))
161   Записывает в PoseWatchElementConstraints значение InPoseWatch.Get()->FindOrAddElement(FText( LOCTEXT("PoseWatchElementLabel__RigidBodyWithControl_PhysicsConstraints", "Physics Constraints")), TEXT("PhysicsAssetEditor.Tree.Constraint"))
164   Записывает в PoseWatchElementParentSpaceControls значение InPoseWatch.Get()->FindOrAddElement(FText( LOCTEXT("PoseWatchElementLabel_RigidBodyWithControl_ParentSpaceControls", "Parent Space Controls")), TEXT("PhysicsAssetEditor.Tree.Body"))
167   Записывает в PoseWatchElementWorldSpaceControls значение InPoseWatch.Get()->FindOrAddElement(FText( LOCTEXT("PoseWatchElementLabel_RigidBodyWithControl_WorldSpaceControls", "World Space Controls")), TEXT("PhysicsAssetEditor.Tree.Body"))
171   Вызывает check(PoseWatchElementConstraints.IsValid())
172   Если (PoseWatchElementConstraints.IsValid())
174     Вызывает PoseWatchElementConstraints->SetHasColor(false)
```

<a id="sym-84242"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 179 · function

```
void UAnimGraphNode_RigidBodyWithControl::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 179–350

```
181 Вызывает Super::CustomizeDetails(DetailBuilder)
182 Объявляет — IDetailCategoryBuilder& ViewportCategory = DetailBuilder.EditCategory(TEXT("Debug Visualization"));
183 Объявляет — FAnimNode_RigidBodyWithControl* const RigidBodyNode = static_cast<FAnimNode_RigidBodyWithControl*>(GetDebuggedAnimNode());
185 Если (bRBANWithControl_EnableControlSetViewer)
187   Объявляет — FDetailWidgetRow& ControlSetViewerWidgetRow = ViewportCategory.AddCustomRow( LOCTEXT("ToggleControlSetViewerWidgetRowButtonRow", "ControlSetViewer"));
190   Операция — ControlSetViewerWidgetRow [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { this->ToggleControlSetViewerTab(); return FReply::Handled(); }) .ButtonColorAndOpacity_Lambda([this]() { return (IsControlSetViewerTabOpen()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen"); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return (IsControlSetViewerTabOpen()) ? LOCTEXT("CloseControlSetViewerTabButtonText", "Close Control Set Viewer") : LOCTEXT("OpenControlSetViewerTabButtonText", "Open Control Set Viewer"); }) .ToolTipText(LOCTEXT("ToggleControlSetViewerTabButtonToolTip", "Toggle the viewer for control and modifier sets. This lists the controls and modifiers created by each RBWC node, and shows what sets they are in")) ] ] ]
211 Объявляет — FDetailWidgetRow& DebugVisualizationWidgetRow = ViewportCategory.AddCustomRow( LOCTEXT("ToggleDebugVisualizationButtonRow", "DebugVisualization"));
214 Операция — DebugVisualizationWidgetRow [ SNew(SHorizontalBox) // Show/Hide Bodies button. + SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { this->ToggleBodyVisibility(); return FReply::Handled(); }) .ButtonColorAndOpacity_Lambda([this]() { return (AreAnyBodiesHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen"); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return (AreAnyBodiesHidden()) ? LOCTEXT("ShowAllBodiesButtonText", "Show All Bodies") : LOCTEXT("HideAllBodiesButtonText", "Hide All Bodies"); }) .ToolTipText(LOCTEXT("ToggleBodyVisibilityButtonToolTip", "Toggle debug visualization of all physics bodies")) ] ] // Show/Hide Constraints button. + SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { this->ToggleConstraintVisibility(); return FReply::Handled(); }) .ButtonColorAndOpacity_Lambda([this]() { return (AreAnyConstraintsHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen"); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return (AreAnyConstraintsHidden()) ? LOCTEXT("ShowAllConstraintsButtonText", "Show All Constraints") : LOCTEXT("HideAllConstraintsButtonText", "Hide All Constraints"); }) .ToolTipText(LOCTEXT("ToggleConstraintVisibilityButtonToolTip", "Toggle debug visualization of all physics constriants")) ] ] ]
252 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("CollisionSettings");
254 Объявляет — TSharedPtr<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_RigidBodyWithControl, Node), UAnimGraphNode_RigidBodyWithControl::StaticClass());
256 Если (ensure(NodeHandle.IsValid()))
258   Объявляет — TSharedPtr<IPropertyHandle> EnableWorldCollision = NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RigidBodyWithControl, bEnableWorldGeometry));
260   Объявляет — TSharedPtr<IPropertyHandle> HasPhysics = NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RigidBodyWithControl, bWorldGeometryCollisionEnabledHasPhysics));
261   Объявляет — TSharedPtr<IPropertyHandle> HasQuery = NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RigidBodyWithControl, bWorldGeometryCollisionEnabledHasQuery));
262   Объявляет — TSharedPtr<IPropertyHandle> HasProbe = NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RigidBodyWithControl, bWorldGeometryCollisionEnabledHasProbe));
264   Если (ensure(EnableWorldCollision) && ensure(HasPhysics) && ensure(HasQuery) && ensure(HasProbe))
266     Вызывает DetailBuilder.HideProperty(EnableWorldCollision)
267     Вызывает DetailBuilder.HideProperty(HasPhysics)
268     Вызывает DetailBuilder.HideProperty(HasQuery)
269     Вызывает DetailBuilder.HideProperty(HasProbe)
271     Объявляет — auto MakeCheckbox = [EnableWorldCollision](const FString& Name, TSharedPtr<IPropertyHandle> Property, const bool IsCollisionType = true) -> TSharedRef<SCheckBox> { FString ToolTipText = "Enable collision with world geometry"; if(IsCollisionType) { ToolTipText += FString::Printf(TEXT(" with %s collision type"), *Name); } return SNew(SCheckBox) .IsChecked_Lambda([Property]() -> ECheckBoxState { bool bValue = false; Property->GetValue(bValue); return (bValue)? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Property](ECheckBoxState InState) { Property->SetValue(InState == ECheckBoxState::Checked); }) .ToolTipText(FText::FromString(ToolTipText)) [ SNew(STextBlock) .Text(FText::FromString(Name)) ]; };
290     Объявляет — auto IsCheckboxEnabled = [EnableWorldCollision]() -> bool { bool bValue = false; EnableWorldCollision->GetValue(bValue); return bValue; };
297     Объявляет — const float CheckBoxPadding = 2.0f;
299     Объявляет — TSharedRef<SCheckBox> PhysicsWidget = MakeCheckbox("Physics", HasPhysics);
300     Вызывает PhysicsWidget->SetEnabled(TAttribute<bool>::CreateLambda(IsCheckboxEnabled))
301     Объявляет — TSharedRef<SCheckBox> QueryWidget = MakeCheckbox("Query", HasQuery);
302     Вызывает QueryWidget->SetEnabled(TAttribute<bool>::CreateLambda(IsCheckboxEnabled))
303     Объявляет — TSharedRef<SCheckBox> ProbeWidget = MakeCheckbox("Probe", HasProbe);
304     Вызывает ProbeWidget->SetEnabled(TAttribute<bool>::CreateLambda(IsCheckboxEnabled))
307     Операция — Category.AddCustomRow(LOCTEXT("WorldCollisionRow", "WorldCollision")) .NameContent() [ MakeCheckbox("World Collision", EnableWorldCollision, false) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(CheckBoxPadding) [ PhysicsWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(CheckBoxPadding) [ QueryWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(CheckBoxPadding) [ ProbeWidget ] ]
338 Объявляет — uint32 SortOrder = 0;
339 Вызывает DetailBuilder.EditCategory("Debug Visualization").SetSortOrder(SortOrder++)
340 Вызывает DetailBuilder.EditCategory("Functions").SetSortOrder(SortOrder++)
341 Вызывает DetailBuilder.EditCategory("Settings").SetSortOrder(SortOrder++)
342 Вызывает DetailBuilder.EditCategory("CollisionSettings").SetSortOrder(SortOrder++)
343 Вызывает DetailBuilder.EditCategory("Tag").SetSortOrder(SortOrder++)
344 Вызывает DetailBuilder.EditCategory("ControlSetup").SetSortOrder(SortOrder++)
345 Вызывает DetailBuilder.EditCategory("Controls").SetSortOrder(SortOrder++)
346 Вызывает DetailBuilder.EditCategory("PhysicsAssetConditioning").SetSortOrder(SortOrder++)
347 Вызывает DetailBuilder.EditCategory("Performance").SetSortOrder(SortOrder++)
348 Вызывает DetailBuilder.EditCategory("Alpha").SetSortOrder(SortOrder++)
349 Вызывает DetailBuilder.EditCategory("Bindings").SetSortOrder(SortOrder++)
```

<a id="sym-84243"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60202

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 198 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60202()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Вызывает this->ToggleControlSetViewerTab()
198 Возвращает FReply::Handled()
```

<a id="sym-84244"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60302

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 199 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60302()
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает (IsControlSetViewerTabOpen()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-84245"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60402

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 203 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60402()
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [this]
203 Возвращает (IsControlSetViewerTabOpen()) ? LOCTEXT("CloseControlSetViewerTabButtonText", "Close Control Set Viewer") : LOCTEXT("OpenControlSetViewerTabButtonText", "Open Control Set Viewer")
```

<a id="sym-84246"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60502

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 223 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60502()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Вызывает this->ToggleBodyVisibility()
223 Возвращает FReply::Handled()
```

<a id="sym-84247"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60602

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 224 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60602()
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [this]
224 Возвращает (AreAnyBodiesHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-84248"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60702

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 228 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60702()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает (AreAnyBodiesHidden()) ? LOCTEXT("ShowAllBodiesButtonText", "Show All Bodies") : LOCTEXT("HideAllBodiesButtonText", "Hide All Bodies")
```

<a id="sym-84249"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60802

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 238 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60802()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [this]
238 Вызывает this->ToggleConstraintVisibility()
238 Возвращает FReply::Handled()
```

<a id="sym-84250"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60902

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 239 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60902()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Возвращает (AreAnyConstraintsHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-84251"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60a02

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 243 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60a02()
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает (AreAnyConstraintsHidden()) ? LOCTEXT("ShowAllConstraintsButtonText", "Show All Constraints") : LOCTEXT("HideAllConstraintsButtonText", "Hide All Constraints")
```

<a id="sym-84252"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60b02

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 272 · function

```
TSharedRef<SCheckBox> UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60b02(const FString& Name, TSharedPtr<IPropertyHandle> Property, const bool IsCollisionType = true)
```

Лямбда AST · строки 272–288

```
271 Захват лямбды — [EnableWorldCollision]
273 Объявляет — FString ToolTipText = "Enable collision with world geometry";
275 Если (IsCollisionType)
277   Обновляет ToolTipText операцией += с FString::Printf(TEXT(" with %s collision type"), *Name)
280 Возвращает SNew(SCheckBox) .IsChecked_Lambda([Property]() -> ECheckBoxState { bool bValue = false; Property->GetValue(bValue); return (bValue)? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Property](ECheckBoxState InState) { Property->SetValue(InState == ECheckBoxState::Checked); }) .ToolTipText(FText::FromString(ToolTipText)) [ SNew(STextBlock) .Text(FText::FromString(Name)) ]
```

<a id="sym-84253"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60b02::__anon245fffd60c02

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 281 · function

```
ECheckBoxState UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60b02::__anon245fffd60c02()
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [Property]
281 Объявляет — bool bValue = false;
281 Вызывает Property->GetValue(bValue)
281 Возвращает (bValue)? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84254"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60b02::__anon245fffd60d02

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 282 · function

```
UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60b02::__anon245fffd60d02(ECheckBoxState InState)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [Property]
282 Вызывает Property->SetValue(InState == ECheckBoxState::Checked)
```

<a id="sym-84255"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60e02

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 291 · function

```
bool UAnimGraphNode_RigidBodyWithControl::CustomizeDetails::__anon245fffd60e02()
```

Лямбда AST · строки 291–295

```
290 Захват лямбды — [EnableWorldCollision]
292 Объявляет — bool bValue = false;
293 Вызывает EnableWorldCollision->GetValue(bValue)
294 Возвращает bValue
```

<a id="sym-84256"></a>

## UAnimGraphNode_RigidBodyWithControl::PostChange

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 352 · function

```
void UAnimGraphNode_RigidBodyWithControl::PostChange()
```

AST · строки 352–362

```
354 Если (IModularFeatures::Get().IsModularFeatureAvailable( IPhysicsControlOperatorViewerInterface::GetModularFeatureName()))
357   Объявляет — IPhysicsControlOperatorViewerInterface& PhysicsControlViewerInterface = IModularFeatures::Get().GetModularFeature<IPhysicsControlOperatorViewerInterface>( IPhysicsControlOperatorViewerInterface::GetModularFeatureName());
360   Вызывает PhysicsControlViewerInterface.RequestRefresh()
```

<a id="sym-84257"></a>

## UAnimGraphNode_RigidBodyWithControl::PostEditChangeProperty

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 364 · function

```
void UAnimGraphNode_RigidBodyWithControl::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 364–374

```
366 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
368 Если (IPhysicsAssetRenderInterface* const PhysicsAssetRenderInterface = GetPhysicsAssetRenderInterface())
370   Вызывает PhysicsAssetRenderInterface->SaveConfig()
373 Вызывает PostChange()
```

<a id="sym-84258"></a>

## UAnimGraphNode_RigidBodyWithControl::PostPlacedNewNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 376 · function

```
void UAnimGraphNode_RigidBodyWithControl::PostPlacedNewNode()
```

AST · строки 376–380

```
378 Вызывает Super::PostPlacedNewNode()
379 Вызывает PostChange()
```

<a id="sym-84259"></a>

## UAnimGraphNode_RigidBodyWithControl::PostPasteNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 382 · function

```
void UAnimGraphNode_RigidBodyWithControl::PostPasteNode()
```

AST · строки 382–386

```
384 Вызывает Super::PostPasteNode()
385 Вызывает PostChange()
```

<a id="sym-84260"></a>

## UAnimGraphNode_RigidBodyWithControl::DestroyNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 388 · function

```
void UAnimGraphNode_RigidBodyWithControl::DestroyNode()
```

AST · строки 388–392

```
390 Вызывает Super::DestroyNode()
391 Вызывает PostChange()
```

<a id="sym-84261"></a>

## UAnimGraphNode_RigidBodyWithControl::ToggleBodyVisibility

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 394 · function

```
void UAnimGraphNode_RigidBodyWithControl::ToggleBodyVisibility()
```

AST · строки 394–406

```
396 Объявляет — FAnimNode_RigidBodyWithControl* const RigidBodyNode = static_cast<FAnimNode_RigidBodyWithControl*>(GetDebuggedAnimNode());
399 Если (RigidBodyNode)
401   Если (IPhysicsAssetRenderInterface* const PhysicsAssetRenderInterface = GetPhysicsAssetRenderInterface())
403     Вызывает PhysicsAssetRenderInterface->ToggleShowAllBodies(RigidBodyNode->GetPhysicsAsset())
```

<a id="sym-84262"></a>

## UAnimGraphNode_RigidBodyWithControl::ToggleConstraintVisibility

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 408 · function

```
void UAnimGraphNode_RigidBodyWithControl::ToggleConstraintVisibility()
```

AST · строки 408–420

```
410 Объявляет — FAnimNode_RigidBodyWithControl* const RigidBodyNode = static_cast<FAnimNode_RigidBodyWithControl*>(GetDebuggedAnimNode());
413 Если (RigidBodyNode)
415   Если (IPhysicsAssetRenderInterface* const PhysicsAssetRenderInterface = GetPhysicsAssetRenderInterface())
417     Вызывает PhysicsAssetRenderInterface->ToggleShowAllConstraints(RigidBodyNode->GetPhysicsAsset())
```

<a id="sym-84263"></a>

## UAnimGraphNode_RigidBodyWithControl::AreAnyBodiesHidden

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 422 · function

```
bool UAnimGraphNode_RigidBodyWithControl::AreAnyBodiesHidden() const
```

AST · строки 422–436

```
424 Объявляет — FAnimNode_RigidBodyWithControl* const RigidBodyNode = static_cast<FAnimNode_RigidBodyWithControl*>(GetDebuggedAnimNode());
427 Если (RigidBodyNode)
429   Если (IPhysicsAssetRenderInterface* const PhysicsAssetRenderInterface = GetPhysicsAssetRenderInterface())
431     Возвращает PhysicsAssetRenderInterface->AreAnyBodiesHidden(RigidBodyNode->GetPhysicsAsset())
435 Возвращает false
```

<a id="sym-84264"></a>

## UAnimGraphNode_RigidBodyWithControl::AreAnyConstraintsHidden

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 438 · function

```
bool UAnimGraphNode_RigidBodyWithControl::AreAnyConstraintsHidden() const
```

AST · строки 438–452

```
440 Объявляет — FAnimNode_RigidBodyWithControl* const RigidBodyNode = static_cast<FAnimNode_RigidBodyWithControl*>(GetDebuggedAnimNode());
443 Если (RigidBodyNode)
445   Если (IPhysicsAssetRenderInterface* const PhysicsAssetRenderInterface = GetPhysicsAssetRenderInterface())
447     Возвращает PhysicsAssetRenderInterface->AreAnyConstraintsHidden(RigidBodyNode->GetPhysicsAsset())
451 Возвращает false
```

<a id="sym-84265"></a>

## UAnimGraphNode_RigidBodyWithControl::ToggleControlSetViewerTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 454 · function

```
void UAnimGraphNode_RigidBodyWithControl::ToggleControlSetViewerTab()
```

AST · строки 454–464

```
456 Если (IModularFeatures::Get().IsModularFeatureAvailable( IPhysicsControlOperatorViewerInterface::GetModularFeatureName()))
459   Объявляет — IPhysicsControlOperatorViewerInterface& PhysicsControlViewerInterface = IModularFeatures::Get().GetModularFeature<IPhysicsControlOperatorViewerInterface>( IPhysicsControlOperatorViewerInterface::GetModularFeatureName());
462   Вызывает PhysicsControlViewerInterface.ToggleOperatorNamesTab()
```

<a id="sym-84266"></a>

## UAnimGraphNode_RigidBodyWithControl::IsControlSetViewerTabOpen

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 466 · function

```
bool UAnimGraphNode_RigidBodyWithControl::IsControlSetViewerTabOpen() const
```

AST · строки 466–477

```
468 Если (IModularFeatures::Get().IsModularFeatureAvailable( IPhysicsControlOperatorViewerInterface::GetModularFeatureName()))
471   Объявляет — IPhysicsControlOperatorViewerInterface& PhysicsControlViewerInterface = IModularFeatures::Get().GetModularFeature<IPhysicsControlOperatorViewerInterface>( IPhysicsControlOperatorViewerInterface::GetModularFeatureName());
474   Возвращает PhysicsControlViewerInterface.IsOperatorNamesTabOpen()
476 Возвращает false
```

<a id="sym-84267"></a>

## UAnimGraphNode_RigidBodyWithControl::GenerateControlsAndBodyModifierNames

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 479 · function

```
TArray<TPair<FName,TArray<FName>>> UAnimGraphNode_RigidBodyWithControl::GenerateControlsAndBodyModifierNames() const
```

AST · строки 479–556

```
481 Операция — using OperatorNameAndTags = TPair<FName, TArray<FName>>;
483 Объявляет — TArray<OperatorNameAndTags> GeneratedOperatorNames;
485 Если (USkeleton* const Skeleton = GetSkeleton())
487   Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
490   Объявляет — TMap<FName, FPhysicsControlLimbBones> AllLimbBones = UE::PhysicsControl::GetLimbBones( Node.CharacterSetupData.LimbSetupData, RefSkeleton, Node.OverridePhysicsAsset.Get());
494   Объявляет — TSet<FName> BodyModifierNames;
495   Объявляет — TSet<FName> ControlNames;
496   Объявляет — FPhysicsControlNameRecords NameRecords;
499   Объявляет — FPhysicsControlCharacterSetupData SetupData;
500   Если (IsValid(Node.PhysicsControlAsset))
502     Записывает в SetupData значение Node.PhysicsControlAsset->CharacterSetupData
504   Если (Node.bEnableCharacterSetupData)
506     Обновляет SetupData операцией += с Node.CharacterSetupData
509   Объявляет — FPhysicsControlAndBodyModifierCreationDatas AdditionalControlAndBodyModifierCreationDatas;
510   Если (IsValid(Node.PhysicsControlAsset))
512     Записывает в AdditionalControlAndBodyModifierCreationDatas значение Node.PhysicsControlAsset->AdditionalControlsAndModifiers
514   Обновляет AdditionalControlAndBodyModifierCreationDatas операцией += с Node.AdditionalControlsAndBodyModifiers
517   Вызывает UE::PhysicsControl::CollectOperatorNames( SetupData, AdditionalControlAndBodyModifierCreationDatas, AllLimbBones, RefSkeleton, Node.OverridePhysicsAsset.Get(), BodyModifierNames, ControlNames, NameRecords)
522   Если (IsValid(Node.PhysicsControlAsset))
524     Вызывает UE::PhysicsControl::CreateAdditionalSets( Node.PhysicsControlAsset->AdditionalSets, BodyModifierNames, ControlNames, NameRecords)
527   Вызывает UE::PhysicsControl::CreateAdditionalSets(Node.AdditionalSets, BodyModifierNames, ControlNames, NameRecords)
529   Объявляет — auto TransformOperatorNamesAndTags = [&GeneratedOperatorNames]( const FName TypeTag, const TSet<FName>& Names, const TMap<FName, TArray<FName>>& SetToOperatorNameMap) { for (const FName OperatorName : Names) { OperatorNameAndTags NameAndTagsPair; NameAndTagsPair.Key = OperatorName; NameAndTagsPair.Value.Add(TypeTag); for (const TMap<FName, TArray<FName>>::ElementType& Set : SetToOperatorNameMap) { if (Set.Value.Contains(OperatorName)) { NameAndTagsPair.Value.Add(Set.Key); } } GeneratedOperatorNames.Add(NameAndTagsPair); } };
551   Вызывает TransformOperatorNamesAndTags(FName("Modifier"), BodyModifierNames, NameRecords.BodyModifierSets)
552   Вызывает TransformOperatorNamesAndTags(FName("Control"), ControlNames, NameRecords.ControlSets)
555 Возвращает GeneratedOperatorNames
```

<a id="sym-84268"></a>

## UAnimGraphNode_RigidBodyWithControl::GenerateControlsAndBodyModifierNames::__anon245fffd60f02

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 531 · function

```
UAnimGraphNode_RigidBodyWithControl::GenerateControlsAndBodyModifierNames::__anon245fffd60f02( const FName TypeTag, const TSet<FName>& Names, const TMap<FName, TArray<FName>>& SetToOperatorNameMap)
```

Лямбда AST · строки 531–549

```
529 Захват лямбды — [&GeneratedOperatorNames]
532 Перебор — for (const FName OperatorName : Names)
534   Объявляет — OperatorNameAndTags NameAndTagsPair;
536   Записывает в NameAndTagsPair.Key значение OperatorName
537   Вызывает NameAndTagsPair.Value.Add(TypeTag)
539   Перебор — for (const TMap<FName, TArray<FName>>::ElementType& Set : SetToOperatorNameMap)
541     Если (Set.Value.Contains(OperatorName))
543       Вызывает NameAndTagsPair.Value.Add(Set.Key)
547   Вызывает GeneratedOperatorNames.Add(NameAndTagsPair)
```

<a id="sym-84269"></a>

## UAnimGraphNode_RigidBodyWithControl::GetSkeleton

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Private/AnimGraphNode_RigidBodyWithControl.cpp, строка 558 · function

```
USkeleton * UAnimGraphNode_RigidBodyWithControl::GetSkeleton() const
```

AST · строки 558–568

```
560 Объявляет — USkeleton* Skeleton = nullptr;
562 Если (UAnimBlueprint* const AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(this)))
564   Записывает в Skeleton значение AnimBlueprint->TargetSkeleton
567 Возвращает Skeleton
```

<a id="sym-84270"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNodeTitle

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 22 · prototype

```
UE_API FText UAnimGraphNode_RigidBodyWithControl::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84236)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-84271"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNodeTitleColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 23 · prototype

```
UE_API FLinearColor UAnimGraphNode_RigidBodyWithControl::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84237)

<a id="sym-84272"></a>

## UAnimGraphNode_RigidBodyWithControl::GetTooltipText

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 24 · prototype

```
UE_API FText UAnimGraphNode_RigidBodyWithControl::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84235)

<a id="sym-84273"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNodeCategory

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 25 · prototype

```
UE_API FString UAnimGraphNode_RigidBodyWithControl::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84238)

<a id="sym-84274"></a>

## UAnimGraphNode_RigidBodyWithControl::ValidateAnimNodeDuringCompilation

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 26 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0085.md#sym-84239)

<a id="sym-84275"></a>

## UAnimGraphNode_RigidBodyWithControl::Draw

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 30 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp,const bool bIsSelected,const bool bIsPoseWatchEnabled) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84240)

Комментарий исходника

```
UAnimGraphNode_Base
```

<a id="sym-84276"></a>

## UAnimGraphNode_RigidBodyWithControl::OnPoseWatchChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 31 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::OnPoseWatchChanged(const bool IsPoseWatchActive,TObjectPtr<UPoseWatch> InPoseWatch,FEditorModeTools & InModeTools,FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0085.md#sym-84241)

<a id="sym-84277"></a>

## UAnimGraphNode_RigidBodyWithControl::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 33 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0085.md#sym-84242)

<a id="sym-84278"></a>

## UAnimGraphNode_RigidBodyWithControl::PostEditChangeProperty

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 34 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84257)

<a id="sym-84279"></a>

## UAnimGraphNode_RigidBodyWithControl::PostPlacedNewNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 36 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0085.md#sym-84258)

<a id="sym-84280"></a>

## UAnimGraphNode_RigidBodyWithControl::PostPasteNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 37 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::PostPasteNode()
```

[Разбор связанной реализации](symbols-0085.md#sym-84259)

<a id="sym-84281"></a>

## UAnimGraphNode_RigidBodyWithControl::DestroyNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 38 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::DestroyNode()
```

[Разбор связанной реализации](symbols-0085.md#sym-84260)

<a id="sym-84282"></a>

## UAnimGraphNode_RigidBodyWithControl::ToggleBodyVisibility

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 40 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::ToggleBodyVisibility()
```

[Разбор связанной реализации](symbols-0085.md#sym-84261)

<a id="sym-84283"></a>

## UAnimGraphNode_RigidBodyWithControl::ToggleConstraintVisibility

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 41 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::ToggleConstraintVisibility()
```

[Разбор связанной реализации](symbols-0085.md#sym-84262)

<a id="sym-84284"></a>

## UAnimGraphNode_RigidBodyWithControl::ToggleControlSetViewerTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 42 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::ToggleControlSetViewerTab()
```

[Разбор связанной реализации](symbols-0085.md#sym-84265)

<a id="sym-84285"></a>

## UAnimGraphNode_RigidBodyWithControl::GenerateControlsAndBodyModifierNames

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 44 · prototype

```
UE_API TArray<TPair<FName,TArray<FName>>> UAnimGraphNode_RigidBodyWithControl::GenerateControlsAndBodyModifierNames() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84267)

<a id="sym-84286"></a>

## UAnimGraphNode_RigidBodyWithControl::GetSkeleton

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 46 · prototype

```
UE_API USkeleton * UAnimGraphNode_RigidBodyWithControl::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84269)

<a id="sym-84287"></a>

## UAnimGraphNode_RigidBodyWithControl::GetControllerDescription

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 50 · prototype

```
UE_API FText UAnimGraphNode_RigidBodyWithControl::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84234)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-84288"></a>

## UAnimGraphNode_RigidBodyWithControl::GetNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 51 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_RigidBodyWithControl::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 51–51

```
51 Возвращает &Node
```

<a id="sym-84289"></a>

## UAnimGraphNode_RigidBodyWithControl::AreAnyBodiesHidden

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 54 · prototype

```
UE_API bool UAnimGraphNode_RigidBodyWithControl::AreAnyBodiesHidden() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84263)

<a id="sym-84290"></a>

## UAnimGraphNode_RigidBodyWithControl::AreAnyConstraintsHidden

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 55 · prototype

```
UE_API bool UAnimGraphNode_RigidBodyWithControl::AreAnyConstraintsHidden() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84264)

<a id="sym-84291"></a>

## UAnimGraphNode_RigidBodyWithControl::IsControlSetViewerTabOpen

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 56 · prototype

```
UE_API bool UAnimGraphNode_RigidBodyWithControl::IsControlSetViewerTabOpen() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84266)

<a id="sym-84292"></a>

## UAnimGraphNode_RigidBodyWithControl::PostChange

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/AnimGraphNode_RigidBodyWithControl.h, строка 58 · prototype

```
UE_API void UAnimGraphNode_RigidBodyWithControl::PostChange()
```

[Разбор связанной реализации](symbols-0085.md#sym-84256)

<a id="sym-84293"></a>

## IPhysicsControlOperatorViewerInterface::GetModularFeatureName

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/IPhysicsControlOperatorViewerInterface.h, строка 11 · function

```
FName IPhysicsControlOperatorViewerInterface::GetModularFeatureName()
```

AST · строки 11–15

```
13 Объявляет — static FName FeatureName = FName(TEXT("PhysicsControlViewerInterface"));
14 Возвращает FeatureName
```

<a id="sym-84294"></a>

## IPhysicsControlOperatorViewerInterface::OpenOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/IPhysicsControlOperatorViewerInterface.h, строка 17 · prototype

```
void IPhysicsControlOperatorViewerInterface::OpenOperatorNamesTab()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84295"></a>

## IPhysicsControlOperatorViewerInterface::CloseOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/IPhysicsControlOperatorViewerInterface.h, строка 18 · prototype

```
void IPhysicsControlOperatorViewerInterface::CloseOperatorNamesTab()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84296"></a>

## IPhysicsControlOperatorViewerInterface::ToggleOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/IPhysicsControlOperatorViewerInterface.h, строка 19 · prototype

```
void IPhysicsControlOperatorViewerInterface::ToggleOperatorNamesTab()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84297"></a>

## IPhysicsControlOperatorViewerInterface::IsOperatorNamesTabOpen

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/IPhysicsControlOperatorViewerInterface.h, строка 20 · prototype

```
bool IPhysicsControlOperatorViewerInterface::IsOperatorNamesTabOpen()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84298"></a>

## IPhysicsControlOperatorViewerInterface::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/Public/IPhysicsControlOperatorViewerInterface.h, строка 21 · prototype

```
void IPhysicsControlOperatorViewerInterface::RequestRefresh()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84299"></a>

## UAnimGraphNode_MotionMatching::GetNodeTitleColor

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 18 · function

```
FLinearColor UAnimGraphNode_MotionMatching::GetNodeTitleColor() const
```

Возвращает результат FColor с аргументами 86, 182, 194. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FColor(86, 182, 194)
```

<a id="sym-84300"></a>

## UAnimGraphNode_MotionMatching::GetTooltipText

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 23 · function

```
FText UAnimGraphNode_MotionMatching::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Motion Matching". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("NodeToolTip", "Motion Matching")
```

<a id="sym-84301"></a>

## UAnimGraphNode_MotionMatching::GetNodeTitle

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 28 · function

```
FText UAnimGraphNode_MotionMatching::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 28–33

```
30 Объявляет — FText Title = LOCTEXT("NodeTitle", "Motion Matching");
31 Вызывает AddSyncGroupToNodeTitle(TitleType, Title)
32 Возвращает Title
```

<a id="sym-84302"></a>

## UAnimGraphNode_MotionMatching::GetMenuCategory

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 35 · function

```
FText UAnimGraphNode_MotionMatching::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Pose Search". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("NodeCategory", "Pose Search")
```

<a id="sym-84303"></a>

## UAnimGraphNode_MotionMatching::GetTimePropertyStruct

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 40 · function

```
UScriptStruct * UAnimGraphNode_MotionMatching::GetTimePropertyStruct() const
```

Возвращает результат FAnimNode_MotionMatching::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FAnimNode_MotionMatching::StaticStruct()
```

<a id="sym-84304"></a>

## UAnimGraphNode_MotionMatching::OnProcessDuringCompilation

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 45 · function

```
void UAnimGraphNode_MotionMatching::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 45–49

```
47 Вызывает Super::OnProcessDuringCompilation(InCompilationContext, OutCompiledData)
48 Вызывает Node.OnMotionMatchingStateUpdated.SetFromFunction(OnMotionMatchingStateUpdatedFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
```

<a id="sym-84305"></a>

## UAnimGraphNode_MotionMatching::ValidateAnimNodeDuringCompilation

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 51 · function

```
void UAnimGraphNode_MotionMatching::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 51–56

```
53 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
55 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_MotionMatching, OnMotionMatchingStateUpdatedFunction), OnMotionMatchingStateUpdatedFunction, LOCTEXT("OnMotionMatchingStateUpdatedFunctionName", "On Motion Matching State Updated"), MessageLog)
```

<a id="sym-84306"></a>

## UAnimGraphNode_MotionMatching::PostEditChangeProperty

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 58 · function

```
void UAnimGraphNode_MotionMatching::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–70

```
60 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
62 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_MotionMatching, OnMotionMatchingStateUpdatedFunction))
64   Вызывает Node.OnMotionMatchingStateUpdated.SetFromFunction(OnMotionMatchingStateUpdatedFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
65   Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
66   Вызывает GetSchema()->ReconstructNode(*this)
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-84307"></a>

## UAnimGraphNode_MotionMatching::CustomizeDetails

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 72 · function

```
void UAnimGraphNode_MotionMatching::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 72–104

```
74 Вызывает Super::CustomizeDetails(DetailBuilder)
75 Вызывает DetailBuilder.EditCategory("Sync").SetToolTip(LOCTEXT("CategoryToolTip", "Motion Matching is intended to only act as a leader in a sync group. Internally, only the most recent blend stack sample will have sync information for other asset players to follow and the rest of blend stack samples will tick without syncing."))
77 Объявляет — auto HeaderContentWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .Padding(4.0f, 4.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SyncTextLabel", "Sync")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(13.f, 13.f)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Info")) .ToolTipText(LOCTEXT("SyncCategoryToolTip", "Motion Matching is intended to only act as a leader in a sync group. Internally, only the most recent blend stack sample will have sync information for other asset players to follow and the rest of blend stack samples will tick without syncing.")) ];
102 Вызывает DetailBuilder.EditCategory("Sync").HeaderContent(HeaderContentWidget, true)
103 Вызывает DetailBuilder.EditCategory("Sync").SetSortOrder(0)
```

<a id="sym-84308"></a>

## UAnimGraphNode_MotionMatching::AddSearchMetaDataInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 106 · function

```
void UAnimGraphNode_MotionMatching::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 106–121

```
108 Вызывает Super::AddSearchMetaDataInfo(OutTaggedMetaData)
110 Объявляет — const auto ConditionallyTagNodeFuncRef = [&OutTaggedMetaData](const FMemberReference& FuncMember, const FText& LocText) { if (IsPotentiallyBoundFunction(FuncMember)) { const FText FunctionName = FText::FromName(FuncMember.GetMemberName()); OutTaggedMetaData.Add(FSearchTagDataPair(LocText, FunctionName)); } };
120 Вызывает ConditionallyTagNodeFuncRef(OnMotionMatchingStateUpdatedFunction, LOCTEXT("OnMotionMatchingStateUpdatedFunctionName", "On Motion Matching State Updated"))
```

<a id="sym-84309"></a>

## UAnimGraphNode_MotionMatching::AddSearchMetaDataInfo::__anon8d4fd04f0102

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 111 · function

```
UAnimGraphNode_MotionMatching::AddSearchMetaDataInfo::__anon8d4fd04f0102(const FMemberReference& FuncMember, const FText& LocText)
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [&OutTaggedMetaData]
112 Если (IsPotentiallyBoundFunction(FuncMember))
114   Объявляет — const FText FunctionName = FText::FromName(FuncMember.GetMemberName());
115   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(LocText, FunctionName))
```

<a id="sym-84310"></a>

## UAnimGraphNode_MotionMatching::GetBoundFunctionsInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 123 · function

```
void UAnimGraphNode_MotionMatching::GetBoundFunctionsInfo(TArray<TPair<FName,FName>> & InOutBindingsInfo)
```

AST · строки 123–132

```
125 Вызывает Super::GetBoundFunctionsInfo(InOutBindingsInfo)
126 Объявляет — const FName CategoryName = TEXT("Functions|Motion Matching");
128 Если (OnMotionMatchingStateUpdatedFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
130   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_MotionMatching, OnMotionMatchingStateUpdatedFunction))
```

<a id="sym-84311"></a>

## UAnimGraphNode_MotionMatching::ReferencesFunction

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_MotionMatching.cpp, строка 134 · function

```
bool UAnimGraphNode_MotionMatching::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

AST · строки 134–138

```
136 Возвращает Super::ReferencesFunction(InFunctionName, InScope) || Node.OnMotionMatchingStateUpdated.GetFunctionName() == InFunctionName
```

<a id="sym-84312"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::GetNodeTitleColor

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 16 · function

```
FLinearColor UAnimGraphNode_PoseSearchHistoryCollector_Base::GetNodeTitleColor() const
```

Возвращает результат FColor с аргументами 86, 182, 194. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FColor(86, 182, 194)
```

<a id="sym-84313"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::GetTooltipText

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 21 · function

```
FText UAnimGraphNode_PoseSearchHistoryCollector_Base::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Collects bones transforms for motion matching". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("NodeToolTip", "Collects bones transforms for motion matching")
```

<a id="sym-84314"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::GetMenuCategory

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 26 · function

```
FText UAnimGraphNode_PoseSearchHistoryCollector_Base::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Pose Search". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeCategory", "Pose Search")
```

<a id="sym-84315"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::ValidateNodeDuringCompilation

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 31 · function

```
void UAnimGraphNode_PoseSearchHistoryCollector_Base::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST с фрагментами · строки 31–43

```
33 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
35 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName OldPropertyName = GET_MEMBER_NAME_CHECKED(FAnimNode_PoseSearchHistoryCollector_Base, Trajectory);
37 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-84316"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::PostReconstructNode

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 45 · function

```
void UAnimGraphNode_PoseSearchHistoryCollector_Base::PostReconstructNode()
```

AST с фрагментами · строки 45–80

```
47 Вызывает Super::PostReconstructNode()
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (!IsTemplate())
53     Объявляет — UEdGraph* OuterGraph = GetGraph();
54     Если (OuterGraph && OuterGraph->Schema)
56       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName OldPropertyName = GET_MEMBER_NAME_CHECKED(FAnimNode_PoseSearchHistoryCollector_Base, Trajectory);
58       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FName NewPropertyName = GET_MEMBER_NAME_CHECKED(FAnimNode_PoseSearchHistoryCollector_Base, TransformTrajectory);
63       Если (HasBinding(OldPropertyName))
65         Если (RedirectBinding(OldPropertyName, NewPropertyName))
68           Вызывает GetGraph()->NotifyNodeChanged(this)
70           Объявляет — UBlueprint* Blueprint = GetBlueprint();
71           Если (!Blueprint->bBeingCompiled)
73             Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-84317"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::DoPinsMatchForReconstruction

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 82 · function

```
UK2Node::ERedirectType UAnimGraphNode_PoseSearchHistoryCollector_Base::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST с фрагментами · строки 82–99

```
87 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName OldPropertyName = GET_MEMBER_NAME_CHECKED(FAnimNode_PoseSearchHistoryCollector_Base, Trajectory);
89 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FName NewPropertyName = GET_MEMBER_NAME_CHECKED(FAnimNode_PoseSearchHistoryCollector_Base, TransformTrajectory);
93 Если (OldPin->PinName == OldPropertyName && NewPin->PinName == NewPropertyName)
95   Возвращает ERedirectType_Value
98 Возвращает Super::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex)
```

<a id="sym-84318"></a>

## UAnimGraphNode_PoseSearchHistoryCollector::GetNodeTitle

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 104 · function

```
FText UAnimGraphNode_PoseSearchHistoryCollector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Pose History". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает LOCTEXT("NodeTitle", "Pose History")
```

<a id="sym-84319"></a>

## UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::GetNodeTitle

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 112 · function

```
FText UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitleComponentSpace", "Component Space Pose History". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает LOCTEXT("NodeTitleComponentSpace", "Component Space Pose History")
```

<a id="sym-84320"></a>

## UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::CreateOutputPins

Plugins/Animation/PoseSearch/Source/Editor/Private/AnimGraphNode_PoseSearchHistoryCollector.cpp, строка 117 · function

```
void UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::CreateOutputPins()
```

AST · строки 117–120

```
119 Вызывает CreatePin(EGPD_Output, UAnimationGraphSchema::PC_Struct, FComponentSpacePoseLink::StaticStruct(), TEXT("Pose"))
```

<a id="sym-84321"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 26 · function

```
TSharedRef<SWidget> UE::PoseSearchEditor::CreatePoseSearchColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int RowIndex)
```

AST · строки 26–225

```
28 Объявляет — using namespace UE::ChooserEditor;
30 Объявляет — FPoseSearchColumn* PoseSearchColumn = static_cast<FPoseSearchColumn*>(Column);
32 Если (RowIndex == UE::ChooserEditor::ColumnWidget_SpecialIndex_Header)
35   Объявляет — const FSlateBrush* ColumnIcon = FAppStyle::Get().GetBrush("Icons.Search");
36   Объявляет — const FText ColumnTooltip = LOCTEXT("Pose Match Tooltip", "Pose Match: Selects results based on the animations with the best matching poses scored via this column \"Internal Database\", and outputs the StartTime of the best matching animation. AutoPopulate will fill in Column data in case it mismatch the Chooser Table \"Result\" column.");
37   Объявляет — const FText ColumnName = LOCTEXT("Pose Match", "Pose Match");
39   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
41   Возвращает UE::ChooserEditor::MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
45 Объявляет — TSharedRef<SComboButton> Button = SNew(SComboButton) .ContentPadding(0) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([PoseSearchColumn, RowIndex]() { if (UPoseSearchDatabase* Database = PoseSearchColumn->GetDatabase(RowIndex)) { return FText::FromString(Database->GetName()); } return LOCTEXT("None", "None"); }) ];
61 Вызывает Button->SetOnGetMenuContent( FOnGetContent::CreateLambda( [Button, Chooser, PoseSearchColumn, RowIndex]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection(NAME_None, LOCTEXT("DatabaseSelection", "Database")); { MenuBuilder.AddMenuEntry( LOCTEXT("None", "None"), LOCTEXT("NoDatabase_Tooltip", "Disable this row to be indexed in any Database"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, Chooser, PoseSearchColumn, RowIndex]() { const FScopedTransaction Transaction(LOCTEXT("Clear Database From Row", "Clear Database")); Chooser->Modify(); Button->SetIsOpen(false); PoseSearchColumn->SwitchDatabase(nullptr, RowIndex); Chooser->PostEditChange(); }))); MenuBuilder.AddWidget( SNew(SBox) .ToolTipText(LOCTEXT("NewDatabase_Tooltip", "Create a new database used to index this row asset")) [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .HintText(LOCTEXT("NewDatabaseHint", "Enter database name...")) .OnTextCommitted_Lambda([Button, Chooser, PoseSearchColumn, RowIndex](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { Button->SetIsOpen(false); FAssetReferenceFilterContext AssetReferenceFilterContext; UObject* ChooserAsObject = Chooser; AssetReferenceFilterContext.AddReferencingAssets({&ChooserAsObject, 1}); TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr; // picking a schema for the newly created database FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); FAssetPickerConfig AssetPickerConfig; TSharedPtr<SWindow> PickerWindow; UPoseSearchSchema* TargetSchema = nullptr; // The asset picker will only show UPoseSearchSchema(s) AssetPickerConfig.Filter.ClassPaths.Add(UPoseSearchSchema::StaticClass()->GetClassPathName()); AssetPickerConfig.Filter.bRecursiveClasses = true; // The delegate that fires when an asset was selected AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([&PickerWindow, &TargetSchema](const FAssetData& SelectedAsset) { TargetSchema = Cast<UPoseSearchSchema>(SelectedAsset.GetAsset()); PickerWindow->RequestDestroyWindow(); }); // The default view mode should be a list view AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { return !AssetReferenceFilter->PassesFilter(AssetData); } return false; }); PickerWindow = SNew(SWindow) .Title(LOCTEXT("CreateDatabaseOptions", "Pick Database Schema")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]; GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef()); PickerWindow.Reset(); if (TargetSchema) { FName NewDatabaseName = FName(InText.ToString()); UChooserTable* RootChooser = Chooser->GetRootChooser(); if (NewDatabaseName == NAME_None || FindObject<UObject>(Chooser, NewDatabaseName.ToString())) { NewDatabaseName = MakeUniqueObjectName(Chooser, UChooserTable::StaticClass(), NewDatabaseName); } UPoseSearchDatabase* NewDatabase = NewObject<UPoseSearchDatabase>(RootChooser, UPoseSearchDatabase::StaticClass(), NewDatabaseName, RF_Transactional); NewDatabase->Schema = TargetSchema; // KDTree frequently fails in Chooser columns so use Brute Force instead. NewDatabase->PoseSearchMode = EPoseSearchMode::BruteForce; const FScopedTransaction Transaction(LOCTEXT("Assign New Database", "Assign New Database")); RootChooser->Modify(); RootChooser->AddNestedObject(NewDatabase); PoseSearchColumn->SwitchDatabase(NewDatabase, RowIndex); RootChooser->PostEditChange(); } } }) ], LOCTEXT("NewDatabaseLabel", "New"), /*bNoIndent=*/true); } MenuBuilder.BeginSection("Existing", LOCTEXT("Existing Databases", "Select Existing")); { if (UChooserTable* RootChooser = Chooser->GetRootChooser()) { for (UObject* Object : RootChooser->NestedObjects) { if (UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(Object)) { MenuBuilder.AddMenuEntry(FText::FromString(Database->GetName()), LOCTEXT("AddExistingObjectTooltip", "Add a reference to this existing Database."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, Chooser, PoseSearchColumn, Database, RowIndex]() { const FScopedTransaction Transaction(LOCTEXT("Set Database", "Set Database")); Chooser->Modify(); Button->SetIsOpen(false); PoseSearchColumn->SwitchDatabase(Database, RowIndex); Chooser->PostEditChange(); }))); } } } } return MenuBuilder.MakeWidget(); }) )
202 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.0) [ Button ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Edit", "Edit")) .OnClicked_Lambda([PoseSearchColumn, RowIndex]() { // Open editor if (UPoseSearchDatabase* Database = PoseSearchColumn->GetDatabase(RowIndex)) { if (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { AssetEditorSS->OpenEditorForAsset(Database); } } return FReply::Handled(); }) ]
```

<a id="sym-84322"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60102

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 52 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60102()
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [PoseSearchColumn, RowIndex]
53 Если (UPoseSearchDatabase* Database = PoseSearchColumn->GetDatabase(RowIndex))
55   Возвращает FText::FromString(Database->GetName())
57 Возвращает LOCTEXT("None", "None")
```

<a id="sym-84323"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 64 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202()
```

Лямбда AST · строки 64–199

```
63 Захват лямбды — [Button, Chooser, PoseSearchColumn, RowIndex]
65 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
67 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DatabaseSelection", "Database"))
69 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("None", "None"), LOCTEXT("NoDatabase_Tooltip", "Disable this row to be indexed in any Database"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, Chooser, PoseSearchColumn, RowIndex]() { const FScopedTransaction Transaction(LOCTEXT("Clear Database From Row", "Clear Database")); Chooser->Modify(); Button->SetIsOpen(false); PoseSearchColumn->SwitchDatabase(nullptr, RowIndex); Chooser->PostEditChange(); })))
82 Вызывает MenuBuilder.AddWidget( SNew(SBox) .ToolTipText(LOCTEXT("NewDatabase_Tooltip", "Create a new database used to index this row asset")) [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .HintText(LOCTEXT("NewDatabaseHint", "Enter database name...")) .OnTextCommitted_Lambda([Button, Chooser, PoseSearchColumn, RowIndex](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { Button->SetIsOpen(false); FAssetReferenceFilterContext AssetReferenceFilterContext; UObject* ChooserAsObject = Chooser; AssetReferenceFilterContext.AddReferencingAssets({&ChooserAsObject, 1}); TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr; // picking a schema for the newly created database FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); FAssetPickerConfig AssetPickerConfig; TSharedPtr<SWindow> PickerWindow; UPoseSearchSchema* TargetSchema = nullptr; // The asset picker will only show UPoseSearchSchema(s) AssetPickerConfig.Filter.ClassPaths.Add(UPoseSearchSchema::StaticClass()->GetClassPathName()); AssetPickerConfig.Filter.bRecursiveClasses = true; // The delegate that fires when an asset was selected AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([&PickerWindow, &TargetSchema](const FAssetData& SelectedAsset) { TargetSchema = Cast<UPoseSearchSchema>(SelectedAsset.GetAsset()); PickerWindow->RequestDestroyWindow(); }); // The default view mode should be a list view AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { return !AssetReferenceFilter->PassesFilter(AssetData); } return false; }); PickerWindow = SNew(SWindow) .Title(LOCTEXT("CreateDatabaseOptions", "Pick Database Schema")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]; GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef()); PickerWindow.Reset(); if (TargetSchema) { FName NewDatabaseName = FName(InText.ToString()); UChooserTable* RootChooser = Chooser->GetRootChooser(); if (NewDatabaseName == NAME_None || FindObject<UObject>(Chooser, NewDatabaseName.ToString())) { NewDatabaseName = MakeUniqueObjectName(Chooser, UChooserTable::StaticClass(), NewDatabaseName); } UPoseSearchDatabase* NewDatabase = NewObject<UPoseSearchDatabase>(RootChooser, UPoseSearchDatabase::StaticClass(), NewDatabaseName, RF_Transactional); NewDatabase->Schema = TargetSchema; // KDTree frequently fails in Chooser columns so use Brute Force instead. NewDatabase->PoseSearchMode = EPoseSearchMode::BruteForce; const FScopedTransaction Transaction(LOCTEXT("Assign New Database", "Assign New Database")); RootChooser->Modify(); RootChooser->AddNestedObject(NewDatabase); PoseSearchColumn->SwitchDatabase(NewDatabase, RowIndex); RootChooser->PostEditChange(); } } }) ], LOCTEXT("NewDatabaseLabel", "New"), /*bNoIndent=*/true)
175 Вызывает MenuBuilder.BeginSection("Existing", LOCTEXT("Existing Databases", "Select Existing"))
177 Если (UChooserTable* RootChooser = Chooser->GetRootChooser())
179   Перебор — for (UObject* Object : RootChooser->NestedObjects)
181     Если (UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(Object))
183       Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Database->GetName()), LOCTEXT("AddExistingObjectTooltip", "Add a reference to this existing Database."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, Chooser, PoseSearchColumn, Database, RowIndex]() { const FScopedTransaction Transaction(LOCTEXT("Set Database", "Set Database")); Chooser->Modify(); Button->SetIsOpen(false); PoseSearchColumn->SwitchDatabase(Database, RowIndex); Chooser->PostEditChange(); })))
197 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-84324"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60302

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 74 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60302()
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — [Button, Chooser, PoseSearchColumn, RowIndex]
75 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Clear Database From Row", "Clear Database"));
76 Вызывает Chooser->Modify()
77 Вызывает Button->SetIsOpen(false)
78 Вызывает PoseSearchColumn->SwitchDatabase(nullptr, RowIndex)
79 Вызывает Chooser->PostEditChange()
```

<a id="sym-84325"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60402

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 90 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60402(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 90–168

```
89 Захват лямбды — [Button, Chooser, PoseSearchColumn, RowIndex]
91 Если (InCommitType == ETextCommit::OnEnter)
93   Вызывает Button->SetIsOpen(false)
95   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
96   Объявляет — UObject* ChooserAsObject = Chooser;
97   Вызывает AssetReferenceFilterContext.AddReferencingAssets({&ChooserAsObject, 1})
98   Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
101   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
103   Объявляет — FAssetPickerConfig AssetPickerConfig;
104   Объявляет — TSharedPtr<SWindow> PickerWindow;
105   Объявляет — UPoseSearchSchema* TargetSchema = nullptr;
108   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPoseSearchSchema::StaticClass()->GetClassPathName())
109   Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
112   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([&PickerWindow, &TargetSchema](const FAssetData& SelectedAsset) { TargetSchema = Cast<UPoseSearchSchema>(SelectedAsset.GetAsset()); PickerWindow->RequestDestroyWindow(); })
119   Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
121   Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { return !AssetReferenceFilter->PassesFilter(AssetData); } return false; })
130   Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreateDatabaseOptions", "Pick Database Schema")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
143   Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
144   Вызывает PickerWindow.Reset()
146   Если (TargetSchema)
148     Объявляет — FName NewDatabaseName = FName(InText.ToString());
149     Объявляет — UChooserTable* RootChooser = Chooser->GetRootChooser();
150     Если (NewDatabaseName == NAME_None || FindObject<UObject>(Chooser, NewDatabaseName.ToString()))
152       Записывает в NewDatabaseName значение MakeUniqueObjectName(Chooser, UChooserTable::StaticClass(), NewDatabaseName)
155     Объявляет — UPoseSearchDatabase* NewDatabase = NewObject<UPoseSearchDatabase>(RootChooser, UPoseSearchDatabase::StaticClass(), NewDatabaseName, RF_Transactional);
156     Записывает в NewDatabase->Schema значение TargetSchema
158     Записывает в NewDatabase->PoseSearchMode значение EPoseSearchMode::BruteForce
160     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Assign New Database", "Assign New Database"));
161     Вызывает RootChooser->Modify()
162     Вызывает RootChooser->AddNestedObject(NewDatabase)
164     Вызывает PoseSearchColumn->SwitchDatabase(NewDatabase, RowIndex)
165     Вызывает RootChooser->PostEditChange()
```

<a id="sym-84326"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60402::__anon04e50cf60502

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 113 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60402::__anon04e50cf60502(const FAssetData& SelectedAsset)
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [&PickerWindow, &TargetSchema]
114 Записывает в TargetSchema значение Cast<UPoseSearchSchema>(SelectedAsset.GetAsset())
115 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-84327"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60402::__anon04e50cf60602

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 122 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60402::__anon04e50cf60602(const FAssetData& AssetData)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [AssetReferenceFilter]
123 Если (AssetReferenceFilter.IsValid())
125   Возвращает !AssetReferenceFilter->PassesFilter(AssetData)
127 Возвращает false
```

<a id="sym-84328"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60702

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 185 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60202::__anon04e50cf60702()
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [Button, Chooser, PoseSearchColumn, Database, RowIndex]
186 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Set Database", "Set Database"));
187 Вызывает Chooser->Modify()
188 Вызывает Button->SetIsOpen(false)
189 Вызывает PoseSearchColumn->SwitchDatabase(Database, RowIndex)
190 Вызывает Chooser->PostEditChange()
```

<a id="sym-84329"></a>

## UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60802

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 212 · function

```
UE::PoseSearchEditor::CreatePoseSearchColumnWidget::__anon04e50cf60802()
```

Лямбда AST · строки 212–223

```
211 Захват лямбды — [PoseSearchColumn, RowIndex]
214 Если (UPoseSearchDatabase* Database = PoseSearchColumn->GetDatabase(RowIndex))
216   Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
218     Вызывает AssetEditorSS->OpenEditorForAsset(Database)
222 Возвращает FReply::Handled()
```

<a id="sym-84330"></a>

## UE::PoseSearchEditor::RegisterPoseSearchChooserWidgets

Plugins/Animation/PoseSearch/Source/Editor/Private/Chooser/PoseSearchColumnEditor.cpp, строка 228 · function

```
void UE::PoseSearchEditor::RegisterPoseSearchChooserWidgets()
```

AST · строки 228–231

```
230 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FPoseSearchColumn::StaticStruct(), CreatePoseSearchColumnWidget)
```

<a id="sym-84331"></a>

## UE::PoseSearch::GetAssetColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.cpp, строка 13 · function

```
FLinearColor UE::PoseSearch::GetAssetColor()
```

AST · строки 13–17

```
15 Объявляет — static const FLinearColor AssetColor(FColor(29, 96, 125));
16 Возвращает AssetColor
```

<a id="sym-84332"></a>

## UE::PoseSearch::GetAssetCategories

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.cpp, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UE::PoseSearch::GetAssetCategories()
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, NSLOCTEXT("PoseSearchAssetDefinition", "PoseSearchAssetDefinitionMenu", "Motion Matching")) };
22 Возвращает Categories
```

<a id="sym-84333"></a>

## UE::PoseSearch::LoadThumbnailInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.cpp, строка 25 · function

```
UThumbnailInfo * UE::PoseSearch::LoadThumbnailInfo(const FAssetData & InAssetData)
```

AST · строки 25–28

```
27 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-84334"></a>

## UAssetDefinition_PoseSearchDatabase::OpenAssets

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.cpp, строка 32 · function

```
EAssetCommandResult UAssetDefinition_PoseSearchDatabase::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 32–48

```
34 Объявляет — using namespace UE::PoseSearch;
36 Объявляет — TArray<UPoseSearchDatabase*> Objects = OpenArgs.LoadObjects<UPoseSearchDatabase>();
37 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
38 Перебор — for (UPoseSearchDatabase* Database : Objects)
40   Если (Database)
42     Объявляет — TSharedRef<FDatabaseEditor> NewEditor(new FDatabaseEditor());
43     Вызывает NewEditor->InitAssetEditor(Mode, OpenArgs.ToolkitHost, Database)
47 Возвращает EAssetCommandResult::Handled
```

<a id="sym-84335"></a>

## UAssetDefinition_PoseSearchInteractionAsset::OpenAssets

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.cpp, строка 50 · function

```
EAssetCommandResult UAssetDefinition_PoseSearchInteractionAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 50–66

```
52 Объявляет — using namespace UE::PoseSearch;
54 Объявляет — TArray<UPoseSearchInteractionAsset*> Objects = OpenArgs.LoadObjects<UPoseSearchInteractionAsset>();
55 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
56 Перебор — for (UPoseSearchInteractionAsset* InteractionAsset : Objects)
58   Если (InteractionAsset)
60     Объявляет — TSharedRef<FInteractionAssetEditor> NewEditor(new FInteractionAssetEditor());
61     Вызывает NewEditor->InitAssetEditor(Mode, OpenArgs.ToolkitHost, InteractionAsset)
65 Возвращает EAssetCommandResult::Handled
```

<a id="sym-84336"></a>

## UE::PoseSearch::GetAssetColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 14 · prototype

```
FLinearColor UE::PoseSearch::GetAssetColor()
```

[Разбор связанной реализации](symbols-0085.md#sym-84331)

<a id="sym-84337"></a>

## UE::PoseSearch::GetAssetCategories

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 15 · prototype

```
TConstArrayView<FAssetCategoryPath> UE::PoseSearch::GetAssetCategories()
```

[Разбор связанной реализации](symbols-0085.md#sym-84332)

<a id="sym-84338"></a>

## UE::PoseSearch::LoadThumbnailInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 16 · prototype

```
UThumbnailInfo * UE::PoseSearch::LoadThumbnailInfo(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84333)

<a id="sym-84339"></a>

## UAssetDefinition_PoseSearchDatabase::GetAssetColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 25 · function

```
FLinearColor UAssetDefinition_PoseSearchDatabase::GetAssetColor() const
```

Возвращает результат UE::PoseSearch::GetAssetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает UE::PoseSearch::GetAssetColor()
```

<a id="sym-84340"></a>

## UAssetDefinition_PoseSearchDatabase::GetAssetCategories

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PoseSearchDatabase::GetAssetCategories() const
```

Возвращает результат UE::PoseSearch::GetAssetCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает UE::PoseSearch::GetAssetCategories()
```

<a id="sym-84341"></a>

## UAssetDefinition_PoseSearchDatabase::LoadThumbnailInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 27 · function

```
UThumbnailInfo * UAssetDefinition_PoseSearchDatabase::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

Возвращает результат UE::PoseSearch::LoadThumbnailInfo с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает UE::PoseSearch::LoadThumbnailInfo(InAssetData)
```

<a id="sym-84342"></a>

## UAssetDefinition_PoseSearchDatabase::GetAssetDisplayName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 29 · function

```
FText UAssetDefinition_PoseSearchDatabase::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PoseSearchAssetDefinition", "DisplayName_UPoseSearchDatabase", "Pose Search Database". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PoseSearchAssetDefinition", "DisplayName_UPoseSearchDatabase", "Pose Search Database")
```

<a id="sym-84343"></a>

## UAssetDefinition_PoseSearchDatabase::GetAssetClass

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 30 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PoseSearchDatabase::GetAssetClass() const
```

Возвращает результат UPoseSearchDatabase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает UPoseSearchDatabase::StaticClass()
```

<a id="sym-84344"></a>

## UAssetDefinition_PoseSearchDatabase::OpenAssets

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_PoseSearchDatabase::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84334)

<a id="sym-84345"></a>

## UAssetDefinition_PoseSearchSchema::GetAssetColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 40 · function

```
FLinearColor UAssetDefinition_PoseSearchSchema::GetAssetColor() const
```

Возвращает результат UE::PoseSearch::GetAssetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает UE::PoseSearch::GetAssetColor()
```

<a id="sym-84346"></a>

## UAssetDefinition_PoseSearchSchema::GetAssetCategories

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 41 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PoseSearchSchema::GetAssetCategories() const
```

Возвращает результат UE::PoseSearch::GetAssetCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает UE::PoseSearch::GetAssetCategories()
```

<a id="sym-84347"></a>

## UAssetDefinition_PoseSearchSchema::LoadThumbnailInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 42 · function

```
UThumbnailInfo * UAssetDefinition_PoseSearchSchema::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

Возвращает результат UE::PoseSearch::LoadThumbnailInfo с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает UE::PoseSearch::LoadThumbnailInfo(InAssetData)
```

<a id="sym-84348"></a>

## UAssetDefinition_PoseSearchSchema::GetAssetDisplayName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 44 · function

```
FText UAssetDefinition_PoseSearchSchema::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PoseSearchAssetDefinition", "DisplayName_UPoseSearchSchema", "Pose Search Schema". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает NSLOCTEXT("PoseSearchAssetDefinition", "DisplayName_UPoseSearchSchema", "Pose Search Schema")
```

<a id="sym-84349"></a>

## UAssetDefinition_PoseSearchSchema::GetAssetClass

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 45 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PoseSearchSchema::GetAssetClass() const
```

Возвращает результат UPoseSearchSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает UPoseSearchSchema::StaticClass()
```

<a id="sym-84350"></a>

## UAssetDefinition_PoseSearchNormalizationSet::GetAssetColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 54 · function

```
FLinearColor UAssetDefinition_PoseSearchNormalizationSet::GetAssetColor() const
```

Возвращает результат UE::PoseSearch::GetAssetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает UE::PoseSearch::GetAssetColor()
```

<a id="sym-84351"></a>

## UAssetDefinition_PoseSearchNormalizationSet::GetAssetCategories

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 55 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PoseSearchNormalizationSet::GetAssetCategories() const
```

Возвращает результат UE::PoseSearch::GetAssetCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает UE::PoseSearch::GetAssetCategories()
```

<a id="sym-84352"></a>

## UAssetDefinition_PoseSearchNormalizationSet::LoadThumbnailInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 56 · function

```
UThumbnailInfo * UAssetDefinition_PoseSearchNormalizationSet::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

Возвращает результат UE::PoseSearch::LoadThumbnailInfo с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает UE::PoseSearch::LoadThumbnailInfo(InAssetData)
```

<a id="sym-84353"></a>

## UAssetDefinition_PoseSearchNormalizationSet::GetAssetDisplayName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 58 · function

```
FText UAssetDefinition_PoseSearchNormalizationSet::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PoseSearchAssetDefinition", "DisplayName_UPoseSearchNormalizationSet", "Pose Search Normalization Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает NSLOCTEXT("PoseSearchAssetDefinition", "DisplayName_UPoseSearchNormalizationSet", "Pose Search Normalization Set")
```

<a id="sym-84354"></a>

## UAssetDefinition_PoseSearchNormalizationSet::GetAssetClass

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 59 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PoseSearchNormalizationSet::GetAssetClass() const
```

Возвращает результат UPoseSearchNormalizationSet::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает UPoseSearchNormalizationSet::StaticClass()
```

<a id="sym-84355"></a>

## UAssetDefinition_PoseSearchInteractionAsset::GetAssetColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 68 · function

```
FLinearColor UAssetDefinition_PoseSearchInteractionAsset::GetAssetColor() const
```

Возвращает результат UE::PoseSearch::GetAssetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает UE::PoseSearch::GetAssetColor()
```

<a id="sym-84356"></a>

## UAssetDefinition_PoseSearchInteractionAsset::GetAssetCategories

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 69 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PoseSearchInteractionAsset::GetAssetCategories() const
```

Возвращает результат UE::PoseSearch::GetAssetCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает UE::PoseSearch::GetAssetCategories()
```

<a id="sym-84357"></a>

## UAssetDefinition_PoseSearchInteractionAsset::LoadThumbnailInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 70 · function

```
UThumbnailInfo * UAssetDefinition_PoseSearchInteractionAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

Возвращает результат UE::PoseSearch::LoadThumbnailInfo с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает UE::PoseSearch::LoadThumbnailInfo(InAssetData)
```

<a id="sym-84358"></a>

## UAssetDefinition_PoseSearchInteractionAsset::GetAssetDisplayName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 72 · function

```
FText UAssetDefinition_PoseSearchInteractionAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PoseSearchInteractionAssetDefinition", "DisplayName_PoseSearchInteractionAsset", "Pose Search Interaction Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает NSLOCTEXT("PoseSearchInteractionAssetDefinition", "DisplayName_PoseSearchInteractionAsset", "Pose Search Interaction Asset")
```

<a id="sym-84359"></a>

## UAssetDefinition_PoseSearchInteractionAsset::GetAssetClass

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 73 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PoseSearchInteractionAsset::GetAssetClass() const
```

Возвращает результат UPoseSearchInteractionAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает UPoseSearchInteractionAsset::StaticClass()
```

<a id="sym-84360"></a>

## UAssetDefinition_PoseSearchInteractionAsset::OpenAssets

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchAssetDefinitions.h, строка 74 · prototype

```
EAssetCommandResult UAssetDefinition_PoseSearchInteractionAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84335)

<a id="sym-84361"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeHeader

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 42 · function

```
void FPoseSearchColumnRowReflectionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 42–48

```
44 Операция — HeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-84362"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeChildren

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 50 · function

```
void FPoseSearchColumnRowReflectionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 50–148

```
52 Объявляет — TSharedPtr<IPropertyHandle> DataHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchColumnRow, Data));
53 Объявляет — TSharedPtr<IPropertyHandle> DatabaseHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchColumnRow, Database));
54 Объявляет — TSharedPtr<IPropertyHandle> RootChooserHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchColumnRowReflection, RootChooser));
56 Если (DataHandle.IsValid())
58   Вызывает StructBuilder.AddProperty(DataHandle.ToSharedRef())
63 Если (DatabaseHandle.IsValid())
65   Операция — StructBuilder.AddProperty(DatabaseHandle.ToSharedRef()).CustomWidget() .NameContent() [ DatabaseHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .ContentPadding(FMargin(2.f, 0.f)) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([DatabaseHandle]() { UObject* DatabaseObj = nullptr; const FPropertyAccess::Result Result = DatabaseHandle->GetValue(DatabaseObj); if (Result == FPropertyAccess::MultipleValues) { return LOCTEXT("MultipleValuesText", "Multiple Values"); } if (Result == FPropertyAccess::Success) { if (const UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(DatabaseObj)) { return FText::FromName(Database->GetFName()); } } return LOCTEXT("None", "None"); }) ] .OnGetMenuContent_Lambda([DatabaseHandle, RootChooserHandle]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection(NAME_None, LOCTEXT("DatabaseSelection", "Database")); // "None" entry to clear the selection MenuBuilder.AddMenuEntry( LOCTEXT("None", "None"), LOCTEXT("NoneDatabase_Tooltip", "Remove the database assignment for this row"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DatabaseHandle]() { const FScopedTransaction Transaction(LOCTEXT("ClearDatabase", "Clear Database")); DatabaseHandle->SetValue((UObject*)nullptr); })) ); // One entry per UPoseSearchDatabase in RootChooser->NestedObjects if (RootChooserHandle.IsValid()) { UObject* ChooserObj = nullptr; if (RootChooserHandle->GetValue(ChooserObj) == FPropertyAccess::Success) { if (const UChooserTable* RootChooser = Cast<UChooserTable>(ChooserObj)) { for (UObject* NestedObject : RootChooser->NestedObjects) { if (UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(NestedObject)) { MenuBuilder.AddMenuEntry( FText::FromName(Database->GetFName()), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DatabaseHandle, Database]() { const FScopedTransaction Transaction(LOCTEXT("SetDatabase", "Set Database")); DatabaseHandle->SetValue(Database); })) ); } } } } } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) ]
```

<a id="sym-84363"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 79 · function

```
FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380102()
```

Лямбда AST · строки 79–96

```
78 Захват лямбды — [DatabaseHandle]
80 Объявляет — UObject* DatabaseObj = nullptr;
81 Объявляет — const FPropertyAccess::Result Result = DatabaseHandle->GetValue(DatabaseObj);
82 Если (Result == FPropertyAccess::MultipleValues)
84   Возвращает LOCTEXT("MultipleValuesText", "Multiple Values")
87 Если (Result == FPropertyAccess::Success)
89   Если (const UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(DatabaseObj))
91     Возвращает FText::FromName(Database->GetFName())
95 Возвращает LOCTEXT("None", "None")
```

<a id="sym-84364"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 99 · function

```
FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380202()
```

Лямбда AST · строки 99–145

```
98 Захват лямбды — [DatabaseHandle, RootChooserHandle]
100 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
101 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DatabaseSelection", "Database"))
104 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("None", "None"), LOCTEXT("NoneDatabase_Tooltip", "Remove the database assignment for this row"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DatabaseHandle]() { const FScopedTransaction Transaction(LOCTEXT("ClearDatabase", "Clear Database")); DatabaseHandle->SetValue((UObject*)nullptr); })) )
116 Если (RootChooserHandle.IsValid())
118   Объявляет — UObject* ChooserObj = nullptr;
119   Если (RootChooserHandle->GetValue(ChooserObj) == FPropertyAccess::Success)
121     Если (const UChooserTable* RootChooser = Cast<UChooserTable>(ChooserObj))
123       Перебор — for (UObject* NestedObject : RootChooser->NestedObjects)
125         Если (UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(NestedObject))
127           Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Database->GetFName()), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DatabaseHandle, Database]() { const FScopedTransaction Transaction(LOCTEXT("SetDatabase", "Set Database")); DatabaseHandle->SetValue(Database); })) )
143 Вызывает MenuBuilder.EndSection()
144 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-84365"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380202::__anon7603e1380302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 109 · function

```
FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380202::__anon7603e1380302()
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [DatabaseHandle]
110 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ClearDatabase", "Clear Database"));
111 Вызывает DatabaseHandle->SetValue((UObject*)nullptr)
```

<a id="sym-84366"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380202::__anon7603e1380402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 132 · function

```
FPoseSearchColumnRowReflectionCustomization::CustomizeChildren::__anon7603e1380202::__anon7603e1380402()
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [DatabaseHandle, Database]
133 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetDatabase", "Set Database"));
134 Вызывает DatabaseHandle->SetValue(Database)
```

<a id="sym-84367"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::CustomizeHeader

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 150 · function

```
void FPoseSearchDatabaseAnimationAssetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 150–178

```
152 Объявляет — FText SequenceNameText;
154 Объявляет — TArray<UObject*> Objects;
155 Вызывает InStructPropertyHandle->GetOuterObjects(Objects)
157 Если (Objects.Num() == 1)
159   Объявляет — FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = (FPoseSearchDatabaseAnimationAsset*)InStructPropertyHandle->GetValueBaseAddress((uint8*)Objects[0]);
160   Вызывает check(DatabaseAnimationAsset)
162   Если (const UObject* AnimationAsset = DatabaseAnimationAsset->GetAnimationAsset())
164     Записывает в SequenceNameText значение FText::FromName(AnimationAsset->GetFName())
166   Иначе
168     Записывает в SequenceNameText значение LOCTEXT("NewDatabaseAnimationAssetLabel", "New Animation Asset")
172 Операция — HeaderRow .NameContent() [ SNew(STextBlock) .Text(SequenceNameText) ]
```

<a id="sym-84368"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 180 · function

```
void FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 180–308

```
182 Объявляет — uint32 NumChildren;
183 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
185 Объявляет — TSharedPtr<IPropertyHandle> bEnabledHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, bEnabled));
186 Объявляет — TSharedPtr<IPropertyHandle> bDisableReselectionHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, bDisableReselection));
187 Объявляет — TSharedPtr<IPropertyHandle> MirrorOptionHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, MirrorOption));
188 Объявляет — TSharedPtr<IPropertyHandle> BranchInIdHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, BranchInId));
190 Объявляет — TSharedPtr<IPropertyHandle> AnimAssetHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, AnimAsset));
191 Объявляет — TSharedPtr<IPropertyHandle> bUseSingleSampleHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, bUseSingleSample));
192 Объявляет — TSharedPtr<IPropertyHandle> bUseGridForSamplingHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, bUseGridForSampling));
193 Объявляет — TSharedPtr<IPropertyHandle> NumberOfHorizontalSamplesHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, NumberOfHorizontalSamples));
194 Объявляет — TSharedPtr<IPropertyHandle> NumberOfVerticalSamplesHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, NumberOfVerticalSamples));
195 Объявляет — TSharedPtr<IPropertyHandle> BlendParamXHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, BlendParamX));
196 Объявляет — TSharedPtr<IPropertyHandle> BlendParamYHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, BlendParamY));
197 Объявляет — TSharedPtr<IPropertyHandle> SamplingRangeHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPoseSearchDatabaseAnimationAsset, SamplingRange));
199 Объявляет — const bool bIsPoseSearchDatabaseAnimationAssetLayoutValid = NumChildren == 12 && bEnabledHandle.IsValid() && bDisableReselectionHandle.IsValid() && MirrorOptionHandle.IsValid() && BranchInIdHandle.IsValid() && AnimAssetHandle.IsValid() && bUseSingleSampleHandle.IsValid() && bUseGridForSamplingHandle.IsValid() && NumberOfHorizontalSamplesHandle.IsValid() && NumberOfVerticalSamplesHandle.IsValid() && BlendParamXHandle.IsValid() && BlendParamYHandle.IsValid() && SamplingRangeHandle.IsValid();
215 Если (!ensure(bIsPoseSearchDatabaseAnimationAssetLayoutValid))
217   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
219     Вызывает StructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
221   Завершает вызов без значения
225 Вызывает StructBuilder.AddProperty(AnimAssetHandle.ToSharedRef())
226 Вызывает StructBuilder.AddProperty(bEnabledHandle.ToSharedRef())
227 Вызывает StructBuilder.AddProperty(SamplingRangeHandle.ToSharedRef())
228 Вызывает StructBuilder.AddProperty(bDisableReselectionHandle.ToSharedRef())
229 Вызывает StructBuilder.AddProperty(MirrorOptionHandle.ToSharedRef())
230 Вызывает StructBuilder.AddProperty(BranchInIdHandle.ToSharedRef())
232 Объявляет — UObject* AnimAsset = nullptr;
233 Объявляет — const FPropertyAccess::Result AnimAssetGetValueResult = AnimAssetHandle->GetValue(AnimAsset);
234 Если (AnimAssetGetValueResult == FPropertyAccess::Success && AnimAsset)
236   Если (AnimAsset->IsA<UBlendSpace>())
238     Вызывает StructBuilder.AddProperty(bUseSingleSampleHandle.ToSharedRef())
239     Вызывает StructBuilder.AddProperty(bUseGridForSamplingHandle.ToSharedRef())
240     Вызывает StructBuilder.AddProperty(NumberOfHorizontalSamplesHandle.ToSharedRef())
241     Вызывает StructBuilder.AddProperty(NumberOfVerticalSamplesHandle.ToSharedRef())
242     Вызывает StructBuilder.AddProperty(BlendParamXHandle.ToSharedRef())
243     Вызывает StructBuilder.AddProperty(BlendParamYHandle.ToSharedRef())
245   Иначе
245     Если (AnimAsset->IsA<UMultiAnimAsset>())
247       Вызывает StructBuilder.AddProperty(NumberOfHorizontalSamplesHandle.ToSharedRef())
248       Вызывает StructBuilder.AddProperty(NumberOfVerticalSamplesHandle.ToSharedRef())
251 Иначе
251   Если (FPropertyAccess::MultipleValues == AnimAssetGetValueResult)
253     Вызывает StructBuilder.AddProperty(bUseSingleSampleHandle.ToSharedRef())
254     Вызывает StructBuilder.AddProperty(bUseGridForSamplingHandle.ToSharedRef())
255     Вызывает StructBuilder.AddProperty(NumberOfHorizontalSamplesHandle.ToSharedRef())
256     Вызывает StructBuilder.AddProperty(NumberOfVerticalSamplesHandle.ToSharedRef())
257     Вызывает StructBuilder.AddProperty(BlendParamXHandle.ToSharedRef())
258     Вызывает StructBuilder.AddProperty(BlendParamYHandle.ToSharedRef())
261 Объявляет — FFloatInterval SamplingRange = FFloatInterval(0.f, 0.f);
262 Объявляет — void* StructData = nullptr;
263 Объявляет — const FPropertyAccess::Result SamplingRangeGetValueResult = SamplingRangeHandle->GetValueData(StructData);
264 Если (SamplingRangeGetValueResult == FPropertyAccess::Success && StructData)
266   Записывает в SamplingRange значение *static_cast<FFloatInterval*>(StructData)
270 Объявляет — const bool bLooping = FPoseSearchDatabaseAnimationAsset::IsLooping(AnimAsset, SamplingRange);
271 Операция — StructBuilder.AddProperty(InStructPropertyHandle).CustomWidget() .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget( LOCTEXT("FPoseSearchDatabaseAnimationAssetCustomizationLoopingLabel", "Looping"), LOCTEXT("FPoseSearchDatabaseAnimationAssetCustomizationLoopingTooltip", "Is this animation set as looping? If you want to change this you need to change it in the animation asset. Changing the sampling range will disable looping") ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([bLooping]() { return bLooping ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .IsEnabled(false) ]
290 Объявляет — const bool bHasRootMotion = FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled(AnimAsset);
291 Операция — StructBuilder.AddProperty(InStructPropertyHandle).CustomWidget() .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget( LOCTEXT("FPoseSearchDatabaseAnimationAssetCustomizationHasRootMotionLabel", "HasRootMotion"), LOCTEXT("FPoseSearchDatabaseAnimationAssetCustomizationHasRootMotionTooltip", "Does this animation have root motion enabled ? If you want to change this you need to change it in the animation asset.") ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([bHasRootMotion]() { return bHasRootMotion ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .IsEnabled(false) ]
```

<a id="sym-84369"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren::__anon7603e1380502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 283 · function

```
FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren::__anon7603e1380502()
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [bLooping]
284 Возвращает bLooping ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84370"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren::__anon7603e1380602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchCustomization.cpp, строка 303 · function

```
FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren::__anon7603e1380602()
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [bHasRootMotion]
304 Возвращает bHasRootMotion ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84371"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.cpp, строка 28 · function

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::Construct(const FArguments & InArgs,TSharedPtr<FDatabaseViewModel> InViewModel)
```

AST · строки 28–46

```
30 Записывает в DatabaseViewModel значение InViewModel
32 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(AssetBrowserBox, SBox) ] ]
42 Объявляет — const FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate OnPropertyChangedDelegate = FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate::CreateRaw(this, &SPoseSearchDatabaseAssetBrowser::OnObjectPropertyChanged);
43 Записывает в OnPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.Add(OnPropertyChangedDelegate)
45 Вызывает RefreshView()
```

<a id="sym-84372"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::RefreshView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.cpp, строка 48 · function

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::RefreshView()
```

AST · строки 48–84

```
50 Объявляет — FAssetPickerConfig AssetPickerConfig;
52 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimationAsset::StaticClass()->GetClassPathName())
53 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMultiAnimAsset::StaticClass()->GetClassPathName())
54 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
56 Записывает в AssetPickerConfig.bAddFilterUI значение true
57 Записывает в AssetPickerConfig.bAllowNullSelection значение false
58 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
59 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
60 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
61 Записывает в AssetPickerConfig.InitialThumbnailSize значение EThumbnailSize::Small
62 Вызывает AssetPickerConfig.RefreshAssetViewDelegates.Add(&RefreshAssetViewDelegate)
63 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SPoseSearchDatabaseAssetBrowser::OnShouldFilterAsset)
64 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetSelected::CreateSP(this, &SPoseSearchDatabaseAssetBrowser::OnAssetDoubleClicked)
65 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoAssets_Warning", "No Assets found. No compatible assets with the database's schema where found. Ensure your assets' skeleton matches a skeleton from the database's schema.")
66 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение true
69 Объявляет — const UObject* AnimSequenceDefaultObject = UAnimSequence::StaticClass()->GetDefaultObject();
70 Объявляет — FAssetRegistryTagsContextData TagsContext(AnimSequenceDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
71 Вызывает AnimSequenceDefaultObject->GetAssetRegistryTags(TagsContext)
72 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
74   Вызывает AssetPickerConfig.HiddenColumnNames.Add(TagPair.Key.ToString())
78 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
79 Вызывает AssetPickerConfig.HiddenColumnNames.Add(ContentBrowserItemAttributes::ItemDiskSize.ToString())
80 Вызывает AssetPickerConfig.HiddenColumnNames.Add(ContentBrowserItemAttributes::VirtualizedData.ToString())
82 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
83 Вызывает AssetBrowserBox->SetContent(ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig))
```

<a id="sym-84373"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::~SPoseSearchDatabaseAssetBrowser

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.cpp, строка 86 · function

```
UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::~SPoseSearchDatabaseAssetBrowser()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.Remove с аргументами OnPropertyChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 86–90

```
89 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPropertyChangedHandle)
```

<a id="sym-84374"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnAssetDoubleClicked

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.cpp, строка 92 · function

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

AST · строки 92–101

```
94 Если (const UObject* Asset = AssetData.GetAsset())
96   Если (Cast<UAnimationAsset>(Asset) || Cast<UMultiAnimAsset>(Asset))
98     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Asset)
```

<a id="sym-84375"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnShouldFilterAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.cpp, строка 103 · function

```
bool UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 103–107

```
105 Объявляет — const bool bIsAssetCompatibleWithDatabase = DatabaseViewModel && FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase(DatabaseViewModel->GetPoseSearchDatabase(), AssetData);
106 Возвращает !bIsAssetCompatibleWithDatabase
```

<a id="sym-84376"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnObjectPropertyChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.cpp, строка 109 · function

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 109–121

```
111 Если (DatabaseViewModel && InObject)
113   Объявляет — const UPoseSearchDatabase* Database = DatabaseViewModel->GetPoseSearchDatabase();
114   Если ((Database != nullptr && (Database == InObject || Database->Schema == InObject)) || InObject->GetClass()->IsChildOf(UAnimationAsset::StaticClass()) || InObject->GetClass()->IsChildOf(UMultiAnimAsset::StaticClass()))
118     Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
```

<a id="sym-84377"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 19 · function

```
UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::SLATE_BEGIN_ARGS(SPoseSearchDatabaseAssetBrowser)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-84378"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 20 · prototype

```
UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-84379"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 22 · prototype

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::Construct(const FArguments & InArgs,TSharedPtr<FDatabaseViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-0085.md#sym-84371)

<a id="sym-84380"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::RefreshView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 24 · prototype

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::RefreshView()
```

[Разбор связанной реализации](symbols-0085.md#sym-84372)

<a id="sym-84381"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnAssetDoubleClicked

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 32 · prototype

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84374)

<a id="sym-84382"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnShouldFilterAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 33 · prototype

```
bool UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84375)

<a id="sym-84383"></a>

## UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnObjectPropertyChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetBrowser.h, строка 41 · prototype

```
void UE::PoseSearch::SPoseSearchDatabaseAssetBrowser::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84376)

<a id="sym-84384"></a>

## UE::PoseSearch::GetWarningsForDatabaseAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 43 · function

```
FText UE::PoseSearch::GetWarningsForDatabaseAsset(const FPoseSearchDatabaseAnimationAssetBase & InDatabaseAsset,const UPoseSearchDatabase & InDatabase)
```

AST · строки 43–121

```
45 Если (InDatabaseAsset.GetAnimationAsset() == nullptr)
47   Возвращает LOCTEXT("ErrorNoAsset", "No asset has been selected.")
50 Если (!InDatabaseAsset.IsSkeletonCompatible(InDatabase.Schema))
52   Возвращает FText::Format(LOCTEXT("ErrorIncompatibleSkeleton", "{0}'s skeleton is not compatible with the schema's skeleton(s)."), FText::FromString(InDatabaseAsset.GetName()))
55 Если (!InDatabaseAsset.IsMirrorOptionCompatible(InDatabase.Schema))
57   Возвращает FText::Format(LOCTEXT("ErrorIncompatibleMirrorOption", "{0}'s MirrorOption is not compatible with the schema's MirrorDataTable(s)."), FText::FromString(InDatabaseAsset.GetName()))
60 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(InDatabaseAsset.GetAnimationAsset()))
62   Если (!BlendSpace->bShouldMatchSyncPhases)
64     Возвращает FText::Format(LOCTEXT("ErrorMissingSyncPhaseMatch", "{0}'s bShouldMatchSyncPhases flag is not enabled. This is required for properly pose matching blendspaces."), FText::FromString(InDatabaseAsset.GetName()))
67   Объявляет — const TConstArrayView<FBlendSample> BlendSamples = BlendSpace->GetBlendSamples();
68   Цикл — for (int i = 0; i < BlendSamples.Num() - 1; ++i)
70     Объявляет — const FBlendSample& CurrSample = BlendSamples[i];
71     Объявляет — const FBlendSample& NextSample = BlendSamples[i + 1];
73     Если (CurrSample.Animation && NextSample.Animation)
75       Объявляет — bool bWarning = false;
77       Если (CurrSample.Animation->AuthoredSyncMarkers.Num() == NextSample.Animation->AuthoredSyncMarkers.Num())
79         Цикл — for (int j = 0; j < CurrSample.Animation->AuthoredSyncMarkers.Num(); ++j)
81           Если (CurrSample.Animation->AuthoredSyncMarkers[j].MarkerName != NextSample.Animation->AuthoredSyncMarkers[j].MarkerName)
83             Записывает в bWarning значение true
84             Выходит из ближайшего цикла или switch — break;
88       Иначе
90         Записывает в bWarning значение true
93       Если (bWarning)
95         Возвращает FText::Format(LOCTEXT("ErrorDifferentNumOfSyncMarkers", "{0}'s samples don't share the same layout of sync markers. This is required for properly pose matching blendspaces."), FText::FromString(InDatabaseAsset.GetName()))
101 Если (const UObject* ThisAnimAsset = InDatabaseAsset.GetAnimationAsset())
103   Объявляет — const EPoseSearchMirrorOption ThisMirrorOption = InDatabaseAsset.GetMirrorOption();
104   Объявляет — const FFloatInterval ThisSamplingRange = InDatabaseAsset.GetSamplingRange();
105   Объявляет — const int32 NumAssets = InDatabase.GetNumAnimationAssets();
106   Цикл — for (int32 OtherIdx = 0; OtherIdx < NumAssets; ++OtherIdx)
108     Объявляет — const FPoseSearchDatabaseAnimationAsset* Other = InDatabase.GetDatabaseAnimationAsset(OtherIdx);
109     Если (Other && static_cast<const FPoseSearchDatabaseAnimationAssetBase*>(Other) != &InDatabaseAsset && Other->GetAnimationAsset() == ThisAnimAsset && Other->GetMirrorOption() == ThisMirrorOption && Other->GetSamplingRange() == ThisSamplingRange)
115       Возвращает FText::Format(LOCTEXT("ErrorDuplicateAnimationAsset", "{0} duplicates another entry with the same animation asset, mirror option, and sampling range."), FText::FromString(InDatabaseAsset.GetName()))
120 Возвращает FText::GetEmpty()
```

<a id="sym-84385"></a>

## UE::PoseSearch::SMirrorTypeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 126 · function

```
UE::PoseSearch::SMirrorTypeWidget::SLATE_BEGIN_ARGS(SMirrorTypeWidget)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-84386"></a>

## UE::PoseSearch::SMirrorTypeWidget::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 130 · function

```
void UE::PoseSearch::SMirrorTypeWidget::Construct(const FArguments & InArgs,const TWeakPtr<FDatabaseAssetTreeNode> & InAssetTreeNode,const TWeakPtr<SDatabaseAssetTree> & InAssetTree,const TWeakPtr<FDatabaseViewModel> & InViewModel)
```

AST · строки 130–151

```
132 Записывает в WeakAssetTreeNode значение InAssetTreeNode
133 Записывает в SkeletonView значение InAssetTree
134 Записывает в EditorViewModel значение InViewModel
136 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image(this, &SMirrorTypeWidget::GetBackgroundImage) ] +SOverlay::Slot() [ SNew(SImage) .Image(this, &SMirrorTypeWidget::GetMirrorOptionSlateBrush) .ToolTipText(this, &SMirrorTypeWidget::GetMirrorOptionToolTip) ] ]
```

<a id="sym-84387"></a>

## UE::PoseSearch::SMirrorTypeWidget::OnMouseButtonDoubleClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 153 · function

```
FReply UE::PoseSearch::SMirrorTypeWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-84388"></a>

## UE::PoseSearch::SMirrorTypeWidget::OnMouseButtonDown

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 158 · function

```
FReply UE::PoseSearch::SMirrorTypeWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 158–193

```
160 Объявляет — const TSharedPtr<FDatabaseAssetTreeNode> ThisNode = WeakAssetTreeNode.Pin();
161 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
162 Объявляет — const TSharedPtr<SDatabaseAssetTree> SkeletonViewPtr = SkeletonView.Pin();
164 Если (ThisNode && ViewModel && SkeletonViewPtr && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
166   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = SkeletonViewPtr->GetSelectedNodes();
167   Если (!SelectedNodes.Contains(ThisNode))
169     Записывает в SelectedNodes значение { ThisNode }
172   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnClickEditMirrorOptionPoseSearchDatabase", "Edit Mirror Option"));
175   Объявляет — static const TArray<EPoseSearchMirrorOption> OptionArray = { EPoseSearchMirrorOption::UnmirroredOnly, EPoseSearchMirrorOption::MirroredOnly, EPoseSearchMirrorOption::UnmirroredAndMirrored };
176   Объявляет — const EPoseSearchMirrorOption NextOption = OptionArray[(static_cast<int32>(ViewModel->GetMirrorOption(ThisNode->SourceAssetIdx)) + 1) % OptionArray.Num()];
178   Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& Node : SelectedNodes)
180     Если (Node->SourceAssetIdx != INDEX_NONE)
182       Вызывает ViewModel->SetMirrorOption(Node->SourceAssetIdx, NextOption)
186   Вызывает SkeletonViewPtr->RefreshTreeView(false, true)
187   Вызывает ViewModel->BuildSearchIndex()
189   Возвращает FReply::Handled()
192 Возвращает FReply::Unhandled()
```

<a id="sym-84389"></a>

## UE::PoseSearch::SMirrorTypeWidget::GetBackgroundImage

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 195 · function

```
const FSlateBrush * UE::PoseSearch::SMirrorTypeWidget::GetBackgroundImage() const
```

AST · строки 195–200

```
197 Объявляет — const FCheckBoxStyle& Style = FCoreStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Checkbox");
199 Возвращает IsHovered() ? &Style.BackgroundHoveredImage : &Style.BackgroundImage
```

<a id="sym-84390"></a>

## UE::PoseSearch::SMirrorTypeWidget::GetMirrorOptionToolTip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 202 · function

```
FText UE::PoseSearch::SMirrorTypeWidget::GetMirrorOptionToolTip() const
```

AST · строки 202–212

```
204 Объявляет — const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin();
206 Объявляет — FString TooltipString;
208 Вызывает TooltipString.Append(LOCTEXT("ToolTipMirrorOption", "Mirror Option: ").ToString())
209 Вызывает TooltipString.Append(AssetTreeNode ? UEnum::GetDisplayValueAsText(AssetTreeNode->GetMirrorOption()).ToString() : LOCTEXT("ToolTipMirrorOption_Invalid", "Invalid").ToString())
211 Возвращает FText::FromString(TooltipString)
```

<a id="sym-84391"></a>

## UE::PoseSearch::SMirrorTypeWidget::GetMirrorOptionSlateBrush

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 214 · function

```
const FSlateBrush * UE::PoseSearch::SMirrorTypeWidget::GetMirrorOptionSlateBrush() const
```

AST · строки 214–232

```
216 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
218   Выбор ветви — switch (AssetTreeNode->GetMirrorOption())
220     Ветка EPoseSearchMirrorOption::UnmirroredOnly
221       Возвращает FAppStyle::Get().GetBrush("GraphEditor.AlignNodesRight")
223     Ветка EPoseSearchMirrorOption::MirroredOnly
224       Возвращает FAppStyle::Get().GetBrush("GraphEditor.AlignNodesLeft")
226     Ветка EPoseSearchMirrorOption::UnmirroredAndMirrored
227       Возвращает FAppStyle::Get().GetBrush("GraphEditor.AlignNodesCenter")
231 Возвращает nullptr
```

<a id="sym-84392"></a>

## UE::PoseSearch::SDatabaseAssetListItem::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 239 · function

```
void UE::PoseSearch::SDatabaseAssetListItem::Construct(const FArguments & InArgs,const TSharedRef<FDatabaseViewModel> & InEditorViewModel,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FDatabaseAssetTreeNode> InAssetTreeNode,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SDatabaseAssetTree> InHierarchy)
```

AST · строки 239–272

```
247 Записывает в WeakAssetTreeNode значение InAssetTreeNode
248 Записывает в EditorViewModel значение InEditorViewModel
249 Записывает в SkeletonView значение InHierarchy
251 Записывает в AssetTypeColor значение FColor::White
252 Если (UPoseSearchDatabase* Database = InEditorViewModel->GetPoseSearchDatabase())
254   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(WeakAssetTreeNode.Pin()->SourceAssetIdx))
256     Объявляет — static FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
257     Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(DatabaseAnimationAsset->GetAnimationAssetStaticClass()).Pin())
259       Записывает в AssetTypeColor значение AssetTypeActions->GetTypeColor()
264 Если (InAssetTreeNode->SourceAssetIdx == INDEX_NONE)
266   Вызывает ConstructGroupItem(OwnerTable)
268 Иначе
270   Вызывает ConstructAssetItem(OwnerTable)
```

<a id="sym-84393"></a>

## UE::PoseSearch::SDatabaseAssetListItem::ConstructGroupItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 274 · function

```
void UE::PoseSearch::SDatabaseAssetListItem::ConstructGroupItem(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 274–289

```
276 Операция — STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::ChildSlot .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ GenerateItemWidget() ]
282 Вызывает STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::ConstructInternal( STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .OnCanAcceptDrop(SkeletonView.Pin().Get(), &SDatabaseAssetTree::OnCanAcceptDrop) .OnAcceptDrop(SkeletonView.Pin().Get(), &SDatabaseAssetTree::OnAcceptDrop) .ShowSelection(true), OwnerTable)
```

<a id="sym-84394"></a>

## UE::PoseSearch::SDatabaseAssetListItem::ConstructAssetItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 291 · function

```
void UE::PoseSearch::SDatabaseAssetListItem::ConstructAssetItem(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 291–303

```
293 Вызывает STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::Construct( STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .OnCanAcceptDrop(SkeletonView.Pin().Get(), &SDatabaseAssetTree::OnCanAcceptDrop) .OnAcceptDrop(SkeletonView.Pin().Get(), &SDatabaseAssetTree::OnAcceptDrop) .ShowWires(false) .Content() [ GenerateItemWidget() ], OwnerTable)
```

<a id="sym-84395"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnMouseButtonDoubleClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 305 · function

```
FReply UE::PoseSearch::SDatabaseAssetListItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 305–350

```
307 Если (TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
309   Объявляет — TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
310   Если (const UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
312     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
314       Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
316         Если (UObject* AnimationAsset = DatabaseAnimationAsset->GetAnimationAsset())
318           Вызывает AssetEditorSS->OpenEditorForAsset(AnimationAsset)
320           Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(AnimationAsset, true))
322             Объявляет — float AnimationAssetTime = 0.f;
323             Объявляет — FVector AnimationAssetBlendParameters = FVector::ZeroVector;
324             Вызывает ViewModel->GetAnimationTime(AssetTreeNode->SourceAssetIdx, AnimationAssetTime, AnimationAssetBlendParameters)
326             Если (Editor->GetEditorName() == "AnimationEditor")
328               Объявляет — IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor);
329               Объявляет — UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent();
332               Вызывает PreviewComponent->PreviewInstance->SetPosition(AnimationAssetTime)
333               Вызывает PreviewComponent->PreviewInstance->SetPlaying(false)
334               Вызывает PreviewComponent->PreviewInstance->SetBlendSpacePosition(AnimationAssetBlendParameters)
336             Иначе
336               Если (Editor->GetEditorName() == "PoseSearchInteractionAssetEditor")
338                 Объявляет — IMultiAnimAssetEditor* MultiAnimAssetEditor = static_cast<IMultiAnimAssetEditor*>(Editor);
341                 Вызывает MultiAnimAssetEditor->SetPreviewProperties(AnimationAssetTime, AnimationAssetBlendParameters, false)
349 Возвращает STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-84396"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 352 · function

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetName() const
```

AST · строки 352–369

```
354 Объявляет — TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
356 Если (const UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
358   Если (TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
360     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
362       Возвращает FText::FromString(DatabaseAnimationAsset->GetName())
365   Возвращает FText::FromString(Database->GetName())
368 Возвращает LOCTEXT("None", "None")
```

<a id="sym-84397"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 371 · function

```
TSharedRef<SWidget> UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget()
```

AST · строки 371–717

```
373 Объявляет — int32 SourceAssetIdx = INDEX_NONE;
374 Если (TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
376   Записывает в SourceAssetIdx значение AssetTreeNode->SourceAssetIdx
379 Объявляет — TSharedPtr<SWidget> ItemWidget;
381 Если (SourceAssetIdx == INDEX_NONE)
384   Операция — SAssignNew(ItemWidget, SBorder) .BorderImage(this, &SDatabaseAssetListItem::GetGroupBackgroundImage) .Padding(FMargin(3.0f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f) .AutoWidth() [ SNew(SExpanderArrow, STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(this, &SDatabaseAssetListItem::GetName) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ]
408 Иначе
411   Объявляет — TSharedPtr<SImage> BranchInIconWidget;
413   Вызывает SAssignNew(BranchInIconWidget, SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) .ColorAndOpacity(FColor::Turquoise) .ToolTipText(LOCTEXT("NodeBranchInTooltip", "This database item is synchronize with an external depedency and is sampled via a BranchIn notify.")) .Visibility_Lambda([this]() { const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin(); if (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase()) { if (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin()) { if (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx)) { if (DatabaseAnimationAssetBase->IsSynchronizedWithExternalDependency()) { return EVisibility::Visible; } } } } return EVisibility::Hidden; }) // @note: Works under the assumption there are not hierarchy in databases, done this way to avoid having to change the TreeView to a ListView in case its needed in the future. .RenderTransform(FSlateRenderTransform(1.0f, FVector2d(-8.0f, 0.0f))) .Clipping(EWidgetClipping::ClipToBoundsWithoutIntersecting)
445   Объявляет — TSharedPtr<SImage> ItemIconWidget;
447   Вызывает SAssignNew(ItemIconWidget, SImage) .Image_Lambda([this] { UClass* AnimationAssetStaticClass = nullptr; TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin(); if (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase()) { if (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin()) { if (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx)) { AnimationAssetStaticClass = DatabaseAnimationAsset->GetAnimationAssetStaticClass(); } } } return FSlateIconFinder::FindIconBrushForClass(AnimationAssetStaticClass); })
466   Операция — SAssignNew(AssetThumbnailOverlay, SOverlay) // Item Icon + SOverlay::Slot() .Padding(1.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Padding(0.0f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.AssetBackground")) [ SNew(SBorder) .Padding(3.0f) .BorderImage(FStyleDefaults::GetNoBrush()) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ ItemIconWidget.ToSharedRef() ] ] ] // Color strip + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom ) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(AssetTypeColor) .Padding(FMargin(0, 2, 0, 0)) ] ] // Square border + SOverlay::Slot() [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush * { static const FName HoveredBorderName("PropertyEditor.AssetThumbnailBorderHovered"); static const FName RegularBorderName("PropertyEditor.AssetThumbnailBorder"); if (AssetThumbnailOverlay) { return AssetThumbnailOverlay->IsHovered() ? FAppStyle::Get().GetBrush(HoveredBorderName) : FAppStyle::Get().GetBrush(RegularBorderName); } return nullptr; }) .Visibility(EVisibility::SelfHitTestInvisible) ]
525   Объявляет — TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
526   Объявляет — TSharedPtr<SObjectPropertyEntryBox> AssetPickerWidget;
527   Если (UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
529     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(SourceAssetIdx))
531       Операция — SAssignNew(AssetPickerWidget, SObjectPropertyEntryBox) .AllowClear(false) // @todo: fix the AllowedClass(es). for now we filter inefficiently in OnShouldFilterAsset_Lambda //.AllowedClass(DatabaseAnimationAsset->GetAnimationAssetStaticClass()) .DisplayThumbnail(false) .IsEnabled(this, &SDatabaseAssetListItem::GetAssetPickerIsEnabled) .ObjectPath(this, &SDatabaseAssetListItem::GetAssetPickerObjectPath) .OnObjectChanged(this, &SDatabaseAssetListItem::OnAssetPickerObjectChanged) .OnShouldFilterAsset_Lambda([this](const FAssetData& InAssetData) { if (EditorViewModel.IsValid()) { return !FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase(EditorViewModel.Pin()->GetPoseSearchDatabase(), InAssetData); } return true; }) .CustomContentSlot() [ // Display warning below picked asset. SNew(STextBlock) .Margin(FMargin(2,0)) .Justification(ETextJustify::Left) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(),8, "Regular")) .Text(this, &SDatabaseAssetListItem::GetAssetPickerText) .ColorAndOpacity(this, &SDatabaseAssetListItem::GetAssetPickerCustomContentSlotTextColor) .Visibility(this, &SDatabaseAssetListItem::GetAssetPickerCustomContentSlotVisibility) ]
563   Объявляет — TSharedPtr<SHorizontalBox> InfoIconsHorizontalBox;
565   Операция — SAssignNew(InfoIconsHorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Graph.Node.Loop")) .ColorAndOpacity(this, &SDatabaseAssetListItem::GetLoopingColorAndOpacity) .ToolTipText(this, &SDatabaseAssetListItem::GetLoopingToolTip) ] // Root Motion + SHorizontalBox::Slot() .Padding(1.0f, 2.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AnimGraph.Attribute.RootMotionDelta.Icon")) .DesiredSizeOverride(FVector2D{16.f, 16.f}) .ColorAndOpacity(this, &SDatabaseAssetListItem::GetRootMotionColorAndOpacity) .ToolTipText(this, &SDatabaseAssetListItem::GetRootMotionOptionToolTip) ] // Mirror type + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SMirrorTypeWidget, WeakAssetTreeNode, SkeletonView, EditorViewModel) ] // Disable Reselection + SHorizontalBox::Slot() .Padding(4.0f, 1.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SDatabaseAssetListItem::GetDisableReselectionChecked) .OnCheckStateChanged(const_cast<SDatabaseAssetListItem*>(this), &SDatabaseAssetListItem::OnDisableReselectionChanged) .ToolTipText(this, &SDatabaseAssetListItem::GetDisableReselectionToolTip) .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .CheckedImage(FAppStyle::Get().GetBrush("MotionMatchingEditor.DisablePoseReselection")) .CheckedHoveredImage(FAppStyle::Get().GetBrush("MotionMatchingEditor.DisablePoseReselection")) .CheckedPressedImage(FAppStyle::Get().GetBrush("MotionMatchingEditor.DisablePoseReselection")) .UncheckedImage(FAppStyle::Get().GetBrush("MotionMatchingEditor.EnablePoseReselection")) .UncheckedHoveredImage(FAppStyle::Get().GetBrush("MotionMatchingEditor.EnablePoseReselection")) .UncheckedPressedImage(FAppStyle::Get().GetBrush("MotionMatchingEditor.EnablePoseReselection")) ] // Disable/Enable + SHorizontalBox::Slot() .MaxWidth(16) .Padding(4.0f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SDatabaseAssetListItem::GetAssetEnabledChecked) .OnCheckStateChanged(const_cast<SDatabaseAssetListItem*>(this), &SDatabaseAssetListItem::OnAssetIsEnabledChanged) .ToolTipText(this, &SDatabaseAssetListItem::GetAssetEnabledToolTip) .CheckedImage(FAppStyle::Get().GetBrush("Icons.Visible")) .CheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Visible")) .CheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Visible")) .UncheckedImage(FAppStyle::Get().GetBrush("Icons.Hidden")) .UncheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Hidden")) .UncheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Hidden")) ] // Is this the picked item? + SHorizontalBox::Slot() .MaxWidth(18) .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.EyeDropper")) .Visibility_Raw(this, &SDatabaseAssetListItem::GetSelectedActorIconVisibility) ]
657   Операция — SAssignNew(ItemWidget, SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .Padding(0, 0.0, 0.0, 0.0) .FillWidth(1.0f) [ SNew(SSplitter) .Style(FAppStyle::Get(), "FoliageEditMode.Splitter") .PhysicalSplitterHandleSize(0.0f) .HitDetectionSplitterHandleSize(0.0f) .MinimumSlotHeight(0.5f) // Asset Name with type icon + SSplitter::Slot() .SizeRule(SSplitter::FractionOfParent) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ BranchInIconWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 10.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ AssetThumbnailOverlay.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .FillWidth(0.7f) .Padding(0.0f, 0.0f, 30.0f, 0.0f) .HAlign(HAlign_Fill) [ AssetPickerWidget.ToSharedRef() ] ] ] // Display information via icons +SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) [ InfoIconsHorizontalBox.ToSharedRef() ] ]
716 Возвращает ItemWidget.ToSharedRef()
```

<a id="sym-84398"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 418 · function

```
UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0102()
```

Лямбда AST · строки 418–436

```
417 Захват лямбды — [this]
419 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
421 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
423   Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
425     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
427       Если (DatabaseAnimationAssetBase->IsSynchronizedWithExternalDependency())
429         Возвращает EVisibility::Visible
435 Возвращает EVisibility::Hidden
```

<a id="sym-84399"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 449 · function

```
UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0202
```

Лямбда AST · строки 449–463

```
448 Захват лямбды — [this]
450 Объявляет — UClass* AnimationAssetStaticClass = nullptr;
451 Объявляет — TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
452 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
454   Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
456     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
458       Записывает в AnimationAssetStaticClass значение DatabaseAnimationAsset->GetAnimationAssetStaticClass()
462 Возвращает FSlateIconFinder::FindIconBrushForClass(AnimationAssetStaticClass)
```

<a id="sym-84400"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 509 · function

```
const FSlateBrush * UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0302()
```

Лямбда AST · строки 509–519

```
508 Захват лямбды — [this]
510 Объявляет — static const FName HoveredBorderName("PropertyEditor.AssetThumbnailBorderHovered");
511 Объявляет — static const FName RegularBorderName("PropertyEditor.AssetThumbnailBorder");
513 Если (AssetThumbnailOverlay)
515   Возвращает AssetThumbnailOverlay->IsHovered() ? FAppStyle::Get().GetBrush(HoveredBorderName) : FAppStyle::Get().GetBrush(RegularBorderName)
518 Возвращает nullptr
```

<a id="sym-84401"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 540 · function

```
UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget::__anon8f72283f0402(const FAssetData& InAssetData)
```

Лямбда AST · строки 540–547

```
539 Захват лямбды — [this]
541 Если (EditorViewModel.IsValid())
543   Возвращает !FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase(EditorViewModel.Pin()->GetPoseSearchDatabase(), InAssetData)
546 Возвращает true
```

<a id="sym-84402"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetGroupBackgroundImage

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 719 · function

```
const FSlateBrush * UE::PoseSearch::SDatabaseAssetListItem::GetGroupBackgroundImage() const
```

AST · строки 719–729

```
721 Если (STableRow<TSharedPtr<FDatabaseAssetTreeNode>>::IsHovered())
723   Возвращает FAppStyle::Get().GetBrush("Brushes.Secondary")
725 Иначе
727   Возвращает FAppStyle::Get().GetBrush("Brushes.Header")
```

<a id="sym-84403"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetSelectedActorIconVisibility

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 731 · function

```
EVisibility UE::PoseSearch::SDatabaseAssetListItem::GetSelectedActorIconVisibility() const
```

AST · строки 731–745

```
733 Объявляет — TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
734 Если (TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
736   Если (const FSearchIndexAsset* SelectedIndexAsset = ViewModelPtr->GetSelectedActorIndexAsset())
738     Если (AssetTreeNode->SourceAssetIdx == SelectedIndexAsset->GetSourceAssetIdx())
740       Возвращает EVisibility::Visible
744 Возвращает EVisibility::Hidden
```

<a id="sym-84404"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnAssetPickerObjectChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 747 · function

```
void UE::PoseSearch::SDatabaseAssetListItem::OnAssetPickerObjectChanged(const FAssetData & AssetData)
```

AST · строки 747–757

```
749 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
751 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
753   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset"));
755   Вызывает ViewModelPtr->SetAnimationAsset(AssetTreeNode->SourceAssetIdx, AssetData.GetAsset())
```

<a id="sym-84405"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerObjectPath

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 759 · function

```
FString UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerObjectPath() const
```

AST · строки 759–778

```
761 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
763 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
765   Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
767     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
769       Если (const UObject* AnimAsset = DatabaseAnimationAsset->GetAnimationAsset())
771         Возвращает AnimAsset->GetPathName()
777 Возвращает FString("")
```

<a id="sym-84406"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerIsEnabled

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 780 · function

```
bool UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerIsEnabled() const
```

AST · строки 780–796

```
782 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
784 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
786   Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
788     Если (Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
790       Возвращает ViewModelPtr->IsEnabled(AssetTreeNode->SourceAssetIdx)
795 Возвращает false
```

<a id="sym-84407"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotVisibility

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 798 · function

```
EVisibility UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotVisibility() const
```

AST · строки 798–820

```
800 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
802 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
804   Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
806     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
808       Если (DatabaseAnimationAssetBase->IsEnabled())
810         Если (!GetWarningsForDatabaseAsset(*DatabaseAnimationAssetBase, *Database).IsEmpty())
812           Возвращает EVisibility::Visible
819 Возвращает EVisibility::Collapsed
```

<a id="sym-84408"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 822 · function

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerText() const
```

AST · строки 822–841

```
824 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
826 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
828   Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
830     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
832       Если (DatabaseAnimationAssetBase->IsEnabled())
834         Возвращает GetWarningsForDatabaseAsset(*DatabaseAnimationAssetBase, *Database)
840 Возвращает FText::GetEmpty()
```

<a id="sym-84409"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionToolTip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 843 · function

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionToolTip() const
```

AST · строки 843–851

```
845 Если (GetDisableReselectionChecked() == ECheckBoxState::Checked)
847   Возвращает LOCTEXT("EnableReselectionToolTip", "Reselection of poses from the same asset is disabled.")
850 Возвращает LOCTEXT("DisableReselectionToolTip", "Reselection of poses from the same asset is enabled.")
```

<a id="sym-84410"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 853 · function

```
ECheckBoxState UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionChecked() const
```

AST · строки 853–871

```
855 Объявляет — TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
856 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
858   Если (TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
860     Если (Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
862       Если (ViewModelPtr->IsDisableReselection(AssetTreeNode->SourceAssetIdx))
864         Возвращает ECheckBoxState::Checked
870 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-84411"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnDisableReselectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 873 · function

```
void UE::PoseSearch::SDatabaseAssetListItem::OnDisableReselectionChanged(ECheckBoxState NewCheckboxState)
```

AST · строки 873–910

```
875 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
876 Объявляет — const TSharedPtr<SDatabaseAssetTree> SkeletonViewPtr = SkeletonView.Pin();
877 Если (!ViewModelPtr || !SkeletonViewPtr)
879   Завершает вызов без значения
882 Если (UPoseSearchDatabase* PoseSearchDatabase = ViewModelPtr->GetPoseSearchDatabase())
884   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = SkeletonViewPtr->TreeView->GetSelectedItems();
886   Объявляет — const TSharedPtr<FDatabaseAssetTreeNode> ThisNode = WeakAssetTreeNode.Pin();
887   Если (!ThisNode)
889     Завершает вызов без значения
891   Если (!SelectedNodes.Contains(ThisNode))
893     Записывает в SelectedNodes значение { ThisNode }
896   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DisableReselectionChangedForAssetInPoseSearchDatabase", "Update disable reselection flag for item from Pose Search Database"));
897   Вызывает PoseSearchDatabase->Modify()
899   Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& Node : SelectedNodes)
901     Если (Node->SourceAssetIdx != INDEX_NONE)
903       Вызывает ViewModelPtr->SetDisableReselection(Node->SourceAssetIdx, NewCheckboxState == ECheckBoxState::Checked)
907   Вызывает PoseSearchDatabase->PostEditChange()
908   Вызывает SkeletonViewPtr->RefreshTreeView(false, true)
```

<a id="sym-84412"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 912 · function

```
ECheckBoxState UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledChecked() const
```

AST · строки 912–929

```
914 Объявляет — TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
915 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
917   Если (TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
919     Если (Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
921       Если (ViewModelPtr->IsEnabled(AssetTreeNode->SourceAssetIdx))
923         Возвращает ECheckBoxState::Checked
928 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-84413"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnAssetIsEnabledChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 931 · function

```
void UE::PoseSearch::SDatabaseAssetListItem::OnAssetIsEnabledChanged(ECheckBoxState NewCheckboxState)
```

AST · строки 931–970

```
933 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
934 Объявляет — const TSharedPtr<SDatabaseAssetTree> SkeletonViewPtr = SkeletonView.Pin();
935 Если (!ViewModelPtr || !SkeletonViewPtr)
937   Завершает вызов без значения
940 Если (UPoseSearchDatabase* PoseSearchDatabase = ViewModelPtr->GetPoseSearchDatabase())
942   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = SkeletonViewPtr->TreeView->GetSelectedItems();
945   Объявляет — const TSharedPtr<FDatabaseAssetTreeNode> ThisNode = WeakAssetTreeNode.Pin();
946   Если (!ThisNode)
948     Завершает вызов без значения
950   Если (!SelectedNodes.Contains(ThisNode))
952     Записывает в SelectedNodes значение { ThisNode }
955   Объявляет — const FScopedTransaction Transaction(LOCTEXT("EnableChangedForAssetInPoseSearchDatabase", "Update enabled flag for item from Pose Search Database"));
956   Вызывает PoseSearchDatabase->Modify()
958   Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& Node : SelectedNodes)
960     Если (Node->SourceAssetIdx != INDEX_NONE)
962       Вызывает ViewModelPtr->SetIsEnabled(Node->SourceAssetIdx, NewCheckboxState == ECheckBoxState::Checked)
966   Вызывает PoseSearchDatabase->PostEditChange()
967   Вызывает SkeletonViewPtr->RefreshTreeView(false, true)
968   Вызывает ViewModelPtr->BuildSearchIndex()
```

<a id="sym-84414"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotTextColor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 972 · function

```
FSlateColor UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotTextColor() const
```

AST · строки 972–994

```
974 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModelPtr = EditorViewModel.Pin();
976 Если (const UPoseSearchDatabase* Database = ViewModelPtr->GetPoseSearchDatabase())
978   Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
980     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(AssetTreeNode->SourceAssetIdx))
982       Если (DatabaseAnimationAssetBase->IsEnabled())
984         Если (!GetWarningsForDatabaseAsset(*DatabaseAnimationAssetBase, *Database).IsEmpty())
986           Возвращает FColor::Red
993 Возвращает DisabledColor
```

<a id="sym-84415"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetLoopingColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 996 · function

```
FSlateColor UE::PoseSearch::SDatabaseAssetListItem::GetLoopingColorAndOpacity() const
```

AST · строки 996–1007

```
998 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
1000   Если (AssetTreeNode->IsLooping())
1002     Возвращает FLinearColor::White
1006 Возвращает DisabledColor
```

<a id="sym-84416"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetLoopingToolTip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 1009 · function

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetLoopingToolTip() const
```

AST · строки 1009–1020

```
1011 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
1013   Если (AssetTreeNode->IsLooping())
1015     Возвращает LOCTEXT("NodeLoopEnabledToolTip", "Looping (Read only)")
1019 Возвращает LOCTEXT("NodeLoopDisabledToolTip", "Not looping (Read only)")
```

<a id="sym-84417"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 1022 · function

```
FSlateColor UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionColorAndOpacity() const
```

AST · строки 1022–1033

```
1024 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
1026   Если (AssetTreeNode->IsRootMotionEnabled())
1028     Возвращает FLinearColor::White
1032 Возвращает DisabledColor
```

<a id="sym-84418"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionOptionToolTip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 1035 · function

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionOptionToolTip() const
```

AST · строки 1035–1046

```
1037 Если (const TSharedPtr<FDatabaseAssetTreeNode> AssetTreeNode = WeakAssetTreeNode.Pin())
1039   Если (AssetTreeNode->IsRootMotionEnabled())
1041     Возвращает LOCTEXT("NodeRootMotionEnabledToolTip", "Root motion enabled (Read only)")
1045 Возвращает LOCTEXT("NodeRootMotionDisabledToolTip", "No root motion enabled (Read only)")
```

<a id="sym-84419"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledToolTip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetListItem.cpp, строка 1048 · function

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledToolTip() const
```

AST · строки 1048–1056

```
1050 Если (GetAssetEnabledChecked() == ECheckBoxState::Checked)
1052   Возвращает LOCTEXT("DisableAssetTooltip", "Disable this asset in the Pose Search Database.")
1055 Возвращает LOCTEXT("EnableAssetTooltip", "Enable this asset in the Pose Search Database.")
```

<a id="sym-84420"></a>

## UE::PoseSearch::SDatabaseAssetTree::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 35 · function

```
void UE::PoseSearch::SDatabaseAssetTree::Construct(const FArguments & InArgs,TSharedRef<FDatabaseViewModel> InEditorViewModel)
```

AST · строки 35–114

```
39 Записывает в EditorViewModel значение InEditorViewModel
41 Вызывает CreateCommandList()
43 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNew", "Add")) .ToolTipText(LOCTEXT("AddNewAssetToolTip", "Add a new asset to the database")) .OnClicked_Lambda([this]() { OnAddAsset(true); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(2, 0, 0, 0) [ GenerateFilterBoxWidget() ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(TreeView, STreeView<TSharedPtr<FDatabaseAssetTreeNode>>) .TreeItemsSource(&RootNodes) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SDatabaseAssetTree::MakeTableRowWidget) .OnGetChildren(this, &SDatabaseAssetTree::HandleGetChildrenForTree) .OnContextMenuOpening(this, &SDatabaseAssetTree::CreateContextMenu) .HighlightParentNodesForSelection(false) .OnSelectionChanged_Lambda([this](TSharedPtr<FDatabaseAssetTreeNode> Item, ESelectInfo::Type Type) { TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedItems = TreeView->GetSelectedItems(); OnSelectionChanged.Broadcast(SelectedItems, Type); }) ] +SOverlay::Slot() [ SAssignNew(TreeViewDragAndDropSuggestion, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DragDropHint", "Drag and drop Animation Sequences, Anim Composites, Blendspaces, or Anim Montages")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ] ] ] ] ]
113 Вызывает RefreshTreeView(true)
```

<a id="sym-84421"></a>

## UE::PoseSearch::SDatabaseAssetTree::Construct::__anonb09210240102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 60 · function

```
UE::PoseSearch::SDatabaseAssetTree::Construct::__anonb09210240102()
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [this]
61 Вызывает OnAddAsset(true)
62 Возвращает FReply::Handled()
```

<a id="sym-84422"></a>

## UE::PoseSearch::SDatabaseAssetTree::Construct::__anonb09210240202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 92 · function

```
UE::PoseSearch::SDatabaseAssetTree::Construct::__anonb09210240202(TSharedPtr<FDatabaseAssetTreeNode> Item, ESelectInfo::Type Type)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [this]
93 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedItems = TreeView->GetSelectedItems();
94 Вызывает OnSelectionChanged.Broadcast(SelectedItems, Type)
```

<a id="sym-84423"></a>

## UE::PoseSearch::SDatabaseAssetTree::SupportsKeyboardFocus

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 116 · function

```
bool UE::PoseSearch::SDatabaseAssetTree::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-84424"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnMouseButtonDown

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 121 · function

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 121–128

```
127 Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Mouse)
```

<a id="sym-84425"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDragOver

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 130 · function

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 130–169

```
132 Объявляет — FReply Reply = FReply::Unhandled();
134 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
136 Объявляет — const bool bValidOperation = Operation.IsValid() && (Operation->IsOfType<FExternalDragOperation>() || Operation->IsOfType<FAssetDragDropOp>());
139 Если (bValidOperation)
141   Записывает в Reply значение AssetUtil::CanHandleAssetDrag(DragDropEvent)
143   Если (!Reply.IsEventHandled())
145     Если (Operation->IsOfType<FAssetDragDropOp>())
147       Объявляет — const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
149       Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
151         Если (UClass* AssetClass = AssetData.GetClass())
153           Если (AssetClass->IsChildOf(UAnimSequence::StaticClass()) || AssetClass->IsChildOf(UAnimComposite::StaticClass()) || AssetClass->IsChildOf(UBlendSpace::StaticClass()) || AssetClass->IsChildOf(UAnimMontage::StaticClass()) || AssetClass->IsChildOf(UMultiAnimAsset::StaticClass()))
159             Записывает в Reply значение FReply::Handled()
160             Выходит из ближайшего цикла или switch — break;
168 Возвращает Reply
```

<a id="sym-84426"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDrop

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 171 · function

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат OnAcceptDrop с аргументами DragDropEvent, EItemDropZone::OntoItem, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает OnAcceptDrop(DragDropEvent, EItemDropZone::OntoItem, nullptr)
```

<a id="sym-84427"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnKeyDown

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 176 · function

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 176–183

```
178 Если (CommandList->ProcessCommandBindings(InKeyEvent))
180   Возвращает FReply::Handled()
182 Возвращает FReply::Unhandled()
```

<a id="sym-84428"></a>

## UE::PoseSearch::SDatabaseAssetTree::MatchesContext

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 185 · function

```
bool UE::PoseSearch::SDatabaseAssetTree::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 185–209

```
188 Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
190   Если (const UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
192     Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjectContexts)
194       Объявляет — const UObject* Object = TransactionObjectPair.Key;
195       Цикл с условием — while (Object != nullptr)
197         Если (Object == Database)
199           Возвращает true
202         Записывает в Object значение Object->GetOuter()
208 Возвращает false
```

<a id="sym-84429"></a>

## UE::PoseSearch::SDatabaseAssetTree::PostUndo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 211 · function

```
void UE::PoseSearch::SDatabaseAssetTree::PostUndo(bool bSuccess)
```

AST · строки 211–217

```
213 Если (bSuccess)
215   Вызывает FinalizeTreeChanges()
```

<a id="sym-84430"></a>

## UE::PoseSearch::SDatabaseAssetTree::PostRedo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 219 · function

```
void UE::PoseSearch::SDatabaseAssetTree::PostRedo(bool bSuccess)
```

AST · строки 219–225

```
221 Если (bSuccess)
223   Вызывает FinalizeTreeChanges()
```

<a id="sym-84431"></a>

## UE::PoseSearch::SDatabaseAssetTree::RefreshTreeView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 227 · function

```
void UE::PoseSearch::SDatabaseAssetTree::RefreshTreeView(bool bIsInitialSetup,bool bRecoverSelection)
```

AST · строки 227–332

```
229 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
230 Если (!ViewModel.IsValid())
232   Завершает вызов без значения
235 Объявляет — const TSharedRef<FDatabaseViewModel> ViewModelRef = ViewModel.ToSharedRef();
238 Вызывает RootNodes.Reset()
241 Объявляет — const UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase();
242 Если (!IsValid(Database))
244   Вызывает TreeView->RequestTreeRefresh()
245   Завершает вызов без значения
249 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> PreviouslySelectedNodes = TreeView->GetSelectedItems();
254 Объявляет — TArray<uint32> IndexArray;
255 Вызывает IndexArray.SetNumUninitialized(Database->GetNumAnimationAssets())
256 Цикл — for (int32 AnimationAssetIdx = 0; AnimationAssetIdx < Database->GetNumAnimationAssets(); ++AnimationAssetIdx)
258   Записывает в IndexArray[AnimationAssetIdx] значение AnimationAssetIdx
261 Вызывает IndexArray.Sort([Database](int32 SequenceIdxA, int32 SequenceIdxB) { const FPoseSearchDatabaseAnimationAssetBase* A = Database->GetDatabaseAnimationAsset(SequenceIdxA); if (!A) { return false; } const FPoseSearchDatabaseAnimationAssetBase* B = Database->GetDatabaseAnimationAsset(SequenceIdxB); if (!B) { return true; } //If its null add it to the end of the list if (!B->GetAnimationAsset()) { return true; } if (!A->GetAnimationAsset()) { return false; } const int32 Comparison = A->GetName().Compare(B->GetName()); return Comparison < 0; })
291 Цикл — for (int32 AnimationAssetIdx = 0; AnimationAssetIdx < Database->GetNumAnimationAssets(); ++AnimationAssetIdx)
293   Объявляет — const int32 MappedId = IndexArray[AnimationAssetIdx];
295   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(MappedId))
297     Объявляет — const bool bFiltered = (DatabaseAnimationAsset->GetAnimationAsset() == nullptr || GetAssetFilterString().IsEmpty()) ? false : !DatabaseAnimationAsset->GetName().Contains(GetAssetFilterString());
299     Если (!bFiltered)
302       Объявляет — const TSharedPtr<FDatabaseAssetTreeNode> SequenceGroupNode = MakeShared<FDatabaseAssetTreeNode>(MappedId, ViewModelRef);
305       Вызывает RootNodes.Add(SequenceGroupNode)
312 Вызывает TreeViewDragAndDropSuggestion->SetVisibility(IndexArray.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden)
316 Вызывает TreeView->RequestTreeRefresh()
318 Перебор — for (TSharedPtr<FDatabaseAssetTreeNode>& RootNode : RootNodes)
320   Вызывает TreeView->SetItemExpansion(RootNode, true)
324 Если (bRecoverSelection)
326   Вызывает RecoverSelection(PreviouslySelectedNodes)
328 Иначе
330   Вызывает TreeView->SetItemSelection(PreviouslySelectedNodes, false, ESelectInfo::Direct)
```

<a id="sym-84432"></a>

## UE::PoseSearch::SDatabaseAssetTree::RefreshTreeView::__anonb09210240302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 262 · function

```
UE::PoseSearch::SDatabaseAssetTree::RefreshTreeView::__anonb09210240302(int32 SequenceIdxA, int32 SequenceIdxB)
```

Лямбда AST · строки 262–288

```
261 Захват лямбды — [Database]
263 Объявляет — const FPoseSearchDatabaseAnimationAssetBase* A = Database->GetDatabaseAnimationAsset(SequenceIdxA);
264 Если (!A)
266   Возвращает false
269 Объявляет — const FPoseSearchDatabaseAnimationAssetBase* B = Database->GetDatabaseAnimationAsset(SequenceIdxB);
270 Если (!B)
272   Возвращает true
276 Если (!B->GetAnimationAsset())
278   Возвращает true
281 Если (!A->GetAnimationAsset())
283   Возвращает false
286 Объявляет — const int32 Comparison = A->GetName().Compare(B->GetName());
287 Возвращает Comparison < 0
```

<a id="sym-84433"></a>

## UE::PoseSearch::SDatabaseAssetTree::MakeTableRowWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 334 · function

```
TSharedRef<ITableRow> UE::PoseSearch::SDatabaseAssetTree::MakeTableRowWidget(TSharedPtr<FDatabaseAssetTreeNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 334–339

```
338 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), CommandList.ToSharedRef(), SharedThis(this))
```

<a id="sym-84434"></a>

## UE::PoseSearch::SDatabaseAssetTree::HandleGetChildrenForTree

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 341 · function

```
void UE::PoseSearch::SDatabaseAssetTree::HandleGetChildrenForTree(TSharedPtr<FDatabaseAssetTreeNode> InNode,TArray<TSharedPtr<FDatabaseAssetTreeNode>> & OutChildren)
```

AST · строки 341–346

```
345 Записывает в OutChildren значение InNode.Get()->Children
```

<a id="sym-84435"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCanAcceptDrop

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 348 · function

```
TOptional<EItemDropZone> UE::PoseSearch::SDatabaseAssetTree::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDatabaseAssetTreeNode> TargetItem)
```

AST · строки 348–380

```
353 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
355 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
357 Объявляет — const bool bValidOperation = Operation.IsValid() && Operation->IsOfType<FAssetDragDropOp>();
358 Если (bValidOperation)
360   Объявляет — const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
362   Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
364     Если (UClass* AssetClass = AssetData.GetClass())
366       Если (AssetClass->IsChildOf(UAnimSequence::StaticClass()) || AssetClass->IsChildOf(UAnimComposite::StaticClass()) || AssetClass->IsChildOf(UBlendSpace::StaticClass()) || AssetClass->IsChildOf(UAnimMontage::StaticClass()) || AssetClass->IsChildOf(UMultiAnimAsset::StaticClass()))
372         Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
373         Выходит из ближайшего цикла или switch — break;
379 Возвращает ReturnedDropZone
```

<a id="sym-84436"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnAcceptDrop

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 382 · function

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDatabaseAssetTreeNode> TargetItem)
```

AST · строки 382–446

```
387 Объявляет — const TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
389 Объявляет — const bool bValidOperation = Operation.IsValid() && Operation->IsOfType<FAssetDragDropOp>();
390 Если (!bValidOperation)
392   Возвращает FReply::Unhandled()
395 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
396 Если (!ViewModel.IsValid())
398   Возвращает FReply::Unhandled()
401 Объявляет — TArray<FAssetData> DroppedAssetData = AssetUtil::ExtractAssetDataFromDrag(Operation);
402 Объявляет — const int32 NumAssets = DroppedAssetData.Num();
404 Объявляет — int32 AddedAssets = 0;
405 Объявляет — UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
406 Если (PoseSearchDatabase && NumAssets > 0)
408   Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingAssets", "Loading Asset(s)"), true)
410   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAssetsOnDrop", "Add Animation Asset(s) to Pose Search Database"));
411   Вызывает PoseSearchDatabase->Modify()
413   Цикл — for (int32 DroppedAssetIdx = 0; DroppedAssetIdx < NumAssets; ++DroppedAssetIdx)
415     Объявляет — const FAssetData& AssetData = DroppedAssetData[DroppedAssetIdx];
417     Если (!AssetData.IsAssetLoaded())
419       Вызывает GWarn->StatusUpdate( DroppedAssetIdx, NumAssets, FText::Format( LOCTEXT("LoadingAsset", "Loading Asset {0}"), FText::FromName(AssetData.AssetName)))
427     Объявляет — UClass* AssetClass = AssetData.GetClass();
428     Объявляет — UObject* Asset = AssetData.GetAsset();
430     Вызывает ViewModel->AddAnimationAssetToDatabase(Asset)
431     Операция — ++AddedAssets
434   Вызывает PoseSearchDatabase->PostEditChange()
436   Вызывает GWarn->EndSlowTask()
439 Если (AddedAssets == 0)
441   Возвращает FReply::Unhandled()
444 Вызывает FinalizeTreeChanges(false)
445 Возвращает FReply::Handled()
```

<a id="sym-84437"></a>

## UE::PoseSearch::SDatabaseAssetTree::CreateContextMenu

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 448 · function

```
TSharedPtr<SWidget> UE::PoseSearch::SDatabaseAssetTree::CreateContextMenu()
```

AST · строки 448–502

```
450 Объявляет — const bool CloseAfterSelection = true;
451 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, CommandList);
453 Объявляет — const TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
454 Если (!SelectedNodes.IsEmpty())
456   Вызывает MenuBuilder.BeginSection("SelectedAssetsEdit", LOCTEXT("SelectedAssetEdit", "Asset Actions"))
458   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConvertToBranchIn", "Convert selected assets to sample via BranchIn notify"), LOCTEXT("ConvertToBranchInToolTip", "Creates PoseSearchBranchIn notify state for the asset sampling range"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDatabaseAssetTree::OnConvertToBranchIn)), NAME_None, EUserInterfaceActionType::Button)
466   Вызывает MenuBuilder.EndSection()
468   Вызывает MenuBuilder.BeginSection("SelectionAssetsClipboardEdit", LOCTEXT("SelectionAssetsClipboardEdit", "Edit"))
470   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
471   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
472   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
473   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
475   Вызывает MenuBuilder.EndSection()
477 Иначе
480   Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditSection", "Edit"))
482   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddAssetOption", "Add New Asset"), LOCTEXT("AddAssetToDatabaseTooltip", "Add new asset to the database"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDatabaseAssetTree::OnAddAsset, true)), NAME_None, EUserInterfaceActionType::Button)
490   Вызывает MenuBuilder.EndSection()
493   Вызывает MenuBuilder.BeginSection("Clipboard", LOCTEXT("ClipboardSection", "Clipboard"))
495   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
498   Вызывает MenuBuilder.EndSection()
501 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-84438"></a>

## UE::PoseSearch::SDatabaseAssetTree::GenerateFilterBoxWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 504 · function

```
TSharedRef<SWidget> UE::PoseSearch::SDatabaseAssetTree::GenerateFilterBoxWidget()
```

AST · строки 504–515

```
506 Объявляет — TSharedPtr<SSearchBox> SearchBox;
507 Вызывает SAssignNew(SearchBox, SSearchBox) .MinDesiredWidth(300.0f) .InitialText(this, &SDatabaseAssetTree::GetFilterText) .ToolTipText(LOCTEXT("AssetFilterTooltip", "Enter Asset Filter...")) .OnTextChanged(this, &SDatabaseAssetTree::OnAssetFilterTextCommitted, ETextCommit::Default) .OnTextCommitted(this, &SDatabaseAssetTree::OnAssetFilterTextCommitted)
514 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-84439"></a>

## UE::PoseSearch::SDatabaseAssetTree::GetFilterText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 518 · function

```
FText UE::PoseSearch::SDatabaseAssetTree::GetFilterText() const
```

AST · строки 518–521

```
520 Возвращает FText::FromString(GetAssetFilterString())
```

<a id="sym-84440"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnAssetFilterTextCommitted

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 523 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnAssetFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 523–527

```
525 Вызывает SetAssetFilterString(InText.ToString())
526 Вызывает RefreshTreeView(false)
```

<a id="sym-84441"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnAddAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 530 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnAddAsset(bool bFinalizeChanges)
```

AST · строки 530–541

```
532 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddAsset", "Add Asset"));
534 Вызывает EditorViewModel.Pin()->AddAnimationAssetToDatabase(nullptr)
536 Если (bFinalizeChanges)
538   Вызывает FinalizeTreeChanges()
```

<a id="sym-84442"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDeleteAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 543 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnDeleteAsset(TSharedPtr<FDatabaseAssetTreeNode> Node,bool bFinalizeChanges)
```

AST · строки 543–552

```
545 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteAsset", "Delete Asset"));
546 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
548 Если (ViewModel->DeleteFromDatabase(Node->SourceAssetIdx) && bFinalizeChanges)
550   Вызывает FinalizeTreeChanges()
```

<a id="sym-84443"></a>

## UE::PoseSearch::SDatabaseAssetTree::RegisterOnSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 554 · function

```
void UE::PoseSearch::SDatabaseAssetTree::RegisterOnSelectionChanged(const FOnSelectionChanged & Delegate)
```

Передаёт управление OnSelectionChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает OnSelectionChanged.Add(Delegate)
```

<a id="sym-84444"></a>

## UE::PoseSearch::SDatabaseAssetTree::UnregisterOnSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 559 · function

```
void UE::PoseSearch::SDatabaseAssetTree::UnregisterOnSelectionChanged(FDelegateUserObject Unregister)
```

Передаёт управление OnSelectionChanged.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает OnSelectionChanged.RemoveAll(Unregister)
```

<a id="sym-84445"></a>

## UE::PoseSearch::SDatabaseAssetTree::RecoverSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 564 · function

```
void UE::PoseSearch::SDatabaseAssetTree::RecoverSelection(const TArray<TSharedPtr<FDatabaseAssetTreeNode>> & PreviouslySelectedNodes)
```

AST · строки 564–579

```
566 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> NewSelectedNodes;
568 Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& Node : RootNodes)
570   Объявляет — const bool bFoundNode = PreviouslySelectedNodes.ContainsByPredicate([Node](const TSharedPtr<FDatabaseAssetTreeNode>& PrevSelectedNode) { return PrevSelectedNode->SourceAssetIdx == Node->SourceAssetIdx; });
571   Если (bFoundNode)
573     Вызывает NewSelectedNodes.Add(Node)
578 Вызывает TreeView->SetItemSelection(NewSelectedNodes, true, ESelectInfo::Direct)
```

<a id="sym-84446"></a>

## UE::PoseSearch::SDatabaseAssetTree::RecoverSelection::__anonb09210240402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 570 · function

```
UE::PoseSearch::SDatabaseAssetTree::RecoverSelection::__anonb09210240402(const TSharedPtr<FDatabaseAssetTreeNode>& PrevSelectedNode)
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — [Node]
570 Возвращает PrevSelectedNode->SourceAssetIdx == Node->SourceAssetIdx
```

<a id="sym-84447"></a>

## UE::PoseSearch::SDatabaseAssetTree::CreateCommandList

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 581 · function

```
void UE::PoseSearch::SDatabaseAssetTree::CreateCommandList()
```

AST · строки 581–605

```
583 Записывает в CommandList значение MakeShared<FUICommandList>()
585 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &SDatabaseAssetTree::OnDeleteNodes), FCanExecuteAction::CreateSP(this, &SDatabaseAssetTree::CanDeleteNodes)))
591 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SDatabaseAssetTree::OnCopySelectedNodesToClipboard), FCanExecuteAction::CreateSP(this, &SDatabaseAssetTree::CanCopyToClipboard))
596 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SDatabaseAssetTree::OnPasteNodesFromClipboard), FCanExecuteAction::CreateSP(this, &SDatabaseAssetTree::CanPasteFromClipboard))
601 Вызывает CommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SDatabaseAssetTree::OnCutSelectedNodesToClipboard), FCanExecuteAction::CreateSP(this, &SDatabaseAssetTree::CanCutToClipboard))
```

<a id="sym-84448"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanDeleteNodes

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 607 · function

```
bool UE::PoseSearch::SDatabaseAssetTree::CanDeleteNodes() const
```

AST · строки 607–619

```
609 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
610 Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
612   Если (SelectedNode->SourceAssetIdx != INDEX_NONE)
614     Возвращает true
618 Возвращает false
```

<a id="sym-84449"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDeleteNodes

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 621 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnDeleteNodes()
```

AST · строки 621–645

```
623 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
624 Если (!SelectedNodes.IsEmpty())
626   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeletePoseSearchDatabaseNodes", "Delete selected item(s) from Pose Search Database"));
627   Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
629   Вызывает SelectedNodes.Sort([](const TSharedPtr<FDatabaseAssetTreeNode>& A, const TSharedPtr<FDatabaseAssetTreeNode>& B) { return B->SourceAssetIdx < A->SourceAssetIdx; })
634   Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
636     Если (SelectedNode->SourceAssetIdx != INDEX_NONE)
638       Вызывает OnDeleteAsset(SelectedNode, false)
642   Вызывает ViewModel->RemovePreviewActors()
643   Вызывает FinalizeTreeChanges()
```

<a id="sym-84450"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDeleteNodes::__anonb09210240502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 630 · function

```
UE::PoseSearch::SDatabaseAssetTree::OnDeleteNodes::__anonb09210240502(const TSharedPtr<FDatabaseAssetTreeNode>& A, const TSharedPtr<FDatabaseAssetTreeNode>& B)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — []
631 Возвращает B->SourceAssetIdx < A->SourceAssetIdx
```

<a id="sym-84451"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCopySelectedNodesToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 647 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnCopySelectedNodesToClipboard() const
```

AST с фрагментами · строки 647–687

```
649 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
651 Если (!SelectedNodes.IsEmpty())
653   Если (UPoseSearchDatabaseEditorClipboardContent* ClipboardContent = UPoseSearchDatabaseEditorClipboardContent::Create())
655     Объявляет — const FScopedTransaction Transaction(LOCTEXT("CopyPoseSearchDatabaseNodes", "Copy selected item(s) from Pose Search Database"));
656     Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
658     Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
660       Если (SelectedNode->SourceAssetIdx != INDEX_NONE)
662         Если (UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
664           Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(SelectedNode->SourceAssetIdx))
667             Если (!DatabaseAnimationAsset->IsSynchronizedWithExternalDependency())
669               Вызывает ClipboardContent->CopyDatabaseItem(DatabaseAnimationAsset)
671             Иначе
673               Вызывает UE_LOGF(LogPoseSearchEditor, Log, "Failed to copy %ls. Asset(s) with BranchIn notifies do not have clipboard support.", *DatabaseAnimationAsset->GetName())
680     Вызывает ClipboardContent->CopyToClipboard()
682   Иначе
684     Вызывает UE_LOGF(LogPoseSearchEditor, Warning, "Failed create clipboard object while attempting to copy data")
```

<a id="sym-84452"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanCopyToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 689 · function

```
bool UE::PoseSearch::SDatabaseAssetTree::CanCopyToClipboard() const
```

AST · строки 689–692

```
691 Возвращает !TreeView->GetSelectedItems().IsEmpty()
```

<a id="sym-84453"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnPasteNodesFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 694 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnPasteNodesFromClipboard()
```

AST · строки 694–713

```
696 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
698 Если (const UPoseSearchDatabaseEditorClipboardContent* ClipboardContent = UPoseSearchDatabaseEditorClipboardContent::CreateFromClipboard())
700   Если (UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
702     Объявляет — const FScopedTransaction Transaction(LOCTEXT("PastePoseSearchDatabaseNodes", "Paste item(s) to Pose Search Database"));
704     Вызывает ClipboardContent->PasteToDatabase(Database)
706     Вызывает FinalizeTreeChanges()
709 Иначе
711   Вызывает UE_LOGF(LogPoseSearchEditor, Warning, "Failed to get valid clipboard data while attempting to paste data")
```

<a id="sym-84454"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanPasteFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 715 · function

```
bool UE::PoseSearch::SDatabaseAssetTree::CanPasteFromClipboard()
```

AST · строки 715–719

```
717 Объявляет — const UPoseSearchDatabaseEditorClipboardContent* ClipboardContent = UPoseSearchDatabaseEditorClipboardContent::CreateFromClipboard();
718 Возвращает ClipboardContent && !ClipboardContent->DatabaseItems.IsEmpty()
```

<a id="sym-84455"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCutSelectedNodesToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 721 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnCutSelectedNodesToClipboard()
```

AST · строки 721–757

```
723 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CutPoseSearchDatabaseNodes", "Cut selected item(s) from Pose Search Database"));
725 Вызывает OnCopySelectedNodesToClipboard()
728 Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
729 Если (!SelectedNodes.IsEmpty())
731   Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
733   Вызывает SelectedNodes.Sort([](const TSharedPtr<FDatabaseAssetTreeNode>& A, const TSharedPtr<FDatabaseAssetTreeNode>& B) { return B->SourceAssetIdx < A->SourceAssetIdx; })
738   Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
740     Если (SelectedNode->SourceAssetIdx != INDEX_NONE)
742       Если (UPoseSearchDatabase* Database = ViewModel->GetPoseSearchDatabase())
744         Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(SelectedNode->SourceAssetIdx);
746         Если (DatabaseAnimationAsset && !DatabaseAnimationAsset->IsSynchronizedWithExternalDependency())
748           Вызывает OnDeleteAsset(SelectedNode, false)
754   Вызывает ViewModel->RemovePreviewActors()
755   Вызывает FinalizeTreeChanges()
```

<a id="sym-84456"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCutSelectedNodesToClipboard::__anonb09210240602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 734 · function

```
UE::PoseSearch::SDatabaseAssetTree::OnCutSelectedNodesToClipboard::__anonb09210240602(const TSharedPtr<FDatabaseAssetTreeNode>& A, const TSharedPtr<FDatabaseAssetTreeNode>& B)
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — []
735 Возвращает B->SourceAssetIdx < A->SourceAssetIdx
```

<a id="sym-84457"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanCutToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 759 · function

```
bool UE::PoseSearch::SDatabaseAssetTree::CanCutToClipboard() const
```

AST · строки 759–762

```
761 Возвращает CanCopyToClipboard() && CanDeleteNodes()
```

<a id="sym-84458"></a>

## UE::PoseSearch::SDatabaseAssetTree::EnableSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 764 · function

```
void UE::PoseSearch::SDatabaseAssetTree::EnableSelectedNodes(bool bIsEnabled)
```

AST · строки 764–787

```
766 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
767 Если (UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase())
769   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
770   Если (!SelectedNodes.IsEmpty())
772     Объявляет — const FText TransactionName = bIsEnabled ? LOCTEXT("EnablePoseSearchDatabaseNodes", "Enable selected items from Pose Search Database") : LOCTEXT("DisablePoseSearchDatabaseNodes", "Disable selected items from Pose Search Database");
773     Объявляет — const FScopedTransaction Transaction(TransactionName);
775     Вызывает PoseSearchDatabase->Modify()
777     Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
779       Вызывает ViewModel->SetIsEnabled(SelectedNode->SourceAssetIdx, bIsEnabled)
782     Вызывает PoseSearchDatabase->PostEditChange()
784     Вызывает FinalizeTreeChanges()
```

<a id="sym-84459"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnSetMirrorOptionForSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 789 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnSetMirrorOptionForSelectedNodes(EPoseSearchMirrorOption InMirrorOption)
```

AST · строки 789–811

```
791 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
792 Если (UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase())
794   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
795   Если (!SelectedNodes.IsEmpty())
797     Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnClickEditMirrorOptionPoseSearchDatabase", "Edit Mirror Option on selected items"));
799     Вызывает PoseSearchDatabase->Modify()
801     Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
803       Вызывает ViewModel->SetMirrorOption(SelectedNode->SourceAssetIdx, InMirrorOption)
806     Вызывает PoseSearchDatabase->PostEditChange()
808     Вызывает FinalizeTreeChanges()
```

<a id="sym-84460"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnSetPoseReselectionForSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 813 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnSetPoseReselectionForSelectedNodes(bool bIsEnabled)
```

AST · строки 813–835

```
815 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
816 Если (UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase())
818   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
819   Если (!SelectedNodes.IsEmpty())
821     Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnClickEditPoseReselection", "Set pose reselection for selected items"));
823     Вызывает PoseSearchDatabase->Modify()
825     Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
827       Вызывает ViewModel->SetDisableReselection(SelectedNode->SourceAssetIdx, !bIsEnabled)
830     Вызывает PoseSearchDatabase->PostEditChange()
832     Вызывает RefreshTreeView(false, true)
```

<a id="sym-84461"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnConvertToBranchIn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 837 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnConvertToBranchIn()
```

AST · строки 837–896

```
839 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
840 Если (UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase())
842   Объявляет — TArray<TSharedPtr<FDatabaseAssetTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
843   Если (!SelectedNodes.IsEmpty())
845     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertToBranchInTransaction", "Create PoseSearchBranchIn notify state for assets in Pose Search Database"));
847     Объявляет — bool bModified = false;
849     Перебор — for (const TSharedPtr<FDatabaseAssetTreeNode>& SelectedNode : SelectedNodes)
851       Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = PoseSearchDatabase->GetDatabaseAnimationAsset(SelectedNode->SourceAssetIdx))
853         Если (UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(DatabaseAnimationAsset->GetAnimationAsset()))
855           Если (!bModified)
857             Вызывает PoseSearchDatabase->Modify()
858             Записывает в bModified значение true
861           Вызывает AnimSequenceBase->Modify()
863           Объявляет — const FFloatInterval SamplingRange = DatabaseAnimationAsset->GetEffectiveSamplingRange(FVector::ZeroVector);
864           Объявляет — const float StartTime = SamplingRange.Min;
865           Объявляет — const float Duration = SamplingRange.Max - SamplingRange.Min;
866           Объявляет — const FName TrackName = "PoseSearch";
868           Если (!UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName(AnimSequenceBase, TrackName))
870             Вызывает UAnimationBlueprintLibrary::AddAnimationNotifyTrack(AnimSequenceBase, TrackName, FColor::Turquoise)
873           Объявляет — UAnimNotifyState_PoseSearchBranchIn* PoseSearchBranchIn = CastChecked<UAnimNotifyState_PoseSearchBranchIn>(UAnimationBlueprintLibrary::AddAnimationNotifyStateEvent(AnimSequenceBase, TrackName, StartTime, Duration, UAnimNotifyState_PoseSearchBranchIn::StaticClass()));
874           Записывает в PoseSearchBranchIn->Database значение PoseSearchDatabase
876           Вызывает AnimSequenceBase->PostEditChange()
878           Объявляет — FPoseSearchDatabaseAnimationAsset NewDatabaseAnimationAsset = *DatabaseAnimationAsset;
879           Записывает в NewDatabaseAnimationAsset.BranchInId значение PoseSearchBranchIn->GetBranchInId()
881           Вызывает PoseSearchDatabase->SetAnimationAssetAt(NewDatabaseAnimationAsset, SelectedNode->SourceAssetIdx)
886     Если (bModified)
888       Вызывает PoseSearchDatabase->PostEditChange()
891     Вызывает PoseSearchDatabase->SynchronizeWithExternalDependencies()
893     Вызывает FinalizeTreeChanges()
```

<a id="sym-84462"></a>

## UE::PoseSearch::SDatabaseAssetTree::FinalizeTreeChanges

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 898 · function

```
void UE::PoseSearch::SDatabaseAssetTree::FinalizeTreeChanges(bool bRecoverSelection,bool bRefreshView)
```

AST · строки 898–906

```
900 Если (bRefreshView)
902   Вызывает RefreshTreeView(false, bRecoverSelection)
905 Вызывает EditorViewModel.Pin()->BuildSearchIndex()
```

<a id="sym-84463"></a>

## UE::PoseSearch::SDatabaseAssetTree::SetSelectedItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTree.cpp, строка 908 · function

```
void UE::PoseSearch::SDatabaseAssetTree::SetSelectedItem(int32 SourceAssetIdx,bool bClearSelection)
```

AST · строки 908–925

```
910 Если (bClearSelection)
912   Вызывает TreeView->ClearSelection()
915 Если (SourceAssetIdx >= 0)
917   Перебор — for (TSharedPtr<FDatabaseAssetTreeNode>& Node : RootNodes)
919     Если (Node->SourceAssetIdx == SourceAssetIdx)
921       Вызывает TreeView->SetItemSelection(Node, true)
```

<a id="sym-84464"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::FDatabaseAssetTreeNode

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTreeNode.cpp, строка 29 · function

```
UE::PoseSearch::FDatabaseAssetTreeNode::FDatabaseAssetTreeNode(int32 InSourceAssetIdx,const TSharedRef<FDatabaseViewModel> & InEditorViewModel)
```

AST · строки 29–33

```
30 Инициализирует — : SourceAssetIdx(InSourceAssetIdx) , EditorViewModel(InEditorViewModel)
32 Пустое тело функции.
```

<a id="sym-84465"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::MakeTreeRowWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTreeNode.cpp, строка 35 · function

```
TSharedRef<ITableRow> UE::PoseSearch::FDatabaseAssetTreeNode::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FDatabaseAssetTreeNode> InDatabaseAssetNode,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SDatabaseAssetTree> InHierarchy)
```

AST · строки 35–38

```
37 Возвращает SNew(SDatabaseAssetListItem, EditorViewModel.Pin().ToSharedRef(), InOwnerTable, InDatabaseAssetNode, InCommandList, InHierarchy)
```

<a id="sym-84466"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTreeNode.cpp, строка 40 · function

```
bool UE::PoseSearch::FDatabaseAssetTreeNode::IsRootMotionEnabled() const
```

AST · строки 40–51

```
42 Если (const UPoseSearchDatabase* Database = EditorViewModel.Pin()->GetPoseSearchDatabase())
44   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(SourceAssetIdx))
46     Возвращает DatabaseAnimationAsset->IsRootMotionEnabled()
50 Возвращает false
```

<a id="sym-84467"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::IsLooping

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTreeNode.cpp, строка 53 · function

```
bool UE::PoseSearch::FDatabaseAssetTreeNode::IsLooping() const
```

AST · строки 53–64

```
55 Если (const UPoseSearchDatabase* Database = EditorViewModel.Pin()->GetPoseSearchDatabase())
57   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(SourceAssetIdx))
59     Возвращает DatabaseAnimationAsset->IsLooping()
63 Возвращает false
```

<a id="sym-84468"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::GetMirrorOption

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseAssetTreeNode.cpp, строка 66 · function

```
EPoseSearchMirrorOption UE::PoseSearch::FDatabaseAssetTreeNode::GetMirrorOption() const
```

AST · строки 66–77

```
68 Если (const UPoseSearchDatabase* Database = EditorViewModel.Pin()->GetPoseSearchDatabase())
70   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(SourceAssetIdx))
72     Возвращает DatabaseAnimationAsset->GetMirrorOption()
76 Возвращает EPoseSearchMirrorOption::UnmirroredOnly
```

<a id="sym-84469"></a>

## UE::PoseSearch::FChannelItem::FChannelItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 21 · function

```
UE::PoseSearch::FChannelItem::FChannelItem(const UPoseSearchFeatureChannel * Channel,int32 ChannelComponentIdx,const FSearchIndex & SearchIndex)
```

AST · строки 21–28

```
22 Инициализирует — : FullLabel(ComputeLabel(Channel, ChannelComponentIdx, true)) , CompactLabel(ComputeLabel(Channel, ChannelComponentIdx, false)) , DataOffset(ComputeDataOffset(Channel, ChannelComponentIdx)) , Cardinality(ComputeCardinality(Channel, ChannelComponentIdx)) , Weight(ComputeWeight(Channel, ChannelComponentIdx, SearchIndex))
27 Пустое тело функции.
```

<a id="sym-84470"></a>

## UE::PoseSearch::FChannelItem::FChannelItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 30 · function

```
UE::PoseSearch::FChannelItem::FChannelItem(const FString & InFullLabel,const FString & InCompactLabel)
```

AST · строки 30–37

```
31 Инициализирует — : FullLabel(InFullLabel) , CompactLabel(InCompactLabel) , DataOffset(INDEX_NONE) , Cardinality(INDEX_NONE) , Weight(-1.0f)
36 Пустое тело функции.
```

<a id="sym-84471"></a>

## UE::PoseSearch::FChannelItem::GetChannelItems

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 39 · function

```
TArray<FChannelItemPtr> & UE::PoseSearch::FChannelItem::GetChannelItems()
```

Границы Ctags · строки 39–42

```
41 Возвращает ChannelItems
```

<a id="sym-84472"></a>

## UE::PoseSearch::FChannelItem::GetFullLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 44 · function

```
FString UE::PoseSearch::FChannelItem::GetFullLabel() const
```

AST · строки 44–47

```
46 Возвращает FullLabel
```

<a id="sym-84473"></a>

## UE::PoseSearch::FChannelItem::GetCompactLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 49 · function

```
FString UE::PoseSearch::FChannelItem::GetCompactLabel() const
```

AST · строки 49–52

```
51 Возвращает CompactLabel
```

<a id="sym-84474"></a>

## UE::PoseSearch::FChannelItem::GetDataOffset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 54 · function

```
int32 UE::PoseSearch::FChannelItem::GetDataOffset() const
```

AST · строки 54–57

```
56 Возвращает DataOffset
```

<a id="sym-84475"></a>

## UE::PoseSearch::FChannelItem::GetCardinality

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 59 · function

```
int32 UE::PoseSearch::FChannelItem::GetCardinality() const
```

AST · строки 59–62

```
61 Возвращает Cardinality
```

<a id="sym-84476"></a>

## UE::PoseSearch::FChannelItem::GetWeight

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 64 · function

```
float UE::PoseSearch::FChannelItem::GetWeight() const
```

AST · строки 64–67

```
66 Возвращает Weight
```

<a id="sym-84477"></a>

## UE::PoseSearch::FChannelItem::IsExpanded

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 69 · function

```
bool UE::PoseSearch::FChannelItem::IsExpanded() const
```

AST · строки 69–72

```
71 Возвращает bExpanded
```

<a id="sym-84478"></a>

## UE::PoseSearch::FChannelItem::SetExpanded

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 74 · function

```
void UE::PoseSearch::FChannelItem::SetExpanded(bool bValue)
```

Выполняет присваивание bExpanded из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в bExpanded значение bValue
```

<a id="sym-84479"></a>

## UE::PoseSearch::FChannelItem::ComputeLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 80 · function

```
FString UE::PoseSearch::FChannelItem::ComputeLabel(const UPoseSearchFeatureChannel * Channel,int32 ChannelComponentIdx,bool bFullLabel)
```

AST · строки 80–101

```
82 Если (ChannelComponentIdx >= 0)
84   Выбор ветви — switch (ChannelComponentIdx)
86     Ветка 0
86       Возвращает FString("x")
87     Ветка 1
87       Возвращает FString("y")
88     Ветка 2
88       Возвращает FString("z")
89     Ветка 3
89       Возвращает FString("w")
90     Ветка default
90       Возвращает FString::Printf(TEXT("%d"), ChannelComponentIdx)
94 Если (Channel != nullptr)
96   Объявляет — TLabelBuilder LabelBuilder;
97   Возвращает Channel->GetLabel(LabelBuilder, bFullLabel ? ELabelFormat::Full_Horizontal : ELabelFormat::Compact_Horizontal).ToString()
100 Возвращает FString()
```

<a id="sym-84480"></a>

## UE::PoseSearch::FChannelItem::ComputeDataOffset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 103 · function

```
int32 UE::PoseSearch::FChannelItem::ComputeDataOffset(const UPoseSearchFeatureChannel * Channel,int32 ChannelComponentIdx)
```

AST · строки 103–118

```
105 Объявляет — int32 DataOffset = 0;
107 Если (Channel != nullptr)
109   Записывает в DataOffset значение Channel->GetChannelDataOffset()
111   Если (ChannelComponentIdx > 0)
113     Обновляет DataOffset операцией += с ChannelComponentIdx
117 Возвращает DataOffset
```

<a id="sym-84481"></a>

## UE::PoseSearch::FChannelItem::ComputeCardinality

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 120 · function

```
int32 UE::PoseSearch::FChannelItem::ComputeCardinality(const UPoseSearchFeatureChannel * Channel,int32 ChannelComponentIdx)
```

AST · строки 120–134

```
122 Объявляет — int32 Cardinality = 0;
124 Если (ChannelComponentIdx >= 0)
126   Записывает в Cardinality значение 1
128 Иначе
128   Если (Channel != nullptr)
130     Записывает в Cardinality значение Channel->GetChannelCardinality()
133 Возвращает Cardinality
```

<a id="sym-84482"></a>

## UE::PoseSearch::FChannelItem::ComputeWeight

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 136 · function

```
float UE::PoseSearch::FChannelItem::ComputeWeight(const UPoseSearchFeatureChannel * Channel,int32 ChannelComponentIdx,const FSearchIndex & SearchIndex)
```

AST · строки 136–154

```
139 Объявляет — float Weight = 0.0f;
141 Объявляет — const int32 DataOffset = ComputeDataOffset(Channel, ChannelComponentIdx);
142 Объявляет — const int32 Cardinality = ComputeCardinality(Channel, ChannelComponentIdx);
144 Цикл — for (int32 Component = 0; Component != Cardinality; ++Component)
148   Объявляет — const float WeightSqrt = SearchIndex.WeightsSqrt[DataOffset + Component];
149   Объявляет — const float Deviation = SearchIndex.DeviationEditorOnly[DataOffset + Component];
150   Обновляет Weight операцией += с FMath::Square(WeightSqrt * Deviation)
153 Возвращает Weight
```

<a id="sym-84483"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 171 · function

```
void UE::PoseSearch::SDatabaseDataDetailsTableRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FChannelItemPtr InChannelItem,TSharedRef<FDatabaseViewModel> InEditorViewModel)
```

AST · строки 171–176

```
173 Записывает в EditorViewModel значение InEditorViewModel
174 Записывает в ChannelItem значение InChannelItem
175 Вызывает SMultiColumnTableRow<FChannelItemPtr>::Construct(InArgs, InOwnerTableView)
```

<a id="sym-84484"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 178 · function

```
TSharedRef<SWidget> UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 178–488

```
180 Если (ColumnName == FName("ChannelName"))
183   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ChannelItem->GetCompactLabel())) ]
202 Если (ColumnName == FName("DataOffset"))
204   Если (ChannelItem->GetDataOffset() == INDEX_NONE)
206     Возвращает SNew(STextBlock)
208   Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%d"), ChannelItem->GetDataOffset())))
212 Если (ColumnName == FName("Weight"))
214   Если (ChannelItem->GetDataOffset() == INDEX_NONE)
216     Возвращает SNew(STextBlock)
218   Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.3f"), ChannelItem->GetWeight())))
222 Если (ColumnName == FName("Query"))
224   Если (ChannelItem->GetDataOffset() == INDEX_NONE)
226     Возвращает SNew(STextBlock)
229   Возвращает SNew(STextBlock) .Text_Lambda([this, ColumnName]() -> FText { TStringBuilder<256> StringBuilder; if (!ChannelItem->IsExpanded()) { if (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin()) { const int32 DataOffset = ChannelItem->GetDataOffset(); const int32 Cardinality = ChannelItem->GetCardinality(); const TConstArrayView<float> QueryValues = ViewModel->GetQueryVector(); if (DataOffset + Cardinality <= QueryValues.Num()) { if (Cardinality > 1) { // using only one decimal to keep the string compact for (int32 i = 0; i < Cardinality; ++i) { if (i != 0) { StringBuilder.Append(TEXT(", ")); } const float Value = QueryValues[i + DataOffset]; StringBuilder.Appendf(TEXT("%.1f"), Value); } } else { // using all the float digits const float Value = QueryValues[DataOffset]; StringBuilder.Appendf(TEXT("%f"), Value); } } } } return FText::FromString(StringBuilder.ToString()); })
269 Если (ChannelItem->GetDataOffset() == INDEX_NONE)
271   Если (ChannelItem->GetCompactLabel() == "[Stats]")
273     Возвращает SNew(STextBlock)
276   Если (ChannelItem->GetCompactLabel() == "PoseIndex")
278     Возвращает SNew(STextBlock) .Margin(FMargin(1.f, 1.f, 1.f, 1.f)) .Text_Lambda([this, ColumnName]() -> FText { if (!ChannelItem->IsExpanded()) { if (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin()) { const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase(); if (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest)) { for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors()) { for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup) { if (*GetNameSafe(PreviewActor.GetActor()) == ColumnName) { const int32 PoseIdx = PreviewActor.GetCurrentPoseIndex(); FString PoseIdxString; PoseIdxString.AppendInt(PoseIdx); return FText::FromString(PoseIdxString); } } } } } } return FText::GetEmpty(); })
309   Если (ChannelItem->GetCompactLabel() == "SearchAssetIndex")
311     Возвращает SNew(STextBlock) .Margin(FMargin(1.f, 1.f, 1.f, 1.f)) .Text_Lambda([this, ColumnName]() -> FText { if (!ChannelItem->IsExpanded()) { if (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin()) { const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase(); if (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest)) { for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors()) { for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup) { if (*GetNameSafe(PreviewActor.GetActor()) == ColumnName) { const int32 AssetIdx = PreviewActor.GetIndexAssetIndex(); FString AssetIdxString; AssetIdxString.AppendInt(AssetIdx); return FText::FromString(AssetIdxString); } } } } } } return FText::GetEmpty(); })
342   Если (ChannelItem->GetCompactLabel() == "SourceAssetIndex")
344     Возвращает SNew(STextBlock) .Margin(FMargin(1.f, 1.f, 1.f, 1.f)) .Text_Lambda([this, ColumnName]() -> FText { if (!ChannelItem->IsExpanded()) { if (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin()) { const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase(); if (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest)) { for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors()) { for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup) { if (*GetNameSafe(PreviewActor.GetActor()) == ColumnName) { const TConstArrayView<FSearchIndexAsset> Assets = PoseSearchDatabase->GetSearchIndex().Assets; const int32 AssetIdx = PreviewActor.GetIndexAssetIndex(); if (Assets.IsValidIndex(AssetIdx)) { FString SourceAssetIndexString; SourceAssetIndexString.AppendInt(Assets[AssetIdx].GetSourceAssetIdx()); return FText::FromString(SourceAssetIndexString); } } } } } } } return FText::GetEmpty(); })
379   Если (ChannelItem->GetCompactLabel() == "BlendParams")
381     Возвращает SNew(STextBlock) .Margin(FMargin(1.f, 1.f, 1.f, 1.f)) .Text_Lambda([this, ColumnName]() -> FText { if (!ChannelItem->IsExpanded()) { if (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin()) { const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase(); if (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest)) { for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors()) { for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup) { if (*GetNameSafe(PreviewActor.GetActor()) == ColumnName) { const TConstArrayView<FSearchIndexAsset> Assets = PoseSearchDatabase->GetSearchIndex().Assets; const int32 AssetIdx = PreviewActor.GetIndexAssetIndex(); if (Assets.IsValidIndex(AssetIdx)) { const FVector BlendParameters = Assets[AssetIdx].GetBlendParameters(); FString BlendParamsString = FString::Printf(TEXT("%f, %f"), BlendParameters.X, BlendParameters.Y); return FText::FromString(BlendParamsString); } } } } } } } return FText::GetEmpty(); })
417 Возвращает SNew(STextBlock) .Margin(FMargin(1.f, 1.f, 1.f, 1.f)) .Text_Lambda([this, ColumnName]() -> FText { TStringBuilder<256> StringBuilder; const int32 DataOffset = ChannelItem->GetDataOffset(); const int32 Cardinality = ChannelItem->GetCardinality(); if (!ChannelItem->IsExpanded() && DataOffset != INDEX_NONE && Cardinality != INDEX_NONE) { if (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin()) { const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase(); if (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest)) { TArray<float> BufferUsedForReconstruction; for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors()) { for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup) { if (*GetNameSafe(PreviewActor.GetActor()) == ColumnName) { const int32 PoseIdx = PreviewActor.GetCurrentPoseIndex(); const TConstArrayView<float> PoseValues = PoseSearchDatabase->GetSearchIndex().GetPoseValuesSafe(PoseIdx, BufferUsedForReconstruction); if (Cardinality > 1) { // using only one decimal to keep the string compact for (int32 i = 0; i < Cardinality; ++i) { if (i != 0) { StringBuilder.Append(TEXT(", ")); } const int32 PoseValueIndex = i + DataOffset; if (PoseValueIndex < PoseValues.Num()) { const float Value = PoseValues[PoseValueIndex]; StringBuilder.Appendf(TEXT("%.1f"), Value); } else { StringBuilder.Append(TEXT("---")); } } } else { // using all the float digits if (DataOffset < PoseValues.Num()) { const float Value = PoseValues[DataOffset]; StringBuilder.Appendf(TEXT("%f"), Value); } else { StringBuilder.Append(TEXT("---")); } } return FText::FromString(StringBuilder.ToString()); } } } } } } return FText::GetEmpty(); })
```

<a id="sym-84485"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 231 · function

```
FText UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340102()
```

Лямбда AST · строки 231–266

```
230 Захват лямбды — [this, ColumnName]
232 Объявляет — TStringBuilder<256> StringBuilder;
233 Если (!ChannelItem->IsExpanded())
235   Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
237     Объявляет — const int32 DataOffset = ChannelItem->GetDataOffset();
238     Объявляет — const int32 Cardinality = ChannelItem->GetCardinality();
240     Объявляет — const TConstArrayView<float> QueryValues = ViewModel->GetQueryVector();
241     Если (DataOffset + Cardinality <= QueryValues.Num())
243       Если (Cardinality > 1)
246         Цикл — for (int32 i = 0; i < Cardinality; ++i)
248           Если (i != 0)
250             Вызывает StringBuilder.Append(TEXT(", "))
252           Объявляет — const float Value = QueryValues[i + DataOffset];
253           Вызывает StringBuilder.Appendf(TEXT("%.1f"), Value)
256       Иначе
259         Объявляет — const float Value = QueryValues[DataOffset];
260         Вызывает StringBuilder.Appendf(TEXT("%f"), Value)
265 Возвращает FText::FromString(StringBuilder.ToString())
```

<a id="sym-84486"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 281 · function

```
FText UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340202()
```

Лямбда AST · строки 281–306

```
280 Захват лямбды — [this, ColumnName]
282 Если (!ChannelItem->IsExpanded())
284   Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
286     Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
287     Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest))
289       Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
291         Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
293           Если (*GetNameSafe(PreviewActor.GetActor()) == ColumnName)
295             Объявляет — const int32 PoseIdx = PreviewActor.GetCurrentPoseIndex();
296             Объявляет — FString PoseIdxString;
297             Вызывает PoseIdxString.AppendInt(PoseIdx)
298             Возвращает FText::FromString(PoseIdxString)
305 Возвращает FText::GetEmpty()
```

<a id="sym-84487"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 314 · function

```
FText UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340302()
```

Лямбда AST · строки 314–339

```
313 Захват лямбды — [this, ColumnName]
315 Если (!ChannelItem->IsExpanded())
317   Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
319     Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
320     Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest))
322       Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
324         Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
326           Если (*GetNameSafe(PreviewActor.GetActor()) == ColumnName)
328             Объявляет — const int32 AssetIdx = PreviewActor.GetIndexAssetIndex();
329             Объявляет — FString AssetIdxString;
330             Вызывает AssetIdxString.AppendInt(AssetIdx)
331             Возвращает FText::FromString(AssetIdxString)
338 Возвращает FText::GetEmpty()
```

<a id="sym-84488"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 347 · function

```
FText UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340402()
```

Лямбда AST · строки 347–376

```
346 Захват лямбды — [this, ColumnName]
348 Если (!ChannelItem->IsExpanded())
350   Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
352     Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
353     Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest))
355       Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
357         Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
359           Если (*GetNameSafe(PreviewActor.GetActor()) == ColumnName)
361             Объявляет — const TConstArrayView<FSearchIndexAsset> Assets = PoseSearchDatabase->GetSearchIndex().Assets;
362             Объявляет — const int32 AssetIdx = PreviewActor.GetIndexAssetIndex();
363             Если (Assets.IsValidIndex(AssetIdx))
365               Объявляет — FString SourceAssetIndexString;
366               Вызывает SourceAssetIndexString.AppendInt(Assets[AssetIdx].GetSourceAssetIdx())
367               Возвращает FText::FromString(SourceAssetIndexString)
375 Возвращает FText::GetEmpty()
```

<a id="sym-84489"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 384 · function

```
FText UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340502()
```

Лямбда AST · строки 384–413

```
383 Захват лямбды — [this, ColumnName]
385 Если (!ChannelItem->IsExpanded())
387   Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
389     Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
390     Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest))
392       Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
394         Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
396           Если (*GetNameSafe(PreviewActor.GetActor()) == ColumnName)
398             Объявляет — const TConstArrayView<FSearchIndexAsset> Assets = PoseSearchDatabase->GetSearchIndex().Assets;
399             Объявляет — const int32 AssetIdx = PreviewActor.GetIndexAssetIndex();
400             Если (Assets.IsValidIndex(AssetIdx))
402               Объявляет — const FVector BlendParameters = Assets[AssetIdx].GetBlendParameters();
403               Объявляет — FString BlendParamsString = FString::Printf(TEXT("%f, %f"), BlendParameters.X, BlendParameters.Y);
404               Возвращает FText::FromString(BlendParamsString)
412 Возвращает FText::GetEmpty()
```

<a id="sym-84490"></a>

## UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 420 · function

```
FText UE::PoseSearch::SDatabaseDataDetailsTableRow::GenerateWidgetForColumn::__anona903a7340602()
```

Лямбда AST · строки 420–487

```
419 Захват лямбды — [this, ColumnName]
421 Объявляет — TStringBuilder<256> StringBuilder;
423 Объявляет — const int32 DataOffset = ChannelItem->GetDataOffset();
424 Объявляет — const int32 Cardinality = ChannelItem->GetCardinality();
426 Если (!ChannelItem->IsExpanded() && DataOffset != INDEX_NONE && Cardinality != INDEX_NONE)
428   Если (const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin())
430     Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
431     Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest))
433       Объявляет — TArray<float> BufferUsedForReconstruction;
434       Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
436         Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
438           Если (*GetNameSafe(PreviewActor.GetActor()) == ColumnName)
440             Объявляет — const int32 PoseIdx = PreviewActor.GetCurrentPoseIndex();
442             Объявляет — const TConstArrayView<float> PoseValues = PoseSearchDatabase->GetSearchIndex().GetPoseValuesSafe(PoseIdx, BufferUsedForReconstruction);
444             Если (Cardinality > 1)
447               Цикл — for (int32 i = 0; i < Cardinality; ++i)
449                 Если (i != 0)
451                   Вызывает StringBuilder.Append(TEXT(", "))
454                 Объявляет — const int32 PoseValueIndex = i + DataOffset;
455                 Если (PoseValueIndex < PoseValues.Num())
457                   Объявляет — const float Value = PoseValues[PoseValueIndex];
458                   Вызывает StringBuilder.Appendf(TEXT("%.1f"), Value)
460                 Иначе
462                   Вызывает StringBuilder.Append(TEXT("---"))
466             Иначе
469               Если (DataOffset < PoseValues.Num())
471                 Объявляет — const float Value = PoseValues[DataOffset];
472                 Вызывает StringBuilder.Appendf(TEXT("%f"), Value)
474               Иначе
476                 Вызывает StringBuilder.Append(TEXT("---"))
479             Возвращает FText::FromString(StringBuilder.ToString())
486 Возвращает FText::GetEmpty()
```

<a id="sym-84491"></a>

## UE::PoseSearch::SDatabaseDataDetails::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 491 · function

```
void UE::PoseSearch::SDatabaseDataDetails::Construct(const FArguments & Args,TSharedRef<FDatabaseViewModel> InEditorViewModel)
```

Выполняет присваивание EditorViewModel из InEditorViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в EditorViewModel значение InEditorViewModel
```

<a id="sym-84492"></a>

## UE::PoseSearch::SDatabaseDataDetails::TrackExpandedItems

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 496 · function

```
void UE::PoseSearch::SDatabaseDataDetails::TrackExpandedItems(const TArray<FChannelItemPtr> & ChannelItems,TMap<const FString,bool> & ExpandedItems)
```

AST · строки 496–503

```
498 Перебор — for (const FChannelItemPtr& ChannelItem : ChannelItems)
500   Вызывает TrackExpandedItems(ChannelItem->GetChannelItems(), ExpandedItems)
501   Записывает в ExpandedItems.FindOrAdd(ChannelItem->GetFullLabel()) значение ChannelItem->IsExpanded()
```

<a id="sym-84493"></a>

## UE::PoseSearch::SDatabaseDataDetails::SetExpandedItems

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 505 · function

```
void UE::PoseSearch::SDatabaseDataDetails::SetExpandedItems(TArray<FChannelItemPtr> & ChannelItems,const TMap<const FString,bool> & ExpandedItems,SChannelItemsTreeView * ChannelItemsTreeView)
```

AST · строки 505–519

```
507 Перебор — for (const FChannelItemPtr& ChannelItem : ChannelItems)
509   Вызывает SetExpandedItems(ChannelItem->GetChannelItems(), ExpandedItems, ChannelItemsTreeView)
511   Объявляет — bool bIsExpanded = false;
512   Если (const bool* IsExpandedPtr = ExpandedItems.Find(ChannelItem->GetFullLabel()))
514     Записывает в bIsExpanded значение *IsExpandedPtr
517   Вызывает ChannelItemsTreeView->SetItemExpansion(ChannelItem, bIsExpanded)
```

<a id="sym-84494"></a>

## UE::PoseSearch::SDatabaseDataDetails::Reconstruct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 521 · function

```
void UE::PoseSearch::SDatabaseDataDetails::Reconstruct()
```

AST · строки 521–624

```
523 Объявляет — const int32 MaxPreviewActors = UPoseSearchSettings::Get().MaxDatabaseEditorPreviewActors;
524 Объявляет — const TSharedPtr<FDatabaseViewModel> ViewModel = EditorViewModel.Pin();
526 Если (!ViewModel)
528   Вызывает ChannelItems.Reset()
529   Завершает вызов без значения
532 Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = ViewModel->GetPoseSearchDatabase();
533 Если (EAsyncBuildIndexResult::Success != FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(PoseSearchDatabase, ERequestAsyncBuildFlag::ContinueRequest))
535   Вызывает ChannelItems.Reset()
536   Завершает вызов без значения
539 Объявляет — TMap<const FString, bool> ExpandedItems;
540 Вызывает TrackExpandedItems(ChannelItems, ExpandedItems)
542 Вызывает ChannelItems.Reset()
544 Вызывает RebuildChannelItemsTreeRecursively(ChannelItems, PoseSearchDatabase->Schema->GetChannels(), PoseSearchDatabase->GetSearchIndex())
545 Вызывает RebuildChannelItemsStats(ChannelItems)
548 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = SNew(SHeaderRow);
549 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(TEXT("ChannelName")) .DefaultLabel(LOCTEXT("ChannelName_Header", "Channel Name")) .DefaultTooltip(LOCTEXT("ChannelName_ToolTip", "Channel Name")) .FillWidth(0.2f))
555 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(TEXT("DataOffset")) .DefaultLabel(LOCTEXT("DataOffset_Header", "Data Offset")) .DefaultTooltip(LOCTEXT("DataOffset_ToolTip", "Offset from the beginning of the features data")) .FillWidth(0.1f))
561 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(TEXT("Weight")) .DefaultLabel(LOCTEXT("Weight_Header", "Weight")) .DefaultTooltip(LOCTEXT("Weight_ToolTip", "Normalized weight of feature's contribution to pose comparisons.\nWeights are set on channels in the schema, and channels distribute weights over their features.\nWeights of all individual features are then normalized together so they sum to one.")) .FillWidth(0.1f))
567 Если (ViewModel->ShouldDrawQueryVector())
569   Вызывает HeaderRow->AddColumn( SHeaderRow::Column(TEXT("Query")) .DefaultLabel(LOCTEXT("Query_Header", "Query")) .DefaultTooltip(LOCTEXT("Query_ToolTip", "Query Values")))
575 Объявляет — int32 AddedColumns = 0;
576 Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
578   Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
580     Вызывает HeaderRow->AddColumn(SHeaderRow::Column(*GetNameSafe(PreviewActor.GetActor())) .DefaultLabel(FText::FromString(GetNameSafe(PreviewActor.GetSampler().GetAsset()))))
583     Операция — ++AddedColumns
584     Если (AddedColumns >= MaxPreviewActors)
586       Выходит из ближайшего цикла или switch — break;
590   Если (AddedColumns >= MaxPreviewActors)
592     Выходит из ближайшего цикла или switch — break;
596 Записывает в ChannelItemsTreeView значение SNew(SChannelItemsTreeView) .TreeItemsSource(&ChannelItems) .HeaderRow(HeaderRow) .OnGenerateRow_Lambda([this](FChannelItemPtr ChannelItem, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SDatabaseDataDetailsTableRow, OwnerTable, ChannelItem, EditorViewModel.Pin().ToSharedRef()); }) .OnGetChildren_Lambda([](FChannelItemPtr ChannelItem, TArray<FChannelItemPtr>& OutChildren) { OutChildren.Append(ChannelItem->GetChannelItems()); }) .OnExpansionChanged_Lambda([](FChannelItemPtr ChannelItem, bool bExpanded) { ChannelItem->SetExpanded(bExpanded); })
612 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.f) [ ChannelItemsTreeView.ToSharedRef() ] ]
623 Вызывает SetExpandedItems(ChannelItems, ExpandedItems, ChannelItemsTreeView.Get())
```

<a id="sym-84495"></a>

## UE::PoseSearch::SDatabaseDataDetails::Reconstruct::__anona903a7340702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 600 · function

```
UE::PoseSearch::SDatabaseDataDetails::Reconstruct::__anona903a7340702(FChannelItemPtr ChannelItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — [this]
601 Возвращает SNew(SDatabaseDataDetailsTableRow, OwnerTable, ChannelItem, EditorViewModel.Pin().ToSharedRef())
```

<a id="sym-84496"></a>

## UE::PoseSearch::SDatabaseDataDetails::Reconstruct::__anona903a7340802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 604 · function

```
UE::PoseSearch::SDatabaseDataDetails::Reconstruct::__anona903a7340802(FChannelItemPtr ChannelItem, TArray<FChannelItemPtr>& OutChildren)
```

Лямбда AST · строки 604–606

```
603 Захват лямбды — []
605 Вызывает OutChildren.Append(ChannelItem->GetChannelItems())
```

<a id="sym-84497"></a>

## UE::PoseSearch::SDatabaseDataDetails::Reconstruct::__anona903a7340902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 608 · function

```
UE::PoseSearch::SDatabaseDataDetails::Reconstruct::__anona903a7340902(FChannelItemPtr ChannelItem, bool bExpanded)
```

Лямбда AST · строки 608–610

```
607 Захват лямбды — []
609 Вызывает ChannelItem->SetExpanded(bExpanded)
```

<a id="sym-84498"></a>

## UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsTreeRecursively

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 626 · function

```
void UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsTreeRecursively(TArray<FChannelItemPtr> & ChannelItems,TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> Channels,const FSearchIndex & SearchIndex)
```

AST · строки 626–649

```
628 Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Channels)
630   Если (ChannelPtr)
632     Объявляет — TSharedRef<FChannelItem> ChannelItem = MakeShareable(new FChannelItem(ChannelPtr, INDEX_NONE, SearchIndex));
633     Вызывает ChannelItems.Add(ChannelItem)
635     Если (ChannelPtr->GetSubChannels().IsEmpty())
637       Цикл — for (int32 ChannelComponentIdx = 0; ChannelComponentIdx < ChannelPtr->GetChannelCardinality(); ++ChannelComponentIdx)
639         Объявляет — TSharedRef<FChannelItem> SubChannelItem = MakeShareable(new FChannelItem(ChannelPtr, ChannelComponentIdx, SearchIndex));
640         Вызывает ChannelItem->GetChannelItems().Add(SubChannelItem)
643     Иначе
645       Вызывает RebuildChannelItemsTreeRecursively(ChannelItem->GetChannelItems(), ChannelPtr->GetSubChannels(), SearchIndex)
```

<a id="sym-84499"></a>

## UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsStats

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseDataDetails.cpp, строка 651 · function

```
void UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsStats(TArray<FChannelItemPtr> & ChannelItems)
```

AST · строки 651–664

```
653 Объявляет — TSharedRef<FChannelItem> ChannelItem = MakeShareable(new FChannelItem("SDatabaseDataDetailsStats", "[Stats]"));
654 Вызывает ChannelItems.Add(ChannelItem)
656 Вызывает ChannelItem->GetChannelItems().Add(MakeShareable(new FChannelItem("SDatabaseDataDetailsPoseIndex", "PoseIndex")))
657 Вызывает ChannelItem->GetChannelItems().Add(MakeShareable(new FChannelItem("SDatabaseDataDetailsPoseIndex", "SearchAssetIndex")))
658 Вызывает ChannelItem->GetChannelItems().Add(MakeShareable(new FChannelItem("SDatabaseDataDetailsPoseIndex", "SourceAssetIndex")))
659 Вызывает ChannelItem->GetChannelItems().Add(MakeShareable(new FChannelItem("SDatabaseDataDetailsPoseIndex", "BlendParams")))
```

<a id="sym-84500"></a>

## UE::PoseSearch::FDatabaseEdMode::FDatabaseEdMode

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 16 · function

```
UE::PoseSearch::FDatabaseEdMode::FDatabaseEdMode()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-84501"></a>

## UE::PoseSearch::FDatabaseEdMode::~FDatabaseEdMode

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 20 · function

```
UE::PoseSearch::FDatabaseEdMode::~FDatabaseEdMode()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-84502"></a>

## UE::PoseSearch::FDatabaseEdMode::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 24 · function

```
void UE::PoseSearch::FDatabaseEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 24–45

```
26 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
28 Объявляет — FDatabaseViewportClient* PoseSearchDbViewportClient = static_cast<FDatabaseViewportClient*>(ViewportClient);
30 Если (PoseSearchDbViewportClient)
33   Вызывает PoseSearchDbViewportClient->Invalidate()
35   Если (!ViewModel)
37     Записывает в ViewModel значение PoseSearchDbViewportClient->GetAssetEditor()->GetViewModel()
41 Если (ViewModel)
43   Вызывает ViewModel->Tick(DeltaTime)
```

<a id="sym-84503"></a>

## UE::PoseSearch::FDatabaseEdMode::Render

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 47 · function

```
void UE::PoseSearch::FDatabaseEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 47–99

```
49 Если (ViewModel->IsShowBonesChecked())
51   Объявляет — const UPersonaOptions* PersonaOptions = GetDefault<UPersonaOptions>();
53   Объявляет — TArray<FTransform> WorldTransforms;
54   Объявляет — TArray<FLinearColor> BoneColors;
55   Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : ViewModel->GetPreviewActors())
57     Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
59       Объявляет — const UDebugSkelMeshComponent* MeshComponent = PreviewActor.GetDebugSkelMeshComponent();
60       Если (MeshComponent && MeshComponent->GetSkeletalMeshAsset() && MeshComponent->GetNumDrawTransform() > 0 && MeshComponent->SkeletonDrawMode != ESkeletonDrawMode::Hidden)
62         Вызывает WorldTransforms.SetNumUninitialized(MeshComponent->GetNumDrawTransform())
63         Вызывает BoneColors.SetNumUninitialized(MeshComponent->GetNumDrawTransform())
65         Объявляет — const TArray<FBoneIndexType>& DrawBoneIndices = MeshComponent->GetDrawBoneIndices();
66         Цикл — for (int32 Index = 0; Index < DrawBoneIndices.Num(); ++Index)
68           Объявляет — const int32 BoneIndex = DrawBoneIndices[Index];
69           Записывает в WorldTransforms[BoneIndex] значение MeshComponent->GetDrawTransform(BoneIndex) * MeshComponent->GetComponentTransform()
70           Записывает в BoneColors[BoneIndex] значение MeshComponent->GetBoneColor(BoneIndex)
74         Объявляет — const FLinearColor VirtualBoneColor = MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::GreyedOut ? PersonaOptions->DisabledBoneColor : PersonaOptions->VirtualBoneColor;
75         Перебор — for (int16 VirtualBoneIndex : MeshComponent->GetReferenceSkeleton().GetRequiredVirtualBones())
77           Записывает в BoneColors[VirtualBoneIndex] значение VirtualBoneColor
80         Объявляет — FSkelDebugDrawConfig DrawConfig;
81         Записывает в DrawConfig.BoneDrawMode значение (EBoneDrawMode::Type)PersonaOptions->DefaultBoneDrawSelection
82         Записывает в DrawConfig.BoneDrawSize значение 0.2f
83         Записывает в DrawConfig.bAddHitProxy значение false
84         Записывает в DrawConfig.bForceDraw значение false
85         Записывает в DrawConfig.bUseMultiColorAsDefaultColor значение GetDefault<UPersonaOptions>()->bShowBoneColors
86         Записывает в DrawConfig.DefaultBoneColor значение PersonaOptions->DefaultBoneColor
87         Записывает в DrawConfig.AffectedBoneColor значение PersonaOptions->AffectedBoneColor
88         Записывает в DrawConfig.SelectedBoneColor значение PersonaOptions->SelectedBoneColor
89         Записывает в DrawConfig.ParentOfSelectedBoneColor значение PersonaOptions->ParentOfSelectedBoneColor
91         Вызывает SkeletalDebugRendering::DrawBones(PDI, MeshComponent->GetComponentLocation(), DrawBoneIndices, MeshComponent->GetReferenceSkeleton(), WorldTransforms, MeshComponent->BonesOfInterest, BoneColors, TArray<TRefCountPtr<HHitProxy>>(), DrawConfig)
98 Вызывает FEdMode::Render(View, Viewport, PDI)
```

<a id="sym-84504"></a>

## UE::PoseSearch::FDatabaseEdMode::HandleClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 101 · function

```
bool UE::PoseSearch::FDatabaseEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 101–118

```
106 Если (HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy))
108   Если (ViewModel && IsValid(ActorHitProxy->Actor))
110     Вызывает ViewModel->ProcessSelectedActor(ActorHitProxy->Actor)
111     Возвращает true
115 Вызывает ViewModel->ProcessSelectedActor(nullptr)
117 Возвращает false
```

<a id="sym-84505"></a>

## UE::PoseSearch::FDatabaseEdMode::StartTracking

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 121 · function

```
bool UE::PoseSearch::FDatabaseEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат FEdMode::StartTracking с аргументами InViewportClient, InViewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FEdMode::StartTracking(InViewportClient, InViewport)
```

<a id="sym-84506"></a>

## UE::PoseSearch::FDatabaseEdMode::EndTracking

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 126 · function

```
bool UE::PoseSearch::FDatabaseEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат FEdMode::EndTracking с аргументами InViewportClient, InViewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FEdMode::EndTracking(InViewportClient, InViewport)
```

<a id="sym-84507"></a>

## UE::PoseSearch::FDatabaseEdMode::InputDelta

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 131 · function

```
bool UE::PoseSearch::FDatabaseEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Возвращает результат FEdMode::InputDelta с аргументами InViewportClient, InViewport, InDrag, InRot, InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–139

```
138 Возвращает FEdMode::InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
```

<a id="sym-84508"></a>

## UE::PoseSearch::FDatabaseEdMode::InputKey

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 141 · function

```
bool UE::PoseSearch::FDatabaseEdMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Возвращает результат FEdMode::InputKey с аргументами ViewportClient, Viewport, Key, Event. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–148

```
147 Возвращает FEdMode::InputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-84509"></a>

## UE::PoseSearch::FDatabaseEdMode::AllowWidgetMove

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 150 · function

```
bool UE::PoseSearch::FDatabaseEdMode::AllowWidgetMove()
```

Возвращает результат FEdMode::ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FEdMode::ShouldDrawWidget()
```

<a id="sym-84510"></a>

## UE::PoseSearch::FDatabaseEdMode::ShouldDrawWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 155 · function

```
bool UE::PoseSearch::FDatabaseEdMode::ShouldDrawWidget() const
```

Возвращает результат FEdMode::ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FEdMode::ShouldDrawWidget()
```

<a id="sym-84511"></a>

## UE::PoseSearch::FDatabaseEdMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 160 · function

```
bool UE::PoseSearch::FDatabaseEdMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат FEdMode::GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FEdMode::GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-84512"></a>

## UE::PoseSearch::FDatabaseEdMode::GetCustomInputCoordinateSystem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 165 · function

```
bool UE::PoseSearch::FDatabaseEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат FEdMode::GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FEdMode::GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-84513"></a>

## UE::PoseSearch::FDatabaseEdMode::GetWidgetLocation

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEdMode.cpp, строка 170 · function

```
FVector UE::PoseSearch::FDatabaseEdMode::GetWidgetLocation() const
```

Возвращает результат FEdMode::GetWidgetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-84514"></a>

## UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 55 · function

```
const UPoseSearchDatabase * UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase() const
```

AST · строки 55–58

```
57 Возвращает ViewModel.IsValid() ? ViewModel->GetPoseSearchDatabase() : nullptr
```

<a id="sym-84515"></a>

## UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 60 · function

```
UPoseSearchDatabase * UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase()
```

AST · строки 60–63

```
62 Возвращает ViewModel.IsValid() ? ViewModel->GetPoseSearchDatabase() : nullptr
```

<a id="sym-84516"></a>

## UE::PoseSearch::FDatabaseEditor::SetSelectedPoseIdx

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 65 · function

```
void UE::PoseSearch::FDatabaseEditor::SetSelectedPoseIdx(int32 PoseIdx,bool bDrawQuery,TConstArrayView<float> InQueryVector)
```

AST · строки 65–73

```
67 Если (ViewModel.IsValid())
69   Объявляет — const bool bClearSelection = !FSlateApplication::Get().GetModifierKeys().IsControlDown() || ViewModel->IsEditorSelection();
70   Объявляет — const int32 SourceAssetIdx = ViewModel->SetSelectedNode(PoseIdx, bClearSelection, bDrawQuery, InQueryVector);
71   Вызывает AssetTreeWidget->SetSelectedItem(SourceAssetIdx, bClearSelection)
```

<a id="sym-84517"></a>

## UE::PoseSearch::FDatabaseEditor::SetDrawQueryVector

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 75 · function

```
void UE::PoseSearch::FDatabaseEditor::SetDrawQueryVector(bool bValue)
```

AST · строки 75–81

```
77 Если (ViewModel.IsValid())
79   Вызывает ViewModel->SetDrawQueryVector(bValue)
```

<a id="sym-84518"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 83 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewBackwardEnd()
```

Передаёт управление ViewModel->PreviewBackwardEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает ViewModel->PreviewBackwardEnd()
```

<a id="sym-84519"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 88 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewBackwardStep()
```

Передаёт управление ViewModel->PreviewBackwardStep без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает ViewModel->PreviewBackwardStep()
```

<a id="sym-84520"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 93 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewBackward()
```

Передаёт управление ViewModel->PreviewBackward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает ViewModel->PreviewBackward()
```

<a id="sym-84521"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 98 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewPause()
```

Передаёт управление ViewModel->PreviewPause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает ViewModel->PreviewPause()
```

<a id="sym-84522"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 103 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewForward()
```

Передаёт управление ViewModel->PreviewForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает ViewModel->PreviewForward()
```

<a id="sym-84523"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 108 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewForwardStep()
```

Передаёт управление ViewModel->PreviewForwardStep без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает ViewModel->PreviewForwardStep()
```

<a id="sym-84524"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 113 · function

```
void UE::PoseSearch::FDatabaseEditor::PreviewForwardEnd()
```

Передаёт управление ViewModel->PreviewForwardEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает ViewModel->PreviewForwardEnd()
```

<a id="sym-84525"></a>

## UE::PoseSearch::FDatabaseEditor::InitAssetEditor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 118 · function

```
void UE::PoseSearch::FDatabaseEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPoseSearchDatabase * DatabaseAsset)
```

AST · строки 118–315

```
124 Если (!PreviewScene.IsValid())
126   Записывает в PreviewScene значение MakeShareable( new FDatabasePreviewScene( FPreviewScene::ConstructionValues() .SetCreatePhysicsScene(false) .SetTransactional(false) .ForceUseMovementComponentInNonGameWorld(true), StaticCastSharedRef<FDatabaseEditor>(AsShared())))
135   Вызывает PreviewScene->GetWorld()->GetWorldSettings()->SetIsTemporarilyHiddenInEditor(false)
139 Записывает в ViewModel значение MakeShared<FDatabaseViewModel>()
142 Записывает в DataDetails значение SNew(SDatabaseDataDetails, ViewModel.ToSharedRef())
145 Вызывает ViewModel->Initialize(DatabaseAsset, PreviewScene.ToSharedRef(), DataDetails.ToSharedRef())
148 Вызывает DataDetails->Reconstruct()
152 Объявляет — FDatabasePreviewRequiredArgs PreviewArgs( StaticCastSharedRef<FDatabaseEditor>(AsShared()), PreviewScene.ToSharedRef());
156 Записывает в PreviewWidget значение SNew(SDatabasePreview, PreviewArgs) .SliderColor_Lambda([this]() { return ViewModel->IsEditorSelection() ? FLinearColor::Red.CopyWithNewOpacity(0.5f) : FLinearColor::Blue.CopyWithNewOpacity(0.5f); }) .SliderScrubTime_Lambda([this]() { return ViewModel->GetPlayTime(); }) .SliderViewRange_Lambda([this]() { return ViewModel->GetPreviewPlayRange(); }) .OnSliderScrubPositionChanged_Lambda([this](float NewScrubPosition, bool bScrubbing) { ViewModel->SetPlayTime(NewScrubPosition, !bScrubbing); }) .OnBackwardEnd_Raw(this, &FDatabaseEditor::PreviewBackwardEnd) .OnBackwardStep_Raw(this, &FDatabaseEditor::PreviewBackwardStep) .OnBackward_Raw(this, &FDatabaseEditor::PreviewBackward) .OnPause_Raw(this, &FDatabaseEditor::PreviewPause) .OnForward_Raw(this, &FDatabaseEditor::PreviewForward) .OnForwardStep_Raw(this, &FDatabaseEditor::PreviewForwardStep) .OnForwardEnd_Raw(this, &FDatabaseEditor::PreviewForwardEnd)
183 Записывает в AssetTreeWidget значение SNew(SDatabaseAssetTree, ViewModel.ToSharedRef())
184 Вызывает AssetTreeWidget->RegisterOnSelectionChanged( SDatabaseAssetTree::FOnSelectionChanged::CreateSP( this, &FDatabaseEditor::OnAssetTreeSelectionChanged))
190 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
194 Объявляет — FDetailsViewArgs DatabaseDetailsArgs;
196 Записывает в DatabaseDetailsArgs.bHideSelectionTip значение true
197 Записывает в DatabaseDetailsArgs.NotifyHook значение this
200 Записывает в EditingAssetWidget значение PropertyModule.CreateDetailView(DatabaseDetailsArgs)
201 Вызывает EditingAssetWidget->SetObject(DatabaseAsset)
206 Объявляет — FDetailsViewArgs StatisticsOverviewDetailsArgs;
208 Записывает в StatisticsOverviewDetailsArgs.bHideSelectionTip значение true
209 Записывает в StatisticsOverviewDetailsArgs.NotifyHook значение this
210 Записывает в StatisticsOverviewDetailsArgs.bAllowSearch значение false
213 Записывает в StatisticsOverviewWidget значение PropertyModule.CreateDetailView(StatisticsOverviewDetailsArgs)
214 Вызывает StatisticsOverviewWidget->SetObject(nullptr)
217 Если (DatabaseAsset)
220   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(GetPoseSearchDatabase(), ERequestAsyncBuildFlag::ContinueRequest))
222     Вызывает RefreshStatisticsWidgetInformation()
226   Вызывает DatabaseAsset->UnregisterOnDerivedDataRebuild(this)
227   Вызывает DatabaseAsset->RegisterOnDerivedDataRebuild(UPoseSearchDatabase::FOnDerivedDataRebuild::CreateSP(this, &FDatabaseEditor::RefreshStatisticsWidgetInformation))
229   Вызывает DatabaseAsset->UnregisterOnSynchronizeWithExternalDependencies(this)
230   Вызывает DatabaseAsset->RegisterOnSynchronizeWithExternalDependencies(UPoseSearchDatabase::FOnDerivedDataRebuild::CreateSP(this, &FDatabaseEditor::RefreshEditor))
235 Записывает в AssetBrowserWidget значение SNew(SPoseSearchDatabaseAssetBrowser, ViewModel)
238 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_PoseSearchDatabaseEditor_Layout_v0.14") ->AddArea ( // Main application area FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FDatabaseEditorTabs::AssetTreeViewID, ETabState::OpenedTab) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(FDatabaseEditorTabs::AssetDetailsID, ETabState::OpenedTab) ->SetHideTabWell(false) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.8f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->AddTab(FDatabaseEditorTabs::ViewportID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(FDatabaseEditorTabs::AssetBrowserID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(FDatabaseEditorTabs::StatisticsOverview, ETabState::OpenedTab) ->AddTab(FDatabaseEditorTabs::PreviewSettingsID, ETabState::OpenedTab) ->AddTab(FDatabaseEditorTabs::DataDetailsID, ETabState::OpenedTab) ->AddTab(FDatabaseEditorTabs::SelectionDetailsID, ETabState::OpenedTab) ) ) ) );
301 Объявляет — const bool bCreateDefaultStandaloneMenuParam = true;
302 Объявляет — const bool bCreateDefaultToolbarParam = true;
303 Объявляет — const bool bIsToolbarFocusableParam = false;
304 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, PoseSearchDatabaseEditorAppName, StandaloneDefaultLayout, bCreateDefaultStandaloneMenuParam, bCreateDefaultToolbarParam, DatabaseAsset, bIsToolbarFocusableParam)
314 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-84526"></a>

## UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 158 · function

```
UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0102()
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this]
159 Возвращает ViewModel->IsEditorSelection() ? FLinearColor::Red.CopyWithNewOpacity(0.5f) : FLinearColor::Blue.CopyWithNewOpacity(0.5f)
```

<a id="sym-84527"></a>

## UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 162 · function

```
UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0202()
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this]
163 Возвращает ViewModel->GetPlayTime()
```

<a id="sym-84528"></a>

## UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 166 · function

```
UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0302()
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [this]
167 Возвращает ViewModel->GetPreviewPlayRange()
```

<a id="sym-84529"></a>

## UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 170 · function

```
UE::PoseSearch::FDatabaseEditor::InitAssetEditor::__anona6a28f1b0402(float NewScrubPosition, bool bScrubbing)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Вызывает ViewModel->SetPlayTime(NewScrubPosition, !bScrubbing)
```

<a id="sym-84530"></a>

## UE::PoseSearch::FDatabaseEditor::~FDatabaseEditor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 317 · function

```
UE::PoseSearch::FDatabaseEditor::~FDatabaseEditor()
```

AST · строки 317–344

```
319 Если (UObjectInitialized())
321   Перебор — for (TWeakObjectPtr<UObject>& Reflection : SelectionWidget.SelectedReflections)
323     Если (Reflection.IsValid())
325       Вызывает Reflection->RemoveFromRoot()
330 Если (CachedStatistics && UObjectInitialized())
332   Вызывает CachedStatistics->RemoveFromRoot()
333   Записывает в CachedStatistics значение nullptr
336 Если (ViewModel)
338   Если (UPoseSearchDatabase* DatabaseAsset = ViewModel->GetPoseSearchDatabase())
340     Вызывает DatabaseAsset->UnregisterOnDerivedDataRebuild(this)
341     Вызывает DatabaseAsset->UnregisterOnSynchronizeWithExternalDependencies(this)
```

<a id="sym-84531"></a>

## UE::PoseSearch::FDatabaseEditor::RegisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 346 · function

```
void UE::PoseSearch::FDatabaseEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 346–409

```
348 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory( LOCTEXT("WorkspaceMenu_PoseSearchDbEditor", "Pose Search Database Editor"))
350 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
352 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
354 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::ViewportID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
361 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::AssetDetailsID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_AssetDetails)) .SetDisplayName(LOCTEXT("DatabaseDetailsTab", "Database Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
368 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::PreviewSettingsID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
375 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::AssetTreeViewID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_AssetTreeView)) .SetDisplayName(LOCTEXT("TreeViewTab", "Tree View")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
382 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::SelectionDetailsID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_SelectionDetails)) .SetDisplayName(LOCTEXT("SelectionDetailsTab", "Selection Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
389 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::StatisticsOverview, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_StatisticsOverview)) .SetDisplayName(LOCTEXT("StatisticsOverviewTab", "Statistics Overview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
396 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::DataDetailsID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_DataDetails)) .SetDisplayName(LOCTEXT("DataDetailsTab", "Data Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
403 Вызывает InTabManager->RegisterTabSpawner( FDatabaseEditorTabs::AssetBrowserID, FOnSpawnTab::CreateSP(this, &FDatabaseEditor::SpawnTab_AssetBrowser)) .SetDisplayName(LOCTEXT("AssetBrowserTab", "Asset Browser")) .SetGroup(WorkspaceMenuCategoryRef)
```

<a id="sym-84532"></a>

## UE::PoseSearch::FDatabaseEditor::UnregisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 411 · function

```
void UE::PoseSearch::FDatabaseEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 411–423

```
413 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
415 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::ViewportID)
416 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::AssetDetailsID)
417 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::PreviewSettingsID)
418 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::AssetTreeViewID)
419 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::SelectionDetailsID)
420 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::StatisticsOverview)
421 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::DataDetailsID)
422 Вызывает InTabManager->UnregisterTabSpawner(FDatabaseEditorTabs::AssetBrowserID)
```

<a id="sym-84533"></a>

## UE::PoseSearch::FDatabaseEditor::GetToolkitFName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 425 · function

```
FName UE::PoseSearch::FDatabaseEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "PoseSearchDatabaseEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает FName("PoseSearchDatabaseEditor")
```

<a id="sym-84534"></a>

## UE::PoseSearch::FDatabaseEditor::GetBaseToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 430 · function

```
FText UE::PoseSearch::FDatabaseEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PoseSearchDatabaseEditorAppLabel", "Pose Search Database Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает LOCTEXT("PoseSearchDatabaseEditorAppLabel", "Pose Search Database Editor")
```

<a id="sym-84535"></a>

## UE::PoseSearch::FDatabaseEditor::GetToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 435 · function

```
FText UE::PoseSearch::FDatabaseEditor::GetToolkitName() const
```

AST · строки 435–440

```
437 Объявляет — FFormatNamedArguments Args;
438 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(GetNameSafe(GetPoseSearchDatabase())))
439 Возвращает FText::Format(LOCTEXT("PoseSearchDatabaseEditorToolkitName", "{AssetName}"), Args)
```

<a id="sym-84536"></a>

## UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabColorScale

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 442 · function

```
FLinearColor UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabColorScale() const
```

AST · строки 442–445

```
444 Возвращает FLinearColor::White
```

<a id="sym-84537"></a>

## UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabPrefix

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 447 · function

```
FString UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "PoseSearchDatabaseEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает TEXT("PoseSearchDatabaseEditor")
```

<a id="sym-84538"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_Viewport

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 452 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 452–464

```
454 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::ViewportID)
456 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"));
458 Если (PreviewWidget.IsValid())
460   Вызывает SpawnedTab->SetContent(PreviewWidget.ToSharedRef())
463 Возвращает SpawnedTab
```

<a id="sym-84539"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetDetails

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 466 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

AST · строки 466–475

```
468 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::AssetDetailsID)
470 Возвращает SNew(SDockTab) .Label(LOCTEXT("Database_Details_Title", "Database Details")) [ EditingAssetWidget.ToSharedRef() ]
```

<a id="sym-84540"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_PreviewSettings

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 477 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 477–493

```
479 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::PreviewSettingsID)
481 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
483 Объявляет — TSharedRef<SWidget> InWidget = AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef());
486 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ InWidget ];
492 Возвращает SpawnedTab
```

<a id="sym-84541"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetTreeView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 495 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetTreeView(const FSpawnTabArgs & Args)
```

AST · строки 495–504

```
497 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::AssetTreeViewID)
499 Возвращает SNew(SDockTab) .Label(LOCTEXT("AssetTreeView_Title", "Asset List")) [ AssetTreeWidget.ToSharedRef() ]
```

<a id="sym-84542"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_SelectionDetails

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 506 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_SelectionDetails(const FSpawnTabArgs & Args)
```

AST · строки 506–521

```
508 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::SelectionDetailsID)
510 Вызывает SAssignNew(DetailsContainer, SVerticalBox)
512 Возвращает SNew(SDockTab) .Label(LOCTEXT("SelectionDetails_Title", "Selection Details")) [ SNew(SScrollBox) +SScrollBox::Slot() [ DetailsContainer.ToSharedRef() ] ]
```

<a id="sym-84543"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_StatisticsOverview

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 523 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_StatisticsOverview(const FSpawnTabArgs & Args) const
```

AST · строки 523–536

```
525 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::StatisticsOverview)
527 Возвращает SNew(SDockTab) .Label(LOCTEXT("StatisticsOverview_Title", "Statistics Overview")) [ SNew(SScrollBox) +SScrollBox::Slot() [ StatisticsOverviewWidget.ToSharedRef() ] ]
```

<a id="sym-84544"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_DataDetails

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 538 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_DataDetails(const FSpawnTabArgs & Args) const
```

AST · строки 538–547

```
540 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::DataDetailsID)
542 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataDetails_Title", "Data Details")) [ DataDetails.ToSharedRef() ]
```

<a id="sym-84545"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetBrowser

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 549 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetBrowser(const FSpawnTabArgs & Args) const
```

AST · строки 549–558

```
551 Вызывает check(Args.GetTabId() == FDatabaseEditorTabs::AssetBrowserID)
553 Возвращает SNew(SDockTab) .Label(LOCTEXT("AssetBrowser_Title", "Asset Browser")) [ AssetBrowserWidget.ToSharedRef() ]
```

<a id="sym-84546"></a>

## UE::PoseSearch::FDatabaseEditor::OnFinishedChangingSelectionProperties

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 560 · function

```
void UE::PoseSearch::FDatabaseEditor::OnFinishedChangingSelectionProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 560–606

```
562 Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
564   Если (IsValid(Database))
566     Объявляет — bool bModified = false;
567     Перебор — for (TWeakObjectPtr<UObject>& SelectedReflectionPtr : SelectionWidget.SelectedReflections)
569       Если (UPoseSearchDatabaseAnimationAssetReflection* SelectionReflection = Cast<UPoseSearchDatabaseAnimationAssetReflection>(SelectedReflectionPtr.Pin().Get()))
572         Если (UObject* AnimationAsset = SelectionReflection->DatabaseAnimationAsset.GetAnimationAsset())
574           Если (AnimationAsset->IsA<UAnimSequenceBase>())
576             Объявляет — const float PlayLength = SelectionReflection->DatabaseAnimationAsset.GetPlayLength(FVector::ZeroVector);
577             Объявляет — const FFloatInterval ClampedSamplingRange(FMath::Clamp(SelectionReflection->DatabaseAnimationAsset.SamplingRange.Min, 0.0f, PlayLength), FMath::Clamp(SelectionReflection->DatabaseAnimationAsset.SamplingRange.Max, 0.0f, PlayLength));
578             Если (ClampedSamplingRange != SelectionReflection->DatabaseAnimationAsset.SamplingRange)
580               Записывает в SelectionReflection->DatabaseAnimationAsset.SamplingRange значение ClampedSamplingRange
585         Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAssetPtr = Database->GetDatabaseAnimationAsset(SelectionReflection->SourceAssetIdx))
587           Если (*DatabaseAnimationAssetPtr != SelectionReflection->DatabaseAnimationAsset)
589             Если (!bModified)
591               Вызывает Database->Modify()
592               Записывает в bModified значение true
594             Вызывает Database->SetAnimationAssetAt(SelectionReflection->DatabaseAnimationAsset, SelectionReflection->SourceAssetIdx)
600     Если (bModified)
602       Вызывает Database->PostEditChange()
```

<a id="sym-84547"></a>

## UE::PoseSearch::FDatabaseEditor::OnAssetTreeSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 608 · function

```
void UE::PoseSearch::FDatabaseEditor::OnAssetTreeSelectionChanged(const TArrayView<TSharedPtr<FDatabaseAssetTreeNode>> & SelectedItems,ESelectInfo::Type SelectionType)
```

AST · строки 608–659

```
613 Перебор — for (TWeakObjectPtr<UObject>& Reflection : SelectionWidget.SelectedReflections)
615   Если (Reflection.IsValid())
617     Вызывает Reflection->RemoveFromRoot()
620 Вызывает SelectionWidget.SelectedReflections.Reset()
622 Объявляет — const UPoseSearchDatabase* PoseSearchDatabase = GetPoseSearchDatabase();
623 Если (PoseSearchDatabase && SelectedItems.Num() > 0)
625   Перебор — for (TSharedPtr<FDatabaseAssetTreeNode>& SelectedItem : SelectedItems)
627     Если (SelectedItem.IsValid())
629       Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = PoseSearchDatabase->GetDatabaseAnimationAsset(SelectedItem->SourceAssetIdx))
631         Объявляет — UPoseSearchDatabaseAnimationAssetReflection* NewSelectionReflection = NewObject<UPoseSearchDatabaseAnimationAssetReflection>();
632         Вызывает NewSelectionReflection->AddToRoot()
633         Записывает в NewSelectionReflection->DatabaseAnimationAsset значение *DatabaseAnimationAsset
634         Записывает в NewSelectionReflection->SourceAssetIdx значение SelectedItem->SourceAssetIdx
635         Вызывает NewSelectionReflection->SetFlags(RF_Transactional)
637         Вызывает GetInitializedSelectionWidget().SelectedReflections.Add(NewSelectionReflection)
643 Если (SelectionWidget.DetailView.IsValid())
645   Если (SelectionWidget.SelectedReflections.IsEmpty())
647     Вызывает SelectionWidget.DetailView->SetObject(nullptr, true)
649   Иначе
651     Вызывает SelectionWidget.DetailView->SetObjects(SelectionWidget.SelectedReflections)
655 Если (SelectionType != ESelectInfo::Direct)
657   Вызывает ViewModel->SetSelectedNodes(SelectedItems)
```

<a id="sym-84548"></a>

## UE::PoseSearch::FDatabaseEditor::GetInitializedSelectionWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 661 · function

```
FDatabaseEditor::FSelectionWidget & UE::PoseSearch::FDatabaseEditor::GetInitializedSelectionWidget()
```

Границы Ctags · строки 661–692

```
663 Если (SelectionWidget.DetailView.IsValid())
665   Возвращает SelectionWidget
668 Объявляет — FDetailsViewArgs SelectionDetailsArgs;
670 Записывает в SelectionDetailsArgs.bHideSelectionTip значение true
671 Записывает в SelectionDetailsArgs.NotifyHook значение this
672 Записывает в SelectionDetailsArgs.bShowScrollBar значение false
675 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
676 Записывает в SelectionWidget.DetailView значение PropertyModule.CreateDetailView(SelectionDetailsArgs)
677 Вызывает SelectionWidget.DetailView->SetObject(nullptr)
678 Вызывает SelectionWidget.DetailView->OnFinishedChangingProperties().AddSP( this, &FDatabaseEditor::OnFinishedChangingSelectionProperties)
682 Если (DetailsContainer)
684   Операция — DetailsContainer->AddSlot() .AutoHeight() [ SelectionWidget.DetailView.ToSharedRef() ]
691 Возвращает SelectionWidget
```

<a id="sym-84549"></a>

## UE::PoseSearch::FDatabaseEditor::RefreshStatisticsWidgetInformation

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 694 · function

```
void UE::PoseSearch::FDatabaseEditor::RefreshStatisticsWidgetInformation()
```

AST · строки 694–705

```
696 Если (CachedStatistics)
698   Вызывает CachedStatistics->RemoveFromRoot()
701 Записывает в CachedStatistics значение NewObject<UPoseSearchDatabaseStatistics>()
702 Вызывает CachedStatistics->AddToRoot()
703 Вызывает CachedStatistics->Initialize(GetPoseSearchDatabase())
704 Вызывает StatisticsOverviewWidget->SetObject(CachedStatistics)
```

<a id="sym-84550"></a>

## UE::PoseSearch::FDatabaseEditor::RefreshEditor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditor.cpp, строка 707 · function

```
void UE::PoseSearch::FDatabaseEditor::RefreshEditor()
```

Передаёт управление AssetTreeWidget->RefreshTreeView с аргументами false, true. Сам вызов записан как отдельная инструкция.

AST · строки 707–710

```
709 Вызывает AssetTreeWidget->RefreshTreeView(false, true)
```

<a id="sym-84551"></a>

## UPoseSearchDatabaseEditorClipboardContent::CopyDatabaseItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 21 · function

```
void UPoseSearchDatabaseEditorClipboardContent::CopyDatabaseItem(const FPoseSearchDatabaseAnimationAssetBase * InItem)
```

AST с фрагментами · строки 21–34

```
23 Вызывает check(InItem != nullptr)
25 Объявляет — UPoseSearchDatabaseItemCopyObject* CopyObj = NewObject<UPoseSearchDatabaseItemCopyObject>((UObject*)GetTransientPackage(), UPoseSearchDatabaseItemCopyObject::StaticClass(), NAME_None, RF_Transient);
27 Объявляет — UClass* AnimationAssetStaticClass = InItem->GetAnimationAssetStaticClass();
28 Вызывает check(AnimationAssetStaticClass)
29 Записывает в CopyObj->ClassName значение AnimationAssetStaticClass->GetFName()
30 Вызывает FPoseSearchDatabaseAnimationAsset::StaticStruct()->ExportText(CopyObj->Content, InItem, nullptr, nullptr, PPF_None, nullptr)
33 Вызывает DatabaseItems.Add(CopyObj)
```

<a id="sym-84552"></a>

## UPoseSearchDatabaseEditorClipboardContent::CopyToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 36 · function

```
void UPoseSearchDatabaseEditorClipboardContent::CopyToClipboard()
```

AST · строки 36–46

```
39 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
42 Объявляет — FStringOutputDevice Archive;
43 Объявляет — const FExportObjectInnerContext Context;
44 Вызывает UExporter::ExportToOutputDevice(&Context, this, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, this->GetOuter())
45 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-84553"></a>

## UPoseSearchDatabaseEditorClipboardContent::PasteToDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 48 · function

```
void UPoseSearchDatabaseEditorClipboardContent::PasteToDatabase(UPoseSearchDatabase * InTargetDatabase) const
```

AST с фрагментами · строки 48–62

```
50 Вызывает check(InTargetDatabase != nullptr)
52 Вызывает InTargetDatabase->Modify()
54 Перебор — for (TObjectPtr<UPoseSearchDatabaseItemCopyObject> Item : DatabaseItems)
56   Объявляет — FPoseSearchDatabaseAnimationAsset NewAsset;
57   Вызывает FPoseSearchDatabaseAnimationAsset::StaticStruct()->ImportText(*Item->Content, &NewAsset, nullptr, PPF_None, GLog, FPoseSearchDatabaseAnimationAsset::StaticStruct()->GetName())
58   Вызывает InTargetDatabase->AddAnimationAsset(NewAsset)
61 Вызывает InTargetDatabase->PostEditChange()
```

<a id="sym-84554"></a>

## FPoseSearchDatabaseEditorClipboardContentTextFactory::FPoseSearchDatabaseEditorClipboardContentTextFactory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 68 · function

```
FPoseSearchDatabaseEditorClipboardContentTextFactory::FPoseSearchDatabaseEditorClipboardContentTextFactory()
```

AST · строки 68–72

```
69 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , ClipboardContent(nullptr)
71 Пустое тело функции.
```

<a id="sym-84555"></a>

## FPoseSearchDatabaseEditorClipboardContentTextFactory::CanCreateClass

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 78 · function

```
bool FPoseSearchDatabaseEditorClipboardContentTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 78–85

```
80 Если (InObjectClass->IsChildOf(UPoseSearchDatabaseEditorClipboardContent::StaticClass()))
82   Возвращает true
84 Возвращает false
```

<a id="sym-84556"></a>

## FPoseSearchDatabaseEditorClipboardContentTextFactory::ProcessConstructedObject

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 87 · function

```
void FPoseSearchDatabaseEditorClipboardContentTextFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST · строки 87–93

```
89 Если (CreatedObject->IsA<UPoseSearchDatabaseEditorClipboardContent>())
91   Записывает в ClipboardContent значение CastChecked<UPoseSearchDatabaseEditorClipboardContent>(CreatedObject)
```

<a id="sym-84557"></a>

## UPoseSearchDatabaseEditorClipboardContent::CanPasteContentFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 96 · function

```
bool UPoseSearchDatabaseEditorClipboardContent::CanPasteContentFromClipboard(const FString & InTextToImport)
```

AST · строки 96–100

```
98 Объявляет — const FPoseSearchDatabaseEditorClipboardContentTextFactory ClipboardContentFactory;
99 Возвращает ClipboardContentFactory.CanCreateObjectsFromText(InTextToImport)
```

<a id="sym-84558"></a>

## UPoseSearchDatabaseEditorClipboardContent::CreateFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 102 · function

```
UPoseSearchDatabaseEditorClipboardContent * UPoseSearchDatabaseEditorClipboardContent::CreateFromClipboard()
```

AST · строки 102–117

```
105 Объявляет — FString ClipboardText;
106 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
109 Если (CanPasteContentFromClipboard(ClipboardText))
111   Объявляет — FPoseSearchDatabaseEditorClipboardContentTextFactory ClipboardContentFactory;
112   Вызывает ClipboardContentFactory.ProcessBuffer((UObject*)GetTransientPackage(), RF_Transactional, ClipboardText)
113   Возвращает ClipboardContentFactory.ClipboardContent
116 Возвращает nullptr
```

<a id="sym-84559"></a>

## UPoseSearchDatabaseEditorClipboardContent::Create

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.cpp, строка 119 · function

```
UPoseSearchDatabaseEditorClipboardContent * UPoseSearchDatabaseEditorClipboardContent::Create()
```

AST · строки 119–122

```
121 Возвращает NewObject<UPoseSearchDatabaseEditorClipboardContent>((UObject*)GetTransientPackage())
```

<a id="sym-84560"></a>

## UPoseSearchDatabaseEditorClipboardContent::CopyDatabaseItem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.h, строка 38 · prototype

```
void UPoseSearchDatabaseEditorClipboardContent::CopyDatabaseItem(const FPoseSearchDatabaseAnimationAssetBase * InItem)
```

[Разбор связанной реализации](symbols-0085.md#sym-84551)

Комментарий исходника

```
Store copy of database item.
```

<a id="sym-84561"></a>

## UPoseSearchDatabaseEditorClipboardContent::CopyToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.h, строка 41 · prototype

```
void UPoseSearchDatabaseEditorClipboardContent::CopyToClipboard()
```

[Разбор связанной реализации](symbols-0085.md#sym-84552)

Комментарий исходника

```
Copy contents to system's clipboard
```

<a id="sym-84562"></a>

## UPoseSearchDatabaseEditorClipboardContent::PasteToDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.h, строка 44 · prototype

```
void UPoseSearchDatabaseEditorClipboardContent::PasteToDatabase(UPoseSearchDatabase * InTargetDatabase) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84553)

Комментарий исходника

```
Paste all items from clipboard to a given pose search database. Note that this will mark the target database as dirty.
```

<a id="sym-84563"></a>

## UPoseSearchDatabaseEditorClipboardContent::CanPasteContentFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.h, строка 47 · prototype

```
bool UPoseSearchDatabaseEditorClipboardContent::CanPasteContentFromClipboard(const FString & InTextToImport)
```

[Разбор связанной реализации](symbols-0085.md#sym-84557)

Комментарий исходника

```
Determine if a pose search database clipboard content can be constructed from system's clipboard.
```

<a id="sym-84564"></a>

## UPoseSearchDatabaseEditorClipboardContent::CreateFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.h, строка 50 · prototype

```
UPoseSearchDatabaseEditorClipboardContent * UPoseSearchDatabaseEditorClipboardContent::CreateFromClipboard()
```

[Разбор связанной реализации](symbols-0085.md#sym-84558)

Комментарий исходника

```
Attempt to construct a pose search database clipboard content from system's clipboard. Will return nullptr if it fails to do so.
```

<a id="sym-84565"></a>

## UPoseSearchDatabaseEditorClipboardContent::Create

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorClipboard.h, строка 53 · prototype

```
UPoseSearchDatabaseEditorClipboardContent * UPoseSearchDatabaseEditorClipboardContent::Create()
```

[Разбор связанной реализации](symbols-0085.md#sym-84559)

Комментарий исходника

```
Create new transient clipboard content object
```

<a id="sym-84566"></a>

## UE::PoseSearch::FDatabaseEditorCommands::RegisterCommands

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorCommands.cpp, строка 9 · function

```
void UE::PoseSearch::FDatabaseEditorCommands::RegisterCommands()
```

AST · строки 9–16

```
11 Вызывает UI_COMMAND(ShowDisplayRootMotionSpeed, "Display Root Motion Speed", "Show root motion speed for the selected item", EUserInterfaceActionType::ToggleButton, FInputChord())
12 Вызывает UI_COMMAND(ShowQuantizeAnimationToPoseData, "Quantize Animation To Pose Data", "Animations will not playing continuously, only using the associated pose quantized time", EUserInterfaceActionType::ToggleButton, FInputChord())
13 Вызывает UI_COMMAND(ShowBones, "Show All Bones", "Debug Draw All Bones", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(ShowDisplayBlockTransition, "Display Block Transition", "Show root motion samples (green) with block transition (red)", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(ShowDisplayEventData, "Display Events", "Show Events (blue)", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-84567"></a>

## UPoseSearchDatabaseStatistics::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorReflection.cpp, строка 15 · function

```
void UPoseSearchDatabaseStatistics::Initialize(const UPoseSearchDatabase * PoseSearchDatabase)
```

AST · строки 15–120

```
17 Объявляет — static FText TimeFormat = LOCTEXT("TimeFormat", "{0} {0}|plural(one=Second,other=Seconds)");
19 Если (IsValid(PoseSearchDatabase))
21   Объявляет — const UE::PoseSearch::FSearchIndex& SearchIndex = PoseSearchDatabase->GetSearchIndex();
24   Записывает в AnimationSequences значение PoseSearchDatabase->GetNumAnimationAssets()
26   Объявляет — const int32 SampleRate = FMath::Max(1, PoseSearchDatabase->Schema->SampleRate);
27   Записывает в TotalAnimationPosesInFrames значение SearchIndex.GetNumPoses()
28   Записывает в TotalAnimationPosesInTime значение FText::Format(TimeFormat, static_cast<double>(TotalAnimationPosesInFrames) / SampleRate)
30   Объявляет — uint32 NumOfSearchablePoses = 0;
31   Перебор — for (const UE::PoseSearch::FPoseMetadata& PoseMetadata : SearchIndex.PoseMetadata)
33     Если (!PoseMetadata.IsBlockTransition())
35       Операция — ++NumOfSearchablePoses
38   Записывает в SearchableFrames значение NumOfSearchablePoses
39   Записывает в SearchableTime значение FText::Format(TimeFormat, static_cast<double>(NumOfSearchablePoses) / SampleRate)
41   Записывает в SchemaCardinality значение PoseSearchDatabase->Schema->SchemaCardinality
43   Если (SchemaCardinality > 0)
45     Объявляет — const int32 TotalAnimationFeatureVectors = SearchIndex.GetNumValuesVectors(SchemaCardinality);
46     Записывает в PrunedFrames значение TotalAnimationPosesInFrames - TotalAnimationFeatureVectors
48   Иначе
50     Записывает в PrunedFrames значение 0
53   Если (PoseSearchDatabase->GetNumberOfPrincipalComponents() > 0)
55     Объявляет — const int32 TotalAnimationPCAFeatureVectors = SearchIndex.GetNumPCAValuesVectors(PoseSearchDatabase->GetNumberOfPrincipalComponents());
56     Записывает в PrunedPCAFrames значение TotalAnimationPosesInFrames - TotalAnimationPCAFeatureVectors
58   Иначе
60     Записывает в PrunedPCAFrames значение 0
66   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AverageSpeed = FText::Format(LOCTEXT("StatsAverageSpeed", "{0} cm/s"), SearchIndex.Stats.AverageSpeed);
68   Записывает в MaxSpeed значение FText::Format(LOCTEXT("StatsMaxSpeed", "{0} cm/s"), SearchIndex.Stats.MaxSpeed)
69   Записывает в AverageAcceleration значение FText::Format(LOCTEXT("StatsAverageAcceleration", "{0} cm/s²"), SearchIndex.Stats.AverageAcceleration)
70   Записывает в MaxAcceleration значение FText::Format(LOCTEXT("StatsMaxAcceleration", "{0} cm/s²"), SearchIndex.Stats.MaxAcceleration)
71   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Principal Component Analysis ExplainedVariance = SearchIndex.PCAExplainedVarianceEditorOnly * 100.f;
79   Объявляет — uint32 SourceAnimAssetsSizeCookedEstimateInBytes = 0;
80   Объявляет — TSet<const UObject*> Analyzed;
81   Объявляет — const int32 NumAnimationAssets = PoseSearchDatabase->GetNumAnimationAssets();
82   Вызывает Analyzed.Reserve(NumAnimationAssets)
83   Цикл — for (int32 AnimationAssetIndex = 0; AnimationAssetIndex < NumAnimationAssets; ++AnimationAssetIndex)
85     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = PoseSearchDatabase->GetDatabaseAnimationAsset(AnimationAssetIndex))
87       Объявляет — bool bAlreadyAnalyzed = false;
88       Вызывает Analyzed.Add(DatabaseAnimationAssetBase->GetAnimationAsset(), &bAlreadyAnalyzed)
89       Если (!bAlreadyAnalyzed && DatabaseAnimationAssetBase->GetAnimationAsset())
91         Обновляет SourceAnimAssetsSizeCookedEstimateInBytes операцией += с DatabaseAnimationAssetBase->GetApproxCookedSize()
96   Объявляет — const uint32 ValuesBytesSize = SearchIndex.Values.GetAllocatedSize();
97   Объявляет — const uint32 PCAValuesBytesSize = SearchIndex.PCAValues.GetAllocatedSize();
98   Объявляет — const uint32 KDTreeBytesSize = SearchIndex.KDTree.GetAllocatedSize();
99   Объявляет — const uint32 VPTreeBytesSize = SearchIndex.VPTree.GetAllocatedSize();
100   Объявляет — const uint32 ValuesVectorToPoseIndexesBytesSize = SearchIndex.ValuesVectorToPoseIndexes.GetAllocatedSize();
101   Объявляет — const uint32 PCAValuesVectorToPoseIndexesBytesSize = SearchIndex.PCAValuesVectorToPoseIndexes.GetAllocatedSize();
103   Объявляет — const uint32 PoseMetadataBytesSize = SearchIndex.PoseMetadata.GetAllocatedSize();
104   Объявляет — const uint32 AssetsBytesSize = SearchIndex.Assets.GetAllocatedSize();
105   Объявляет — const uint32 EventDataBytesSize = SearchIndex.EventData.GetAllocatedSize();
106   Объявляет — const uint32 OtherBytesSize = SearchIndex.PCAProjectionMatrix.GetAllocatedSize() + SearchIndex.Mean.GetAllocatedSize() + SearchIndex.WeightsSqrt.GetAllocatedSize();
107   Объявляет — const uint32 EstimatedDatabaseBytesSize = ValuesBytesSize + PCAValuesBytesSize + KDTreeBytesSize + VPTreeBytesSize + ValuesVectorToPoseIndexesBytesSize + PCAValuesVectorToPoseIndexesBytesSize + PoseMetadataBytesSize + AssetsBytesSize + EventDataBytesSize + OtherBytesSize + SourceAnimAssetsSizeCookedEstimateInBytes;
109   Записывает в ValuesSize значение FText::AsMemory(ValuesBytesSize)
110   Записывает в PCAValuesSize значение FText::AsMemory(PCAValuesBytesSize)
111   Записывает в KDTreeSize значение FText::AsMemory(KDTreeBytesSize)
112   Записывает в VPTreeSize значение FText::AsMemory(VPTreeBytesSize)
113   Записывает в PoseMetadataSize значение FText::AsMemory(PoseMetadataBytesSize)
114   Записывает в AssetsSize значение FText::AsMemory(AssetsBytesSize)
115   Записывает в EventDataSize значение FText::AsMemory(EventDataBytesSize)
116   Записывает в EstimatedDatabaseSize значение FText::AsMemory(EstimatedDatabaseBytesSize)
117   Записывает в SourceAnimAssetsSizeCookedEstimate значение FText::AsMemory(SourceAnimAssetsSizeCookedEstimateInBytes)
```

<a id="sym-84568"></a>

## UE::PoseSearch::FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorUtils.cpp, строка 12 · function

```
bool UE::PoseSearch::FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase(const UPoseSearchDatabase * InDatabase,const FAssetData & InAssetData)
```

AST с фрагментами · строки 12–75

```
14 Если (!InDatabase || !InDatabase->Schema)
16   Возвращает false
19 Объявляет — const TArray<FPoseSearchRoledSkeleton> RoledSkeletons = InDatabase->Schema->GetRoledSkeletons();
20 Если (RoledSkeletons.IsEmpty())
22   Возвращает false
25 Объявляет — const UClass* InAssetDataClass = InAssetData.GetClass();
26 Если (!InAssetDataClass)
28   Возвращает false
31 Если (RoledSkeletons.Num() == 1)
33   Если (RoledSkeletons[0].Skeleton && InAssetDataClass->IsChildOf(UAnimationAsset::StaticClass()) && RoledSkeletons[0].Skeleton->IsCompatibleForEditor(InAssetData))
37     Возвращает true
40   Возвращает false
43 Если (!InAssetDataClass->IsChildOf(UMultiAnimAsset::StaticClass()))
45   Возвращает false
49 Объявляет — const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(InAssetData.GetAsset());
50 Вызывает check(MultiAnimAsset)
52 Если (MultiAnimAsset->GetNumRoles() != RoledSkeletons.Num())
54   Возвращает false
57 Перебор — for (const FPoseSearchRoledSkeleton& RoledSkeleton : RoledSkeletons)
59   Если (const UAnimationAsset* RoledAnimationAsset = MultiAnimAsset->GetAnimationAsset(RoledSkeleton.Role))
61     Если (!RoledAnimationAsset->GetSkeleton()->IsCompatibleForEditor(RoledSkeleton.Skeleton))
63       Возвращает false
66   Иначе
69     Возвращает false
74 Возвращает true
```

<a id="sym-84569"></a>

## UE::PoseSearch::FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseEditorUtils.h, строка 14 · prototype

```
bool UE::PoseSearch::FPoseSearchEditorUtils::IsAssetCompatibleWithDatabase(const UPoseSearchDatabase * InDatabase,const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84568)

<a id="sym-84570"></a>

## UPoseSearchDatabaseFactory::UPoseSearchDatabaseFactory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseFactory.cpp, строка 15 · function

```
UPoseSearchDatabaseFactory::UPoseSearchDatabaseFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
20 Записывает в SupportedClass значение UPoseSearchDatabase::StaticClass()
```

<a id="sym-84571"></a>

## UPoseSearchDatabaseFactory::OnTargetSchemaSelected

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseFactory.cpp, строка 23 · function

```
void UPoseSearchDatabaseFactory::OnTargetSchemaSelected(const FAssetData & SelectedAsset)
```

AST · строки 23–27

```
25 Записывает в TargetSchema значение Cast<UPoseSearchSchema>(SelectedAsset.GetAsset())
26 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-84572"></a>

## UPoseSearchDatabaseFactory::ConfigureProperties

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseFactory.cpp, строка 29 · function

```
bool UPoseSearchDatabaseFactory::ConfigureProperties()
```

AST · строки 29–63

```
32 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
34 Объявляет — FAssetPickerConfig AssetPickerConfig;
37 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPoseSearchSchema::StaticClass()->GetClassPathName())
38 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
41 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UPoseSearchDatabaseFactory::OnTargetSchemaSelected)
44 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
46 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreatePoseSearchDatabaseOptions", "Pick Schema")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
59 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
60 Вызывает PickerWindow.Reset()
62 Возвращает TargetSchema != nullptr
```

<a id="sym-84573"></a>

## UPoseSearchDatabaseFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseFactory.cpp, строка 65 · function

```
UObject * UPoseSearchDatabaseFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 65–74

```
67 Объявляет — UPoseSearchDatabase* Database = nullptr;
68 Если (TargetSchema)
70   Записывает в Database значение NewObject<UPoseSearchDatabase>(InParent, Class, Name, Flags)
71   Записывает в Database->Schema значение TargetSchema
73 Возвращает Database
```

<a id="sym-84574"></a>

## UPoseSearchDatabaseFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseFactory.cpp, строка 76 · function

```
FString UPoseSearchDatabaseFactory::GetDefaultNewAssetName() const
```

AST · строки 76–79

```
78 Возвращает FString(TEXT("NewPoseSearchDatabase"))
```

<a id="sym-84575"></a>

## UE::PoseSearch::FDatabasePreviewScene::FDatabasePreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabasePreviewScene.cpp, строка 18 · function

```
UE::PoseSearch::FDatabasePreviewScene::FDatabasePreviewScene(ConstructionValues CVs,const TSharedRef<FDatabaseEditor> & Editor)
```

AST · строки 18–39

```
21 Инициализирует — : FAdvancedPreviewScene(CVs) , EditorPtr(Editor)
25 Объявляет — AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings(true);
26 Записывает в WorldSettings->bEnableWorldBoundsChecks значение false
31 Объявляет — AActor* FloorActor = GetWorld()->SpawnActor<AActor>(AActor::StaticClass(), FTransform());
32 Вызывает check(FloorActor)
34 Объявляет — static const FString NewName = FString(TEXT("FloorComponent"));
35 Вызывает FloorMeshComponent->Rename(*NewName, FloorActor)
37 Вызывает FloorActor->SetRootComponent(FloorMeshComponent)
```

<a id="sym-84576"></a>

## UE::PoseSearch::FDatabasePreviewScene::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabasePreviewScene.cpp, строка 41 · function

```
void UE::PoseSearch::FDatabasePreviewScene::Tick(float InDeltaTime)
```

AST · строки 41–59

```
43 Вызывает FAdvancedPreviewScene::Tick(InDeltaTime)
48 Если (PreviewWorld && !PreviewWorld->GetBegunPlay())
50   Цикл — for (FActorIterator It(PreviewWorld); It; ++It)
52     Вызывает It->DispatchBeginPlay()
55   Вызывает PreviewWorld->SetBegunPlay(true)
58 Вызывает GetWorld()->Tick(LEVELTICK_All, InDeltaTime)
```

<a id="sym-84577"></a>

## UE::PoseSearch::__anon3e5412400111::FindExistingPreviewAttachment

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 52 · function

```
USceneComponent * UE::PoseSearch::__anon3e5412400111::FindExistingPreviewAttachment(USceneComponent * Parent,UObject * Asset,FName AttachedTo)
```

AST · строки 52–68

```
54 Если (!Parent || !Asset)
56   Возвращает nullptr
59 Перебор — for (USceneComponent* Child : Parent->GetAttachChildren())
61   Если (Child && Child->GetAttachSocketName() == AttachedTo && FComponentAssetBrokerage::GetAssetFromComponent(Child) == Asset)
64     Возвращает Child
67 Возвращает nullptr
```

<a id="sym-84578"></a>

## UE::PoseSearch::__anon3e5412400111::AttachPreviewAssetToMesh

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 70 · function

```
void UE::PoseSearch::__anon3e5412400111::AttachPreviewAssetToMesh(USkeletalMeshComponent * Mesh,UObject * Asset,FName AttachedTo)
```

AST · строки 70–93

```
72 Если (!Mesh || !Asset || FindExistingPreviewAttachment(Mesh, Asset, AttachedTo))
74   Завершает вызов без значения
77 Объявляет — TSubclassOf<UActorComponent> ComponentClass = FComponentAssetBrokerage::GetPrimaryComponentForAsset(Asset->GetClass());
78 Если (!*ComponentClass || !ComponentClass->IsChildOf(USceneComponent::StaticClass()))
80   Завершает вызов без значения
83 Объявляет — USceneComponent* SceneComponent = NewObject<USceneComponent>(Mesh->GetOwner() ? (UObject*)Mesh->GetOwner() : (UObject*)Mesh, ComponentClass, NAME_None, RF_Transient);
84 Вызывает FComponentAssetBrokerage::AssignAssetToComponent(SceneComponent, Asset)
86 Если (UParticleSystemComponent* PSysComp = Cast<UParticleSystemComponent>(SceneComponent))
88   Вызывает PSysComp->SetTickGroup(TG_PostUpdateWork)
91 Вызывает SceneComponent->SetupAttachment(Mesh, AttachedTo)
92 Вызывает SceneComponent->RegisterComponent()
```

<a id="sym-84579"></a>

## UE::PoseSearch::__anon3e5412400111::RefreshPreviewAttachedAssets

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 95 · function

```
void UE::PoseSearch::__anon3e5412400111::RefreshPreviewAttachedAssets(UDebugSkelMeshComponent * Mesh)
```

AST · строки 95–134

```
97 Если (!Mesh)
99   Завершает вызов без значения
104 Объявляет — const TArray<TObjectPtr<USceneComponent>> ChildrenSnapshot = Mesh->GetAttachChildren();
105 Цикл — for (int32 Index = ChildrenSnapshot.Num() - 1; Index >= 0; --Index)
107   Объявляет — USceneComponent* Child = ChildrenSnapshot[Index];
108   Если (Child && FComponentAssetBrokerage::GetAssetFromComponent(Child))
110     Вызывает Child->DestroyComponent()
115 Если (USkeletalMesh* SkeletalMesh = Mesh->GetSkeletalMeshAsset())
117   Объявляет — FPreviewAssetAttachContainer& Container = SkeletalMesh->GetPreviewAttachedAssetContainer();
118   Цикл — for (int32 Index = 0; Index < Container.Num(); ++Index)
120     Объявляет — const FPreviewAttachedObjectPair& Pair = Container[Index];
121     Вызывает AttachPreviewAssetToMesh(Mesh, Pair.GetAttachedObject(), Pair.AttachedTo)
125   Если (const USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
127     Цикл — for (int32 Index = 0; Index < Skeleton->PreviewAttachedAssetContainer.Num(); ++Index)
129       Объявляет — const FPreviewAttachedObjectPair& Pair = Skeleton->PreviewAttachedAssetContainer[Index];
130       Вызывает AttachPreviewAssetToMesh(Mesh, Pair.GetAttachedObject(), Pair.AttachedTo)
```

<a id="sym-84580"></a>

## UE::PoseSearch::FDatabasePreviewActor::SpawnPreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 138 · function

```
bool UE::PoseSearch::FDatabasePreviewActor::SpawnPreviewActor(UWorld * World,const UPoseSearchDatabase * PoseSearchDatabase,int32 IndexAssetIdx,const FRole & Role,const FTransform & SamplerRootTransformOrigin,int32 PoseIdxForTimeOffset)
```

AST · строки 138–257

```
140 Вызывает check(PoseSearchDatabase && PoseSearchDatabase->Schema)
141 Объявляет — const FSearchIndex& SearchIndex = PoseSearchDatabase->GetSearchIndex();
142 Объявляет — const FSearchIndexAsset& IndexAsset = SearchIndex.Assets[IndexAssetIdx];
143 Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = PoseSearchDatabase->GetDatabaseAnimationAsset(IndexAsset.GetSourceAssetIdx());
144 Вызывает check(DatabaseAnimationAsset)
146 Объявляет — USkeleton* Skeleton = PoseSearchDatabase->Schema->GetSkeleton(Role);
147 Если (!Skeleton)
149   Вызывает UE_LOGF(LogPoseSearchEditor, Log, "Couldn't spawn preview Actor for asset %ls because its Role '%ls' is missing in Schema '%ls'", *GetNameSafe(DatabaseAnimationAsset->GetAnimationAsset()), *Role.ToString(), *PoseSearchDatabase->Schema->GetName())
150   Возвращает false
153 Объявляет — UAnimationAsset* PreviewAsset = Cast<UAnimationAsset>(DatabaseAnimationAsset->GetAnimationAssetForRole(Role));
154 Если (!PreviewAsset)
156   Возвращает false
159 Записывает в ActorRole значение Role
160 Записывает в IndexAssetIndex значение IndexAssetIdx
161 Записывает в CurrentPoseIndex значение INDEX_NONE
163 Объявляет — FActorSpawnParameters Params;
164 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
165 Записывает в ActorPtr значение World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, Params)
166 Вызывает ActorPtr->SetFlags(RF_Transient)
168 Объявляет — UDebugSkelMeshComponent* Mesh = NewObject<UDebugSkelMeshComponent>(ActorPtr.Get());
169 Вызывает Mesh->RegisterComponentWithWorld(World)
171 Объявляет — UAnimPreviewInstance* AnimInstance = NewObject<UAnimPreviewInstance>(Mesh);
172 Записывает в Mesh->PreviewInstance значение AnimInstance
173 Вызывает AnimInstance->InitializeAnimation()
175 Объявляет — USkeletalMesh* PreviewMesh = DatabaseAnimationAsset->GetPreviewMeshForRole(Role);
176 Если (!PreviewMesh)
178   Записывает в PreviewMesh значение PoseSearchDatabase->PreviewMesh
179   Если (!PreviewMesh)
181     Записывает в PreviewMesh значение Skeleton->GetPreviewMesh(true)
185 Вызывает Mesh->SetSkeletalMesh(PreviewMesh)
186 Вызывает RefreshPreviewAttachedAssets(Mesh)
187 Вызывает Mesh->EnablePreview(true, PreviewAsset)
189 Вызывает AnimInstance->SetAnimationAsset(PreviewAsset, IndexAsset.IsLooping(), 0.f)
190 Вызывает AnimInstance->SetBlendSpacePosition(IndexAsset.GetBlendParameters())
192 Если (IndexAsset.IsMirrored())
194   Объявляет — const UMirrorDataTable* MirrorDataTable = PoseSearchDatabase->Schema->GetMirrorDataTable(Role);
195   Вызывает AnimInstance->SetMirrorDataTable(MirrorDataTable)
198 Объявляет — const FMirrorDataCache MirrorDataCache(AnimInstance->GetMirrorDataTable(), AnimInstance->GetRequiredBonesOnAnyThread());
200 Вызывает Sampler.Init(PreviewAsset, SamplerRootTransformOrigin, IndexAsset.GetBlendParameters(), FAnimationAssetSampler::DefaultRootTransformSamplingRate, true, false)
202 Записывает в PlayTimeOffset значение 0.f
203 Если (PoseIdxForTimeOffset >= 0)
205   Записывает в PlayTimeOffset значение PoseSearchDatabase->GetRealAssetTime(PoseIdxForTimeOffset) - IndexAsset.GetFirstSampleTime(PoseSearchDatabase->Schema->SampleRate)
207   Если (DatabaseAnimationAsset->GetNumRoles() > 1)
211   Иначе
214     Объявляет — FTransform NewSamplerRootTransformOrigin = MirrorDataCache.MirrorTransform(Sampler.ExtractRootTransform(0.f));
215     Вызывает NewSamplerRootTransformOrigin.SetToRelativeTransform(MirrorDataCache.MirrorTransform(Sampler.ExtractRootTransform(PlayTimeOffset)))
216     Вызывает Sampler.SetRootTransformOrigin(NewSamplerRootTransformOrigin)
220 Вызывает AnimInstance->PlayAnim(IndexAsset.IsLooping(), 0.f)
221 Если (!ActorPtr->GetRootComponent())
223   Вызывает ActorPtr->SetRootComponent(Mesh)
226 Вызывает AnimInstance->SetPlayRate(0.f)
229 Объявляет — const int NumPoses = IndexAsset.GetNumPoses();
230 Вызывает Trajectory.Samples.SetNumUninitialized(NumPoses)
231 Вызывает TrajectorySpeed.SetNumUninitialized(NumPoses)
233 Цикл — for (int32 Index = 0; Index < NumPoses; ++Index)
235   Объявляет — const int32 IndexAssetPoseIdx = Index + IndexAsset.GetFirstPoseIdx();
236   Объявляет — const float IndexAssetPoseTime = IndexAsset.GetTimeFromPoseIndex(IndexAssetPoseIdx, PoseSearchDatabase->Schema->SampleRate);
237   Объявляет — const FTransform IndexAssetPoseTransform = MirrorDataCache.MirrorTransform(Sampler.ExtractRootTransform(IndexAssetPoseTime));
239   Вызывает Trajectory.Samples[Index].SetTransform(IndexAssetPoseTransform)
240   Записывает в Trajectory.Samples[Index].TimeInSeconds значение IndexAssetPoseTime
243 Цикл — for (int32 Index = 1; Index < NumPoses; ++Index)
245   Объявляет — const float DeltaAccumulatedSeconds = FMath::Max(UE_KINDA_SMALL_NUMBER, Trajectory.Samples[Index].TimeInSeconds - Trajectory.Samples[Index - 1].TimeInSeconds);
246   Объявляет — const FVector& Start = Trajectory.Samples[Index - 1].Position;
247   Объявляет — const FVector& End = Trajectory.Samples[Index].Position;
248   Записывает в TrajectorySpeed[Index] значение (Start - End).Length() / DeltaAccumulatedSeconds
251 Если (NumPoses > 0)
253   Записывает в TrajectorySpeed[0] значение NumPoses > 1 ? TrajectorySpeed[1] : 0.f
256 Возвращает true
```

<a id="sym-84581"></a>

## UE::PoseSearch::FDatabasePreviewActor::UpdatePreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 259 · function

```
void UE::PoseSearch::FDatabasePreviewActor::UpdatePreviewActor(const UPoseSearchDatabase * PoseSearchDatabase,float PlayTime,bool bQuantizeAnimationToPoseData)
```

AST · строки 259–325

```
261 Вызывает check(PoseSearchDatabase)
263 Объявляет — const FSearchIndex& SearchIndex = PoseSearchDatabase->GetSearchIndex();
265 Объявляет — UAnimPreviewInstance* AnimInstance = GetAnimPreviewInstanceInternal();
266 Если (!AnimInstance || !SearchIndex.Assets.IsValidIndex(IndexAssetIndex))
268   Завершает вызов без значения
271 Объявляет — const UAnimationAsset* PreviewAsset = AnimInstance->GetAnimationAsset();
272 Если (!PreviewAsset)
274   Завершает вызов без значения
277 Объявляет — UDebugSkelMeshComponent* Mesh = GetDebugSkelMeshComponent();
278 Если (!Mesh)
280   Завершает вызов без значения
283 Объявляет — const FSearchIndexAsset& IndexAsset = SearchIndex.Assets[IndexAssetIndex];
284 Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = PoseSearchDatabase->GetDatabaseAnimationAsset(IndexAsset.GetSourceAssetIdx());
286 Объявляет — USkeletalMesh* PreviewMesh = DatabaseAnimationAsset->GetPreviewMeshForRole(ActorRole);
287 Если (!PreviewMesh)
289   Записывает в PreviewMesh значение PoseSearchDatabase->PreviewMesh
290   Если (!PreviewMesh)
292     Если (USkeleton* Skeleton = PoseSearchDatabase->Schema->GetSkeleton(ActorRole))
294       Записывает в PreviewMesh значение Skeleton->GetPreviewMesh(true)
299 Если (Mesh->GetSkeletalMeshAsset() != PreviewMesh)
301   Вызывает Mesh->SetSkeletalMesh(PreviewMesh)
302   Вызывает RefreshPreviewAttachedAssets(Mesh)
305 Записывает в CurrentTime значение 0.f
306 Объявляет — float CurrentPlayTime = PlayTime + IndexAsset.GetFirstSampleTime(PoseSearchDatabase->Schema->SampleRate) + PlayTimeOffset;
307 Вызывает FAnimationRuntime::AdvanceTime(false, CurrentPlayTime, CurrentTime, IndexAsset.GetLastSampleTime(PoseSearchDatabase->Schema->SampleRate))
310 Записывает в CurrentPoseIndex значение IndexAsset.GetPoseIndexFromTime(CurrentTime, PoseSearchDatabase->Schema->SampleRate)
312 Записывает в QuantizedTime значение CurrentPoseIndex >= 0 ? PoseSearchDatabase->GetRealAssetTime(CurrentPoseIndex) : CurrentTime
313 Если (bQuantizeAnimationToPoseData)
315   Записывает в CurrentTime значение QuantizedTime
319 Вызывает AnimInstance->SetPosition(Sampler.ToNormalizedTime(CurrentTime))
320 Вызывает AnimInstance->SetPlayRate(0.f)
321 Вызывает AnimInstance->SetBlendSpacePosition(IndexAsset.GetBlendParameters())
323 Вызывает check(ActorPtr != nullptr)
324 Вызывает ActorPtr->SetActorTransform(Trajectory.GetSampleAtTime(CurrentTime).GetTransform())
```

<a id="sym-84582"></a>

## UE::PoseSearch::FDatabasePreviewActor::Destroy

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 327 · function

```
void UE::PoseSearch::FDatabasePreviewActor::Destroy()
```

AST · строки 327–333

```
329 Если (ActorPtr != nullptr)
331   Вызывает ActorPtr->Destroy()
```

<a id="sym-84583"></a>

## UE::PoseSearch::FDatabasePreviewActor::DrawPreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 335 · function

```
bool UE::PoseSearch::FDatabasePreviewActor::DrawPreviewActors(TConstArrayView<FDatabasePreviewActor> PreviewActors,const UPoseSearchDatabase * PoseSearchDatabase,bool bDisplayRootMotionSpeed,bool bDisplayBlockTransition,bool bDisplayEventData,TConstArrayView<float> QueryVector)
```

AST · строки 335–576

```
337 Объявляет — using namespace UE::PoseSearch;
339 Объявляет — UWorld* CommonWorld = nullptr;
340 Объявляет — int32 CommonCurrentPoseIndex = INDEX_NONE;
341 Ветка препроцессора — #if DO_CHECK
342   Объявляет — int32 CommonIndexAssetIndex = INDEX_NONE;
346 Объявляет — TArray<FChooserEvaluationContext, TInlineAllocator<PreallocatedRolesNum>> AnimContextsData;
347 Объявляет — TArray<FChooserEvaluationContext*, TInlineAllocator<PreallocatedRolesNum>> AnimContexts;
348 Объявляет — FRoleToIndex RoleToIndex;
349 Объявляет — TArray<FArchivedPoseHistory, TInlineAllocator<PreallocatedRolesNum>> ArchivedPoseHistories;
350 Объявляет — TArray<const IPoseHistory*, TInlineAllocator<PreallocatedRolesNum>> PoseHistories;
352 Объявляет — const int32 NumPreviewActors = PreviewActors.Num();
353 Если (NumPreviewActors > PreallocatedRolesNum)
356   Вызывает AnimContexts.Reserve(NumPreviewActors)
357   Вызывает RoleToIndex.Reserve(NumPreviewActors)
358   Вызывает ArchivedPoseHistories.Reserve(NumPreviewActors)
359   Вызывает PoseHistories.Reserve(NumPreviewActors)
362 Вызывает AnimContextsData.SetNum(NumPreviewActors)
364 Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActors)
366   Объявляет — const FSearchIndex& SearchIndex = PoseSearchDatabase->GetSearchIndex();
371   Если (!SearchIndex.Assets.IsValidIndex(PreviewActor.GetIndexAssetIndex()) || !SearchIndex.IsValidPoseIndex(PreviewActor.GetCurrentPoseIndex()))
374     Возвращает false
377   Объявляет — const UDebugSkelMeshComponent* Mesh = PreviewActor.GetDebugSkelMeshComponent();
378   Если (!Mesh)
380     Возвращает false
383   Если (!CommonWorld)
385     Записывает в CommonWorld значение Mesh->GetWorld()
387   Иначе
387     Если (CommonWorld != Mesh->GetWorld())
389       Возвращает false
393   Если (CommonCurrentPoseIndex == INDEX_NONE)
395     Записывает в CommonCurrentPoseIndex значение PreviewActor.GetCurrentPoseIndex()
397   Иначе
397     Если (CommonCurrentPoseIndex != PreviewActor.GetCurrentPoseIndex())
399       Вызывает checkNoEntry()
400       Возвращает false
403   Ветка препроцессора — #if DO_CHECK
404     Если (CommonIndexAssetIndex == INDEX_NONE)
406       Записывает в CommonIndexAssetIndex значение PreviewActor.GetIndexAssetIndex()
408     Иначе
408       Если (CommonIndexAssetIndex != PreviewActor.GetIndexAssetIndex())
410         Вызывает checkNoEntry()
411         Возвращает false
415   Объявляет — int Index = AnimContexts.Num();
416   Записывает в RoleToIndex.Add(PreviewActor.ActorRole) значение AnimContexts.Num()
417   Вызывает AnimContexts.Add(&AnimContextsData[Index])
418   Вызывает AnimContextsData[Index].AddObjectParam(const_cast<UDebugSkelMeshComponent*>(Mesh))
420   Объявляет — FArchivedPoseHistory& ArchivedPoseHistory = ArchivedPoseHistories.AddDefaulted_GetRef();
421   Записывает в ArchivedPoseHistory.Trajectory значение PreviewActor.Trajectory
423   Вызывает check(PoseSearchDatabase && PoseSearchDatabase->Schema)
424   Если (const USkeleton* Skeleton = PoseSearchDatabase->Schema->GetSkeleton(PreviewActor.ActorRole))
428     Объявляет — const TArray<FTransform>& RefBonePose = Skeleton->GetReferenceSkeleton().GetRefBonePose();
429     Объявляет — const FTransform& RefRootBone = RefBonePose[RootBoneIndexType];
431     Записывает в ArchivedPoseHistory.BoneToTransformMap.Add(RootBoneIndexType) значение RootBoneIndexType
432     Объявляет — FPoseHistoryEntry& PoseHistoryEntry = ArchivedPoseHistory.Entries.AddDefaulted_GetRef();
434     Вызывает PoseHistoryEntry.SetNum(1, true)
435     Вызывает PoseHistoryEntry.SetComponentSpaceTransform(RootBoneIndexType, RefRootBone)
438   Перебор — for (FTransformTrajectorySample& TrajectorySample : ArchivedPoseHistory.Trajectory.Samples)
440     Обновляет TrajectorySample.TimeInSeconds операцией -= с PreviewActor.QuantizedTime
443   Вызывает PoseHistories.Add(&ArchivedPoseHistory)
446 Объявляет — FDebugDrawParams DrawParams(AnimContexts, PoseHistories, RoleToIndex, PoseSearchDatabase, FDebugDrawParams::EDrawContext::DrawQuery);
447 Вызывает DrawParams.DrawFeatureVector(CommonCurrentPoseIndex)
449 Если (!QueryVector.IsEmpty())
451   Вызывает DrawParams.DrawFeatureVector(QueryVector)
454 Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActors)
456   Объявляет — const UDebugSkelMeshComponent* Mesh = PreviewActor.GetDebugSkelMeshComponent();
457   Объявляет — const FSearchIndex& SearchIndex = PoseSearchDatabase->GetSearchIndex();
458   Объявляет — const FSearchIndexAsset& IndexAsset = SearchIndex.Assets[PreviewActor.GetIndexAssetIndex()];
459   Объявляет — const int32 SamplesNum = PreviewActor.Trajectory.Samples.Num();
461   Если (bDisplayRootMotionSpeed)
466     Если (SamplesNum > 1)
468       Цикл — for (int32 Index = 0; Index < SamplesNum; ++Index)
470         Объявляет — const FVector& EndDown = PreviewActor.Trajectory.Samples[Index].Position;
471         Объявляет — const FVector EndUp = EndDown + (PreviewActor.TrajectorySpeed[Index] * FVector::UpVector);
473         Вызывает DrawParams.DrawLine(EndDown, EndUp, FColor::Black)
474         Если (Index > 0)
476           Объявляет — const FColor RootMotionColor = Index % 2 == 0 ? FColor::Purple : FColor::Orange;
477           Объявляет — const FVector& StartDown = PreviewActor.Trajectory.Samples[Index - 1].Position;
478           Объявляет — const FVector StartUp = StartDown + (PreviewActor.TrajectorySpeed[Index - 1] * FVector::UpVector);
479           Вызывает DrawParams.DrawLine(StartDown, EndDown, RootMotionColor)
480           Вызывает DrawParams.DrawLine(StartUp, EndUp, RootMotionColor)
486   Если (bDisplayBlockTransition)
488     Объявляет — const int NumPoses = IndexAsset.GetNumPoses();
489     Если (NumPoses == SamplesNum)
491       Цикл — for (int32 Index = 0; Index < SamplesNum; ++Index)
493         Объявляет — const int32 IndexAssetPoseIdx = Index + IndexAsset.GetFirstPoseIdx();
494         Если (SearchIndex.PoseMetadata[IndexAssetPoseIdx].IsBlockTransition())
496           Вызывает DrawParams.DrawPoint(PreviewActor.Trajectory.Samples[Index].Position, FColor::Red)
498         Иначе
500           Вызывает DrawParams.DrawPoint(PreviewActor.Trajectory.Samples[Index].Position, FColor::Green)
506   Если (bDisplayEventData && !SearchIndex.EventData.GetData().IsEmpty())
508     Объявляет — const int NumPoses = IndexAsset.GetNumPoses();
509     Если (NumPoses == SamplesNum)
511       Объявляет — TSet<int32, DefaultKeyFuncs<int32>, TInlineSetAllocator<256>> AllEventEventDataPoseIndexes;
512       Перебор — for (const FEventData::FTagToPoseIndexes& TagToPoseIndexes : SearchIndex.EventData.GetData())
514         Перебор — for (int32 PoseIdx : TagToPoseIndexes.Value)
516           Вызывает AllEventEventDataPoseIndexes.Add(PoseIdx)
520       Цикл — for (int32 Index = 0; Index < SamplesNum; ++Index)
522         Объявляет — const int32 IndexAssetPoseIdx = Index + IndexAsset.GetFirstPoseIdx();
523         Если (AllEventEventDataPoseIndexes.Find(IndexAssetPoseIdx))
525           Вызывает DrawParams.DrawPoint(PreviewActor.Trajectory.Samples[Index].Position, FColor::Blue, 8.f)
531   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
532     Объявляет — const float DebugDrawSamplerSize = GVarDatabasePreviewDebugDrawSamplerSize;
533     Если (DebugDrawSamplerSize > UE_KINDA_SMALL_NUMBER)
535       Объявляет — const float DebugDrawSamplerTimeOffset = GVarDatabasePreviewDebugDrawSamplerTimeOffset;
537       Объявляет — const int32 NumDrawPasses = FMath::IsNearlyZero(DebugDrawSamplerTimeOffset) ? 1 : 2;
539       Объявляет — FMemMark Mark(FMemStack::Get());
540       Объявляет — FCompactPose Pose;
541       Объявляет — FCSPose<FCompactPose> ComponentSpacePose;
543       Объявляет — const FMirrorDataCache MirrorDataCache(Mesh->PreviewInstance->GetMirrorDataTable(), Mesh->PreviewInstance->GetRequiredBonesOnAnyThread());
545       Цикл — for (int32 DrawPass = 0; DrawPass < NumDrawPasses; ++DrawPass)
548         Вызывает Pose.SetBoneContainer(&PreviewActor.GetAnimPreviewInstance()->GetRequiredBonesOnAnyThread())
550         Объявляет — const float SamplerTime = DrawPass ? PreviewActor.CurrentTime + DebugDrawSamplerTimeOffset : PreviewActor.CurrentTime;
551         Объявляет — const FColor DebugColor = DrawPass ? FColor::Blue : FColor::Red;
553         Вызывает PreviewActor.Sampler.ExtractPose(SamplerTime, Pose)
554         Вызывает MirrorDataCache.MirrorPose(Pose)
555         Вызывает ComponentSpacePose.InitPose(MoveTemp(Pose))
557         Объявляет — const FTransform RootTransform = MirrorDataCache.MirrorTransform(PreviewActor.Sampler.ExtractRootTransform(SamplerTime));
558         Объявляет — const float DebugDrawSamplerRootAxisLength = GVarDatabasePreviewDebugDrawSamplerRootAxisLength;
559         Если (DebugDrawSamplerRootAxisLength > 0.f)
561           Вызывает DrawParams.DrawLine(RootTransform.GetTranslation(), RootTransform.GetTranslation() + RootTransform.GetScaledAxis(EAxis::X) * DebugDrawSamplerRootAxisLength, FColor::Red)
562           Вызывает DrawParams.DrawLine(RootTransform.GetTranslation(), RootTransform.GetTranslation() + RootTransform.GetScaledAxis(EAxis::Y) * DebugDrawSamplerRootAxisLength, FColor::Green)
563           Вызывает DrawParams.DrawLine(RootTransform.GetTranslation(), RootTransform.GetTranslation() + RootTransform.GetScaledAxis(EAxis::Z) * DebugDrawSamplerRootAxisLength, FColor::Blue)
566         Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentSpacePose.GetPose().GetNumBones(); ++BoneIndex)
568           Объявляет — const FTransform BoneWorldTransforms = ComponentSpacePose.GetComponentSpaceTransform(FCompactPoseBoneIndex(BoneIndex)) * RootTransform;
569           Вызывает DrawParams.DrawPoint(BoneWorldTransforms.GetTranslation(), DebugColor, DebugDrawSamplerSize)
575 Возвращает true
```

<a id="sym-84584"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 578 · function

```
const UDebugSkelMeshComponent * UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent() const
```

AST · строки 578–585

```
580 Если (ActorPtr != nullptr)
582   Возвращает Cast<UDebugSkelMeshComponent>(ActorPtr->GetRootComponent())
584 Возвращает nullptr
```

<a id="sym-84585"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 587 · function

```
UDebugSkelMeshComponent * UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent()
```

AST · строки 587–594

```
589 Если (ActorPtr != nullptr)
591   Возвращает Cast<UDebugSkelMeshComponent>(ActorPtr->GetRootComponent())
593 Возвращает nullptr
```

<a id="sym-84586"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstance

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 596 · function

```
const UAnimPreviewInstance * UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstance() const
```

AST · строки 596–603

```
598 Если (const UDebugSkelMeshComponent* Mesh = GetDebugSkelMeshComponent())
600   Возвращает Mesh->PreviewInstance.Get()
602 Возвращает nullptr
```

<a id="sym-84587"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstanceInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 605 · function

```
UAnimPreviewInstance * UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstanceInternal()
```

AST · строки 605–615

```
607 Если (ActorPtr != nullptr)
609   Если (UDebugSkelMeshComponent* Mesh = Cast<UDebugSkelMeshComponent>(ActorPtr->GetRootComponent()))
611     Возвращает Mesh->PreviewInstance.Get()
614 Возвращает nullptr
```

<a id="sym-84588"></a>

## UE::PoseSearch::FDatabaseViewModel::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 618 · function

```
void UE::PoseSearch::FDatabaseViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами PoseSearchDatabasePtr. Сам вызов записан как отдельная инструкция.

AST · строки 618–621

```
620 Вызывает Collector.AddReferencedObject(PoseSearchDatabasePtr)
```

<a id="sym-84589"></a>

## UE::PoseSearch::FDatabaseViewModel::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 623 · function

```
void UE::PoseSearch::FDatabaseViewModel::Initialize(UPoseSearchDatabase * InPoseSearchDatabase,const TSharedRef<FDatabasePreviewScene> & InPreviewScene,const TSharedRef<SDatabaseDataDetails> & InDatabaseDataDetails)
```

AST · строки 623–630

```
625 Записывает в PoseSearchDatabasePtr значение InPoseSearchDatabase
626 Записывает в PreviewScenePtr значение InPreviewScene
627 Записывает в DatabaseDataDetails значение InDatabaseDataDetails
629 Вызывает RemovePreviewActors()
```

<a id="sym-84590"></a>

## UE::PoseSearch::FDatabaseViewModel::BuildSearchIndex

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 632 · function

```
void UE::PoseSearch::FDatabaseViewModel::BuildSearchIndex()
```

AST · строки 632–636

```
634 Объявляет — using namespace UE::PoseSearch;
635 Вызывает FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(GetPoseSearchDatabase(), ERequestAsyncBuildFlag::NewRequest)
```

<a id="sym-84591"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 638 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewBackwardEnd()
```

Передаёт управление SetPlayTime с аргументами MinPreviewPlayLength, false. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает SetPlayTime(MinPreviewPlayLength, false)
```

<a id="sym-84592"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 643 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewBackwardStep()
```

AST · строки 643–647

```
645 Объявляет — const float NewPlayTime = FMath::Clamp(PlayTime - StepDeltaTime, MinPreviewPlayLength, MaxPreviewPlayLength);
646 Вызывает SetPlayTime(NewPlayTime, false)
```

<a id="sym-84593"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 649 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewBackward()
```

AST · строки 649–652

```
651 Записывает в DeltaTimeMultiplier значение -1.f
```

<a id="sym-84594"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 654 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewPause()
```

AST · строки 654–657

```
656 Записывает в DeltaTimeMultiplier значение 0.f
```

<a id="sym-84595"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 659 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewForward()
```

AST · строки 659–662

```
661 Записывает в DeltaTimeMultiplier значение 1.f
```

<a id="sym-84596"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 664 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewForwardStep()
```

AST · строки 664–668

```
666 Объявляет — const float NewPlayTime = FMath::Clamp(PlayTime + StepDeltaTime, MinPreviewPlayLength, MaxPreviewPlayLength);
667 Вызывает SetPlayTime(NewPlayTime, false)
```

<a id="sym-84597"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 670 · function

```
void UE::PoseSearch::FDatabaseViewModel::PreviewForwardEnd()
```

Передаёт управление SetPlayTime с аргументами MaxPreviewPlayLength, false. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает SetPlayTime(MaxPreviewPlayLength, false)
```

<a id="sym-84598"></a>

## UE::PoseSearch::FDatabaseViewModel::GetWorld

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 675 · function

```
UWorld * UE::PoseSearch::FDatabaseViewModel::GetWorld()
```

AST · строки 675–679

```
677 Вызывает check(PreviewScenePtr.IsValid())
678 Возвращает PreviewScenePtr.Pin()->GetWorld()
```

<a id="sym-84599"></a>

## UE::PoseSearch::FDatabaseViewModel::OnPreviewActorClassChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 681 · function

```
void UE::PoseSearch::FDatabaseViewModel::OnPreviewActorClassChanged()
```

AST · строки 681–684

```
682 Пустое тело функции.
```

<a id="sym-84600"></a>

## UE::PoseSearch::FDatabaseViewModel::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 686 · function

```
void UE::PoseSearch::FDatabaseViewModel::Tick(float DeltaSeconds)
```

AST · строки 686–713

```
688 Если (!PreviewActors.IsEmpty())
690   Объявляет — const float DeltaPlayTime = DeltaSeconds * DeltaTimeMultiplier;
692   Объявляет — const UPoseSearchDatabase* Database = GetPoseSearchDatabase();
693   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(Database, ERequestAsyncBuildFlag::ContinueRequest))
695     Обновляет PlayTime операцией += с DeltaPlayTime
696     Записывает в PlayTime значение FMath::Clamp(PlayTime, MinPreviewPlayLength, MaxPreviewPlayLength)
698     Перебор — for (TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
700       Перебор — for (FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
702         Вызывает PreviewActor.UpdatePreviewActor(Database, PlayTime, bQuantizeAnimationToPoseData)
706     Объявляет — bool bShouldDrawQueryVector = ShouldDrawQueryVector();
707     Перебор — for (TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
709       Обновляет bShouldDrawQueryVector операцией &= с !FDatabasePreviewActor::DrawPreviewActors(PreviewActorGroup, Database, bDisplayRootMotionSpeed, bDisplayBlockTransition, bDisplayEventData, bShouldDrawQueryVector ? GetQueryVector() : TConstArrayView<float>())
```

<a id="sym-84601"></a>

## UE::PoseSearch::FDatabaseViewModel::RemovePreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 715 · function

```
void UE::PoseSearch::FDatabaseViewModel::RemovePreviewActors()
```

AST · строки 715–733

```
717 Записывает в PlayTime значение 0.f
718 Записывает в DeltaTimeMultiplier значение 1.f
719 Записывает в MaxPreviewPlayLength значение 0.f
720 Записывает в MinPreviewPlayLength значение 0.f
721 Записывает в bIsEditorSelection значение true
722 Записывает в bDrawQueryVector значение false
724 Перебор — for (TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
726   Перебор — for (FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
728     Вызывает PreviewActor.Destroy()
732 Вызывает PreviewActors.Reset()
```

<a id="sym-84602"></a>

## UE::PoseSearch::FDatabaseViewModel::AddAnimationAssetToDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 735 · function

```
void UE::PoseSearch::FDatabaseViewModel::AddAnimationAssetToDatabase(UObject * AnimationAsset)
```

AST · строки 735–747

```
737 Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
739   Вызывает Database->Modify()
741   Объявляет — FPoseSearchDatabaseAnimationAsset NewAsset;
742   Записывает в NewAsset.AnimAsset значение AnimationAsset
743   Вызывает Database->AddAnimationAsset(NewAsset)
745   Вызывает Database->PostEditChange()
```

<a id="sym-84603"></a>

## UE::PoseSearch::FDatabaseViewModel::DeleteFromDatabase

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 749 · function

```
bool UE::PoseSearch::FDatabaseViewModel::DeleteFromDatabase(int32 AnimationAssetIndex)
```

AST · строки 749–803

```
751 Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
753   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
755     Вызывает Database->Modify()
757     Если (DatabaseAnimationAssetBase->IsSynchronizedWithExternalDependency())
759       Если (UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(DatabaseAnimationAssetBase->GetAnimationAsset()))
761         Объявляет — bool bModified = false;
762         Цикл — for (int32 NotifyIndex = AnimSequenceBase->Notifies.Num() - 1; NotifyIndex >= 0; --NotifyIndex)
764           Объявляет — const FAnimNotifyEvent& NotifyEvent = AnimSequenceBase->Notifies[NotifyIndex];
765           Если (NotifyEvent.NotifyStateClass && NotifyEvent.NotifyStateClass->GetClass()->IsChildOf<UAnimNotifyState_PoseSearchBranchIn>())
767             Объявляет — const UAnimNotifyState_PoseSearchBranchIn* PoseSearchBranchIn = Cast<UAnimNotifyState_PoseSearchBranchIn>(NotifyEvent.NotifyStateClass);
768             Вызывает check(PoseSearchBranchIn)
770             Если (PoseSearchBranchIn->Database == Database && PoseSearchBranchIn->GetBranchInId() == DatabaseAnimationAssetBase->BranchInId)
772               Если (!bModified)
774                 Вызывает AnimSequenceBase->Modify()
775                 Записывает в bModified значение true
778               Вызывает AnimSequenceBase->Notifies.RemoveAt(NotifyIndex)
783         Если (bModified)
785           Вызывает AnimSequenceBase->RefreshCacheData()
788       Иначе
790         Вызывает UE_LOGF(LogPoseSearchEditor, Error, "found DatabaseAnimationAssetBase with valid BranchInId, but invalid AnimSequenceBase in %ls", *Database->GetName())
794     Вызывает Database->RemoveAnimationAssetAt(AnimationAssetIndex)
796     Вызывает Database->PostEditChange()
798     Возвращает true
802 Возвращает false
```

<a id="sym-84604"></a>

## UE::PoseSearch::FDatabaseViewModel::SetDisableReselection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 805 · function

```
void UE::PoseSearch::FDatabaseViewModel::SetDisableReselection(int32 AnimationAssetIndex,bool bEnabled)
```

AST · строки 805–820

```
807 Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
809   Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
811     Вызывает Database->Modify()
813     Объявляет — FPoseSearchDatabaseAnimationAsset NewDatabaseAnimationAsset = *DatabaseAnimationAsset;
814     Вызывает NewDatabaseAnimationAsset.SetDisableReselection(bEnabled)
815     Вызывает Database->SetAnimationAssetAt(NewDatabaseAnimationAsset, AnimationAssetIndex)
817     Вызывает Database->PostEditChange()
```

<a id="sym-84605"></a>

## UE::PoseSearch::FDatabaseViewModel::IsDisableReselection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 822 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsDisableReselection(int32 AnimationAssetIndex) const
```

AST · строки 822–833

```
824 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
826   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
828     Возвращает DatabaseAnimationAsset->IsDisableReselection()
832 Возвращает false
```

<a id="sym-84606"></a>

## UE::PoseSearch::FDatabaseViewModel::SetIsEnabled

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 835 · function

```
void UE::PoseSearch::FDatabaseViewModel::SetIsEnabled(int32 AnimationAssetIndex,bool bEnabled)
```

AST · строки 835–850

```
837 Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
839   Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
841     Вызывает Database->Modify()
843     Объявляет — FPoseSearchDatabaseAnimationAsset NewDatabaseAnimationAsset = *DatabaseAnimationAsset;
844     Вызывает NewDatabaseAnimationAsset.SetIsEnabled(bEnabled)
845     Вызывает Database->SetAnimationAssetAt(NewDatabaseAnimationAsset, AnimationAssetIndex)
847     Вызывает Database->PostEditChange()
```

<a id="sym-84607"></a>

## UE::PoseSearch::FDatabaseViewModel::IsEnabled

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 852 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsEnabled(int32 AnimationAssetIndex) const
```

AST · строки 852–863

```
854 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
856   Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
858     Возвращает DatabaseAnimationAsset->IsEnabled()
862 Возвращает false
```

<a id="sym-84608"></a>

## UE::PoseSearch::FDatabaseViewModel::SetAnimationAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 865 · function

```
bool UE::PoseSearch::FDatabaseViewModel::SetAnimationAsset(int32 AnimationAssetIndex,UObject * AnimAsset)
```

AST · строки 865–886

```
867 Если (AnimAsset)
869   Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
871     Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
873       Вызывает Database->Modify()
875       Объявляет — FPoseSearchDatabaseAnimationAsset NewDatabaseAnimationAsset = *DatabaseAnimationAsset;
876       Записывает в NewDatabaseAnimationAsset.AnimAsset значение AnimAsset
877       Вызывает Database->SetAnimationAssetAt(NewDatabaseAnimationAsset, AnimationAssetIndex)
879       Вызывает Database->PostEditChange()
880       Возвращает true
885 Возвращает false
```

<a id="sym-84609"></a>

## UE::PoseSearch::FDatabaseViewModel::SetMirrorOption

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 888 · function

```
void UE::PoseSearch::FDatabaseViewModel::SetMirrorOption(int32 AnimationAssetIndex,EPoseSearchMirrorOption InMirrorOption)
```

AST · строки 888–903

```
890 Если (UPoseSearchDatabase* Database = GetPoseSearchDatabase())
892   Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
894     Вызывает Database->Modify()
896     Объявляет — FPoseSearchDatabaseAnimationAsset NewDatabaseAnimationAsset = *DatabaseAnimationAsset;
897     Записывает в NewDatabaseAnimationAsset.MirrorOption значение InMirrorOption
898     Вызывает Database->SetAnimationAssetAt(NewDatabaseAnimationAsset, AnimationAssetIndex)
900     Вызывает Database->PostEditChange()
```

<a id="sym-84610"></a>

## UE::PoseSearch::FDatabaseViewModel::GetMirrorOption

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 905 · function

```
EPoseSearchMirrorOption UE::PoseSearch::FDatabaseViewModel::GetMirrorOption(int32 AnimationAssetIndex)
```

AST · строки 905–916

```
907 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
909   Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(AnimationAssetIndex))
911     Возвращает DatabaseAnimationAsset->MirrorOption
915 Возвращает EPoseSearchMirrorOption::MirroredOnly
```

<a id="sym-84611"></a>

## UE::PoseSearch::FDatabaseViewModel::SetSelectedNode

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 918 · function

```
int32 UE::PoseSearch::FDatabaseViewModel::SetSelectedNode(int32 PoseIdx,bool bClearSelection,bool bDrawQuery,TConstArrayView<float> InQueryVector)
```

AST · строки 918–983

```
920 Объявляет — int32 SelectedSourceAssetIdx = INDEX_NONE;
922 Если (bClearSelection)
924   Вызывает RemovePreviewActors()
927 Записывает в bIsEditorSelection значение false
928 Записывает в bDrawQueryVector значение bDrawQuery
929 Записывает в QueryVector значение InQueryVector
931 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
933   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(Database, ERequestAsyncBuildFlag::ContinueRequest))
935     Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
936     Если (SearchIndex.PoseMetadata.IsValidIndex(PoseIdx))
938       Объявляет — const uint32 IndexAssetIndex = SearchIndex.PoseMetadata[PoseIdx].GetAssetIndex();
939       Если (SearchIndex.Assets.IsValidIndex(IndexAssetIndex))
941         Объявляет — const FSearchIndexAsset& IndexAsset = SearchIndex.Assets[IndexAssetIndex];
942         Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(IndexAsset.GetSourceAssetIdx());
943         Вызывает check(DatabaseAnimationAsset)
944         Объявляет — int32 PreviewActorGroupIndex = INDEX_NONE;
945         Цикл — for (int32 RoleIndex = 0; RoleIndex < DatabaseAnimationAsset->GetNumRoles(); ++RoleIndex)
947           Объявляет — FDatabasePreviewActor PreviewActor;
948           Объявляет — const UE::PoseSearch::FRole Role = DatabaseAnimationAsset->GetRole(RoleIndex);
949           Объявляет — const FTransform& RootTransformOrigin = DatabaseAnimationAsset->GetRootTransformOriginForRole(Role);
950           Если (PreviewActor.SpawnPreviewActor(GetWorld(), Database, IndexAssetIndex, Role, RootTransformOrigin, PoseIdx))
952             Если (PreviewActorGroupIndex == INDEX_NONE)
954               Записывает в PreviewActorGroupIndex значение PreviewActors.AddDefaulted()
957             Записывает в MaxPreviewPlayLength значение FMath::Max(MaxPreviewPlayLength, IndexAsset.GetLastSampleTime(Database->Schema->SampleRate) - PreviewActor.GetPlayTimeOffset())
958             Записывает в MinPreviewPlayLength значение FMath::Min(MinPreviewPlayLength, IndexAsset.GetFirstSampleTime(Database->Schema->SampleRate) - PreviewActor.GetPlayTimeOffset())
959             Вызывает PreviewActors[PreviewActorGroupIndex].Add(MoveTemp(PreviewActor))
960             Записывает в SelectedSourceAssetIdx значение IndexAsset.GetSourceAssetIdx()
966     Вызывает DatabaseDataDetails.Pin()->Reconstruct()
968     Перебор — for (TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
970       Перебор — for (FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
972         Вызывает PreviewActor.UpdatePreviewActor(Database, PlayTime, bQuantizeAnimationToPoseData)
976     Вызывает SetPlayTime(0.f, false)
980 Вызывает ProcessSelectedActor(nullptr)
982 Возвращает SelectedSourceAssetIdx
```

<a id="sym-84612"></a>

## UE::PoseSearch::FDatabaseViewModel::SetSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 985 · function

```
void UE::PoseSearch::FDatabaseViewModel::SetSelectedNodes(const TArrayView<TSharedPtr<FDatabaseAssetTreeNode>> & InSelectedNodes)
```

AST · строки 985–1055

```
987 Вызывает RemovePreviewActors()
989 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
991   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(Database, ERequestAsyncBuildFlag::ContinueRequest))
993     Объявляет — TMap<int32, int32> AssociatedAssetIndices;
994     Цикл — for (int32 i = 0; i < InSelectedNodes.Num(); ++i)
996       Записывает в AssociatedAssetIndices.FindOrAdd(InSelectedNodes[i]->SourceAssetIdx) значение i
999     Объявляет — const int32 MaxPreviewActors = UPoseSearchSettings::Get().MaxDatabaseEditorPreviewActors;
1000     Объявляет — int32 SpawnedActorCount = 0;
1001     Объявляет — bool bHitPreviewActorCap = false;
1003     Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
1004     Цикл — for (int32 IndexAssetIndex = 0; IndexAssetIndex < SearchIndex.Assets.Num() && !bHitPreviewActorCap; ++IndexAssetIndex)
1006       Объявляет — const FSearchIndexAsset& IndexAsset = SearchIndex.Assets[IndexAssetIndex];
1007       Если (AssociatedAssetIndices.Find(IndexAsset.GetSourceAssetIdx()))
1009         Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAsset = Database->GetDatabaseAnimationAsset(IndexAsset.GetSourceAssetIdx());
1010         Вызывает check(DatabaseAnimationAsset)
1011         Объявляет — int32 PreviewActorGroupIndex = INDEX_NONE;
1012         Цикл — for (int32 RoleIndex = 0; RoleIndex < DatabaseAnimationAsset->GetNumRoles(); ++RoleIndex)
1014           Если (SpawnedActorCount >= MaxPreviewActors)
1016             Записывает в bHitPreviewActorCap значение true
1017             Выходит из ближайшего цикла или switch — break;
1020           Объявляет — FDatabasePreviewActor PreviewActor;
1021           Объявляет — const UE::PoseSearch::FRole Role = DatabaseAnimationAsset->GetRole(RoleIndex);
1022           Объявляет — const FTransform RootTransformOrigin = DatabaseAnimationAsset->GetRootTransformOriginForRole(Role);
1023           Если (PreviewActor.SpawnPreviewActor(GetWorld(), Database, IndexAssetIndex, Role, RootTransformOrigin))
1025             Если (PreviewActorGroupIndex == INDEX_NONE)
1027               Записывает в PreviewActorGroupIndex значение PreviewActors.AddDefaulted()
1030             Записывает в MaxPreviewPlayLength значение FMath::Max(MaxPreviewPlayLength, IndexAsset.GetLastSampleTime(Database->Schema->SampleRate) - IndexAsset.GetFirstSampleTime(Database->Schema->SampleRate))
1031             Вызывает PreviewActors[PreviewActorGroupIndex].Add(MoveTemp(PreviewActor))
1032             Операция — ++SpawnedActorCount
1038     Если (bHitPreviewActorCap)
1040       Вызывает UE_LOG(LogPoseSearchEditor, Warning, TEXT("Pose Search Database editor preview actor cap reached (%d). Increase MaxDatabaseEditorPreviewActors in Project Settings -> Pose Search to preview more assets simultaneously."), MaxPreviewActors)
1043     Вызывает DatabaseDataDetails.Pin()->Reconstruct()
1044     Перебор — for (TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
1046       Перебор — for (FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
1048         Вызывает PreviewActor.UpdatePreviewActor(Database, PlayTime, bQuantizeAnimationToPoseData)
1053   Вызывает ProcessSelectedActor(nullptr)
```

<a id="sym-84613"></a>

## UE::PoseSearch::FDatabaseViewModel::ProcessSelectedActor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1057 · function

```
void UE::PoseSearch::FDatabaseViewModel::ProcessSelectedActor(AActor * Actor)
```

AST · строки 1057–1072

```
1059 Записывает в SelectedActorIndexAssetIndex значение INDEX_NONE
1061 Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
1063   Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
1065     Если (PreviewActor.GetActor() == Actor)
1067       Записывает в SelectedActorIndexAssetIndex значение PreviewActor.GetIndexAssetIndex()
1068       Завершает вызов без значения
```

<a id="sym-84614"></a>

## UE::PoseSearch::FDatabaseViewModel::SetDrawQueryVector

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1074 · function

```
void UE::PoseSearch::FDatabaseViewModel::SetDrawQueryVector(bool bValue)
```

AST · строки 1074–1081

```
1076 Если (bDrawQueryVector != bValue)
1078   Записывает в bDrawQueryVector значение bValue
1079   Вызывает DatabaseDataDetails.Pin()->Reconstruct()
```

<a id="sym-84615"></a>

## UE::PoseSearch::FDatabaseViewModel::GetSelectedActorIndexAsset

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1083 · function

```
const FSearchIndexAsset * UE::PoseSearch::FDatabaseViewModel::GetSelectedActorIndexAsset() const
```

AST · строки 1083–1098

```
1085 Если (SelectedActorIndexAssetIndex >= 0)
1087   Объявляет — const UPoseSearchDatabase* Database = GetPoseSearchDatabase();
1088   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(Database, ERequestAsyncBuildFlag::ContinueRequest))
1090     Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
1091     Если (SearchIndex.Assets.IsValidIndex(SelectedActorIndexAssetIndex))
1093       Возвращает &SearchIndex.Assets[SelectedActorIndexAssetIndex]
1097 Возвращает nullptr
```

<a id="sym-84616"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPreviewPlayRange

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1100 · function

```
TRange<double> UE::PoseSearch::FDatabaseViewModel::GetPreviewPlayRange() const
```

AST · строки 1100–1104

```
1102 Объявляет — constexpr double ViewRangeSlack = 0.2;
1103 Возвращает TRange<double>(MinPreviewPlayLength - ViewRangeSlack, MaxPreviewPlayLength + ViewRangeSlack)
```

<a id="sym-84617"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1106 · function

```
float UE::PoseSearch::FDatabaseViewModel::GetPlayTime() const
```

AST · строки 1106–1109

```
1108 Возвращает PlayTime
```

<a id="sym-84618"></a>

## UE::PoseSearch::FDatabaseViewModel::SetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1111 · function

```
void UE::PoseSearch::FDatabaseViewModel::SetPlayTime(float NewPlayTime,bool bInTickPlayTime)
```

AST · строки 1111–1129

```
1113 Записывает в PlayTime значение FMath::Clamp(NewPlayTime, MinPreviewPlayLength, MaxPreviewPlayLength)
1114 Записывает в DeltaTimeMultiplier значение bInTickPlayTime ? DeltaTimeMultiplier : 0.f
1116 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
1118   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(Database, ERequestAsyncBuildFlag::ContinueRequest))
1120     Перебор — for (TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
1122       Перебор — for (FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
1124         Вызывает PreviewActor.UpdatePreviewActor(Database, PlayTime, bQuantizeAnimationToPoseData)
```

<a id="sym-84619"></a>

## UE::PoseSearch::FDatabaseViewModel::GetAnimationTime

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewModel.cpp, строка 1131 · function

```
bool UE::PoseSearch::FDatabaseViewModel::GetAnimationTime(int32 SourceAssetIdx,float & CurrentPlayTime,FVector & BlendParameters) const
```

AST · строки 1131–1178

```
1133 Если (const UPoseSearchDatabase* Database = GetPoseSearchDatabase())
1135   Если (EAsyncBuildIndexResult::Success == FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(Database, ERequestAsyncBuildFlag::ContinueRequest))
1137     Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
1138     Перебор — for (const TArray<FDatabasePreviewActor>& PreviewActorGroup : PreviewActors)
1140       Перебор — for (const FDatabasePreviewActor& PreviewActor : PreviewActorGroup)
1142         Если (PreviewActor.GetIndexAssetIndex() >= 0 && PreviewActor.GetIndexAssetIndex() < SearchIndex.Assets.Num())
1144           Объявляет — const FSearchIndexAsset& IndexAsset = SearchIndex.Assets[PreviewActor.GetIndexAssetIndex()];
1145           Если (IndexAsset.GetSourceAssetIdx() == SourceAssetIdx)
1147             Записывает в CurrentPlayTime значение PreviewActor.GetSampler().ToNormalizedTime(PlayTime + IndexAsset.GetFirstSampleTime(Database->Schema->SampleRate) + PreviewActor.GetPlayTimeOffset())
1148             Записывает в BlendParameters значение IndexAsset.GetBlendParameters()
1149             Возвращает true
1155     Перебор — for (const FSearchIndexAsset& IndexAsset : SearchIndex.Assets)
1157       Если (IndexAsset.GetSourceAssetIdx() == SourceAssetIdx)
1159         Записывает в CurrentPlayTime значение PlayTime + IndexAsset.GetFirstSampleTime(Database->Schema->SampleRate)
1160         Записывает в BlendParameters значение IndexAsset.GetBlendParameters()
1162         Если (const UObject* AnimationAsset = Database->GetDatabaseAnimationAsset(IndexAsset.GetSourceAssetIdx())->GetAnimationAsset())
1164           Если (AnimationAsset->IsA<UBlendSpace>() && !FMath::IsNearlyEqual(MaxPreviewPlayLength, MinPreviewPlayLength))
1166             Записывает в CurrentPlayTime значение (CurrentPlayTime - MaxPreviewPlayLength) / (MaxPreviewPlayLength - MinPreviewPlayLength)
1169         Возвращает true
1175 Записывает в CurrentPlayTime значение 0.f
1176 Записывает в BlendParameters значение FVector::ZeroVector
1177 Возвращает false
```

<a id="sym-84620"></a>

## UE::PoseSearch::FDatabaseViewportClient::FDatabaseViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewportClient.cpp, строка 13 · function

```
UE::PoseSearch::FDatabaseViewportClient::FDatabaseViewportClient(const TSharedRef<FDatabasePreviewScene> & InPreviewScene,const TSharedRef<SDatabaseViewport> & InViewport,const TSharedRef<FDatabaseEditor> & InAssetEditor)
```

AST · строки 13–29

```
17 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene.Get(), StaticCastSharedRef<SEditorViewport>(InViewport)) , PreviewScenePtr(InPreviewScene) , AssetEditorPtr(InAssetEditor)
21 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
22 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(ModeTools)->SetPreviewScene(&InPreviewScene.Get())
23 Вызывает ModeTools->SetDefaultMode(FDatabaseEdMode::EdModeId)
25 Вызывает SetRealtime(true)
27 Вызывает SetWidgetCoordSystemSpace(COORD_Local)
28 Вызывает ModeTools->SetWidgetMode(UE::Widget::WM_Translate)
```

<a id="sym-84621"></a>

## UE::PoseSearch::FDatabaseViewportClient::TrackingStarted

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewportClient.cpp, строка 31 · function

```
void UE::PoseSearch::FDatabaseViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

Передаёт управление ModeTools->StartTracking с аргументами this, Viewport. Сам вызов записан как отдельная инструкция.

AST · строки 31–37

```
36 Вызывает ModeTools->StartTracking(this, Viewport)
```

<a id="sym-84622"></a>

## UE::PoseSearch::FDatabaseViewportClient::TrackingStopped

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewportClient.cpp, строка 39 · function

```
void UE::PoseSearch::FDatabaseViewportClient::TrackingStopped()
```

AST · строки 39–43

```
41 Вызывает ModeTools->EndTracking(this, Viewport)
42 Вызывает Invalidate()
```

<a id="sym-84623"></a>

## UE::PoseSearch::FDatabaseViewportClient::Draw

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDatabaseViewportClient.cpp, строка 45 · function

```
void UE::PoseSearch::FDatabaseViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Передаёт управление FEditorViewportClient::Draw с аргументами View, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FEditorViewportClient::Draw(View, PDI)
```

<a id="sym-84624"></a>

## UE::PoseSearch::SCostCurveTimelineView::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 27 · function

```
UE::PoseSearch::SCostCurveTimelineView::SLATE_BEGIN_ARGS(SCostCurveTimelineView)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-84625"></a>

## UE::PoseSearch::SCostCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 28 · prototype

```
UE::PoseSearch::SCostCurveTimelineView::SLATE_ATTRIBUTE(FLinearColor,CurveColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-84626"></a>

## UE::PoseSearch::SCostCurveTimelineView::GetViewRange

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 33 · function

```
TRange<double> UE::PoseSearch::SCostCurveTimelineView::GetViewRange() const
```

Возвращает результат ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает ViewRange.Get()
```

<a id="sym-84627"></a>

## UE::PoseSearch::SCostCurveTimelineView::OnMouseMove

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 34 · function

```
FReply UE::PoseSearch::SCostCurveTimelineView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FReply::Unhandled()
```

<a id="sym-84628"></a>

## UE::PoseSearch::SCostCurveTimelineView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 39 · function

```
void UE::PoseSearch::SCostCurveTimelineView::Construct(const FArguments & InArgs)
```

AST · строки 39–58

```
41 Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
43 Объявляет — SCurveTimelineView::FArguments CurveTimelineViewArgs;
45 Вызывает CurveTimelineViewArgs .CurveColor(InArgs._CurveColor) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(false) .CurveData_Lambda([this]() { return CurveData; })
57 Вызывает SCurveTimelineView::Construct(CurveTimelineViewArgs)
```

<a id="sym-84629"></a>

## UE::PoseSearch::SCostCurveTimelineView::Construct::__anonfc512f040102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 48 · function

```
UE::PoseSearch::SCostCurveTimelineView::Construct::__anonfc512f040102()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-84630"></a>

## UE::PoseSearch::SCostCurveTimelineView::Construct::__anonfc512f040202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 53 · function

```
UE::PoseSearch::SCostCurveTimelineView::Construct::__anonfc512f040202()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Возвращает CurveData
```

<a id="sym-84631"></a>

## UE::PoseSearch::SCostTimelineView::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 65 · function

```
UE::PoseSearch::SCostTimelineView::SLATE_BEGIN_ARGS(SCostTimelineView)
```

AST · строки 65–67

```
66 Инициализирует — : _SearchId(0)
67 Пустое тело функции.
```

<a id="sym-84632"></a>

## UE::PoseSearch::SCostTimelineView::SLATE_ARGUMENT

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 68 · prototype

```
UE::PoseSearch::SCostTimelineView::SLATE_ARGUMENT(int32,SearchId)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-84633"></a>

## UE::PoseSearch::SCostTimelineView::UpdateInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 73 · prototype

```
void UE::PoseSearch::SCostTimelineView::UpdateInternal(uint64 ObjectId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84637)

<a id="sym-84634"></a>

## UE::PoseSearch::SCostTimelineView::GetSearchId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 74 · function

```
int32 UE::PoseSearch::SCostTimelineView::GetSearchId() const
```

AST · строки 74–74

```
74 Возвращает SearchId
```

<a id="sym-84635"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 77 · prototype

```
FReply UE::PoseSearch::SCostTimelineView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84640)

<a id="sym-84636"></a>

## UE::PoseSearch::SCostTimelineView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 92 · function

```
void UE::PoseSearch::SCostTimelineView::Construct(const FArguments & InArgs)
```

AST · строки 92–112

```
94 Записывает в SearchId значение InArgs._SearchId
96 Записывает в BestCostView значение SNew(SCostCurveTimelineView).CurveColor(FLinearColor::White)
97 Записывает в BruteForceCostView значение SNew(SCostCurveTimelineView).CurveColor(FLinearColor::Red)
98 Записывает в BestPosePosView значение SNew(SCostCurveTimelineView).CurveColor(FLinearColor::Blue)
100 Операция — AddSlot() [ BruteForceCostView.ToSharedRef() ]
104 Операция — AddSlot() [ BestCostView.ToSharedRef() ]
108 Операция — AddSlot() [ BestPosePosView.ToSharedRef() ]
```

<a id="sym-84637"></a>

## UE::PoseSearch::SCostTimelineView::UpdateInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 114 · function

```
void UE::PoseSearch::SCostTimelineView::UpdateInternal(uint64 ObjectId)
```

AST · строки 114–217

```
116 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
118 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
119 Вызывает check(AnalysisSession)
120 Если (const FTraceProvider* PoseSearchProvider = AnalysisSession->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName))
122   Вызывает BestCostView->CurveData->Points.Reset()
123   Вызывает BruteForceCostView->CurveData->Points.Reset()
124   Вызывает BestPosePosView->CurveData->Points.Reset()
127   Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
128   Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
129   Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
131   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*PoseSearchProvider);
132   Вызывает PoseSearchProvider->EnumerateMotionMatchingStateTimelines(ObjectId, [StartTime, EndTime, this](const FTraceProvider::FMotionMatchingStateTimeline& InTimeline) { // this isn't very efficient, and it gets called every frame. will need optimizing InTimeline.EnumerateEvents(StartTime, EndTime, [StartTime, EndTime, this](double InStartTime, double InEndTime, uint32 InDepth, const FTraceMotionMatchingStateMessage& InMessage) { if (InMessage.GetSearchId() == SearchId && InEndTime > StartTime && InStartTime < EndTime) { BestCostView->CurveData->Points.Add({ InMessage.RecordingTime, InMessage.SearchBestCost }); BruteForceCostView->CurveData->Points.Add({ InMessage.RecordingTime, InMessage.SearchBruteForceCost }); BestPosePosView->CurveData->Points.Add({ InMessage.RecordingTime, float(InMessage.SearchBestPosePos) }); } return TraceServices::EEventEnumerate::Continue; }); })
147   Объявляет — float MinValue = UE_MAX_FLT;
148   Объявляет — float MaxValue = -UE_MAX_FLT;
150   Объявляет — bool bAnyInvalidBestCostPoints = false;
151   Объявляет — bool bAnyInvalidBruteForceCostPoints = false;
153   Объявляет — bool bAnyValidBestCostPoints = false;
154   Объявляет — bool bAnyValidBruteForceCostPoints = false;
155   Перебор — for (const FCurvePoint& CurvePoint : BestCostView->CurveData->Points)
157     Если (FPoseSearchCost::IsCostValid(CurvePoint.Value))
159       Записывает в MinValue значение FMath::Min(MinValue, CurvePoint.Value)
160       Записывает в MaxValue значение FMath::Max(MaxValue, CurvePoint.Value)
161       Записывает в bAnyValidBestCostPoints значение true
163     Иначе
165       Записывает в bAnyInvalidBestCostPoints значение true
168   Перебор — for (const FCurvePoint& CurvePoint : BruteForceCostView->CurveData->Points)
170     Если (FPoseSearchCost::IsCostValid(CurvePoint.Value))
172       Записывает в MinValue значение FMath::Min(MinValue, CurvePoint.Value)
173       Записывает в MaxValue значение FMath::Max(MaxValue, CurvePoint.Value)
174       Записывает в bAnyValidBruteForceCostPoints значение true
176     Иначе
178       Записывает в bAnyInvalidBruteForceCostPoints значение true
182   Если ((bAnyInvalidBestCostPoints && bAnyValidBestCostPoints) || (bAnyInvalidBruteForceCostPoints && bAnyValidBruteForceCostPoints))
185     Объявляет — const float InvalidCostValue = (MaxValue - MinValue) * 2 + MinValue;
186     Записывает в MaxValue значение InvalidCostValue
189   Если (bAnyInvalidBestCostPoints)
191     Перебор — for (FCurvePoint& CurvePoint : BestCostView->CurveData->Points)
193       Записывает в CurvePoint.Value значение FMath::Min(MaxValue, CurvePoint.Value)
197   Вызывает BestCostView->SetFixedRange(MinValue, MaxValue)
199   Если (bAnyValidBruteForceCostPoints)
201     Если (bAnyInvalidBruteForceCostPoints)
203       Перебор — for (FCurvePoint& CurvePoint : BruteForceCostView->CurveData->Points)
205         Записывает в CurvePoint.Value значение FMath::Min(MaxValue, CurvePoint.Value)
209     Вызывает BruteForceCostView->SetFixedRange(MinValue, MaxValue)
210     Вызывает BruteForceCostView->SetVisibility(EVisibility::Visible)
212   Иначе
214     Вызывает BruteForceCostView->SetVisibility(EVisibility::Hidden)
```

<a id="sym-84638"></a>

## UE::PoseSearch::SCostTimelineView::UpdateInternal::__anonfc512f040302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 133 · function

```
UE::PoseSearch::SCostTimelineView::UpdateInternal::__anonfc512f040302(const FTraceProvider::FMotionMatchingStateTimeline& InTimeline)
```

Лямбда AST · строки 133–145

```
132 Захват лямбды — [StartTime, EndTime, this]
135 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [StartTime, EndTime, this](double InStartTime, double InEndTime, uint32 InDepth, const FTraceMotionMatchingStateMessage& InMessage) { if (InMessage.GetSearchId() == SearchId && InEndTime > StartTime && InStartTime < EndTime) { BestCostView->CurveData->Points.Add({ InMessage.RecordingTime, InMessage.SearchBestCost }); BruteForceCostView->CurveData->Points.Add({ InMessage.RecordingTime, InMessage.SearchBruteForceCost }); BestPosePosView->CurveData->Points.Add({ InMessage.RecordingTime, float(InMessage.SearchBestPosePos) }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-84639"></a>

## UE::PoseSearch::SCostTimelineView::UpdateInternal::__anonfc512f040302::__anonfc512f040402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 136 · function

```
UE::PoseSearch::SCostTimelineView::UpdateInternal::__anonfc512f040302::__anonfc512f040402(double InStartTime, double InEndTime, uint32 InDepth, const FTraceMotionMatchingStateMessage& InMessage)
```

Лямбда AST · строки 136–144

```
135 Захват лямбды — [StartTime, EndTime, this]
137 Если (InMessage.GetSearchId() == SearchId && InEndTime > StartTime && InStartTime < EndTime)
139   Вызывает BestCostView->CurveData->Points.Add({ InMessage.RecordingTime, InMessage.SearchBestCost })
140   Вызывает BruteForceCostView->CurveData->Points.Add({ InMessage.RecordingTime, InMessage.SearchBruteForceCost })
141   Вызывает BestPosePosView->CurveData->Points.Add({ InMessage.RecordingTime, float(InMessage.SearchBestPosePos) })
143 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-84640"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 219 · function

```
FReply UE::PoseSearch::SCostTimelineView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 219–322

```
221 Если (MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
224   Объявляет — const FVector2D HitPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
227   Объявляет — const SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen(BestCostView->GetViewRange(), MyGeometry.GetLocalSize());
230   Объявляет — const double TargetTime = RangeToScreen.LocalXToInput(HitPosition.X);
233   Объявляет — const TConstArrayView<FCurvePoint> CurvePoints = BestCostView->CurveData->Points;
234   Объявляет — const int32 NumPoints = CurvePoints.Num();
236   Если (NumPoints > 0)
238     Цикл — for (int32 i = 1; i < NumPoints; ++i)
240       Объявляет — const FCurvePoint& Point1 = CurvePoints[i - 1];
241       Объявляет — const FCurvePoint& Point2 = CurvePoints[i];
244       Если (Point1.Time >= TargetTime && TargetTime <= Point2.Time)
247         Объявляет — const float Delta1 = abs(TargetTime - Point1.Time);
248         Объявляет — const float Delta2 = abs(TargetTime - Point2.Time);
251         Объявляет — const int32 TargetPointIndex = Delta1 < Delta2 ? i - 1 : i;
253         Объявляет — const float Time = CurvePoints[TargetPointIndex].Time;
254         Объявляет — const float BestCost = CurvePoints[TargetPointIndex].Value;
255         Объявляет — const float BruteForceCost = BruteForceCostView->CurveData->Points[TargetPointIndex].Value;
256         Объявляет — const int32 BestPosePos = FMath::RoundToInt(BestPosePosView->CurveData->Points[TargetPointIndex].Value);
259         Объявляет — FNumberFormattingOptions FormattingOptions;
260         Записывает в FormattingOptions.MaximumFractionalDigits значение 3
262         Записывает в ToolTipBestPosePos значение FText::Format(LOCTEXT("CostTimelineViewToolTip_BestPosePosFormat", "Best Index: {0}"), FText::AsNumber(BestPosePos, &FormattingOptions))
263         Записывает в ToolTipTime значение FText::Format(LOCTEXT("CostTimelineViewToolTip_TimeFormat", "Search Time: {0}"), FText::AsNumber(Time, &FormattingOptions))
264         Записывает в ToolTipCost значение FText::Format(LOCTEXT("CostTimelineViewToolTip_CostFormat", "Search Cost: {0}"), FText::AsNumber(BestCost, &FormattingOptions))
266         Если (!FPoseSearchCost::IsCostValid(BruteForceCost))
268           Записывает в ToolTipCostBruteForce значение FText::GetEmpty()
270         Иначе
272           Записывает в ToolTipCostBruteForce значение FText::Format(LOCTEXT("CostTimelineViewToolTip_CostBruteForceFormat", "Search BruteForce Cost: {0}"), FText::AsNumber(BruteForceCost, &FormattingOptions))
276         Если (!CostToolTip.IsValid())
278           Вызывает SetToolTip( SAssignNew(CostToolTip, SToolTip) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text_Lambda([this]() { return ToolTipTime; }) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text_Lambda([this]() { return ToolTipBestPosePos; }) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Blue) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text_Lambda([this]() { return ToolTipCost; }) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::White) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Visibility_Lambda([this]() { return ToolTipCostBruteForce.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .Text_Lambda([this]() { return ToolTipCostBruteForce; }) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Red) ] ])
315         Выходит из ближайшего цикла или switch — break;
321 Возвращает FReply::Unhandled()
```

<a id="sym-84641"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 286 · function

```
UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040502()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [this]
286 Возвращает ToolTipTime
```

<a id="sym-84642"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 293 · function

```
UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040602()
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [this]
293 Возвращает ToolTipBestPosePos
```

<a id="sym-84643"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 300 · function

```
UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040702()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [this]
300 Возвращает ToolTipCost
```

<a id="sym-84644"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 307 · function

```
UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040802()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Возвращает ToolTipCostBruteForce.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-84645"></a>

## UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 308 · function

```
UE::PoseSearch::SCostTimelineView::OnMouseMove::__anonfc512f040902()
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [this]
308 Возвращает ToolTipCostBruteForce
```

<a id="sym-84646"></a>

## UE::PoseSearch::FDebugger::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 327 · function

```
void UE::PoseSearch::FDebugger::Initialize()
```

AST · строки 327–332

```
329 Вызывает check(Debugger == nullptr)
330 Записывает в Debugger значение new FDebugger
331 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, Debugger)
```

<a id="sym-84647"></a>

## UE::PoseSearch::FDebugger::Shutdown

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 334 · function

```
void UE::PoseSearch::FDebugger::Shutdown()
```

AST · строки 334–342

```
336 Если (Debugger != nullptr)
338   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, Debugger)
339   Операция — delete Debugger
340   Записывает в Debugger значение nullptr
```

<a id="sym-84648"></a>

## UE::PoseSearch::FDebugger::IsPIESimulating

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 344 · function

```
bool UE::PoseSearch::FDebugger::IsPIESimulating()
```

Возвращает результат Debugger->RewindDebugger->IsPIESimulating без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Debugger->RewindDebugger->IsPIESimulating()
```

<a id="sym-84649"></a>

## UE::PoseSearch::FDebugger::IsRecording

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 349 · function

```
bool UE::PoseSearch::FDebugger::IsRecording()
```

Возвращает результат Debugger->RewindDebugger->IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает Debugger->RewindDebugger->IsRecording()
```

<a id="sym-84650"></a>

## UE::PoseSearch::FDebugger::GetRecordingDuration

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 354 · function

```
double UE::PoseSearch::FDebugger::GetRecordingDuration()
```

Возвращает результат Debugger->RewindDebugger->GetRecordingDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает Debugger->RewindDebugger->GetRecordingDuration()
```

<a id="sym-84651"></a>

## UE::PoseSearch::FDebugger::GetWorld

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 359 · function

```
UWorld * UE::PoseSearch::FDebugger::GetWorld()
```

Возвращает результат Debugger->RewindDebugger->GetWorldToVisualize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает Debugger->RewindDebugger->GetWorldToVisualize()
```

<a id="sym-84652"></a>

## UE::PoseSearch::FDebugger::GetRewindDebugger

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 364 · function

```
const IRewindDebugger * UE::PoseSearch::FDebugger::GetRewindDebugger()
```

AST · строки 364–367

```
366 Возвращает Debugger->RewindDebugger
```

<a id="sym-84653"></a>

## UE::PoseSearch::FDebugger::Update

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 369 · function

```
void UE::PoseSearch::FDebugger::Update(float DeltaTime,IRewindDebugger * InRewindDebugger)
```

Выполняет присваивание RewindDebugger из InRewindDebugger. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–373

```
372 Записывает в RewindDebugger значение InRewindDebugger
```

<a id="sym-84654"></a>

## UE::PoseSearch::FDebugger::OnViewClosed

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 375 · function

```
void UE::PoseSearch::FDebugger::OnViewClosed(uint64 InAnimInstanceId)
```

AST · строки 375–388

```
377 Объявляет — TArray<TSharedRef<FDebuggerViewModel>>& Models = Debugger->ViewModels;
378 Цикл — for (int32 i = 0; i < Models.Num(); ++i)
380   Если (Models[i]->AnimInstanceId == InAnimInstanceId)
382     Вызывает Models.RemoveAtSwap(i)
383     Завершает вызов без значения
387 Вызывает checkNoEntry()
```

<a id="sym-84655"></a>

## UE::PoseSearch::FDebugger::GetViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 390 · function

```
TSharedPtr<FDebuggerViewModel> UE::PoseSearch::FDebugger::GetViewModel(uint64 InAnimInstanceId)
```

AST · строки 390–401

```
392 Объявляет — TArray<TSharedRef<FDebuggerViewModel>>& Models = Debugger->ViewModels;
393 Цикл — for (int32 i = 0; i < Models.Num(); ++i)
395   Если (Models[i]->AnimInstanceId == InAnimInstanceId)
397     Возвращает Models[i]
400 Возвращает nullptr
```

<a id="sym-84656"></a>

## UE::PoseSearch::FDebugger::GenerateInstance

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 403 · function

```
TSharedPtr<SDebuggerView> UE::PoseSearch::FDebugger::GenerateInstance(uint64 InAnimInstanceId,int32 InWantedSearchId)
```

AST · строки 403–414

```
405 Вызывает ViewModels.Add_GetRef(MakeShared<FDebuggerViewModel>(InAnimInstanceId))->RewindDebugger.BindStatic(&FDebugger::GetRewindDebugger)
407 Объявляет — TSharedPtr<SDebuggerView> DebuggerViewSharedPtr;
408 Вызывает SAssignNew(DebuggerViewSharedPtr, SDebuggerView, InAnimInstanceId, InWantedSearchId) .ViewModel_Static(&FDebugger::GetViewModel, InAnimInstanceId) .OnViewClosed_Static(&FDebugger::OnViewClosed)
412 Записывает в DebuggerView значение DebuggerViewSharedPtr
413 Возвращает DebuggerViewSharedPtr
```

<a id="sym-84657"></a>

## UE::PoseSearch::FSearchTrack::FSearchTrack

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 418 · function

```
UE::PoseSearch::FSearchTrack::FSearchTrack(uint64 InObjectId,int32 InSearchId,FText InTrackName)
```

AST · строки 418–425

```
419 Инициализирует — : RewindDebugger::FRewindDebuggerTrack() , CostTimelineView(SNew(SCostTimelineView).SearchId(InSearchId)) , ObjectId(InObjectId) , TrackName(InTrackName) , Icon(FSlateIconFinder::FindIconForClass(UAnimInstance::StaticClass()))
424 Пустое тело функции.
```

<a id="sym-84658"></a>

## UE::PoseSearch::FSearchTrack::GetSearchId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 427 · function

```
int32 UE::PoseSearch::FSearchTrack::GetSearchId() const
```

Возвращает результат CostTimelineView->GetSearchId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает CostTimelineView->GetSearchId()
```

<a id="sym-84659"></a>

## UE::PoseSearch::FSearchTrack::GetDisplayNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 432 · function

```
FText UE::PoseSearch::FSearchTrack::GetDisplayNameInternal() const
```

AST · строки 432–435

```
434 Возвращает TrackName
```

<a id="sym-84660"></a>

## UE::PoseSearch::FSearchTrack::UpdateInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 437 · function

```
bool UE::PoseSearch::FSearchTrack::UpdateInternal()
```

AST · строки 437–443

```
439 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PoseSearchSearchTrack::UpdateInternal)
440 Вызывает CostTimelineView->UpdateInternal(ObjectId)
442 Возвращает false
```

<a id="sym-84661"></a>

## UE::PoseSearch::FSearchTrack::GetTimelineViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 445 · function

```
TSharedPtr<SWidget> UE::PoseSearch::FSearchTrack::GetTimelineViewInternal()
```

AST · строки 445–448

```
447 Возвращает CostTimelineView
```

<a id="sym-84662"></a>

## UE::PoseSearch::FSearchTrack::GetDetailsViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 450 · function

```
TSharedPtr<SWidget> UE::PoseSearch::FSearchTrack::GetDetailsViewInternal()
```

AST · строки 450–453

```
452 Возвращает FDebugger::Get()->GenerateInstance(ObjectId, GetSearchId())
```

<a id="sym-84663"></a>

## UE::PoseSearch::FDebuggerTrack::FDebuggerTrack

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 457 · function

```
UE::PoseSearch::FDebuggerTrack::FDebuggerTrack(uint64 InObjectId)
```

AST · строки 457–462

```
458 Инициализирует — : RewindDebugger::FRewindDebuggerTrack() , ObjectId(InObjectId) , Icon(FSlateIconFinder::FindIconForClass(UAnimInstance::StaticClass()))
461 Пустое тело функции.
```

<a id="sym-84664"></a>

## UE::PoseSearch::FDebuggerTrack::UpdateInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 464 · function

```
bool UE::PoseSearch::FDebuggerTrack::UpdateInternal()
```

AST · строки 464–551

```
466 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PoseSearchDebuggerTrack::UpdateInternal)
468 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
470 Если (TSharedPtr<IRewindDebuggerView> PinnedView = FDebugger::Get()->GetDebuggerView().Pin())
472   Вызывает PinnedView->SetTimeMarker(RewindDebugger->CurrentTraceTime())
475 Объявляет — bool bChanged = false;
477 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
478 Вызывает check(AnalysisSession)
479 Если (const FTraceProvider* PoseSearchProvider = AnalysisSession->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName))
482   Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
483   Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
484   Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
486   Объявляет — TArray<int32, TInlineAllocator<64>> OldSearchIds;
487   Перебор — for (TSharedPtr<FSearchTrack>& SearchTrack : SearchTracks)
489     Вызывает OldSearchIds.Add(SearchTrack->GetSearchId())
492   Объявляет — TMap<int32, FText, TInlineSetAllocator<64>> SearchIdNames;
493   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
495   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
496   Объявляет — TraceServices::FProviderReadScopeLock PoseSearchProviderReadScope(*PoseSearchProvider);
497   Вызывает PoseSearchProvider->EnumerateMotionMatchingStateTimelines(ObjectId, [StartTime, EndTime, &SearchIdNames, GameplayProvider](const FTraceProvider::FMotionMatchingStateTimeline& InTimeline) { // this isn't very efficient, and it gets called every frame. will need optimizing InTimeline.EnumerateEvents(StartTime, EndTime, [StartTime, EndTime, &SearchIdNames, GameplayProvider](double InStartTime, double InEndTime, uint32 InDepth, const FTraceMotionMatchingStateMessage& InMessage) { if (!SearchIdNames.Find(InMessage.GetSearchId()) && InEndTime > StartTime && InStartTime < EndTime) { SearchIdNames.Add(InMessage.GetSearchId()) = GenerateSearchName(InMessage, GameplayProvider); } return TraceServices::EEventEnumerate::Continue; }); })
510   Объявляет — TArray<int32, TInlineAllocator<64>> SearchIds;
511   Перебор — for (TPair<int32, FText> SearchIdNamePair : SearchIdNames)
513     Вызывает SearchIds.Add(SearchIdNamePair.Key)
515   Вызывает SearchIds.StableSort()
517   Если (SearchIds != OldSearchIds)
519     Объявляет — TMap<int32, TSharedPtr<FSearchTrack>, TInlineSetAllocator<64>> OldSearchIdsMap;
520     Перебор — for (TSharedPtr<FSearchTrack>& SearchTrack : SearchTracks)
522       Записывает в OldSearchIdsMap.Add(SearchTrack->GetSearchId()) значение SearchTrack
525     Вызывает SearchTracks.SetNum(SearchIds.Num())
526     Цикл — for (int32 SearchIdIndex = 0; SearchIdIndex < SearchIds.Num(); ++SearchIdIndex)
528       Если (TSharedPtr<FSearchTrack>* SearchTrack = OldSearchIdsMap.Find(SearchIds[SearchIdIndex]))
530         Записывает в SearchTracks[SearchIdIndex] значение *SearchTrack
532       Иначе
534         Записывает в SearchTracks[SearchIdIndex] значение MakeShared<FSearchTrack>(ObjectId, SearchIds[SearchIdIndex], SearchIdNames[SearchIds[SearchIdIndex]])
538     Записывает в bChanged значение true
541   Перебор — for (TSharedPtr<FSearchTrack>& SearchTrack : SearchTracks)
543     Если (SearchTrack.IsValid())
545       Обновляет bChanged операцией |= с SearchTrack->Update()
550 Возвращает bChanged
```

<a id="sym-84665"></a>

## UE::PoseSearch::FDebuggerTrack::UpdateInternal::__anonfc512f040a02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 498 · function

```
UE::PoseSearch::FDebuggerTrack::UpdateInternal::__anonfc512f040a02(const FTraceProvider::FMotionMatchingStateTimeline& InTimeline)
```

Лямбда AST · строки 498–508

```
497 Захват лямбды — [StartTime, EndTime, &SearchIdNames, GameplayProvider]
500 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [StartTime, EndTime, &SearchIdNames, GameplayProvider](double InStartTime, double InEndTime, uint32 InDepth, const FTraceMotionMatchingStateMessage& InMessage) { if (!SearchIdNames.Find(InMessage.GetSearchId()) && InEndTime > StartTime && InStartTime < EndTime) { SearchIdNames.Add(InMessage.GetSearchId()) = GenerateSearchName(InMessage, GameplayProvider); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-84666"></a>

## UE::PoseSearch::FDebuggerTrack::UpdateInternal::__anonfc512f040a02::__anonfc512f040b02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 501 · function

```
UE::PoseSearch::FDebuggerTrack::UpdateInternal::__anonfc512f040a02::__anonfc512f040b02(double InStartTime, double InEndTime, uint32 InDepth, const FTraceMotionMatchingStateMessage& InMessage)
```

Лямбда AST · строки 501–507

```
500 Захват лямбды — [StartTime, EndTime, &SearchIdNames, GameplayProvider]
502 Если (!SearchIdNames.Find(InMessage.GetSearchId()) && InEndTime > StartTime && InStartTime < EndTime)
504   Записывает в SearchIdNames.Add(InMessage.GetSearchId()) значение GenerateSearchName(InMessage, GameplayProvider)
506 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-84667"></a>

## UE::PoseSearch::FDebuggerTrack::GetDetailsViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 553 · function

```
TSharedPtr<SWidget> UE::PoseSearch::FDebuggerTrack::GetDetailsViewInternal()
```

AST · строки 553–556

```
555 Возвращает FDebugger::Get()->GenerateInstance(ObjectId)
```

<a id="sym-84668"></a>

## UE::PoseSearch::FDebuggerTrack::GetChildrenInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.cpp, строка 558 · function

```
TConstArrayView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> UE::PoseSearch::FDebuggerTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 558–561

```
560 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(SearchTracks.GetData()), SearchTracks.Num())
```

<a id="sym-84669"></a>

## UE::PoseSearch::FDebugger::Update

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 26 · prototype

```
void UE::PoseSearch::FDebugger::Update(float DeltaTime,IRewindDebugger * InRewindDebugger)
```

[Разбор связанной реализации](symbols-0085.md#sym-84653)

<a id="sym-84670"></a>

## UE::PoseSearch::FDebugger::~FDebugger

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 27 · prototype

```
UE::PoseSearch::FDebugger::~FDebugger()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84671"></a>

## UE::PoseSearch::FDebugger::Get

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 29 · function

```
FDebugger * UE::PoseSearch::FDebugger::Get()
```

AST · строки 29–29

```
29 Возвращает Debugger
```

<a id="sym-84672"></a>

## UE::PoseSearch::FDebugger::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 30 · prototype

```
void UE::PoseSearch::FDebugger::Initialize()
```

[Разбор связанной реализации](symbols-0085.md#sym-84646)

<a id="sym-84673"></a>

## UE::PoseSearch::FDebugger::Shutdown

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 31 · prototype

```
void UE::PoseSearch::FDebugger::Shutdown()
```

[Разбор связанной реализации](symbols-0085.md#sym-84647)

<a id="sym-84674"></a>

## UE::PoseSearch::FDebugger::GetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 32 · function

```
FString UE::PoseSearch::FDebugger::GetName()
```

Возвращает результат TEXT с аргументами "PoseSearchDebugger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("PoseSearchDebugger")
```

<a id="sym-84675"></a>

## UE::PoseSearch::FDebugger::IsPIESimulating

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 35 · prototype

```
bool UE::PoseSearch::FDebugger::IsPIESimulating()
```

[Разбор связанной реализации](symbols-0085.md#sym-84648)

Комментарий исходника

```
Shared data from the Rewind Debugger singleton
```

<a id="sym-84676"></a>

## UE::PoseSearch::FDebugger::IsRecording

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 36 · prototype

```
bool UE::PoseSearch::FDebugger::IsRecording()
```

[Разбор связанной реализации](symbols-0085.md#sym-84649)

<a id="sym-84677"></a>

## UE::PoseSearch::FDebugger::GetRecordingDuration

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 37 · prototype

```
double UE::PoseSearch::FDebugger::GetRecordingDuration()
```

[Разбор связанной реализации](symbols-0085.md#sym-84650)

<a id="sym-84678"></a>

## UE::PoseSearch::FDebugger::GetWorld

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 38 · prototype

```
UWorld * UE::PoseSearch::FDebugger::GetWorld()
```

[Разбор связанной реализации](symbols-0085.md#sym-84651)

<a id="sym-84679"></a>

## UE::PoseSearch::FDebugger::GetRewindDebugger

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 39 · prototype

```
const IRewindDebugger * UE::PoseSearch::FDebugger::GetRewindDebugger()
```

[Разбор связанной реализации](symbols-0085.md#sym-84652)

<a id="sym-84680"></a>

## UE::PoseSearch::FDebugger::GenerateInstance

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 42 · prototype

```
TSharedPtr<SDebuggerView> UE::PoseSearch::FDebugger::GenerateInstance(uint64 InAnimInstanceId,int32 InWantedSearchId=InvalidSearchId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84656)

Комментарий исходника

```
Generates the slate debugger view widget
```

<a id="sym-84681"></a>

## UE::PoseSearch::FDebugger::GetDebuggerView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 43 · function

```
TWeakPtr<SDebuggerView> UE::PoseSearch::FDebugger::GetDebuggerView()
```

AST · строки 43–43

```
43 Возвращает DebuggerView
```

<a id="sym-84682"></a>

## UE::PoseSearch::FDebugger::OnViewClosed

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 47 · prototype

```
void UE::PoseSearch::FDebugger::OnViewClosed(uint64 InAnimInstanceId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84654)

Комментарий исходника

```
Removes the reference from the model array when closed, destroying the model
```

<a id="sym-84683"></a>

## UE::PoseSearch::FDebugger::GetViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 50 · prototype

```
TSharedPtr<FDebuggerViewModel> UE::PoseSearch::FDebugger::GetViewModel(uint64 InAnimInstanceId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84655)

Комментарий исходника

```
Acquire view model from the array
```

<a id="sym-84684"></a>

## UE::PoseSearch::FSearchTrack::FSearchTrack

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 67 · prototype

```
UE::PoseSearch::FSearchTrack::FSearchTrack(uint64 InObjectId,int32 InSearchId,FText InTrackName)
```

[Разбор связанной реализации](symbols-0085.md#sym-84657)

<a id="sym-84685"></a>

## UE::PoseSearch::FSearchTrack::GetSearchId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 68 · prototype

```
int32 UE::PoseSearch::FSearchTrack::GetSearchId() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84658)

<a id="sym-84686"></a>

## UE::PoseSearch::FSearchTrack::GetIconInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 71 · function

```
FSlateIcon UE::PoseSearch::FSearchTrack::GetIconInternal()
```

AST · строки 71–71

```
71 Возвращает Icon
```

<a id="sym-84687"></a>

## UE::PoseSearch::FSearchTrack::GetTimelineViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 72 · prototype

```
TSharedPtr<SWidget> UE::PoseSearch::FSearchTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0085.md#sym-84661)

<a id="sym-84688"></a>

## UE::PoseSearch::FSearchTrack::GetDetailsViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 73 · prototype

```
TSharedPtr<SWidget> UE::PoseSearch::FSearchTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0085.md#sym-84662)

<a id="sym-84689"></a>

## UE::PoseSearch::FSearchTrack::GetNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 74 · function

```
FName UE::PoseSearch::FSearchTrack::GetNameInternal() const
```

AST · строки 74–74

```
74 Возвращает "PoseSearchTrack"
```

<a id="sym-84690"></a>

## UE::PoseSearch::FSearchTrack::GetDisplayNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 75 · prototype

```
FText UE::PoseSearch::FSearchTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84659)

<a id="sym-84691"></a>

## UE::PoseSearch::FSearchTrack::GetObjectIdInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 76 · function

```
uint64 UE::PoseSearch::FSearchTrack::GetObjectIdInternal() const
```

AST · строки 76–76

```
76 Возвращает ObjectId
```

<a id="sym-84692"></a>

## UE::PoseSearch::FSearchTrack::UpdateInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 77 · prototype

```
bool UE::PoseSearch::FSearchTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0085.md#sym-84660)

<a id="sym-84693"></a>

## UE::PoseSearch::FDebuggerTrack::FDebuggerTrack

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 93 · prototype

```
UE::PoseSearch::FDebuggerTrack::FDebuggerTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84663)

<a id="sym-84694"></a>

## UE::PoseSearch::FDebuggerTrack::GetIconInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 96 · function

```
FSlateIcon UE::PoseSearch::FDebuggerTrack::GetIconInternal()
```

AST · строки 96–96

```
96 Возвращает Icon
```

<a id="sym-84695"></a>

## UE::PoseSearch::FDebuggerTrack::GetTimelineViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 97 · function

```
TSharedPtr<SWidget> UE::PoseSearch::FDebuggerTrack::GetTimelineViewInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 97–97

```
97 Возвращает nullptr
```

<a id="sym-84696"></a>

## UE::PoseSearch::FDebuggerTrack::GetDetailsViewInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 98 · prototype

```
TSharedPtr<SWidget> UE::PoseSearch::FDebuggerTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0085.md#sym-84667)

<a id="sym-84697"></a>

## UE::PoseSearch::FDebuggerTrack::GetNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 99 · function

```
FName UE::PoseSearch::FDebuggerTrack::GetNameInternal() const
```

AST · строки 99–99

```
99 Возвращает "PoseSearchDebugger"
```

<a id="sym-84698"></a>

## UE::PoseSearch::FDebuggerTrack::GetDisplayNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 100 · function

```
FText UE::PoseSearch::FDebuggerTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "PoseSearchDebugger", "PoseSearchDebuggerTabTitle", "Pose Search". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает NSLOCTEXT("PoseSearchDebugger", "PoseSearchDebuggerTabTitle", "Pose Search")
```

<a id="sym-84699"></a>

## UE::PoseSearch::FDebuggerTrack::GetObjectIdInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 101 · function

```
uint64 UE::PoseSearch::FDebuggerTrack::GetObjectIdInternal() const
```

AST · строки 101–101

```
101 Возвращает ObjectId
```

<a id="sym-84700"></a>

## UE::PoseSearch::FDebuggerTrack::GetChildrenInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 102 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> UE::PoseSearch::FDebuggerTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-84701"></a>

## UE::PoseSearch::FDebuggerTrack::UpdateInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebugger.h, строка 103 · prototype

```
bool UE::PoseSearch::FDebuggerTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0085.md#sym-84664)

<a id="sym-84702"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::IColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 33 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::IColumn::IColumn(int32 InSortIndex,bool InEnabled=true)
```

AST · строки 33–38

```
34 Инициализирует — : SortIndex(InSortIndex) , bEnabled(InEnabled)
37 Записывает в ColumnId значение FName(FString::Printf(TEXT("Column %d"), SortIndex))
```

<a id="sym-84703"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::~IColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 40 · prototype

```
UE::PoseSearch::DebuggerDatabaseColumns::IColumn::~IColumn()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84704"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 51 · prototype

```
FText UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GetLabel() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84705"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 52 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GetLabelTooltip() const
```

Возвращает результат GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GetLabel()
```

<a id="sym-84706"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 57 · prototype

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GetSortPredicate() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84707"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GenerateWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::PoseSearch::DebuggerDatabaseColumns::IColumn::GenerateWidget(const FRowDataRef & RowData) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84708"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::IColumn::ComputeColumnWidth

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 61 · prototype

```
float UE::PoseSearch::DebuggerDatabaseColumns::IColumn::ComputeColumnWidth(TConstArrayView<FRowDataRef> Rows) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84709"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::ITextColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 67 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::ITextColumn(int32 InSortIndex,bool InEnabled=true)
```

AST · строки 67–70

```
68 Инициализирует — : IColumn(InSortIndex, InEnabled)
69 Пустое тело функции.
```

<a id="sym-84710"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::~ITextColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 72 · prototype

```
UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::~ITextColumn()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-84711"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 74 · function

```
TSharedRef<SWidget> UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget(const FRowDataRef & RowData) const
```

AST · строки 74–84

```
76 Объявляет — static FSlateFontInfo RowFont = FAppStyle::Get().GetFontStyle("DetailsView.CategoryTextStyle");
78 Возвращает SNew(STextBlock) .Font(RowFont) .Text_Lambda([this, RowData]() -> FText { return GetRowText(RowData); }) .ToolTipText_Lambda([this, RowData]() -> FText { return GetRowToolTipText(RowData); }) .Justification(ETextJustify::Center) .ColorAndOpacity_Lambda([this, RowData] { return GetColorAndOpacity(RowData); })
```

<a id="sym-84712"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget::__anonf92563bf0102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 80 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget::__anonf92563bf0102()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this, RowData]
80 Возвращает GetRowText(RowData)
```

<a id="sym-84713"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget::__anonf92563bf0202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 81 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget::__anonf92563bf0202()
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [this, RowData]
81 Возвращает GetRowToolTipText(RowData)
```

<a id="sym-84714"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget::__anonf92563bf0302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 83 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GenerateWidget::__anonf92563bf0302
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this, RowData]
83 Возвращает GetColorAndOpacity(RowData)
```

<a id="sym-84715"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 87 · prototype

```
FText UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GetRowText(const FRowDataRef & Row) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-84716"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GetRowToolTipText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 88 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GetRowToolTipText(const FRowDataRef & Row) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FText::GetEmpty()
```

<a id="sym-84717"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GetColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 92 · function

```
FSlateColor UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::GetColorAndOpacity(const FRowDataRef & Row) const
```

Возвращает результат FSlateColor с аргументами FLinearColor::White. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-84718"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::ComputeColumnWidth

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 97 · function

```
float UE::PoseSearch::DebuggerDatabaseColumns::ITextColumn::ComputeColumnWidth(TConstArrayView<TSharedRef<FDebuggerDatabaseRowData>> Rows) const
```

AST · строки 97–110

```
99 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
100 Объявляет — const FSlateFontInfo & CellTextStyle = FAppStyle::GetFontStyle("SmallText");
102 Объявляет — float MinWidth = FontMeasure->Measure(GetLabel(), CellTextStyle).X + ColumnWidthPadding;
104 Перебор — for (const TSharedRef<FDebuggerDatabaseRowData>& Row : Rows)
106   Записывает в MinWidth значение FMath::Max((FontMeasure->Measure(GetRowText(Row), CellTextStyle).X + ColumnWidthPadding), MinWidth)
109 Возвращает MinWidth
```

<a id="sym-84719"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 117 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetLabel() const
```

AST · строки 117–121

```
119 Объявляет — static const FText Label = LOCTEXT("ColumnLabelPoseIndex", "Pose Id");
120 Возвращает Label
```

<a id="sym-84720"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 123 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetLabelTooltip() const
```

AST · строки 123–127

```
125 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipPoseIndex", "Index of the Pose in the Database");
126 Возвращает LabelTooltip
```

<a id="sym-84721"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 129 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetSortPredicate() const
```

AST · строки 129–135

```
131 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseIdx < Row1->PoseIdx; }
```

<a id="sym-84722"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetSortPredicate::__anonf92563bf0402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 132 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetSortPredicate::__anonf92563bf0402(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Возвращает Row0->PoseIdx < Row1->PoseIdx
```

<a id="sym-84723"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 137 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseIdx::GetRowText(const FRowDataRef & Row) const
```

AST · строки 137–144

```
139 Если (Row->IsValid())
141   Возвращает FText::AsNumber(Row->PoseIdx, &FNumberFormattingOptions::DefaultNoGrouping())
143 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84724"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 151 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetLabel() const
```

AST · строки 151–155

```
153 Объявляет — static const FText Label = LOCTEXT("ColumnLabelAssetIndex", "Asset Id");
154 Возвращает Label
```

<a id="sym-84725"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 157 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetLabelTooltip() const
```

AST · строки 157–161

```
159 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipAssetIndex", "Index of the Asset in the Database");
160 Возвращает LabelTooltip
```

<a id="sym-84726"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 163 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetSortPredicate() const
```

AST · строки 163–169

```
165 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->DbAssetIdx < Row1->DbAssetIdx; }
```

<a id="sym-84727"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetSortPredicate::__anonf92563bf0502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 166 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetSortPredicate::__anonf92563bf0502(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — []
167 Возвращает Row0->DbAssetIdx < Row1->DbAssetIdx
```

<a id="sym-84728"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 171 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetIdx::GetRowText(const FRowDataRef & Row) const
```

AST · строки 171–178

```
173 Если (Row->IsValid())
175   Возвращает FText::AsNumber(Row->DbAssetIdx, &FNumberFormattingOptions::DefaultNoGrouping())
177 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84729"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::FDatabaseName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 186 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::FDatabaseName(int32 InSortIndex,TSharedPtr<FDebuggerViewModel> InDebuggerViewModel)
```

AST · строки 186–190

```
187 Инициализирует — : IColumn(InSortIndex) , DebuggerViewModel(InDebuggerViewModel)
189 Пустое тело функции.
```

<a id="sym-84730"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 192 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetLabel() const
```

AST · строки 192–196

```
194 Объявляет — static const FText Label = LOCTEXT("ColumnLabelDatabaseName", "Database");
195 Возвращает Label
```

<a id="sym-84731"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 198 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetLabelTooltip() const
```

AST · строки 198–202

```
200 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipDatabaseName", "Database Name");
201 Возвращает LabelTooltip
```

<a id="sym-84732"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 204 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetSortPredicate() const
```

AST · строки 204–210

```
206 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return GetNameSafe(Row0->SharedData->SourceDatabase.Get()) < GetNameSafe(Row1->SharedData->SourceDatabase.Get()); }
```

<a id="sym-84733"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetSortPredicate::__anonf92563bf0602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 207 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GetSortPredicate::__anonf92563bf0602(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — []
208 Возвращает GetNameSafe(Row0->SharedData->SourceDatabase.Get()) < GetNameSafe(Row1->SharedData->SourceDatabase.Get())
```

<a id="sym-84734"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 212 · function

```
TSharedRef<SWidget> UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget(const FRowDataRef & RowData) const
```

AST · строки 212–257

```
214 Если (RowData->IsValid())
216   Возвращает SNew(SHyperlink) .Text_Lambda([RowData]() -> FText { return FText::FromString(GetNameSafe(RowData->SharedData->SourceDatabase.Get())); }) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText_Lambda([RowData]() -> FText { return FText::Format( LOCTEXT("DatabaseHyperlinkTooltipFormat", "Open database '{0}'"), FText::FromString(GetPathNameSafe(RowData->SharedData->SourceDatabase.Get()))); }) .OnNavigate_Lambda([this, RowData]() { // Open editor if (UPoseSearchDatabase* Database = RowData->SharedData->SourceDatabase.Get()) { if (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { AssetEditorSS->OpenEditorForAsset(Database); if (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Database, true)) { if (Editor->GetEditorName() == FName("PoseSearchDatabaseEditor")) { FDatabaseEditor* DatabaseEditor = static_cast<FDatabaseEditor*>(Editor); // Open asset paused and at specific time as seen on the pose search debugger. DatabaseEditor->SetSelectedPoseIdx(RowData->PoseIdx, DebuggerViewModel->GetDrawQuery(), RowData->SharedData->QueryVector); } } } } })
252 Возвращает SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryTextStyle")) .Text(FText::FromString(TEXT("-"))) .Justification(ETextJustify::Center) .ColorAndOpacity(FSlateColor(FLinearColor::White))
```

<a id="sym-84735"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget::__anonf92563bf0702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 218 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget::__anonf92563bf0702()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [RowData]
219 Возвращает FText::FromString(GetNameSafe(RowData->SharedData->SourceDatabase.Get()))
```

<a id="sym-84736"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget::__anonf92563bf0802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 223 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget::__anonf92563bf0802()
```

Лямбда AST · строки 223–227

```
222 Захват лямбды — [RowData]
224 Возвращает FText::Format( LOCTEXT("DatabaseHyperlinkTooltipFormat", "Open database '{0}'"), FText::FromString(GetPathNameSafe(RowData->SharedData->SourceDatabase.Get())))
```

<a id="sym-84737"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget::__anonf92563bf0902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 229 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::GenerateWidget::__anonf92563bf0902()
```

Лямбда AST · строки 229–249

```
228 Захват лямбды — [this, RowData]
231 Если (UPoseSearchDatabase* Database = RowData->SharedData->SourceDatabase.Get())
233   Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
235     Вызывает AssetEditorSS->OpenEditorForAsset(Database)
237     Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Database, true))
239       Если (Editor->GetEditorName() == FName("PoseSearchDatabaseEditor"))
241         Объявляет — FDatabaseEditor* DatabaseEditor = static_cast<FDatabaseEditor*>(Editor);
244         Вызывает DatabaseEditor->SetSelectedPoseIdx(RowData->PoseIdx, DebuggerViewModel->GetDrawQuery(), RowData->SharedData->QueryVector)
```

<a id="sym-84738"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::ComputeColumnWidth

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 259 · function

```
float UE::PoseSearch::DebuggerDatabaseColumns::FDatabaseName::ComputeColumnWidth(TConstArrayView<FRowDataRef> Rows) const
```

AST · строки 259–272

```
261 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
262 Объявляет — const FSlateFontInfo & CellTextStyle = FAppStyle::GetFontStyle("SmallText");
264 Объявляет — float MinWidth = FontMeasure->Measure(GetLabel(), CellTextStyle).X + ColumnWidthPadding;
266 Перебор — for (const TSharedRef<FDebuggerDatabaseRowData>& Row : Rows)
268   Записывает в MinWidth значение FMath::Max(FontMeasure->Measure(GetNameSafe(Row->SharedData->SourceDatabase.Get()), CellTextStyle).X + ColumnWidthPadding, MinWidth)
271 Возвращает MinWidth
```

<a id="sym-84739"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 279 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetLabel() const
```

AST · строки 279–283

```
281 Объявляет — static const FText Label = LOCTEXT("ColumnLabelAssetName", "Asset");
282 Возвращает Label
```

<a id="sym-84740"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 285 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetLabelTooltip() const
```

AST · строки 285–289

```
287 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipAssetName", "Animation Asset Name");
288 Возвращает LabelTooltip
```

<a id="sym-84741"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 291 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetSortPredicate() const
```

AST · строки 291–297

```
293 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->AssetName < Row1->AssetName; }
```

<a id="sym-84742"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetSortPredicate::__anonf92563bf0a02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 294 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GetSortPredicate::__anonf92563bf0a02(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — []
295 Возвращает Row0->AssetName < Row1->AssetName
```

<a id="sym-84743"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 299 · function

```
TSharedRef<SWidget> UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget(const FRowDataRef & RowData) const
```

AST · строки 299–367

```
301 Если (RowData->IsValid())
303   Возвращает SNew(SHyperlink) .Text_Lambda([RowData]() -> FText { return FText::FromString(RowData->AssetName); }) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText_Lambda([RowData]() -> FText { return FText::Format( LOCTEXT("AssetHyperlinkTooltipFormat", "Open asset '{0}'"), FText::FromString(RowData->AssetPath)); }) .OnNavigate_Lambda([RowData]() { UObject* Asset = nullptr; // Load asset if (UPackage* Package = LoadPackage(NULL, *RowData->AssetPath, LOAD_NoRedirects)) { Package->FullyLoad(); const FString AssetName = FPaths::GetBaseFilename(RowData->AssetPath); Asset = FindObject<UObject>(Package, *AssetName); } else { // Fallback for unsaved assets Asset = FindObject<UObject>(nullptr, *RowData->AssetPath); } // Open editor if (Asset != nullptr) { if (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { AssetEditorSS->OpenEditorForAsset(Asset); if (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Asset, true)) { if (Editor->GetEditorName() == "AnimationEditor") { const IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor); const UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent(); // Open asset paused and at specific time as seen on the pose search debugger. PreviewComponent->PreviewInstance->SetPosition(RowData->AssetTime); PreviewComponent->PreviewInstance->SetPlaying(false); PreviewComponent->PreviewInstance->SetBlendSpacePosition(RowData->BlendParameters); } else if (Editor->GetEditorName() == "PoseSearchInteractionAssetEditor") { IMultiAnimAssetEditor* MultiAnimAssetEditor = static_cast<IMultiAnimAssetEditor*>(Editor); // Open asset paused and at specific time as seen on the pose search debugger. MultiAnimAssetEditor->SetPreviewProperties(RowData->AssetTime, RowData->BlendParameters, false); } } } } })
362 Возвращает SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryTextStyle")) .Text(LOCTEXT("ColumnAssetNameInvalidPose", "Invalid Pose")) .Justification(ETextJustify::Center) .ColorAndOpacity(FSlateColor(FLinearColor::White))
```

<a id="sym-84744"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget::__anonf92563bf0b02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 304 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget::__anonf92563bf0b02()
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [RowData]
304 Возвращает FText::FromString(RowData->AssetName)
```

<a id="sym-84745"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget::__anonf92563bf0c02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 307 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget::__anonf92563bf0c02()
```

Лямбда AST · строки 307–311

```
306 Захват лямбды — [RowData]
308 Возвращает FText::Format( LOCTEXT("AssetHyperlinkTooltipFormat", "Open asset '{0}'"), FText::FromString(RowData->AssetPath))
```

<a id="sym-84746"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget::__anonf92563bf0d02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 313 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::GenerateWidget::__anonf92563bf0d02()
```

Лямбда AST · строки 313–359

```
312 Захват лямбды — [RowData]
314 Объявляет — UObject* Asset = nullptr;
317 Если (UPackage* Package = LoadPackage(NULL, *RowData->AssetPath, LOAD_NoRedirects))
319   Вызывает Package->FullyLoad()
321   Объявляет — const FString AssetName = FPaths::GetBaseFilename(RowData->AssetPath);
322   Записывает в Asset значение FindObject<UObject>(Package, *AssetName)
324 Иначе
327   Записывает в Asset значение FindObject<UObject>(nullptr, *RowData->AssetPath)
331 Если (Asset != nullptr)
333   Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
335     Вызывает AssetEditorSS->OpenEditorForAsset(Asset)
337     Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Asset, true))
339       Если (Editor->GetEditorName() == "AnimationEditor")
341         Объявляет — const IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor);
342         Объявляет — const UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent();
345         Вызывает PreviewComponent->PreviewInstance->SetPosition(RowData->AssetTime)
346         Вызывает PreviewComponent->PreviewInstance->SetPlaying(false)
347         Вызывает PreviewComponent->PreviewInstance->SetBlendSpacePosition(RowData->BlendParameters)
349       Иначе
349         Если (Editor->GetEditorName() == "PoseSearchInteractionAssetEditor")
351           Объявляет — IMultiAnimAssetEditor* MultiAnimAssetEditor = static_cast<IMultiAnimAssetEditor*>(Editor);
354           Вызывает MultiAnimAssetEditor->SetPreviewProperties(RowData->AssetTime, RowData->BlendParameters, false)
```

<a id="sym-84747"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::ComputeColumnWidth

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 369 · function

```
float UE::PoseSearch::DebuggerDatabaseColumns::FAssetName::ComputeColumnWidth(TConstArrayView<FRowDataRef> Rows) const
```

AST · строки 369–382

```
371 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
372 Объявляет — const FSlateFontInfo & CellTextStyle = FAppStyle::GetFontStyle("SmallText");
374 Объявляет — float MinWidth = FontMeasure->Measure(GetLabel(), CellTextStyle).X + ColumnWidthPadding;
376 Перебор — for (const TSharedRef<FDebuggerDatabaseRowData>& Row : Rows)
378   Записывает в MinWidth значение FMath::Max(FontMeasure->Measure(Row->AssetName, CellTextStyle).X, MinWidth)
381 Возвращает MinWidth
```

<a id="sym-84748"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 389 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetLabel() const
```

AST · строки 389–393

```
391 Объявляет — static const FText Label = LOCTEXT("ColumnLabelFrame", "Frame");
392 Возвращает Label
```

<a id="sym-84749"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 395 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetLabelTooltip() const
```

AST · строки 395–399

```
397 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipFrame", "Frame number from the start of the Animation Asset");
398 Возвращает LabelTooltip
```

<a id="sym-84750"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 401 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetSortPredicate() const
```

AST · строки 401–407

```
403 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->AnimFrame < Row1->AnimFrame; }
```

<a id="sym-84751"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetSortPredicate::__anonf92563bf0e02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 404 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetSortPredicate::__anonf92563bf0e02(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — []
405 Возвращает Row0->AnimFrame < Row1->AnimFrame
```

<a id="sym-84752"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 409 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FFrame::GetRowText(const FRowDataRef & Row) const
```

AST · строки 409–416

```
411 Если (Row->IsValid())
413   Возвращает FText::AsNumber(Row->AnimFrame, &FNumberFormattingOptions::DefaultNoGrouping())
415 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84753"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 423 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetLabel() const
```

AST · строки 423–427

```
425 Объявляет — static const FText Label = LOCTEXT("ColumnLabelTime", "Time");
426 Возвращает Label
```

<a id="sym-84754"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 429 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetLabelTooltip() const
```

AST · строки 429–433

```
431 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipTime", "Time in seconds from the start of the Animation Asset");
432 Возвращает LabelTooltip
```

<a id="sym-84755"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 435 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetSortPredicate() const
```

AST · строки 435–441

```
437 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->AssetTime < Row1->AssetTime; }
```

<a id="sym-84756"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetSortPredicate::__anonf92563bf0f02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 438 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetSortPredicate::__anonf92563bf0f02(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — []
439 Возвращает Row0->AssetTime < Row1->AssetTime
```

<a id="sym-84757"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 443 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FTime::GetRowText(const FRowDataRef & Row) const
```

AST · строки 443–450

```
445 Если (Row->IsValid())
447   Возвращает FText::AsNumber(Row->AssetTime, &FNumberFormattingOptions().SetUseGrouping(false).SetMaximumFractionalDigits(2))
449 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84758"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 457 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetLabel() const
```

AST · строки 457–461

```
459 Объявляет — static const FText Label = LOCTEXT("ColumnLabelPercentage", "Percent");
460 Возвращает Label
```

<a id="sym-84759"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 463 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetLabelTooltip() const
```

AST · строки 463–467

```
465 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipPercentage", "Time in percentage from the start of the Animation Asset");
466 Возвращает LabelTooltip
```

<a id="sym-84760"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 469 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetSortPredicate() const
```

AST · строки 469–475

```
471 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->AnimPercentage < Row1->AnimPercentage; }
```

<a id="sym-84761"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetSortPredicate::__anonf92563bf1002

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 472 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetSortPredicate::__anonf92563bf1002(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — []
473 Возвращает Row0->AnimPercentage < Row1->AnimPercentage
```

<a id="sym-84762"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 477 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPercentage::GetRowText(const FRowDataRef & Row) const
```

AST · строки 477–484

```
479 Если (Row->IsValid())
481   Возвращает FText::AsPercent(Row->AnimPercentage, &FNumberFormattingOptions().SetMaximumFractionalDigits(2))
483 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84763"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 491 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetLabel() const
```

AST · строки 491–495

```
493 Объявляет — static const FText Label = LOCTEXT("ColumnLabelCost", "Cost");
494 Возвращает Label
```

<a id="sym-84764"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 497 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetLabelTooltip() const
```

AST · строки 497–501

```
499 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipCost", "Total Cost of the associated Pose");
500 Возвращает LabelTooltip
```

<a id="sym-84765"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 503 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetSortPredicate() const
```

AST · строки 503–509

```
505 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCost < Row1->PoseCost; }
```

<a id="sym-84766"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetSortPredicate::__anonf92563bf1102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 506 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetSortPredicate::__anonf92563bf1102(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 506–508

```
505 Захват лямбды — []
507 Возвращает Row0->PoseCost < Row1->PoseCost
```

<a id="sym-84767"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 511 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetRowText(const FRowDataRef & Row) const
```

AST · строки 511–518

```
513 Если (Row->IsValid() && Row->PoseCost.IsValid())
515   Возвращает FText::AsNumber(Row->PoseCost)
517 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84768"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 520 · function

```
FSlateColor UE::PoseSearch::DebuggerDatabaseColumns::FCost::GetColorAndOpacity(const FRowDataRef & Row) const
```

AST · строки 520–523

```
522 Возвращает Row->CostColor
```

<a id="sym-84769"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 530 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetLabel() const
```

AST · строки 530–534

```
532 Объявляет — static const FText Label = LOCTEXT("ColumnLabelPCACost", "PCA Cost");
533 Возвращает Label
```

<a id="sym-84770"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 536 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetLabelTooltip() const
```

AST · строки 536–540

```
538 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipPCACost", "Total PCA Cost of the associated Pose");
539 Возвращает LabelTooltip
```

<a id="sym-84771"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 542 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetSortPredicate() const
```

AST · строки 542–548

```
544 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PosePCACost < Row1->PosePCACost; }
```

<a id="sym-84772"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetSortPredicate::__anonf92563bf1202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 545 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetSortPredicate::__anonf92563bf1202(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 545–547

```
544 Захват лямбды — []
546 Возвращает Row0->PosePCACost < Row1->PosePCACost
```

<a id="sym-84773"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 550 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetRowText(const FRowDataRef & Row) const
```

AST · строки 550–557

```
552 Если (Row->IsValid())
554   Возвращает FText::AsNumber(Row->PosePCACost)
556 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84774"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 559 · function

```
FSlateColor UE::PoseSearch::DebuggerDatabaseColumns::FPCACost::GetColorAndOpacity(const FRowDataRef & Row) const
```

AST · строки 559–562

```
561 Возвращает Row->PCACostColor
```

<a id="sym-84775"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::FChannelBreakdownCostColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 567 · function

```
UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::FChannelBreakdownCostColumn(int32 SortIndex,int32 InBreakdownCostIndex,const FText & InLabel)
```

AST · строки 567–573

```
568 Инициализирует — : ITextColumn(SortIndex) , Label(InLabel) , LabelTooltip(FText::Format(LOCTEXT("ColumnLabelTooltipChannelBreakdownCost", "Breakdown Cost for the Channel '{0}'"), InLabel)) , BreakdownCostIndex(InBreakdownCostIndex)
572 Пустое тело функции.
```

<a id="sym-84776"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 575 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetLabel() const
```

AST · строки 575–578

```
577 Возвращает Label
```

<a id="sym-84777"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 580 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetLabelTooltip() const
```

AST · строки 580–583

```
582 Возвращает LabelTooltip
```

<a id="sym-84778"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 585 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetSortPredicate() const
```

AST · строки 585–599

```
587 Возвращает [this](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { if (!Row0->IsValid()) { return true; } if (!Row1->IsValid()) { return false; } return Row0->CostBreakdowns[BreakdownCostIndex] < Row1->CostBreakdowns[BreakdownCostIndex]; }
```

<a id="sym-84779"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetSortPredicate::__anonf92563bf1302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 588 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetSortPredicate::__anonf92563bf1302(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 588–598

```
587 Захват лямбды — [this]
589 Если (!Row0->IsValid())
591   Возвращает true
593 Если (!Row1->IsValid())
595   Возвращает false
597 Возвращает Row0->CostBreakdowns[BreakdownCostIndex] < Row1->CostBreakdowns[BreakdownCostIndex]
```

<a id="sym-84780"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 601 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetRowText(const FRowDataRef & Row) const
```

AST · строки 601–612

```
603 Если (Row->IsValid())
605   Объявляет — const float LabelCost = Row->CostBreakdowns[BreakdownCostIndex];
606   Если (LabelCost != UE_MAX_FLT)
608     Возвращает FText::AsNumber(LabelCost)
611 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84781"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 614 · function

```
FSlateColor UE::PoseSearch::DebuggerDatabaseColumns::FChannelBreakdownCostColumn::GetColorAndOpacity(const FRowDataRef & Row) const
```

AST · строки 614–621

```
616 Если (Row->CostBreakdownsColors.IsValidIndex(BreakdownCostIndex))
618   Возвращает Row->CostBreakdownsColors[BreakdownCostIndex]
620 Возвращает FLinearColor::White
```

<a id="sym-84782"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 632 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetLabel() const
```

AST · строки 632–636

```
634 Объявляет — static const FText Label = LOCTEXT("ColumnLabelCostModifier", "Bias");
635 Возвращает Label
```

<a id="sym-84783"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 638 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetLabelTooltip() const
```

AST · строки 638–642

```
640 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipCostModifier", "Total Cost for all the Bias contributions");
641 Возвращает LabelTooltip
```

<a id="sym-84784"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 644 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetSortPredicate() const
```

AST · строки 644–650

```
646 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCost.GetCostAddend() < Row1->PoseCost.GetCostAddend(); }
```

<a id="sym-84785"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetSortPredicate::__anonf92563bf1402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 647 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetSortPredicate::__anonf92563bf1402(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — []
648 Возвращает Row0->PoseCost.GetCostAddend() < Row1->PoseCost.GetCostAddend()
```

<a id="sym-84786"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 652 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FCostModifier::GetRowText(const FRowDataRef & Row) const
```

AST · строки 652–659

```
654 Если (Row->IsValid())
656   Возвращает FText::AsNumber(Row->PoseCost.GetCostAddend())
658 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84787"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 666 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetLabel() const
```

AST · строки 666–670

```
668 Объявляет — static const FText Label = LOCTEXT("ColumnLabelContinuingPoseCost", "ContinuingPoseCost");
669 Возвращает Label
```

<a id="sym-84788"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 672 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetLabelTooltip() const
```

AST · строки 672–676

```
674 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipContinuingPoseCost", "Continuing Pose Cost Bias contribution");
675 Возвращает LabelTooltip
```

<a id="sym-84789"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 678 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetSortPredicate() const
```

AST · строки 678–684

```
680 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCost.GetContinuingPoseCostAddend() < Row1->PoseCost.GetContinuingPoseCostAddend(); }
```

<a id="sym-84790"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetSortPredicate::__anonf92563bf1502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 681 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetSortPredicate::__anonf92563bf1502(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — []
682 Возвращает Row0->PoseCost.GetContinuingPoseCostAddend() < Row1->PoseCost.GetContinuingPoseCostAddend()
```

<a id="sym-84791"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 686 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingPoseCost::GetRowText(const FRowDataRef & Row) const
```

AST · строки 686–693

```
688 Если (Row->IsValid())
690   Возвращает FText::AsNumber(Row->PoseCost.GetContinuingPoseCostAddend())
692 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84792"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 700 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetLabel() const
```

AST · строки 700–704

```
702 Объявляет — static const FText Label = LOCTEXT("ColumnLabelContinuingInteractionCost", "ContinuingInteractionCost");
703 Возвращает Label
```

<a id="sym-84793"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 706 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetLabelTooltip() const
```

AST · строки 706–710

```
708 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipContinuingInteractionCost", "Continuing Interaction Cost Bias contribution (interaction with the same anim contexts with the same assigned roles)");
709 Возвращает LabelTooltip
```

<a id="sym-84794"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 712 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetSortPredicate() const
```

AST · строки 712–718

```
714 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCost.GetContinuingInteractionCostAddend() < Row1->PoseCost.GetContinuingInteractionCostAddend(); }
```

<a id="sym-84795"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetSortPredicate::__anonf92563bf1602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 715 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetSortPredicate::__anonf92563bf1602(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 715–717

```
714 Захват лямбды — []
716 Возвращает Row0->PoseCost.GetContinuingInteractionCostAddend() < Row1->PoseCost.GetContinuingInteractionCostAddend()
```

<a id="sym-84796"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 720 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingInteractionCost::GetRowText(const FRowDataRef & Row) const
```

AST · строки 720–727

```
722 Если (Row->IsValid())
724   Возвращает FText::AsNumber(Row->PoseCost.GetContinuingInteractionCostAddend())
726 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84797"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 734 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetLabel() const
```

AST · строки 734–738

```
736 Объявляет — static const FText Label = LOCTEXT("ColumnLabelContinuingContextInteractionCost", "ContinuingContextInteractionCost");
737 Возвращает Label
```

<a id="sym-84798"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 740 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetLabelTooltip() const
```

AST · строки 740–744

```
742 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipContinuingContextInteractionCost", "Continuing Context Interaction Cost Bias contribution (interaction with the same anim contexts, assigned roles may differ)");
743 Возвращает LabelTooltip
```

<a id="sym-84799"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 746 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetSortPredicate() const
```

AST · строки 746–752

```
748 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCost.GetContinuingContextInteractionCostAddend() < Row1->PoseCost.GetContinuingContextInteractionCostAddend(); }
```

<a id="sym-84800"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetSortPredicate::__anonf92563bf1702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 749 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetSortPredicate::__anonf92563bf1702(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — []
750 Возвращает Row0->PoseCost.GetContinuingContextInteractionCostAddend() < Row1->PoseCost.GetContinuingContextInteractionCostAddend()
```

<a id="sym-84801"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 754 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FContinuingContextInteractionCost::GetRowText(const FRowDataRef & Row) const
```

AST · строки 754–761

```
756 Если (Row->IsValid())
758   Возвращает FText::AsNumber(Row->PoseCost.GetContinuingContextInteractionCostAddend())
760 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84802"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 768 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetLabel() const
```

AST · строки 768–772

```
770 Объявляет — static const FText Label = LOCTEXT("ColumnLabelNotifyCost", "NotifyCost");
771 Возвращает Label
```

<a id="sym-84803"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 774 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetLabelTooltip() const
```

AST · строки 774–778

```
776 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipNotifyCost", "Notify Cost Bias contribution");
777 Возвращает LabelTooltip
```

<a id="sym-84804"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 780 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetSortPredicate() const
```

AST · строки 780–786

```
782 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCost.GetNotifyCostAddend() < Row1->PoseCost.GetNotifyCostAddend(); }
```

<a id="sym-84805"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetSortPredicate::__anonf92563bf1802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 783 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetSortPredicate::__anonf92563bf1802(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 783–785

```
782 Захват лямбды — []
784 Возвращает Row0->PoseCost.GetNotifyCostAddend() < Row1->PoseCost.GetNotifyCostAddend()
```

<a id="sym-84806"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 788 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FNotifyCost::GetRowText(const FRowDataRef & Row) const
```

AST · строки 788–795

```
790 Если (Row->IsValid())
792   Возвращает FText::AsNumber(Row->PoseCost.GetNotifyCostAddend())
794 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84807"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 803 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetLabel() const
```

AST · строки 803–807

```
805 Объявляет — static const FText Label = LOCTEXT("ColumnLabelMirrored", "Mirror");
806 Возвращает Label
```

<a id="sym-84808"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 809 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetLabelTooltip() const
```

AST · строки 809–813

```
811 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipMirrored", "Mirror state of the associated Pose");
812 Возвращает LabelTooltip
```

<a id="sym-84809"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 815 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetSortPredicate() const
```

AST · строки 815–821

```
817 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->bMirrored < Row1->bMirrored; }
```

<a id="sym-84810"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetSortPredicate::__anonf92563bf1902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 818 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetSortPredicate::__anonf92563bf1902(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 818–820

```
817 Захват лямбды — []
819 Возвращает Row0->bMirrored < Row1->bMirrored
```

<a id="sym-84811"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 823 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FMirrored::GetRowText(const FRowDataRef & Row) const
```

AST · строки 823–840

```
825 Объявляет — static const FText RowTextMirrored = FText::Format(LOCTEXT("ColumnMirrored_Mirrored", "{0}"), { true } );
826 Объявляет — static const FText RowTextUnmirrored = FText::Format(LOCTEXT("ColumnMirrored_Mirrored", "{0}"), { false } );
827 Объявляет — static const FText RowTextUnknown = LOCTEXT("ColumnMirrored_Unknown", "-");
829 Если (!Row->IsValid())
831   Возвращает RowTextUnknown
834 Если (Row->bMirrored)
836   Возвращает RowTextMirrored
839 Возвращает RowTextUnmirrored
```

<a id="sym-84812"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 847 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetLabel() const
```

AST · строки 847–851

```
849 Объявляет — static const FText Label = LOCTEXT("ColumnLabelLooping", "Loop");
850 Возвращает Label
```

<a id="sym-84813"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 853 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetLabelTooltip() const
```

AST · строки 853–857

```
855 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipLooping", "Loop state of the associated Pose");
856 Возвращает LabelTooltip
```

<a id="sym-84814"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 859 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetSortPredicate() const
```

AST · строки 859–865

```
861 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->bLooping < Row1->bLooping; }
```

<a id="sym-84815"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetSortPredicate::__anonf92563bf1a02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 862 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetSortPredicate::__anonf92563bf1a02(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — []
863 Возвращает Row0->bLooping < Row1->bLooping
```

<a id="sym-84816"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 867 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FLooping::GetRowText(const FRowDataRef & Row) const
```

AST · строки 867–884

```
869 Объявляет — static const FText RowTextLooping = FText::Format(LOCTEXT("ColumnLooping_Looping", "{0}"), { true } );
870 Объявляет — static const FText RowTextNotLooping = FText::Format(LOCTEXT("ColumnLooping_NotLooping", "{0}"), { false } );
871 Объявляет — static const FText RowTextUnknown = LOCTEXT("ColumnLooping_Unknown", "-");
873 Если (!Row->IsValid())
875   Возвращает RowTextUnknown
878 Если (Row->bLooping)
880   Возвращает RowTextLooping
883 Возвращает RowTextNotLooping
```

<a id="sym-84817"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 891 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetLabel() const
```

AST · строки 891–895

```
893 Объявляет — static const FText Label = LOCTEXT("ColumnLabelBlendParams", "Blend Params");
894 Возвращает Label
```

<a id="sym-84818"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 897 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetLabelTooltip() const
```

AST · строки 897–901

```
899 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelBlendTooltipParams", "Blend Params used to sample the associated BlendSpace asset");
900 Возвращает LabelTooltip
```

<a id="sym-84819"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 903 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetSortPredicate() const
```

AST · строки 903–911

```
905 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return ( Row0->BlendParameters[0] < Row1->BlendParameters[0] || Row0->BlendParameters[1] < Row1->BlendParameters[1]); }
```

<a id="sym-84820"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetSortPredicate::__anonf92563bf1b02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 906 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetSortPredicate::__anonf92563bf1b02(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 906–910

```
905 Захват лямбды — []
907 Возвращает ( Row0->BlendParameters[0] < Row1->BlendParameters[0] || Row0->BlendParameters[1] < Row1->BlendParameters[1])
```

<a id="sym-84821"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 913 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FBlendParameters::GetRowText(const FRowDataRef & Row) const
```

AST · строки 913–920

```
915 Если (Row->IsValid())
917   Возвращает FText::Format(LOCTEXT("Blend Parameters", "{0}, {1}"), FText::AsNumber(Row->BlendParameters[0]), FText::AsNumber(Row->BlendParameters[1]))
919 Возвращает FText::FromString(TEXT("-"))
```

<a id="sym-84822"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetLabel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 927 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetLabel() const
```

AST · строки 927–931

```
929 Объявляет — static const FText Label = LOCTEXT("ColumnLabelPoseCandidateFlags", "Flags");
930 Возвращает Label
```

<a id="sym-84823"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetLabelTooltip

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 933 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetLabelTooltip() const
```

AST · строки 933–937

```
935 Объявляет — static const FText LabelTooltip = LOCTEXT("ColumnLabelTooltipPoseCandidateFlags", "Flags indicating why a Pose has been discarded");
936 Возвращает LabelTooltip
```

<a id="sym-84824"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetSortPredicate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 939 · function

```
FSortPredicate UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetSortPredicate() const
```

AST · строки 939–945

```
941 Возвращает [](const FRowDataRef& Row0, const FRowDataRef& Row1) -> bool { return Row0->PoseCandidateFlags < Row1->PoseCandidateFlags; }
```

<a id="sym-84825"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetSortPredicate::__anonf92563bf1c02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 942 · function

```
bool UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetSortPredicate::__anonf92563bf1c02(const FRowDataRef& Row0, const FRowDataRef& Row1)
```

Лямбда AST · строки 942–944

```
941 Захват лямбды — []
943 Возвращает Row0->PoseCandidateFlags < Row1->PoseCandidateFlags
```

<a id="sym-84826"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetRowText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 947 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetRowText(const FRowDataRef & Row) const
```

AST · строки 947–992

```
949 Если (Row->IsValid() && EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::AnyDiscardedMask))
951   Объявляет — FString Sring;
953   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_PoseJumpThresholdTime))
955     Вызывает Sring.Append("J ")
958   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_PoseReselectHistory))
960     Вызывает Sring.Append("H ")
963   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_BlockTransition))
965     Вызывает Sring.Append("B ")
968   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_PoseFilter))
970     Вызывает Sring.Append("F ")
973   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_AssetIdxFilter))
975     Вызывает Sring.Append("A ")
978   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_Search))
980     Вызывает Sring.Append("S ")
983   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_AssetReselection))
985     Вызывает Sring.Append("R ")
988   Возвращает FText::FromString(Sring)
991 Возвращает FText::GetEmpty()
```

<a id="sym-84827"></a>

## UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetRowToolTipText

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseColumns.h, строка 994 · function

```
FText UE::PoseSearch::DebuggerDatabaseColumns::FPoseCandidateFlags::GetRowToolTipText(const FRowDataRef & Row) const
```

AST · строки 994–1040

```
996 Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::AnyDiscardedMask))
998   Объявляет — FTextBuilder TextBuilder;
999   Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_Reason_Tooltip", "Pose discarded because of:"))
1001   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_PoseJumpThresholdTime))
1003     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_PoseJumpThresholdTime_Tooltip", "(J) Pose Jump Threshold Time"))
1006   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_PoseReselectHistory))
1008     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_PoseReselectHistory_Tooltip", "(H) Pose Reselect History"))
1011   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_BlockTransition))
1013     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_BlockTransition_Tooltip", "(B) Block Transition"))
1016   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_PoseFilter))
1018     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_PoseFilter_Tooltip", "(F) Filter"))
1021   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_AssetIdxFilter))
1023     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_AssetIdxFilter_Tooltip", "(A) Asset Idx Filter"))
1026   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_Search))
1028     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_Search_Tooltip", "(S) Search"))
1031   Если (EnumHasAnyFlags(Row->PoseCandidateFlags, EPoseCandidateFlags::DiscardedBy_AssetReselection))
1033     Вызывает TextBuilder.AppendLine(LOCTEXT("DiscardedBy_AssetReselection_Tooltip", "(R) Disable Reselection"))
1036   Возвращает TextBuilder.ToText()
1039 Возвращает FText::GetEmpty()
```

<a id="sym-84828"></a>

## UE::PoseSearch::SDebuggerDatabaseRow::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseRow.h, строка 18 · function

```
UE::PoseSearch::SDebuggerDatabaseRow::SLATE_BEGIN_ARGS(SDebuggerDatabaseRow)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-84829"></a>

## UE::PoseSearch::SDebuggerDatabaseRow::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseRow.h, строка 19 · function

```
UE::PoseSearch::SDebuggerDatabaseRow::SLATE_ATTRIBUTE(const SDebuggerDatabaseView::FColumnMap *,ColumnMap)
```

Границы Ctags · строки 19–45

```
31 Записывает в ColumnMap значение InArgs._ColumnMap
32 Вызывает check(ColumnMap.IsBound())
34 Записывает в Row значение InRow
36 Записывает в RowBrush значение InRowBrush
37 Вызывает check(RowBrush)
39 Вызывает SMultiColumnTableRow<TSharedRef<FDebuggerDatabaseRowData>>::Construct( FSuperRowType::FArguments() .Padding(InPaddingMargin) .Style(&InRowStyle), InOwnerTable )
```

<a id="sym-84830"></a>

## UE::PoseSearch::SDebuggerDatabaseRow::GenerateWidgetForColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseRow.h, строка 47 · function

```
TSharedRef<SWidget> UE::PoseSearch::SDebuggerDatabaseRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 47–69

```
50 Объявляет — const TSharedRef<DebuggerDatabaseColumns::IColumn>& Column = (*ColumnMap.Get())[InColumnName];
52 Объявляет — const TSharedRef<SWidget> Widget = Column->GenerateWidget(Row.ToSharedRef());
54 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(RowBrush) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0.0f, 3.0f) [ Widget ] ]
```

<a id="sym-84831"></a>

## UE::PoseSearch::FDebuggerDatabaseRowData::FDebuggerDatabaseRowData

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseRowData.h, строка 29 · function

```
UE::PoseSearch::FDebuggerDatabaseRowData::FDebuggerDatabaseRowData(TSharedRef<FDebuggerDatabaseSharedData> InSharedData)
```

AST · строки 29–29

```
29 Инициализирует — : SharedData(InSharedData)
29 Пустое тело функции.
```

<a id="sym-84832"></a>

## UE::PoseSearch::FDebuggerDatabaseRowData::IsValid

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseRowData.h, строка 30 · function

```
bool UE::PoseSearch::FDebuggerDatabaseRowData::IsValid() const
```

Результат определяет оператор != для левого операнда PoseIdx и правого операнда INDEX_NONE.

AST · строки 30–30

```
30 Возвращает PoseIdx != INDEX_NONE
```

<a id="sym-84833"></a>

## UE::PoseSearch::ResolveDatabaseFromId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 34 · function

```
UPoseSearchDatabase * UE::PoseSearch::ResolveDatabaseFromId(uint64 DatabaseId)
```

AST · строки 34–57

```
36 Объявляет — UPoseSearchDatabase* Database = nullptr;
37 Если (const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession())
39   Если (const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider"))
41     Объявляет — FString PathName;
43     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
44     Если (const FObjectInfo* DatabaseInfo = GameplayProvider->FindObjectInfo(DatabaseId))
46       Записывает в PathName значение DatabaseInfo->PathName
50     Если (!PathName.IsEmpty())
52       Записывает в Database значение TSoftObjectPtr<UPoseSearchDatabase>(FSoftObjectPath(PathName)).LoadSynchronous()
56 Возвращает Database
```

<a id="sym-84834"></a>

## UE::PoseSearch::ArraySum

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 59 · function

```
float UE::PoseSearch::ArraySum(TConstArrayView<float> View,int32 StartIndex,int32 Offset)
```

AST · строки 59–68

```
61 Объявляет — float Sum = 0.f;
62 Объявляет — const int32 EndIndex = StartIndex + Offset;
63 Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
65   Обновляет Sum операцией += с View[i]
67 Возвращает Sum
```

<a id="sym-84835"></a>

## UE::PoseSearch::SCostBreakDownData::SCostBreakDownData

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 73 · function

```
UE::PoseSearch::SCostBreakDownData::SCostBreakDownData(const TArray<FTraceMotionMatchingStateDatabaseEntry> & DatabaseEntries,bool bIsVerbose)
```

AST · строки 73–89

```
76 Объявляет — TLabelBuilder LabelBuilder;
77 Объявляет — FAsyncPoseSearchDatabasesManagementCache DatabasesManagementCache;
78 Перебор — for (const FTraceMotionMatchingStateDatabaseEntry& DbEntry : DatabaseEntries)
80   Объявляет — const UPoseSearchDatabase* Database = ResolveDatabaseFromId(DbEntry.DatabaseId);
81   Если (EAsyncBuildIndexResult::Success == DatabasesManagementCache(Database))
83     Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Database->Schema->GetChannels())
85       Вызывает AnalyzeChannelRecursively(LabelBuilder, ChannelPtr.Get(), bIsVerbose)
```

<a id="sym-84836"></a>

## UE::PoseSearch::SCostBreakDownData::ProcessData

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 91 · function

```
void UE::PoseSearch::SCostBreakDownData::ProcessData(TArray<TSharedRef<FDebuggerDatabaseRowData>> & InOutUnfilteredDatabaseRows) const
```

AST · строки 91–117

```
93 Перебор — for (TSharedRef<FDebuggerDatabaseRowData>& UnfilteredDatabaseRowRef : InOutUnfilteredDatabaseRows)
95   Объявляет — FDebuggerDatabaseRowData& UnfilteredDatabaseRow = UnfilteredDatabaseRowRef.Get();
96   Вызывает UnfilteredDatabaseRow.CostBreakdowns.AddDefaulted(LabelToChannels.Num())
98   Цикл — for (int32 LabelToChannelIndex = 0; LabelToChannelIndex < LabelToChannels.Num(); ++LabelToChannelIndex)
100     Объявляет — const FLabelToChannels& LabelToChannel = LabelToChannels[LabelToChannelIndex];
105     Объявляет — float CostBreakdown = 0.f;
106     Перебор — for (const UPoseSearchFeatureChannel* Channel : LabelToChannel.Channels)
109       Если (UnfilteredDatabaseRow.SharedData->SourceDatabase->Schema == Channel->GetSchema())
111         Обновляет CostBreakdown операцией += с ArraySum(UnfilteredDatabaseRow.CostVector, Channel->GetChannelDataOffset(), Channel->GetChannelCardinality())
114     Записывает в UnfilteredDatabaseRow.CostBreakdowns[LabelToChannelIndex] значение CostBreakdown
```

<a id="sym-84837"></a>

## UE::PoseSearch::SCostBreakDownData::AreLabelsEqualTo

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 119 · function

```
bool UE::PoseSearch::SCostBreakDownData::AreLabelsEqualTo(const TConstArrayView<FText> OtherLabels) const
```

AST · строки 119–135

```
121 Если (LabelToChannels.Num() != OtherLabels.Num())
123   Возвращает false
126 Цикл — for (int32 i = 0; i < LabelToChannels.Num(); ++i)
128   Если (!LabelToChannels[i].Label.EqualTo(OtherLabels[i]))
130     Возвращает false
134 Возвращает true
```

<a id="sym-84838"></a>

## UE::PoseSearch::SCostBreakDownData::GetLabels

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 137 · function

```
const TArray<FText> UE::PoseSearch::SCostBreakDownData::GetLabels() const
```

AST · строки 137–145

```
139 Объявляет — TArray<FText> Labels;
140 Перебор — for (const FLabelToChannels& LabelToChannel : LabelToChannels)
142   Вызывает Labels.Add(LabelToChannel.Label)
144 Возвращает Labels
```

<a id="sym-84839"></a>

## UE::PoseSearch::SCostBreakDownData::AnalyzeChannelRecursively

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 148 · function

```
void UE::PoseSearch::SCostBreakDownData::AnalyzeChannelRecursively(TLabelBuilder & LabelBuilder,const UPoseSearchFeatureChannel * Channel,bool bIsVerbose)
```

AST · строки 148–179

```
150 Вызывает LabelBuilder.Reset()
151 Объявляет — const FText Label = FText::FromString(Channel->GetLabel(LabelBuilder, ELabelFormat::Full_Vertical).ToString());
153 Объявляет — bool bLabelFound = false;
154 Цикл — for (int32 i = 0; i < LabelToChannels.Num(); ++i)
156   Если (LabelToChannels[i].Label.EqualTo(Label))
158     Вызывает LabelToChannels[i].Channels.AddUnique(Channel)
159     Записывает в bLabelFound значение true
162 Если (!bLabelFound)
164   Вызывает LabelToChannels.AddDefaulted()
165   Записывает в LabelToChannels.Last().Label значение Label
166   Вызывает LabelToChannels.Last().Channels.Add(Channel)
169 Если (bIsVerbose)
171   Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& SubChannelPtr : Channel->GetSubChannels())
173     Если (const UPoseSearchFeatureChannel* SubChannel = SubChannelPtr.Get())
175       Вызывает AnalyzeChannelRecursively(LabelBuilder, SubChannel, bIsVerbose)
```

<a id="sym-84840"></a>

## UE::PoseSearch::AddUnfilteredDatabaseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 189 · function

```
void UE::PoseSearch::AddUnfilteredDatabaseRow(const UPoseSearchDatabase * Database,TConstArrayView<float> DynamicWeightsSqrt,TArray<TSharedRef<FDebuggerDatabaseRowData>> & UnfilteredDatabaseRows,TSharedRef<FDebuggerDatabaseSharedData> SharedData,int32 DbPoseIdx,EPoseCandidateFlags PoseCandidateFlags,TConstArrayView<uint32> PoseToPCAValuesVectorIndexes,const FPoseSearchCost & Cost=FPoseSearchCost ())
```

AST · строки 189–260

```
193 Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
194 Если (const FSearchIndexAsset* SearchIndexAsset = SearchIndex.GetAssetForPoseSafe(DbPoseIdx))
196   Объявляет — TSharedRef<FDebuggerDatabaseRowData>& Row = UnfilteredDatabaseRows.Add_GetRef(MakeShared<FDebuggerDatabaseRowData>(SharedData));
198   Объявляет — const float Time = Database->GetNormalizedAssetTime(DbPoseIdx);
200   Записывает в Row->PoseIdx значение DbPoseIdx
201   Записывает в Row->PoseCandidateFlags значение PoseCandidateFlags
202   Записывает в Row->DbAssetIdx значение SearchIndexAsset->GetSourceAssetIdx()
203   Записывает в Row->AssetTime значение Time
204   Записывает в Row->bMirrored значение SearchIndexAsset->IsMirrored()
206   Вызывает Row->CostVector.SetNum(Database->Schema->SchemaCardinality)
207   Объявляет — TArray<float> BufferUsedForReconstruction;
208   Объявляет — const TConstArrayView<float> PoseValues = SearchIndex.GetPoseValuesSafe(DbPoseIdx, BufferUsedForReconstruction);
212   Объявляет — const bool bIsQueryVectorValid = SharedData->QueryVector.Num() == PoseValues.Num();
213   Объявляет — const TConstArrayView<float> QueryVector = bIsQueryVectorValid ? TConstArrayView<float>(SharedData->QueryVector) : TConstArrayView<float>(PoseValues);
215   Вызывает CompareFeatureVectors(PoseValues, QueryVector, DynamicWeightsSqrt, Row->CostVector)
217   Если (Cost.IsValid())
219     Записывает в Row->PoseCost значение Cost
221   Иначе
224     Объявляет — const float ContinuingPoseCostAddend = 0.f;
225     Объявляет — const float ContinuingInteractionCostAddend = 0.f;
226     Объявляет — const float ContinuingContextInteractionCostAddend = 0.f;
227     Записывает в Row->PoseCost значение FPoseSearchCost(ArraySum(Row->CostVector, 0, Database->Schema->SchemaCardinality), SearchIndex.PoseMetadata[DbPoseIdx].GetCostAddend(), ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
230   Если (!SharedData->PCAQueryVector.IsEmpty())
232     Объявляет — const int32 PCAValuesVectorIdx = PoseToPCAValuesVectorIndexes.IsEmpty() ? DbPoseIdx : PoseToPCAValuesVectorIndexes[DbPoseIdx];
233     Если (PCAValuesVectorIdx >= 0)
235       Объявляет — TConstArrayView<float> PCAPoseValues = SearchIndex.GetPCAPoseValues(PCAValuesVectorIdx);
236       Если (SharedData->PCAQueryVector.Num() == PCAPoseValues.Num())
238         Записывает в Row->PosePCACost значение CompareFeatureVectors(SharedData->PCAQueryVector, PCAPoseValues)
243   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAsset = Database->GetDatabaseAnimationAsset(SearchIndexAsset->GetSourceAssetIdx()))
245     Объявляет — const FVector BlendParameters = SearchIndexAsset->GetBlendParameters();
246     Объявляет — const float PlayLength = DatabaseAsset->GetPlayLength(BlendParameters);
247     Объявляет — const UObject* AnimationAsset = DatabaseAsset->GetAnimationAsset();
249     Записывает в Row->AssetName значение DatabaseAsset->GetName()
250     Записывает в Row->AssetPath значение AnimationAsset ? AnimationAsset->GetPathName() : ""
251     Записывает в Row->bLooping значение DatabaseAsset->IsLooping()
252     Записывает в Row->BlendParameters значение BlendParameters
254     Объявляет — const float RealAssetTime = Database->GetRealAssetTime(DbPoseIdx);
255     Объявляет — const FFrameRate& DefaultFrameRate = UAnimationSettings::Get()->GetDefaultFrameRate();
256     Записывает в Row->AnimFrame значение DefaultFrameRate.AsFrameTime(RealAssetTime).RoundToFrame().Value
257     Записывает в Row->AnimPercentage значение FMath::IsNearlyZero(PlayLength) ? 0.f : RealAssetTime / PlayLength
```

<a id="sym-84841"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Update

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 262 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::Update(const FTraceMotionMatchingStateMessage & State)
```

AST · строки 262–548

```
265 Объявляет — static const FLinearColor DiscardedRowColor(0.314f, 0.314f, 0.314f);
266 Объявляет — static const FLinearColor BestScoreRowColor = FLinearColor::Green;
267 Объявляет — static const FLinearColor WorstScoreRowColor = FLinearColor::Red;
269 Объявляет — using namespace DebuggerDatabaseColumns;
271 Объявляет — bool bIsVerbose = false;
273 Объявляет — TSharedPtr<FDebuggerViewModel> ViewModel;
274 Если (TSharedPtr<SDebuggerView> DebuggerView = ParentDebuggerViewPtr.Pin())
276   Записывает в ViewModel значение DebuggerView->GetViewModel()
277   Записывает в bIsVerbose значение ViewModel->IsVerbose()
280 Вызывает UnfilteredDatabaseRows.Reset()
282 Объявляет — bool bAddPCACost = false;
283 Объявляет — TArray<uint32> PoseToPCAValuesVectorIndexes;
284 Объявляет — TAlignedArray<float> DynamicWeightsSqrtBuffer;
286 Вызывает InvalidDatabaseRows.Reset()
287 Вызывает InvalidDatabaseRows.Add(MakeShared<FDebuggerDatabaseRowData>(MakeShared<FDebuggerDatabaseSharedData>()))
289 Объявляет — FAsyncPoseSearchDatabasesManagementCache DatabasesManagementCache;
290 Перебор — for (const FTraceMotionMatchingStateDatabaseEntry& DbEntry : State.DatabaseEntries)
292   Объявляет — UPoseSearchDatabase* Database = ResolveDatabaseFromId(DbEntry.DatabaseId);
293   Если (EAsyncBuildIndexResult::Success == DatabasesManagementCache(Database))
295     Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
296     Вызывает SearchIndex.GetPoseToPCAValuesVectorIndexes(PoseToPCAValuesVectorIndexes)
298     Объявляет — TSharedRef<FDebuggerDatabaseSharedData> SharedData = MakeShared<FDebuggerDatabaseSharedData>();
299     Записывает в SharedData->SourceDatabase значение Database
300     Записывает в SharedData->QueryVector значение DbEntry.QueryVector
304     Если (Database->PoseSearchMode == EPoseSearchMode::PCAKDTree && DbEntry.QueryVector.Num() == Database->Schema->SchemaCardinality)
306       Вызывает SharedData->PCAQueryVector.SetNumZeroed(Database->GetNumberOfPrincipalComponents())
307       Вызывает SearchIndex.PCAProject(DbEntry.QueryVector, SharedData->PCAQueryVector)
308       Записывает в bAddPCACost значение bIsVerbose
311     Вызывает DynamicWeightsSqrtBuffer.SetNumUninitialized(SearchIndex.WeightsSqrt.Num())
312     Объявляет — TConstArrayView<float> DynamicWeightsSqrt = Database->CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
314     Перебор — for (const FTraceMotionMatchingStatePoseEntry& PoseEntry : DbEntry.PoseEntries)
316       Вызывает AddUnfilteredDatabaseRow(Database, DynamicWeightsSqrt, UnfilteredDatabaseRows, SharedData, PoseEntry.DbPoseIdx, PoseEntry.PoseCandidateFlags, PoseToPCAValuesVectorIndexes, PoseEntry.Cost)
319     Если (UPoseSearchDebuggerConfig::Get().bShowAllPoses)
321       Объявляет — bool bAddMissingPoseEntries = false;
324       Объявляет — TSet<int32> PoseEntriesIdx;
325       Перебор — for (const FTraceMotionMatchingStatePoseEntry& PoseEntry : DbEntry.PoseEntries)
327         Вызывает PoseEntriesIdx.Add(PoseEntry.DbPoseIdx)
329         Объявляет — const bool bIsContinuingPose = EnumHasAnyFlags(PoseEntry.PoseCandidateFlags, EPoseCandidateFlags::Valid_ContinuingPose);
330         Обновляет bAddMissingPoseEntries операцией |= с !bIsContinuingPose
334       Если (bAddMissingPoseEntries)
336         Цикл — for (int32 DbPoseIdx = 0; DbPoseIdx < SearchIndex.GetNumPoses(); ++DbPoseIdx)
338           Если (!PoseEntriesIdx.Find(DbPoseIdx))
340             Вызывает AddUnfilteredDatabaseRow(Database, DynamicWeightsSqrt, UnfilteredDatabaseRows, SharedData, DbPoseIdx, EPoseCandidateFlags::DiscardedBy_Search, PoseToPCAValuesVectorIndexes)
348 Объявляет — SCostBreakDownData CostBreakDownData(State.DatabaseEntries, bIsVerbose);
349 Если (!UnfilteredDatabaseRows.IsEmpty())
351   Вызывает CostBreakDownData.ProcessData(UnfilteredDatabaseRows)
354   Объявляет — float MinCost = UE_MAX_FLT;
355   Объявляет — float MaxCost = -UE_MAX_FLT;
357   Объявляет — float MinPCACost = UE_MAX_FLT;
358   Объявляет — float MaxPCACost = -UE_MAX_FLT;
360   Объявляет — TArray<float> MinCostBreakdowns;
361   Объявляет — TArray<float> MaxCostBreakdowns;
363   Объявляет — const int32 CostBreakdownsCardinality = UnfilteredDatabaseRows[0]->CostBreakdowns.Num();
364   Вызывает MinCostBreakdowns.Init(UE_MAX_FLT, CostBreakdownsCardinality)
365   Вызывает MaxCostBreakdowns.Init(-UE_MAX_FLT, CostBreakdownsCardinality)
367   Перебор — for (TSharedRef<FDebuggerDatabaseRowData>& UnfilteredRow : UnfilteredDatabaseRows)
369     Если (EnumHasAnyFlags(UnfilteredRow->PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask))
371       Объявляет — const float Cost = UnfilteredRow->PoseCost;
372       Записывает в MinCost значение FMath::Min(MinCost, Cost)
373       Записывает в MaxCost значение FMath::Max(MaxCost, Cost)
375       Объявляет — const float PCACost = UnfilteredRow->PosePCACost;
376       Записывает в MinPCACost значение FMath::Min(MinPCACost, PCACost)
377       Записывает в MaxPCACost значение FMath::Max(MaxPCACost, PCACost)
379       Цикл — for (int32 Index = 0; Index < CostBreakdownsCardinality; ++Index)
381         Объявляет — const float Value = UnfilteredRow->CostBreakdowns[Index];
382         Если (Value != UE_MAX_FLT)
384           Записывает в MinCostBreakdowns[Index] значение FMath::Min(MinCostBreakdowns[Index], Value)
385           Записывает в MaxCostBreakdowns[Index] значение FMath::Max(MaxCostBreakdowns[Index], Value)
392   Объявляет — const float DeltaCost = FMath::Max(MaxCost - MinCost, UE_KINDA_SMALL_NUMBER);
393   Объявляет — const float DeltaPCACost = FMath::Max(MaxPCACost - MinPCACost, UE_KINDA_SMALL_NUMBER);
394   Объявляет — TArray<float> DeltaCostBreakdowns;
395   Вызывает DeltaCostBreakdowns.SetNumUninitialized(CostBreakdownsCardinality)
396   Цикл — for (int32 Index = 0; Index < CostBreakdownsCardinality; ++Index)
398     Записывает в DeltaCostBreakdowns[Index] значение FMath::Max(MaxCostBreakdowns[Index] - MinCostBreakdowns[Index], UE_KINDA_SMALL_NUMBER)
402   Перебор — for (TSharedRef<FDebuggerDatabaseRowData>& UnfilteredRow : UnfilteredDatabaseRows)
404     Если (EnumHasAnyFlags(UnfilteredRow->PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask))
406       Объявляет — const float CostBlend = (UnfilteredRow->PoseCost - MinCost) / DeltaCost;
407       Записывает в UnfilteredRow->CostColor значение BestScoreRowColor + (WorstScoreRowColor - BestScoreRowColor) * CostBlend
409       Объявляет — const float PCACostBlend = (UnfilteredRow->PosePCACost - MinPCACost) / DeltaPCACost;
410       Записывает в UnfilteredRow->PCACostColor значение BestScoreRowColor + (WorstScoreRowColor - BestScoreRowColor) * PCACostBlend
412       Вызывает UnfilteredRow->CostBreakdownsColors.SetNumUninitialized(CostBreakdownsCardinality)
413       Цикл — for (int32 Index = 0; Index < CostBreakdownsCardinality; ++Index)
415         Объявляет — const float CostBreakdownBlend = (UnfilteredRow->CostBreakdowns[Index] - MinCostBreakdowns[Index]) / DeltaCostBreakdowns[Index];
416         Записывает в UnfilteredRow->CostBreakdownsColors[Index] значение BestScoreRowColor + (WorstScoreRowColor - BestScoreRowColor) * CostBreakdownBlend
419     Иначе
421       Записывает в UnfilteredRow->CostColor значение DiscardedRowColor
422       Записывает в UnfilteredRow->PCACostColor значение DiscardedRowColor
423       Вызывает UnfilteredRow->CostBreakdownsColors.Init(DiscardedRowColor, CostBreakdownsCardinality)
428 Если (bHasPCACostColumn != bAddPCACost || bWasVerbose != bIsVerbose || !CostBreakDownData.AreLabelsEqualTo(OldLabels))
430   Записывает в bHasPCACostColumn значение bAddPCACost
431   Записывает в bWasVerbose значение bIsVerbose
433   Записывает в OldLabels значение CostBreakDownData.GetLabels()
436   Вызывает Columns.Reset()
439   Объявляет — int32 ColumnIdx = 0;
440   Вызывает AddColumn(MakeShared<FDatabaseName>(ColumnIdx++, ViewModel))
441   Вызывает AddColumn(MakeShared<FAssetName>(ColumnIdx++))
443   Объявляет — TSharedRef<FCost> CostColumn = MakeShared<FCost>(ColumnIdx++);
444   Вызывает AddColumn(CostColumn)
446   Если (bAddPCACost)
448     Вызывает AddColumn(MakeShared<FPCACost>(ColumnIdx++))
451   Если (bIsVerbose)
453     Вызывает AddColumn(MakeShared<FContinuingPoseCost>(ColumnIdx++))
454     Вызывает AddColumn(MakeShared<FNotifyCost>(ColumnIdx++))
455     Вызывает AddColumn(MakeShared<FContinuingInteractionCost>(ColumnIdx++))
456     Вызывает AddColumn(MakeShared<FContinuingContextInteractionCost>(ColumnIdx++))
458   Иначе
460     Вызывает AddColumn(MakeShared<FCostModifier>(ColumnIdx++))
463   Объявляет — int32 LabelIdx = 0;
464   Перебор — for (const FText& Label : CostBreakDownData.GetLabels())
466     Вызывает AddColumn(MakeShared<FChannelBreakdownCostColumn>(ColumnIdx++, LabelIdx++, Label))
469   Вызывает AddColumn(MakeShared<FFrame>(ColumnIdx++))
470   Вызывает AddColumn(MakeShared<FTime>(ColumnIdx++))
471   Вызывает AddColumn(MakeShared<FPercentage>(ColumnIdx++))
472   Вызывает AddColumn(MakeShared<FMirrored>(ColumnIdx++))
473   Вызывает AddColumn(MakeShared<FLooping>(ColumnIdx++))
474   Вызывает AddColumn(MakeShared<FPoseIdx>(ColumnIdx++))
475   Вызывает AddColumn(MakeShared<FAssetIdx>(ColumnIdx++))
476   Вызывает AddColumn(MakeShared<FBlendParameters>(ColumnIdx++))
477   Вызывает AddColumn(MakeShared<FPoseCandidateFlags>(ColumnIdx++))
479   Записывает в SortColumn значение CostColumn->ColumnId
482   Вызывает ActiveView.ScrollBar->SetVisibility(EVisibility::Hidden)
483   Вызывает ContinuingPoseView.ScrollBar->SetVisibility(EVisibility::Hidden)
486   Вызывает ActiveView.HeaderRow->ClearColumns()
487   Вызывает ContinuingPoseView.HeaderRow->ClearColumns()
488   Вызывает FilteredDatabaseView.HeaderRow->ClearColumns()
491   Вызывает Columns.ValueSort([](const TSharedRef<IColumn> Column0, const TSharedRef<IColumn> Column1) { return Column0->SortIndex < Column1->SortIndex; })
497   Перебор — for (TPair<FName, TSharedRef<IColumn>>& ColumnPair : Columns)
499     Записывает в ColumnPair.Value->Width значение ColumnPair.Value->ComputeColumnWidth(UnfilteredDatabaseRows)
502     Если (ColumnPair.Value->ColumnId == SortColumn && SortMode != EColumnSortMode::None)
504       Обновляет ColumnPair.Value->Width операцией += с DebuggerDatabaseColumns::ColumnSortWidthPadding
509   Перебор — for (TPair<FName, TSharedRef<IColumn>>& ColumnPair : Columns)
511     Объявляет — IColumn& Column = ColumnPair.Value.Get();
512     Если (ColumnPair.Value->bEnabled)
514       Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs = SHeaderRow::FColumn::FArguments() .ColumnId(Column.ColumnId) .DefaultTooltip(Column.GetLabelTooltip()) .SortMode(this, &SDebuggerDatabaseView::GetColumnSortMode, Column.ColumnId) .OnSort(this, &SDebuggerDatabaseView::OnColumnSortModeChanged) .ManualWidth(this, &SDebuggerDatabaseView::GetColumnWidth, Column.ColumnId) .OnWidthChanged(this, &SDebuggerDatabaseView::OnColumnWidthChanged, Column.ColumnId) .VAlignHeader(VAlign_Center) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Fill) .HeaderContent() [ SNew(SBox) .VAlign( VAlign_Fill ) .HAlign( HAlign_Fill ) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Column.GetLabel()) .Margin(FMargin(5.f, 5.f, 5.f, 5.f)) .Justification(ETextJustify::Center) ] ];
539       Вызывает FilteredDatabaseView.HeaderRow->AddColumn(ColumnArgs)
540       Вызывает ContinuingPoseView.HeaderRow->AddColumn(ColumnArgs)
541       Вызывает ActiveView.HeaderRow->AddColumn(ColumnArgs)
546 Вызывает SortDatabaseRows()
547 Вызывает PopulateViewRows()
```

<a id="sym-84842"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Update::__anonaa7d8e740102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 492 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Update::__anonaa7d8e740102(const TSharedRef<IColumn> Column0, const TSharedRef<IColumn> Column1)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — []
493 Возвращает Column0->SortIndex < Column1->SortIndex
```

<a id="sym-84843"></a>

## UE::PoseSearch::SDebuggerDatabaseView::AddColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 550 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::AddColumn(TSharedRef<DebuggerDatabaseColumns::IColumn> && Column)
```

Передаёт управление Columns.Add с аргументами Column->ColumnId, Column. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает Columns.Add(Column->ColumnId, Column)
```

<a id="sym-84844"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetColumnSortMode

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 555 · function

```
EColumnSortMode::Type UE::PoseSearch::SDebuggerDatabaseView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 555–563

```
557 Если (ColumnId == SortColumn)
559   Возвращает SortMode
562 Возвращает EColumnSortMode::None
```

<a id="sym-84845"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetColumnWidth

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 565 · function

```
float UE::PoseSearch::SDebuggerDatabaseView::GetColumnWidth(const FName ColumnId) const
```

AST · строки 565–568

```
567 Возвращает Columns[ColumnId]->Width
```

<a id="sym-84846"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnColumnSortModeChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 570 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 570–590

```
572 Объявляет — const bool bHasSortColumnChanged = SortColumn != ColumnId;
575 Если (bHasSortColumnChanged)
577   Обновляет Columns[SortColumn]->Width операцией -= с DebuggerDatabaseColumns::ColumnSortWidthPadding
580 Записывает в SortColumn значение ColumnId
581 Записывает в SortMode значение InSortMode
582 Вызывает SortDatabaseRows()
583 Вызывает PopulateViewRows()
586 Если (bHasSortColumnChanged && SortMode != EColumnSortMode::None)
588   Обновляет Columns[SortColumn]->Width операцией += с DebuggerDatabaseColumns::ColumnSortWidthPadding
```

<a id="sym-84847"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnColumnWidthChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 592 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnColumnWidthChanged(const float NewWidth,FName ColumnId) const
```

AST · строки 592–595

```
594 Записывает в Columns[ColumnId]->Width значение NewWidth
```

<a id="sym-84848"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnFilterTextChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 597 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 597–601

```
599 Записывает в FilterText значение SearchText
600 Вызывает PopulateViewRows()
```

<a id="sym-84849"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnShowAllPosesCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 603 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnShowAllPosesCheckboxChanged(ECheckBoxState State)
```

AST · строки 603–617

```
605 Записывает в UPoseSearchDebuggerConfig::Get().bShowAllPoses значение State == ECheckBoxState::Checked
607 Если (TSharedPtr<SDebuggerView> DebuggerView = ParentDebuggerViewPtr.Pin())
609   Если (TSharedPtr<FDebuggerViewModel> ViewModel = DebuggerView->GetViewModel())
611     Если (const FTraceMotionMatchingStateMessage* MotionMatchingState = ViewModel.Get()->GetMotionMatchingState())
613       Вызывает Update(*MotionMatchingState)
```

<a id="sym-84850"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnShowOnlyBestAssetPoseCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 619 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnShowOnlyBestAssetPoseCheckboxChanged(ECheckBoxState State)
```

AST · строки 619–623

```
621 Записывает в UPoseSearchDebuggerConfig::Get().bShowOnlyBestAssetPose значение State == ECheckBoxState::Checked
622 Вызывает PopulateViewRows()
```

<a id="sym-84851"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnHideInvalidPosesCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 625 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnHideInvalidPosesCheckboxChanged(ECheckBoxState State)
```

AST · строки 625–629

```
627 Записывает в UPoseSearchDebuggerConfig::Get().bHideInvalidPoses значение State == ECheckBoxState::Checked
628 Вызывает PopulateViewRows()
```

<a id="sym-84852"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnUseRegexCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 631 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnUseRegexCheckboxChanged(ECheckBoxState State)
```

AST · строки 631–635

```
633 Записывает в UPoseSearchDebuggerConfig::Get().bUseRegex значение State == ECheckBoxState::Checked
634 Вызывает PopulateViewRows()
```

<a id="sym-84853"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 637 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,SDebuggerDatabaseView::FTable & Table)
```

AST · строки 637–645

```
639 Записывает в Table.PreviouslySelectedItems значение Table.ListView->GetSelectedItems()
641 Если (Row.IsValid())
643   Вызывает OnPoseSelectionChanged.ExecuteIfBound(Row->SharedData->SourceDatabase.Get(), Row->PoseIdx, Row->AssetTime)
```

<a id="sym-84854"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 647 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnViewSelectionChanged с аргументами Row, ActiveView. Сам вызов записан как отдельная инструкция.

AST · строки 647–650

```
649 Вызывает OnViewSelectionChanged(Row, ActiveView)
```

<a id="sym-84855"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 652 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnViewSelectionChanged с аргументами Row, ContinuingPoseView. Сам вызов записан как отдельная инструкция.

AST · строки 652–655

```
654 Вызывает OnViewSelectionChanged(Row, ContinuingPoseView)
```

<a id="sym-84856"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 657 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnViewSelectionChanged с аргументами Row, FilteredDatabaseView. Сам вызов записан как отдельная инструкция.

AST · строки 657–660

```
659 Вызывает OnViewSelectionChanged(Row, FilteredDatabaseView)
```

<a id="sym-84857"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 662 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnViewMouseButtonClick(const TSharedPtr<FDebuggerDatabaseRowData> Row,SDebuggerDatabaseView::FTable & Table)
```

AST · строки 662–671

```
664 Объявляет — const TArray<TSharedRef<FDebuggerDatabaseRowData>> CurrentlySelectedItems = Table.ListView->GetSelectedItems();
666 Если (CurrentlySelectedItems.Num() == 1 && Table.PreviouslySelectedItems.Num() == 1 && CurrentlySelectedItems[0] == Row && Table.PreviouslySelectedItems[0] == Row)
669   Вызывает Table.ListView->ClearSelection()
```

<a id="sym-84858"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 673 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewMouseButtonClick(const TSharedRef<FDebuggerDatabaseRowData> Row)
```

Передаёт управление OnViewMouseButtonClick с аргументами Row, ActiveView. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает OnViewMouseButtonClick(Row, ActiveView)
```

<a id="sym-84859"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 678 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewMouseButtonClick(const TSharedRef<FDebuggerDatabaseRowData> Row)
```

Передаёт управление OnViewMouseButtonClick с аргументами Row, ContinuingPoseView. Сам вызов записан как отдельная инструкция.

AST · строки 678–681

```
680 Вызывает OnViewMouseButtonClick(Row, ContinuingPoseView)
```

<a id="sym-84860"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 683 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewMouseButtonClick(const TSharedRef<FDebuggerDatabaseRowData> Row)
```

Передаёт управление OnViewMouseButtonClick с аргументами Row, FilteredDatabaseView. Сам вызов записан как отдельная инструкция.

AST · строки 683–686

```
685 Вызывает OnViewMouseButtonClick(Row, FilteredDatabaseView)
```

<a id="sym-84861"></a>

## UE::PoseSearch::SDebuggerDatabaseView::SortDatabaseRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 688 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::SortDatabaseRows()
```

AST · строки 688–706

```
690 Если (!UnfilteredDatabaseRows.IsEmpty() && Columns.Contains(SortColumn))
692   Если (SortMode == EColumnSortMode::Ascending)
694     Вызывает UnfilteredDatabaseRows.Sort(Columns[SortColumn]->GetSortPredicate())
696   Иначе
696     Если (SortMode == EColumnSortMode::Descending)
698       Объявляет — auto DescendingPredicate = [this](const auto& Lhs, const auto& Rhs) -> bool { return !Columns[SortColumn]->GetSortPredicate()(Lhs, Rhs); };
703       Вызывает UnfilteredDatabaseRows.Sort(DescendingPredicate)
```

<a id="sym-84862"></a>

## UE::PoseSearch::SDebuggerDatabaseView::SortDatabaseRows::__anonaa7d8e740202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 699 · function

```
bool UE::PoseSearch::SDebuggerDatabaseView::SortDatabaseRows::__anonaa7d8e740202(const auto& Lhs, const auto& Rhs)
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — [this]
700 Возвращает !Columns[SortColumn]->GetSortPredicate()(Lhs, Rhs)
```

<a id="sym-84863"></a>

## UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 708 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows()
```

AST · строки 708–848

```
710 Вызывает ActiveView.Rows.Reset()
711 Вызывает ContinuingPoseView.Rows.Reset()
712 Вызывает FilteredDatabaseView.Rows.Reset()
714 Объявляет — const int32 UnfilteredDatabaseRowsNum = UnfilteredDatabaseRows.Num();
715 Если (UnfilteredDatabaseRowsNum > 0)
717   Объявляет — FString FilterString = FilterText.ToString();
718   Объявляет — TArray<FString> Tokens;
719   Вызывает FilterString.ParseIntoArrayWS(Tokens)
720   Объявляет — const bool bHasNameFilter = !Tokens.IsEmpty();
721   Объявляет — FRegexPattern Pattern(FilterString);
723   Объявляет — TSet<int32> BestAssetPoseIndex;
724   Если (UPoseSearchDebuggerConfig::Get().bShowOnlyBestAssetPose)
726     Объявляет — TArray<int32> SortIndex;
727     Вызывает SortIndex.SetNumUninitialized(UnfilteredDatabaseRowsNum)
728     Цикл — for (int32 i = 0; i < UnfilteredDatabaseRowsNum; ++i)
730       Записывает в SortIndex[i] значение i
734     Вызывает Algo::Sort(SortIndex, [this](int32 IndexA, int32 IndexB) { const FDebuggerDatabaseRowData& RowDataA = UnfilteredDatabaseRows[IndexA].Get(); const FDebuggerDatabaseRowData& RowDataB = UnfilteredDatabaseRows[IndexB].Get(); if (RowDataA.SharedData->SourceDatabase != RowDataB.SharedData->SourceDatabase) { const int32 DatabaseNameCompare = GetNameSafe(RowDataA.SharedData->SourceDatabase.Get()).Compare(GetNameSafe(RowDataB.SharedData->SourceDatabase.Get())); if (DatabaseNameCompare < 0) { return true; } const int32 DatabasePathCompare = GetPathNameSafe(RowDataA.SharedData->SourceDatabase.Get()).Compare(GetPathNameSafe(RowDataB.SharedData->SourceDatabase.Get())); return DatabasePathCompare < 0; } if (RowDataA.DbAssetIdx == RowDataB.DbAssetIdx) { const bool bIsRowDataAValid = EnumHasAnyFlags(RowDataA.PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask); const bool bIsRowDataBValid = EnumHasAnyFlags(RowDataB.PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask); if (bIsRowDataAValid == bIsRowDataBValid) { return RowDataA.PoseCost < RowDataB.PoseCost; } return bIsRowDataAValid; } return RowDataA.DbAssetIdx < RowDataB.DbAssetIdx; })
766     Объявляет — int32 PreviousDbAssetIdx = INDEX_NONE;
767     Объявляет — TWeakObjectPtr<const UPoseSearchDatabase> PreviousSourceDatabase;
768     Цикл — for (int32 i = 0; i < UnfilteredDatabaseRowsNum; ++i)
770       Объявляет — const FDebuggerDatabaseRowData& RowData = UnfilteredDatabaseRows[SortIndex[i]].Get();
771       Если (PreviousDbAssetIdx != RowData.DbAssetIdx || PreviousSourceDatabase != RowData.SharedData->SourceDatabase)
775         Вызывает BestAssetPoseIndex.Add(RowData.PoseIdx)
776         Записывает в PreviousDbAssetIdx значение RowData.DbAssetIdx
777         Записывает в PreviousSourceDatabase значение RowData.SharedData->SourceDatabase
782   Цикл — for (int32 i = 0; i < UnfilteredDatabaseRowsNum; ++i)
784     Объявляет — const TSharedRef<FDebuggerDatabaseRowData>& UnfilteredRow = UnfilteredDatabaseRows[i];
786     Объявляет — bool bTryAddToFilteredDatabaseViewRows = true;
787     Если (EnumHasAnyFlags(UnfilteredRow->PoseCandidateFlags, EPoseCandidateFlags::Valid_ContinuingPose))
789       Вызывает ContinuingPoseView.Rows.Add(UnfilteredRow)
790       Записывает в bTryAddToFilteredDatabaseViewRows значение false
793     Если (EnumHasAnyFlags(UnfilteredRow->PoseCandidateFlags, EPoseCandidateFlags::Valid_CurrentPose))
795       Вызывает ActiveView.Rows.Add(UnfilteredRow)
796       Записывает в bTryAddToFilteredDatabaseViewRows значение false
799     Если (UPoseSearchDebuggerConfig::Get().bShowOnlyBestAssetPose)
801       Если (!BestAssetPoseIndex.Find(UnfilteredRow->PoseIdx))
803         Записывает в bTryAddToFilteredDatabaseViewRows значение false
807     Если (bTryAddToFilteredDatabaseViewRows)
809       Объявляет — bool bPassesNameFilter = true;
810       Если (UPoseSearchDebuggerConfig::Get().bHideInvalidPoses && !EnumHasAnyFlags(UnfilteredRow->PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask))
812         Записывает в bPassesNameFilter значение false
814       Иначе
814         Если (UPoseSearchDebuggerConfig::Get().bUseRegex)
816           Объявляет — FRegexMatcher Matcher(Pattern, UnfilteredRow->AssetName);
817           Записывает в bPassesNameFilter значение Matcher.FindNext()
819         Иначе
819           Если (bHasNameFilter)
821             Записывает в bPassesNameFilter значение Algo::AllOf(Tokens, [&](FString Token) { return UnfilteredRow->AssetName.Contains(Token); })
827       Если (bPassesNameFilter)
829         Вызывает FilteredDatabaseView.Rows.Add(UnfilteredRow)
835 Вызывает ActiveView.ListView->RequestListRefresh()
836 Вызывает ContinuingPoseView.ListView->RequestListRefresh()
837 Вызывает FilteredDatabaseView.ListView->RequestListRefresh()
839 Если (ActiveView.Rows.IsEmpty())
841   Вызывает ActiveView.Rows.Add(InvalidDatabaseRows[0])
844 Если (ContinuingPoseView.Rows.IsEmpty())
846   Вызывает ContinuingPoseView.Rows.Add(InvalidDatabaseRows[0])
```

<a id="sym-84864"></a>

## UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows::__anonaa7d8e740302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 735 · function

```
UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows::__anonaa7d8e740302(int32 IndexA, int32 IndexB)
```

Лямбда AST · строки 735–763

```
734 Захват лямбды — [this]
736 Объявляет — const FDebuggerDatabaseRowData& RowDataA = UnfilteredDatabaseRows[IndexA].Get();
737 Объявляет — const FDebuggerDatabaseRowData& RowDataB = UnfilteredDatabaseRows[IndexB].Get();
739 Если (RowDataA.SharedData->SourceDatabase != RowDataB.SharedData->SourceDatabase)
741   Объявляет — const int32 DatabaseNameCompare = GetNameSafe(RowDataA.SharedData->SourceDatabase.Get()).Compare(GetNameSafe(RowDataB.SharedData->SourceDatabase.Get()));
742   Если (DatabaseNameCompare < 0)
744     Возвращает true
747   Объявляет — const int32 DatabasePathCompare = GetPathNameSafe(RowDataA.SharedData->SourceDatabase.Get()).Compare(GetPathNameSafe(RowDataB.SharedData->SourceDatabase.Get()));
748   Возвращает DatabasePathCompare < 0
751 Если (RowDataA.DbAssetIdx == RowDataB.DbAssetIdx)
753   Объявляет — const bool bIsRowDataAValid = EnumHasAnyFlags(RowDataA.PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask);
754   Объявляет — const bool bIsRowDataBValid = EnumHasAnyFlags(RowDataB.PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask);
756   Если (bIsRowDataAValid == bIsRowDataBValid)
758     Возвращает RowDataA.PoseCost < RowDataB.PoseCost
760   Возвращает bIsRowDataAValid
762 Возвращает RowDataA.DbAssetIdx < RowDataB.DbAssetIdx
```

<a id="sym-84865"></a>

## UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows::__anonaa7d8e740402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 822 · function

```
UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows::__anonaa7d8e740402(FString Token)
```

Лямбда AST · строки 822–824

```
821 Захват лямбды — [&]
823 Возвращает UnfilteredRow->AssetName.Contains(Token)
```

<a id="sym-84866"></a>

## UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateDatabaseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 850 · function

```
TSharedRef<ITableRow> UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateDatabaseRow(TSharedRef<FDebuggerDatabaseRowData> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 850–854

```
852 Возвращает SNew(SDebuggerDatabaseRow, OwnerTable, Item, FilteredDatabaseView.RowStyle, &FilteredDatabaseView.RowBrush, FMargin(0.0f, 2.0f, 6.0f, 2.0f)) .ColumnMap(this, &SDebuggerDatabaseView::GetColumnMap)
```

<a id="sym-84867"></a>

## UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateActiveRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 856 · function

```
TSharedRef<ITableRow> UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateActiveRow(TSharedRef<FDebuggerDatabaseRowData> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 856–860

```
858 Возвращает SNew(SDebuggerDatabaseRow, OwnerTable, Item, ActiveView.RowStyle, &ActiveView.RowBrush, FMargin(0.0f, 2.0f, 6.0f, 4.0f)) .ColumnMap(this, &SDebuggerDatabaseView::GetColumnMap)
```

<a id="sym-84868"></a>

## UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateContinuingPoseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 862 · function

```
TSharedRef<ITableRow> UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateContinuingPoseRow(TSharedRef<FDebuggerDatabaseRowData> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 862–866

```
864 Возвращает SNew(SDebuggerDatabaseRow, OwnerTable, Item, ContinuingPoseView.RowStyle, &ContinuingPoseView.RowBrush, FMargin(0.0f, 2.0f, 6.0f, 4.0f)) .ColumnMap(this, &SDebuggerDatabaseView::GetColumnMap)
```

<a id="sym-84869"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 868 · function

```
void UE::PoseSearch::SDebuggerDatabaseView::Construct(const FArguments & InArgs)
```

AST · строки 868–1224

```
870 Записывает в ParentDebuggerViewPtr значение InArgs._Parent
871 Записывает в OnPoseSelectionChanged значение InArgs._OnPoseSelectionChanged
872 Вызывает check(OnPoseSelectionChanged.IsBound())
875 Записывает в ActiveView.HeaderRow значение SNew(SHeaderRow)
878 Записывает в ActiveView.ScrollBar значение SNew(SScrollBar) .Orientation(Orient_Vertical) .HideWhenNotInUse(false) .AlwaysShowScrollbar(true) .AlwaysShowScrollbarTrack(true)
884 Записывает в ActiveView.ListView значение SNew(SListView<TSharedRef<FDebuggerDatabaseRowData>>) .ListItemsSource(&ActiveView.Rows) .HeaderRow(ActiveView.HeaderRow.ToSharedRef()) .OnGenerateRow(this, &SDebuggerDatabaseView::HandleGenerateActiveRow) .ExternalScrollbar(ActiveView.ScrollBar) .OnSelectionChanged(this, &SDebuggerDatabaseView::OnActiveViewSelectionChanged) .OnMouseButtonClick(this, &SDebuggerDatabaseView::OnActiveViewMouseButtonClick)
892 Записывает в ActiveView.RowStyle значение FAppStyle::GetWidgetStyle<FTableRowStyle>("TableView.Row")
893 Записывает в ActiveView.RowBrush значение *FAppStyle::GetBrush("DetailsView.CategoryTop")
896 Записывает в ContinuingPoseView.HeaderRow значение SNew(SHeaderRow).Visibility(EVisibility::Collapsed)
899 Записывает в ContinuingPoseView.ScrollBar значение SNew(SScrollBar) .Orientation(Orient_Vertical) .HideWhenNotInUse(false) .AlwaysShowScrollbar(true) .AlwaysShowScrollbarTrack(true)
905 Записывает в ContinuingPoseView.ListView значение SNew(SListView<TSharedRef<FDebuggerDatabaseRowData>>) .ListItemsSource(&ContinuingPoseView.Rows) .HeaderRow(ContinuingPoseView.HeaderRow.ToSharedRef()) .OnGenerateRow(this, &SDebuggerDatabaseView::HandleGenerateContinuingPoseRow) .ExternalScrollbar(ContinuingPoseView.ScrollBar) .OnSelectionChanged(this, &SDebuggerDatabaseView::OnContinuingPoseViewSelectionChanged) .OnMouseButtonClick(this, &SDebuggerDatabaseView::OnContinuingPoseViewMouseButtonClick)
913 Записывает в ContinuingPoseView.RowStyle значение FAppStyle::GetWidgetStyle<FTableRowStyle>("TableView.Row")
914 Записывает в ContinuingPoseView.RowBrush значение *FAppStyle::GetBrush("DetailsView.CategoryTop")
917 Записывает в FilteredDatabaseView.ScrollBar значение SNew(SScrollBar) .Orientation(Orient_Vertical) .HideWhenNotInUse(false) .AlwaysShowScrollbar(true) .AlwaysShowScrollbarTrack(true)
923 Записывает в FilteredDatabaseView.HeaderRow значение SNew(SHeaderRow).Visibility(EVisibility::Collapsed)
925 Записывает в FilteredDatabaseView.ListView значение SNew(SListView<TSharedRef<FDebuggerDatabaseRowData>>) .ListItemsSource(&FilteredDatabaseView.Rows) .HeaderRow(FilteredDatabaseView.HeaderRow.ToSharedRef()) .OnGenerateRow(this, &SDebuggerDatabaseView::HandleGenerateDatabaseRow) .ExternalScrollbar(FilteredDatabaseView.ScrollBar) .OnSelectionChanged(this, &SDebuggerDatabaseView::OnFilteredDatabaseViewSelectionChanged) .OnMouseButtonClick(this, &SDebuggerDatabaseView::OnFilteredDatabaseViewMouseButtonClick)
933 Записывает в FilteredDatabaseView.RowStyle значение FAppStyle::GetWidgetStyle<FTableRowStyle>("TableView.Row")
935 Вызывает FilteredDatabaseView.RowStyle.SetSelectedTextColor(FLinearColor(FVector3f(0.8f)))
936 Записывает в FilteredDatabaseView.RowBrush значение *FAppStyle::GetBrush("ToolPanel.GroupBorder")
938 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarAlwaysVisible(true) + SScrollBox::Slot() .FillSize(1.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Side and top margins, ignore bottom handled by the color border below .Padding(0.0f, 5.0f, 0.0f, 0.0f) .AutoHeight() [ // Active Row text tab SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(0.0f) .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(30.0f, 3.0f, 30.0f, 0.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("ActivePoseLabel", "Active Pose")) ] ] ] // Active row list view with scroll bar + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) [ ActiveView.ListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ ActiveView.ScrollBar.ToSharedRef() ] ] ] + SVerticalBox::Slot() // Side and top margins, ignore bottom handled by the color border below .Padding(0.0f, 5.0f, 0.0f, 0.0f) .AutoHeight() [ // ContinuingPose Row text tab SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(0.0f) .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(30.0f, 3.0f, 30.0f, 0.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("ContinuingPoseLabel", "Continuing Pose")) ] ] ] // ContinuingPose row list view with scroll bar + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) [ ContinuingPoseView.ListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ ContinuingPoseView.ScrollBar.ToSharedRef() ] ] ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ // Database view text tab SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(30.0f, 3.0f, 30.0f, 0.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("PoseCandidatesLabel", "Pose Candidates")) ] ] .AutoWidth() + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(&FilteredDatabaseView.RowStyle.EvenRowBackgroundBrush) ] ] .AutoHeight() // Gray line below the tab + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(0.0f, 3.0f, 0.0f, 3.0f)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10, 5, 10, 5) [ SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SDebuggerDatabaseView::OnFilterTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 5, 10, 5) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return UPoseSearchDebuggerConfig::Get().bShowAllPoses ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { SDebuggerDatabaseView::OnShowAllPosesCheckboxChanged(State); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerShowAllPosesFlag", "Show All Poses")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 5, 10, 5) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return UPoseSearchDebuggerConfig::Get().bShowOnlyBestAssetPose ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { SDebuggerDatabaseView::OnShowOnlyBestAssetPoseCheckboxChanged(State); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerShowOnlyBestAssetPoseFlag", "Only Best Asset Pose")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 5, 10, 5) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return UPoseSearchDebuggerConfig::Get().bHideInvalidPoses ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { SDebuggerDatabaseView::OnHideInvalidPosesCheckboxChanged(State); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerHideInvalidPosesFlag", "Hide Invalid Poses")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 5, 10, 5) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return UPoseSearchDebuggerConfig::Get().bUseRegex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { SDebuggerDatabaseView::OnUseRegexCheckboxChanged(State); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerUseRegexFlag", "Use Regex")) ] ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) [ FilteredDatabaseView.ListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ FilteredDatabaseView.ScrollBar.ToSharedRef() ] ] ] ] ]
1219 Записывает в SortMode значение EColumnSortMode::Ascending
1220 Вызывает OldLabels.Reset()
1221 Вызывает Columns.Reset()
1222 Записывает в bHasPCACostColumn значение false
1223 Записывает в bWasVerbose значение false
```

<a id="sym-84870"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1127 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740502
```

Лямбда AST · строки 1127–1129

```
1126 Захват лямбды — [this]
1128 Возвращает UPoseSearchDebuggerConfig::Get().bShowAllPoses ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84871"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1131 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740602(ECheckBoxState State)
```

Лямбда AST · строки 1131–1133

```
1130 Захват лямбды — [this]
1132 Вызывает SDebuggerDatabaseView::OnShowAllPosesCheckboxChanged(State)
```

<a id="sym-84872"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1145 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740702
```

Лямбда AST · строки 1145–1147

```
1144 Захват лямбды — [this]
1146 Возвращает UPoseSearchDebuggerConfig::Get().bShowOnlyBestAssetPose ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84873"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1149 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740802(ECheckBoxState State)
```

Лямбда AST · строки 1149–1151

```
1148 Захват лямбды — [this]
1150 Вызывает SDebuggerDatabaseView::OnShowOnlyBestAssetPoseCheckboxChanged(State)
```

<a id="sym-84874"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1163 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740902
```

Лямбда AST · строки 1163–1165

```
1162 Захват лямбды — [this]
1164 Возвращает UPoseSearchDebuggerConfig::Get().bHideInvalidPoses ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84875"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740a02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1167 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740a02(ECheckBoxState State)
```

Лямбда AST · строки 1167–1169

```
1166 Захват лямбды — [this]
1168 Вызывает SDebuggerDatabaseView::OnHideInvalidPosesCheckboxChanged(State)
```

<a id="sym-84876"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740b02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1181 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740b02
```

Лямбда AST · строки 1181–1183

```
1180 Захват лямбды — [this]
1182 Возвращает UPoseSearchDebuggerConfig::Get().bUseRegex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84877"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740c02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.cpp, строка 1185 · function

```
UE::PoseSearch::SDebuggerDatabaseView::Construct::__anonaa7d8e740c02(ECheckBoxState State)
```

Лямбда AST · строки 1185–1187

```
1184 Захват лямбды — [this]
1186 Вызывает SDebuggerDatabaseView::OnUseRegexCheckboxChanged(State)
```

<a id="sym-84878"></a>

## UE::PoseSearch::ResolveDatabaseFromId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 14 · prototype

```
UPoseSearchDatabase * UE::PoseSearch::ResolveDatabaseFromId(uint64 DatabaseId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84833)

<a id="sym-84879"></a>

## UE::PoseSearch::SDebuggerDatabaseView::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 27 · function

```
UE::PoseSearch::SDebuggerDatabaseView::SLATE_BEGIN_ARGS(SDebuggerDatabaseView)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-84880"></a>

## UE::PoseSearch::SDebuggerDatabaseView::SLATE_ARGUMENT

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 28 · prototype

```
UE::PoseSearch::SDebuggerDatabaseView::SLATE_ARGUMENT(TWeakPtr<class SDebuggerView>,Parent)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-84881"></a>

## UE::PoseSearch::SDebuggerDatabaseView::Update

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 33 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::Update(const FTraceMotionMatchingStateMessage & State)
```

[Разбор связанной реализации](symbols-0085.md#sym-84841)

<a id="sym-84882"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetActiveRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 35 · function

```
const TSharedPtr<SListView<TSharedRef<FDebuggerDatabaseRowData>>> & UE::PoseSearch::SDebuggerDatabaseView::GetActiveRow() const
```

Границы Ctags · строки 35–35

```
35 Возвращает ActiveView.ListView
```

<a id="sym-84883"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetContinuingPoseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 36 · function

```
const TSharedPtr<SListView<TSharedRef<FDebuggerDatabaseRowData>>> & UE::PoseSearch::SDebuggerDatabaseView::GetContinuingPoseRow() const
```

Границы Ctags · строки 36–36

```
36 Возвращает ContinuingPoseView.ListView
```

<a id="sym-84884"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetDatabaseRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 37 · function

```
const TSharedPtr<SListView<TSharedRef<FDebuggerDatabaseRowData>>> & UE::PoseSearch::SDebuggerDatabaseView::GetDatabaseRows() const
```

Границы Ctags · строки 37–37

```
37 Возвращает FilteredDatabaseView.ListView
```

<a id="sym-84885"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetPoseIdxDatabaseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 38 · prototype

```
const TSharedRef<FDebuggerDatabaseRowData> & UE::PoseSearch::SDebuggerDatabaseView::GetPoseIdxDatabaseRow(int32 PoseIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-84886"></a>

## UE::PoseSearch::SDebuggerDatabaseView::AddColumn

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 69 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::AddColumn(TSharedRef<DebuggerDatabaseColumns::IColumn> && Column)
```

[Разбор связанной реализации](symbols-0085.md#sym-84843)

Комментарий исходника

```
Adds a column to the existing list
```

<a id="sym-84887"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetColumnMap

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 72 · function

```
const FColumnMap * UE::PoseSearch::SDebuggerDatabaseView::GetColumnMap() const
```

Применяет унарный оператор & к Columns и возвращает результат.

AST · строки 72–72

```
72 Возвращает &Columns
```

<a id="sym-84888"></a>

## UE::PoseSearch::SDebuggerDatabaseView::SortDatabaseRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 75 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::SortDatabaseRows()
```

[Разбор связанной реализации](symbols-0085.md#sym-84861)

Комментарий исходника

```
Sorts the database by the current sort predicate, updating the view order
```

<a id="sym-84889"></a>

## UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 77 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::PopulateViewRows()
```

[Разбор связанной реализации](symbols-0085.md#sym-84863)

<a id="sym-84890"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetColumnSortMode

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 80 · prototype

```
EColumnSortMode::Type UE::PoseSearch::SDebuggerDatabaseView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84844)

Комментарий исходника

```
Acquires sort predicate for the given column
```

<a id="sym-84891"></a>

## UE::PoseSearch::SDebuggerDatabaseView::GetColumnWidth

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 83 · prototype

```
float UE::PoseSearch::SDebuggerDatabaseView::GetColumnWidth(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84845)

Комментарий исходника

```
Gets active column width, used to align active and database view
```

<a id="sym-84892"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnColumnSortModeChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 87 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0085.md#sym-84846)

Комментарий исходника

```
Updates the active sort predicate, setting the sorting order of all other columns to none
(to be dependent on active column
```

<a id="sym-84893"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnColumnWidthChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 90 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnColumnWidthChanged(const float NewWidth,FName ColumnId) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84847)

Комментарий исходника

```
Aligns the active and database views
```

<a id="sym-84894"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnFilterTextChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 93 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0085.md#sym-84848)

Комментарий исходника

```
Called when the text in the filter box is modified to update the filtering
```

<a id="sym-84895"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnShowAllPosesCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 96 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnShowAllPosesCheckboxChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0085.md#sym-84849)

Комментарий исходника

```
Called when the ShowAllPoses Checkbox is Toggled
```

<a id="sym-84896"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnShowOnlyBestAssetPoseCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 99 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnShowOnlyBestAssetPoseCheckboxChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0085.md#sym-84850)

Комментарий исходника

```
Called when the ShowOnlyBestAssetPose Checkbox is Toggled
```

<a id="sym-84897"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnHideInvalidPosesCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 102 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnHideInvalidPosesCheckboxChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0085.md#sym-84851)

Комментарий исходника

```
Called when the HideInvalidPoses Checkbox is Toggled
```

<a id="sym-84898"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnUseRegexCheckboxChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 105 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnUseRegexCheckboxChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0085.md#sym-84852)

Комментарий исходника

```
Called when the UseRegex Checkbox is Toggled
```

<a id="sym-84899"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 107 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,FTable & Table)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 649](symbols-0085.md#sym-84854) · [строка 654](symbols-0085.md#sym-84855) · [строка 659](symbols-0085.md#sym-84856)

<a id="sym-84900"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 108 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0085.md#sym-84854)

<a id="sym-84901"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 109 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0085.md#sym-84855)

<a id="sym-84902"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 110 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewSelectionChanged(TSharedPtr<FDebuggerDatabaseRowData> Row,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0085.md#sym-84856)

<a id="sym-84903"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 112 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnViewMouseButtonClick(const TSharedPtr<FDebuggerDatabaseRowData> Row,FTable & Table)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 675](symbols-0085.md#sym-84858) · [строка 680](symbols-0085.md#sym-84859) · [строка 685](symbols-0085.md#sym-84860)

<a id="sym-84904"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 113 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnActiveViewMouseButtonClick(const TSharedRef<FDebuggerDatabaseRowData> Row)
```

[Разбор связанной реализации](symbols-0085.md#sym-84858)

<a id="sym-84905"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 114 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnContinuingPoseViewMouseButtonClick(const TSharedRef<FDebuggerDatabaseRowData> Row)
```

[Разбор связанной реализации](symbols-0085.md#sym-84859)

<a id="sym-84906"></a>

## UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewMouseButtonClick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 115 · prototype

```
void UE::PoseSearch::SDebuggerDatabaseView::OnFilteredDatabaseViewMouseButtonClick(const TSharedRef<FDebuggerDatabaseRowData> Row)
```

[Разбор связанной реализации](symbols-0085.md#sym-84860)

<a id="sym-84907"></a>

## UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateDatabaseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 118 · prototype

```
TSharedRef<ITableRow> UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateDatabaseRow(TSharedRef<FDebuggerDatabaseRowData> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84866)

Комментарий исходника

```
Generates a database row widget for the given data
```

<a id="sym-84908"></a>

## UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateActiveRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 121 · prototype

```
TSharedRef<ITableRow> UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateActiveRow(TSharedRef<FDebuggerDatabaseRowData> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84867)

Комментарий исходника

```
Generates the active row widget for the given data
```

<a id="sym-84909"></a>

## UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateContinuingPoseRow

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerDatabaseView.h, строка 124 · prototype

```
TSharedRef<ITableRow> UE::PoseSearch::SDebuggerDatabaseView::HandleGenerateContinuingPoseRow(TSharedRef<FDebuggerDatabaseRowData> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84868)

Комментарий исходника

```
Generates the continuing pose row widget for the given data
```

<a id="sym-84910"></a>

## UPoseSearchDebuggerConfig::UPoseSearchDebuggerConfig

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerSettings.cpp, строка 8 · function

```
UPoseSearchDebuggerConfig::UPoseSearchDebuggerConfig()
```

AST · строки 8–18

```
11 Вызывает FCoreDelegates::OnPreExit.AddLambda([]() { if (UPoseSearchDebuggerConfig* Config = GetMutableDefault<UPoseSearchDebuggerConfig>()) { Config->SaveConfig(); } })
```

<a id="sym-84911"></a>

## UPoseSearchDebuggerConfig::UPoseSearchDebuggerConfig::__anon5b0998750102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerSettings.cpp, строка 12 · function

```
UPoseSearchDebuggerConfig::UPoseSearchDebuggerConfig::__anon5b0998750102()
```

Лямбда AST · строки 12–17

```
11 Захват лямбды — []
13 Если (UPoseSearchDebuggerConfig* Config = GetMutableDefault<UPoseSearchDebuggerConfig>())
15   Вызывает Config->SaveConfig()
```

<a id="sym-84912"></a>

## UPoseSearchDebuggerConfig::Get

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerSettings.cpp, строка 20 · function

```
UPoseSearchDebuggerConfig & UPoseSearchDebuggerConfig::Get()
```

Границы Ctags с фрагментами · строки 20–26

```
22 Объявляет — UPoseSearchDebuggerConfig* MutableCDO = GetMutableDefault<UPoseSearchDebuggerConfig>();
23 Операция — check(MutableCDO != nullptr) return *MutableCDO
```

<a id="sym-84913"></a>

## UPoseSearchDebuggerConfig::UPoseSearchDebuggerConfig

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerSettings.h, строка 18 · prototype

```
UPoseSearchDebuggerConfig::UPoseSearchDebuggerConfig()
```

[Разбор связанной реализации](symbols-0085.md#sym-84910)

<a id="sym-84914"></a>

## UPoseSearchDebuggerConfig::Get

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerSettings.h, строка 20 · prototype

```
UPoseSearchDebuggerConfig & UPoseSearchDebuggerConfig::Get()
```

[Разбор связанной реализации](symbols-0085.md#sym-84912)

<a id="sym-84915"></a>

## UE::PoseSearch::FDebuggerTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerTrackCreator.cpp, строка 18 · function

```
FName UE::PoseSearch::FDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 18–21

```
20 Возвращает UObject::StaticClass()->GetFName()
```

<a id="sym-84916"></a>

## UE::PoseSearch::FDebuggerTrackCreator::GetTrackTypesInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerTrackCreator.cpp, строка 23 · function

```
void UE::PoseSearch::FDebuggerTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 23–26

```
25 Вызывает Types.Add({ GetNameInternal(), LOCTEXT("Pose Search", "Pose Search") })
```

<a id="sym-84917"></a>

## UE::PoseSearch::FDebuggerTrackCreator::CreateTrackInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerTrackCreator.cpp, строка 28 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::PoseSearch::FDebuggerTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 28–31

```
30 Возвращает MakeShared<UE::PoseSearch::FDebuggerTrack>(InObjectId.GetMainId())
```

<a id="sym-84918"></a>

## UE::PoseSearch::FDebuggerTrackCreator::HasDebugInfoInternal

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerTrackCreator.cpp, строка 33 · function

```
bool UE::PoseSearch::FDebuggerTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 33–53

```
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PoseSearchDebugger::HasDebugInfoInternal)
37 Объявляет — const TraceServices::IAnalysisSession* Session = IRewindDebugger::Instance()->GetAnalysisSession();
38 Объявляет — const FTraceProvider* PoseSearchProvider = Session->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName);
39 Если (!PoseSearchProvider)
41   Возвращает false
44 Объявляет — bool bHasData = false;
46 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*PoseSearchProvider);
47 Вызывает PoseSearchProvider->EnumerateMotionMatchingStateTimelines(InObjectId.GetMainId(), [&bHasData](const FTraceProvider::FMotionMatchingStateTimeline& InTimeline) { bHasData = true; })
52 Возвращает bHasData
```

<a id="sym-84919"></a>

## UE::PoseSearch::FDebuggerTrackCreator::HasDebugInfoInternal::__anon1ebc59c90102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerTrackCreator.cpp, строка 48 · function

```
UE::PoseSearch::FDebuggerTrackCreator::HasDebugInfoInternal::__anon1ebc59c90102(const FTraceProvider::FMotionMatchingStateTimeline& InTimeline)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&bHasData]
49 Записывает в bHasData значение true
```

<a id="sym-84920"></a>

## UE::PoseSearch::GenerateSearchName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 35 · function

```
void UE::PoseSearch::GenerateSearchName(const FTraceMotionMatchingStateMessage & MotionMatchingState,const IGameplayProvider * GameplayProvider,FStringBuilder256 & StringBuilder)
```

AST · строки 35–91

```
37 Если (GameplayProvider)
39   Объявляет — bool bAddDatabasesSeparator = false;
40   Перебор — for (const FTraceMotionMatchingStateDatabaseEntry& DbEntry : MotionMatchingState.DatabaseEntries)
42     Если (bAddDatabasesSeparator)
44       Вызывает StringBuilder.Append(" - ")
47     Объявляет — const FObjectInfo& DatabaseObjectInfo = GameplayProvider->GetObjectInfo(DbEntry.DatabaseId);
48     Вызывает StringBuilder.Append(DatabaseObjectInfo.Name)
49     Записывает в bAddDatabasesSeparator значение true
52   Если (MotionMatchingState.Roles.Num() > 1)
54     Если (MotionMatchingState.Roles.Num() != MotionMatchingState.SkeletalMeshComponentIds.Num())
56       Вызывает StringBuilder.Append("Error!")
58     Иначе
60       Вызывает StringBuilder.Append(" [")
62       Объявляет — bool bAddRolesSeparator = false;
64       Цикл — for (int32 RoleIndex = 0; RoleIndex < MotionMatchingState.Roles.Num(); ++RoleIndex)
66         Если (bAddRolesSeparator)
68           Вызывает StringBuilder.Append(" - ")
71         Вызывает StringBuilder.Append(MotionMatchingState.Roles[RoleIndex].ToString())
73         Вызывает StringBuilder.Append(": ")
75         Объявляет — const FObjectInfo& SkeletalMeshComponentObjectInfo = GameplayProvider->GetObjectInfo(MotionMatchingState.SkeletalMeshComponentIds[RoleIndex]);
76         Объявляет — const FObjectInfo& SkeletalMeshComponentOuterObjectInfo = GameplayProvider->GetObjectInfo(SkeletalMeshComponentObjectInfo.GetOuterId());
78         Вызывает StringBuilder.Append(SkeletalMeshComponentOuterObjectInfo.Name)
80         Записывает в bAddRolesSeparator значение true
83       Вызывает StringBuilder.Append("]")
87 Иначе
89   Вызывает StringBuilder.Append("Error!")
```

<a id="sym-84921"></a>

## UE::PoseSearch::GenerateSearchName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 93 · function

```
FText UE::PoseSearch::GenerateSearchName(const FTraceMotionMatchingStateMessage & MotionMatchingState,const IGameplayProvider * GameplayProvider)
```

AST · строки 93–98

```
95 Объявляет — FStringBuilder256 StringBuilder;
96 Вызывает GenerateSearchName(MotionMatchingState, GameplayProvider, StringBuilder)
97 Возвращает FText::FromString(StringBuilder.ToString())
```

<a id="sym-84922"></a>

## UE::PoseSearch::GenerateSearchNameWithBestScore

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 100 · function

```
FText UE::PoseSearch::GenerateSearchNameWithBestScore(const FTraceMotionMatchingStateMessage & MotionMatchingState,const IGameplayProvider * GameplayProvider)
```

AST · строки 100–126

```
102 Объявляет — FStringBuilder256 StringBuilder;
103 Вызывает GenerateSearchName(MotionMatchingState, GameplayProvider, StringBuilder)
105 Объявляет — float BestCost = UE_MAX_FLT;
106 Перебор — for (const FTraceMotionMatchingStateDatabaseEntry& DbEntry : MotionMatchingState.DatabaseEntries)
108   Перебор — for (const FTraceMotionMatchingStatePoseEntry& PoseEntry : DbEntry.PoseEntries)
110     Если (EnumHasAnyFlags(PoseEntry.PoseCandidateFlags, EPoseCandidateFlags::AnyValidMask))
112       Записывает в BestCost значение FMath::Min(PoseEntry.Cost, BestCost)
117 Если (FMath::IsNearlyEqual(BestCost, UE_MAX_FLT))
119   Вызывает StringBuilder.Appendf(TEXT(" [Invalid]"), BestCost)
121 Иначе
123   Вызывает StringBuilder.Appendf(TEXT(" [%.3f]"), BestCost)
125 Возвращает FText::FromString(StringBuilder.ToString())
```

<a id="sym-84923"></a>

## UE::PoseSearch::SDebuggerMessageBox::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 130 · function

```
UE::PoseSearch::SDebuggerMessageBox::SLATE_BEGIN_ARGS(SDebuggerMessageBox)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-84924"></a>

## UE::PoseSearch::SDebuggerMessageBox::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 131 · function

```
UE::PoseSearch::SDebuggerMessageBox::SLATE_END_ARGS()
```

Границы Ctags · строки 131–147

```
135 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Message)) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ] ]
```

<a id="sym-84925"></a>

## UE::PoseSearch::SDebuggerDetailsView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 150 · function

```
void UE::PoseSearch::SDebuggerDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 150–173

```
152 Записывает в ParentDebuggerViewPtr значение InArgs._Parent
155 Записывает в Reflection значение NewObject<UPoseSearchDebuggerReflection>()
156 Вызывает Reflection->AddToRoot()
157 Вызывает check(IsValid(Reflection))
161 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
162 Объявляет — FDetailsViewArgs DetailsViewArgs;
163 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
164 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
166 Записывает в Details значение PropPlugin.CreateDetailView(DetailsViewArgs)
167 Вызывает Details->SetObject(Reflection)
169 Операция — ChildSlot [ Details.ToSharedRef() ]
```

<a id="sym-84926"></a>

## UE::PoseSearch::SDebuggerDetailsView::Update

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 175 · function

```
void UE::PoseSearch::SDebuggerDetailsView::Update(const FTraceMotionMatchingStateMessage & State) const
```

Передаёт управление UpdateReflection с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UpdateReflection(State)
```

<a id="sym-84927"></a>

## UE::PoseSearch::SDebuggerDetailsView::~SDebuggerDetailsView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 180 · function

```
UE::PoseSearch::SDebuggerDetailsView::~SDebuggerDetailsView()
```

AST · строки 180–187

```
183 Если (UObjectInitialized())
185   Вызывает Reflection->RemoveFromRoot()
```

<a id="sym-84928"></a>

## UE::PoseSearch::SDebuggerDetailsView::UpdateReflection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 189 · function

```
void UE::PoseSearch::SDebuggerDetailsView::UpdateReflection(const FTraceMotionMatchingStateMessage & State) const
```

AST · строки 189–204

```
191 Вызывает check(Reflection)
193 Записывает в Reflection->InterruptMode значение State.InterruptMode
194 Записывает в Reflection->ElapsedPoseSearchTime значение State.ElapsedPoseSearchTime
195 Записывает в Reflection->AssetPlayerTime значение State.AssetPlayerTime
196 Записывает в Reflection->LastDeltaTime значение State.DeltaTime
197 Записывает в Reflection->SimLinearVelocity значение State.SimLinearVelocity
198 Записывает в Reflection->SimAngularVelocity значение State.SimAngularVelocity
199 Записывает в Reflection->AnimLinearVelocity значение State.AnimLinearVelocity
200 Записывает в Reflection->AnimAngularVelocity значение State.AnimAngularVelocity
201 Записывает в Reflection->Playrate значение State.Playrate
202 Записывает в Reflection->AnimLinearVelocityNoTimescale значение State.AnimLinearVelocityNoTimescale
203 Записывает в Reflection->AnimAngularVelocityNoTimescale значение State.AnimAngularVelocityNoTimescale
```

<a id="sym-84929"></a>

## UE::PoseSearch::SDebuggerView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 206 · function

```
void UE::PoseSearch::SDebuggerView::Construct(const FArguments & InArgs,uint64 InAnimInstanceId,int32 InWantedSearchId)
```

AST с фрагментами · строки 206–264

```
208 Записывает в ViewModel значение InArgs._ViewModel
209 Записывает в OnViewClosed значение InArgs._OnViewClosed
212 Вызывает check(ViewModel.IsBound())
213 Вызывает check(OnViewClosed.IsBound())
215 Записывает в AnimInstanceId значение InAnimInstanceId
216 Записывает в WantedSearchId значение InWantedSearchId
217 Записывает в SelectedSearchId значение InWantedSearchId
219 Операция — ChildSlot [ SAssignNew(DebuggerView, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(Switcher, SWidgetSwitcher) .WidgetIndex(this, &SDebuggerView::SelectView) // [0] Selection view before node selection is made + SWidgetSwitcher::Slot() .Padding(40.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(SelectionView, SVerticalBox) ] // [1] Node selected; node debugger view + SWidgetSwitcher::Slot() [ GenerateNodeDebuggerView() ] // [2] Occluding message box when stopped (no recording) + SWidgetSwitcher::Slot() [ SNew(SDebuggerMessageBox, "Record gameplay to begin debugging") ] // [3] Occluding message box when recording + SWidgetSwitcher::Slot() [ SNew(SDebuggerMessageBox, "Recording...") ] // [4] Occluding message box when there is no data for the selected MM node + SWidgetSwitcher::Slot() [ GenerateNoDataMessageView() ] ] ]
```

<a id="sym-84930"></a>

## UE::PoseSearch::SDebuggerView::SetTimeMarker

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 266 · function

```
void UE::PoseSearch::SDebuggerView::SetTimeMarker(double InTimeMarker)
```

AST · строки 266–274

```
268 Если (FDebugger::IsPIESimulating())
270   Завершает вызов без значения
273 Записывает в TimeMarker значение InTimeMarker
```

<a id="sym-84931"></a>

## UE::PoseSearch::SDebuggerView::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 276 · function

```
void UE::PoseSearch::SDebuggerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 276–478

```
278 Если (FDebugger::IsPIESimulating())
280   Завершает вызов без значения
283 Объявляет — const UWorld* DebuggerWorld = FDebugger::GetWorld();
284 Вызывает check(DebuggerWorld)
286 Объявляет — const bool bSameTime = FMath::Abs(TimeMarker - PreviousTimeMarker) < DOUBLE_SMALL_NUMBER;
287 Записывает в PreviousTimeMarker значение TimeMarker
289 Объявляет — TSharedPtr<FDebuggerViewModel> Model = ViewModel.Get();
290 Вызывает check(Model.IsValid())
293 Если (CurrentConsecutiveFrames < ConsecutiveFramesUpdateThreshold)
296   Если (bSameTime)
298     Операция — ++CurrentConsecutiveFrames
301 Иначе
304   Если (!bSameTime)
306     Записывает в CurrentConsecutiveFrames значение 0
307     Записывает в bUpdated значение false
310   Иначе
310     Если (!bUpdated)
312       Вызывает Model->OnUpdate()
313       Если (UpdateNodeSelection())
315         Вызывает Model->OnUpdateSearchSelection(SelectedSearchId)
316         Вызывает UpdateViews()
318       Записывает в bUpdated значение true
323 Если (const FTraceMotionMatchingStateMessage* State = Model->GetMotionMatchingState())
325   Объявляет — FRoleToIndex RoleToIndex;
326   Объявляет — TArray<FChooserEvaluationContext, TInlineAllocator<PreallocatedRolesNum>> AnimContextsData;
327   Объявляет — TArray<FChooserEvaluationContext*, TInlineAllocator<PreallocatedRolesNum>> AnimContexts;
328   Объявляет — TArray<const IPoseHistory*, TInlineAllocator<PreallocatedRolesNum>> PoseHistories;
329   Объявляет — UWorld* World = nullptr;
331   Объявляет — const int32 NumRoles = State->Roles.Num();
333   Вызывает RoleToIndex.Reserve(NumRoles)
334   Вызывает AnimContextsData.SetNum(NumRoles)
335   Вызывает AnimContexts.SetNum(NumRoles)
336   Вызывает PoseHistories.SetNum(NumRoles)
338   Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
340     Объявляет — const uint64 ActorSkeletalMeshComponentId = State->SkeletalMeshComponentIds[RoleIndex];
341     Если (const TWeakObjectPtr<AActor>* ActorPtr = Model->GetDebugDrawActors().Find(ActorSkeletalMeshComponentId))
343       Если (ActorPtr->IsValid())
345         Объявляет — const FRole& Role = State->Roles[RoleIndex];
347         Перебор — for (UActorComponent* ActorComponent : (*ActorPtr)->GetInstanceComponents())
349           Если (UPoseSearchMeshComponent* PoseSearchMeshComponent = Cast<UPoseSearchMeshComponent>(ActorComponent))
351             Записывает в World значение PoseSearchMeshComponent->GetWorld()
352             Записывает в RoleToIndex.Add(Role) значение RoleIndex
353             Вызывает AnimContextsData[RoleIndex].AddObjectParam(PoseSearchMeshComponent)
354             Записывает в AnimContexts[RoleIndex] значение &AnimContextsData[RoleIndex]
355             Записывает в PoseHistories[RoleIndex] значение &State->PoseHistories[RoleIndex]
356             Выходит из ближайшего цикла или switch — break;
364   Если (RoleToIndex.Num() != NumRoles)
366     Завершает вызов без значения
370   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
371     Объявляет — const bool bDrawTrajectory = Model->GetDrawTrajectory();
372     Объявляет — const bool bDrawHistory = Model->GetDrawHistory();
374     Если (bDrawTrajectory || bDrawHistory)
376       Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
378         Объявляет — const FTransformTrajectory& Trajectory = State->PoseHistories[RoleIndex].Trajectory;
380         Если (bDrawTrajectory)
382           Вызывает UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(Trajectory, World)
385         Если (bDrawHistory)
387           Вызывает State->PoseHistories[RoleIndex].DebugDraw(World, FColor::Red)
393   Объявляет — FAsyncPoseSearchDatabasesManagementCache DatabasesManagementCache;
396   Объявляет — int32 NumOfRemainingRowsToDraw = 250;
397   Объявляет — TSet<const UPoseSearchDatabase*, DefaultKeyFuncs<const UPoseSearchDatabase*>, TInlineSetAllocator<8>> SelectedRowsDatabases;
398   Объявляет — TMap<const UPoseSearchDatabase*, FDebugDrawParams, TInlineSetAllocator<8>> CachedDebugDrawParams;
400   Объявляет — auto DrawFeatureVectors = [&DatabasesManagementCache, &SelectedRowsDatabases, &CachedDebugDrawParams, &AnimContexts, &PoseHistories, &RoleToIndex, &NumOfRemainingRowsToDraw](TArray<TSharedRef<FDebuggerDatabaseRowData>> Rows) { for (const TSharedRef<FDebuggerDatabaseRowData>& Row : Rows) { if (NumOfRemainingRowsToDraw == 0) { break; } const UPoseSearchDatabase* RowDatabase = Row->SharedData->SourceDatabase.Get(); if (EAsyncBuildIndexResult::Success == DatabasesManagementCache(RowDatabase)) { SelectedRowsDatabases.Add(RowDatabase); FDebugDrawParams* DrawParams = CachedDebugDrawParams.Find(RowDatabase); if (!DrawParams) { DrawParams = &CachedDebugDrawParams.Add(RowDatabase); DrawParams->Init(AnimContexts, PoseHistories, RoleToIndex, RowDatabase, FDebugDrawParams::EDrawContext::DrawCandidate); } DrawParams->DrawFeatureVector(Row->PoseIdx); --NumOfRemainingRowsToDraw; } } };
427   Вызывает DrawFeatureVectors(DatabaseView->GetActiveRow()->GetSelectedItems())
428   Вызывает DrawFeatureVectors(DatabaseView->GetContinuingPoseRow()->GetSelectedItems())
429   Вызывает DrawFeatureVectors(DatabaseView->GetDatabaseRows()->GetSelectedItems())
432   Если (Model->GetDrawQuery())
435     Вызывает CachedDebugDrawParams.Reset()
437     Перебор — for (const FTraceMotionMatchingStateDatabaseEntry& DbEntry : State->DatabaseEntries)
439       Объявляет — const UPoseSearchDatabase* Database = ResolveDatabaseFromId(DbEntry.DatabaseId);
440       Если (Database && (SelectedRowsDatabases.IsEmpty() || SelectedRowsDatabases.Contains(Database)) && EAsyncBuildIndexResult::Success == DatabasesManagementCache(Database) && DbEntry.QueryVector.Num() == Database->Schema->SchemaCardinality)
445         Объявляет — FDebugDrawParams* DrawParams = CachedDebugDrawParams.Find(Database);
446         Если (!DrawParams)
448           Записывает в DrawParams значение &CachedDebugDrawParams.Add(Database)
449           Вызывает DrawParams->Init(AnimContexts, PoseHistories, RoleToIndex, Database, FDebugDrawParams::EDrawContext::DrawQuery)
452         Вызывает DrawParams->DrawFeatureVector(DbEntry.QueryVector)
459 Объявляет — const bool bDrawQuery = Model->GetDrawQuery();
460 Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
462   Объявляет — TArray<UObject*> EditedAssets = AssetEditorSS->GetAllEditedAssets();
463   Перебор — for (UObject* EditedAsset : EditedAssets)
465     Если (Cast<UPoseSearchDatabase>(EditedAsset))
467       Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(EditedAsset, false))
469         Если (Editor->GetEditorName() == FName("PoseSearchDatabaseEditor"))
471           Объявляет — FDatabaseEditor* DatabaseEditor = static_cast<FDatabaseEditor*>(Editor);
472           Вызывает DatabaseEditor->SetDrawQueryVector(bDrawQuery)
```

<a id="sym-84932"></a>

## UE::PoseSearch::SDebuggerView::Tick::__anonaeb09abf0102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 401 · function

```
UE::PoseSearch::SDebuggerView::Tick::__anonaeb09abf0102(TArray<TSharedRef<FDebuggerDatabaseRowData>> Rows)
```

Лямбда AST · строки 401–424

```
400 Захват лямбды — [&DatabasesManagementCache, &SelectedRowsDatabases, &CachedDebugDrawParams, &AnimContexts, &PoseHistories, &RoleToIndex, &NumOfRemainingRowsToDraw]
402 Перебор — for (const TSharedRef<FDebuggerDatabaseRowData>& Row : Rows)
404   Если (NumOfRemainingRowsToDraw == 0)
406     Выходит из ближайшего цикла или switch — break;
409   Объявляет — const UPoseSearchDatabase* RowDatabase = Row->SharedData->SourceDatabase.Get();
410   Если (EAsyncBuildIndexResult::Success == DatabasesManagementCache(RowDatabase))
412     Вызывает SelectedRowsDatabases.Add(RowDatabase)
413     Объявляет — FDebugDrawParams* DrawParams = CachedDebugDrawParams.Find(RowDatabase);
414     Если (!DrawParams)
416       Записывает в DrawParams значение &CachedDebugDrawParams.Add(RowDatabase)
417       Вызывает DrawParams->Init(AnimContexts, PoseHistories, RoleToIndex, RowDatabase, FDebugDrawParams::EDrawContext::DrawCandidate)
420     Вызывает DrawParams->DrawFeatureVector(Row->PoseIdx)
421     Операция — --NumOfRemainingRowsToDraw
```

<a id="sym-84933"></a>

## UE::PoseSearch::SDebuggerView::UpdateNodeSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 480 · function

```
bool UE::PoseSearch::SDebuggerView::UpdateNodeSelection()
```

AST · строки 480–564

```
482 Объявляет — TSharedPtr<FDebuggerViewModel> Model = ViewModel.Get();
483 Вызывает check(Model.IsValid())
485 Объявляет — const TArray<FTraceMotionMatchingStateMessage>& MotionMatchingStates = Model->GetMotionMatchingStates();
488 Если (SelectedSearchId != InvalidSearchId)
490   Если (!MotionMatchingStates.IsEmpty())
493     Перебор — for (const FTraceMotionMatchingStateMessage& MotionMatchingState : MotionMatchingStates)
495       Если (MotionMatchingState.GetSearchId() == SelectedSearchId)
497         Возвращает true
501     Если (WantedSearchId == InvalidSearchId)
505       Записывает в SelectedSearchId значение MotionMatchingStates[0].GetSearchId()
509   Возвращает true
513 Если (MotionMatchingStates.Num() == 1)
515   Записывает в SelectedSearchId значение MotionMatchingStates[0].GetSearchId()
516   Возвращает true
520 Вызывает SelectionView->ClearChildren()
522 Если (!MotionMatchingStates.IsEmpty())
524   Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
525   Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
526   Вызывает check(AnalysisSession)
529   Операция — struct FCachedSearchEntry { FText DisplayText; int32 SearchId; }
535   Объявляет — TArray<FCachedSearchEntry> CachedEntries;
537   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
538   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
539   Перебор — for (const FTraceMotionMatchingStateMessage& MotionMatchingState : MotionMatchingStates)
541     Вызывает CachedEntries.Add({ GenerateSearchNameWithBestScore(MotionMatchingState, GameplayProvider), MotionMatchingState.GetSearchId() })
546   Перебор — for (const FCachedSearchEntry& Entry : CachedEntries)
548     Вызывает Model->OnUpdateSearchSelection(Entry.SearchId)
549     Операция — SelectionView->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(10.0f) [ SNew(SButton) .Text(Entry.DisplayText) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(10.0f) .OnClicked(this, &SDebuggerView::OnUpdateSearchSelection, Entry.SearchId) ]
563 Возвращает false
```

<a id="sym-84934"></a>

## UE::PoseSearch::SDebuggerView::UpdateViews

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 566 · function

```
void UE::PoseSearch::SDebuggerView::UpdateViews() const
```

AST · строки 566–573

```
568 Если (const FTraceMotionMatchingStateMessage* State = ViewModel.Get()->GetMotionMatchingState())
570   Вызывает DatabaseView->Update(*State)
571   Вызывает DetailsView->Update(*State)
```

<a id="sym-84935"></a>

## UE::PoseSearch::SDebuggerView::GetSelectedDatabaseRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 575 · function

```
TArray<TSharedRef<FDebuggerDatabaseRowData>> UE::PoseSearch::SDebuggerView::GetSelectedDatabaseRows() const
```

AST · строки 575–578

```
577 Возвращает DatabaseView->GetDatabaseRows()->GetSelectedItems()
```

<a id="sym-84936"></a>

## UE::PoseSearch::SDebuggerView::SelectView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 580 · function

```
int32 UE::PoseSearch::SDebuggerView::SelectView() const
```

AST · строки 580–614

```
583 Если (FDebugger::IsPIESimulating() && FDebugger::IsRecording())
585   Возвращает RecordingMsg
589 Если (FDebugger::GetRecordingDuration() < DOUBLE_SMALL_NUMBER)
591   Возвращает StoppedMsg
594 Объявляет — const TSharedPtr<FDebuggerViewModel> Model = ViewModel.Get();
595 Вызывает check(Model.IsValid())
597 Объявляет — const bool bNoActiveNodes = Model->GetNodesNum() == 0;
598 Объявляет — const bool bNodeSelectedWithoutData = SelectedSearchId != InvalidSearchId && Model->GetMotionMatchingState() == nullptr;
601 Если (bNoActiveNodes || bNodeSelectedWithoutData)
603   Возвращает NoDataMsg
607 Если (SelectedSearchId == InvalidSearchId)
609   Возвращает Selection
613 Возвращает Debugger
```

<a id="sym-84937"></a>

## UE::PoseSearch::SDebuggerView::OnPoseSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 616 · function

```
void UE::PoseSearch::SDebuggerView::OnPoseSelectionChanged(const UPoseSearchDatabase * Database,int32 DbPoseIdx,float Time)
```

AST · строки 616–625

```
618 Объявляет — const TSharedPtr<FDebuggerViewModel> Model = ViewModel.Get();
619 Вызывает check(Model.IsValid())
621 Если (const FTraceMotionMatchingStateMessage* State = Model->GetMotionMatchingState())
623   Вызывает DetailsView->Update(*State)
```

<a id="sym-84938"></a>

## UE::PoseSearch::SDebuggerView::OnUpdateSearchSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 627 · function

```
FReply UE::PoseSearch::SDebuggerView::OnUpdateSearchSelection(int32 InSelectedSearchId)
```

AST · строки 627–633

```
630 Записывает в SelectedSearchId значение InSelectedSearchId
631 Записывает в bUpdated значение false
632 Возвращает FReply::Handled()
```

<a id="sym-84939"></a>

## UE::PoseSearch::SDebuggerView::GenerateNoDataMessageView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 635 · function

```
TSharedRef<SWidget> UE::PoseSearch::SDebuggerView::GenerateNoDataMessageView()
```

AST · строки 635–660

```
637 Объявляет — TSharedRef<SWidget> ReturnButtonView = GenerateReturnButtonView();
638 Вызывает ReturnButtonView->SetVisibility(TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { // Hide the return button for the no data message if we have no nodes at all return ViewModel.Get()->GetNodesNum() > 0 ? EVisibility::Visible : EVisibility::Hidden; }))
644 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SDebuggerMessageBox, "No recorded data available for the selected frame") ] + SVerticalBox::Slot() .AutoHeight() .Padding(20.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ReturnButtonView ]
```

<a id="sym-84940"></a>

## UE::PoseSearch::SDebuggerView::GenerateNoDataMessageView::__anonaeb09abf0202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 639 · function

```
EVisibility UE::PoseSearch::SDebuggerView::GenerateNoDataMessageView::__anonaeb09abf0202()
```

Лямбда AST · строки 639–642

```
638 Захват лямбды — [this]
641 Возвращает ViewModel.Get()->GetNodesNum() > 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-84941"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 662 · function

```
TSharedRef<SHorizontalBox> UE::PoseSearch::SDebuggerView::GenerateReturnButtonView()
```

AST · строки 662–809

```
664 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10, 5, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Visibility_Lambda([this] { return ViewModel.Get()->GetNodesNum() > 1 ? EVisibility::Visible : EVisibility::Hidden; }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding( FMargin(1, 0) ) .OnClicked(this, &SDebuggerView::OnUpdateSearchSelection, InvalidSearchId) // Contents of button, icon then text [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowLeft")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ReturnToSearchSelectionLabel", "Return to Search Selection")) .Justification(ETextJustify::Center) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(64, 5, 0, 0) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 5, 0, 0) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return ViewModel.Get()->GetDrawQuery() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { ViewModel.Get()->SetDrawQuery(State == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerDrawQuery", "Draw Query")) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(64, 5, 0, 0) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 5, 0, 0) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return ViewModel.Get()->GetDrawTrajectory() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { ViewModel.Get()->SetDrawTrajectory(State == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerDrawTrajectory", "Draw Trajectory")) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(64, 5, 0, 0) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 5, 0, 0) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return ViewModel.Get()->GetDrawHistory() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { ViewModel.Get()->SetDrawHistory(State == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerDrawHistory", "Draw History")) .ToolTipText(LOCTEXT("PoseSearchDebuggerDrawHistory_ToolTip", "Draws recorded bones paths in red. Additionally draws the previous frame directions of the root bone in White, the trajectory in Black, and the mesh at the time of the search in Turquoise")) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(64, 5, 0, 0) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 5, 0, 0) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return ViewModel.Get()->IsVerbose() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { ViewModel.Get()->SetVerbose(State == ECheckBoxState::Checked); UpdateViews(); }) [ SNew(STextBlock) .Text(LOCTEXT("PoseSearchDebuggerShowVerbose", "Channels Breakdown")) ] ] ]
```

<a id="sym-84942"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 672 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0302
```

Лямбда AST · строки 672–672

```
672 Захват лямбды — [this]
672 Возвращает ViewModel.Get()->GetNodesNum() > 1 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-84943"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 713 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0402
```

Лямбда AST · строки 713–715

```
712 Захват лямбды — [this]
714 Возвращает ViewModel.Get()->GetDrawQuery() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84944"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 717 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0502(ECheckBoxState State)
```

Лямбда AST · строки 717–719

```
716 Захват лямбды — [this]
718 Вызывает ViewModel.Get()->SetDrawQuery(State == ECheckBoxState::Checked)
```

<a id="sym-84945"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 740 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0602
```

Лямбда AST · строки 740–742

```
739 Захват лямбды — [this]
741 Возвращает ViewModel.Get()->GetDrawTrajectory() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84946"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 744 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0702(ECheckBoxState State)
```

Лямбда AST · строки 744–746

```
743 Захват лямбды — [this]
745 Вызывает ViewModel.Get()->SetDrawTrajectory(State == ECheckBoxState::Checked)
```

<a id="sym-84947"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 767 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0802
```

Лямбда AST · строки 767–769

```
766 Захват лямбды — [this]
768 Возвращает ViewModel.Get()->GetDrawHistory() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84948"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 771 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0902(ECheckBoxState State)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [this]
772 Вызывает ViewModel.Get()->SetDrawHistory(State == ECheckBoxState::Checked)
```

<a id="sym-84949"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0a02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 795 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0a02
```

Лямбда AST · строки 795–797

```
794 Захват лямбды — [this]
796 Возвращает ViewModel.Get()->IsVerbose() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-84950"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0b02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 799 · function

```
UE::PoseSearch::SDebuggerView::GenerateReturnButtonView::__anonaeb09abf0b02(ECheckBoxState State)
```

Лямбда AST · строки 799–802

```
798 Захват лямбды — [this]
800 Вызывает ViewModel.Get()->SetVerbose(State == ECheckBoxState::Checked)
801 Вызывает UpdateViews()
```

<a id="sym-84951"></a>

## UE::PoseSearch::SDebuggerView::GenerateNodeDebuggerView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 811 · function

```
TSharedRef<SWidget> UE::PoseSearch::SDebuggerView::GenerateNodeDebuggerView()
```

AST · строки 811–845

```
813 Возвращает SNew(SSplitter) .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::Fill) // Database view + SSplitter::Slot() .Value(0.8f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GenerateReturnButtonView() ] + SVerticalBox::Slot() [ SAssignNew(DatabaseView, SDebuggerDatabaseView) .Parent(SharedThis(this)) .OnPoseSelectionChanged(this, &SDebuggerView::OnPoseSelectionChanged) ] ] // Details panel view + SSplitter::Slot() .Value(0.2f) [ SAssignNew(DetailsView, SDebuggerDetailsView) .Parent(SharedThis(this)) ]
```

<a id="sym-84952"></a>

## UE::PoseSearch::SDebuggerView::GetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 847 · function

```
FName UE::PoseSearch::SDebuggerView::GetName() const
```

AST · строки 847–851

```
849 Объявляет — static const FName DebuggerName("PoseSearchDebugger");
850 Возвращает DebuggerName
```

<a id="sym-84953"></a>

## UE::PoseSearch::SDebuggerView::GetObjectId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 853 · function

```
uint64 UE::PoseSearch::SDebuggerView::GetObjectId() const
```

AST · строки 853–856

```
855 Возвращает AnimInstanceId
```

<a id="sym-84954"></a>

## UE::PoseSearch::SDebuggerView::~SDebuggerView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.cpp, строка 858 · function

```
UE::PoseSearch::SDebuggerView::~SDebuggerView()
```

Передаёт управление OnViewClosed.Execute с аргументами AnimInstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 858–861

```
860 Вызывает OnViewClosed.Execute(AnimInstanceId)
```

<a id="sym-84955"></a>

## UE::PoseSearch::SDebuggerDetailsView::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 30 · function

```
UE::PoseSearch::SDebuggerDetailsView::SLATE_BEGIN_ARGS(SDebuggerDetailsView)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-84956"></a>

## UE::PoseSearch::SDebuggerDetailsView::SLATE_ARGUMENT

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 31 · prototype

```
UE::PoseSearch::SDebuggerDetailsView::SLATE_ARGUMENT(TWeakPtr<class SDebuggerView>,Parent)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-84957"></a>

## UE::PoseSearch::SDebuggerDetailsView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 37 · prototype

```
void UE::PoseSearch::SDebuggerDetailsView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0085.md#sym-84925)

<a id="sym-84958"></a>

## UE::PoseSearch::SDebuggerDetailsView::Update

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 38 · prototype

```
void UE::PoseSearch::SDebuggerDetailsView::Update(const FTraceMotionMatchingStateMessage & State) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84926)

<a id="sym-84959"></a>

## UE::PoseSearch::SDebuggerDetailsView::GetReflection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 41 · function

```
const TObjectPtr<UPoseSearchDebuggerReflection> UE::PoseSearch::SDebuggerDetailsView::GetReflection() const
```

AST · строки 41–41

```
41 Возвращает Reflection
```

<a id="sym-84960"></a>

## UE::PoseSearch::SDebuggerDetailsView::UpdateReflection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 45 · prototype

```
void UE::PoseSearch::SDebuggerDetailsView::UpdateReflection(const FTraceMotionMatchingStateMessage & State) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84928)

Комментарий исходника

```
Update our details view object with new state information
```

<a id="sym-84961"></a>

## UE::PoseSearch::DECLARE_DELEGATE_OneParam

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 57 · prototype

```
UE::PoseSearch::DECLARE_DELEGATE_OneParam(FOnViewClosed,uint64 AnimInstanceId)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnViewClosed,uint64 AnimInstanceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-84962"></a>

## UE::PoseSearch::SDebuggerView::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 65 · function

```
UE::PoseSearch::SDebuggerView::SLATE_BEGIN_ARGS(SDebuggerView)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-84963"></a>

## UE::PoseSearch::SDebuggerView::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 66 · prototype

```
UE::PoseSearch::SDebuggerView::SLATE_ATTRIBUTE(TSharedPtr<FDebuggerViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-84964"></a>

## UE::PoseSearch::SDebuggerView::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 73 · prototype

```
void UE::PoseSearch::SDebuggerView::Construct(const FArguments & InArgs,uint64 InAnimInstanceId,int32 InWantedSearchId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84929)

<a id="sym-84965"></a>

## UE::PoseSearch::SDebuggerView::SetTimeMarker

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 74 · prototype

```
void UE::PoseSearch::SDebuggerView::SetTimeMarker(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0085.md#sym-84930)

<a id="sym-84966"></a>

## UE::PoseSearch::SDebuggerView::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 75 · prototype

```
void UE::PoseSearch::SDebuggerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0085.md#sym-84931)

<a id="sym-84967"></a>

## UE::PoseSearch::SDebuggerView::GetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 76 · prototype

```
FName UE::PoseSearch::SDebuggerView::GetName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84952)

<a id="sym-84968"></a>

## UE::PoseSearch::SDebuggerView::GetObjectId

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 77 · prototype

```
uint64 UE::PoseSearch::SDebuggerView::GetObjectId() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84953)

<a id="sym-84969"></a>

## UE::PoseSearch::SDebuggerView::GetViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 79 · function

```
TSharedPtr<FDebuggerViewModel> UE::PoseSearch::SDebuggerView::GetViewModel() const
```

Возвращает результат ViewModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает ViewModel.Get()
```

<a id="sym-84970"></a>

## UE::PoseSearch::SDebuggerView::GetSelectedDatabaseRows

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 80 · prototype

```
TArray<TSharedRef<FDebuggerDatabaseRowData>> UE::PoseSearch::SDebuggerView::GetSelectedDatabaseRows() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84935)

<a id="sym-84971"></a>

## UE::PoseSearch::SDebuggerView::UpdateNodeSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 84 · prototype

```
bool UE::PoseSearch::SDebuggerView::UpdateNodeSelection()
```

[Разбор связанной реализации](symbols-0085.md#sym-84933)

Комментарий исходника

```
Check if a node selection was made, true if a node is selected
```

<a id="sym-84972"></a>

## UE::PoseSearch::SDebuggerView::UpdateViews

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 87 · prototype

```
void UE::PoseSearch::SDebuggerView::UpdateViews() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84934)

Комментарий исходника

```
Update the database and details views
```

<a id="sym-84973"></a>

## UE::PoseSearch::SDebuggerView::SelectView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 90 · prototype

```
int32 UE::PoseSearch::SDebuggerView::SelectView() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84936)

Комментарий исходника

```
Returns an int32 appropriate to the index of our widget selector
```

<a id="sym-84974"></a>

## UE::PoseSearch::SDebuggerView::OnUpdateSearchSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 93 · prototype

```
FReply UE::PoseSearch::SDebuggerView::OnUpdateSearchSelection(int32 InSelectedSearchId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84938)

Комментарий исходника

```
Callback when a button in the selection view is clicked
```

<a id="sym-84975"></a>

## UE::PoseSearch::SDebuggerView::OnPoseSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 95 · prototype

```
void UE::PoseSearch::SDebuggerView::OnPoseSelectionChanged(const UPoseSearchDatabase * Database,int32 PoseIdx,float Time)
```

[Разбор связанной реализации](symbols-0085.md#sym-84937)

<a id="sym-84976"></a>

## UE::PoseSearch::SDebuggerView::GenerateNoDataMessageView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 98 · prototype

```
TSharedRef<SWidget> UE::PoseSearch::SDebuggerView::GenerateNoDataMessageView()
```

[Разбор связанной реализации](symbols-0085.md#sym-84939)

Комментарий исходника

```
Generates the message view relaying that there is no data
```

<a id="sym-84977"></a>

## UE::PoseSearch::SDebuggerView::GenerateReturnButtonView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 101 · prototype

```
TSharedRef<SHorizontalBox> UE::PoseSearch::SDebuggerView::GenerateReturnButtonView()
```

[Разбор связанной реализации](symbols-0085.md#sym-84941)

Комментарий исходника

```
Generates the return button to go back to the selection mode
```

<a id="sym-84978"></a>

## UE::PoseSearch::SDebuggerView::GenerateNodeDebuggerView

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 104 · prototype

```
TSharedRef<SWidget> UE::PoseSearch::SDebuggerView::GenerateNodeDebuggerView()
```

[Разбор связанной реализации](symbols-0085.md#sym-84951)

Комментарий исходника

```
Generates the entire node debugger widget, including database and details view
```

<a id="sym-84979"></a>

## UE::PoseSearch::GenerateSearchName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerView.h, строка 169 · prototype

```
FText UE::PoseSearch::GenerateSearchName(const FTraceMotionMatchingStateMessage & MotionMatchingState,const IGameplayProvider * GameplayProvider)
```

[Разбор связанной реализации](symbols-0085.md#sym-84921)

<a id="sym-84980"></a>

## UE::PoseSearch::FDebuggerViewModel::FDebuggerViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 23 · function

```
UE::PoseSearch::FDebuggerViewModel::FDebuggerViewModel(uint64 InAnimInstanceId)
```

AST · строки 23–26

```
24 Инициализирует — : AnimInstanceId(InAnimInstanceId)
25 Пустое тело функции.
```

<a id="sym-84981"></a>

## UE::PoseSearch::FDebuggerViewModel::~FDebuggerViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 28 · function

```
UE::PoseSearch::FDebuggerViewModel::~FDebuggerViewModel()
```

AST · строки 28–37

```
30 Перебор — for (TPair<uint64, TWeakObjectPtr<AActor>>& DebugDrawActorPair : DebugDrawActors)
32   Если (DebugDrawActorPair.Value.IsValid())
34     Вызывает DebugDrawActorPair.Value->Destroy()
```

<a id="sym-84982"></a>

## UE::PoseSearch::FDebuggerViewModel::GetMotionMatchingState

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 39 · function

```
const FTraceMotionMatchingStateMessage * UE::PoseSearch::FDebuggerViewModel::GetMotionMatchingState() const
```

AST · строки 39–46

```
41 Если (MotionMatchingStates.IsValidIndex(ActiveMotionMatchingStateIdx))
43   Возвращает &MotionMatchingStates[ActiveMotionMatchingStateIdx]
45 Возвращает nullptr
```

<a id="sym-84983"></a>

## UE::PoseSearch::FDebuggerViewModel::GetNodesNum

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 48 · function

```
int32 UE::PoseSearch::FDebuggerViewModel::GetNodesNum() const
```

Возвращает результат MotionMatchingStates.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MotionMatchingStates.Num()
```

<a id="sym-84984"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 53 · function

```
void UE::PoseSearch::FDebuggerViewModel::OnUpdate()
```

AST · строки 53–214

```
55 Вызывает MotionMatchingStates.Reset()
58 Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger.Get()->GetAnalysisSession();
60 Объявляет — const FTraceProvider* PoseSearchProvider = Session->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName);
61 Объявляет — const IAnimationProvider* AnimationProvider = Session->ReadProvider<IAnimationProvider>("AnimationProvider");
62 Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
63 Если (!(PoseSearchProvider && AnimationProvider && GameplayProvider))
65   Завершает вызов без значения
67 Объявляет — const double TraceTime = RewindDebugger.Get()->CurrentTraceTime();
69 Объявляет — bool bFrameFound;
70 Объявляет — TraceServices::FFrame Frame;
72 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
73 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session);
74 Записывает в bFrameFound значение ReadFrameProvider(*Session).GetFrameFromTime(TraceFrameType_Game, TraceTime, Frame)
78 Если (bFrameFound)
80   Объявляет — TraceServices::FProviderReadScopeLock PoseSearchProviderReadScope(*PoseSearchProvider);
81   Вызывает PoseSearchProvider->EnumerateMotionMatchingStateTimelines(AnimInstanceId, [&Frame, this](const FTraceProvider::FMotionMatchingStateTimeline& InTimeline) { const FTraceMotionMatchingStateMessage* Message = nullptr; InTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&Message](double InStartTime, double InEndTime, const FTraceMotionMatchingStateMessage& InMessage) { Message = &InMessage; return TraceServices::EEventEnumerate::Stop; }); if (Message) { check(Message->Roles.Num() == Message->SkeletalMeshComponentIds.Num()); MotionMatchingStates.Add(*Message); } })
99 Объявляет — TSet<uint64> UsedDebugDrawActorIds;
100 Перебор — for (const FTraceMotionMatchingStateMessage& MotionMatchingState : MotionMatchingStates)
102   Перебор — for (uint64 SkeletalMeshComponentId : MotionMatchingState.SkeletalMeshComponentIds)
104     Вызывает UsedDebugDrawActorIds.Add(SkeletalMeshComponentId)
106     Объявляет — bool bNeedToAdd = true;
107     Если (TWeakObjectPtr<AActor>* DebugDrawActor = DebugDrawActors.Find(SkeletalMeshComponentId))
109       Если (DebugDrawActor->IsValid())
111         Записывает в bNeedToAdd значение false
115     Если (bNeedToAdd)
117       Объявляет — UWorld* World = RewindDebugger.Get()->GetWorldToVisualize();
118       Объявляет — FActorSpawnParameters ActorSpawnParameters;
119       Записывает в ActorSpawnParameters.bHideFromSceneOutliner значение false
120       Обновляет ActorSpawnParameters.ObjectFlags операцией |= с RF_Transient
121       Объявляет — AActor* DebugDrawActor = World->SpawnActor<AActor>(ActorSpawnParameters);
122       Вызывает DebugDrawActor->SetActorLabel(TEXT("PoseSearch"))
123       Объявляет — UPoseSearchMeshComponent* DebugDrawMeshComponent = NewObject<UPoseSearchMeshComponent>(DebugDrawActor);
124       Вызывает DebugDrawActor->AddInstanceComponent(DebugDrawMeshComponent)
125       Вызывает DebugDrawMeshComponent->RegisterComponentWithWorld(World)
127       Записывает в DebugDrawActors.Add(SkeletalMeshComponentId) значение DebugDrawActor
133 Цикл — for (auto DebugDrawActorsIt = DebugDrawActors.CreateIterator(); DebugDrawActorsIt; ++DebugDrawActorsIt)
135   Если (!UsedDebugDrawActorIds.Find(DebugDrawActorsIt.Key()))
137     Если (DebugDrawActorsIt.Value().IsValid())
139       Вызывает DebugDrawActorsIt.Value()->Destroy()
141     Вызывает DebugDrawActorsIt.RemoveCurrent()
146 Если (MotionMatchingStates.IsEmpty())
148   Завершает вызов без значения
152 Операция — struct FCachedPoseData { UPoseSearchMeshComponent* MeshComponent; FString MeshPathName; FTransform ComponentWorldTransform; TArray<FTransform> ComponentSpaceTransforms; }
159 Объявляет — TArray<FCachedPoseData> CachedPoseEntries;
162 Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
163 Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
165 Перебор — for (TPair<uint64, TWeakObjectPtr<AActor>>& DebugDrawActorPair : DebugDrawActors)
167   Объявляет — const uint64 SkeletalMeshComponentId = DebugDrawActorPair.Key;
168   Если (AActor* DebugDrawActor = DebugDrawActorPair.Value.Get())
170     Перебор — for (UActorComponent* ActorComponent : DebugDrawActor->GetInstanceComponents())
172       Если (UPoseSearchMeshComponent* PoseSearchMeshComponent = Cast<UPoseSearchMeshComponent>(ActorComponent))
174         Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(SkeletalMeshComponentId, [&Frame, AnimationProvider, GameplayProvider, PoseSearchMeshComponent, &CachedPoseEntries](const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData, bool bHasCurves) { TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [AnimationProvider, GameplayProvider, PoseSearchMeshComponent, &CachedPoseEntries](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& PoseMessage) -> TraceServices::EEventEnumerate { const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(PoseMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(PoseMessage.MeshId); if (!SkeletalMeshInfo || !SkeletalMeshObjectInfo) { return TraceServices::EEventEnumerate::Stop; } FCachedPoseData& CachedEntry = CachedPoseEntries.AddDefaulted_GetRef(); CachedEntry.MeshComponent = PoseSearchMeshComponent; CachedEntry.MeshPathName = SkeletalMeshObjectInfo->PathName; AnimationProvider->GetSkeletalMeshComponentSpacePose(PoseMessage, *SkeletalMeshInfo, CachedEntry.ComponentWorldTransform, CachedEntry.ComponentSpaceTransforms); check(CachedEntry.ComponentWorldTransform.Equals(PoseMessage.ComponentToWorld)); return TraceServices::EEventEnumerate::Stop; }); })
195         Выходит из ближайшего цикла или switch — break;
203 Перебор — for (FCachedPoseData& CachedEntry : CachedPoseEntries)
205   Объявляет — USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(FSoftObjectPath(CachedEntry.MeshPathName)).LoadSynchronous();
206   Если (SkeletalMesh)
208     Вызывает CachedEntry.MeshComponent->SetSkinnedAssetAndUpdate(SkeletalMesh, true)
210   Объявляет — TArray<FTransform>& ComponentSpaceTransforms = CachedEntry.MeshComponent->GetEditableComponentSpaceTransforms();
211   Записывает в ComponentSpaceTransforms значение MoveTemp(CachedEntry.ComponentSpaceTransforms)
212   Вызывает CachedEntry.MeshComponent->Initialize(CachedEntry.ComponentWorldTransform)
```

<a id="sym-84985"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 82 · function

```
UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00102(const FTraceProvider::FMotionMatchingStateTimeline& InTimeline)
```

Лямбда AST · строки 82–95

```
81 Захват лямбды — [&Frame, this]
83 Объявляет — const FTraceMotionMatchingStateMessage* Message = nullptr;
85 Вызывает InTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&Message](double InStartTime, double InEndTime, const FTraceMotionMatchingStateMessage& InMessage) { Message = &InMessage; return TraceServices::EEventEnumerate::Stop; })
90 Если (Message)
92   Вызывает check(Message->Roles.Num() == Message->SkeletalMeshComponentIds.Num())
93   Вызывает MotionMatchingStates.Add(*Message)
```

<a id="sym-84986"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00102::__anond52b7fb00202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 86 · function

```
UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00102::__anond52b7fb00202(double InStartTime, double InEndTime, const FTraceMotionMatchingStateMessage& InMessage)
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [&Message]
87 Записывает в Message значение &InMessage
88 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-84987"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 175 · function

```
UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00302(const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData, bool bHasCurves)
```

Лямбда AST · строки 175–194

```
174 Захват лямбды — [&Frame, AnimationProvider, GameplayProvider, PoseSearchMeshComponent, &CachedPoseEntries]
176 Вызывает TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [AnimationProvider, GameplayProvider, PoseSearchMeshComponent, &CachedPoseEntries](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& PoseMessage) -> TraceServices::EEventEnumerate { const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(PoseMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(PoseMessage.MeshId); if (!SkeletalMeshInfo || !SkeletalMeshObjectInfo) { return TraceServices::EEventEnumerate::Stop; } FCachedPoseData& CachedEntry = CachedPoseEntries.AddDefaulted_GetRef(); CachedEntry.MeshComponent = PoseSearchMeshComponent; CachedEntry.MeshPathName = SkeletalMeshObjectInfo->PathName; AnimationProvider->GetSkeletalMeshComponentSpacePose(PoseMessage, *SkeletalMeshInfo, CachedEntry.ComponentWorldTransform, CachedEntry.ComponentSpaceTransforms); check(CachedEntry.ComponentWorldTransform.Equals(PoseMessage.ComponentToWorld)); return TraceServices::EEventEnumerate::Stop; })
```

<a id="sym-84988"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00302::__anond52b7fb00402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 177 · function

```
TraceServices::EEventEnumerate UE::PoseSearch::FDebuggerViewModel::OnUpdate::__anond52b7fb00302::__anond52b7fb00402(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& PoseMessage)
```

Лямбда AST · строки 177–193

```
176 Захват лямбды — [AnimationProvider, GameplayProvider, PoseSearchMeshComponent, &CachedPoseEntries]
178 Объявляет — const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(PoseMessage.MeshId);
179 Объявляет — const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(PoseMessage.MeshId);
180 Если (!SkeletalMeshInfo || !SkeletalMeshObjectInfo)
182   Возвращает TraceServices::EEventEnumerate::Stop
185 Объявляет — FCachedPoseData& CachedEntry = CachedPoseEntries.AddDefaulted_GetRef();
186 Записывает в CachedEntry.MeshComponent значение PoseSearchMeshComponent
187 Записывает в CachedEntry.MeshPathName значение SkeletalMeshObjectInfo->PathName
188 Вызывает AnimationProvider->GetSkeletalMeshComponentSpacePose(PoseMessage, *SkeletalMeshInfo, CachedEntry.ComponentWorldTransform, CachedEntry.ComponentSpaceTransforms)
190 Вызывает check(CachedEntry.ComponentWorldTransform.Equals(PoseMessage.ComponentToWorld))
192 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-84989"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdateSearchSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 216 · function

```
void UE::PoseSearch::FDebuggerViewModel::OnUpdateSearchSelection(int32 InSearchId)
```

AST · строки 216–232

```
218 Если (InSearchId != InvalidSearchId)
221   Записывает в ActiveMotionMatchingStateIdx значение INDEX_NONE
222   Объявляет — const int32 NodesNum = MotionMatchingStates.Num();
223   Цикл — for (int32 i = 0; i < NodesNum; ++i)
225     Если (MotionMatchingStates[i].GetSearchId() == InSearchId)
227       Записывает в ActiveMotionMatchingStateIdx значение i
228       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-84990"></a>

## UE::PoseSearch::FDebuggerViewModel::SetVerbose

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 234 · function

```
void UE::PoseSearch::FDebuggerViewModel::SetVerbose(bool bVerbose)
```

AST · строки 234–237

```
236 Записывает в UPoseSearchDebuggerConfig::Get().bIsVerbose значение bVerbose
```

<a id="sym-84991"></a>

## UE::PoseSearch::FDebuggerViewModel::IsVerbose

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 239 · function

```
bool UE::PoseSearch::FDebuggerViewModel::IsVerbose() const
```

AST · строки 239–242

```
241 Возвращает UPoseSearchDebuggerConfig::Get().bIsVerbose
```

<a id="sym-84992"></a>

## UE::PoseSearch::FDebuggerViewModel::SetDrawQuery

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 244 · function

```
void UE::PoseSearch::FDebuggerViewModel::SetDrawQuery(bool bInDrawQuery)
```

AST · строки 244–247

```
246 Записывает в UPoseSearchDebuggerConfig::Get().bDrawQuery значение bInDrawQuery
```

<a id="sym-84993"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDrawQuery

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 249 · function

```
bool UE::PoseSearch::FDebuggerViewModel::GetDrawQuery() const
```

AST · строки 249–252

```
251 Возвращает UPoseSearchDebuggerConfig::Get().bDrawQuery
```

<a id="sym-84994"></a>

## UE::PoseSearch::FDebuggerViewModel::SetDrawTrajectory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 254 · function

```
void UE::PoseSearch::FDebuggerViewModel::SetDrawTrajectory(bool bInDrawTrajectory)
```

AST · строки 254–257

```
256 Записывает в UPoseSearchDebuggerConfig::Get().bDrawTrajectory значение bInDrawTrajectory
```

<a id="sym-84995"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDrawTrajectory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 259 · function

```
bool UE::PoseSearch::FDebuggerViewModel::GetDrawTrajectory() const
```

AST · строки 259–262

```
261 Возвращает UPoseSearchDebuggerConfig::Get().bDrawTrajectory
```

<a id="sym-84996"></a>

## UE::PoseSearch::FDebuggerViewModel::SetDrawHistory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 264 · function

```
void UE::PoseSearch::FDebuggerViewModel::SetDrawHistory(bool bInDrawHistory)
```

AST · строки 264–267

```
266 Записывает в UPoseSearchDebuggerConfig::Get().bDrawHistory значение bInDrawHistory
```

<a id="sym-84997"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDrawHistory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.cpp, строка 269 · function

```
bool UE::PoseSearch::FDebuggerViewModel::GetDrawHistory() const
```

AST · строки 269–272

```
271 Возвращает UPoseSearchDebuggerConfig::Get().bDrawHistory
```

<a id="sym-84998"></a>

## UE::PoseSearch::FDebuggerViewModel::FDebuggerViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 24 · prototype

```
UE::PoseSearch::FDebuggerViewModel::FDebuggerViewModel(uint64 InAnimInstanceId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84980)

<a id="sym-84999"></a>

## UE::PoseSearch::FDebuggerViewModel::~FDebuggerViewModel

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 25 · prototype

```
UE::PoseSearch::FDebuggerViewModel::~FDebuggerViewModel()
```

[Разбор связанной реализации](symbols-0085.md#sym-84981)

<a id="sym-85000"></a>

## UE::PoseSearch::FDebuggerViewModel::GetMotionMatchingState

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 28 · prototype

```
const FTraceMotionMatchingStateMessage * UE::PoseSearch::FDebuggerViewModel::GetMotionMatchingState() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84982)

Комментарий исходника

```
Used for view callbacks
```

