# Записи 1038001–1039000

[По модулям](README.md) · [Предыдущий том](symbols-1038.md) · [Следующий том](symbols-1040.md)

<a id="sym-1038001"></a>

## FGameplayDebuggerInputConfigCustomization::CustomizeChildren

Source/Editor/GameplayDebugger/Private/GameplayDebuggerInputConfigCustomization.cpp, строка 41 · function

```
void FGameplayDebuggerInputConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 41–56

```
43 Объявляет — uint32 NumChildProps = 0;
44 Вызывает StructPropertyHandle->GetNumChildren(NumChildProps)
46 Цикл — for (uint32 Idx = 0; Idx < NumChildProps; Idx++)
48   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructPropertyHandle->GetChildHandle(Idx);
49   Если (PropHandle->GetProperty() && PropHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, ConfigName))
51     Переходит к следующей итерации — continue;
54   Вызывает StructBuilder.AddProperty(PropHandle.ToSharedRef())
```

<a id="sym-1038002"></a>

## FGameplayDebuggerInputConfigCustomization::OnChildValueChanged

Source/Editor/GameplayDebugger/Private/GameplayDebuggerInputConfigCustomization.cpp, строка 58 · function

```
void FGameplayDebuggerInputConfigCustomization::OnChildValueChanged()
```

AST · строки 58–107

```
60 Объявляет — FString ConfigNameValue;
61 Если (ConfigNameProp.IsValid())
63   Вызывает ConfigNameProp->GetValue(ConfigNameValue)
66 Объявляет — FString KeyValue;
67 Если (KeyProp.IsValid())
69   Вызывает KeyProp->GetPerObjectValue(0, KeyValue)
72 Объявляет — bool bModShift = false;
73 Если (ModShiftProp.IsValid())
75   Вызывает ModShiftProp->GetValue(bModShift)
78 Объявляет — bool bModCtrl = false;
79 Если (ModCtrlProp.IsValid())
81   Вызывает ModCtrlProp->GetValue(bModCtrl)
84 Объявляет — bool bModAlt = false;
85 Если (ModAltProp.IsValid())
87   Вызывает ModAltProp->GetValue(bModAlt)
90 Объявляет — bool bModCmd = false;
91 Если (ModCmdProp.IsValid())
93   Вызывает ModCmdProp->GetValue(bModCmd)
96 Объявляет — FGameplayDebuggerInputHandler DummyHandler;
97 Записывает в DummyHandler.KeyName значение *KeyValue
98 Записывает в DummyHandler.Modifier.bShift значение bModShift
99 Записывает в DummyHandler.Modifier.bCtrl значение bModCtrl
100 Записывает в DummyHandler.Modifier.bAlt значение bModAlt
101 Записывает в DummyHandler.Modifier.bCmd значение bModCmd
103 Записывает в CachedHeader значение FText::FromString(FString::Printf(TEXT("%s: %s"), ConfigNameValue.Len() ? *ConfigNameValue : TEXT("??"), *DummyHandler.ToString() ))
```

<a id="sym-1038003"></a>

## FGameplayDebuggerToolkit::FGameplayDebuggerToolkit

Source/Editor/GameplayDebugger/Private/GameplayDebuggerToolkit.cpp, строка 17 · function

```
FGameplayDebuggerToolkit::FGameplayDebuggerToolkit(class FEdMode * InOwningMode)
```

Выполняет присваивание DebuggerEdMode из InOwningMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в DebuggerEdMode значение InOwningMode
```

<a id="sym-1038004"></a>

## FGameplayDebuggerToolkit::GetBaseToolkitName

Source/Editor/GameplayDebugger/Private/GameplayDebuggerToolkit.cpp, строка 22 · function

```
FText FGameplayDebuggerToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "EdToolTitle", "Gameplay Debugger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("EdToolTitle", "Gameplay Debugger")
```

<a id="sym-1038005"></a>

## FGameplayDebuggerToolkit::GetToolkitFName

Source/Editor/GameplayDebugger/Private/GameplayDebuggerToolkit.cpp, строка 27 · function

```
FName FGameplayDebuggerToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "GameplayDebuggerToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FName("GameplayDebuggerToolkit")
```

<a id="sym-1038006"></a>

## FGameplayDebuggerToolkit::Init

Source/Editor/GameplayDebugger/Private/GameplayDebuggerToolkit.cpp, строка 32 · function

```
void FGameplayDebuggerToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

AST · строки 32–79

```
34 Записывает в MyWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EdToolStatus", "Gameplay debugger is active.")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 30.0f) [ SNew(STextBlock) .Visibility(this, &FGameplayDebuggerToolkit::GetScreenMessageWarningVisibility) .Text(LOCTEXT("EdToolMessageWarning", "Warning! On screen messages are suppressed!\nUse EnableAllScreenMessages to restore them.")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EdToolDisableHint", "Clear DebugAI show flag to disable tool.")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 5.0f) [ SNew(SButton) .Text(LOCTEXT("EdToolDisableButton", "Disable tool")) .OnClicked(this, &FGameplayDebuggerToolkit::OnClickedDisableTool) ] ]
78 Вызывает FModeToolkit::Init(InitToolkitHost)
```

<a id="sym-1038007"></a>

## FGameplayDebuggerToolkit::GetScreenMessageWarningVisibility

Source/Editor/GameplayDebugger/Private/GameplayDebuggerToolkit.cpp, строка 81 · function

```
EVisibility FGameplayDebuggerToolkit::GetScreenMessageWarningVisibility() const
```

Выбирает возвращаемое выражение по условию GAreScreenMessagesEnabled. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 81–84

```
83 Возвращает GAreScreenMessagesEnabled ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1038008"></a>

## FGameplayDebuggerToolkit::OnClickedDisableTool

Source/Editor/GameplayDebugger/Private/GameplayDebuggerToolkit.cpp, строка 86 · function

```
FReply FGameplayDebuggerToolkit::OnClickedDisableTool()
```

AST · строки 86–104

```
88 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
89 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
90 Если (LevelEditor.IsValid())
92   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
93   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
95     Если (ViewportWindow.IsValid())
97       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
98       Вызывает Viewport.EngineShowFlags.SetDebugAI(false)
103 Возвращает FReply::Handled()
```

<a id="sym-1038009"></a>

## FGameplayDebuggerCategoryConfigCustomization::MakeInstance

Source/Editor/GameplayDebugger/Public/GameplayDebuggerCategoryConfigCustomization.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayDebuggerCategoryConfigCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGameplayDebuggerCategoryConfigCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FGameplayDebuggerCategoryConfigCustomization)
```

<a id="sym-1038010"></a>

## FGameplayDebuggerCategoryConfigCustomization::CustomizeHeader

Source/Editor/GameplayDebugger/Public/GameplayDebuggerCategoryConfigCustomization.h, строка 19 · prototype

```
void FGameplayDebuggerCategoryConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037980)

<a id="sym-1038011"></a>

## FGameplayDebuggerCategoryConfigCustomization::CustomizeChildren

Source/Editor/GameplayDebugger/Public/GameplayDebuggerCategoryConfigCustomization.h, строка 20 · prototype

```
void FGameplayDebuggerCategoryConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037981)

<a id="sym-1038012"></a>

## FGameplayDebuggerCategoryConfigCustomization::GetHeaderDesc

Source/Editor/GameplayDebugger/Public/GameplayDebuggerCategoryConfigCustomization.h, строка 29 · function

```
FText FGameplayDebuggerCategoryConfigCustomization::GetHeaderDesc() const
```

AST · строки 29–29

```
29 Возвращает CachedHeader
```

<a id="sym-1038013"></a>

## FGameplayDebuggerCategoryConfigCustomization::OnChildValueChanged

Source/Editor/GameplayDebugger/Public/GameplayDebuggerCategoryConfigCustomization.h, строка 31 · prototype

```
void FGameplayDebuggerCategoryConfigCustomization::OnChildValueChanged()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037982)

<a id="sym-1038014"></a>

## FGameplayDebuggerEdMode::FGameplayDebuggerEdMode

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 15 · function

```
FGameplayDebuggerEdMode::FGameplayDebuggerEdMode()
```

AST · строки 15–15

```
15 Инициализирует — : FocusedViewport(nullptr)
15 Пустое тело функции.
```

<a id="sym-1038015"></a>

## FGameplayDebuggerEdMode::UsesToolkits

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 18 · function

```
bool FGameplayDebuggerEdMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1038016"></a>

## FGameplayDebuggerEdMode::Enter

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 19 · prototype

```
void FGameplayDebuggerEdMode::Enter()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037983)

<a id="sym-1038017"></a>

## FGameplayDebuggerEdMode::Exit

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 20 · prototype

```
void FGameplayDebuggerEdMode::Exit()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037984)

<a id="sym-1038018"></a>

## FGameplayDebuggerEdMode::ReceivedFocus

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 21 · prototype

```
bool FGameplayDebuggerEdMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037986)

<a id="sym-1038019"></a>

## FGameplayDebuggerEdMode::LostFocus

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 22 · prototype

```
bool FGameplayDebuggerEdMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037987)

<a id="sym-1038020"></a>

## FGameplayDebuggerEdMode::InputKey

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 23 · prototype

```
bool FGameplayDebuggerEdMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037988)

<a id="sym-1038021"></a>

## FGameplayDebuggerEdMode::Tick

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 24 · prototype

```
void FGameplayDebuggerEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037989)

<a id="sym-1038022"></a>

## FGameplayDebuggerEdMode::RequiresLegacyViewportInteractions

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 25 · function

```
bool FGameplayDebuggerEdMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1038023"></a>

## FGameplayDebuggerEdMode::SafeOpenMode

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 28 · prototype

```
void FGameplayDebuggerEdMode::SafeOpenMode()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037990)

<a id="sym-1038024"></a>

## FGameplayDebuggerEdMode::SafeCloseMode

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 29 · prototype

```
void FGameplayDebuggerEdMode::SafeCloseMode()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037991)

<a id="sym-1038025"></a>

## FGameplayDebuggerEdMode::EnableViewportClientFlags

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEdMode.h, строка 37 · prototype

```
void FGameplayDebuggerEdMode::EnableViewportClientFlags(FEditorViewportClient * ViewportClient,bool bEnable)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037985)

<a id="sym-1038026"></a>

## FGameplayDebuggerEditorModule::StartupModule

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEditorModule.h, строка 13 · prototype

```
void FGameplayDebuggerEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1038027"></a>

## FGameplayDebuggerEditorModule::ShutdownModule

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEditorModule.h, строка 14 · prototype

```
void FGameplayDebuggerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037993)

<a id="sym-1038028"></a>

## FGameplayDebuggerEditorModule::OnWorldInitialized

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEditorModule.h, строка 16 · prototype

```
void FGameplayDebuggerEditorModule::OnWorldInitialized(UWorld * World,const UWorld::InitializationValues IVS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1038029"></a>

## FGameplayDebuggerEditorModule::OnLocalControllerInitialized

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEditorModule.h, строка 18 · prototype

```
void FGameplayDebuggerEditorModule::OnLocalControllerInitialized()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037995)

<a id="sym-1038030"></a>

## FGameplayDebuggerEditorModule::OnLocalControllerUninitialized

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEditorModule.h, строка 19 · prototype

```
void FGameplayDebuggerEditorModule::OnLocalControllerUninitialized()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037996)

<a id="sym-1038031"></a>

## FGameplayDebuggerEditorModule::OnDebuggerEdModeActivation

Source/Editor/GameplayDebugger/Public/GameplayDebuggerEditorModule.h, строка 20 · prototype

```
void FGameplayDebuggerEditorModule::OnDebuggerEdModeActivation()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037994)

<a id="sym-1038032"></a>

## FGameplayDebuggerExtensionConfigCustomization::MakeInstance

Source/Editor/GameplayDebugger/Public/GameplayDebuggerExtensionConfigCustomization.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayDebuggerExtensionConfigCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGameplayDebuggerExtensionConfigCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FGameplayDebuggerExtensionConfigCustomization)
```

<a id="sym-1038033"></a>

## FGameplayDebuggerExtensionConfigCustomization::CustomizeHeader

Source/Editor/GameplayDebugger/Public/GameplayDebuggerExtensionConfigCustomization.h, строка 19 · prototype

```
void FGameplayDebuggerExtensionConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037997)

<a id="sym-1038034"></a>

## FGameplayDebuggerExtensionConfigCustomization::CustomizeChildren

Source/Editor/GameplayDebugger/Public/GameplayDebuggerExtensionConfigCustomization.h, строка 20 · prototype

```
void FGameplayDebuggerExtensionConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037998)

<a id="sym-1038035"></a>

## FGameplayDebuggerExtensionConfigCustomization::GetHeaderDesc

Source/Editor/GameplayDebugger/Public/GameplayDebuggerExtensionConfigCustomization.h, строка 27 · function

```
FText FGameplayDebuggerExtensionConfigCustomization::GetHeaderDesc() const
```

AST · строки 27–27

```
27 Возвращает CachedHeader
```

<a id="sym-1038036"></a>

## FGameplayDebuggerExtensionConfigCustomization::OnChildValueChanged

Source/Editor/GameplayDebugger/Public/GameplayDebuggerExtensionConfigCustomization.h, строка 29 · prototype

```
void FGameplayDebuggerExtensionConfigCustomization::OnChildValueChanged()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037999)

<a id="sym-1038037"></a>

## FGameplayDebuggerInputConfigCustomization::MakeInstance

Source/Editor/GameplayDebugger/Public/GameplayDebuggerInputConfigCustomization.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayDebuggerInputConfigCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGameplayDebuggerInputConfigCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FGameplayDebuggerInputConfigCustomization)
```

<a id="sym-1038038"></a>

## FGameplayDebuggerInputConfigCustomization::CustomizeHeader

Source/Editor/GameplayDebugger/Public/GameplayDebuggerInputConfigCustomization.h, строка 19 · prototype

```
void FGameplayDebuggerInputConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1038.md#sym-1038000)

<a id="sym-1038039"></a>

## FGameplayDebuggerInputConfigCustomization::CustomizeChildren

Source/Editor/GameplayDebugger/Public/GameplayDebuggerInputConfigCustomization.h, строка 20 · prototype

```
void FGameplayDebuggerInputConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038001)

<a id="sym-1038040"></a>

## FGameplayDebuggerInputConfigCustomization::GetHeaderDesc

Source/Editor/GameplayDebugger/Public/GameplayDebuggerInputConfigCustomization.h, строка 31 · function

```
FText FGameplayDebuggerInputConfigCustomization::GetHeaderDesc() const
```

AST · строки 31–31

```
31 Возвращает CachedHeader
```

<a id="sym-1038041"></a>

## FGameplayDebuggerInputConfigCustomization::OnChildValueChanged

Source/Editor/GameplayDebugger/Public/GameplayDebuggerInputConfigCustomization.h, строка 33 · prototype

```
void FGameplayDebuggerInputConfigCustomization::OnChildValueChanged()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038002)

<a id="sym-1038042"></a>

## FGameplayDebuggerToolkit::FGameplayDebuggerToolkit

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 16 · prototype

```
FGameplayDebuggerToolkit::FGameplayDebuggerToolkit(class FEdMode * InOwningMode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038003)

<a id="sym-1038043"></a>

## FGameplayDebuggerToolkit::GetBaseToolkitName

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 19 · prototype

```
FText FGameplayDebuggerToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038004)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1038044"></a>

## FGameplayDebuggerToolkit::GetToolkitFName

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 20 · prototype

```
FName FGameplayDebuggerToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038005)

<a id="sym-1038045"></a>

## FGameplayDebuggerToolkit::GetEditorMode

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 21 · function

```
class:FEdMode * FGameplayDebuggerToolkit::GetEditorMode() const
```

AST · строки 21–21

```
21 Возвращает DebuggerEdMode
```

<a id="sym-1038046"></a>

## FGameplayDebuggerToolkit::GetInlineContent

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 22 · function

```
TSharedPtr<class SWidget> FGameplayDebuggerToolkit::GetInlineContent() const
```

AST · строки 22–22

```
22 Возвращает MyWidget
```

<a id="sym-1038047"></a>

## FGameplayDebuggerToolkit::Init

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 26 · prototype

```
void FGameplayDebuggerToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038006)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-1038048"></a>

## FGameplayDebuggerToolkit::GetScreenMessageWarningVisibility

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 33 · prototype

```
EVisibility FGameplayDebuggerToolkit::GetScreenMessageWarningVisibility() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038007)

<a id="sym-1038049"></a>

## FGameplayDebuggerToolkit::OnClickedDisableTool

Source/Editor/GameplayDebugger/Public/GameplayDebuggerToolkit.h, строка 34 · prototype

```
FReply FGameplayDebuggerToolkit::OnClickedDisableTool()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038008)

<a id="sym-1038050"></a>

## UK2Node_LatentGameplayTaskCall::UK2Node_LatentGameplayTaskCall

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 35 · prototype

```
UE_API UK2Node_LatentGameplayTaskCall::UK2Node_LatentGameplayTaskCall(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038070)

<a id="sym-1038051"></a>

## UK2Node_LatentGameplayTaskCall::CanCreateUnderSpecifiedSchema

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 38 · prototype

```
UE_API bool UK2Node_LatentGameplayTaskCall::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038073)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1038052"></a>

## UK2Node_LatentGameplayTaskCall::GetMenuActions

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 39 · prototype

```
UE_API void UK2Node_LatentGameplayTaskCall::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038074)

<a id="sym-1038053"></a>

## UK2Node_LatentGameplayTaskCall::ReallocatePinsDuringReconstruction

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 42 · prototype

```
UE_API void UK2Node_LatentGameplayTaskCall::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038077)

<a id="sym-1038054"></a>

## UK2Node_LatentGameplayTaskCall::PinDefaultValueChanged

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 43 · prototype

```
UE_API void UK2Node_LatentGameplayTaskCall::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038081)

<a id="sym-1038055"></a>

## UK2Node_LatentGameplayTaskCall::ConnectSpawnProperties

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 44 · prototype

```
UE_API bool UK2Node_LatentGameplayTaskCall::ConnectSpawnProperties(UClass * ClassToSpawn,const UEdGraphSchema_K2 * Schema,class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * & LastThenPin,UEdGraphPin * SpawnedActorReturnPin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038086)

<a id="sym-1038056"></a>

## UK2Node_LatentGameplayTaskCall::ExpandNode

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 45 · prototype

```
UE_API void UK2Node_LatentGameplayTaskCall::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038087)

<a id="sym-1038057"></a>

## UK2Node_LatentGameplayTaskCall::CreatePinsForClass

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 47 · prototype

```
UE_API void UK2Node_LatentGameplayTaskCall::CreatePinsForClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038080)

<a id="sym-1038058"></a>

## UK2Node_LatentGameplayTaskCall::GetClassPin

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 48 · prototype

```
UE_API UEdGraphPin * UK2Node_LatentGameplayTaskCall::GetClassPin(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038078)

<a id="sym-1038059"></a>

## UK2Node_LatentGameplayTaskCall::GetClassToSpawn

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 49 · prototype

```
UE_API UClass * UK2Node_LatentGameplayTaskCall::GetClassToSpawn(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038079)

<a id="sym-1038060"></a>

## UK2Node_LatentGameplayTaskCall::GetResultPin

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 50 · prototype

```
UE_API UEdGraphPin * UK2Node_LatentGameplayTaskCall::GetResultPin() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038082)

<a id="sym-1038061"></a>

## UK2Node_LatentGameplayTaskCall::IsSpawnVarPin

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 51 · prototype

```
UE_API bool UK2Node_LatentGameplayTaskCall::IsSpawnVarPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038083)

<a id="sym-1038062"></a>

## UK2Node_LatentGameplayTaskCall::ValidateActorSpawning

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 52 · prototype

```
UE_API bool UK2Node_LatentGameplayTaskCall::ValidateActorSpawning(class FKismetCompilerContext & CompilerContext,bool bGenerateErrors)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038084)

<a id="sym-1038063"></a>

## UK2Node_LatentGameplayTaskCall::ValidateActorArraySpawning

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 53 · prototype

```
UE_API bool UK2Node_LatentGameplayTaskCall::ValidateActorArraySpawning(class FKismetCompilerContext & CompilerContext,bool bGenerateErrors)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038085)

<a id="sym-1038064"></a>

## UK2Node_LatentGameplayTaskCall::RegisterSpecializedTaskNodeClass

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 58 · prototype

```
UE_API void UK2Node_LatentGameplayTaskCall::RegisterSpecializedTaskNodeClass(TSubclassOf<UK2Node_LatentGameplayTaskCall> NodeClass)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038071)

<a id="sym-1038065"></a>

## UK2Node_LatentGameplayTaskCall::HasDedicatedNodeClass

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 60 · prototype

```
UE_API bool UK2Node_LatentGameplayTaskCall::HasDedicatedNodeClass(TSubclassOf<UGameplayTask> TaskClass)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038072)

<a id="sym-1038066"></a>

## UK2Node_LatentGameplayTaskCall::IsHandling

Source/Editor/GameplayTasksEditor/Classes/K2Node_LatentGameplayTaskCall.h, строка 62 · function

```
bool UK2Node_LatentGameplayTaskCall::IsHandling(TSubclassOf<UGameplayTask> TaskClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1038067"></a>

## FGameplayTasksEditorModule::StartupModule

Source/Editor/GameplayTasksEditor/Private/GameplayTasksEditorModule.cpp, строка 14 · function

```
void FGameplayTasksEditorModule::StartupModule()
```

Передаёт управление check с аргументами GConfig. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает check(GConfig)
```

<a id="sym-1038068"></a>

## FGameplayTasksEditorModule::ShutdownModule

Source/Editor/GameplayTasksEditor/Private/GameplayTasksEditorModule.cpp, строка 19 · function

```
void FGameplayTasksEditorModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1038069"></a>

## IMPLEMENT_MODULE

Source/Editor/GameplayTasksEditor/Private/GameplayTasksEditorModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FGameplayTasksEditorModule,GameplayTasksEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1038070"></a>

## UK2Node_LatentGameplayTaskCall::UK2Node_LatentGameplayTaskCall

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 52 · function

```
UK2Node_LatentGameplayTaskCall::UK2Node_LatentGameplayTaskCall(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–56

```
53 Инициализирует — : Super(ObjectInitializer)
55 Записывает в ProxyActivateFunctionName значение GET_FUNCTION_NAME_CHECKED(UGameplayTask, ReadyForActivation)
```

<a id="sym-1038071"></a>

## UK2Node_LatentGameplayTaskCall::RegisterSpecializedTaskNodeClass

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 58 · function

```
void UK2Node_LatentGameplayTaskCall::RegisterSpecializedTaskNodeClass(TSubclassOf<UK2Node_LatentGameplayTaskCall> NodeClass)
```

AST · строки 58–64

```
60 Если (NodeClass)
62   Вызывает NodeClasses.AddUnique(*NodeClass)
```

<a id="sym-1038072"></a>

## UK2Node_LatentGameplayTaskCall::HasDedicatedNodeClass

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 66 · function

```
bool UK2Node_LatentGameplayTaskCall::HasDedicatedNodeClass(TSubclassOf<UGameplayTask> TaskClass)
```

AST · строки 66–81

```
68 Перебор — for (const TWeakObjectPtr<UClass>& NodeClass : NodeClasses)
70   Если (NodeClass.IsValid())
72     Объявляет — UK2Node_LatentGameplayTaskCall* NodeCDO = NodeClass->GetDefaultObject<UK2Node_LatentGameplayTaskCall>();
73     Если (NodeCDO && NodeCDO->IsHandling(TaskClass))
75       Возвращает true
80 Возвращает false
```

<a id="sym-1038073"></a>

## UK2Node_LatentGameplayTaskCall::CanCreateUnderSpecifiedSchema

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 83 · function

```
bool UK2Node_LatentGameplayTaskCall::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

Возвращает результат Super::CanCreateUnderSpecifiedSchema с аргументами DesiredSchema. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Super::CanCreateUnderSpecifiedSchema(DesiredSchema)
```

<a id="sym-1038074"></a>

## UK2Node_LatentGameplayTaskCall::GetMenuActions

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 88 · function

```
void UK2Node_LatentGameplayTaskCall::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 88–125

```
90 Операция — struct GetMenuActions_Utils { static void SetNodeFunc(UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TWeakObjectPtr<UFunction> FunctionPtr) { UK2Node_LatentGameplayTaskCall* AsyncTaskNode = CastChecked<UK2Node_LatentGameplayTaskCall>(NewNode); if (FunctionPtr.IsValid()) { UFunction* Func = FunctionPtr.Get(); FObjectProperty* ReturnProp = CastFieldChecked<FObjectProperty>(Func->GetReturnProperty()); AsyncTaskNode->ProxyFactoryFunctionName = Func->GetFName(); AsyncTaskNode->ProxyFactoryClass = Func->GetOuterUClass(); AsyncTaskNode->ProxyClass = ReturnProp->PropertyClass; } } }
107 Объявляет — UClass* NodeClass = GetClass();
108 Вызывает ActionRegistrar.RegisterClassFactoryActions<UGameplayTask>( FBlueprintActionDatabaseRegistrar::FMakeFuncSpawnerDelegate::CreateLambda([NodeClass](const UFunction* FactoryFunc)->UBlueprintNodeSpawner* { UBlueprintNodeSpawner* NodeSpawner = nullptr; UClass* FuncClass = FactoryFunc->GetOwnerClass(); if (!UK2Node_LatentGameplayTaskCall::HasDedicatedNodeClass(FuncClass)) { NodeSpawner = UBlueprintFunctionNodeSpawner::Create(FactoryFunc); check(NodeSpawner != nullptr); NodeSpawner->NodeClass = NodeClass; TWeakObjectPtr<UFunction> FunctionPtr = MakeWeakObjectPtr(const_cast<UFunction*>(FactoryFunc)); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeFunc, FunctionPtr); } return NodeSpawner; }) )
```

<a id="sym-1038075"></a>

## UK2Node_LatentGameplayTaskCall::GetMenuActions::GetMenuActions_Utils::SetNodeFunc

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 92 · function

```
void UK2Node_LatentGameplayTaskCall::GetMenuActions::GetMenuActions_Utils::SetNodeFunc(UEdGraphNode * NewNode,bool,TWeakObjectPtr<UFunction> FunctionPtr)
```

AST · строки 92–104

```
94 Объявляет — UK2Node_LatentGameplayTaskCall* AsyncTaskNode = CastChecked<UK2Node_LatentGameplayTaskCall>(NewNode);
95 Если (FunctionPtr.IsValid())
97   Объявляет — UFunction* Func = FunctionPtr.Get();
98   Объявляет — FObjectProperty* ReturnProp = CastFieldChecked<FObjectProperty>(Func->GetReturnProperty());
100   Записывает в AsyncTaskNode->ProxyFactoryFunctionName значение Func->GetFName()
101   Записывает в AsyncTaskNode->ProxyFactoryClass значение Func->GetOuterUClass()
102   Записывает в AsyncTaskNode->ProxyClass значение ReturnProp->PropertyClass
```

<a id="sym-1038076"></a>

## UK2Node_LatentGameplayTaskCall::GetMenuActions::__anon9869ab8b0102

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 109 · function

```
UBlueprintNodeSpawner * UK2Node_LatentGameplayTaskCall::GetMenuActions::__anon9869ab8b0102(const UFunction* FactoryFunc)
```

Лямбда AST · строки 109–124

```
108 Захват лямбды — [NodeClass]
110 Объявляет — UBlueprintNodeSpawner* NodeSpawner = nullptr;
112 Объявляет — UClass* FuncClass = FactoryFunc->GetOwnerClass();
113 Если (!UK2Node_LatentGameplayTaskCall::HasDedicatedNodeClass(FuncClass))
115   Записывает в NodeSpawner значение UBlueprintFunctionNodeSpawner::Create(FactoryFunc)
116   Вызывает check(NodeSpawner != nullptr)
117   Записывает в NodeSpawner->NodeClass значение NodeClass
119   Объявляет — TWeakObjectPtr<UFunction> FunctionPtr = MakeWeakObjectPtr(const_cast<UFunction*>(FactoryFunc));
120   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeFunc, FunctionPtr)
123 Возвращает NodeSpawner
```

<a id="sym-1038077"></a>

## UK2Node_LatentGameplayTaskCall::ReallocatePinsDuringReconstruction

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 150 · function

```
void UK2Node_LatentGameplayTaskCall::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 150–159

```
152 Вызывает AllocateDefaultPins()
153 Объявляет — UClass* UseSpawnClass = GetClassToSpawn(&OldPins);
154 Если (UseSpawnClass != nullptr)
156   Вызывает CreatePinsForClass(UseSpawnClass)
158 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-1038078"></a>

## UK2Node_LatentGameplayTaskCall::GetClassPin

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 161 · function

```
UEdGraphPin * UK2Node_LatentGameplayTaskCall::GetClassPin(const TArray<UEdGraphPin * > * InPinsToSearch) const
```

AST · строки 161–176

```
163 Объявляет — const TArray<UEdGraphPin*>* PinsToSearch = InPinsToSearch ? InPinsToSearch : &Pins;
165 Объявляет — UEdGraphPin* Pin = nullptr;
166 Перебор — for (UEdGraphPin* TestPin : *PinsToSearch)
168   Если (TestPin && TestPin->PinName == FK2Node_LatentAbilityCallHelper::ClassPinName)
170     Записывает в Pin значение TestPin
171     Выходит из ближайшего цикла или switch — break;
174 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
175 Возвращает Pin
```

<a id="sym-1038079"></a>

## UK2Node_LatentGameplayTaskCall::GetClassToSpawn

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 178 · function

```
UClass * UK2Node_LatentGameplayTaskCall::GetClassToSpawn(const TArray<UEdGraphPin * > * InPinsToSearch) const
```

AST · строки 178–195

```
180 Объявляет — UClass* UseSpawnClass = nullptr;
181 Объявляет — const TArray<UEdGraphPin*>* PinsToSearch = InPinsToSearch ? InPinsToSearch : &Pins;
183 Объявляет — UEdGraphPin* ClassPin = GetClassPin(PinsToSearch);
184 Если (ClassPin && ClassPin->DefaultObject != nullptr && ClassPin->LinkedTo.Num() == 0)
186   Записывает в UseSpawnClass значение CastChecked<UClass>(ClassPin->DefaultObject)
188 Иначе
188   Если (ClassPin && (1 == ClassPin->LinkedTo.Num()))
190     Объявляет — UEdGraphPin* SourcePin = ClassPin->LinkedTo[0];
191     Записывает в UseSpawnClass значение SourcePin ? Cast<UClass>(SourcePin->PinType.PinSubCategoryObject.Get()) : nullptr
194 Возвращает UseSpawnClass
```

<a id="sym-1038080"></a>

## UK2Node_LatentGameplayTaskCall::CreatePinsForClass

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 197 · function

```
void UK2Node_LatentGameplayTaskCall::CreatePinsForClass(UClass * InClass)
```

AST · строки 197–257

```
199 Вызывает check(InClass != nullptr)
201 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
203 Объявляет — const UObject* const ClassDefaultObject = InClass->GetDefaultObject(false);
205 Вызывает SpawnParamPins.Reset()
210 Объявляет — TArray<FString> IgnorePropertyList;
212 Объявляет — UFunction* ProxyFunction = ProxyFactoryClass->FindFunctionByName(ProxyFactoryFunctionName);
214 Объявляет — const FString& IgnorePropertyListStr = ProxyFunction->GetMetaData(FName(TEXT("HideSpawnParms")));
216 Если (!IgnorePropertyListStr.IsEmpty())
218   Вызывает IgnorePropertyListStr.ParseIntoArray(IgnorePropertyList, TEXT(","), true)
222 Цикл — for (TFieldIterator<FProperty> PropertyIt(InClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
224   Объявляет — FProperty* Property = *PropertyIt;
225   Объявляет — UClass* PropertyClass = Property->GetOwnerChecked<UClass>();
226   Объявляет — const bool bIsDelegate = Property->IsA(FMulticastDelegateProperty::StaticClass());
227   Объявляет — const bool bIsExposedToSpawn = UEdGraphSchema_K2::IsPropertyExposedOnSpawn(Property);
228   Объявляет — const bool bIsSettableExternally = !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance);
230   Если (bIsExposedToSpawn && !Property->HasAnyPropertyFlags(CPF_Parm) && bIsSettableExternally && Property->HasAllPropertyFlags(CPF_BlueprintVisible) && !bIsDelegate && !IgnorePropertyList.Contains(Property->GetName()) && (FindPin(Property->GetFName()) == nullptr) )
240     Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, NAME_None, Property->GetFName());
241     Вызывает check(Pin)
242     Объявляет — const bool bPinGood = K2Schema->ConvertPropertyToPinType(Property, /*out*/ Pin->PinType);
243     Вызывает SpawnParamPins.Add(Pin->PinName)
245     Если (ClassDefaultObject && K2Schema->PinDefaultValueIsEditable(*Pin))
247       Объявляет — FString DefaultValueAsString;
248       Объявляет — const bool bDefaultValueSet = FBlueprintEditorUtils::PropertyValueToString(Property, reinterpret_cast<const uint8*>(ClassDefaultObject), DefaultValueAsString, this);
249       Вызывает check(bDefaultValueSet)
250       Вызывает K2Schema->SetPinAutogeneratedDefaultValue(Pin, DefaultValueAsString)
254     Вызывает K2Schema->ConstructBasicPinTooltip(*Pin, Property->GetToolTipText(), Pin->PinToolTip)
```

<a id="sym-1038081"></a>

## UK2Node_LatentGameplayTaskCall::PinDefaultValueChanged

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 259 · function

```
void UK2Node_LatentGameplayTaskCall::PinDefaultValueChanged(UEdGraphPin * ChangedPin)
```

AST · строки 259–298

```
261 Если (ChangedPin->PinName == FK2Node_LatentAbilityCallHelper::ClassPinName)
263   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
266   Объявляет — TArray<UEdGraphPin*> RemovedPins;
269   Перебор — for (const FName& OldPinReference : SpawnParamPins)
271     Если (UEdGraphPin* OldPin = FindPin(OldPinReference))
273       Если (OldPin->HasAnyConnections())
275         Вызывает RemovedPins.Add(OldPin)
277       Вызывает Pins.Remove(OldPin)
281   Вызывает SpawnParamPins.Reset()
283   Объявляет — UClass* UseSpawnClass = GetClassToSpawn();
284   Если (UseSpawnClass != nullptr)
286     Вызывает CreatePinsForClass(UseSpawnClass)
289   Вызывает RewireOldPinsToNewPins(/* InOldPins = */ RemovedPins, /* InNewPins = */ Pins, /* NewPinToOldPin = */ nullptr)
292   Объявляет — UEdGraph* Graph = GetGraph();
293   Вызывает Graph->NotifyNodeChanged(this)
296   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprint())
```

<a id="sym-1038082"></a>

## UK2Node_LatentGameplayTaskCall::GetResultPin

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 300 · function

```
UEdGraphPin * UK2Node_LatentGameplayTaskCall::GetResultPin() const
```

AST · строки 300–305

```
302 Объявляет — UEdGraphPin* Pin = FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
303 Вызывает check(Pin->Direction == EGPD_Output)
304 Возвращает Pin
```

<a id="sym-1038083"></a>

## UK2Node_LatentGameplayTaskCall::IsSpawnVarPin

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 307 · function

```
bool UK2Node_LatentGameplayTaskCall::IsSpawnVarPin(UEdGraphPin * Pin)
```

AST · строки 307–316

```
309 Возвращает (Pin->Direction == EEdGraphPinDirection::EGPD_Input && Pin->PinName != UEdGraphSchema_K2::PN_Execute && Pin->PinName != UEdGraphSchema_K2::PN_Then && Pin->PinName != UEdGraphSchema_K2::PN_ReturnValue && Pin->PinName != FK2Node_LatentAbilityCallHelper::ClassPinName && Pin->PinName != FK2Node_LatentAbilityCallHelper::WorldContextPinName)
```

<a id="sym-1038084"></a>

## UK2Node_LatentGameplayTaskCall::ValidateActorSpawning

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 318 · function

```
bool UK2Node_LatentGameplayTaskCall::ValidateActorSpawning(class FKismetCompilerContext & CompilerContext,bool bGenerateErrors)
```

AST · строки 318–376

```
320 Объявляет — FName ProxyPrespawnFunctionName = FK2Node_LatentAbilityCallHelper::BeginSpawnFuncName;
321 Объявляет — UFunction* PreSpawnFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPrespawnFunctionName) : nullptr;
323 Объявляет — FName ProxyPostpawnFunctionName = FK2Node_LatentAbilityCallHelper::FinishSpawnFuncName;
324 Объявляет — UFunction* PostSpawnFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPostpawnFunctionName) : nullptr;
326 Объявляет — FName ProxyPrespawnArrayFunctionName = FK2Node_LatentAbilityCallHelper::BeginSpawnArrayFuncName;
327 Объявляет — UFunction* PreSpawnArrayFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPrespawnArrayFunctionName) : nullptr;
329 Объявляет — FName ProxyPostpawnArrayFunctionName = FK2Node_LatentAbilityCallHelper::FinishSpawnArrayFuncName;
330 Объявляет — UFunction* PostSpawnArrayFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPostpawnArrayFunctionName) : nullptr;
332 Объявляет — bool HasClassParameter = GetClassPin() != nullptr;
333 Объявляет — bool HasPreSpawnFunc = PreSpawnFunction != nullptr;
334 Объявляет — bool HasPostSpawnFunc = PostSpawnFunction != nullptr;
335 Объявляет — bool HasPreSpawnArrayFunc = PreSpawnArrayFunction != nullptr;
336 Объявляет — bool HasPostSpawnArrayFunc = PostSpawnArrayFunction != nullptr;
338 Если (HasClassParameter || HasPreSpawnFunc || HasPostSpawnFunc)
341   Если (!HasClassParameter)
343     Если (bGenerateErrors)
345       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingClassParameter", "UK2Node_LatentGameplayTaskCall: Attempting to use ActorSpawning but Proxy Factory Function missing a Class parameter. @@").ToString(), this)
347     Возвращает false
349   Если (!HasPreSpawnFunc)
351     Если (bGenerateErrors)
353       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingBeginSpawningFunc", "UK2Node_LatentGameplayTaskCall: Attempting to use ActorSpawning but Missing a BeginSpawningActor function. @@").ToString(), this)
355     Возвращает false
357   Если (!HasPostSpawnFunc)
359     Если (bGenerateErrors)
361       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFinishSpawningFunc", "UK2Node_LatentGameplayTaskCall: Attempting to use ActorSpawning but Missing a FinishSpawningActor function. @@").ToString(), this)
363     Возвращает false
365   Если ((HasPreSpawnArrayFunc || HasPostSpawnArrayFunc))
367     Если (bGenerateErrors)
369       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SpawnFuncAmbiguous", "UK2Node_LatentGameplayTaskCall: Both ActorSpawning and ActorArraySpawning are at least partially implemented. These are mutually exclusive. @@").ToString(), this)
371     Возвращает false
375 Возвращает true
```

<a id="sym-1038085"></a>

## UK2Node_LatentGameplayTaskCall::ValidateActorArraySpawning

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 378 · function

```
bool UK2Node_LatentGameplayTaskCall::ValidateActorArraySpawning(class FKismetCompilerContext & CompilerContext,bool bGenerateErrors)
```

AST · строки 378–436

```
380 Объявляет — FName ProxyPrespawnFunctionName = FK2Node_LatentAbilityCallHelper::BeginSpawnFuncName;
381 Объявляет — UFunction* PreSpawnFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPrespawnFunctionName) : nullptr;
383 Объявляет — FName ProxyPostpawnFunctionName = FK2Node_LatentAbilityCallHelper::FinishSpawnFuncName;
384 Объявляет — UFunction* PostSpawnFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPostpawnFunctionName) : nullptr;
386 Объявляет — FName ProxyPrespawnArrayFunctionName = FK2Node_LatentAbilityCallHelper::BeginSpawnArrayFuncName;
387 Объявляет — UFunction* PreSpawnArrayFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPrespawnArrayFunctionName) : nullptr;
389 Объявляет — FName ProxyPostpawnArrayFunctionName = FK2Node_LatentAbilityCallHelper::FinishSpawnArrayFuncName;
390 Объявляет — UFunction* PostSpawnArrayFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPostpawnArrayFunctionName) : nullptr;
392 Объявляет — bool HasClassParameter = GetClassToSpawn() != nullptr;
393 Объявляет — bool HasPreSpawnFunc = PreSpawnFunction != nullptr;
394 Объявляет — bool HasPostSpawnFunc = PostSpawnFunction != nullptr;
395 Объявляет — bool HasPreSpawnArrayFunc = PreSpawnArrayFunction != nullptr;
396 Объявляет — bool HasPostSpawnArrayFunc = PostSpawnArrayFunction != nullptr;
398 Если (HasClassParameter || HasPreSpawnFunc || HasPostSpawnFunc || HasPreSpawnArrayFunc || HasPostSpawnArrayFunc)
401   Если (!HasClassParameter)
403     Если (bGenerateErrors)
405       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingClassParameter", "UK2Node_LatentGameplayTaskCall: Attempting to use ActorSpawning but Proxy Factory Function missing a Class parameter. @@").ToString(), this)
407     Возвращает false
409   Если (!HasPreSpawnArrayFunc)
411     Если (bGenerateErrors)
413       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingBeginSpawningArrayFunc", "UK2Node_LatentGameplayTaskCall: Attempting to use ActorArraySpawning but Missing a BeginSpawningActorArray function. @@").ToString(), this)
415     Возвращает false
417   Если (!HasPostSpawnArrayFunc)
419     Если (bGenerateErrors)
421       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFinishSpawningArrayFunc", "UK2Node_LatentGameplayTaskCall: Attempting to use ActorArraySpawning but Missing a FinishSpawningActorArray function. @@").ToString(), this)
423     Возвращает false
425   Если (HasPreSpawnFunc || HasPostSpawnFunc)
427     Если (bGenerateErrors)
429       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SpawnFuncAmbiguous", "UK2Node_LatentGameplayTaskCall: Both ActorSpawning and ActorArraySpawning are at least partially implemented. These are mutually exclusive. @@").ToString(), this)
431     Возвращает false
435 Возвращает true
```

<a id="sym-1038086"></a>

## UK2Node_LatentGameplayTaskCall::ConnectSpawnProperties

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 438 · function

```
bool UK2Node_LatentGameplayTaskCall::ConnectSpawnProperties(UClass * ClassToSpawn,const UEdGraphSchema_K2 * Schema,class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * & LastThenPin,UEdGraphPin * SpawnedActorReturnPin)
```

AST · строки 438–545

```
440 Объявляет — bool bIsErrorFree = true;
441 Перебор — for (const FName& OldPinReference : SpawnParamPins)
443   Объявляет — UEdGraphPin* SpawnVarPin = FindPin(OldPinReference);
444   Если (!SpawnVarPin)
446     Переходит к следующей итерации — continue;
449   Объявляет — const bool bHasDefaultValue = !SpawnVarPin->DefaultValue.IsEmpty() || !SpawnVarPin->DefaultTextValue.IsEmpty() || SpawnVarPin->DefaultObject;
450   Если (SpawnVarPin->LinkedTo.Num() > 0 || bHasDefaultValue)
452     Если (SpawnVarPin->LinkedTo.Num() == 0)
454       Объявляет — FProperty* Property = FindFProperty<FProperty>(ClassToSpawn, SpawnVarPin->PinName);
457       Если (!Property)
459         Переходит к следующей итерации — continue;
463       Если (ClassToSpawn->GetDefaultObject(false) != nullptr)
467         Объявляет — FString DefaultValueAsString;
468         Вызывает FBlueprintEditorUtils::PropertyValueToString(Property, (uint8*)ClassToSpawn->GetDefaultObject(false), DefaultValueAsString, this)
469         Если (DefaultValueAsString == SpawnVarPin->DefaultValue)
471           Переходит к следующей итерации — continue;
477     Объявляет — UFunction* SetByNameFunction = Schema->FindSetVariableByNameFunction(SpawnVarPin->PinType);
478     Если (SetByNameFunction)
480       Объявляет — UK2Node_CallFunction* SetVarNode = nullptr;
481       Если (SpawnVarPin->PinType.IsArray())
483         Записывает в SetVarNode значение CompilerContext.SpawnIntermediateNode<UK2Node_CallArrayFunction>(this, SourceGraph)
485       Иначе
487         Записывает в SetVarNode значение CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph)
489       Вызывает SetVarNode->SetFromFunction(SetByNameFunction)
490       Вызывает SetVarNode->AllocateDefaultPins()
493       Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, SetVarNode->GetExecPin())
494       Записывает в LastThenPin значение SetVarNode->GetThenPin()
496       Объявляет — static const FName ObjectParamName(TEXT("Object"));
497       Объявляет — static const FName ValueParamName(TEXT("Value"));
498       Объявляет — static const FName PropertyNameParamName(TEXT("PropertyName"));
501       Объявляет — UEdGraphPin* ObjectPin = SetVarNode->FindPinChecked(ObjectParamName);
502       Вызывает SpawnedActorReturnPin->MakeLinkTo(ObjectPin)
505       Объявляет — UEdGraphPin* PropertyNamePin = SetVarNode->FindPinChecked(PropertyNameParamName);
506       Записывает в PropertyNamePin->DefaultValue значение SpawnVarPin->PinName.ToString()
508       Объявляет — UEdGraphPin* ValuePin = SetVarNode->FindPinChecked(ValueParamName);
509       Если (SpawnVarPin->LinkedTo.Num() == 0 && SpawnVarPin->DefaultValue != FString() && SpawnVarPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Byte && SpawnVarPin->PinType.PinSubCategoryObject.IsValid() && SpawnVarPin->PinType.PinSubCategoryObject->IsA<UEnum>())
516         Объявляет — UK2Node_EnumLiteral* EnumLiteralNode = CompilerContext.SpawnIntermediateNode<UK2Node_EnumLiteral>(this, SourceGraph);
517         Записывает в EnumLiteralNode->Enum значение CastChecked<UEnum>(SpawnVarPin->PinType.PinSubCategoryObject.Get())
518         Вызывает EnumLiteralNode->AllocateDefaultPins()
519         Вызывает EnumLiteralNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue)->MakeLinkTo(ValuePin)
521         Объявляет — UEdGraphPin* InPin = EnumLiteralNode->FindPinChecked(UK2Node_EnumLiteral::GetEnumInputPinName());
522         Записывает в InPin->DefaultValue значение SpawnVarPin->DefaultValue
524       Иначе
527         Если (SpawnVarPin->PinType.IsArray() == false && SpawnVarPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && SpawnVarPin->LinkedTo.Num() == 0)
529           Записывает в ValuePin->PinType.PinCategory значение SpawnVarPin->PinType.PinCategory
530           Записывает в ValuePin->PinType.PinSubCategory значение SpawnVarPin->PinType.PinSubCategory
531           Записывает в ValuePin->PinType.PinSubCategoryObject значение SpawnVarPin->PinType.PinSubCategoryObject
532           Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnVarPin, *ValuePin)
534         Иначе
537           Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnVarPin, *ValuePin)
538           Вызывает SetVarNode->PinConnectionListChanged(ValuePin)
544 Возвращает bIsErrorFree
```

<a id="sym-1038087"></a>

## UK2Node_LatentGameplayTaskCall::ExpandNode

Source/Editor/GameplayTasksEditor/Private/K2Node_LatentGameplayTaskCall.cpp, строка 565 · function

```
void UK2Node_LatentGameplayTaskCall::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 565–939

```
567 Объявляет — bool bValidatedActorSpawn = ValidateActorSpawning(CompilerContext, false);
568 Объявляет — bool bValidatedActorArraySpawn = ValidateActorArraySpawning(CompilerContext, false);
570 Объявляет — UEdGraphPin* ClassPin = GetClassPin();
571 Если (ClassPin == nullptr)
574   Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
575   Завершает вызов без значения
578 Вызывает UK2Node::ExpandNode(CompilerContext, SourceGraph)
580 Если (!bValidatedActorSpawn && !bValidatedActorArraySpawn)
582   Вызывает ValidateActorSpawning(CompilerContext, true)
583   Вызывает ValidateActorArraySpawning(CompilerContext, true)
586 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
587 Вызывает check(SourceGraph && Schema)
588 Объявляет — bool bIsErrorFree = true;
594 Объявляет — UK2Node_CallFunction* const CallCreateProxyObjectNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
595 Вызывает CallCreateProxyObjectNode->FunctionReference.SetExternalMember(ProxyFactoryFunctionName, ProxyFactoryClass)
596 Вызывает CallCreateProxyObjectNode->AllocateDefaultPins()
597 Обновляет bIsErrorFree операцией &= с CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UEdGraphSchema_K2::PN_Execute), *CallCreateProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute)).CanSafeConnect()
598 Перебор — for (UEdGraphPin* CurrentPin : Pins)
600   Если (FBaseAsyncTaskHelper::ValidDataPin(CurrentPin, EGPD_Input))
602     Объявляет — UEdGraphPin* DestPin = CallCreateProxyObjectNode->FindPin(CurrentPin->PinName);
605     Если (DestPin)
607       Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*CurrentPin, *DestPin).CanSafeConnect()
612 Обновляет bIsErrorFree операцией &= с ExpandDefaultToSelfPin(CompilerContext, SourceGraph, CallCreateProxyObjectNode)
615 Объявляет — UEdGraphPin* const ProxyObjectPin = CallCreateProxyObjectNode->GetReturnValuePin();
616 Вызывает check(ProxyObjectPin)
617 Объявляет — UEdGraphPin* OutputAsyncTaskProxy = FindPinChecked(FBaseAsyncTaskHelper::GetAsyncTaskProxyName());
618 Обновляет bIsErrorFree операцией &= с CompilerContext.MovePinLinksToIntermediate(*OutputAsyncTaskProxy, *ProxyObjectPin).CanSafeConnect()
623 Объявляет — TArray<FBaseAsyncTaskHelper::FOutputPinAndLocalVariable> VariableOutputs;
624 Перебор — for (UEdGraphPin* CurrentPin : Pins)
626   Если ((OutputAsyncTaskProxy != CurrentPin) && FBaseAsyncTaskHelper::ValidDataPin(CurrentPin, EGPD_Output))
628     Объявляет — const FEdGraphPinType& PinType = CurrentPin->PinType;
629     Объявляет — UK2Node_TemporaryVariable* TempVarOutput = CompilerContext.SpawnInternalVariable( this, PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject.Get(), PinType.ContainerType, PinType.PinValueType);
631     Обновляет bIsErrorFree операцией &= с TempVarOutput->GetVariablePin() && CompilerContext.MovePinLinksToIntermediate(*CurrentPin, *TempVarOutput->GetVariablePin()).CanSafeConnect()
632     Вызывает VariableOutputs.Add(FBaseAsyncTaskHelper::FOutputPinAndLocalVariable(CurrentPin, TempVarOutput))
639 Объявляет — UEdGraphPin* LastThenPin = CallCreateProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Then);
641 Объявляет — UK2Node_CallFunction* IsValidFuncNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
642 Объявляет — const FName IsValidFuncName = GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, IsValid);
643 Вызывает IsValidFuncNode->FunctionReference.SetExternalMember(IsValidFuncName, UKismetSystemLibrary::StaticClass())
644 Вызывает IsValidFuncNode->AllocateDefaultPins()
645 Объявляет — UEdGraphPin* IsValidInputPin = IsValidFuncNode->FindPinChecked(TEXT("Object"));
647 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ProxyObjectPin, IsValidInputPin)
649 Объявляет — UK2Node_IfThenElse* ValidateProxyNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
650 Вызывает ValidateProxyNode->AllocateDefaultPins()
651 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IsValidFuncNode->GetReturnValuePin(), ValidateProxyNode->GetConditionPin())
653 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, ValidateProxyNode->GetExecPin())
654 Записывает в LastThenPin значение ValidateProxyNode->GetThenPin()
656 Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropertyIt(ProxyClass); PropertyIt && bIsErrorFree; ++PropertyIt)
658   Объявляет — UEdGraphPin* LastActivatedThenPin = nullptr;
659   Обновляет bIsErrorFree операцией &= с FBaseAsyncTaskHelper::HandleDelegateImplementation(*PropertyIt, VariableOutputs, ProxyObjectPin, LastThenPin, LastActivatedThenPin, this, SourceGraph, CompilerContext)
662 Если (CallCreateProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Then) == LastThenPin)
664   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingDelegateProperties", "BaseAsyncTask: Proxy has no delegates defined. @@").ToString(), this)
665   Завершает вызов без значения
673 Объявляет — FName ProxyPrespawnFunctionName = bValidatedActorArraySpawn ? FK2Node_LatentAbilityCallHelper::BeginSpawnArrayFuncName : FK2Node_LatentAbilityCallHelper::BeginSpawnFuncName;
674 Объявляет — UFunction* PreSpawnFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPrespawnFunctionName) : nullptr;
676 Объявляет — FName ProxyPostpawnFunctionName = bValidatedActorArraySpawn ? FK2Node_LatentAbilityCallHelper::FinishSpawnArrayFuncName : FK2Node_LatentAbilityCallHelper::FinishSpawnFuncName;
677 Объявляет — UFunction* PostSpawnFunction = ProxyFactoryClass ? ProxyFactoryClass->FindFunctionByName(ProxyPostpawnFunctionName) : nullptr;
679 Если (PreSpawnFunction == nullptr)
681   Если (bValidatedActorArraySpawn)
683     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingBeginSpawningActorArrayFunction", "AbilityTask: Proxy is missing BeginSpawningActorArray native function. @@").ToString(), this)
685   Иначе
687     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingBeginSpawningActorFunction", "AbilityTask: Proxy is missing BeginSpawningActor native function. @@").ToString(), this)
689   Завершает вызов без значения
692 Если (PostSpawnFunction == nullptr)
694   Если (bValidatedActorArraySpawn)
696     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFinishSpawningActorArrayFunction", "AbilityTask: Proxy is missing FinishSpawningActorArray native function. @@").ToString(), this)
698   Иначе
700     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFinishSpawningActorFunction", "AbilityTask: Proxy is missing FinishSpawningActor native function. @@").ToString(), this)
702   Завершает вызов без значения
706 Объявляет — UK2Node_CallFunction* const CallPrespawnProxyObjectNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
707 Вызывает CallPrespawnProxyObjectNode->FunctionReference.SetExternalMember(ProxyPrespawnFunctionName, ProxyClass)
708 Вызывает CallPrespawnProxyObjectNode->AllocateDefaultPins()
711 Объявляет — UEdGraphPin* PrespawnCallSelfPin = Schema->FindSelfPin(*CallPrespawnProxyObjectNode, EGPD_Input);
712 Вызывает check(PrespawnCallSelfPin)
714 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ProxyObjectPin, PrespawnCallSelfPin)
717 Перебор — for (UEdGraphPin* CurrentPin : Pins)
719   Если (FBaseAsyncTaskHelper::ValidDataPin(CurrentPin, EGPD_Input))
721     Объявляет — UEdGraphPin* DestPin = CallPrespawnProxyObjectNode->FindPin(CurrentPin->PinName);
722     Если (DestPin)
724       Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*CurrentPin, *DestPin).CanSafeConnect()
730 Объявляет — UEdGraphPin* PrespawnExecPin = CallPrespawnProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute);
731 Объявляет — UEdGraphPin* PrespawnThenPin = CallPrespawnProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Then);
732 Объявляет — UEdGraphPin* PrespawnReturnPin = CallPrespawnProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
733 Объявляет — UEdGraphPin* SpawnedActorReturnPin = CallPrespawnProxyObjectNode->FindPinChecked(FK2Node_LatentAbilityCallHelper::SpawnedActorPinName);
735 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, PrespawnExecPin)
737 Записывает в LastThenPin значение PrespawnThenPin
743 Объявляет — UK2Node_IfThenElse* BranchNode = SourceGraph->CreateIntermediateNode<UK2Node_IfThenElse>();
744 Вызывает BranchNode->AllocateDefaultPins()
745 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(BranchNode, this)
748 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(PrespawnReturnPin, BranchNode->GetConditionPin())
751 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, BranchNode->GetExecPin())
753 Объявляет — UEdGraphPin* BranchElsePin = BranchNode->GetElsePin();
755 Записывает в LastThenPin значение BranchNode->GetThenPin()
757 Объявляет — UClass* ClassToSpawn = GetClassToSpawn();
758 Если (bValidatedActorArraySpawn && ClassToSpawn)
761   Объявляет — UK2Node_IfThenElse* Branch = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
762   Вызывает Branch->AllocateDefaultPins()
765   Объявляет — UK2Node_TemporaryVariable* IteratorVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
766   Записывает в IteratorVar->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Int
767   Вызывает IteratorVar->AllocateDefaultPins()
770   Объявляет — UK2Node_AssignmentStatement* IteratorInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
771   Вызывает IteratorInitialize->AllocateDefaultPins()
772   Записывает в IteratorInitialize->GetValuePin()->DefaultValue значение TEXT("0")
775   Объявляет — UK2Node_AssignmentStatement* IteratorAssign = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
776   Вызывает IteratorAssign->AllocateDefaultPins()
779   Объявляет — UK2Node_CallFunction* Increment = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
780   Вызывает Increment->SetFromFunction(UKismetMathLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, Add_IntInt)))
781   Вызывает Increment->AllocateDefaultPins()
782   Записывает в Increment->FindPinChecked(TEXT("B"))->DefaultValue значение TEXT("1")
785   Объявляет — UK2Node_CallArrayFunction* ArrayLength = CompilerContext.SpawnIntermediateNode<UK2Node_CallArrayFunction>(this, SourceGraph);
786   Вызывает ArrayLength->SetFromFunction(UKismetArrayLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetArrayLibrary, Array_Length)))
787   Вызывает ArrayLength->AllocateDefaultPins()
790   Объявляет — UK2Node_CallArrayFunction* GetElement = CompilerContext.SpawnIntermediateNode<UK2Node_CallArrayFunction>(this, SourceGraph);
791   Вызывает GetElement->SetFromFunction(UKismetArrayLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetArrayLibrary, Array_Get)))
792   Вызывает GetElement->AllocateDefaultPins()
795   Объявляет — UK2Node_CallFunction* Condition = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
796   Вызывает Condition->SetFromFunction(UKismetMathLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, Less_IntInt)))
797   Вызывает Condition->AllocateDefaultPins()
800   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, IteratorInitialize->GetExecPin())
801   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorVar->GetVariablePin(), IteratorInitialize->GetVariablePin())
802   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorInitialize->GetThenPin(), Branch->GetExecPin())
803   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(SpawnedActorReturnPin, ArrayLength->GetTargetArrayPin())
804   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(Condition->GetReturnValuePin(), Branch->GetConditionPin())
805   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorVar->GetVariablePin(), Condition->FindPinChecked(TEXT("A")))
806   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ArrayLength->FindPin(UEdGraphSchema_K2::PN_ReturnValue), Condition->FindPinChecked(TEXT("B")))
809   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorVar->GetVariablePin(), Increment->FindPinChecked(TEXT("A")))
810   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorVar->GetVariablePin(), IteratorAssign->GetVariablePin())
811   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(Increment->GetReturnValuePin(), IteratorAssign->GetValuePin())
812   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorAssign->GetThenPin(), Branch->GetExecPin())
815   Записывает в LastThenPin значение Branch->GetThenPin()
816   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(SpawnedActorReturnPin, GetElement->GetTargetArrayPin())
817   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IteratorVar->GetVariablePin(), GetElement->FindPinChecked(UEdGraphSchema_K2::PN_Index))
818   Обновляет bIsErrorFree операцией &= с ConnectSpawnProperties(ClassToSpawn, Schema, CompilerContext, SourceGraph, LastThenPin, GetElement->FindPinChecked(UEdGraphSchema_K2::PN_Item))
819   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, IteratorAssign->GetExecPin())
822   Записывает в LastThenPin значение Branch->GetElsePin()
830 Если (bValidatedActorSpawn && ClassToSpawn)
832   Обновляет bIsErrorFree операцией &= с ConnectSpawnProperties(ClassToSpawn, Schema, CompilerContext, SourceGraph, LastThenPin, SpawnedActorReturnPin)
839 Объявляет — UK2Node_CallFunction* const CallPostSpawnnProxyObjectNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
840 Вызывает CallPostSpawnnProxyObjectNode->FunctionReference.SetExternalMember(ProxyPostpawnFunctionName, ProxyClass)
841 Вызывает CallPostSpawnnProxyObjectNode->AllocateDefaultPins()
844 Объявляет — UEdGraphPin* PostspawnCallSelfPin = Schema->FindSelfPin(*CallPostSpawnnProxyObjectNode, EGPD_Input);
845 Вызывает check(PostspawnCallSelfPin)
847 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ProxyObjectPin, PostspawnCallSelfPin)
850 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, CallPostSpawnnProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute))
853 Перебор — for (UEdGraphPin* CurrentPin : Pins)
855   Если (FBaseAsyncTaskHelper::ValidDataPin(CurrentPin, EGPD_Input))
857     Объявляет — UEdGraphPin* DestPin = CallPostSpawnnProxyObjectNode->FindPin(CurrentPin->PinName);
858     Если (DestPin)
860       Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*CurrentPin, *DestPin).CanSafeConnect()
866 Объявляет — UEdGraphPin* InSpawnedActorPin = CallPostSpawnnProxyObjectNode->FindPin(TEXT("SpawnedActor"));
867 Если (InSpawnedActorPin == nullptr)
869   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSpawnedActorInputPin", "AbilityTask: Proxy is missing SpawnedActor input pin in FinishSpawningActor. @@").ToString(), this)
870   Завершает вызов без значения
873 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(SpawnedActorReturnPin, InSpawnedActorPin)
875 Записывает в LastThenPin значение CallPostSpawnnProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Then)
881 Объявляет — UK2Node_IfThenElse* ProxyActivateValidateProxyNode = nullptr;
883 Если (ProxyActivateFunctionName != NAME_None)
886   Объявляет — UK2Node_CallFunction* ProxyActivateIsValidFuncNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
887   Вызывает ProxyActivateIsValidFuncNode->FunctionReference.SetExternalMember(IsValidFuncName, UKismetSystemLibrary::StaticClass())
888   Вызывает ProxyActivateIsValidFuncNode->AllocateDefaultPins()
889   Объявляет — UEdGraphPin* ProxyActivateIsValidInputPin = ProxyActivateIsValidFuncNode->FindPinChecked(TEXT("Object"));
891   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ProxyObjectPin, ProxyActivateIsValidInputPin)
893   Записывает в ProxyActivateValidateProxyNode значение CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph)
894   Вызывает ProxyActivateValidateProxyNode->AllocateDefaultPins()
895   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ProxyActivateIsValidFuncNode->GetReturnValuePin(), ProxyActivateValidateProxyNode->GetConditionPin())
897   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, ProxyActivateValidateProxyNode->GetExecPin())
898   Записывает в LastThenPin значение ProxyActivateValidateProxyNode->GetThenPin()
901   Объявляет — UK2Node_CallFunction* const CallActivateProxyObjectNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
902   Вызывает CallActivateProxyObjectNode->FunctionReference.SetExternalMember(ProxyActivateFunctionName, ProxyClass)
903   Вызывает CallActivateProxyObjectNode->AllocateDefaultPins()
906   Объявляет — UEdGraphPin* ActivateCallSelfPin = Schema->FindSelfPin(*CallActivateProxyObjectNode, EGPD_Input);
907   Вызывает check(ActivateCallSelfPin)
909   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(ProxyObjectPin, ActivateCallSelfPin)
912   Объявляет — UEdGraphPin* ActivateExecPin = CallActivateProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute);
913   Объявляет — UEdGraphPin* ActivateThenPin = CallActivateProxyObjectNode->FindPinChecked(UEdGraphSchema_K2::PN_Then);
915   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, ActivateExecPin)
917   Записывает в LastThenPin значение ActivateThenPin
924 Обновляет bIsErrorFree операцией &= с CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UEdGraphSchema_K2::PN_Then), *LastThenPin).CanSafeConnect()
925 Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*LastThenPin, *BranchElsePin).CanSafeConnect()
926 Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*LastThenPin, *ValidateProxyNode->GetElsePin()).CanSafeConnect()
927 Если (ProxyActivateValidateProxyNode)
929   Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*LastThenPin, *ProxyActivateValidateProxyNode->GetElsePin()).CanSafeConnect()
932 Если (!bIsErrorFree)
934   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InternalConnectionError", "BaseAsyncTask: Internal connection error. @@").ToString(), this)
938 Вызывает BreakAllNodeLinks()
```

<a id="sym-1038088"></a>

## IGameplayTasksEditorModule::Get

Source/Editor/GameplayTasksEditor/Public/GameplayTasksEditorModule.h, строка 23 · function

```
IGameplayTasksEditorModule & IGameplayTasksEditorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IGameplayTasksEditorModule >("GameplayTasksEditor")
```

<a id="sym-1038089"></a>

## IGameplayTasksEditorModule::IsAvailable

Source/Editor/GameplayTasksEditor/Public/GameplayTasksEditorModule.h, строка 33 · function

```
bool IGameplayTasksEditorModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded( "GameplayTasksEditor" )
```

<a id="sym-1038090"></a>

## FKismetConnectionDrawingPolicy::FKismetConnectionDrawingPolicy

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 45 · function

```
FKismetConnectionDrawingPolicy::FKismetConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 45–82

```
46 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
50 Записывает в ArrowImage значение nullptr
51 Записывает в ArrowRadius значение FVector2f::ZeroVector
54 Если (GetDefault<UBlueprintEditorSettings>()->bDrawMidpointArrowsInBlueprints)
56   Записывает в MidpointImage значение FAppStyle::GetBrush( TEXT("Graph.Arrow") )
57   Записывает в MidpointRadius значение MidpointImage->ImageSize * ZoomFactor * 0.5f
61 Записывает в AttackColor значение Settings->TraceAttackColor
62 Записывает в SustainColor значение Settings->TraceSustainColor
63 Записывает в ReleaseColor значение Settings->TraceReleaseColor
65 Записывает в AttackWireThickness значение Settings->TraceAttackWireThickness
66 Записывает в SustainWireThickness значение Settings->TraceSustainWireThickness
67 Записывает в ReleaseWireThickness значение Settings->TraceReleaseWireThickness
68 Записывает в DefaultDataWireThickness значение Settings->DefaultDataWireThickness
69 Записывает в DefaultExecutionWireThickness значение Settings->DefaultExecutionWireThickness
71 Записывает в TracePositionBonusPeriod значение Settings->TracePositionBonusPeriod
72 Записывает в TracePositionExponent значение Settings->TracePositionExponent
73 Записывает в AttackHoldPeriod значение Settings->TraceAttackHoldPeriod
74 Записывает в DecayPeriod значение Settings->TraceDecayPeriod
75 Записывает в DecayExponent значение Settings->TraceDecayExponent
76 Записывает в SustainHoldPeriod значение Settings->TraceSustainHoldPeriod
77 Записывает в ReleasePeriod значение Settings->TraceReleasePeriod
78 Записывает в ReleaseExponent значение Settings->TraceReleaseExponent
80 Записывает в CurrentTime значение 0.0
81 Записывает в LatestTimeDiscovered значение 0.0
```

<a id="sym-1038091"></a>

## FKismetConnectionDrawingPolicy::Draw

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 84 · function

```
void FKismetConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 84–91

```
87 Вызывает BuildExecutionRoadmap()
90 Вызывает FConnectionDrawingPolicy::Draw(InPinGeometries, ArrangedNodes)
```

<a id="sym-1038092"></a>

## FKismetConnectionDrawingPolicy::GetTargetBlueprint

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 93 · function

```
UBlueprint * FKismetConnectionDrawingPolicy::GetTargetBlueprint() const
```

AST · строки 93–129

```
96 Если (UBlueprint* TargetBP = FBlueprintEditorUtils::FindBlueprintForGraph(GraphObj))
99   Если (TargetBP->BlueprintType == BPTYPE_MacroLibrary)
102     Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
103     Цикл — for (int32 i = TraceStack.Num() - 1; i >= 0 && !TargetBP->GetObjectBeingDebugged(); --i)
105       Объявляет — const FKismetTraceSample& Sample = TraceStack(i);
106       Если (UObject* TestObject = Sample.Context.Get())
108         Если (UBlueprintGeneratedClass* TargetClass = Cast<UBlueprintGeneratedClass>(TestObject->GetClass()))
111           Объявляет — const FBlueprintDebugData& DebugData = TargetClass->GetDebugData();
112           Если (UEdGraphNode* Node = DebugData.FindSourceNodeFromCodeLocation(Sample.Function.Get(), Sample.Offset, /*bAllowImpreciseHit=*/ false))
114             Если (GraphObj == Node->GetGraph())
117               Записывает в TargetBP значение CastChecked<UBlueprint>(TargetClass->ClassGeneratedBy)
125   Возвращает TargetBP
128 Возвращает nullptr
```

<a id="sym-1038093"></a>

## FKismetConnectionDrawingPolicy::CanBuildRoadmap

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 131 · function

```
bool FKismetConnectionDrawingPolicy::CanBuildRoadmap(UBlueprint * TargetBP) const
```

AST · строки 131–135

```
133 Объявляет — UObject* ActiveObject = GetObjectBeingDebugged(TargetBP);
134 Возвращает ActiveObject != nullptr
```

<a id="sym-1038094"></a>

## FKismetConnectionDrawingPolicy::CanBuildRoadmap

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 137 · function

```
bool FKismetConnectionDrawingPolicy::CanBuildRoadmap() const
```

AST · строки 137–140

```
139 Возвращает CanBuildRoadmap(GetTargetBlueprint())
```

<a id="sym-1038095"></a>

## FKismetConnectionDrawingPolicy::BuildExecutionRoadmap

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 142 · function

```
void FKismetConnectionDrawingPolicy::BuildExecutionRoadmap()
```

AST · строки 142–285

```
144 Записывает в LatestTimeDiscovered значение 0.0
146 Объявляет — UBlueprint* TargetBP = GetTargetBlueprint();
149 Если (!CanBuildRoadmap(TargetBP))
151   Завершает вызов без значения
154 Объявляет — UObject* ActiveObject = GetObjectBeingDebugged(TargetBP);
155 Вызывает check(ActiveObject)
157 Объявляет — TArray<UEdGraphNode*> SequentialNodesInGraph;
158 Объявляет — TArray<double> SequentialNodeTimes;
159 Объявляет — TArray<UEdGraphPin*> SequentialExecPinsInGraph;
162 Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
164 Объявляет — UBlueprintGeneratedClass* TargetClass = Cast<UBlueprintGeneratedClass>(TargetBP->GeneratedClass);
165 Объявляет — FBlueprintDebugData& DebugData = TargetClass->GetDebugData();
167 Цикл — for (int32 i = 0; i < TraceStack.Num(); ++i)
169   Объявляет — const FKismetTraceSample& Sample = TraceStack(i);
171   Если (UObject* TestObject = Sample.Context.Get())
173     Если (TestObject == ActiveObject)
175       Объявляет — UEdGraphPin* AssociatedPin = DebugData.FindSourcePinFromCodeLocation(Sample.Function.Get(), Sample.Offset);
177       Если (UEdGraphNode* Node = DebugData.FindSourceNodeFromCodeLocation(Sample.Function.Get(), Sample.Offset, /*bAllowImpreciseHit=*/ false))
179         Если (GraphObj == Node->GetGraph())
181           Вызывает SequentialNodesInGraph.Add(Node)
182           Вызывает SequentialNodeTimes.Add(Sample.ObservationTime)
183           Вызывает SequentialExecPinsInGraph.Add(AssociatedPin)
185         Иначе
185           Если (const TArray<TWeakObjectPtr<UEdGraphNode> >* ExpansionSourceNodes = DebugData.FindExpansionSourceNodesFromCodeLocation(Sample.Function.Get(), Sample.Offset))
188             Перебор — for (TWeakObjectPtr<UEdGraphNode> ExpansionSourceNodePtr : *ExpansionSourceNodes)
190               Если (UEdGraphNode* TunnelInstanceNode = ExpansionSourceNodePtr.Get())
192                 Если (GraphObj == TunnelInstanceNode->GetGraph())
194                   Вызывает SequentialNodesInGraph.Add(TunnelInstanceNode)
195                   Вызывает SequentialNodeTimes.Add(Sample.ObservationTime)
196                   Вызывает SequentialExecPinsInGraph.Add(AssociatedPin)
198                   Выходит из ближайшего цикла или switch — break;
210 Объявляет — const float InvNumNodes = 1.0f / (float)SequentialNodeTimes.Num();
211 Цикл — for (int32 i = 0; i < SequentialNodesInGraph.Num(); ++i)
213   Объявляет — double& ObservationTime = SequentialNodeTimes[i];
215   Объявляет — const float PositionRatio = static_cast<float>(SequentialNodeTimes.Num() - i) * InvNumNodes;
216   Объявляет — const float PositionBonus = FMath::Pow(PositionRatio, TracePositionExponent) * TracePositionBonusPeriod;
217   Обновляет ObservationTime операцией += с PositionBonus
219   Записывает в LatestTimeDiscovered значение FMath::Max<double>(LatestTimeDiscovered, ObservationTime)
222 Объявляет — UEdGraphPin* LastExecPin = NULL;
226 Цикл — for (int32 i = SequentialNodesInGraph.Num() - 1; i >= 1; --i)
228   Объявляет — UEdGraphNode* CurNode = SequentialNodesInGraph[i];
229   Объявляет — UEdGraphNode* NextNode = SequentialNodesInGraph[i-1];
235   Если (UEdGraphPin* AssociatedPin = SequentialExecPinsInGraph[i])
237     Записывает в LastExecPin значение AssociatedPin
241   Если (CurNode != NextNode)
244     Если (LastExecPin != NULL)
247       Объявляет — double NextNodeTime = SequentialNodeTimes[i-1];
249       Объявляет — FExecPairingMap& ExecPaths = PredecessorPins.FindOrAdd(NextNode);
250       Объявляет — FTimePair& ExecTiming = ExecPaths.FindOrAdd(LastExecPin);
256       Если (ExecTiming.ThisExecTime < NextNodeTime)
258         Объявляет — double CurNodeTime = SequentialNodeTimes[i];
259         Записывает в ExecTiming.ThisExecTime значение NextNodeTime
260         Записывает в ExecTiming.PredExecTime значение CurNodeTime
266     Иначе
266       Если (AreNodesGraphicallySequential(CurNode, NextNode))
270         Вызывает UE_LOGF(LogConnectionDrawingPolicy, Verbose, "Looks like a wire-trace was not injected before the jump from '%ls' to '%ls'.", *CurNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString(), *NextNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString())
276     Записывает в LastExecPin значение NULL
283 Объявляет — const double MaxTimeAhead = FMath::Min(FApp::GetCurrentTime() + 2*TracePositionBonusPeriod, LatestTimeDiscovered);
284 Записывает в CurrentTime значение FMath::Max(FApp::GetCurrentTime(), MaxTimeAhead)
```

<a id="sym-1038096"></a>

## FKismetConnectionDrawingPolicy::CalculateEnvelopeAlphas

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 287 · function

```
void FKismetConnectionDrawingPolicy::CalculateEnvelopeAlphas(double ExecutionTime,float & AttackAlpha,float & SustainAlpha) const
```

AST · строки 287–304

```
289 Объявляет — const float DeltaTime = (float)(CurrentTime - ExecutionTime);
292 Объявляет — const float UnclampedDecayRatio = 1.0f - ((DeltaTime - AttackHoldPeriod) / DecayPeriod);
293 Объявляет — const float ClampedDecayRatio = FMath::Clamp<float>(UnclampedDecayRatio, 0.0f, 1.0f);
294 Записывает в AttackAlpha значение FMath::Pow(ClampedDecayRatio, DecayExponent)
298 Объявляет — const float SustainEndTime = AttackHoldPeriod + DecayPeriod + SustainHoldPeriod;
300 Объявляет — const float UnclampedReleaseRatio = 1.0f - ((DeltaTime - SustainEndTime) / ReleasePeriod);
301 Объявляет — const float ClampedReleaseRatio = FMath::Clamp<float>(UnclampedReleaseRatio, 0.0f, 1.0f);
302 Записывает в SustainAlpha значение FMath::Pow(ClampedReleaseRatio, ReleaseExponent)
```

<a id="sym-1038097"></a>

## FKismetConnectionDrawingPolicy::TreatWireAsExecutionPin

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 306 · function

```
bool FKismetConnectionDrawingPolicy::TreatWireAsExecutionPin(UEdGraphPin * InputPin,UEdGraphPin * OutputPin) const
```

AST · строки 306–311

```
308 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
310 Возвращает (InputPin != NULL) && (Schema->IsExecPin(*OutputPin))
```

<a id="sym-1038098"></a>

## FKismetConnectionDrawingPolicy::AreNodesGraphicallySequential

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 313 · function

```
bool FKismetConnectionDrawingPolicy::AreNodesGraphicallySequential(UEdGraphNode * InputNode,UEdGraphNode * OutputNode) const
```

AST · строки 313–337

```
315 Перебор — for (UEdGraphPin* Pin : InputNode->Pins)
317   Если (Pin->Direction != EGPD_Output)
319     Переходит к следующей итерации — continue;
322   Перебор — for (UEdGraphPin* Connection : Pin->LinkedTo)
324     Если (!TreatWireAsExecutionPin(Pin, Connection))
326       Переходит к следующей итерации — continue;
329     Если (Connection->GetOwningNode() == OutputNode)
331       Возвращает true
336 Возвращает false
```

<a id="sym-1038099"></a>

## FKismetConnectionDrawingPolicy::DetermineStyleOfExecWire

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 339 · function

```
void FKismetConnectionDrawingPolicy::DetermineStyleOfExecWire(float & Thickness,FLinearColor & WireColor,bool & bDrawBubbles,const FTimePair & Times)
```

AST · строки 339–358

```
342 Объявляет — const double ExecTime = Times.ThisExecTime;
344 Объявляет — float AttackAlpha;
345 Объявляет — float SustainAlpha;
346 Вызывает CalculateEnvelopeAlphas(ExecTime, /*out*/ AttackAlpha, /*out*/ SustainAlpha)
348 Объявляет — const float DecayedAttackThickness = FMath::Lerp<float>(SustainWireThickness, AttackWireThickness, AttackAlpha);
349 Записывает в Thickness значение FMath::Lerp<float>(ReleaseWireThickness, DecayedAttackThickness, SustainAlpha)
351 Объявляет — const FLinearColor DecayedAttackColor = FMath::Lerp<FLinearColor>(SustainColor, AttackColor, AttackAlpha);
352 Записывает в WireColor значение WireColor * FMath::Lerp<FLinearColor>(ReleaseColor, DecayedAttackColor, SustainAlpha)
354 Если (SustainAlpha > KINDA_SMALL_NUMBER)
356   Записывает в bDrawBubbles значение true
```

<a id="sym-1038100"></a>

## FKismetConnectionDrawingPolicy::BackTraceExecPath

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 360 · function

```
FKismetConnectionDrawingPolicy::FTimePair const * FKismetConnectionDrawingPolicy::BackTraceExecPath(UEdGraphPin const * const OutputPin,FExecPairingMap const * const NodeExecutionList)
```

AST · строки 360–383

```
362 Объявляет — FTimePair const* FoundExecPath = nullptr;
364 Объявляет — UEdGraphNode const* const OwningNode = OutputPin->GetOwningNode();
365 Если (UK2Node_Knot const* const KnotNode = Cast<UK2Node_Knot>(OwningNode))
367   Объявляет — UEdGraphPin const* const KnotInputPin = KnotNode->GetInputPin();
368   Перебор — for (UEdGraphPin const* KnotInput : KnotInputPin->LinkedTo)
370     Записывает в FoundExecPath значение BackTraceExecPath(KnotInput, NodeExecutionList)
371     Если (FoundExecPath != nullptr)
373       Выходит из ближайшего цикла или switch — break;
377 Иначе
379   Записывает в FoundExecPath значение NodeExecutionList->Find(OutputPin)
382 Возвращает FoundExecPath
```

<a id="sym-1038101"></a>

## FKismetConnectionDrawingPolicy::FindPinCenter

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 385 · function

```
bool FKismetConnectionDrawingPolicy::FindPinCenter(UEdGraphPin * Pin,FVector2f & OutCenter) const
```

AST · строки 385–397

```
387 Если (const TSharedPtr<SGraphPin>* pPinWidget = PinToPinWidgetMap.Find(Pin))
389   Если (FArrangedWidget* pPinEntry = PinGeometries->Find((*pPinWidget).ToSharedRef()))
391     Записывает в OutCenter значение FGeometryHelper::CenterOf(pPinEntry->Geometry)
392     Возвращает true
396 Возвращает false
```

<a id="sym-1038102"></a>

## FKismetConnectionDrawingPolicy::GetObjectBeingDebugged

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 399 · function

```
UObject * FKismetConnectionDrawingPolicy::GetObjectBeingDebugged(UBlueprint * TargetBP)
```

AST · строки 399–412

```
401 Объявляет — UObject* ActiveObject = nullptr;
402 Если (TargetBP)
404   Записывает в ActiveObject значение TargetBP->GetObjectBeingDebugged()
405   Если (UClass* GeneratedClass = TargetBP->GeneratedClass; ActiveObject == nullptr && BPTYPE_FunctionLibrary == TargetBP->BlueprintType && GeneratedClass)
408     Записывает в ActiveObject значение GeneratedClass->GetDefaultObject(false)
411 Возвращает ActiveObject
```

<a id="sym-1038103"></a>

## FKismetConnectionDrawingPolicy::GetAverageConnectedPosition

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 414 · function

```
bool FKismetConnectionDrawingPolicy::GetAverageConnectedPosition(class UK2Node_Knot * Knot,EEdGraphPinDirection Direction,FVector2f & OutPos) const
```

AST · строки 414–439

```
416 Объявляет — FVector2f Result = FVector2f::ZeroVector;
417 Объявляет — int32 ResultCount = 0;
419 Объявляет — UEdGraphPin* Pin = (Direction == EGPD_Input) ? Knot->GetInputPin() : Knot->GetOutputPin();
420 Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
422   Объявляет — FVector2f CenterPoint;
423   Если (FindPinCenter(LinkedPin, /*out*/ CenterPoint))
425     Обновляет Result операцией += с CenterPoint
426     Операция — ResultCount++
430 Если (ResultCount > 0)
432   Записывает в OutPos значение Result * (1.0f / static_cast<float>(ResultCount))
433   Возвращает true
435 Иначе
437   Возвращает false
```

<a id="sym-1038104"></a>

## FKismetConnectionDrawingPolicy::ShouldChangeTangentForKnot

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 441 · function

```
bool FKismetConnectionDrawingPolicy::ShouldChangeTangentForKnot(UK2Node_Knot * Knot)
```

AST · строки 441–478

```
443 Если (bool* pResult = KnotToReversedDirectionMap.Find(Knot))
445   Возвращает *pResult
447 Иначе
449   Объявляет — bool bPinReversed = false;
451   Объявляет — FVector2f AverageLeftPin;
452   Объявляет — FVector2f AverageRightPin;
453   Объявляет — FVector2f CenterPin;
454   Объявляет — bool bCenterValid = FindPinCenter(Knot->GetOutputPin(), /*out*/ CenterPin);
455   Объявляет — bool bLeftValid = GetAverageConnectedPosition(Knot, EGPD_Input, /*out*/ AverageLeftPin);
456   Объявляет — bool bRightValid = GetAverageConnectedPosition(Knot, EGPD_Output, /*out*/ AverageRightPin);
458   Если (bLeftValid && bRightValid)
460     Записывает в bPinReversed значение AverageRightPin.X < AverageLeftPin.X
462   Иначе
462     Если (bCenterValid)
464       Если (bLeftValid)
466         Записывает в bPinReversed значение CenterPin.X < AverageLeftPin.X
468       Иначе
468         Если (bRightValid)
470           Записывает в bPinReversed значение AverageRightPin.X < CenterPin.X
474   Вызывает KnotToReversedDirectionMap.Add(Knot, bPinReversed)
476   Возвращает bPinReversed
```

<a id="sym-1038105"></a>

## FKismetConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 481 · function

```
void FKismetConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 481–619

```
483 Записывает в Params.WireThickness значение DefaultDataWireThickness
484 Записывает в Params.AssociatedPin1 значение OutputPin
485 Записывает в Params.AssociatedPin2 значение InputPin
488 Вызывает check(OutputPin)
489 Вызывает check(GraphObj)
490 Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
492 Если (OutputPin->bOrphanedPin || (InputPin && InputPin->bOrphanedPin))
494   Записывает в Params.WireColor значение FLinearColor::Red
496 Иначе
498   Записывает в Params.WireColor значение Schema->GetPinTypeColor(OutputPin->PinType)
501 Объявляет — UEdGraphNode* OutputNode = OutputPin->GetOwningNode();
502 Объявляет — UEdGraphNode* InputNode = (InputPin != nullptr) ? InputPin->GetOwningNode() : nullptr;
504 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
507 Если (const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(Schema))
511   Если (UK2Node_Knot* OutputKnotNode = Cast<UK2Node_Knot>(OutputNode))
513     Если (ShouldChangeTangentForKnot(OutputKnotNode))
515       Записывает в Params.StartDirection значение EGPD_Input
519   Если (UK2Node_Knot* InputKnotNode = Cast<UK2Node_Knot>(InputNode))
521     Если (ShouldChangeTangentForKnot(InputKnotNode))
523       Записывает в Params.EndDirection значение EGPD_Output
528   Если (TreatWireAsExecutionPin(InputPin, OutputPin))
530     Если (CanBuildRoadmap())
535       Цикл с условием — while (UK2Node_Knot* InputKnotNode = Cast<UK2Node_Knot>(InputNode))
537         Записывает в InputNode значение nullptr
539         Объявляет — UEdGraphPin* OutPin = InputKnotNode->GetOutputPin();
540         Если (OutPin->LinkedTo.Num() > 0)
542           Вызывает check(OutPin->LinkedTo.Num() == 1)
543           Записывает в InputNode значение OutPin->LinkedTo[0]->GetOwningNode()
548       Объявляет — bool bExecuted = false;
551       Если (FExecPairingMap* ExecPaths = PredecessorPins.Find(InputNode))
554         Если (FTimePair const* ExecTiming = BackTraceExecPath(OutputPin, ExecPaths))
556           Записывает в bExecuted значение true
557           Вызывает DetermineStyleOfExecWire(/*inout*/ Params.WireThickness, /*inout*/ Params.WireColor, /*inout*/ Params.bDrawBubbles, *ExecTiming)
561       Если (!bExecuted)
564         Записывает в Params.WireColor значение ReleaseColor
565         Записывает в Params.WireThickness значение ReleaseWireThickness
568     Иначе
571       Записывает в Params.WireThickness значение DefaultExecutionWireThickness
574   Иначе
577     Если ((InputPin && InputPin->PinType.IsContainer()) || (OutputPin && OutputPin->PinType.IsContainer()))
579       Записывает в Params.WireThickness значение DefaultExecutionWireThickness
585   Объявляет — bool bWireIsOnDisabledNodeAndNotPassthru = false;
586   Если (OutputNode && (OutputNode->IsDisplayAsDisabledForced() || !OutputNode->IsNodeEnabled()))
588     Если (OutputNode->GetPassThroughPin(OutputPin) == nullptr)
590       Записывает в bWireIsOnDisabledNodeAndNotPassthru значение true
594   Если (InputNode && (InputNode->IsDisplayAsDisabledForced() || !InputNode->IsNodeEnabled()))
596     Если (InputNode->GetPassThroughPin(InputPin) == nullptr)
598       Записывает в bWireIsOnDisabledNodeAndNotPassthru значение true
602   Если ((OutputPin && OutputPin->GetOwningNode()->IsNodeUnrelated()) || (InputPin && InputPin->GetOwningNode()->IsNodeUnrelated()))
604     Записывает в bWireIsOnDisabledNodeAndNotPassthru значение true
607   Если (bWireIsOnDisabledNodeAndNotPassthru)
609     Обновляет Params.WireColor операцией *= с 0.5f
610     Записывает в Params.WireThickness значение 0.5f
614 Если (bDeemphasizeUnhoveredPins)
616   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin, /*inout*/ Params.WireThickness, /*inout*/ Params.WireColor)
```

<a id="sym-1038106"></a>

## FKismetConnectionDrawingPolicy::SetIncompatiblePinDrawState

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 621 · function

```
void FKismetConnectionDrawingPolicy::SetIncompatiblePinDrawState(const TSharedPtr<SGraphPin> & StartPin,const TSet<TSharedRef<SWidget>> & VisiblePins)
```

AST · строки 621–648

```
623 Если (VisiblePins.IsEmpty())
625   Завершает вызов без значения
628 Объявляет — static const FLinearColor DisallowColor(0.25f, 0.25f, 0.25f, 0.5f);
630 Вызывает ResetIncompatiblePinDrawState(VisiblePins)
632 Объявляет — const UEdGraphPin* StartPinObj = StartPin->GetPinObj();
633 Объявляет — const UEdGraphSchema* EdGraphSchema = StartPinObj->GetSchema();
635 Цикл — for (auto VisiblePinIterator = VisiblePins.CreateConstIterator(); VisiblePinIterator; ++VisiblePinIterator)
637   Объявляет — TSharedPtr<SGraphPin> CheckPin = StaticCastSharedRef<SGraphPin>(*VisiblePinIterator);
638   Если (CheckPin != StartPin)
640     Объявляет — const FPinConnectionResponse Response = EdGraphSchema->CanCreateConnection(StartPinObj, CheckPin->GetPinObj());
641     Если (Response.Response == CONNECT_RESPONSE_DISALLOW //-V1051 && !EdGraphSchema->ShouldShowPanelContextMenuForIncompatibleConnections())
644       Вызывает CheckPin->SetPinColorModifier(DisallowColor)
```

<a id="sym-1038107"></a>

## FKismetConnectionDrawingPolicy::ResetIncompatiblePinDrawState

Source/Editor/GraphEditor/Private/BlueprintConnectionDrawingPolicy.cpp, строка 650 · function

```
void FKismetConnectionDrawingPolicy::ResetIncompatiblePinDrawState(const TSet<TSharedRef<SWidget>> & VisiblePins)
```

AST · строки 650–657

```
652 Цикл — for (auto VisiblePinIterator = VisiblePins.CreateConstIterator(); VisiblePinIterator; ++VisiblePinIterator)
654   Объявляет — TSharedPtr<SGraphPin> VisiblePin = StaticCastSharedRef<SGraphPin>(*VisiblePinIterator);
655   Вызывает VisiblePin->SetPinColorModifier(FLinearColor::White)
```

<a id="sym-1038108"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogConnectionDrawingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1038109"></a>

## FGeometryHelper::VerticalMiddleLeftOf

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 15 · function

```
UE::Slate::FDeprecateVector2DResult FGeometryHelper::VerticalMiddleLeftOf(const FGeometry & SomeGeometry)
```

AST · строки 15–20

```
17 Объявляет — const FVector2f GeometryDrawSize = SomeGeometry.GetDrawSize();
18 Возвращает FVector2f(SomeGeometry.AbsolutePosition.X, SomeGeometry.AbsolutePosition.Y + GeometryDrawSize.Y/2.f)
```

<a id="sym-1038110"></a>

## FGeometryHelper::VerticalMiddleRightOf

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 22 · function

```
UE::Slate::FDeprecateVector2DResult FGeometryHelper::VerticalMiddleRightOf(const FGeometry & SomeGeometry)
```

AST · строки 22–28

```
24 Объявляет — const FVector2f GeometryDrawSize = SomeGeometry.GetDrawSize();
25 Возвращает FVector2f( SomeGeometry.AbsolutePosition.X + GeometryDrawSize.X, SomeGeometry.AbsolutePosition.Y + GeometryDrawSize.Y/2.f )
```

<a id="sym-1038111"></a>

## FGeometryHelper::CenterOf

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 30 · function

```
UE::Slate::FDeprecateVector2DResult FGeometryHelper::CenterOf(const FGeometry & SomeGeometry)
```

AST · строки 30–34

```
32 Объявляет — const FVector2f GeometryDrawSize = SomeGeometry.GetDrawSize();
33 Возвращает FVector2f(SomeGeometry.AbsolutePosition) + (GeometryDrawSize * 0.5f)
```

<a id="sym-1038112"></a>

## FGeometryHelper::ConvertToPoints

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 36 · function

```
void FGeometryHelper::ConvertToPoints(const FGeometry & Geom,TArray<FVector2D> & Points)
```

AST · строки 36–45

```
38 Объявляет — TArray<FVector2f> PointsAsFloats;
39 Вызывает ConvertToPoints(Geom, PointsAsFloats)
41 Вызывает Algo::ForEach(PointsAsFloats, [&Points](const FVector2f& PointAsFloat) { Points.Emplace(FVector2D(PointAsFloat)); })
```

<a id="sym-1038113"></a>

## FGeometryHelper::ConvertToPoints::__anon91ad442a0102

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 42 · function

```
FGeometryHelper::ConvertToPoints::__anon91ad442a0102(const FVector2f& PointAsFloat)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&Points]
43 Вызывает Points.Emplace(FVector2D(PointAsFloat))
```

<a id="sym-1038114"></a>

## FGeometryHelper::ConvertToPoints

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 47 · function

```
void FGeometryHelper::ConvertToPoints(const FGeometry & Geom,TArray<FVector2f> & Points)
```

AST · строки 47–57

```
49 Объявляет — const FVector2f Size = Geom.GetDrawSize();
50 Объявляет — const FVector2f Location = FVector2f(Geom.AbsolutePosition);
52 Объявляет — int32 Index = Points.AddUninitialized(4);
53 Записывает в Points[Index++] значение Location
54 Записывает в Points[Index++] значение Location + FVector2f(0.0f, Size.Y)
55 Записывает в Points[Index++] значение Location + FVector2f(Size.X, Size.Y)
56 Записывает в Points[Index++] значение Location + FVector2f(Size.X, 0.0f)
```

<a id="sym-1038115"></a>

## FGeometryHelper::FindClosestPointOnLine

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 60 · function

```
UE::Slate::FDeprecateVector2DResult FGeometryHelper::FindClosestPointOnLine(const UE::Slate::FDeprecateVector2DParameter & LineStart,const UE::Slate::FDeprecateVector2DParameter & LineEnd,const UE::Slate::FDeprecateVector2DParameter & TestPoint)
```

AST · строки 60–70

```
62 Объявляет — const FVector2f LineVector = LineEnd - LineStart;
64 Объявляет — const float A = -FVector2f::DotProduct(LineStart - TestPoint, LineVector);
65 Объявляет — const float B = LineVector.SizeSquared();
66 Объявляет — const float T = FMath::Clamp(A / B, 0.0f, 1.0f);
69 Возвращает LineStart + (T * LineVector)
```

<a id="sym-1038116"></a>

## FGeometryHelper::FindClosestPointOnGeom

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 72 · function

```
UE::Slate::FDeprecateVector2DResult FGeometryHelper::FindClosestPointOnGeom(const FGeometry & Geom,const UE::Slate::FDeprecateVector2DParameter & TestPoint)
```

AST · строки 72–91

```
74 Объявляет — TArray<FVector2f> Points;
75 Вызывает FGeometryHelper::ConvertToPoints(Geom, Points)
77 Объявляет — float BestDistanceSquared = MAX_FLT;
78 Объявляет — FVector2f BestPoint = FVector2f::ZeroVector;
79 Цикл — for (int32 i = 0; i < Points.Num(); ++i)
81   Объявляет — const FVector2f Candidate = FindClosestPointOnLine(Points[i], Points[(i + 1) % Points.Num()], TestPoint);
82   Объявляет — const float CandidateDistanceSquared = (Candidate-TestPoint).SizeSquared();
83   Если (CandidateDistanceSquared < BestDistanceSquared)
85     Записывает в BestPoint значение Candidate
86     Записывает в BestDistanceSquared значение CandidateDistanceSquared
90 Возвращает BestPoint
```

<a id="sym-1038117"></a>

## IntersectionHelpers::SegmentIntersection2D

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 95 · function

```
bool IntersectionHelpers::SegmentIntersection2D(const FVector2f & SegmentAStart,const FVector2f & SegmentAEnd,const FVector2f & SegmentBStart,const FVector2f & SegmentBEnd,FVector2f & OutIntersectionPoint)
```

AST · строки 95–108

```
97 Объявляет — FVector Intersection;
98 Если ( FMath::SegmentIntersection2D(FVector(SegmentAStart.X, SegmentAStart.Y, 0), FVector(SegmentAEnd.X, SegmentAEnd.Y, 0), FVector(SegmentBStart.X, SegmentBStart.Y, 0), FVector(SegmentBEnd.X, SegmentBEnd.Y, 0), Intersection))
104   Записывает в OutIntersectionPoint значение FVector2f(static_cast<float>(Intersection.X), static_cast<float>(Intersection.Y))
105   Возвращает true
107 Возвращает false
```

<a id="sym-1038118"></a>

## FConnectionDrawingPolicy::FConnectionDrawingPolicy

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 114 · function

```
FConnectionDrawingPolicy::FConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 114–134

```
115 Инициализирует — : WireLayerID(InBackLayerID) , ArrowLayerID(InFrontLayerID) , Settings(GetDefault<UGraphEditorSettings>()) , ZoomFactor(InZoomFactor) , ClippingRect(InClippingRect) , DrawElementsList(InDrawElements) PRAGMA_DISABLE_DEPRECATION_WARNINGS , LocalMousePosition(0.0f, 0.0f) PRAGMA_ENABLE_DEPRECATION_WARNINGS , AbsoluteMousePosition(0.0f, 0.0f)
126 Записывает в ArrowImage значение FAppStyle::GetBrush( TEXT("Graph.Arrow") )
127 Записывает в ArrowRadius значение ArrowImage->ImageSize * ZoomFactor * 0.5f
128 Записывает в MidpointImage значение nullptr
129 Записывает в MidpointRadius значение FVector2f::ZeroVector
130 Записывает в HoverDeemphasisDarkFraction значение 0.8f
131 Записывает в SliceDeemphasisAlphaMultiplier значение 0.5f
133 Записывает в BubbleImage значение FAppStyle::GetBrush( TEXT("Graph.ExecutionBubble") )
```

<a id="sym-1038119"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 136 · function

```
void FConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2D & StartPoint,const FVector2D & EndPoint,const FConnectionParams & Params)
```

Передаёт управление DrawSplineWithArrow_DeprecationHelper с аргументами StartPoint, EndPoint, Params. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает DrawSplineWithArrow_DeprecationHelper(StartPoint, EndPoint, Params)
```

<a id="sym-1038120"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 141 · function

```
void FConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartPoint,const FVector2f & EndPoint,const FConnectionParams & Params)
```

Передаёт управление DrawSplineWithArrow_DeprecationHelper с аргументами StartPoint, EndPoint, Params. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает DrawSplineWithArrow_DeprecationHelper(StartPoint, EndPoint, Params)
```

<a id="sym-1038121"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow_DeprecationHelper

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 146 · function

```
void FConnectionDrawingPolicy::DrawSplineWithArrow_DeprecationHelper(const UE::Slate::FDeprecateVector2DParameter & StartPoint,const UE::Slate::FDeprecateVector2DParameter & EndPoint,const FConnectionParams & Params)
```

AST · строки 146–169

```
149 Вызывает DrawConnection( WireLayerID, StartPoint, EndPoint, Params)
156 Если (ArrowImage != nullptr)
158   Объявляет — FVector2f ArrowPoint = EndPoint - ArrowRadius;
160   Вызывает FSlateDrawElement::MakeBox( DrawElementsList, ArrowLayerID, FPaintGeometry(ArrowPoint, ArrowImage->ImageSize * ZoomFactor, ZoomFactor), ArrowImage, ESlateDrawEffect::None, Params.WireColor )
```

<a id="sym-1038122"></a>

## GetSplineEndPoints

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 171 · function

```
void GetSplineEndPoints(const FGeometry & StartGeom,const FGeometry & EndGeom,const FVector2f & InArrowRadius,FVector2f & OutStartPoint,FVector2f & OutEndPoint)
```

AST · строки 171–179

```
175 Объявляет — const float StartFudgeX = 4.0f;
176 Объявляет — const float EndFudgeX = 4.0f;
177 Записывает в OutStartPoint значение FGeometryHelper::VerticalMiddleRightOf(StartGeom) - FVector2f(StartFudgeX, 0.0f)
178 Записывает в OutEndPoint значение FGeometryHelper::VerticalMiddleLeftOf(EndGeom) - FVector2f(InArrowRadius.X - EndFudgeX, 0)
```

<a id="sym-1038123"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 181 · function

```
void FConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

AST · строки 181–188

```
183 Объявляет — FVector2f StartPoint;
184 Объявляет — FVector2f EndPoint;
185 Вызывает GetSplineEndPoints(StartGeom, EndGeom, ArrowRadius, StartPoint, EndPoint)
187 Вызывает DrawSplineWithArrow(StartPoint, EndPoint, Params)
```

<a id="sym-1038124"></a>

## FConnectionDrawingPolicy::SetHoveredPins

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 191 · function

```
void FConnectionDrawingPolicy::SetHoveredPins(const TSet<FEdGraphPinReference> & InHoveredPins,const TArray<TSharedPtr<SGraphPin>> & OverridePins,double HoverTime)
```

AST · строки 191–227

```
193 Вызывает HoveredPins.Empty()
195 Записывает в LastHoverTimeEvent значение (OverridePins.Num() > 0) ? 0.0 : HoverTime
197 Цикл — for (auto PinIt = OverridePins.CreateConstIterator(); PinIt; ++PinIt)
199   Если (SGraphPin* GraphPin = PinIt->Get())
201     Вызывает HoveredPins.Add(GraphPin->GetPinObj())
206 Объявляет — const bool bMakeConnectedPinsHovered = (InHoveredPins.Num() == 1);
209 Цикл — for (auto PinIt = InHoveredPins.CreateConstIterator(); PinIt; ++PinIt)
211   Если (UEdGraphPin* Pin = PinIt->Get())
213     Если (Pin->LinkedTo.Num() > 0)
215       Вызывает HoveredPins.Add(Pin)
217       Если (bMakeConnectedPinsHovered)
219         Цикл — for (auto LinkIt = Pin->LinkedTo.CreateConstIterator(); LinkIt; ++LinkIt)
221           Вызывает HoveredPins.Add(*LinkIt)
```

<a id="sym-1038125"></a>

## FConnectionDrawingPolicy::SetMousePosition

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 229 · function

```
void FConnectionDrawingPolicy::SetMousePosition(const UE::Slate::FDeprecateVector2DParameter & InMousePos)
```

Передаёт управление SetAbsoluteMousePosition с аргументами InMousePos. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает SetAbsoluteMousePosition(InMousePos)
```

<a id="sym-1038126"></a>

## FConnectionDrawingPolicy::SetAbsoluteMousePosition

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 234 · function

```
void FConnectionDrawingPolicy::SetAbsoluteMousePosition(FVector2f InAbsoluteMousePos)
```

AST · строки 234–240

```
236 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LocalMousePosition = InAbsoluteMousePos;
238 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AbsoluteMousePosition = MoveTemp(InAbsoluteMousePos);
```

<a id="sym-1038127"></a>

## FConnectionDrawingPolicy::SetSliceLine

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 242 · function

```
void FConnectionDrawingPolicy::SetSliceLine(const FMarqueeRect & InLine)
```

Выполняет присваивание SliceLine из InLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в SliceLine значение InLine
```

<a id="sym-1038128"></a>

## FConnectionDrawingPolicy::SetMarkedPin

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 247 · function

```
void FConnectionDrawingPolicy::SetMarkedPin(TWeakPtr<SGraphPin> InMarkedPin)
```

AST · строки 247–264

```
249 Если (InMarkedPin.IsValid())
251   Записывает в LastHoverTimeEvent значение 0.0
253   Объявляет — TSharedPtr<SGraphPin> MarkedPinWidget = InMarkedPin.Pin();
254   Если (UEdGraphPin* MarkedPin = MarkedPinWidget->GetPinObj())
256     Вызывает HoveredPins.Add(MarkedPin)
258     Цикл — for (auto LinkIt = MarkedPin->LinkedTo.CreateConstIterator(); LinkIt; ++LinkIt)
260       Вызывает HoveredPins.Add(*LinkIt)
```

<a id="sym-1038129"></a>

## FConnectionDrawingPolicy::MakeSplineReparamTable

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 267 · function

```
float FConnectionDrawingPolicy::MakeSplineReparamTable(const UE::Slate::FDeprecateVector2DParameter & P0,const UE::Slate::FDeprecateVector2DParameter & P0Tangent,const UE::Slate::FDeprecateVector2DParameter & P1,const UE::Slate::FDeprecateVector2DParameter & P1Tangent,FInterpCurve<float> & OutReparamTable)
```

AST · строки 267–298

```
269 Объявляет — const int32 NumSteps = 10;
271 Вызывает OutReparamTable.Points.Empty(NumSteps)
274 Объявляет — float Param = 0.f;
275 Объявляет — const float MaxInput = 1.f;
276 Объявляет — const float Interval = (MaxInput - Param)/((float)(NumSteps-1));
279 Объявляет — FVector2f OldSplinePos = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, Param);
280 Объявляет — float TotalDist = 0.f;
281 Вызывает OutReparamTable.AddPoint(TotalDist, Param)
282 Обновляет Param операцией += с Interval
285 Цикл — for(int32 i=1; i<NumSteps; i++)
288   Объявляет — const FVector2f NewSplinePos = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, Param);
289   Обновляет TotalDist операцией += с (NewSplinePos - OldSplinePos).Size()
290   Записывает в OldSplinePos значение NewSplinePos
292   Вызывает OutReparamTable.AddPoint(TotalDist, Param)
294   Обновляет Param операцией += с Interval
297 Возвращает TotalDist
```

<a id="sym-1038130"></a>

## FConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 300 · function

```
FVector2D FConnectionDrawingPolicy::ComputeSplineTangent(const FVector2D & Start,const FVector2D & End) const
```

Возвращает результат ComputeSplineTangent_DeprecationHelper с аргументами Start, End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает ComputeSplineTangent_DeprecationHelper(Start, End)
```

<a id="sym-1038131"></a>

## FConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 305 · function

```
FVector2f FConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

Возвращает результат ComputeSplineTangent_DeprecationHelper с аргументами Start, End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает ComputeSplineTangent_DeprecationHelper(Start, End)
```

<a id="sym-1038132"></a>

## FConnectionDrawingPolicy::ComputeSplineTangent_DeprecationHelper

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 310 · function

```
UE::Slate::FDeprecateVector2DResult FConnectionDrawingPolicy::ComputeSplineTangent_DeprecationHelper(const UE::Slate::FDeprecateVector2DParameter & Start,const UE::Slate::FDeprecateVector2DParameter & End) const
```

Возвращает результат Settings->ComputeSplineTangent с аргументами Start, End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает Settings->ComputeSplineTangent(Start, End)
```

<a id="sym-1038133"></a>

## FConnectionDrawingPolicy::DrawConnection

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 315 · function

```
void FConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2D & Start,const FVector2D & End,const FConnectionParams & Params)
```

Передаёт управление DrawConnection_DeprecationHelper с аргументами LayerId, Start, End, Params. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает DrawConnection_DeprecationHelper(LayerId, Start, End, Params)
```

<a id="sym-1038134"></a>

## FConnectionDrawingPolicy::DrawConnection

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 320 · function

```
void FConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params)
```

Передаёт управление DrawConnection_DeprecationHelper с аргументами LayerId, Start, End, Params. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает DrawConnection_DeprecationHelper(LayerId, Start, End, Params)
```

<a id="sym-1038135"></a>

## FConnectionDrawingPolicy::DrawConnection_DeprecationHelper

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 325 · function

```
void FConnectionDrawingPolicy::DrawConnection_DeprecationHelper(int32 LayerId,const UE::Slate::FDeprecateVector2DParameter & Start,const UE::Slate::FDeprecateVector2DParameter & End,const FConnectionParams & Params)
```

AST · строки 325–423

```
327 Объявляет — const FVector2f& P0 = Start;
328 Объявляет — const FVector2f& P1 = End;
330 Объявляет — const FVector2f SplineTangent = ComputeSplineTangent(P0, P1);
332 Объявляет — const FVector2f P0Tangent = (Params.StartTangent.IsNearlyZero()) ? ((Params.StartDirection == EGPD_Output) ? SplineTangent : -SplineTangent) : Params.StartTangent;
333 Объявляет — const FVector2f P1Tangent = (Params.EndTangent.IsNearlyZero()) ? ((Params.EndDirection == EGPD_Input) ? SplineTangent : -SplineTangent) : Params.EndTangent;
335 Объявляет — bool bSliceLineIntersectsSpline = false;
336 Вызывает CheckSplineConnectionOverlapWithCursor(AbsoluteMousePosition, Start, End, Params, /*out*/ SplineOverlapResult, /*out*/ &bSliceLineIntersectsSpline)
339 Объявляет — FLinearColor WireColor = Params.WireColor;
340 Если (bSliceLineIntersectsSpline)
342   Обновляет WireColor.A операцией *= с SliceDeemphasisAlphaMultiplier
343   Вызывает ConnectionsIntersectingSliceLine.Emplace(Params.AssociatedPin1, Params.AssociatedPin2)
347 Вызывает FSlateDrawElement::MakeDrawSpaceSpline( DrawElementsList, LayerId, P0, P0Tangent, P1, P1Tangent, Params.WireThickness, ESlateDrawEffect::None, WireColor )
357 Если (Params.bDrawBubbles || (MidpointImage != nullptr))
360   Объявляет — FInterpCurve<float> SplineReparamTable;
361   Объявляет — const float SplineLength = MakeSplineReparamTable(P0, P0Tangent, P1, P1Tangent, SplineReparamTable);
364   Если (Params.bDrawBubbles)
366     Объявляет — const float BubbleSpacing = 64.f * ZoomFactor;
367     Объявляет — const float BubbleSpeed = 192.f * ZoomFactor;
368     Объявляет — const FVector2f BubbleSize = BubbleImage->ImageSize * ZoomFactor * 0.2f * Params.WireThickness;
370     Объявляет — float Time = static_cast<float>(FPlatformTime::Seconds() - GStartTime);
371     Объявляет — const float BubbleOffset = FMath::Fmod(Time * BubbleSpeed, BubbleSpacing);
372     Объявляет — const int32 NumBubbles = FMath::CeilToInt(SplineLength / BubbleSpacing);
373     Цикл — for (int32 i = 0; i < NumBubbles; ++i)
375       Объявляет — const float Distance = ((float)i * BubbleSpacing) + BubbleOffset;
376       Если (Distance < SplineLength)
378         Объявляет — const float Alpha = SplineReparamTable.Eval(Distance, 0.f);
379         Объявляет — FVector2f BubblePos = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, Alpha);
380         Обновляет BubblePos операцией -= с (BubbleSize * 0.5f)
382         Вызывает FSlateDrawElement::MakeBox( DrawElementsList, LayerId, FPaintGeometry(BubblePos, BubbleSize, ZoomFactor), BubbleImage, ESlateDrawEffect::None, Params.WireColor )
395   Если (MidpointImage != nullptr)
398     Объявляет — const float MidpointAlpha = SplineReparamTable.Eval(SplineLength * 0.5f, 0.f);
399     Объявляет — const FVector2f Midpoint = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, MidpointAlpha);
402     Объявляет — const FVector2f MidpointPlusE = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, MidpointAlpha + KINDA_SMALL_NUMBER);
403     Объявляет — const FVector2f MidpointMinusE = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, MidpointAlpha - KINDA_SMALL_NUMBER);
404     Объявляет — const FVector2f SlopeUnnormalized = MidpointPlusE - MidpointMinusE;
407     Объявляет — const FVector2f MidpointDrawPos = Midpoint - MidpointRadius;
408     Объявляет — const float AngleInRadians = SlopeUnnormalized.IsNearlyZero() ? 0.0f : FMath::Atan2(SlopeUnnormalized.Y, SlopeUnnormalized.X);
410     Вызывает FSlateDrawElement::MakeRotatedBox( DrawElementsList, LayerId, FPaintGeometry(MidpointDrawPos, MidpointImage->ImageSize * ZoomFactor, ZoomFactor), MidpointImage, ESlateDrawEffect::None, AngleInRadians, TOptional<FVector2f>(), FSlateDrawElement::RelativeToElement, Params.WireColor )
```

<a id="sym-1038136"></a>

## FConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 425 · function

```
void FConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2D & StartPoint,const FVector2D & EndPoint,UEdGraphPin * Pin)
```

Передаёт управление DrawPreviewConnector_DeprecationHelper с аргументами PinGeometry, StartPoint, EndPoint, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает DrawPreviewConnector_DeprecationHelper(PinGeometry, StartPoint, EndPoint, Pin)
```

<a id="sym-1038137"></a>

## FConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 430 · function

```
void FConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

Передаёт управление DrawPreviewConnector_DeprecationHelper с аргументами PinGeometry, StartPoint, EndPoint, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает DrawPreviewConnector_DeprecationHelper(PinGeometry, StartPoint, EndPoint, Pin)
```

<a id="sym-1038138"></a>

## FConnectionDrawingPolicy::DrawPreviewConnector_DeprecationHelper

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 435 · function

```
void FConnectionDrawingPolicy::DrawPreviewConnector_DeprecationHelper(const FGeometry & PinGeometry,const UE::Slate::FDeprecateVector2DParameter & StartPoint,const UE::Slate::FDeprecateVector2DParameter & EndPoint,UEdGraphPin * Pin)
```

AST · строки 435–441

```
437 Объявляет — FConnectionParams Params;
438 Вызывает DetermineWiringStyle(Pin, nullptr, /*inout*/ Params)
440 Вызывает DrawSplineWithArrow(StartPoint, EndPoint, Params)
```

<a id="sym-1038139"></a>

## FConnectionDrawingPolicy::DrawSliceLine

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 443 · function

```
bool FConnectionDrawingPolicy::DrawSliceLine()
```

AST · строки 443–481

```
445 Если (SliceLine.IsValid())
447   Объявляет — TArray<FVector2f> LinePoints;
448   Вызывает LinePoints.Add(SliceLine.StartPoint)
449   Вызывает LinePoints.Add(SliceLine.EndPoint)
452   Если (Settings->SliceLineDashLength <= 1.f)
454     Вызывает FSlateDrawElement::MakeLines( DrawElementsList, WireLayerID, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, Settings->SliceLineColor, true, Settings->SliceLineThickness )
465   Иначе
467     Вызывает FSlateDrawElement::MakeDashedLines( DrawElementsList, WireLayerID, FPaintGeometry(), CopyTemp(LinePoints), ESlateDrawEffect::None, Settings->SliceLineColor, Settings->SliceLineThickness, Settings->SliceLineDashLength )
478   Возвращает true
480 Возвращает false
```

<a id="sym-1038140"></a>

## FConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 483 · function

```
void FConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 483–487

```
485 Записывает в Params.AssociatedPin1 значение OutputPin
486 Записывает в Params.AssociatedPin2 значение InputPin
```

<a id="sym-1038141"></a>

## FConnectionDrawingPolicy::DetermineLinkGeometry

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 489 · function

```
void FConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

AST · строки 489–505

```
498 Записывает в StartWidgetGeometry значение PinGeometries->Find(OutputPinWidget)
500 Если (TSharedPtr<SGraphPin>* pTargetWidget = PinToPinWidgetMap.Find(InputPin))
502   Объявляет — TSharedRef<SGraphPin> InputWidget = (*pTargetWidget).ToSharedRef();
503   Записывает в EndWidgetGeometry значение PinGeometries->Find(InputWidget)
```

<a id="sym-1038142"></a>

## FConnectionDrawingPolicy::Draw

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 507 · function

```
void FConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 507–514

```
509 Записывает в PinGeometries значение &InPinGeometries
511 Вызывает BuildPinToPinWidgetMap(InPinGeometries)
513 Вызывает DrawPinGeometries(InPinGeometries, ArrangedNodes)
```

<a id="sym-1038143"></a>

## FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 516 · function

```
bool FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged(const SGraphPanel & InGraphPanel,const FVector2f & AbsoluteCursorPosition) const
```

AST · строки 516–549

```
518 Объявляет — FGraphSplineOverlapResult OverlapResult;
520 Перебор — for (const FSimpleConnectionData& Connection : LastConnections)
522   Объявляет — UEdGraphPin* EndPinObj = Connection.EndPinHandle.GetPinObj(InGraphPanel);
523   Если (!EndPinObj)
525     Возвращает true
528   Объявляет — FConnectionParams Params;
529   Записывает в Params.AssociatedPin1 значение EndPinObj
530   Записывает в Params.AssociatedPin2 значение Connection.StartPinHandle.GetPinObj(InGraphPanel)
531   Вызывает CheckSplineConnectionOverlapWithCursor(AbsoluteCursorPosition, Connection.StartPoint, Connection.EndPoint, Params, /*out*/ OverlapResult)
534 Объявляет — TSharedPtr<SGraphPin> NewPin1Widget;
535 Объявляет — TSharedPtr<SGraphPin> NewPin2Widget;
536 Вызывает OverlapResult.GetPinWidgets(InGraphPanel, NewPin1Widget, NewPin2Widget)
538 Объявляет — TSet<FEdGraphPinReference> NewlyHoveredPins;
539 Если (NewPin1Widget && NewPin1Widget->GetPinObj())
541   Вызывает NewlyHoveredPins.Add(NewPin1Widget->GetPinObj())
543 Если (NewPin2Widget && NewPin2Widget->GetPinObj())
545   Вызывает NewlyHoveredPins.Add(NewPin2Widget->GetPinObj())
548 Возвращает HaveConnectionsGraphicallyChanged(InGraphPanel, NewlyHoveredPins)
```

<a id="sym-1038144"></a>

## FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 551 · function

```
bool FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged(const SGraphPanel & InGraphPanel,const TSet<FEdGraphPinReference> & InNewlyHoveredPins) const
```

AST · строки 551–581

```
553 Если ( HoveredPins.Num() != InNewlyHoveredPins.Num() || !HoveredPins.Difference(InNewlyHoveredPins).IsEmpty() )
555   Возвращает true
560 Перебор — for (const FSimpleConnectionData& Connection : LastConnections)
562   Объявляет — UEdGraphPin* EndPinObj = Connection.EndPinHandle.GetPinObj(InGraphPanel);
563   Если (!EndPinObj)
565     Возвращает true
568   Объявляет — FConnectionParams Params;
569   Вызывает const_cast<FConnectionDrawingPolicy*>(this)->DetermineWiringStyle(EndPinObj, Connection.StartPinHandle.GetPinObj(InGraphPanel), /*inout*/ Params)
570   Если (Connection.bAreConnectionsFaded)
572     Записывает в Params.WireColor.A значение 0.2f
575   Если (Params.WireThickness != Connection.Params.WireThickness || Params.WireColor != Connection.Params.WireColor)
577     Возвращает true
580 Возвращает false
```

<a id="sym-1038145"></a>

## FConnectionDrawingPolicy::BuildPinToPinWidgetMap

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 583 · function

```
void FConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

AST · строки 583–593

```
585 Вызывает PinToPinWidgetMap.Empty()
586 Цикл — for (TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator ConnectorIt(InPinGeometries); ConnectorIt; ++ConnectorIt)
588   Объявляет — TSharedRef<SWidget> SomePinWidget = ConnectorIt.Key();
589   Объявляет — SGraphPin& PinWidget = static_cast<SGraphPin&>(SomePinWidget.Get());
591   Вызывает PinToPinWidgetMap.Add(PinWidget.GetPinObj(), StaticCastSharedRef<SGraphPin>(SomePinWidget))
```

<a id="sym-1038146"></a>

## FConnectionDrawingPolicy::DrawPinGeometries

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 595 · function

```
void FConnectionDrawingPolicy::DrawPinGeometries(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 595–645

```
597 Цикл — for (TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator ConnectorIt(InPinGeometries); ConnectorIt; ++ConnectorIt)
599   Объявляет — TSharedRef<SWidget> SomePinWidget = ConnectorIt.Key();
600   Объявляет — SGraphPin& PinWidget = static_cast<SGraphPin&>(SomePinWidget.Get());
601   Объявляет — UEdGraphPin* ThePin = PinWidget.GetPinObj();
603   Если (ThePin && ThePin->Direction == EGPD_Output)
605     Цикл — for (int32 LinkIndex=0; LinkIndex < ThePin->LinkedTo.Num(); ++LinkIndex)
607       Объявляет — FArrangedWidget* LinkStartWidgetGeometry = nullptr;
608       Объявляет — FArrangedWidget* LinkEndWidgetGeometry = nullptr;
610       Объявляет — UEdGraphPin* TargetPin = ThePin->LinkedTo[LinkIndex];
612       Вызывает DetermineLinkGeometry(ArrangedNodes, SomePinWidget, ThePin, TargetPin, /*out*/ LinkStartWidgetGeometry, /*out*/ LinkEndWidgetGeometry)
614       Если (( LinkEndWidgetGeometry && LinkStartWidgetGeometry ) && !IsConnectionCulled( *LinkStartWidgetGeometry, *LinkEndWidgetGeometry ))
616         Объявляет — FConnectionParams Params;
617         Объявляет — bool bAreConnectionsFaded = false;
619         Вызывает DetermineWiringStyle(ThePin, TargetPin, /*inout*/ Params)
620         Объявляет — const TSharedPtr<SGraphPin>* ConnectedPinWidget = PinToPinWidgetMap.Find(TargetPin);
621         Если (ConnectedPinWidget && ConnectedPinWidget->IsValid())
623           Если ( PinWidget.AreConnectionsFaded() && (*ConnectedPinWidget)->AreConnectionsFaded() )
625             Записывает в Params.WireColor.A значение 0.2f
626             Записывает в bAreConnectionsFaded значение true
630         Вызывает DrawSplineWithArrow(LinkStartWidgetGeometry->Geometry, LinkEndWidgetGeometry->Geometry, Params)
632         Объявляет — FVector2f StartPoint;
633         Объявляет — FVector2f EndPoint;
634         Вызывает GetSplineEndPoints(LinkStartWidgetGeometry->Geometry, LinkEndWidgetGeometry->Geometry, ArrowRadius, StartPoint, EndPoint)
636         Объявляет — TSharedPtr<SGraphPin> StartPinWidget = ConnectedPinWidget ? *ConnectedPinWidget : nullptr;
637         Объявляет — TSharedRef<SGraphPin> EndPinWidget = StaticCastSharedRef<SGraphPin>(SomePinWidget);
638         Объявляет — FGraphPinHandle StartPinHandle(StartPinWidget ? StartPinWidget->GetPinObj() : nullptr);
639         Объявляет — FGraphPinHandle EndPinHandle(EndPinWidget->GetPinObj());
640         Вызывает LastConnections.Add(FSimpleConnectionData{ StartPinHandle, EndPinHandle, StartPoint, EndPoint, Params, bAreConnectionsFaded })
```

<a id="sym-1038147"></a>

## FConnectionDrawingPolicy::CheckSplineConnectionOverlapWithCursor

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 647 · function

```
void FConnectionDrawingPolicy::CheckSplineConnectionOverlapWithCursor(const FVector2f & AbsoluteCursorPosition,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params,FGraphSplineOverlapResult & InOutOverlapResults,bool * bOutSliceLineIntersectsSpline) const
```

AST · строки 647–778

```
649 Объявляет — const FVector2f& P0 = Start;
650 Объявляет — const FVector2f& P1 = End;
652 Объявляет — const FVector2f SplineTangent = ComputeSplineTangent(P0, P1);
654 Объявляет — const FVector2f P0Tangent = (Params.StartTangent.IsNearlyZero()) ? ((Params.StartDirection == EGPD_Output) ? SplineTangent : -SplineTangent) : Params.StartTangent;
655 Объявляет — const FVector2f P1Tangent = (Params.EndTangent.IsNearlyZero()) ? ((Params.EndDirection == EGPD_Input) ? SplineTangent : -SplineTangent) : Params.EndTangent;
657 Если (bOutSliceLineIntersectsSpline)
659   Записывает в *bOutSliceLineIntersectsSpline значение false
662 Если (!Settings->bTreatSplinesLikePins)
664   Завершает вызов без значения
668 Объявляет — const float QueryDistanceTriggerThresholdSquared = FMath::Square(Settings->SplineHoverTolerance + Params.WireThickness * 0.5f);
672 Объявляет — const float QueryDistanceForCloseSquared = FMath::Square(FMath::Sqrt(QueryDistanceTriggerThresholdSquared) + Settings->SplineCloseTolerance);
674 Объявляет — bool bSliceLineIntersectsSplineBounds = false;
675 Объявляет — bool bCloseToSpline = false;
679 Объявляет — constexpr float MaximumTangentContribution = 4.0f / 27.0f;
680 Объявляет — FBox2f Bounds(ForceInit);
682 Обновляет Bounds операцией += с FVector2f(P0)
683 Обновляет Bounds операцией += с FVector2f(P0 + MaximumTangentContribution * P0Tangent)
684 Обновляет Bounds операцией += с FVector2f(P1)
685 Обновляет Bounds операцией += с FVector2f(P1 - MaximumTangentContribution * P1Tangent)
687 Записывает в bCloseToSpline значение Bounds.ComputeSquaredDistanceToPoint(AbsoluteCursorPosition) < QueryDistanceForCloseSquared
690 Если (SliceLine.IsValid() && bOutSliceLineIntersectsSpline)
692   Записывает в bSliceLineIntersectsSplineBounds значение FMath::LineBoxIntersection2D(Bounds, SliceLine.StartPoint, SliceLine.EndPoint)
696 Ветка препроцессора — #if 0
697   Операция — #define DrawSpaceLine(Point1, Point2, DebugWireColor) {const FVector2f FakeTangent = (Point2 - Point1).GetSafeNormal(); FSlateDrawElement::MakeDrawSpaceSpline(DrawElementsList, LayerId, Point1, FakeTangent, Point2, FakeTangent, ClippingRect, 1.0f, ESlateDrawEffect::None, DebugWireColor); }
699   Если (bCloseToSpline)
701     Объявляет — const FLinearColor BoundsWireColor = bCloseToSpline ? FLinearColor::Green : FLinearColor::White;
703     Объявляет — FVector2f TL = Bounds.Min;
704     Объявляет — FVector2f BR = Bounds.Max;
705     Объявляет — FVector2f TR = FVector2f(Bounds.Max.X, Bounds.Min.Y);
706     Объявляет — FVector2f BL = FVector2f(Bounds.Min.X, Bounds.Max.Y);
708     Вызывает DrawSpaceLine(TL, TR, BoundsWireColor)
709     Вызывает DrawSpaceLine(TR, BR, BoundsWireColor)
710     Вызывает DrawSpaceLine(BR, BL, BoundsWireColor)
711     Вызывает DrawSpaceLine(BL, TL, BoundsWireColor)
716 Объявляет — constexpr int32 NumStepsToTest = 16;
717 Объявляет — constexpr float TestStepInterval = 1.0f / NumStepsToTest;
720 Если (bSliceLineIntersectsSplineBounds)
723   Объявляет — FVector2f OutIntersectionPoint;
724   Объявляет — FVector2f Point1 = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, 0.0f);
725   Цикл — for (float TestAlpha = 0.0f; TestAlpha < 1.0f; TestAlpha += TestStepInterval)
727     Объявляет — const FVector2f Point2 = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, TestAlpha + TestStepInterval);
729     Если (IntersectionHelpers::SegmentIntersection2D(SliceLine.StartPoint, SliceLine.EndPoint, Point1, Point2, OutIntersectionPoint))
731       Вызывает check(bOutSliceLineIntersectsSpline)
732       Записывает в *bOutSliceLineIntersectsSpline значение true
733       Выходит из ближайшего цикла или switch — break;
736     Записывает в Point1 значение Point2
740 Если (bCloseToSpline)
743   Объявляет — FVector2f ClosestPoint(ForceInit);
744   Объявляет — float ClosestDistanceSquared = FLT_MAX;
745   Объявляет — FVector2f Point1 = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, 0.0f);
746   Цикл — for (float TestAlpha = 0.0f; TestAlpha < 1.0f; TestAlpha += TestStepInterval)
748     Объявляет — const FVector2f Point2 = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, TestAlpha + TestStepInterval);
750     Объявляет — const FVector2f ClosestPointToSegment = FMath::ClosestPointOnSegment2D(AbsoluteCursorPosition, Point1, Point2);
751     Объявляет — const float DistanceSquared = (AbsoluteCursorPosition - ClosestPointToSegment).SizeSquared();
753     Если (DistanceSquared < ClosestDistanceSquared)
755       Записывает в ClosestDistanceSquared значение DistanceSquared
756       Записывает в ClosestPoint значение ClosestPointToSegment
759     Записывает в Point1 значение Point2
763   Если (ClosestDistanceSquared < QueryDistanceTriggerThresholdSquared)
765     Если (ClosestDistanceSquared < InOutOverlapResults.GetDistanceSquared())
767       Объявляет — const float SquaredDistToPin1 = (Params.AssociatedPin1 != nullptr) ? (P0 - ClosestPoint).SizeSquared() : FLT_MAX;
768       Объявляет — const float SquaredDistToPin2 = (Params.AssociatedPin2 != nullptr) ? (P1 - ClosestPoint).SizeSquared() : FLT_MAX;
770       Записывает в InOutOverlapResults значение FGraphSplineOverlapResult(Params.AssociatedPin1, Params.AssociatedPin2, ClosestDistanceSquared, SquaredDistToPin1, SquaredDistToPin2, true)
773   Иначе
773     Если (ClosestDistanceSquared < QueryDistanceForCloseSquared)
775       Вызывает InOutOverlapResults.SetCloseToSpline(true)
```

<a id="sym-1038148"></a>

## FConnectionDrawingPolicy::IsConnectionCulled

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 780 · function

```
bool FConnectionDrawingPolicy::IsConnectionCulled(const FArrangedWidget & StartLink,const FArrangedWidget & EndLink) const
```

AST · строки 780–789

```
782 Объявляет — const float Top = FMath::Min( StartLink.Geometry.AbsolutePosition.Y, EndLink.Geometry.AbsolutePosition.Y );
783 Объявляет — const float Left = FMath::Min( StartLink.Geometry.AbsolutePosition.X, EndLink.Geometry.AbsolutePosition.X );
784 Объявляет — const float Bottom = FMath::Max( StartLink.Geometry.AbsolutePosition.Y + StartLink.Geometry.Size.Y, EndLink.Geometry.AbsolutePosition.Y + EndLink.Geometry.Size.Y );
785 Объявляет — const float Right = FMath::Max( StartLink.Geometry.AbsolutePosition.X + StartLink.Geometry.Size.X, EndLink.Geometry.AbsolutePosition.X + EndLink.Geometry.Size.X );
787 Возвращает Left > ClippingRect.Right || Right < ClippingRect.Left || Bottom < ClippingRect.Top || Top > ClippingRect.Bottom
```

<a id="sym-1038149"></a>

## FConnectionDrawingPolicy::SetIncompatiblePinDrawState

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 791 · function

```
void FConnectionDrawingPolicy::SetIncompatiblePinDrawState(const TSharedPtr<SGraphPin> & StartPin,const TSet<TSharedRef<SWidget>> & VisiblePins)
```

AST · строки 791–793

```
792 Пустое тело функции.
```

<a id="sym-1038150"></a>

## FConnectionDrawingPolicy::ResetIncompatiblePinDrawState

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 795 · function

```
void FConnectionDrawingPolicy::ResetIncompatiblePinDrawState(const TSet<TSharedRef<SWidget>> & VisiblePins)
```

AST · строки 795–797

```
796 Пустое тело функции.
```

<a id="sym-1038151"></a>

## FConnectionDrawingPolicy::ApplyHoverDeemphasis

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 799 · function

```
void FConnectionDrawingPolicy::ApplyHoverDeemphasis(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,float & Thickness,FLinearColor & WireColor)
```

AST · строки 799–822

```
802 Объявляет — const float FadeInBias = 0.75f;
803 Объявляет — const float FadeInPeriod = 0.6f;
804 Объявляет — const float TimeFraction = FMath::SmoothStep(0.0f, FadeInPeriod, (float)(FSlateApplication::Get().GetCurrentTime() - LastHoverTimeEvent - FadeInBias));
806 Объявляет — const float LightFraction = 0.25f;
807 Объявляет — const FLinearColor DarkenedColor(0.0f, 0.0f, 0.0f, 0.5f);
808 Объявляет — const FLinearColor LightenedColor(1.0f, 1.0f, 1.0f, 1.0f);
810 Объявляет — const bool bContainsBoth = HoveredPins.Contains(InputPin) && HoveredPins.Contains(OutputPin);
811 Объявляет — const bool bContainsOutput = HoveredPins.Contains(OutputPin);
812 Объявляет — const bool bEmphasize = bContainsBoth || (bContainsOutput && (InputPin == nullptr));
813 Если (bEmphasize)
815   Записывает в Thickness значение FMath::Lerp(Thickness, Thickness * ((Thickness < 2.5f) ? 3.5f : 2.5f), TimeFraction)
816   Записывает в WireColor значение FMath::Lerp<FLinearColor>(WireColor, LightenedColor, LightFraction * TimeFraction)
818 Иначе
820   Записывает в WireColor значение FMath::Lerp<FLinearColor>(WireColor, DarkenedColor, HoverDeemphasisDarkFraction * TimeFraction)
```

<a id="sym-1038152"></a>

## FGraphSplineOverlapResult::ComputeBestPin

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 827 · function

```
void FGraphSplineOverlapResult::ComputeBestPin()
```

AST · строки 827–848

```
829 Объявляет — UEdGraphPin* BestPin = nullptr;
830 Если (Pin1 == nullptr)
832   Записывает в BestPin значение Pin2
834 Иначе
834   Если (Pin2 == nullptr)
836     Записывает в BestPin значение Pin1
838   Иначе
841     Записывает в BestPin значение (DistanceSquaredToPin1 < DistanceSquaredToPin2) ? Pin1 : Pin2
844 Записывает в BestPinHandle значение FGraphPinHandle(BestPin)
846 Записывает в Pin1 значение nullptr
847 Записывает в Pin2 значение nullptr
```

<a id="sym-1038153"></a>

## FGraphSplineOverlapResult::GetPins

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 850 · function

```
bool FGraphSplineOverlapResult::GetPins(const class SGraphPanel & InGraphPanel,UEdGraphPin * & OutPin1,UEdGraphPin * & OutPin2) const
```

AST · строки 850–872

```
852 Записывает в OutPin1 значение nullptr
853 Записывает в OutPin2 значение nullptr
855 Если (IsValid())
857   Объявляет — TSharedPtr<SGraphPin> Pin1Widget = Pin1Handle.FindInGraphPanel(InGraphPanel);
858   Объявляет — TSharedPtr<SGraphPin> Pin2Widget = Pin2Handle.FindInGraphPanel(InGraphPanel);
860   Если (Pin1Widget.IsValid())
862     Записывает в OutPin1 значение Pin1Widget->GetPinObj()
865   Если (Pin2Widget.IsValid())
867     Записывает в OutPin2 значение Pin2Widget->GetPinObj()
871 Возвращает (OutPin1 != nullptr) && (OutPin2 != nullptr)
```

<a id="sym-1038154"></a>

## FGraphSplineOverlapResult::GetPinWidgets

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 874 · function

```
void FGraphSplineOverlapResult::GetPinWidgets(const class SGraphPanel & InGraphPanel,TSharedPtr<class SGraphPin> & OutPin1,TSharedPtr<class SGraphPin> & OutPin2) const
```

AST · строки 874–884

```
876 Записывает в OutPin1 значение nullptr
877 Записывает в OutPin2 значение nullptr
879 Если (IsValid())
881   Записывает в OutPin1 значение Pin1Handle.FindInGraphPanel(InGraphPanel)
882   Записывает в OutPin2 значение Pin2Handle.FindInGraphPanel(InGraphPanel)
```

<a id="sym-1038155"></a>

## FConnectionDrawingPolicy::GetConnectionToolTip

Source/Editor/GraphEditor/Private/ConnectionDrawingPolicy.cpp, строка 886 · function

```
TSharedPtr<IToolTip> FConnectionDrawingPolicy::GetConnectionToolTip(const SGraphPanel & GraphPanel,const FGraphSplineOverlapResult & OverlapData) const
```

AST · строки 886–893

```
888 Если (SGraphPin* BestPinFromHoveredSpline = OverlapData.GetBestPinWidget(GraphPanel).Get())
890   Возвращает BestPinFromHoveredSpline->GetToolTip()
892 Возвращает const_cast<SGraphPanel&>(GraphPanel).GetToolTip()
```

<a id="sym-1038156"></a>

## FDragConnection::New

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 38 · function

```
TSharedRef<FDragConnection> FDragConnection::New(const TSharedRef<SGraphPanel> & GraphPanel,const FDraggedPinTable & DraggedPins)
```

AST · строки 38–44

```
40 Объявляет — TSharedRef<FDragConnection> Operation = MakeShareable(new FDragConnection(GraphPanel, DraggedPins));
41 Вызывает Operation->Construct()
43 Возвращает Operation
```

<a id="sym-1038157"></a>

## FDragConnection::OnDrop

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 46 · function

```
void FDragConnection::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 46–52

```
48 Вызывает GraphPanel->OnStopMakingConnection()
49 Вызывает GraphPanel->OnEndRelinkConnection()
51 Вызывает Super::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-1038158"></a>

## FDragConnection::OnDragged

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 54 · function

```
void FDragConnection::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 54–63

```
56 Объявляет — FVector2f TargetPosition = DragDropEvent.GetScreenSpacePosition();
59 Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition() + DecoratorAdjust)
61 Вызывает GraphPanel->RequestDeferredPan(TargetPosition)
62 Вызывает GraphPanel->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1038159"></a>

## FDragConnection::HoverTargetChanged

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 65 · function

```
void FDragConnection::HoverTargetChanged()
```

AST · строки 65–229

```
67 Объявляет — TArray<FPinConnectionResponse> UniqueMessages;
69 Если (UEdGraphPin* TargetPinObj = GetHoveredPin())
71   Объявляет — TArray<UEdGraphPin*> ValidSourcePins;
72   Вызывает ValidateGraphPinList(/*out*/ ValidSourcePins)
75   Перебор — for (UEdGraphPin* StartingPinObj : ValidSourcePins)
77     Если (TargetPinObj != StartingPinObj)
80       Объявляет — UEdGraph* GraphObj = StartingPinObj->GetOwningNode()->GetGraph();
83       Объявляет — FPinConnectionResponse Response;
84       Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
85       Выбор ветви — switch (DragMode)
87         Ветка EDragMode::CreateConnection
88           Записывает в Response значение Schema->CanCreateConnection( StartingPinObj, TargetPinObj )
89           Если ( Response.Response == CONNECT_RESPONSE_DISALLOW && Schema->ShouldShowPanelContextMenuForIncompatibleConnections())
94             Записывает в Response значение FPinConnectionResponse( CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE, FString::Printf( TEXT("Search for Nodes matching %s (%s) and %s (%s)"), *UEdGraphSchema_K2::TypeToText(StartingPinObj->PinType).ToString(), LexToString(StartingPinObj->Direction), *UEdGraphSchema_K2::TypeToText(TargetPinObj->PinType).ToString(), LexToString(TargetPinObj->Direction)))
103           Выходит из ближайшего цикла или switch — break;
104         Ветка EDragMode::RelinkConnection
105           Записывает в Response значение Schema->CanRelinkConnectionToPin(StartingPinObj, TargetPinObj)
106           Выходит из ближайшего цикла или switch — break;
109       Если (Response.Response == ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW)
111         Объявляет — TSharedPtr<SGraphNode> NodeWidget = TargetPinObj->GetOwningNode()->DEPRECATED_NodeWidget.Pin();
112         Если (NodeWidget.IsValid())
114           Вызывает NodeWidget->NotifyDisallowedPinConnection(StartingPinObj, TargetPinObj)
118       Вызывает UniqueMessages.AddUnique(Response)
122 Иначе
122   Если (GetHoveredNode() && DragMode == EDragMode::CreateConnection)
124     Объявляет — TArray<UEdGraphPin*> ValidSourcePins;
125     Вызывает ValidateGraphPinList(/*out*/ ValidSourcePins)
128     Перебор — for (UEdGraphPin* StartingPinObj : ValidSourcePins)
130       Объявляет — FPinConnectionResponse Response;
131       Объявляет — FText ResponseText;
132       Если (StartingPinObj->GetOwningNode() != GetHoveredNode() && StartingPinObj->GetSchema()->SupportsDropPinOnNode(GetHoveredNode(), StartingPinObj->PinType, StartingPinObj->Direction, ResponseText))
134         Записывает в Response.Response значение ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE
136       Иначе
138         Записывает в Response.Response значение ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW
142       Если (!ResponseText.IsEmpty())
144         Записывает в Response.Message значение ResponseText
145         Вызывает UniqueMessages.AddUnique(Response)
149   Иначе
149     Если (GetHoveredGraph() && DragMode == EDragMode::CreateConnection)
151       Объявляет — TArray<UEdGraphPin*> ValidSourcePins;
152       Вызывает ValidateGraphPinList(/*out*/ ValidSourcePins)
154       Перебор — for (UEdGraphPin* StartingPinObj : ValidSourcePins)
157         Объявляет — FPinConnectionResponse Response = GetHoveredGraph()->GetSchema()->CanCreateNewNodes(StartingPinObj);
158         Если (!Response.Message.IsEmpty())
160           Вызывает UniqueMessages.AddUnique(Response)
166 Если (UniqueMessages.Num() == 0 && DragMode == EDragMode::CreateConnection)
169   Вызывает SetSimpleFeedbackMessage( FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.NewNode")), FLinearColor::White, NSLOCTEXT("GraphEditor.Feedback", "PlaceNewNode", "Place a new node."))
174 Иначе
177   Объявляет — TSharedRef<SVerticalBox> FeedbackBox = SNew(SVerticalBox);
178   Цикл — for (auto ResponseIt = UniqueMessages.CreateConstIterator(); ResponseIt; ++ResponseIt)
181     Объявляет — const FSlateBrush* StatusSymbol = NULL;
183     Выбор ветви — switch (ResponseIt->Response)
185       Ветка CONNECT_RESPONSE_MAKE
186       Ветка CONNECT_RESPONSE_BREAK_OTHERS_A
187       Ветка CONNECT_RESPONSE_BREAK_OTHERS_B
188       Ветка CONNECT_RESPONSE_BREAK_OTHERS_AB
189         Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
190         Выходит из ближайшего цикла или switch — break;
192       Ветка CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE
193         Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ViaCast"))
194         Выходит из ближайшего цикла или switch — break;
196       Ветка CONNECT_RESPONSE_MAKE_WITH_PROMOTION
197         Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ViaCast"))
198         Выходит из ближайшего цикла или switch — break;
200       Ветка CONNECT_RESPONSE_DISALLOW
201       Ветка default
202         Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
203         Выходит из ближайшего цикла или switch — break;
207     Операция — FeedbackBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image( StatusSymbol ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( ResponseIt->Message ) ] ]
227   Вызывает SetFeedbackMessage(FeedbackBox)
```

<a id="sym-1038160"></a>

## FDragConnection::FDragConnection

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 231 · function

```
FDragConnection::FDragConnection(const TSharedRef<SGraphPanel> & GraphPanelIn,const FDraggedPinTable & DraggedPinsIn)
```

AST · строки 231–294

```
232 Инициализирует — : GraphPanel(GraphPanelIn) , DraggingPins(DraggedPinsIn) , DecoratorAdjust(FSlateApplication::Get().GetCursorSize())
237 Объявляет — const FGraphSplineOverlapResult& PreviousFrameSplineOverlap = GraphPanel->GetPreviousFrameSplineOverlap();
238 Объявляет — FGraphPinHandle Pin1Handle = PreviousFrameSplineOverlap.GetPin1Handle();
239 Если (Pin1Handle.IsValid())
241   Объявляет — UEdGraphPin* SourcePin = Pin1Handle.GetPinObj(*GraphPanel.Get());
242   Если (SourcePin)
244     Объявляет — const UEdGraphSchema* Schema = SourcePin->GetSchema();
245     Если (Schema->IsConnectionRelinkingAllowed(SourcePin))
247       Объявляет — FGraphPinHandle Pin2Handle = PreviousFrameSplineOverlap.GetPin2Handle();
248       Объявляет — UEdGraphPin* TargetPin = Pin2Handle.GetPinObj(*GraphPanel.Get());
249       Если (TargetPin)
251         Записывает в SourcePinHandle значение SourcePin
252         Записывает в TargetPinHandle значение TargetPin
253         Записывает в DragMode значение RelinkConnection
259 Выбор ветви — switch (DragMode)
261   Ветка EDragMode::CreateConnection
263     Если (DraggingPins.Num() > 0)
265       Объявляет — const UEdGraphPin* PinObj = FDraggedPinTable::TConstIterator(DraggedPinsIn)->GetPinObj(*GraphPanelIn);
266       Если (PinObj && PinObj->Direction == EGPD_Input)
268         Обновляет DecoratorAdjust операцией *= с FVector2f(-1.0f, 1.0f)
272     Перебор — for (const FGraphPinHandle& DraggedPin : DraggedPinsIn)
274       Вызывает GraphPanelIn->OnBeginMakingConnection(DraggedPin)
276     Выходит из ближайшего цикла или switch — break;
279   Ветка EDragMode::RelinkConnection
281     Если (SourcePinHandle.IsValid())
283       Объявляет — const UEdGraphPin* PinObj = SourcePinHandle.GetPinObj(*GraphPanel.Get());
284       Если (PinObj && PinObj->Direction == EGPD_Input)
286         Обновляет DecoratorAdjust операцией *= с FVector2f(-1.0f, 1.0f)
290     Вызывает GraphPanel->OnBeginRelinkConnection(SourcePinHandle, TargetPinHandle)
291     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1038161"></a>

## FDragConnection::DroppedOnPin

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 296 · function

```
FReply FDragConnection::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 296–432

```
298 Объявляет — bool bError = false;
299 Объявляет — TSet<FEdGraphNodeHandle> NodeList;
300 Объявляет — const UEdGraphSchema* Schema = nullptr;
302 Выбор ветви — switch (DragMode)
304   Ветка EDragMode::CreateConnection
306     Объявляет — TArray<UEdGraphPin*> ValidSourcePins;
307     Вызывает ValidateGraphPinList(/*out*/ ValidSourcePins)
311     Объявляет — TArray<FEdGraphPinHandle> ValidSourcePinHandles;
312     Перебор — for (const UEdGraphPin* ValidSourcePin : ValidSourcePins)
314       Вызывает ValidSourcePinHandles.Add(ValidSourcePin)
317     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_CreateConnection", "Create Pin Link"));
319     Объявляет — FEdGraphPinHandle PinB(GetHoveredPin());
321     Перебор — for (const FEdGraphPinHandle& PinA : ValidSourcePinHandles)
323       Если ((PinA.GetPin() != NULL) && (PinB.GetPin() != NULL))
325         Объявляет — const UEdGraph* MyGraphObj = PinA.GetGraph();
328         Записывает в Schema значение MyGraphObj->GetSchema()
329         Если (Schema->TryCreateConnection(PinA.GetPin(), PinB.GetPin()))
331           Если (PinA.GetPin() && !PinA.GetPin()->IsPendingKill())
333             Вызывает NodeList.Add(PinA.GetPin()->GetOwningNode())
335           Если (PinB.GetPin() && !PinB.GetPin()->IsPendingKill())
337             Вызывает NodeList.Add(PinB.GetNode())
341       Иначе
343         Записывает в bError значение true
346     Выходит из ближайшего цикла или switch — break;
349   Ветка EDragMode::RelinkConnection
351     Объявляет — const UEdGraphPin* SourceGraphPin = SourcePinHandle.GetPinObj(*GraphPanel);
352     Объявляет — FEdGraphPinHandle SourceGraphPinHandle = SourceGraphPin;
354     Объявляет — UEdGraphPin* TargetGraphPin = TargetPinHandle.GetPinObj(*GraphPanel);
355     Объявляет — FEdGraphPinHandle TargetGraphPinHandle = SourceGraphPin;
357     Объявляет — FEdGraphPinHandle HoveredGraphPinHandle(GetHoveredPin());
358     Объявляет — UEdGraphPin* HoveredGraphPin = HoveredGraphPinHandle.GetPin();
360     Если (SourceGraphPin && TargetGraphPin && HoveredGraphPin)
362       Объявляет — const UEdGraph* Graph = SourceGraphPinHandle.GetGraph();
363       Если (Graph)
365         Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_RelinkConnection", "Relink Connection"));
367         Записывает в Schema значение Graph->GetSchema()
368         Объявляет — const TArray<UEdGraphNode*> SelectedGraphNodes = GraphPanel->GetSelectedGraphNodes();
369         Записывает в bError значение !Schema->TryRelinkConnectionTarget(SourceGraphPinHandle.GetPin(), TargetGraphPin, HoveredGraphPinHandle.GetPin(), SelectedGraphNodes)
369         Если (!bError)
372           Объявляет — TArray<FEdGraphPinHandle> ModifiedGraphPinHandles = { SourceGraphPinHandle, TargetGraphPinHandle, HoveredGraphPinHandle };
373           Перебор — for (const FEdGraphPinHandle& PinHandle : ModifiedGraphPinHandles)
375             Если (PinHandle.GetPin() && !PinHandle.GetPin()->IsPendingKill() && PinHandle.GetNode())
377               Вызывает NodeList.Add(PinHandle.GetNode())
384     Выходит из ближайшего цикла или switch — break;
389 Цикл — for (auto It = NodeList.CreateConstIterator(); It; ++It)
391   Если (UEdGraphNode* Node = It->GetNode())
393     Вызывает Node->NodeConnectionListChanged()
397 Если ( Schema && Schema->ShouldShowPanelContextMenuForIncompatibleConnections() && NodeList.IsEmpty())
401   Объявляет — TArray<UEdGraphPin*> PinObjects;
402   Вызывает ValidateGraphPinList(/*out*/ PinObjects)
403   Если (UEdGraphPin* CurrentHoveredPin = GetHoveredPin())
405     Если (PinObjects.Contains(CurrentHoveredPin))
407       Вызывает PinObjects.Reset()
409     Иначе
411       Вызывает PinObjects.Add(CurrentHoveredPin)
415   Если (PinObjects.Num() > 0 )
417     Объявляет — TSharedPtr<SWidget> WidgetToFocus = GraphPanel->SummonContextMenu( ScreenPosition, GraphPosition, nullptr, nullptr, PinObjects);
419     Если (WidgetToFocus.IsValid())
421       Возвращает FReply::Handled().SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly)
426 Если (bError)
428   Возвращает FReply::Unhandled()
431 Возвращает FReply::Handled()
```

<a id="sym-1038162"></a>

## FDragConnection::DroppedOnNode

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 434 · function

```
FReply FDragConnection::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 434–491

```
436 Если (DragMode != EDragMode::CreateConnection)
438   Возвращает FReply::Unhandled()
441 Объявляет — bool bHandledPinDropOnNode = false;
442 Объявляет — UEdGraphNode* NodeOver = GetHoveredNode();
444 Если (NodeOver)
447   Объявляет — TArray<UEdGraphPin*> ValidSourcePins;
448   Вызывает ValidateGraphPinList(/*out*/ ValidSourcePins)
450   Если (ValidSourcePins.Num())
452     Перебор — for (UEdGraphPin* SourcePin : ValidSourcePins)
455       Объявляет — const UEdGraphSchema* SourcePinSchema = SourcePin->GetSchema();
456       Вызывает SourcePinSchema->SetPinBeingDroppedOnNode(SourcePin)
459       Объявляет — FText ResponseText;
460       Если (SourcePin->GetOwningNode() != NodeOver && SourcePinSchema->SupportsDropPinOnNode(NodeOver, SourcePin->PinType, SourcePin->Direction, ResponseText))
462         Записывает в bHandledPinDropOnNode значение true
465         Объявляет — const FName PinName = SourcePin->PinFriendlyName.IsEmpty()? SourcePin->PinName : *SourcePin->PinFriendlyName.ToString();
467         Объявляет — const FScopedTransaction Transaction((SourcePin->Direction == EGPD_Output) ? NSLOCTEXT("UnrealEd", "AddInParam", "Add In Parameter" ) : NSLOCTEXT("UnrealEd", "AddOutParam", "Add Out Parameter"));
469         Объявляет — UEdGraphPin* EdGraphPin = NodeOver->GetSchema()->DropPinOnNode(GetHoveredNode(), PinName, SourcePin->PinType, SourcePin->Direction);
472         Если (SourcePin->GetOwningNodeUnchecked() && EdGraphPin)
474           Вызывает SourcePin->Modify()
475           Вызывает EdGraphPin->Modify()
476           Вызывает SourcePinSchema->TryCreateConnection(SourcePin, EdGraphPin)
481       Если (!bHandledPinDropOnNode && !ResponseText.IsEmpty())
483         Записывает в bHandledPinDropOnNode значение true
486       Вызывает SourcePinSchema->SetPinBeingDroppedOnNode(nullptr)
490 Возвращает bHandledPinDropOnNode? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1038163"></a>

## FDragConnection::DroppedOnPanel

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 493 · function

```
FReply FDragConnection::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 493–511

```
495 Если (DragMode != EDragMode::CreateConnection)
497   Возвращает FReply::Unhandled()
501 Объявляет — TArray<UEdGraphPin*> PinObjects;
502 Вызывает ValidateGraphPinList(/*out*/ PinObjects)
505 Объявляет — TSharedPtr<SWidget> WidgetToFocus = GraphPanel->SummonContextMenu(ScreenPosition, GraphPosition, NULL, NULL, PinObjects);
508 Возвращает (WidgetToFocus.IsValid()) ? FReply::Handled().SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly) : FReply::Handled()
```

<a id="sym-1038164"></a>

## FDragConnection::ValidateGraphPinList

Source/Editor/GraphEditor/Private/DragConnection.cpp, строка 514 · function

```
void FDragConnection::ValidateGraphPinList(TArray<UEdGraphPin * > & OutValidPins)
```

AST · строки 514–524

```
516 Вызывает OutValidPins.Empty(DraggingPins.Num())
517 Перебор — for (const FGraphPinHandle& PinHandle : DraggingPins)
519   Если (UEdGraphPin* GraphPin = PinHandle.GetPinObj(*GraphPanel))
521     Вызывает OutValidPins.Add(GraphPin)
```

<a id="sym-1038165"></a>

## FDragConnection::New

Source/Editor/GraphEditor/Private/DragConnection.h, строка 32 · prototype

```
TSharedRef<FDragConnection> FDragConnection::New(const TSharedRef<SGraphPanel> & InGraphPanel,const FDraggedPinTable & InStartingPins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038156)

<a id="sym-1038166"></a>

## FDragConnection::OnDrop

Source/Editor/GraphEditor/Private/DragConnection.h, строка 35 · prototype

```
void FDragConnection::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038157)

Комментарий исходника

```
FDragDropOperation interface
```

<a id="sym-1038167"></a>

## FDragConnection::HoverTargetChanged

Source/Editor/GraphEditor/Private/DragConnection.h, строка 39 · prototype

```
void FDragConnection::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038159)

Комментарий исходника

```
FGraphEditorDragDropAction interface
```

<a id="sym-1038168"></a>

## FDragConnection::DroppedOnPin

Source/Editor/GraphEditor/Private/DragConnection.h, строка 40 · prototype

```
FReply FDragConnection::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038161)

<a id="sym-1038169"></a>

## FDragConnection::DroppedOnNode

Source/Editor/GraphEditor/Private/DragConnection.h, строка 41 · prototype

```
FReply FDragConnection::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038162)

<a id="sym-1038170"></a>

## FDragConnection::DroppedOnPanel

Source/Editor/GraphEditor/Private/DragConnection.h, строка 42 · prototype

```
FReply FDragConnection::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038163)

<a id="sym-1038171"></a>

## FDragConnection::OnDragged

Source/Editor/GraphEditor/Private/DragConnection.h, строка 43 · prototype

```
void FDragConnection::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038158)

<a id="sym-1038172"></a>

## FDragConnection::ValidateGraphPinList

Source/Editor/GraphEditor/Private/DragConnection.h, строка 49 · prototype

```
void FDragConnection::ValidateGraphPinList(TArray<UEdGraphPin * > & OutValidPins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038164)

Комментарий исходника

```
Function to check validity of graph pins in the StartPins list. This check helps to prevent processing graph pins which are outdated.
```

<a id="sym-1038173"></a>

## FDragConnection::FDragConnection

Source/Editor/GraphEditor/Private/DragConnection.h, строка 55 · prototype

```
FDragConnection::FDragConnection(const TSharedRef<SGraphPanel> & GraphPanel,const FDraggedPinTable & DraggedPins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038160)

Комментарий исходника

```
Constructor: Make sure to call Construct() after factorying one of these
```

<a id="sym-1038174"></a>

## FDragNode::New

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 31 · function

```
TSharedRef<FDragNode> FDragNode::New(const TSharedRef<SGraphPanel> & InGraphPanel,const TSharedRef<SGraphNode> & InDraggedNode)
```

AST · строки 31–40

```
33 Объявляет — TSharedRef<FDragNode> Operation = MakeShareable(new FDragNode);
34 Записывает в Operation->GraphPanel значение InGraphPanel
35 Вызывает Operation->DraggedNodes.Add(InDraggedNode)
37 Записывает в Operation->DecoratorAdjust значение FSlateApplication::Get().GetCursorSize()
38 Вызывает Operation->Construct()
39 Возвращает Operation
```

<a id="sym-1038175"></a>

## FDragNode::New

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 42 · function

```
TSharedRef<FDragNode> FDragNode::New(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphNode>> & InDraggedNodes)
```

AST · строки 42–50

```
44 Объявляет — TSharedRef<FDragNode> Operation = MakeShareable(new FDragNode);
45 Записывает в Operation->GraphPanel значение InGraphPanel
46 Записывает в Operation->DraggedNodes значение InDraggedNodes
47 Записывает в Operation->DecoratorAdjust значение FSlateApplication::Get().GetCursorSize()
48 Вызывает Operation->Construct()
49 Возвращает Operation
```

<a id="sym-1038176"></a>

## FDragNode::GetNodes

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 52 · function

```
const TArray<TSharedRef<SGraphNode>> & FDragNode::GetNodes() const
```

Границы Ctags · строки 52–55

```
54 Возвращает DraggedNodes
```

<a id="sym-1038177"></a>

## FDragNode::IsValidOperation

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 57 · function

```
bool FDragNode::IsValidOperation() const
```

AST · строки 57–60

```
59 Возвращает bValidOperation
```

<a id="sym-1038178"></a>

## FDragNode::GetGraphNodeForSGraphNode

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 62 · function

```
UEdGraphNode * FDragNode::GetGraphNodeForSGraphNode(TSharedRef<SGraphNode> & SNode)
```

Возвращает результат SNode->GetNodeObj без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SNode->GetNodeObj()
```

<a id="sym-1038179"></a>

## FDragNode::OnDragged

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 67 · function

```
void FDragNode::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 67–75

```
69 Объявляет — FVector2f TargetPosition = DragDropEvent.GetScreenSpacePosition();
72 Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition() + DecoratorAdjust)
74 Вызывает GraphPanel->RequestDeferredPan(TargetPosition)
```

<a id="sym-1038180"></a>

## FDragNode::HoverTargetChanged

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 77 · function

```
void FDragNode::HoverTargetChanged()
```

AST · строки 77–164

```
79 Объявляет — TArray<FPinConnectionResponse> UniqueMessages;
80 Объявляет — UEdGraphNode* TargetNodeObj = GetHoveredNode();
82 Если (TargetNodeObj != NULL)
85   Цикл — for (TArray< TSharedRef<SGraphNode> >::TIterator NodeIterator(DraggedNodes); NodeIterator; ++NodeIterator)
87     Объявляет — UEdGraphNode* DraggedNodeObj = GetGraphNodeForSGraphNode(*NodeIterator);
90     Объявляет — UEdGraph* GraphObj = DraggedNodeObj->GetGraph();
93     Объявляет — const FPinConnectionResponse Response = GraphObj->GetSchema()->CanMergeNodes( DraggedNodeObj, TargetNodeObj );
95     Вызывает UniqueMessages.AddUnique(Response)
100 Если (UniqueMessages.Num() == 0)
102   Записывает в bValidOperation значение false
104   Вызывает SetSimpleFeedbackMessage( FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")), FLinearColor::White, NSLOCTEXT("GraphEditor.Feedback", "DragNode", "This node cannot be placed here."))
109 Иначе
111   Записывает в bValidOperation значение true
113   Объявляет — TSharedRef<SVerticalBox> FeedbackBox = SNew(SVerticalBox);
114   Цикл — for (auto ResponseIt = UniqueMessages.CreateConstIterator(); ResponseIt; ++ResponseIt)
117     Объявляет — const FSlateBrush* StatusSymbol = NULL;
119     Выбор ветви — switch (ResponseIt->Response)
121       Ветка CONNECT_RESPONSE_MAKE
122         Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
123         Выходит из ближайшего цикла или switch — break;
125       Ветка CONNECT_RESPONSE_DISALLOW
126       Ветка default
127         Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
128         Записывает в bValidOperation значение false
129         Выходит из ближайшего цикла или switch — break;
133     Операция — FeedbackBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SImage) .Image( StatusSymbol ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( ResponseIt->Message ) ] ]
152   Цикл — for (int32 i=0; i < DraggedNodes.Num(); i++)
154     Операция — FeedbackBox->AddSlot() .AutoHeight() [ DraggedNodes[i] ]
162   Вызывает SetFeedbackMessage(FeedbackBox)
```

<a id="sym-1038181"></a>

## FDragNode::DroppedOnNode

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 166 · function

```
FReply FDragNode::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FReply::Handled()
```

<a id="sym-1038182"></a>

## FDragNode::DroppedOnPanel

Source/Editor/GraphEditor/Private/DragNode.cpp, строка 171 · function

```
FReply FDragNode::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FReply::Handled()
```

<a id="sym-1038183"></a>

## FDragNode::DRAG_DROP_OPERATOR_TYPE

Source/Editor/GraphEditor/Private/DragNode.h, строка 24 · prototype

```
FDragNode::DRAG_DROP_OPERATOR_TYPE(FDragNode,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1038184"></a>

## FDragNode::New

Source/Editor/GraphEditor/Private/DragNode.h, строка 28 · prototype

```
UE_API TSharedRef<FDragNode> FDragNode::New(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphNode>> & InDraggedNodes)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038175)

<a id="sym-1038185"></a>

## FDragNode::HoverTargetChanged

Source/Editor/GraphEditor/Private/DragNode.h, строка 31 · prototype

```
UE_API void FDragNode::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038180)

Комментарий исходника

```
FGraphEditorDragDropAction interface
```

<a id="sym-1038186"></a>

## FDragNode::DroppedOnNode

Source/Editor/GraphEditor/Private/DragNode.h, строка 32 · prototype

```
UE_API FReply FDragNode::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038181)

<a id="sym-1038187"></a>

## FDragNode::DroppedOnPanel

Source/Editor/GraphEditor/Private/DragNode.h, строка 33 · prototype

```
UE_API FReply FDragNode::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038182)

<a id="sym-1038188"></a>

## FDragNode::OnDragged

Source/Editor/GraphEditor/Private/DragNode.h, строка 35 · prototype

```
UE_API void FDragNode::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038179)

Комментарий исходника

```
virtual void OnDragBegin( const TSharedRef<class SGraphPin>& InPin) override;
```

<a id="sym-1038189"></a>

## FDragNode::GetNodes

Source/Editor/GraphEditor/Private/DragNode.h, строка 38 · prototype

```
UE_API const TArray<TSharedRef<SGraphNode>> & FDragNode::GetNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038176)

<a id="sym-1038190"></a>

## FDragNode::IsValidOperation

Source/Editor/GraphEditor/Private/DragNode.h, строка 40 · prototype

```
UE_API bool FDragNode::IsValidOperation() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038177)

<a id="sym-1038191"></a>

## FDragNode::GetGraphNodeForSGraphNode

Source/Editor/GraphEditor/Private/DragNode.h, строка 45 · prototype

```
UE_API UEdGraphNode * FDragNode::GetGraphNodeForSGraphNode(TSharedRef<SGraphNode> & SNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038178)

<a id="sym-1038192"></a>

## FFindInGraphResult::FFindInGraphResult

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 17 · function

```
FFindInGraphResult::FFindInGraphResult(const FCreateParams & InCreateParams)
```

AST · строки 17–34

```
18 Инициализирует — : Parent(InCreateParams.Parent) , Value(InCreateParams.Value) , DuplicationIndex(InCreateParams.DuplicationIndex) , Class(InCreateParams.Class) , Pin(InCreateParams.Pin) , GraphNode(InCreateParams.GraphNode)
25 Если (!Class && InCreateParams.GraphNode)
27   Записывает в Class значение InCreateParams.GraphNode->GetClass()
30 Если (GraphNode.IsValid())
32   Записывает в CommentText значение GraphNode->NodeComment
```

<a id="sym-1038193"></a>

## FFindInGraphResult::JumpToNode

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 36 · function

```
void FFindInGraphResult::JumpToNode(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit,const UEdGraphNode * InNode) const
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1038194"></a>

## FFindInGraphResult::OnClick

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 40 · function

```
FReply FFindInGraphResult::OnClick(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit)
```

AST · строки 40–51

```
42 Если (GraphNode.IsValid())
44   Вызывает JumpToNode(AssetEditorToolkit, GraphNode.Get())
46 Иначе
46   Если (UEdGraphPin* ResolvedPin = Pin.Get())
48     Вызывает JumpToNode(AssetEditorToolkit, ResolvedPin->GetOwningNode())
50 Возвращает FReply::Handled()
```

<a id="sym-1038195"></a>

## FFindInGraphResult::GetCategory

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 53 · function

```
FText FFindInGraphResult::GetCategory() const
```

AST · строки 53–61

```
55 Если (Class == nullptr && Pin.Get())
57   Возвращает LOCTEXT("PinCategory", "Pin")
60 Возвращает LOCTEXT("NodeCategory", "Node")
```

<a id="sym-1038196"></a>

## FFindInGraphResult::CreateIcon

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 63 · function

```
TSharedRef<SWidget> FFindInGraphResult::CreateIcon() const
```

AST · строки 63–93

```
65 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
66 Объявляет — const FSlateBrush* Brush = NULL;
67 Если (UEdGraphPin* ResolvedPin = Pin.Get())
69   Если (ResolvedPin->PinType.IsArray())
71     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.ArrayPinIcon"))
73   Иначе
73     Если (ResolvedPin->PinType.bIsReference)
75       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.RefPinIcon"))
77     Иначе
79       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.PinIcon"))
81   Объявляет — const UEdGraphSchema* Schema = ResolvedPin->GetSchema();
82   Записывает в IconColor значение Schema->GetPinTypeColor(ResolvedPin->PinType)
84 Иначе
84   Если (GraphNode.IsValid())
86     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.NodeGlyph"))
89 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(GetCategory())
```

<a id="sym-1038197"></a>

## FFindInGraphResult::GetCommentText

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 95 · function

```
FString FFindInGraphResult::GetCommentText() const
```

AST · строки 95–98

```
97 Возвращает CommentText
```

<a id="sym-1038198"></a>

## FFindInGraphResult::GetValueText

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 100 · function

```
FString FFindInGraphResult::GetValueText() const
```

AST · строки 100–131

```
102 Объявляет — FString DisplayVal;
104 Если (UEdGraphPin* ResolvedPin = Pin.Get())
106   Если ((!ResolvedPin->DefaultValue.IsEmpty() || !ResolvedPin->AutogeneratedDefaultValue.IsEmpty() || ResolvedPin->DefaultObject || !ResolvedPin->DefaultTextValue.IsEmpty()) && (ResolvedPin->Direction == EGPD_Input) && (ResolvedPin->LinkedTo.Num() == 0))
110     Если (ResolvedPin->DefaultObject)
112       Объявляет — const AActor* DefaultActor = Cast<AActor>(ResolvedPin->DefaultObject);
113       Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), DefaultActor ? *DefaultActor->GetActorLabel() : *ResolvedPin->DefaultObject->GetName())
115     Иначе
115       Если (!ResolvedPin->DefaultValue.IsEmpty())
117         Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), *ResolvedPin->DefaultValue)
119       Иначе
119         Если (!ResolvedPin->AutogeneratedDefaultValue.IsEmpty())
121           Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), *ResolvedPin->AutogeneratedDefaultValue)
123         Иначе
123           Если (!ResolvedPin->DefaultTextValue.IsEmpty())
125             Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), *ResolvedPin->DefaultTextValue.ToString())
130 Возвращает DisplayVal
```

<a id="sym-1038199"></a>

## SFindInGraph::Construct

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 136 · function

```
void SFindInGraph::Construct(const FArguments & InArgs,TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit)
```

AST · строки 136–173

```
138 Записывает в AssetEditorToolkitPtr значение InAssetEditorToolkit
140 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("GraphSearchHint", "Search")) .OnTextChanged(this, &SFindInGraph::OnSearchTextChanged) .OnTextCommitted(this, &SFindInGraph::OnSearchTextCommitted) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInGraph::OnGenerateRow) .OnGetChildren(this, &SFindInGraph::OnGetChildren) .OnSelectionChanged(this, &SFindInGraph::OnTreeSelectionChanged) .OnMouseButtonDoubleClick(this, &SFindInGraph::OnTreeSelectionDoubleClick) .SelectionMode(ESelectionMode::Multi) ] ] ]
```

<a id="sym-1038200"></a>

## SFindInGraph::FocusForUse

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 175 · function

```
void SFindInGraph::FocusForUse()
```

AST · строки 175–183

```
178 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
179 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
182 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-1038201"></a>

## SFindInGraph::MakeSearchResult

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 185 · function

```
TSharedPtr<FFindInGraphResult> SFindInGraph::MakeSearchResult(const FFindInGraphResult::FCreateParams & InParams)
```

AST · строки 185–188

```
187 Возвращает MakeShared<FFindInGraphResult>(InParams)
```

<a id="sym-1038202"></a>

## SFindInGraph::OnSearchTextChanged

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 190 · function

```
void SFindInGraph::OnSearchTextChanged(const FText & Text)
```

AST · строки 190–193

```
192 Записывает в SearchValue значение Text.ToString()
```

<a id="sym-1038203"></a>

## SFindInGraph::OnSearchTextCommitted

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 195 · function

```
void SFindInGraph::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 195–201

```
197 Если (CommitType == ETextCommit::OnEnter)
199   Вызывает InitiateSearch()
```

<a id="sym-1038204"></a>

## SFindInGraph::InitiateSearch

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 203 · function

```
void SFindInGraph::InitiateSearch()
```

AST · строки 203–258

```
205 Объявляет — TArray<FString> Tokens;
206 Если (SearchValue.Contains("\"") && SearchValue.ParseIntoArray(Tokens, TEXT("\""), true) > 0)
208   Перебор — for (FString& Token : Tokens)
211     Записывает в Token значение Token.TrimQuotes()
214     Записывает в Token значение Token.Replace(TEXT(" "), TEXT(""))
219   Операция — struct FRemoveMatchingStrings { bool operator()(const FString& RemovalCandidate) const { return RemovalCandidate.IsEmpty(); } }
226   Вызывает Tokens.RemoveAll(FRemoveMatchingStrings())
228 Иначе
231   Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
234 Перебор — for (FSearchResult& ItemFound : ItemsFound)
236   Вызывает TreeView->SetItemExpansion(ItemFound, false)
238 Вызывает ItemsFound.Empty()
240 Если (Tokens.Num() > 0)
242   Записывает в HighlightText значение FText::FromString(SearchValue)
243   Вызывает MatchTokens(Tokens)
247 Если (ItemsFound.Num() == 0)
249   Вызывает ItemsFound.Add(MakeSearchResult({ LOCTEXT("GraphSearchNoResults", "No Results found").ToString() }))
252 Вызывает TreeView->RequestTreeRefresh()
254 Перебор — for (FSearchResult& ItemFound : ItemsFound)
256   Вызывает TreeView->SetItemExpansion(ItemFound, true)
```

<a id="sym-1038205"></a>

## SFindInGraph::InitiateSearch::FRemoveMatchingStrings::operator ()

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 221 · function

```
bool SFindInGraph::InitiateSearch::FRemoveMatchingStrings::operator ()(const FString & RemovalCandidate) const
```

Возвращает результат RemovalCandidate.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает RemovalCandidate.IsEmpty()
```

<a id="sym-1038206"></a>

## SFindInGraph::GetGraph

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 260 · function

```
const UEdGraph * SFindInGraph::GetGraph()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 260–263

```
262 Возвращает nullptr
```

<a id="sym-1038207"></a>

## SFindInGraph::MatchTokens

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 265 · function

```
void SFindInGraph::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 265–273

```
267 Вызывает RootSearchResult.Reset()
269 Если (const UEdGraph* Graph = GetGraph())
271   Вызывает MatchTokensInGraph(Graph, Tokens)
```

<a id="sym-1038208"></a>

## SFindInGraph::MatchTokensInNode

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 275 · function

```
bool SFindInGraph::MatchTokensInNode(const UEdGraphNode * Node,const TArray<FString> & Tokens)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 275–278

```
277 Возвращает false
```

<a id="sym-1038209"></a>

## SFindInGraph::MatchTokensInGraph

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 280 · function

```
void SFindInGraph::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

AST · строки 280–348

```
282 Если (!Graph)
284   Завершает вызов без значения
287 Записывает в RootSearchResult значение MakeSearchResult({ FString("GraphSearchTreeRoot") })
289 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
291   Объявляет — const FString NodeName = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString();
292   Объявляет — const FString NodeType = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
294   Объявляет — FSearchResult NodeResult = MakeSearchResult( { .Value = NodeName == NodeType ? NodeName : NodeName + " - " + NodeType, .Parent = RootSearchResult, .GraphNode = Node });
301   Объявляет — FString NodeSearchString = NodeName + NodeType + Node->NodeComment;
302   Записывает в NodeSearchString значение NodeSearchString.Replace(TEXT(" "), TEXT(""))
304   Объявляет — bool bNodeMatchesSearch = StringMatchesSearchTokens(Tokens, NodeSearchString);
307   Если (!bNodeMatchesSearch)
309     Записывает в bNodeMatchesSearch значение MatchTokensInNode(Node, Tokens)
312   Перебор — for (UEdGraphPin* Pin : Node->Pins)
314     Если (Pin && Pin->PinFriendlyName.CompareTo(FText::FromString(TEXT(" "))) != 0)
316       Объявляет — FText PinName = Pin->GetSchema()->GetPinDisplayName(Pin);
317       Объявляет — FString PinSearchString = Pin->PinName.ToString() + Pin->PinFriendlyName.ToString() + Pin->DefaultValue + Pin->PinType.PinCategory.ToString() + Pin->PinType.PinSubCategory.ToString() + (Pin->PinType.PinSubCategoryObject.IsValid() ? Pin->PinType.PinSubCategoryObject.Get()->GetFullName() : TEXT(""));
324       Записывает в PinSearchString значение PinSearchString.Replace(TEXT(" "), TEXT(""))
325       Если (StringMatchesSearchTokens(Tokens, PinSearchString))
327         Объявляет — FSearchResult PinResult = MakeSearchResult( { .Value = PinName.ToString(), .Parent = NodeResult, .Pin = Pin });
333         Вызывает NodeResult->Children.Add(PinResult)
338   Если ((NodeResult->Children.Num() > 0) || bNodeMatchesSearch)
340     Вызывает ItemsFound.Add(NodeResult)
344 Перебор — for (const UEdGraph* Subgraph : Graph->SubGraphs)
346   Вызывает MatchTokensInGraph(Subgraph, Tokens)
```

<a id="sym-1038210"></a>

## SFindInGraph::OnGenerateRow

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 350 · function

```
TSharedRef<ITableRow> SFindInGraph::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 350–395

```
352 Объявляет — FString CommentText = InItem->GetCommentText();
354 Возвращает SNew(STableRow< TSharedPtr<FFindInGraphResult> >, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ InItem->CreateIcon() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(FText::FromString(InItem->Value)) .HighlightText(HighlightText) .ToolTipText(FText::Format(LOCTEXT("GraphResultSearchToolTipFmt", "{0} : {1}"), InItem->GetCategory(), FText::FromString(InItem->Value))) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetValueText())) .HighlightText(HighlightText) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(CommentText.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("NodeCommentFmt", "Node Comment:[{0}]"), FText::FromString(CommentText))) .ColorAndOpacity(FLinearColor::Yellow) .HighlightText(HighlightText) ] ]
```

<a id="sym-1038211"></a>

## SFindInGraph::OnGetChildren

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 397 · function

```
void SFindInGraph::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

AST · строки 397–400

```
399 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-1038212"></a>

## SFindInGraph::OnTreeSelectionChanged

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 402 · function

```
void SFindInGraph::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type)
```

AST · строки 402–408

```
404 Если (Item.IsValid())
406   Вызывает Item->OnClick(AssetEditorToolkitPtr)
```

<a id="sym-1038213"></a>

## SFindInGraph::OnTreeSelectionDoubleClick

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 410 · function

```
void SFindInGraph::OnTreeSelectionDoubleClick(FSearchResult Item)
```

AST · строки 410–416

```
412 Если (Item.IsValid())
414   Вызывает Item->OnClick(AssetEditorToolkitPtr)
```

<a id="sym-1038214"></a>

## SFindInGraph::StringMatchesSearchTokens

Source/Editor/GraphEditor/Private/FindInGraph.cpp, строка 418 · function

```
bool SFindInGraph::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

AST · строки 418–431

```
420 Объявляет — bool bFoundAllTokens = true;
422 Перебор — for (const FString& Token : Tokens)
424   Если (!ComparisonString.Contains(Token))
426     Записывает в bFoundAllTokens значение false
427     Выходит из ближайшего цикла или switch — break;
430 Возвращает bFoundAllTokens
```

<a id="sym-1038215"></a>

## FGraphActionNodeImpl::NodeCompare

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 32 · prototype

```
bool FGraphActionNodeImpl::NodeCompare(TSharedPtr<FGraphActionNode> const & LhsMenuNodePtr,TSharedPtr<FGraphActionNode> const & RhsMenuNodePtr)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038217)

Комментарий исходника

```
Utility sort function. Compares nodes based off of section, grouping, and
type.

@param  LhsMenuNodePtr	The node to determine if it should come first.
@param  RhsMenuNodePtr	The node to determine if it should come second.
@return True if LhsMenuNodePtr should come before RhsMenuNodePtr.
```

<a id="sym-1038216"></a>

## FGraphActionNodeImpl::AlphabeticalNodeCompare

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 42 · prototype

```
bool FGraphActionNodeImpl::AlphabeticalNodeCompare(TSharedPtr<FGraphActionNode> const & LhsMenuNodePtr,TSharedPtr<FGraphActionNode> const & RhsMenuNodePtr)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038218)

Комментарий исходника

```
Utility sort function. Compares nodes based off of section, grouping, 
type, and then alphabetically.

@param  LhsMenuNodePtr	The node to determine if it should come first.
@param  RhsMenuNodePtr	The node to determine if it should come second.
@return True if LhsMenuNodePtr should come before RhsMenuNodePtr.
```

<a id="sym-1038217"></a>

## FGraphActionNodeImpl::NodeCompare

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 46 · function

```
bool FGraphActionNodeImpl::NodeCompare(TSharedPtr<FGraphActionNode> const & LhsMenuNodePtr,TSharedPtr<FGraphActionNode> const & RhsMenuNodePtr)
```

AST · строки 46–102

```
48 Объявляет — FGraphActionNode* LhsMenuNode = LhsMenuNodePtr.Get();
49 Объявляет — FGraphActionNode* RhsMenuNode = RhsMenuNodePtr.Get();
51 Объявляет — bool const bLhsIsCategory = LhsMenuNode->IsCategoryNode();
52 Объявляет — bool const bRhsIsCategory = RhsMenuNode->IsCategoryNode();
53 Объявляет — bool const bLhsIsSeparator = LhsMenuNode->IsSeparator();
54 Объявляет — bool const bRhsIsSeparator = RhsMenuNode->IsSeparator();
55 Объявляет — bool const bLhsIsSectionHeader = LhsMenuNode->IsSectionHeadingNode();
56 Объявляет — bool const bRhsIsSectionHeader = RhsMenuNode->IsSectionHeadingNode();
58 Если (LhsMenuNode->SectionID != RhsMenuNode->SectionID)
63   Если ((LhsMenuNode->SectionID == LhsMenuNode->ParentNode.Pin()->SectionID) && (LhsMenuNode->SectionID != FGraphActionNode::INVALID_SECTION_ID))
66     Возвращает true
68   Иначе
71     Возвращает (LhsMenuNode->SectionID < RhsMenuNode->SectionID)
74 Иначе
74   Если (bLhsIsSectionHeader != bRhsIsSectionHeader)
77     Возвращает bLhsIsSectionHeader
79   Иначе
79     Если (LhsMenuNode->Grouping != RhsMenuNode->Grouping)
82       Возвращает (LhsMenuNode->Grouping >= RhsMenuNode->Grouping)
85     Иначе
85       Если (bLhsIsSeparator != bRhsIsSeparator)
88         Возвращает bRhsIsSeparator
91       Иначе
91         Если (bLhsIsCategory != bRhsIsCategory)
93           Возвращает bLhsIsCategory
95         Иначе
100           Возвращает (LhsMenuNode->InsertOrder < RhsMenuNode->InsertOrder)
```

<a id="sym-1038218"></a>

## FGraphActionNodeImpl::AlphabeticalNodeCompare

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 105 · function

```
bool FGraphActionNodeImpl::AlphabeticalNodeCompare(TSharedPtr<FGraphActionNode> const & LhsMenuNodePtr,TSharedPtr<FGraphActionNode> const & RhsMenuNodePtr)
```

AST · строки 105–163

```
107 Объявляет — FGraphActionNode* LhsMenuNode = LhsMenuNodePtr.Get();
108 Объявляет — FGraphActionNode* RhsMenuNode = RhsMenuNodePtr.Get();
110 Объявляет — bool const bLhsIsCategory = LhsMenuNode->IsCategoryNode();
111 Объявляет — bool const bRhsIsCategory = RhsMenuNode->IsCategoryNode();
112 Объявляет — bool const bLhsIsSeparator = LhsMenuNode->IsSeparator();
113 Объявляет — bool const bRhsIsSeparator = RhsMenuNode->IsSeparator();
114 Объявляет — bool const bLhsIsSectionHeader = LhsMenuNode->IsSectionHeadingNode();
115 Объявляет — bool const bRhsIsSectionHeader = RhsMenuNode->IsSectionHeadingNode();
117 Если (LhsMenuNode->SectionID != RhsMenuNode->SectionID)
122   Если ((LhsMenuNode->SectionID == LhsMenuNode->ParentNode.Pin()->SectionID) && (LhsMenuNode->SectionID != FGraphActionNode::INVALID_SECTION_ID))
125     Возвращает true
127   Иначе
130     Возвращает (LhsMenuNode->SectionID < RhsMenuNode->SectionID)
133 Иначе
133   Если (bLhsIsSectionHeader != bRhsIsSectionHeader)
136     Возвращает bLhsIsSectionHeader
138   Иначе
138     Если (LhsMenuNode->Grouping != RhsMenuNode->Grouping)
141       Возвращает (LhsMenuNode->Grouping >= RhsMenuNode->Grouping)
144     Иначе
144       Если (bLhsIsSeparator != bRhsIsSeparator)
147         Возвращает bRhsIsSeparator
150       Иначе
150         Если (bLhsIsCategory != bRhsIsCategory)
152           Возвращает bLhsIsCategory
154         Иначе
154           Если (bLhsIsCategory)
157             Возвращает (LhsMenuNode->GetDisplayName().ToString() <= RhsMenuNode->GetDisplayName().ToString())
159           Иначе
161             Возвращает (LhsMenuNode->GetDisplayName().CompareTo(RhsMenuNode->GetDisplayName()) <= 0)
```

<a id="sym-1038219"></a>

## FGraphActionNode::NewRootNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 170 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::NewRootNode()
```

AST · строки 170–174

```
173 Возвращает MakeShareable(new FGraphActionNode(FGraphActionNodeImpl::DEFAULT_GROUPING, INVALID_SECTION_ID))
```

<a id="sym-1038220"></a>

## FGraphActionNode::FGraphActionNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 177 · function

```
FGraphActionNode::FGraphActionNode(int32 InGrouping,int32 InSectionID)
```

AST · строки 177–184

```
178 Инициализирует — : SectionID(InSectionID) , Grouping(InGrouping) , bPendingRenameRequest(false) , InsertOrder(0) , TotalLeafs(0)
183 Пустое тело функции.
```

<a id="sym-1038221"></a>

## FGraphActionNode::FGraphActionNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 187 · function

```
FGraphActionNode::FGraphActionNode(const TSharedPtr<FEdGraphSchemaAction> & InAction,int32 InGrouping,int32 InSectionID)
```

AST · строки 187–195

```
188 Инициализирует — : SectionID(InSectionID) , Grouping(InGrouping) , Action(InAction) , bPendingRenameRequest(false) , InsertOrder(0) , TotalLeafs(0)
194 Пустое тело функции.
```

<a id="sym-1038222"></a>

## FGraphActionNode::AddChild

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 198 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::AddChild(const TSharedPtr<FEdGraphSchemaAction> & InAction)
```

AST · строки 198–211

```
200 Объявляет — const TArray<FString>& CategoryStack = InAction->GetCategoryChain();
202 Объявляет — TSharedPtr<FGraphActionNode> ActionNode = FGraphActionNode::NewActionNode(InAction);
203 Если (!ActionNode->IsCategoryNode() && !ActionNode->IsSectionHeadingNode())
205   Операция — ++TotalLeafs
208 Вызывает AddChildRecursively(CategoryStack, 0, ActionNode)
210 Возвращает ActionNode
```

<a id="sym-1038223"></a>

## FGraphActionNode::AddChild

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 214 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FGraphActionNode> FGraphActionNode::AddChild(FGraphActionListBuilderBase::ActionGroup const & ActionSet)
```

AST · строки 214–227

```
216 Объявляет — const TArray<FString>& CategoryStack = ActionSet.GetCategoryChain();
218 Объявляет — TSharedPtr<FGraphActionNode> ActionNode = FGraphActionNode::NewActionNode(ActionSet.Actions[0]);
219 Если (!ActionNode->IsCategoryNode() && !ActionNode->IsSectionHeadingNode())
221   Операция — ++TotalLeafs
224 Вызывает AddChildRecursively(CategoryStack, 0, ActionNode)
226 Возвращает ActionNode
```

<a id="sym-1038224"></a>

## FGraphActionNode::AddChildAlphabetical

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 231 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<FGraphActionNode> FGraphActionNode::AddChildAlphabetical(const TSharedPtr<FEdGraphSchemaAction> & InAction)
```

AST · строки 231–262

```
233 Объявляет — TSharedPtr<FGraphActionNode> ActionNode = FGraphActionNode::NewActionNode(InAction);
234 Вызывает check(ActionNode->SectionID == INVALID_SECTION_ID)
236 Если (!ActionNode->IsCategoryNode() && !ActionNode->IsSectionHeadingNode())
238   Операция — ++TotalLeafs
242 Вызывает AddChildGrouping(ActionNode, this->AsShared(), true)
245 Объявляет — FGraphActionNode* OwningCategory = this;
246 Объявляет — const TArray<FString>& CategoryStack = InAction->GetCategoryChain();
247 Перебор — for (const FString& CategorySection : CategoryStack)
249   Объявляет — TSharedPtr<FGraphActionNode> CategoryNode = OwningCategory->FindMatchingParent(CategorySection, ActionNode);
250   Если (!CategoryNode.IsValid())
252     Записывает в CategoryNode значение NewCategoryNode(CategorySection, ActionNode->Grouping, ActionNode->SectionID)
253     Вызывает OwningCategory->InsertChildAlphabetical(CategoryNode)
256   Записывает в OwningCategory значение CategoryNode.Get()
260 Вызывает OwningCategory->InsertChildAlphabetical(ActionNode)
261 Возвращает ActionNode
```

<a id="sym-1038225"></a>

## FGraphActionNode::AddChildAlphabetical

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 265 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FGraphActionNode> FGraphActionNode::AddChildAlphabetical(FGraphActionListBuilderBase::ActionGroup const & ActionSet)
```

AST · строки 265–296

```
267 Объявляет — TSharedPtr<FGraphActionNode> ActionNode = FGraphActionNode::NewActionNode(ActionSet.Actions[0]);
268 Вызывает check(ActionNode->SectionID == INVALID_SECTION_ID)
270 Если (!ActionNode->IsCategoryNode() && !ActionNode->IsSectionHeadingNode())
272   Операция — ++TotalLeafs
276 Вызывает AddChildGrouping(ActionNode, this->AsShared(), true)
279 Объявляет — FGraphActionNode* OwningCategory = this;
280 Объявляет — const TArray<FString>& CategoryStack = ActionSet.GetCategoryChain();
281 Перебор — for (const FString& CategorySection : CategoryStack)
283   Объявляет — TSharedPtr<FGraphActionNode> CategoryNode = OwningCategory->FindMatchingParent(CategorySection, ActionNode);
284   Если (!CategoryNode.IsValid())
286     Записывает в CategoryNode значение NewCategoryNode(CategorySection, ActionNode->Grouping, ActionNode->SectionID)
287     Вызывает OwningCategory->InsertChildAlphabetical(CategoryNode)
290   Записывает в OwningCategory значение CategoryNode.Get()
294 Вызывает OwningCategory->InsertChildAlphabetical(ActionNode)
295 Возвращает ActionNode
```

<a id="sym-1038226"></a>

## FGraphActionNode::AddSection

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 300 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<FGraphActionNode> FGraphActionNode::AddSection(int32 InGrouping,int32 InSectionID)
```

AST · строки 300–313

```
302 Если ( !ChildSections.Contains(InSectionID) )
304   Вызывает ChildSections.Add(InSectionID)
306   Объявляет — TSharedPtr<FGraphActionNode> Section = NewSectionHeadingNode(SharedThis(this), InGrouping, InSectionID);
307   Вызывает InsertChild(Section)
309   Возвращает Section
312 Возвращает nullptr
```

<a id="sym-1038227"></a>

## FGraphActionNode::SortChildren

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 316 · function

```
void FGraphActionNode::SortChildren(bool bAlphabetically,bool bRecursive)
```

AST · строки 316–336

```
318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SGraphActionMenu::GenerateFilteredItems_SortNodes)
320 Если (bRecursive)
322   Перебор — for (TSharedPtr<FGraphActionNode>& ChildNode : Children)
324     Вызывает ChildNode->SortChildren(bAlphabetically, bRecursive)
328 Если (bAlphabetically)
330   Вызывает Children.Sort(FGraphActionNodeImpl::AlphabeticalNodeCompare)
332 Иначе
334   Вызывает Children.Sort(FGraphActionNodeImpl::NodeCompare)
```

<a id="sym-1038228"></a>

## FGraphActionNode::GetAllNodes

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 339 · function

```
void FGraphActionNode::GetAllNodes(TArray<TSharedPtr<FGraphActionNode>> & OutNodeArray) const
```

AST · строки 339–346

```
341 Перебор — for (TSharedPtr<FGraphActionNode> const& ChildNode : Children)
343   Вызывает OutNodeArray.Add(ChildNode)
344   Вызывает ChildNode->GetAllNodes(OutNodeArray)
```

<a id="sym-1038229"></a>

## FGraphActionNode::GetAllActionNodes

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 348 · function

```
void FGraphActionNode::GetAllActionNodes(TArray<TSharedPtr<FGraphActionNode>> & OutNodeArray) const
```

AST · строки 348–359

```
350 Перебор — for (TSharedPtr<FGraphActionNode> const& ChildNode : Children)
352   Если (ChildNode->IsActionNode())
354     Вызывает OutNodeArray.Add(ChildNode)
357   Вызывает ChildNode->GetAllActionNodes(OutNodeArray)
```

<a id="sym-1038230"></a>

## FGraphActionNode::GetLeafNodes

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 362 · function

```
void FGraphActionNode::GetLeafNodes(TArray<TSharedPtr<FGraphActionNode>> & OutLeafArray) const
```

AST · строки 362–377

```
364 Перебор — for (TSharedPtr<FGraphActionNode> const& ChildNode : Children)
366   Если (ChildNode->IsCategoryNode() || ChildNode->IsSectionHeadingNode())
368     Вызывает ChildNode->GetLeafNodes(OutLeafArray)
370   Иначе
370     Если (!ChildNode->IsGroupDividerNode())
374       Вызывает OutLeafArray.Add(ChildNode)
```

<a id="sym-1038231"></a>

## FGraphActionNode::GetTotalLeafNodes

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 379 · function

```
int32 FGraphActionNode::GetTotalLeafNodes() const
```

AST · строки 379–382

```
381 Возвращает TotalLeafs
```

<a id="sym-1038232"></a>

## FGraphActionNode::ExpandAllChildren

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 385 · function

```
void FGraphActionNode::ExpandAllChildren(TSharedPtr<STreeView<TSharedPtr<FGraphActionNode>>> TreeView,bool bRecursive)
```

AST · строки 385–402

```
387 Если (Children.Num() > 0)
389   Вызывает TreeView->SetItemExpansion(this->AsShared(), /*ShouldExpandItem =*/true)
390   Перебор — for (TSharedPtr<FGraphActionNode>& ChildNode : Children)
392     Если (bRecursive)
394       Вызывает ChildNode->ExpandAllChildren(TreeView)
396     Иначе
398       Вызывает TreeView->SetItemExpansion(ChildNode, /*ShouldExpandItem =*/true)
```

<a id="sym-1038233"></a>

## FGraphActionNode::ClearChildren

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 405 · function

```
void FGraphActionNode::ClearChildren()
```

AST · строки 405–412

```
407 Записывает в TotalLeafs значение 0
408 Вызывает Children.Empty()
409 Вызывает CategoryNodes.Empty()
410 Вызывает ChildGroupings.Empty()
411 Вызывает ChildSections.Empty()
```

<a id="sym-1038234"></a>

## FGraphActionNode::IsRootNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 415 · function

```
bool FGraphActionNode::IsRootNode() const
```

AST · строки 415–418

```
417 Возвращает (!IsActionNode() && !IsCategoryNode() && !ParentNode.IsValid())
```

<a id="sym-1038235"></a>

## FGraphActionNode::IsSectionHeadingNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 421 · function

```
bool FGraphActionNode::IsSectionHeadingNode() const
```

AST · строки 421–424

```
423 Возвращает (!IsActionNode() && !IsCategoryNode() && !IsRootNode() && (SectionID != INVALID_SECTION_ID))
```

<a id="sym-1038236"></a>

## FGraphActionNode::IsCategoryNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 427 · function

```
bool FGraphActionNode::IsCategoryNode() const
```

AST · строки 427–430

```
429 Возвращает (!IsActionNode() && !DisplayText.IsEmpty())
```

<a id="sym-1038237"></a>

## FGraphActionNode::IsActionNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 433 · function

```
bool FGraphActionNode::IsActionNode() const
```

Возвращает результат Action.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает Action.IsValid()
```

<a id="sym-1038238"></a>

## FGraphActionNode::IsGroupDividerNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 439 · function

```
bool FGraphActionNode::IsGroupDividerNode() const
```

AST · строки 439–442

```
441 Возвращает (!IsActionNode() && !IsCategoryNode() && !IsRootNode() && (SectionID == INVALID_SECTION_ID))
```

<a id="sym-1038239"></a>

## FGraphActionNode::IsSeparator

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 445 · function

```
bool FGraphActionNode::IsSeparator() const
```

AST · строки 445–448

```
447 Возвращает IsSectionHeadingNode() || IsGroupDividerNode()
```

<a id="sym-1038240"></a>

## FGraphActionNode::GetDisplayName

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 451 · function

```
FText const & FGraphActionNode::GetDisplayName() const
```

Границы Ctags · строки 451–454

```
453 Возвращает DisplayText
```

<a id="sym-1038241"></a>

## FGraphActionNode::GetCategoryPath

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 457 · function

```
FText FGraphActionNode::GetCategoryPath() const
```

AST · строки 457–477

```
459 Объявляет — FText CategoryPath;
460 Если (IsCategoryNode())
462   Записывает в CategoryPath значение DisplayText
465 Объявляет — TWeakPtr<FGraphActionNode> AncestorNode = ParentNode;
466 Цикл с условием — while (AncestorNode.IsValid())
468   Объявляет — const FText& AncestorDisplayText = AncestorNode.Pin()->DisplayText;
470   Если ( !AncestorDisplayText.IsEmpty() )
472     Записывает в CategoryPath значение FText::Format(FText::FromString(TEXT("{0}|{1}")), AncestorDisplayText, CategoryPath)
474   Записывает в AncestorNode значение AncestorNode.Pin()->GetParentNode()
476 Возвращает CategoryPath
```

<a id="sym-1038242"></a>

## FGraphActionNode::HasValidAction

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 480 · function

```
bool FGraphActionNode::HasValidAction() const
```

AST · строки 480–483

```
482 Возвращает GetPrimaryAction().IsValid()
```

<a id="sym-1038243"></a>

## FGraphActionNode::GetPrimaryAction

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 486 · function

```
TSharedPtr<FEdGraphSchemaAction> FGraphActionNode::GetPrimaryAction() const
```

AST · строки 486–489

```
488 Возвращает Action
```

<a id="sym-1038244"></a>

## FGraphActionNode::BroadcastRenameRequest

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 492 · function

```
bool FGraphActionNode::BroadcastRenameRequest()
```

AST · строки 492–504

```
494 Если (RenameRequestEvent.IsBound())
496   Вызывает RenameRequestEvent.Execute()
497   Записывает в bPendingRenameRequest значение false
499 Иначе
501   Записывает в bPendingRenameRequest значение true
503 Возвращает bPendingRenameRequest
```

<a id="sym-1038245"></a>

## FGraphActionNode::IsRenameRequestPending

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 507 · function

```
bool FGraphActionNode::IsRenameRequestPending() const
```

AST · строки 507–510

```
509 Возвращает bPendingRenameRequest
```

<a id="sym-1038246"></a>

## FGraphActionNode::GetLinearizedIndex

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 513 · function

```
int32 FGraphActionNode::GetLinearizedIndex(TSharedPtr<FGraphActionNode> Node) const
```

AST · строки 513–517

```
515 Объявляет — int32 Counter = 0;
516 Возвращает GetLinearizedIndex(Node, Counter)
```

<a id="sym-1038247"></a>

## FGraphActionNode::NewSectionHeadingNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 520 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::NewSectionHeadingNode(TWeakPtr<FGraphActionNode> Parent,int32 Grouping,int32 SectionID)
```

AST · строки 520–529

```
522 Вызывает checkSlow(SectionID != INVALID_SECTION_ID)
524 Объявляет — FGraphActionNode* SectionNode = new FGraphActionNode(Grouping, SectionID);
525 Записывает в SectionNode->ParentNode значение Parent
526 Вызывает checkSlow(Parent.IsValid())
528 Возвращает MakeShareable(SectionNode)
```

<a id="sym-1038248"></a>

## FGraphActionNode::NewCategoryNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 532 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::NewCategoryNode(FString const & Category,int32 Grouping,int32 SectionID)
```

AST · строки 532–538

```
534 Объявляет — FGraphActionNode* CategoryNode = new FGraphActionNode(Grouping, SectionID);
535 Записывает в CategoryNode->DisplayText значение FText::FromString(Category)
537 Возвращает MakeShareable(CategoryNode)
```

<a id="sym-1038249"></a>

## FGraphActionNode::NewActionNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 541 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::NewActionNode(const TSharedPtr<FEdGraphSchemaAction> & Action)
```

AST · строки 541–552

```
543 Объявляет — const int32 Grouping = FMath::Max(FGraphActionNodeImpl::DEFAULT_GROUPING, Action->GetGrouping());
544 Объявляет — const int32 SectionID = Action->GetSectionID();
546 Объявляет — FGraphActionNode* ActionNode = new FGraphActionNode(Action, Grouping, SectionID);
547 Объявляет — TSharedPtr<FEdGraphSchemaAction> PrimeAction = ActionNode->GetPrimaryAction();
548 Вызывает checkSlow(PrimeAction.IsValid())
549 Записывает в ActionNode->DisplayText значение PrimeAction->GetMenuDescription()
551 Возвращает MakeShareable(ActionNode)
```

<a id="sym-1038250"></a>

## FGraphActionNode::NewGroupDividerNode

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 555 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::NewGroupDividerNode(TWeakPtr<FGraphActionNode> Parent,int32 Grouping)
```

AST · строки 555–562

```
557 Объявляет — FGraphActionNode* DividerNode = new FGraphActionNode(Grouping, INVALID_SECTION_ID);
558 Записывает в DividerNode->ParentNode значение Parent
559 Вызывает checkSlow(Parent.IsValid())
561 Возвращает MakeShareable(DividerNode)
```

<a id="sym-1038251"></a>

## FGraphActionNode::AddChildRecursively

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 565 · function

```
void FGraphActionNode::AddChildRecursively(const TArray<FString> & CategoryStack,int32 Idx,TSharedPtr<FGraphActionNode> NodeToAdd)
```

AST · строки 565–608

```
567 Если (NodeToAdd->SectionID != INVALID_SECTION_ID)
569   Объявляет — TSharedPtr<FGraphActionNode> FoundSectionNode;
570   Перебор — for ( TSharedPtr<FGraphActionNode> const& ChildNode : Children )
572     Если ( NodeToAdd->SectionID == ChildNode->SectionID && ChildNode->IsSectionHeadingNode() )
574       Записывает в FoundSectionNode значение ChildNode
575       Выходит из ближайшего цикла или switch — break;
579   Если ( FoundSectionNode.IsValid() )
581     Вызывает FoundSectionNode->AddChildRecursively(CategoryStack, Idx, NodeToAdd)
582     Завершает вызов без значения
586 Если ( Idx < CategoryStack.Num() )
588   Объявляет — const FString& CategorySection = CategoryStack[Idx];
589   Операция — ++Idx
592   Объявляет — TSharedPtr<FGraphActionNode> ExistingNode = FindMatchingParent(CategorySection, NodeToAdd);
593   Если ( ExistingNode.IsValid() )
595     Вызывает ExistingNode->AddChildRecursively(CategoryStack, Idx, NodeToAdd)
597   Иначе
599     Объявляет — TSharedPtr<FGraphActionNode> CategoryNode = NewCategoryNode(CategorySection, NodeToAdd->Grouping, NodeToAdd->SectionID);
600     Вызывает InsertChild(CategoryNode)
601     Вызывает CategoryNode->AddChildRecursively(CategoryStack, Idx, NodeToAdd)
604 Иначе
606   Вызывает InsertChild(NodeToAdd)
```

<a id="sym-1038252"></a>

## FGraphActionNode::FindMatchingParent

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 611 · function

```
TSharedPtr<FGraphActionNode> FGraphActionNode::FindMatchingParent(FString const & ParentName,TSharedPtr<FGraphActionNode> NodeToAdd)
```

AST · строки 611–660

```
613 Объявляет — TSharedPtr<FGraphActionNode> FoundCategoryNode;
617 Объявляет — bool const bCanNestUnderActionNodes = NodeToAdd->IsActionNode() && NodeToAdd->GetPrimaryAction()->IsParentable();
619 Если (bCanNestUnderActionNodes)
622   Перебор — for (TSharedPtr<FGraphActionNode> const& ChildNode : Children)
624     Если (ChildNode->IsCategoryNode())
626       Если ((NodeToAdd->SectionID == ChildNode->SectionID) && (ParentName == ChildNode->DisplayText.ToString()))
629         Записывает в FoundCategoryNode значение ChildNode
630         Выходит из ближайшего цикла или switch — break;
633     Иначе
633       Если (bCanNestUnderActionNodes && ChildNode->IsActionNode())
638         Объявляет — FString ChildNodeName = FName::NameToDisplayString(ChildNode->DisplayText.ToString(), /*bIsBool =*/false);
641         Если (ChildNodeName == ParentName)
643           Записывает в FoundCategoryNode значение ChildNode
644           Выходит из ближайшего цикла или switch — break;
649 Иначе
652   Объявляет — TSharedPtr<FGraphActionNode>* PotentialCategoryNode = CategoryNodes.Find(ParentName);
653   Если (PotentialCategoryNode && (*PotentialCategoryNode)->SectionID == NodeToAdd->SectionID)
655     Записывает в FoundCategoryNode значение *PotentialCategoryNode
659 Возвращает FoundCategoryNode
```

<a id="sym-1038253"></a>

## FGraphActionNode::InsertChild

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 663 · function

```
void FGraphActionNode::InsertChild(TSharedPtr<FGraphActionNode> NodeToAdd)
```

AST · строки 663–709

```
665 Вызывает ensure(!NodeToAdd->IsRootNode())
668 Записывает в NodeToAdd->ParentNode значение this->AsShared()
670 Если (NodeToAdd->SectionID != INVALID_SECTION_ID)
673   Объявляет — bool const bAddSectionHeading = (NodeToAdd->SectionID != SectionID) && // make sure we already haven't already added a heading for this section !ChildSections.Contains(NodeToAdd->SectionID) && // if this node also has a category, use that over a section heading (!NodeToAdd->IsActionNode() || NodeToAdd->GetPrimaryAction()->GetCategory().IsEmpty());
679   Если (bAddSectionHeading)
681     Вызывает ChildSections.Add(NodeToAdd->SectionID)
684     Объявляет — TSharedPtr<FGraphActionNode> NewSection = NewSectionHeadingNode(NodeToAdd->ParentNode, NodeToAdd->Grouping, NodeToAdd->SectionID);
685     Вызывает InsertChild(NewSection)
687     Записывает в NodeToAdd->InsertOrder значение NewSection->Children.Num()
688     Вызывает NewSection->Children.Add(NodeToAdd)
689     Если (NodeToAdd->IsCategoryNode())
691       Вызывает NewSection->CategoryNodes.Add(NodeToAdd->DisplayText.ToString(), NodeToAdd)
693     Завершает вызов без значения
698 Иначе
700   Вызывает AddChildGrouping(NodeToAdd, NodeToAdd->ParentNode, false)
703 Записывает в NodeToAdd->InsertOrder значение Children.Num()
704 Вызывает Children.Add(NodeToAdd)
705 Если (NodeToAdd->IsCategoryNode())
707   Вызывает CategoryNodes.Add(NodeToAdd->DisplayText.ToString(), NodeToAdd)
```

<a id="sym-1038254"></a>

## FGraphActionNode::AddChildGrouping

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 712 · function

```
void FGraphActionNode::AddChildGrouping(TSharedPtr<FGraphActionNode> ActionNode,TWeakPtr<FGraphActionNode> Parent,bool bInsertAlphabetically)
```

AST · строки 712–746

```
714 Если (ChildGroupings.Find(ActionNode->Grouping))
716   Завершает вызов без значения
719 Если (ChildGroupings.Num() > 0)
721   Объявляет — int32 LowestGrouping = MAX_int32;
722   Перебор — for (int32 Group : ChildGroupings)
724     Записывает в LowestGrouping значение FMath::Min(LowestGrouping, Group)
730   Объявляет — int32 DividerGrouping = FMath::Max(LowestGrouping, ActionNode->Grouping);
732   Вызывает ChildGroupings.Add(ActionNode->Grouping)
733   Если (bInsertAlphabetically)
735     Вызывает InsertChildAlphabetical(NewGroupDividerNode(this->AsShared(), DividerGrouping))
737   Иначе
739     Вызывает InsertChild(NewGroupDividerNode(this->AsShared(), DividerGrouping))
742 Иначе
744   Вызывает ChildGroupings.Add(ActionNode->Grouping)
```

<a id="sym-1038255"></a>

## FGraphActionNode::InsertChildAlphabetical

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 749 · function

```
void FGraphActionNode::InsertChildAlphabetical(TSharedPtr<FGraphActionNode> NodeToAdd)
```

AST · строки 749–772

```
751 Вызывает check(NodeToAdd->SectionID == INVALID_SECTION_ID)
752 Объявляет — int Idx = Algo::LowerBound(Children, NodeToAdd, FGraphActionNodeImpl::AlphabeticalNodeCompare);
753 Если (Idx != INDEX_NONE)
755   Записывает в NodeToAdd->InsertOrder значение Idx
756   Вызывает Children.Insert(NodeToAdd, Idx)
757   Цикл — for (int32 I = Idx + 1; I < Children.Num(); ++I)
759     Операция — ++(Children[I]->InsertOrder)
762 Иначе
764   Записывает в NodeToAdd->InsertOrder значение Children.Num()
765   Вызывает Children.Add(NodeToAdd)
768 Если (NodeToAdd->IsCategoryNode())
770   Вызывает CategoryNodes.Add(NodeToAdd->DisplayText.ToString(), NodeToAdd)
```

<a id="sym-1038256"></a>

## FGraphActionNode::GetLinearizedIndex

Source/Editor/GraphEditor/Private/GraphActionNode.cpp, строка 774 · function

```
int32 FGraphActionNode::GetLinearizedIndex(TSharedPtr<FGraphActionNode> Node,int32 & Counter) const
```

AST · строки 774–796

```
776 Если (Node.Get() == this)
778   Возвращает Counter
782 Операция — ++Counter
785 Перебор — for (const TSharedPtr<FGraphActionNode>& Child : Children)
787   Объявляет — int32 Result = Child->GetLinearizedIndex(Node, Counter);
788   Если (Result != INDEX_NONE)
790     Возвращает Result
795 Возвращает INDEX_NONE
```

<a id="sym-1038257"></a>

## DiffR_NodeAdded

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 36 · function

```
void DiffR_NodeAdded(const FGraphDiffControl::FNodeDiffContext & DiffContext,FDiffResults & Results,UEdGraphNode * Node)
```

AST · строки 36–54

```
38 Объявляет — FDiffSingleResult Diff;
39 Записывает в Diff.Diff значение EDiffType::NODE_ADDED
40 Записывает в Diff.Node1 значение Node
43 Если (Results.CanStoreResults())
45   Объявляет — FFormatNamedArguments Args;
46   Вызывает Args.Add(TEXT("NodeType"), DiffContext.NodeTypeDisplayName)
47   Вызывает Args.Add(TEXT("NodeTitle"), Node->GetNodeTitle(ENodeTitleType::ListView))
48   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_AddNode", "Added {NodeType} '{NodeTitle}'"), Args)
49   Записывает в Diff.DisplayString значение Diff.ToolTip
50   Записывает в Diff.Category значение EDiffType::ADDITION
53 Вызывает Results.Add(Diff)
```

<a id="sym-1038258"></a>

## DiffR_NodeRemoved

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 57 · function

```
void DiffR_NodeRemoved(const FGraphDiffControl::FNodeDiffContext & DiffContext,FDiffResults & Results,UEdGraphNode * Node)
```

AST · строки 57–75

```
59 Объявляет — FDiffSingleResult Diff;
60 Записывает в Diff.Diff значение EDiffType::NODE_REMOVED
61 Записывает в Diff.Node1 значение Node
64 Если (Results.CanStoreResults())
66   Объявляет — FFormatNamedArguments Args;
67   Вызывает Args.Add(TEXT("NodeType"), DiffContext.NodeTypeDisplayName)
68   Вызывает Args.Add(TEXT("NodeTitle"), Node->GetNodeTitle(ENodeTitleType::ListView))
69   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_RemoveNode", "Removed {NodeType} '{NodeTitle}'"), Args)
70   Записывает в Diff.DisplayString значение Diff.ToolTip
71   Записывает в Diff.Category значение EDiffType::SUBTRACTION
74 Вызывает Results.Add(Diff)
```

<a id="sym-1038259"></a>

## DiffR_NodeCommentChanged

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 78 · function

```
void DiffR_NodeCommentChanged(const FGraphDiffControl::FNodeDiffContext & DiffContext,FDiffResults & Results,UEdGraphNode * NewNode,UEdGraphNode * OldNode)
```

AST · строки 78–97

```
80 Объявляет — FDiffSingleResult Diff;
81 Записывает в Diff.Diff значение EDiffType::NODE_COMMENT
82 Записывает в Diff.Node1 значение OldNode
83 Записывает в Diff.Node2 значение NewNode
86 Если (Results.CanStoreResults())
88   Объявляет — FFormatNamedArguments Args;
89   Вызывает Args.Add(TEXT("NodeType"), DiffContext.NodeTypeDisplayName)
90   Вызывает Args.Add(TEXT("NodeTitle"), NewNode->GetNodeTitle(ENodeTitleType::ListView))
91   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_CommentModified", "Comment Modified {NodeType} '{NodeTitle}'"), Args)
92   Записывает в Diff.DisplayString значение Diff.ToolTip
93   Записывает в Diff.Category значение EDiffType::MINOR
96 Вызывает Results.Add(Diff)
```

<a id="sym-1038260"></a>

## DiffR_NodeMoved

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 100 · function

```
void DiffR_NodeMoved(const FGraphDiffControl::FNodeDiffContext & DiffContext,FDiffResults & Results,UEdGraphNode * NewNode,UEdGraphNode * OldNode)
```

AST · строки 100–119

```
102 Объявляет — FDiffSingleResult Diff;
103 Записывает в Diff.Diff значение EDiffType::NODE_MOVED
104 Записывает в Diff.Category значение EDiffType::MINOR
105 Записывает в Diff.Node1 значение OldNode
106 Записывает в Diff.Node2 значение NewNode
109 Если (Results.CanStoreResults())
111   Объявляет — FFormatNamedArguments Args;
112   Вызывает Args.Add(TEXT("NodeType"), DiffContext.NodeTypeDisplayName)
113   Вызывает Args.Add(TEXT("NodeTitle"), NewNode->GetNodeTitle(ENodeTitleType::ListView))
114   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_MoveNode", "Moved {NodeType} '{NodeTitle}'"), Args)
115   Записывает в Diff.DisplayString значение Diff.ToolTip
118 Вызывает Results.Add(Diff)
```

<a id="sym-1038261"></a>

## DiffR_PinTypeChanged

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 122 · function

```
void DiffR_PinTypeChanged(FDiffResults & Results,UEdGraphPin * NewPin,UEdGraphPin * OldPin)
```

AST · строки 122–207

```
124 Объявляет — FEdGraphPinType Type1 = OldPin->PinType;
125 Объявляет — FEdGraphPinType Type2 = NewPin->PinType;
127 Объявляет — FDiffSingleResult Diff;
129 Объявляет — const UObject* T1Obj = Type1.PinSubCategoryObject.Get();
130 Объявляет — const UObject* T2Obj = Type2.PinSubCategoryObject.Get();
132 Если (Type1.PinCategory != Type2.PinCategory)
134   Записывает в Diff.Diff значение EDiffType::PIN_TYPE_CATEGORY
137   Если (Results.CanStoreResults())
139     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinCategoryToolTipFmt", "Pin '{0}' Category was '{1}', but is now '{2}"), FText::FromName(NewPin->PinName), FText::FromName(OldPin->PinType.PinCategory), FText::FromName(NewPin->PinType.PinCategory))
140     Записывает в Diff.Category значение EDiffType::MODIFICATION
141     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinCategoryFmt", "Pin Category '{0}' ['{1}' -> '{2}']"), FText::FromName(NewPin->PinName), FText::FromName(OldPin->PinType.PinCategory), FText::FromName(NewPin->PinType.PinCategory))
144 Иначе
144   Если (Type1.PinSubCategory != Type2.PinSubCategory)
146     Записывает в Diff.Diff значение EDiffType::PIN_TYPE_SUBCATEGORY
149     Если (Results.CanStoreResults())
151       Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinSubCategoryToolTipFmt", "Pin '{0}' SubCategory was '{1}', but is now '{2}"), FText::FromName(NewPin->PinName), FText::FromName(OldPin->PinType.PinSubCategory), FText::FromName(NewPin->PinType.PinSubCategory))
152       Записывает в Diff.Category значение EDiffType::MODIFICATION
153       Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinSubCategoryFmt", "Pin SubCategory '{0}'  ['{1}' -> '{2}']"), FText::FromName(NewPin->PinName), FText::FromName(OldPin->PinType.PinSubCategory), FText::FromName(NewPin->PinType.PinSubCategory))
156   Иначе
156     Если (T1Obj != T2Obj && (T1Obj && T2Obj ) && (T1Obj->GetFName() != T2Obj->GetFName()))
159       Записывает в Diff.Diff значение EDiffType::PIN_TYPE_SUBCATEGORY_OBJECT
162       Если (Results.CanStoreResults())
164         Объявляет — const FName Obj1 = T1Obj->GetFName();
165         Объявляет — const FName Obj2 = T2Obj->GetFName();
167         Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinSubCategorObjToolTipFmt", "Pin '{0}' was SubCategoryObject '{1}', but is now '{2}"), FText::FromName(NewPin->PinName), FText::FromName(Obj1), FText::FromName(Obj2))
168         Записывает в Diff.Category значение EDiffType::MODIFICATION
169         Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinSubCategoryObjFmt", "Pin SubCategoryObject '{0}' ['{1}' -> '{2}']"), FText::FromName(NewPin->PinName), FText::FromName(Obj1), FText::FromName(Obj2))
172     Иначе
172       Если (Type1.ContainerType != Type2.ContainerType)
175         Записывает в Diff.Diff значение EDiffType::PIN_TYPE_IS_ARRAY
178         Если (Results.CanStoreResults())
180           Объявляет — FText IsArray1 = OldPin->PinType.IsArray() ? LOCTEXT("true", "true") : LOCTEXT("false", "false");
181           Объявляет — FText IsArray2 = NewPin->PinType.IsArray() ? LOCTEXT("true", "true") : LOCTEXT("false", "false");
183           Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinIsArrayToolTipFmt", "PinType IsArray for '{0}' modified. Was '{1}', but is now '{2}"), FText::FromName(NewPin->PinName), IsArray1, IsArray2)
184           Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinIsArrayFmt", "Pin IsArray '{0}' ['{1}' -> '{2}']"), FText::FromName(NewPin->PinName), IsArray1, IsArray2)
185           Записывает в Diff.Category значение EDiffType::MODIFICATION
188       Иначе
188         Если (Type1.bIsReference != Type2.bIsReference)
190           Записывает в Diff.Diff значение EDiffType::PIN_TYPE_IS_REF
193           Если (Results.CanStoreResults())
195             Объявляет — FText IsRef1 = OldPin->PinType.bIsReference ? LOCTEXT("true", "true") : LOCTEXT("false", "false");
196             Объявляет — FText IsRef2 = NewPin->PinType.bIsReference ? LOCTEXT("true", "true") : LOCTEXT("false", "false");
198             Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinIsRefToolTipFmt", "PinType IsReference for '{0}' modified. Was '{1}', but is now '{2}"), FText::FromName(NewPin->PinName), IsRef1, IsRef2)
199             Записывает в Diff.Category значение EDiffType::MODIFICATION
200             Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinIsRefFmt", "Pin IsReference '{0}' ['{1}' -> '{2}']"), FText::FromName(NewPin->PinName), IsRef1, IsRef2)
204 Записывает в Diff.Pin1 значение OldPin
205 Записывает в Diff.Pin2 значение NewPin
206 Вызывает Results.Add(Diff)
```

<a id="sym-1038262"></a>

## DiffR_PinLinkCountChanged

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 210 · function

```
void DiffR_PinLinkCountChanged(FDiffResults & Results,UEdGraphPin * NewPin,UEdGraphPin * OldPin)
```

AST · строки 210–235

```
212 Объявляет — FDiffSingleResult Diff;
213 Записывает в Diff.Diff значение NewPin->LinkedTo.Num() > OldPin->LinkedTo.Num() ? EDiffType::PIN_LINKEDTO_NUM_INC : EDiffType::PIN_LINKEDTO_NUM_DEC
214 Записывает в Diff.Pin2 значение NewPin
215 Записывает в Diff.Pin1 значение OldPin
218 Если (Results.CanStoreResults())
220   Если (Diff.Diff == EDiffType::PIN_LINKEDTO_NUM_INC)
222     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinLinkCountIncToolTipFmt", "Pin '{0}' has more links (was {1} now {2})"), FText::FromName(OldPin->PinName), FText::AsNumber(OldPin->LinkedTo.Num()), FText::AsNumber(NewPin->LinkedTo.Num()))
223     Записывает в Diff.Category значение EDiffType::ADDITION
224     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinLinkCountIncFmt", "Added Link to '{0}'"), FText::FromName(OldPin->PinName))
226   Иначе
228     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinLinkCountDecToolTipFmt", "Pin '{0}' has fewer links (was {1} now {2})"), FText::FromName(OldPin->PinName), FText::AsNumber(OldPin->LinkedTo.Num()), FText::AsNumber(NewPin->LinkedTo.Num()))
229     Записывает в Diff.Category значение EDiffType::SUBTRACTION
230     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinLinkCountDecFmt", "Removed Link to '{0}'"), FText::FromName(OldPin->PinName))
234 Вызывает Results.Add(Diff)
```

<a id="sym-1038263"></a>

## DiffR_LinkedToNode

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 238 · function

```
void DiffR_LinkedToNode(FDiffResults & Results,UEdGraphPin * OldPin,UEdGraphPin * NewPin,UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

AST · строки 238–264

```
240 Объявляет — FDiffSingleResult Diff;
241 Записывает в Diff.Diff значение EDiffType::PIN_LINKEDTO_NODE
242 Записывает в Diff.Pin1 значение OldPin
243 Записывает в Diff.Pin2 значение NewPin
244 Записывает в Diff.Node1 значение OldNode
245 Записывает в Diff.Node2 значение NewNode
248 Если (Results.CanStoreResults())
250   Объявляет — FText Node1Name = OldNode->GetNodeTitle(ENodeTitleType::ListView);
251   Объявляет — FText Node2Name = NewNode->GetNodeTitle(ENodeTitleType::ListView);
253   Объявляет — FFormatNamedArguments Args;
254   Вызывает Args.Add(TEXT("PinNameForNode1"), FText::FromName(OldPin->PinName))
255   Вызывает Args.Add(TEXT("NodeName1"), Node1Name)
256   Вызывает Args.Add(TEXT("NodeName2"), Node2Name)
257   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinLinkMovedToolTip", "Pin '{PinNameForNode1}' was linked to Node '{NodeName1}', but is now linked to Node '{NodeName2}'"), Args)
259   Записывает в Diff.Category значение EDiffType::MODIFICATION
260   Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinLinkMoved", "Link Moved  '{PinNameForNode1}' ['{NodeName1}' -> '{NodeName2}']"), Args)
263 Вызывает Results.Add(Diff)
```

<a id="sym-1038264"></a>

## DiffR_LinkedToPin

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 267 · function

```
void DiffR_LinkedToPin(FDiffResults & Results,UEdGraphPin * OldPin,UEdGraphPin * NewPin,const UEdGraphPin * OldLinkedPin,const UEdGraphPin * NewLinkedPin)
```

AST · строки 267–290

```
269 Объявляет — FDiffSingleResult Diff;
270 Записывает в Diff.Diff значение EDiffType::PIN_LINKEDTO_NODE
271 Записывает в Diff.Pin1 значение OldPin
272 Записывает в Diff.Pin2 значение NewPin
273 Записывает в Diff.Node1 значение nullptr
274 Записывает в Diff.Node2 значение nullptr
277 Если (Results.CanStoreResults())
279   Объявляет — FFormatNamedArguments Args;
280   Вызывает Args.Add(TEXT("PinNameForNode1"), FText::FromName(OldPin->PinName))
281   Вызывает Args.Add(TEXT("OldLinkedPinName"), FText::FromName(OldLinkedPin->PinName))
282   Вызывает Args.Add(TEXT("NewLinkedPinName"), FText::FromName(NewLinkedPin->PinName))
283   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinLinkMovedToPinToolTip", "Pin '{PinNameForNode1}' was linked to Pin '{OldLinkedPinName}', but is now linked to Pin '{NewLinkedPinName}'"), Args)
285   Записывает в Diff.Category значение EDiffType::MODIFICATION
286   Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinLinkMovedToPin", "Link Moved  '{PinNameForNode1}' ['{OldLinkedPinName}' -> '{NewLinkedPinName}']"), Args)
289 Вызывает Results.Add(Diff)
```

<a id="sym-1038265"></a>

## DiffR_PinDefaultValueChanged

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 293 · function

```
void DiffR_PinDefaultValueChanged(FDiffResults & Results,UEdGraphPin * NewPin,UEdGraphPin * OldPin)
```

AST · строки 293–313

```
295 Объявляет — FDiffSingleResult Diff;
296 Записывает в Diff.Diff значение EDiffType::PIN_DEFAULT_VALUE
297 Записывает в Diff.Pin1 значение OldPin
298 Записывает в Diff.Pin2 значение NewPin
301 Если (Results.CanStoreResults())
303   Объявляет — FFormatNamedArguments Args;
304   Вызывает Args.Add(TEXT("PinNameForValue1"), FText::FromName(NewPin->PinName))
305   Вызывает Args.Add(TEXT("PinValue1"), FText::FromString(OldPin->GetDefaultAsString()))
306   Вызывает Args.Add(TEXT("PinValue2"), FText::FromString(NewPin->GetDefaultAsString()))
307   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_PinDefaultValueToolTip", "Pin '{PinNameForValue1}' Default Value was '{PinValue1}', but is now '{PinValue2}'"), Args)
308   Записывает в Diff.Category значение EDiffType::MODIFICATION
309   Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_PinDefaultValue", "Pin Default '{PinNameForValue1}' ['{PinValue1}' -> '{PinValue2}']"), Args)
312 Вызывает Results.Add(Diff)
```

<a id="sym-1038266"></a>

## DiffR_NodePinCount

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 316 · function

```
void DiffR_NodePinCount(FDiffResults & Results,UEdGraphNode * NewNode,UEdGraphNode * OldNode,const TArray<UEdGraphPin * > & NewPins,const TArray<UEdGraphPin * > & OldPins)
```

AST · строки 316–426

```
318 Объявляет — FText NodeName = NewNode->GetNodeTitle(ENodeTitleType::ListView);
319 Объявляет — int32 OriginalCount = OldPins.Num();
320 Объявляет — int32 NewCount = NewPins.Num();
321 Объявляет — FDiffSingleResult Diff;
322 Записывает в Diff.Diff значение EDiffType::NODE_PIN_COUNT
323 Записывает в Diff.Node1 значение OldNode
324 Записывает в Diff.Node2 значение NewNode
327 Если (Results.CanStoreResults())
329   Объявляет — FFormatNamedArguments Args;
330   Вызывает Args.Add(TEXT("NodeName"), NodeName)
331   Вызывает Args.Add(TEXT("OriginalCount"), OriginalCount)
332   Вызывает Args.Add(TEXT("NewCount"), NewCount)
334   Операция — struct FMatchName { FMatchName(const FName InPinName) : PinName(InPinName) { } const FName PinName; bool operator()(const UEdGraphPin* Entry ) { return PinName == Entry->PinName; } }
349   Объявляет — FText ListOfPins;
350   Объявляет — TArray< FText > RemovedPins;
351   Объявляет — TArray< FText > AddedPins;
353   Перебор — for (UEdGraphPin* SearchPin : OldPins)
355     Объявляет — const UEdGraphPin* const* FoundPin = NewPins.FindByPredicate(FMatchName(SearchPin->PinName));
356     Если (FoundPin == nullptr)
358       Вызывает RemovedPins.Add(SearchPin->GetDisplayName())
362   Перебор — for (UEdGraphPin* SearchPin : NewPins)
364     Объявляет — const UEdGraphPin* const* FoundPin = OldPins.FindByPredicate(FMatchName(SearchPin->PinName));
365     Если (FoundPin == nullptr)
367       Вызывает AddedPins.Add(SearchPin->GetDisplayName())
371   Если (RemovedPins.Num() > 0 && AddedPins.Num() > 0)
373     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePinsAddedAndRemoved", "Added and removed Pins from '{NodeName}'"), Args)
374     Записывает в Diff.Category значение EDiffType::ADDITION
376   Иначе
376     Если (AddedPins.Num() > 0)
378       Если (AddedPins.Num() == 1)
380         Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePinCountIncreased", "Added Pin to '{NodeName}'"), Args)
381         Записывает в Diff.Category значение EDiffType::ADDITION
383       Иначе
385         Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePinCountIncreasedSeveral", "Added Pins to '{NodeName}'"), Args)
386         Записывает в Diff.Category значение EDiffType::ADDITION
389     Иначе
389       Если (RemovedPins.Num() > 0)
391         Если (RemovedPins.Num() == 1)
393           Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePinCountDecreased", "Removed Pin from '{NodeName}'"), Args)
394           Записывает в Diff.Category значение EDiffType::SUBTRACTION
396         Иначе
398           Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePinCountDecreasedSeveral", "Removed Pins from '{NodeName}'"), Args)
399           Записывает в Diff.Category значение EDiffType::SUBTRACTION
403   Объявляет — FTextBuilder Builder;
404   Вызывает Builder.AppendLine(FText::Format(LOCTEXT("DIF_NodePinCountChangedToolTip", "Node '{NodeName}' had {OriginalCount} Pins, now has {NewCount} Pins"), Args))
405   Если (AddedPins.Num() > 0)
407     Вызывает Builder.AppendLine(LOCTEXT("DIF_PinsAddedList", "Pins Added:"))
408     Перебор — for (const FText& Added : AddedPins)
410       Вызывает Builder.AppendLine(Added)
414   Если (RemovedPins.Num() > 0)
416     Вызывает Builder.AppendLine(LOCTEXT("DIF_PinsRemovedList", "Pins Removed:"))
417     Перебор — for (const FText& Removed : RemovedPins)
419       Вызывает Builder.AppendLine(Removed)
422   Записывает в Diff.ToolTip значение Builder.ToText()
425 Вызывает Results.Add(Diff)
```

<a id="sym-1038267"></a>

## DiffR_NodePinCount::FMatchName::FMatchName

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 336 · function

```
DiffR_NodePinCount::FMatchName::FMatchName(const FName InPinName)
```

AST · строки 336–339

```
337 Инициализирует — : PinName(InPinName)
338 Пустое тело функции.
```

<a id="sym-1038268"></a>

## DiffR_NodePinCount::FMatchName::operator ()

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 343 · function

```
bool DiffR_NodePinCount::FMatchName::operator ()(const UEdGraphPin * Entry)
```

Результат определяет оператор == для левого операнда PinName и правого операнда Entry->PinName.

AST · строки 343–346

```
345 Возвращает PinName == Entry->PinName
```

<a id="sym-1038269"></a>

## BuildArrayOfRelevantPins

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 434 · function

```
void BuildArrayOfRelevantPins(const TArray<UEdGraphPin * > & InPins,TArray<UEdGraphPin * > & OutRelevantPins)
```

AST · строки 434–447

```
436 Цикл — for(int32 i = 0;i<InPins.Num();++i)
438   Объявляет — UEdGraphPin* EachPin = InPins[i];
439   Если ( EachPin != nullptr )
441     Если ( EachPin->bHidden == false )
443       Вызывает OutRelevantPins.Add( EachPin )
```

<a id="sym-1038270"></a>

## IsPinTypeDifferent

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 449 · function

```
bool IsPinTypeDifferent(const FEdGraphPinType & T1,const FEdGraphPinType & T2)
```

AST · строки 449–464

```
451 Объявляет — bool bIsDifferent = (T1.PinCategory != T2.PinCategory) || (T1.PinSubCategory != T2.PinSubCategory) || (T1.ContainerType != T2.ContainerType) || (T1.bIsReference != T2.bIsReference);
456 Объявляет — const UObject* T1Obj = T1.PinSubCategoryObject.Get();
457 Объявляет — const UObject* T2Obj = T2.PinSubCategoryObject.Get();
459 Если ((T1Obj != T2Obj) && (T1Obj && T2Obj) && (T1Obj->GetFName() != T2Obj->GetFName()))
461   Обновляет bIsDifferent операцией |= с T1Obj->GetFName() == T2Obj->GetFName()
463 Возвращает bIsDifferent
```

<a id="sym-1038271"></a>

## FindOtherLink

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 467 · function

```
UEdGraphPin * FindOtherLink(TArray<UEdGraphPin * > & Links2,int32 OriginalIndex,UEdGraphPin * PinToFind)
```

AST · строки 467–488

```
470 Объявляет — UEdGraphNode* Node1 = PinToFind->GetOwningNode();
471 Объявляет — UEdGraphPin* BestMatch = Links2[OriginalIndex];
472 Перебор — for (UEdGraphPin* Other : Links2)
474   Объявляет — UEdGraphNode* Node2 = Other->GetOwningNode();
475   Если (FGraphDiffControl::IsNodeMatch(Node1, Node2))
477     Если (Other->PinId == PinToFind->PinId)
479       Возвращает Other
481     Иначе
481       Если (Other->GetName() == PinToFind->GetName())
483         Записывает в BestMatch значение Other
487 Возвращает BestMatch
```

<a id="sym-1038272"></a>

## CheckGraphNodePin

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 490 · function

```
bool CheckGraphNodePin(UEdGraphPin * OldLinkedPin,UEdGraphPin * NewLinkedPin)
```

AST · строки 490–521

```
492 Если (!OldLinkedPin || !NewLinkedPin)
494   Возвращает false
497 Цикл — for (int32 i = 0; i < OldLinkedPin->LinkedTo.Num(); ++i)
499   Объявляет — UEdGraphPin* OldLinkedToPin = OldLinkedPin->LinkedTo[i];
500   Объявляет — UEdGraphPin* NewLinkedToPin = nullptr;
501   Если (NewLinkedPin && OldLinkedToPin)
503     Записывает в NewLinkedToPin значение NewLinkedPin->LinkedTo.IsValidIndex(i) ? FindOtherLink(NewLinkedPin->LinkedTo, i, OldLinkedToPin) : nullptr
506   Если (!OldLinkedToPin || !NewLinkedToPin)
508     Переходит к следующей итерации — continue;
511   Объявляет — UEdGraphNode* OldLinkedToNode = OldLinkedToPin->GetOwningNode();
512   Объявляет — UEdGraphNode* NewLinkedToNode = NewLinkedToPin->GetOwningNode();
514   Если (OldLinkedToNode && NewLinkedToNode && !FGraphDiffControl::IsNodeMatch(OldLinkedToNode, NewLinkedToNode))
516     Возвращает false
520 Возвращает true
```

<a id="sym-1038273"></a>

## LinkedToDifferent

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 524 · function

```
bool LinkedToDifferent(UEdGraphPin * OldPin,UEdGraphPin * NewPin,const TArray<UEdGraphPin * > & OldLinks,TArray<UEdGraphPin * > & NewLinks,FDiffResults & Results)
```

AST с фрагментами · строки 524–563

```
526 Объявляет — const UPackage* const TransientPackage = GetTransientPackage();
527 Объявляет — const int32 Size = OldLinks.Num();
528 Объявляет — bool bHasResult = false;
529 Цикл — for(int32 i = 0;i<Size;++i)
531   Объявляет — UEdGraphPin* OldLinkedPin = OldLinks[i];
532   Если (!ensureMsgf(OldLinkedPin, TEXT("Found unexpected nullptr in OldLinks. Node graph was either written with null links or pin resolution failed - see UEdGraphPin::ResolveAllPinReferences")))
534     Переходит к следующей итерации — continue;
536   Объявляет — UEdGraphPin* NewLinkedPin = FindOtherLink(NewLinks, i, OldLinkedPin);
537   Если (!ensureMsgf(NewLinkedPin, TEXT("Found unexpected nullptr in NewLinks. Node graph was either written with null links or pin resolution failed - see UEdGraphPin::ResolveAllPinReferences")))
539     Переходит к следующей итерации — continue;
542   Объявляет — UEdGraphNode* OldNode = OldLinkedPin->GetOwningNode();
543   Объявляет — UEdGraphNode* NewNode = NewLinkedPin->GetOwningNode();
544   Если (!FGraphDiffControl::IsNodeMatch(OldNode, NewNode))
546     Вызывает DiffR_LinkedToNode(Results, OldPin, NewPin, OldNode, NewNode)
547     Вызывает KEEP_GOING_IF_RESULTS()
551   Иначе
551     Если (OldNode->GetPackage() == TransientPackage && NewNode->GetPackage() == TransientPackage && CheckGraphNodePin(OldLinkedPin, NewLinkedPin))
554       Переходит к следующей итерации — continue;
556     Иначе
556       Если (OldLinkedPin->PinId != NewLinkedPin->PinId)
558         Вызывает DiffR_LinkedToPin(Results, OldPin, NewPin, OldLinkedPin, NewLinkedPin)
559         Вызывает KEEP_GOING_IF_RESULTS()
562 Возвращает bHasResult
```

<a id="sym-1038274"></a>

## ArePinsDifferent

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 574 · function

```
bool ArePinsDifferent(const TArray<UEdGraphPin * > & OldPins,TArray<UEdGraphPin * > & NewPins,FDiffResults & Results)
```

AST с фрагментами · строки 574–615

```
576 Объявляет — const int32 Size = OldPins.Num();
577 Объявляет — bool bHasResult = false;
578 Цикл — for(int32 i = 0;i<Size;++i)
580   Объявляет — UEdGraphPin* OldPin = OldPins[i];
581   Объявляет — UEdGraphPin* NewPin = NewPins[i];
582   Если (!ensureMsgf(OldPin, TEXT("Found unexpected nullptr in OldPins. Node graph was either written with null links or pin resolution failed - see UEdGraphPin::ResolveAllPinReferences")))
584     Переходит к следующей итерации — continue;
586   Если (!ensureMsgf(NewPin, TEXT("Found unexpected nullptr in NewPins. Node graph was either written with null links or pin resolution failed - see UEdGraphPin::ResolveAllPinReferences")))
588     Переходит к следующей итерации — continue;
591   Объявляет — const UEdGraphSchema* Schema = OldPin->GetSchema();
593   Если (IsPinTypeDifferent(OldPin->PinType, NewPin->PinType))
595     Вызывает DiffR_PinTypeChanged(Results, NewPin, OldPin)
596     Вызывает KEEP_GOING_IF_RESULTS()
598   Если (OldPin->LinkedTo.Num() != NewPin->LinkedTo.Num())
600     Вызывает DiffR_PinLinkCountChanged(Results, NewPin, OldPin)
601     Вызывает KEEP_GOING_IF_RESULTS()
603   Иначе
603     Если (LinkedToDifferent(OldPin, NewPin, OldPin->LinkedTo, NewPin->LinkedTo, Results))
605       Вызывает KEEP_GOING_IF_RESULTS()
608   Если (NewPin->LinkedTo.Num() == 0 && Schema && !Schema->DoesDefaultValueMatch(*OldPin, NewPin->GetDefaultAsString()))
610     Вызывает DiffR_PinDefaultValueChanged(Results, NewPin, OldPin)
611     Вызывает KEEP_GOING_IF_RESULTS()
614 Возвращает bHasResult
```

<a id="sym-1038275"></a>

## FGraphDiffControl::FNodeMatch::IsValid

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 621 · function

```
bool FGraphDiffControl::FNodeMatch::IsValid() const
```

Границы Ctags · строки 621–624

```
623 Возвращает ((NewNode != nullptr) && (OldNode != nullptr))
```

<a id="sym-1038276"></a>

## FGraphDiffControl::FNodeMatch::Diff

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 626 · function

```
bool FGraphDiffControl::FNodeMatch::Diff(const FNodeDiffContext & DiffContext,TArray<FDiffSingleResult> * OptionalDiffsArray) const
```

Границы Ctags · строки 626–630

```
628 Объявляет — FDiffResults DiffsOut(OptionalDiffsArray);
629 Возвращает Diff(DiffContext, DiffsOut)
```

<a id="sym-1038277"></a>

## FGraphDiffControl::FNodeMatch::Diff

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 632 · function

```
bool FGraphDiffControl::FNodeMatch::Diff(const FNodeDiffContext & DiffContext,FDiffResults & DiffsOut) const
```

Границы Ctags · строки 632–700

```
634 Объявляет — bool bIsDifferent = false;
636 Если (IsValid())
639   Если ((DiffContext.DiffFlags & EDiffFlags::NodeComment) && NewNode->NodeComment != OldNode->NodeComment)
641     Вызывает DiffR_NodeCommentChanged(DiffContext, DiffsOut, NewNode, OldNode)
642     Записывает в bIsDifferent значение true
646   Если ( (DiffContext.DiffFlags & EDiffFlags::NodeMovement) && ( (NewNode->NodePosX != OldNode->NodePosX) || (NewNode->NodePosY != OldNode->NodePosY) ) )
649     Вызывает DiffR_NodeMoved(DiffContext, DiffsOut, NewNode, OldNode)
650     Записывает в bIsDifferent значение true
653   Если (DiffContext.DiffFlags & EDiffFlags::NodePins)
656     Объявляет — TArray< UEdGraphPin* > OldRelevantPins;
657     Объявляет — TArray< UEdGraphPin* > RelevantPins;
658     Вызывает BuildArrayOfRelevantPins(OldNode->Pins, OldRelevantPins)
659     Вызывает BuildArrayOfRelevantPins(NewNode->Pins, RelevantPins)
661     Если (OldRelevantPins.Num() == RelevantPins.Num())
664       Обновляет bIsDifferent операцией |= с ArePinsDifferent(OldRelevantPins, RelevantPins, DiffsOut)
666     Иначе
668       Вызывает DiffR_NodePinCount(DiffsOut, NewNode, OldNode, RelevantPins, OldRelevantPins)
669       Записывает в bIsDifferent значение true
674   Если ((DiffContext.DiffFlags & EDiffFlags::NodeSpecificDiffs) && (!bIsDifferent || DiffsOut.CanStoreResults()))
676     Вызывает OldNode->FindDiffs(NewNode, DiffsOut)
677     Обновляет bIsDifferent операцией |= с DiffsOut.HasFoundDiffs()
680 Иначе
680   Если (DiffContext.DiffFlags & EDiffFlags::NodeExistance)
683     Записывает в bIsDifferent значение true
684     Выбор ветви — switch (DiffContext.DiffMode)
686       Ветка EDiffMode::Additive
687         Вызывает DiffR_NodeAdded(DiffContext, DiffsOut, NewNode)
688         Выходит из ближайшего цикла или switch — break;
690       Ветка EDiffMode::Subtractive
691         Вызывает DiffR_NodeRemoved(DiffContext, DiffsOut, NewNode)
692         Выходит из ближайшего цикла или switch — break;
694       Ветка default
695         Выходит из ближайшего цикла или switch — break;
699 Возвращает bIsDifferent
```

<a id="sym-1038278"></a>

## FGraphDiffControl::FindNodeMatch

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 706 · function

```
FGraphDiffControl::FNodeMatch FGraphDiffControl::FindNodeMatch(UEdGraph * OldGraph,UEdGraphNode * NewNode,TArray<FNodeMatch> const & PriorMatches)
```

AST · строки 706–734

```
708 Объявляет — FNodeMatch Match;
709 Записывает в Match.NewNode значение NewNode
711 Если (OldGraph)
714   Перебор — for (UEdGraphNode* GraphNode : OldGraph->Nodes)
716     Если (GraphNode && IsNodeMatch(NewNode, GraphNode, true, &PriorMatches))
718       Записывает в Match.OldNode значение GraphNode
719       Возвращает Match
723   Перебор — for (UEdGraphNode* GraphNode : OldGraph->Nodes)
725     Если (GraphNode && IsNodeMatch(NewNode, GraphNode, false, &PriorMatches))
727       Записывает в Match.OldNode значение GraphNode
728       Возвращает Match
733 Возвращает Match
```

<a id="sym-1038279"></a>

## FGraphDiffControl::IsNodeMatch

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 736 · function

```
bool FGraphDiffControl::IsNodeMatch(UEdGraphNode * Node1,UEdGraphNode * Node2,bool bExactOnly,TArray<FGraphDiffControl::FNodeMatch> const * Exclusions)
```

AST · строки 736–779

```
738 Если (Node2->GetClass() != Node1->GetClass())
740   Возвращает false
743 Если (Node1->NodeGuid == Node2->NodeGuid)
745   Возвращает true
748 Если (bExactOnly)
750   Возвращает false
753 Если (Exclusions)
756   Перебор — for (const FGraphDiffControl::FNodeMatch& PriorMatch : *Exclusions)
758     Если (!PriorMatch.IsValid())
760       Переходит к следующей итерации — continue;
764     Если (((PriorMatch.OldNode == Node1) && (PriorMatch.NewNode != Node2)) || ((PriorMatch.OldNode == Node2) && (PriorMatch.NewNode != Node1)) || ((PriorMatch.NewNode == Node1) && (PriorMatch.OldNode != Node2)) || ((PriorMatch.NewNode == Node2) && (PriorMatch.OldNode != Node1)))
769       Возвращает false
775 Объявляет — FText Title1 = Node1->GetNodeTitle(ENodeTitleType::FullTitle);
776 Объявляет — FText Title2 = Node2->GetNodeTitle(ENodeTitleType::FullTitle);
778 Возвращает Title1.CompareTo(Title2) == 0
```

<a id="sym-1038280"></a>

## FGraphDiffControl::DiffGraphs

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 781 · function

```
bool FGraphDiffControl::DiffGraphs(UEdGraph * const LhsGraph,UEdGraph * const RhsGraph,TArray<FDiffSingleResult> & DiffsOut)
```

AST · строки 781–840

```
783 Объявляет — bool bFoundDifferences = false;
785 Если (LhsGraph && RhsGraph)
787   Объявляет — TArray<FGraphDiffControl::FNodeMatch> NodeMatches;
788   Объявляет — TSet<UEdGraphNode const*> MatchedRhsNodes;
790   Объявляет — FGraphDiffControl::FNodeDiffContext AdditiveDiffContext;
791   Записывает в AdditiveDiffContext.NodeTypeDisplayName значение LOCTEXT("NodeDiffDisplayName", "Node")
794   Перебор — for (UEdGraphNode* const RhsNode : RhsGraph->Nodes)
796     Если (RhsNode)
798       Объявляет — FGraphDiffControl::FNodeMatch NodeMatch = FGraphDiffControl::FindNodeMatch(LhsGraph, RhsNode, NodeMatches);
801       Если (NodeMatch.IsValid())
803         Вызывает NodeMatches.Add(NodeMatch)
804         Вызывает MatchedRhsNodes.Add(NodeMatch.OldNode)
807       Обновляет bFoundDifferences операцией |= с NodeMatch.Diff(AdditiveDiffContext, &DiffsOut)
811   Объявляет — FGraphDiffControl::FNodeDiffContext SubtractiveDiffContext = AdditiveDiffContext;
812   Записывает в SubtractiveDiffContext.DiffMode значение EDiffMode::Subtractive
813   Записывает в SubtractiveDiffContext.DiffFlags значение EDiffFlags::NodeExistance
816   Перебор — for (UEdGraphNode* const LhsNode : LhsGraph->Nodes)
819     Если ((LhsNode == nullptr) || MatchedRhsNodes.Find(LhsNode))
821       Переходит к следующей итерации — continue;
825     Объявляет — FGraphDiffControl::FNodeMatch NodeMatch;
826     Записывает в NodeMatch.NewNode значение LhsNode
828     Обновляет bFoundDifferences операцией |= с NodeMatch.Diff(SubtractiveDiffContext, &DiffsOut)
833 Объявляет — const FString GraphPath = LhsGraph ? GetGraphPath(LhsGraph) : GetGraphPath(RhsGraph);
834 Перебор — for( FDiffSingleResult& Entry : DiffsOut )
836   Записывает в Entry.OwningObjectPath значение GraphPath
839 Возвращает bFoundDifferences
```

<a id="sym-1038281"></a>

## FGraphDiffControl::GetGraphPath

Source/Editor/GraphEditor/Private/GraphDiffControl.cpp, строка 842 · function

```
FString FGraphDiffControl::GetGraphPath(UEdGraph * Graph)
```

AST · строки 842–858

```
844 Если (Graph == nullptr)
846   Возвращает FString()
848 Иначе
848   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph))
850     Возвращает Graph->GetPathName(Blueprint)
852   Иначе
852     Если (UPackage* Package = Graph->GetOutermost())
854       Возвращает Graph->GetPathName(Package)
857 Возвращает Graph->GetName()
```

<a id="sym-1038282"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/GraphEditor/Private/GraphEditorActions.cpp, строка 16 · function

```
UE_DEFINE_TCOMMANDS(FGraphEditorCommandsImpl)
```

Границы Ctags с фрагментами · строки 16–171

```
20 Вызывает UI_COMMAND( ReconstructNodes, "Refresh Nodes", "Refreshes nodes", EUserInterfaceActionType::Button, FInputChord() )
21 Вызывает UI_COMMAND( BreakNodeLinks, "Break Node Link(s)", "Breaks the selected node from all connected pins", EUserInterfaceActionType::Button, FInputChord() )
23 Вызывает UI_COMMAND( AddExecutionPin, "Add Execution Pin", "Adds another execution output pin to an execution sequence or switch node", EUserInterfaceActionType::Button, FInputChord() )
24 Вызывает UI_COMMAND( InsertExecutionPinBefore, "Insert Execution Pin Before", "Adds another execution output pin before this one, to an execution sequence node", EUserInterfaceActionType::Button, FInputChord() )
25 Вызывает UI_COMMAND( InsertExecutionPinAfter, "Insert Execution Pin After", "Adds another execution output pin after this one, to an execution sequence node", EUserInterfaceActionType::Button, FInputChord() )
26 Вызывает UI_COMMAND( RemoveExecutionPin, "Remove Execution Pin", "Removes an execution output pin from an execution sequence or switch node", EUserInterfaceActionType::Button, FInputChord() )
28 Вызывает UI_COMMAND( RemoveThisStructVarPin, "Remove This Struct Variable Pin", "Removes the selected input pin", EUserInterfaceActionType::Button, FInputChord() )
29 Вызывает UI_COMMAND( RemoveOtherStructVarPins, "Remove All Other Pins", "Removes all variable input pins, except for the selected one", EUserInterfaceActionType::Button, FInputChord() )
31 Вызывает UI_COMMAND( RestoreAllStructVarPins, "Restore All Structure Pins", "Restore all structure pins", EUserInterfaceActionType::Button, FInputChord() )
33 Вызывает UI_COMMAND( AddOptionPin, "Add Option Pin", "Adds another option input pin to the node", EUserInterfaceActionType::Button, FInputChord() )
34 Вызывает UI_COMMAND( RemoveOptionPin, "Remove Option Pin", "Removes the last option input pin from the node", EUserInterfaceActionType::Button, FInputChord() )
36 Вызывает UI_COMMAND( ChangePinType, "Change Pin Type", "Changes the type of this pin (boolean, int, etc.)", EUserInterfaceActionType::Button, FInputChord() )
38 Вызывает UI_COMMAND( DeleteAndReconnectNodes, "Delete and Reconnect Exec Pins", "Deletes the currently selected nodes and makes connections between all input pins to their output pins.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Delete), FInputChord(EModifierKey::Shift, EKeys::BackSpace))
40 Вызывает UI_COMMAND( ShowAllPins, "Show All Pins", "Shows all pins", EUserInterfaceActionType::RadioButton, FInputChord() )
41 Вызывает UI_COMMAND( HideNoConnectionPins, "Hide Unconnected Pins", "Hides all pins with no connections", EUserInterfaceActionType::RadioButton, FInputChord() )
42 Вызывает UI_COMMAND( HideNoConnectionNoDefaultPins, "Hide Unused Pins", "Hides all pins with no connections and no default value", EUserInterfaceActionType::RadioButton, FInputChord() )
44 Вызывает UI_COMMAND( AddParentNode, "Add Call to Parent Function", "Adds a node that calls this function's parent", EUserInterfaceActionType::Button, FInputChord() )
46 Вызывает UI_COMMAND( CreateMatchingFunction, "Create Matching Function", "Adds a function to the blueprint with a matching signature", EUserInterfaceActionType::Button, FInputChord() )
48 Вызывает UI_COMMAND( ToggleBreakpoint, "Toggle Breakpoint", "Adds or removes a breakpoint on each selected node", EUserInterfaceActionType::Button, FInputChord(EKeys::F9) )
49 Вызывает UI_COMMAND( AddBreakpoint, "Add Breakpoint", "Adds a breakpoint to each selected node", EUserInterfaceActionType::Button, FInputChord() )
50 Вызывает UI_COMMAND( RemoveBreakpoint, "Remove Breakpoint", "Removes any breakpoints on each selected node", EUserInterfaceActionType::Button, FInputChord() )
51 Вызывает UI_COMMAND( EnableBreakpoint, "Enable Breakpoint", "Enables any breakpoints on each selected node", EUserInterfaceActionType::Button, FInputChord() )
52 Вызывает UI_COMMAND( DisableBreakpoint, "Disable Breakpoint", "Disables any breakpoints on each selected node", EUserInterfaceActionType::Button, FInputChord() )
54 Вызывает UI_COMMAND( CollapseNodes, "Collapse Nodes", "Collapses selected nodes into a single node", EUserInterfaceActionType::Button, FInputChord() )
55 Вызывает UI_COMMAND( PromoteSelectionToFunction, "Promote to Function", "Promotes selected collapsed graphs to functions.", EUserInterfaceActionType::Button, FInputChord() )
56 Вызывает UI_COMMAND( PromoteSelectionToMacro, "Promote to Macro", "Promotes selected collapsed graphs to macros.", EUserInterfaceActionType::Button, FInputChord() )
57 Вызывает UI_COMMAND( ExpandNodes, "Expand Node", "Expands the node's internal graph into the current graph and removes this node.", EUserInterfaceActionType::Button, FInputChord() )
58 Вызывает UI_COMMAND( CollapseSelectionToFunction, "Collapse to Function", "Collapses selected nodes into a single function node.", EUserInterfaceActionType::Button, FInputChord() )
59 Вызывает UI_COMMAND( CollapseSelectionToMacro, "Collapse to Macro", "Collapses selected nodes into a single macro node.", EUserInterfaceActionType::Button, FInputChord() )
60 Вызывает UI_COMMAND( ConvertFunctionToEvent, "Convert Function to Event", "Converts selected function to an event and removes the function definition.", EUserInterfaceActionType::Button, FInputChord() )
61 Вызывает UI_COMMAND( ConvertEventToFunction, "Convert Event to Function", "Converts the selected event to a function graph and removes this event node.", EUserInterfaceActionType::Button, FInputChord() )
63 Вызывает UI_COMMAND( AlignNodesTop, "Align Top", "Aligns the top edges of the selected nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::W) )
64 Вызывает UI_COMMAND( AlignNodesMiddle, "Align Middle", "Aligns the vertical middles of the selected nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift|EModifierKey::Alt, EKeys::W) )
65 Вызывает UI_COMMAND( AlignNodesBottom, "Align Bottom", "Aligns the bottom edges of the selected nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::S) )
66 Вызывает UI_COMMAND( AlignNodesLeft, "Align Left", "Aligns the left edges of the selected nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::A) )
67 Вызывает UI_COMMAND( AlignNodesCenter, "Align Center", "Aligns the horizontal centers of the selected nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift | EModifierKey::Alt, EKeys::S) )
68 Вызывает UI_COMMAND( AlignNodesRight, "Align Right", "Aligns the right edges of the selected nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::D) )
70 Вызывает UI_COMMAND( StraightenConnections, "Straighten Connection(s)", "Straightens connections between the selected nodes.", EUserInterfaceActionType::Button, FInputChord(EKeys::Q) )
72 Вызывает UI_COMMAND( DistributeNodesHorizontally, "Distribute Horizontally", "Evenly distributes the selected nodes horizontally", EUserInterfaceActionType::Button, FInputChord() )
73 Вызывает UI_COMMAND( DistributeNodesVertically, "Distribute Vertically", "Evenly distributes the selected nodes vertically", EUserInterfaceActionType::Button, FInputChord() )
75 Вызывает UI_COMMAND( StackNodesHorizontally, "Stack Horizontally", "Stacks the selected nodes horizontally", EUserInterfaceActionType::Button, FInputChord() )
76 Вызывает UI_COMMAND( StackNodesVertically, "Stack Vertically", "Stacks the selected nodes vertically", EUserInterfaceActionType::Button, FInputChord() )
78 Вызывает UI_COMMAND( EnableNodes, "Enable Nodes", "Selected node(s) will be enabled.", EUserInterfaceActionType::Check, FInputChord() )
79 Вызывает UI_COMMAND( DisableNodes, "Disable Nodes", "Selected node(s) will be disabled.", EUserInterfaceActionType::Check, FInputChord() )
80 Вызывает UI_COMMAND( EnableNodes_Always, "Enable Nodes (Always)", "Selected node(s) will always be enabled.", EUserInterfaceActionType::RadioButton, FInputChord() )
81 Вызывает UI_COMMAND( EnableNodes_DevelopmentOnly, "Enable Nodes (Development Only)", "Selected node(s) will be enabled in development mode only.", EUserInterfaceActionType::RadioButton, FInputChord() )
83 Вызывает UI_COMMAND( SelectReferenceInLevel, "Find Actor in Level", "Select the actor referenced by this node in the level", EUserInterfaceActionType::Button, FInputChord() )
84 Вызывает UI_COMMAND( AssignReferencedActor, "Assign Selected Actor", "Assign the selected actor to be this node's referenced object", EUserInterfaceActionType::Button, FInputChord() )
85 Вызывает UI_COMMAND( FindReferences, "Find References", "Find references of this item", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Shift | EModifierKey::Alt) )
86 Вызывает UI_COMMAND( FindReferencesByNameLocal, "By Name", "Find references of this item by name", EUserInterfaceActionType::Button, FInputChord() )
87 Вызывает UI_COMMAND( FindReferencesByNameGlobal, "By Name (All)", "Find references of this item by name in all blueprints", EUserInterfaceActionType::Button, FInputChord() )
88 Вызывает UI_COMMAND( FindReferencesByClassMemberLocal, "By Class Member", "Find references of this item by class member", EUserInterfaceActionType::Button, FInputChord() )
89 Вызывает UI_COMMAND( FindReferencesByClassMemberGlobal, "By Class Member (All)", "Find references of this item by class member in all blueprints", EUserInterfaceActionType::Button, FInputChord() )
90 Вызывает UI_COMMAND( FindAndReplaceReferences, "Replace References", "Brings up a window to help find and replace all instances of this item", EUserInterfaceActionType::Button, FInputChord() )
92 Вызывает UI_COMMAND( GoToDefinition, "Goto Definition", "Jumps to the definition of the selected node if available, e.g., C++ code for a native function or the graph for a Blueprint function.", EUserInterfaceActionType::Button, FInputChord(EKeys::G, EModifierKey::Alt) )
94 Вызывает UI_COMMAND( OpenInNewTab, "Open in New Tab", "Opens this function, macro or collapsed graph in a new tab.", EUserInterfaceActionType::Button, FInputChord() )
96 Вызывает UI_COMMAND( BreakThisLink, "Break This Link", "Breaks the selected pin's only link.", EUserInterfaceActionType::Button, FInputChord() )
97 Вызывает UI_COMMAND( BreakPinLinks, "Break All Pin Links", "Breaks all of the selected pin's links", EUserInterfaceActionType::Button, FInputChord() )
98 Вызывает UI_COMMAND( PromoteToVariable, "Promote to Variable", "Promotes something to a variable", EUserInterfaceActionType::Button, FInputChord() )
99 Вызывает UI_COMMAND( PromoteToLocalVariable, "Promote to Local Variable", "Promotes something to a local variable of the current function", EUserInterfaceActionType::Button, FInputChord() )
100 Вызывает UI_COMMAND( SplitStructPin, "Split Struct Pin", "Breaks a struct pin in to a separate pin per element", EUserInterfaceActionType::Button, FInputChord() )
101 Вызывает UI_COMMAND( RecombineStructPin, "Recombine Struct Pin", "Takes struct pins that have been broken in to composite elements and combines them back to a single struct pin", EUserInterfaceActionType::Button, FInputChord() )
102 Вызывает UI_COMMAND( StartWatchingPin, "Watch This Value", "Adds this pin or variable to the watch list", EUserInterfaceActionType::Button, FInputChord() )
103 Вызывает UI_COMMAND( StopWatchingPin, "Stop Watching This Value", "Removes this pin or variable from the watch list ", EUserInterfaceActionType::Button, FInputChord() )
104 Вызывает UI_COMMAND( ResetPinToDefaultValue, "Reset to Default Value", "Reset value of this pin to the default", EUserInterfaceActionType::Button, FInputChord() )
105 Вызывает UI_COMMAND( SelectAllInputNodes, "Select All Input Nodes", "Adds all input Nodes linked to this Pin to selection", EUserInterfaceActionType::Button, FInputChord() )
106 Вызывает UI_COMMAND( SelectAllOutputNodes, "Select All Output Nodes", "Adds all output Nodes linked to this Pin to selection", EUserInterfaceActionType::Button, FInputChord() )
108 Вызывает UI_COMMAND( CreateComment, "Create Comment", "Create a comment box", EUserInterfaceActionType::Button, FInputChord(EKeys::C))
109 Вызывает UI_COMMAND( CreateCustomEvent, "Create Custom Event", "Create a new custom event node.", EUserInterfaceActionType::Button, FInputChord())
111 Вызывает UI_COMMAND( ZoomIn, "Zoom In", "Zoom in on the graph editor", EUserInterfaceActionType::Button, FInputChord(EKeys::Add))
112 Вызывает UI_COMMAND( ZoomOut, "Zoom Out", "Zoom out from the graph editor", EUserInterfaceActionType::Button, FInputChord(EKeys::Subtract))
114 Вызывает UI_COMMAND( GoToDocumentation, "View Documentation", "View documentation for this node.", EUserInterfaceActionType::Button, FInputChord())
116 Вызывает UI_COMMAND( SummonCreateNodeMenu, "Open Create Node Menu", "Opens the create node menu at the last known mouse position.", EUserInterfaceActionType::Button, FInputChord(EKeys::Tab) )
119 Объявляет — TArray< FKey, TInlineAllocator<10> > NumberKeys;
120 Вызывает NumberKeys.Add( EKeys::Zero )
121 Вызывает NumberKeys.Add( EKeys::One )
122 Вызывает NumberKeys.Add( EKeys::Two )
123 Вызывает NumberKeys.Add( EKeys::Three )
124 Вызывает NumberKeys.Add( EKeys::Four )
125 Вызывает NumberKeys.Add( EKeys::Five )
126 Вызывает NumberKeys.Add( EKeys::Six )
127 Вызывает NumberKeys.Add( EKeys::Seven )
128 Вызывает NumberKeys.Add( EKeys::Eight )
129 Вызывает NumberKeys.Add( EKeys::Nine )
131 Объявляет — const int32 NumQuickJumpCommands = NumberKeys.Num();
132 Вызывает QuickJumpCommands.Reserve(NumQuickJumpCommands)
134 Цикл — for (int32 QuickJumpIndex = 0; QuickJumpIndex < NumQuickJumpCommands; ++QuickJumpIndex)
136   Объявляет — const FText QuickJumpIndexText = FText::AsNumber(QuickJumpIndex);
138   Объявляет — FQuickJumpCommandInfo QuickJumpCommandInfo;
140   Записывает в QuickJumpCommandInfo.QuickJump значение FUICommandInfoDecl( this->AsShared(), //Command class FName(*FString::Printf(TEXT("QuickJump%i"), QuickJumpIndex)), //CommandName FText::Format(LOCTEXT("QuickJump", "Quick Jump {0}"), QuickJumpIndexText), //Localized label FText::Format(LOCTEXT("QuickJump_ToolTip", "Jump to the location and zoom level bound to {0}"), QuickJumpIndexText))//Localized tooltip .UserInterfaceType(EUserInterfaceActionType::Button) //interface type .DefaultChord(FInputChord(EModifierKey::Shift, NumberKeys[QuickJumpIndex]))
149   Записывает в QuickJumpCommandInfo.SetQuickJump значение FUICommandInfoDecl( this->AsShared(), //Command class FName(*FString::Printf(TEXT("SetQuickJump%i"), QuickJumpIndex)), //CommandName FText::Format(LOCTEXT("SetQuickJump", "Set Quick Jump {0}"), QuickJumpIndexText), //Localized label FText::Format(LOCTEXT("SetQuickJump_ToolTip", "Save the graph's current location and zoom level as quick jump {0}"), QuickJumpIndexText))//Localized tooltip .UserInterfaceType(EUserInterfaceActionType::Button) //interface type .DefaultChord(FInputChord(EModifierKey::Control, NumberKeys[QuickJumpIndex]))
158   Записывает в QuickJumpCommandInfo.ClearQuickJump значение FUICommandInfoDecl( this->AsShared(), //Command class FName(*FString::Printf(TEXT("ClearQuickJump%i"), QuickJumpIndex)), //CommandName FText::Format(LOCTEXT("ClearQuickJump", "Clear Quick Jump {0}"), QuickJumpIndexText), //Localized label FText::Format(LOCTEXT("ClearQuickJump_ToolTip", "Clear the saved location and zoom level at quick jump {0}"), QuickJumpIndexText))//Localized tooltip .UserInterfaceType(EUserInterfaceActionType::Button) //interface type .DefaultChord(FInputChord())
167   Вызывает QuickJumpCommands.Add(QuickJumpCommandInfo)
170 Вызывает UI_COMMAND( ClearAllQuickJumps, "Clear All Quick Jumps", "Clear all quick jump bindings", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-1038283"></a>

## FGraphEditorCommands::Register

Source/Editor/GraphEditor/Private/GraphEditorActions.cpp, строка 173 · function

```
void FGraphEditorCommands::Register()
```

Возвращает результат FGraphEditorCommandsImpl::Register без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FGraphEditorCommandsImpl::Register()
```

<a id="sym-1038284"></a>

## FGraphEditorCommands::Get

Source/Editor/GraphEditor/Private/GraphEditorActions.cpp, строка 178 · function

```
const FGraphEditorCommandsImpl & FGraphEditorCommands::Get()
```

Возвращает результат FGraphEditorCommandsImpl::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–181

```
180 Возвращает FGraphEditorCommandsImpl::Get()
```

<a id="sym-1038285"></a>

## FGraphEditorCommands::BuildFindReferencesMenu

Source/Editor/GraphEditor/Private/GraphEditorActions.cpp, строка 183 · function

```
void FGraphEditorCommands::BuildFindReferencesMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 183–193

```
185 Вызывает MenuBuilder.BeginSection("FindReferences")
187 Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindReferencesByNameLocal)
188 Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindReferencesByNameGlobal)
189 Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindReferencesByClassMemberLocal)
190 Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindReferencesByClassMemberGlobal)
192 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1038286"></a>

## FGraphEditorCommands::Unregister

Source/Editor/GraphEditor/Private/GraphEditorActions.cpp, строка 195 · function

```
void FGraphEditorCommands::Unregister()
```

Возвращает результат FGraphEditorCommandsImpl::Unregister без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FGraphEditorCommandsImpl::Unregister()
```

<a id="sym-1038287"></a>

## FGraphEditorDragDropAction::FGraphEditorDragDropAction

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 33 · function

```
FGraphEditorDragDropAction::FGraphEditorDragDropAction()
```

AST · строки 33–36

```
34 Инициализирует — : bDropTargetValid(true)
35 Пустое тело функции.
```

<a id="sym-1038288"></a>

## FGraphEditorDragDropAction::GetHoveredPin

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 38 · function

```
UEdGraphPin * FGraphEditorDragDropAction::GetHoveredPin() const
```

Возвращает результат HoveredPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает HoveredPin.Get()
```

<a id="sym-1038289"></a>

## FGraphEditorDragDropAction::GetHoveredNode

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 43 · function

```
UEdGraphNode * FGraphEditorDragDropAction::GetHoveredNode() const
```

Возвращает результат HoveredNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает HoveredNode.Get()
```

<a id="sym-1038290"></a>

## FGraphEditorDragDropAction::GetHoveredGraph

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 48 · function

```
UEdGraph * FGraphEditorDragDropAction::GetHoveredGraph() const
```

AST · строки 48–66

```
52 Если (HoveredGraph.IsValid())
54   Возвращает HoveredGraph->GetGraphObj()
56 Иначе
56   Если (UEdGraphNode* Node = GetHoveredNode())
58     Возвращает Node->GetGraph()
60   Иначе
60     Если (UEdGraphPin* Pin = GetHoveredPin())
62       Возвращает Pin->GetOwningNode()->GetGraph()
65 Возвращает NULL
```

<a id="sym-1038291"></a>

## FGraphEditorDragDropAction::SetHoveredPin

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 68 · function

```
void FGraphEditorDragDropAction::SetHoveredPin(UEdGraphPin * InPin)
```

AST · строки 68–75

```
70 Если (HoveredPin.Get() != InPin)
72   Записывает в HoveredPin значение InPin
73   Вызывает HoverTargetChanged()
```

<a id="sym-1038292"></a>

## FGraphEditorDragDropAction::SetHoveredNode

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 77 · function

```
void FGraphEditorDragDropAction::SetHoveredNode(const TSharedPtr<SGraphNode> & InNode)
```

AST · строки 77–80

```
79 Вызывает SetHoveredNode(InNode.IsValid() ? InNode->GetNodeObj() : nullptr)
```

<a id="sym-1038293"></a>

## FGraphEditorDragDropAction::SetHoveredNode

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 82 · function

```
void FGraphEditorDragDropAction::SetHoveredNode(UEdGraphNode * InNode)
```

AST · строки 82–89

```
84 Если (HoveredNode != InNode)
86   Записывает в HoveredNode значение InNode
87   Вызывает HoverTargetChanged()
```

<a id="sym-1038294"></a>

## FGraphEditorDragDropAction::SetHoveredGraph

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 91 · function

```
void FGraphEditorDragDropAction::SetHoveredGraph(const TSharedPtr<SGraphPanel> & InGraph)
```

AST · строки 91–98

```
93 Если (HoveredGraph != InGraph)
95   Записывает в HoveredGraph значение InGraph
96   Вызывает HoverTargetChanged()
```

<a id="sym-1038295"></a>

## FGraphEditorDragDropAction::SetHoveredCategoryName

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 100 · function

```
void FGraphEditorDragDropAction::SetHoveredCategoryName(const FText & InHoverCategoryName)
```

AST · строки 100–107

```
102 Если (!HoveredCategoryName.EqualTo(InHoverCategoryName))
104   Записывает в HoveredCategoryName значение InHoverCategoryName
105   Вызывает HoverTargetChanged()
```

<a id="sym-1038296"></a>

## FGraphEditorDragDropAction::SetHoveredAction

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 109 · function

```
void FGraphEditorDragDropAction::SetHoveredAction(TSharedPtr<struct FEdGraphSchemaAction> Action)
```

AST · строки 109–116

```
111 Если (HoveredAction.Pin().Get() != Action.Get())
113   Записывает в HoveredAction значение Action
114   Вызывает HoverTargetChanged()
```

<a id="sym-1038297"></a>

## FGraphEditorDragDropAction::DroppedOnPin

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 118 · function

```
FReply FGraphEditorDragDropAction::DroppedOnPin(FVector2D ScreenPosition,FVector2D GraphPosition)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FReply::Unhandled()
```

<a id="sym-1038298"></a>

## FGraphEditorDragDropAction::DroppedOnPin

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 123 · function

```
FReply FGraphEditorDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST с фрагментами · строки 123–128

```
125 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DroppedOnPin(FVector2D(ScreenPosition), FVector2D(GraphPosition));
127 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1038299"></a>

## FGraphEditorDragDropAction::DroppedOnNode

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 130 · function

```
FReply FGraphEditorDragDropAction::DroppedOnNode(FVector2D ScreenPosition,FVector2D GraphPosition)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FReply::Unhandled()
```

<a id="sym-1038300"></a>

## FGraphEditorDragDropAction::DroppedOnNode

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 135 · function

```
FReply FGraphEditorDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST с фрагментами · строки 135–140

```
137 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DroppedOnNode(FVector2D(ScreenPosition), FVector2D(GraphPosition));
139 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1038301"></a>

## FGraphEditorDragDropAction::DroppedOnPanel

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 142 · function

```
FReply FGraphEditorDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,FVector2D ScreenPosition,FVector2D GraphPosition,UEdGraph & Graph)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FReply::Unhandled()
```

<a id="sym-1038302"></a>

## FGraphEditorDragDropAction::DroppedOnPanel

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 147 · function

```
FReply FGraphEditorDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST с фрагментами · строки 147–152

```
149 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DroppedOnPanel(Panel, FVector2D(ScreenPosition), FVector2D(GraphPosition), Graph);
151 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1038303"></a>

## FGraphEditorDragDropAction::Construct

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 154 · function

```
void FGraphEditorDragDropAction::Construct()
```

AST · строки 154–162

```
157 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
158 Объявляет — const bool bShowImmediately = false;
159 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), bShowImmediately)
161 Вызывает HoverTargetChanged()
```

<a id="sym-1038304"></a>

## FGraphEditorDragDropAction::HasFeedbackMessage

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 164 · function

```
bool FGraphEditorDragDropAction::HasFeedbackMessage()
```

AST · строки 164–167

```
166 Возвращает CursorDecoratorWindow->GetContent() != SNullWidget::NullWidget
```

<a id="sym-1038305"></a>

## FGraphEditorDragDropAction::SetFeedbackMessage

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 169 · function

```
void FGraphEditorDragDropAction::SetFeedbackMessage(const TSharedPtr<SWidget> & Message)
```

AST · строки 169–188

```
171 Если (Message.IsValid())
173   Вызывает CursorDecoratorWindow->ShowWindow()
174   Вызывает CursorDecoratorWindow->SetContent ( SNew(SBorder) . BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ Message.ToSharedRef() ] )
183 Иначе
185   Вызывает CursorDecoratorWindow->HideWindow()
186   Вызывает CursorDecoratorWindow->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1038306"></a>

## FGraphEditorDragDropAction::SetSimpleFeedbackMessage

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 190 · function

```
void FGraphEditorDragDropAction::SetSimpleFeedbackMessage(const FSlateBrush * Icon,const FSlateColor & IconColor,const FText & Message,const FSlateBrush * SecondaryIcon,const FSlateColor SecondaryColor)
```

AST · строки 190–238

```
196 Объявляет — TAttribute<EVisibility> ErrorIconVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateRaw(this, &FGraphEditorDragDropAction::GetErrorIconVisible));
197 Объявляет — TAttribute<EVisibility> IconVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateRaw(this, &FGraphEditorDragDropAction::GetIconVisible));
199 Объявляет — TSharedRef<SWidget> TypeImage = SPinTypeSelector::ConstructPinTypeImage(Icon, IconColor, SecondaryIcon, SecondaryColor, TSharedPtr<SToolTip>());
201 Вызывает SetFeedbackMessage( SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .Visibility(ErrorIconVisibility) [ SNew(SImage) .Image( FAppStyle::GetBrush( TEXT("Graph.ConnectorFeedback.Error") )) .ColorAndOpacity( FLinearColor::White ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .Visibility(IconVisibility) [ TypeImage ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .MaxWidth(500) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt( 480 ) .Text( Message ) ] )
```

<a id="sym-1038307"></a>

## FGraphEditorDragDropAction::GetIconVisible

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 240 · function

```
EVisibility FGraphEditorDragDropAction::GetIconVisible() const
```

Выбирает возвращаемое выражение по условию bDropTargetValid. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 240–243

```
242 Возвращает bDropTargetValid ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1038308"></a>

## FGraphEditorDragDropAction::GetErrorIconVisible

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 245 · function

```
EVisibility FGraphEditorDragDropAction::GetErrorIconVisible() const
```

Выбирает возвращаемое выражение по условию bDropTargetValid. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 245–248

```
247 Возвращает bDropTargetValid ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1038309"></a>

## FGraphSchemaActionDragDropAction::HoverTargetChanged

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 252 · function

```
void FGraphSchemaActionDragDropAction::HoverTargetChanged()
```

AST · строки 252–265

```
254 Если (SourceAction.IsValid())
256   Объявляет — const FSlateBrush* PrimarySymbol;
257   Объявляет — const FSlateBrush* SecondarySymbol;
258   Объявляет — FSlateColor PrimaryColor;
259   Объявляет — FSlateColor SecondaryColor;
260   Вызывает GetDefaultStatusSymbol(/*out*/ PrimarySymbol, /*out*/ PrimaryColor, /*out*/ SecondarySymbol, /*out*/ SecondaryColor)
263   Вызывает SetSimpleFeedbackMessage(PrimarySymbol, PrimaryColor, SourceAction->GetMenuDescription(), SecondarySymbol, SecondaryColor)
```

<a id="sym-1038310"></a>

## FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 267 · function

```
void FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

AST · строки 267–273

```
269 Записывает в PrimaryBrushOut значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.NewNode"))
270 Записывает в IconColorOut значение FLinearColor::White
271 Записывает в SecondaryBrushOut значение nullptr
272 Записывает в SecondaryColorOut значение FLinearColor::White
```

<a id="sym-1038311"></a>

## FGraphSchemaActionDragDropAction::DroppedOnPanel

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 275 · function

```
FReply FGraphSchemaActionDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 275–285

```
277 Если (SourceAction.IsValid())
279   Объявляет — TArray<UEdGraphPin*> DummyPins;
280   Вызывает SourceAction->PerformAction(&Graph, DummyPins, FDeprecateSlateVector2D(GraphPosition))
282   Возвращает FReply::Handled()
284 Возвращает FReply::Unhandled()
```

<a id="sym-1038312"></a>

## FGraphSchemaActionDragDropAction::DroppedOnPin

Source/Editor/GraphEditor/Private/GraphEditorDragDropAction.cpp, строка 287 · function

```
FReply FGraphSchemaActionDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 287–305

```
289 Если (UEdGraph* Graph = GetHoveredGraph())
291   Если (SourceAction.IsValid())
293     Объявляет — TArray<UEdGraphPin*> DummyPins;
294     Если (UEdGraphPin* Pin = GetHoveredPin())
296       Вызывает DummyPins.Add(Pin)
299     Вызывает SourceAction->PerformAction(Graph, DummyPins, FDeprecateSlateVector2D(GraphPosition))
301     Возвращает FReply::Handled()
304 Возвращает FReply::Unhandled()
```

<a id="sym-1038313"></a>

## IMPLEMENT_MODULE

Source/Editor/GraphEditor/Private/GraphEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FGraphEditorModule,GraphEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1038314"></a>

## FGraphEditorModule::StartupModule

Source/Editor/GraphEditor/Private/GraphEditorModule.cpp, строка 23 · function

```
void FGraphEditorModule::StartupModule()
```

AST · строки 23–36

```
25 Вызывает FGraphEditorCommands::Register()
27 Объявляет — TArray< TWeakPtr<SGraphEditor> >& Instances = SGraphEditor::AllInstances;
28 Цикл — for (auto InstanceIt = SGraphEditor::AllInstances.CreateIterator(); InstanceIt; ++InstanceIt)
30   Объявляет — TWeakPtr<SGraphEditor>& Instance = *InstanceIt;
31   Если (Instance.IsValid())
33     Вызывает Instance.Pin()->OnModuleReloaded()
```

<a id="sym-1038315"></a>

## FGraphEditorModule::ShutdownModule

Source/Editor/GraphEditor/Private/GraphEditorModule.cpp, строка 38 · function

```
void FGraphEditorModule::ShutdownModule()
```

AST · строки 38–54

```
40 Вызывает UToolMenus::UnRegisterStartupCallback(this)
41 Вызывает UToolMenus::UnregisterOwner(this)
44 Цикл — for (auto InstanceIt = SGraphEditor::AllInstances.CreateIterator(); InstanceIt; ++InstanceIt)
46   Объявляет — TWeakPtr<SGraphEditor>& Instance = *InstanceIt;
47   Если (Instance.IsValid())
49     Вызывает Instance.Pin()->OnModuleUnloading()
53 Вызывает FGraphEditorCommands::Unregister()
```

<a id="sym-1038316"></a>

## FGraphEditorModule::PRIVATE_MakeGraphEditor

Source/Editor/GraphEditor/Private/GraphEditorModule.cpp, строка 61 · function

```
TSharedRef<SGraphEditor> FGraphEditorModule::PRIVATE_MakeGraphEditor(const TSharedPtr<FUICommandList> & InAdditionalCommands,const TAttribute<bool> & InIsEditable,const TAttribute<bool> & InDisplayAsReadOnly,const TAttribute<bool> & InIsEmpty,TAttribute<FGraphAppearanceInfo> Appearance,TSharedPtr<SWidget> InTitleBar,UEdGraph * InGraphToEdit,SGraphEditor::FGraphEditorEvents InGraphEvents,bool InAutoExpandActionMenu,TSharedPtr<TArray<FDiffSingleResult>> DiffResults,TAttribute<int32> FocusedDiffResult,FSimpleDelegate InOnNavigateHistoryBack,FSimpleDelegate InOnNavigateHistoryForward,TAttribute<bool> ShowGraphStateOverlay,TAttribute<bool> AllowConnectionSlicing,FOnGraphEditorTickDelegate InOnTickDelegate,bool bGraphSupportsInvalidation)
```

AST · строки 61–98

```
80 Возвращает SNew(SGraphEditorImpl) .AdditionalCommands(InAdditionalCommands) .IsEditable(InIsEditable) .DisplayAsReadOnly(InDisplayAsReadOnly) .Appearance(Appearance) .TitleBar(InTitleBar) .GraphToEdit(InGraphToEdit) .GraphEvents(InGraphEvents) .AutoExpandActionMenu(InAutoExpandActionMenu) .DiffResults(DiffResults) .FocusedDiffResult(FocusedDiffResult) .OnNavigateHistoryBack(InOnNavigateHistoryBack) .OnNavigateHistoryForward(InOnNavigateHistoryForward) .OnTick(InOnTickDelegate) .ShowGraphStateOverlay(ShowGraphStateOverlay) .AllowConnectionSlicing(AllowConnectionSlicing) .GraphSupportsInvalidation(bGraphSupportsInvalidation)
```

<a id="sym-1038317"></a>

## UGraphEditorSettings::UGraphEditorSettings

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 13 · function

```
UGraphEditorSettings::UGraphEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–106

```
14 Инициализирует — : Super(ObjectInitializer) , PanningMouseButton(EGraphPanningMouseButton::Right) , bUseHighPrecisionMouseMovement(true) , bUseInterpolationWithManualPanning(false) , PaddingAbovePin(4.0f) , PaddingBelowPin(4.0f) , PaddingRightOfInput(10.0f) , PaddingLeftOfOutput(10.0f) , PaddingTowardsNodeEdge(10.0f) , bTreatSplinesLikePins(true) , SplineHoverTolerance(2.0f) , SplineCloseTolerance(6.0f) , ForwardSplineHorizontalDeltaRange(1000.0f) , ForwardSplineVerticalDeltaRange(1000.0f) , ForwardSplineTangentFromHorizontalDelta(1.0f, 0.0f) , ForwardSplineTangentFromVerticalDelta(1.0f, 0.0f) , BackwardSplineHorizontalDeltaRange(200.0f) , BackwardSplineVerticalDeltaRange(200.0f) , BackwardSplineTangentFromHorizontalDelta(2.0f, 0.0f) , BackwardSplineTangentFromVerticalDelta(1.5f, 0.0f) , PaddingAutoCollateIncrement(20.0f) , bOpenCreateMenuOnBlankGraphAreas(true)
37 Записывает в DataPinStyle значение BPST_VariantA
40 Записывает в DefaultPinTypeColor значение FLinearColor(0.750000f, 0.6f, 0.4f, 1.0f)
41 Записывает в ExecutionPinTypeColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
42 Записывает в BooleanPinTypeColor значение FLinearColor(0.300000f, 0.0f, 0.0f, 1.0f)
43 Записывает в BytePinTypeColor значение FLinearColor(0.0f, 0.160000f, 0.131270f, 1.0f)
44 Записывает в ClassPinTypeColor значение FLinearColor(0.1f, 0.0f, 0.5f, 1.0f)
45 Записывает в IntPinTypeColor значение FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f)
46 Записывает в Int64PinTypeColor значение FLinearColor(0.413575f, 0.770000f, 0.429609f, 1.0f)
47 Записывает в FloatPinTypeColor значение FLinearColor(0.357667f, 1.0f, 0.060000f, 1.0f)
48 Записывает в DoublePinTypeColor значение FLinearColor(0.039216f, 0.666667f, 0.0f, 1.0f)
49 Записывает в RealPinTypeColor значение FLinearColor(0.039216f, 0.666667f, 0.0f, 1.0f)
50 Записывает в NamePinTypeColor значение FLinearColor(0.607717f, 0.224984f, 1.0f, 1.0f)
51 Записывает в DelegatePinTypeColor значение FLinearColor(1.0f, 0.04f, 0.04f, 1.0f)
52 Записывает в ObjectPinTypeColor значение FLinearColor(0.0f, 0.4f, 0.910000f, 1.0f)
53 Записывает в SoftObjectPinTypeColor значение FLinearColor(0.3f, 1.0f, 1.0f, 1.0f)
54 Записывает в SoftClassPinTypeColor значение FLinearColor(1.0f, 0.3f, 1.0f, 1.0f)
55 Записывает в InterfacePinTypeColor значение FLinearColor(0.8784f, 1.0f, 0.4f, 1.0f)
56 Записывает в StringPinTypeColor значение FLinearColor(1.0f, 0.0f, 0.660537f, 1.0f)
57 Записывает в TextPinTypeColor значение FLinearColor(0.8f, 0.2f, 0.4f, 1.0f)
58 Записывает в StructPinTypeColor значение FLinearColor(0.0f, 0.1f, 0.6f, 1.0f)
59 Записывает в WildcardPinTypeColor значение FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f)
60 Записывает в VectorPinTypeColor значение FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f)
61 Записывает в RotatorPinTypeColor значение FLinearColor(0.353393f, 0.454175f, 1.0f, 1.0f)
62 Записывает в TransformPinTypeColor значение FLinearColor(1.0f, 0.172585f, 0.0f, 1.0f)
63 Записывает в IndexPinTypeColor значение FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f)
65 Записывает в DefaultDataWireThickness значение 1.5f
66 Записывает в DefaultExecutionWireThickness значение 2.5f
69 Записывает в TraceAttackColor значение FLinearColor(1.0f, 0.05f, 0.0f, 1.0f)
70 Записывает в TraceAttackWireThickness значение 6.0f
71 Записывает в TraceSustainColor значение FLinearColor(1.0f, 0.7f, 0.4f, 1.0f)
72 Записывает в TraceSustainWireThickness значение 3.5f
73 Записывает в TraceReleaseColor значение FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
74 Записывает в TraceReleaseWireThickness значение 1.5f
77 Записывает в TracePositionBonusPeriod значение 0.5f
78 Записывает в TracePositionExponent значение 5.0f
79 Записывает в TraceAttackHoldPeriod значение 0.3f
80 Записывает в TraceDecayPeriod значение 0.4f
81 Записывает в TraceDecayExponent значение 1.8f
82 Записывает в TraceSustainHoldPeriod значение 0.4f
83 Записывает в TraceReleasePeriod значение 1.5f
84 Записывает в TraceReleaseExponent значение 1.4f
87 Записывает в DefaultCommentNodeMoveMode значение ECommentBoxMode::GroupMovement
88 Записывает в bShowCommentBubbleWhenZoomedOut значение false
91 Записывает в EventNodeTitleColor значение FLinearColor(1.f, 0.0f, 0.0f, 1.0f)
92 Записывает в FunctionCallNodeTitleColor значение FLinearColor(0.190525f, 0.583898f, 1.0f, 1.0f)
93 Записывает в PureFunctionCallNodeTitleColor значение FLinearColor(0.4f, 0.850000f, 0.350000f, 1.0f)
94 Записывает в ParentFunctionCallNodeTitleColor значение FLinearColor(1.0f, 0.170000f, 0.0f, 1.0f)
95 Записывает в FunctionTerminatorNodeTitleColor значение FLinearColor(0.6f, 0.0f, 1.0f, 1.0f)
96 Записывает в ExecBranchNodeTitleColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
97 Записывает в ExecSequenceNodeTitleColor значение FLinearColor(0.8f, 0.4f, 0.4f, 1.0f)
98 Записывает в ResultNodeTitleColor значение FLinearColor(1.0f, 0.65f, 0.4f, 1.0f)
99 Записывает в DefaultCommentNodeTitleColor значение FLinearColor(0.15f, 0.15f, 0.15f, 0.5f)
100 Записывает в PreviewNodeTitleColor значение FLinearColor(0.0f, 0.0f, 1.0f, 1.0f)
103 Записывает в SliceLineColor значение FLinearColor(1.0f, 0.9f, 0.1f, 1.f)
104 Записывает в SliceLineDashLength значение 8.f
105 Записывает в SliceLineThickness значение 2.f
```

<a id="sym-1038318"></a>

## UGraphEditorSettings::PostEditChangeProperty

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 109 · function

```
void UGraphEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 109–120

```
111 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
113 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UGraphEditorSettings, DataPinStyle)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UGraphEditorSettings, PaddingTowardsNodeEdge)))
119 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1038319"></a>

## UGraphEditorSettings::GetInputPinPadding

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 123 · function

```
FMargin UGraphEditorSettings::GetInputPinPadding() const
```

AST · строки 123–127

```
125 Объявляет — const float HPad = FMath::Max(PaddingTowardsNodeEdge, 0.0f);
126 Возвращает FMargin(HPad, PaddingAbovePin, PaddingRightOfInput, PaddingBelowPin)
```

<a id="sym-1038320"></a>

## UGraphEditorSettings::GetOutputPinPadding

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 129 · function

```
FMargin UGraphEditorSettings::GetOutputPinPadding() const
```

AST · строки 129–133

```
131 Объявляет — const float HPad = FMath::Max(PaddingTowardsNodeEdge, 0.0f);
132 Возвращает FMargin(PaddingLeftOfOutput, PaddingAbovePin, HPad, PaddingBelowPin)
```

<a id="sym-1038321"></a>

## UGraphEditorSettings::GetNonPinNodeBodyPadding

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 135 · function

```
FMargin UGraphEditorSettings::GetNonPinNodeBodyPadding() const
```

AST · строки 135–139

```
137 Объявляет — const float NegativeHPad = FMath::Max(-PaddingTowardsNodeEdge, 0.0f);
138 Возвращает FMargin(NegativeHPad, 0.0f, NegativeHPad, 0.0f)
```

<a id="sym-1038322"></a>

## UGraphEditorSettings::GetShadowDeltaSize

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 141 · function

```
UE::Slate::FDeprecateVector2DResult UGraphEditorSettings::GetShadowDeltaSize() const
```

AST · строки 141–146

```
143 Объявляет — FVector2f ShadowSize = FAppStyle::GetVector(TEXT("Graph.Node.ShadowSize"));
144 Обновляет ShadowSize.X операцией += с FMath::Min(PaddingTowardsNodeEdge, 0.0f)
145 Возвращает ShadowSize
```

<a id="sym-1038323"></a>

## UGraphEditorSettings::ComputeSplineTangent

Source/Editor/GraphEditor/Private/GraphEditorSettings.cpp, строка 148 · function

```
UE::Slate::FDeprecateVector2DResult UGraphEditorSettings::ComputeSplineTangent(const UE::Slate::FDeprecateVector2DParameter & Start,const UE::Slate::FDeprecateVector2DParameter & End) const
```

AST · строки 148–164

```
150 Объявляет — const FVector2f DeltaPos = End - Start;
151 Объявляет — const bool bGoingForward = DeltaPos.X >= 0.0f;
153 Объявляет — const float ClampedTensionX = FMath::Min(FMath::Abs(DeltaPos.X), bGoingForward ? ForwardSplineHorizontalDeltaRange : BackwardSplineHorizontalDeltaRange);
154 Объявляет — const float ClampedTensionY = FMath::Min(FMath::Abs(DeltaPos.Y), bGoingForward ? ForwardSplineVerticalDeltaRange : BackwardSplineVerticalDeltaRange);
156 Если (bGoingForward)
158   Возвращает (ClampedTensionX * ForwardSplineTangentFromHorizontalDelta) + (ClampedTensionY * ForwardSplineTangentFromVerticalDelta)
160 Иначе
162   Возвращает (ClampedTensionX * BackwardSplineTangentFromHorizontalDelta) + (ClampedTensionY * BackwardSplineTangentFromVerticalDelta)
```

<a id="sym-1038324"></a>

## UE::Private::GetOnlyVisiblePinWithDirection

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 15 · function

```
UEdGraphPin * UE::Private::GetOnlyVisiblePinWithDirection(UEdGraphNode * Node,EEdGraphPinDirection PinDirection,Predicate Pred)
```

AST · строки 15–42

```
18 Объявляет — const TArray<UEdGraphPin*>& Pins = Node->GetAllPins();
19 Объявляет — UEdGraphPin* Result = nullptr;
20 Перебор — for(UEdGraphPin* Pin : Pins)
22   Если (Pin->bHidden)
24     Переходит к следующей итерации — continue;
27   Если (Pin->Direction == PinDirection && Pred(Pin))
29     Если (Result)
31       Записывает в Result значение nullptr
32       Выходит из ближайшего цикла или switch — break;
34     Иначе
36       Записывает в Result значение Pin
41 Возвращает Result
```

<a id="sym-1038325"></a>

## UE::Private::GetFirstAndOnlyVisibleOutputPin

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 44 · function

```
UEdGraphPin * UE::Private::GetFirstAndOnlyVisibleOutputPin(UEdGraphNode * ForNode)
```

AST · строки 44–51

```
46 Возвращает GetOnlyVisiblePinWithDirection( ForNode, EEdGraphPinDirection::EGPD_Output, [](UEdGraphPin* Pin) { return true; } )
```

<a id="sym-1038326"></a>

## UE::Private::GetFirstAndOnlyVisibleOutputPin::__anon7af27b270102

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 49 · function

```
UE::Private::GetFirstAndOnlyVisibleOutputPin::__anon7af27b270102(UEdGraphPin* Pin)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает true
```

<a id="sym-1038327"></a>

## UE::Private::GetFirstAndOnlyVisibleExecInPin

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 53 · function

```
UEdGraphPin * UE::Private::GetFirstAndOnlyVisibleExecInPin(UEdGraphNode * OnNode)
```

AST · строки 53–60

```
55 Возвращает GetOnlyVisiblePinWithDirection( OnNode, EEdGraphPinDirection::EGPD_Input, [](UEdGraphPin* Pin) { return UEdGraphSchema_K2::IsExecPin(*Pin); } )
```

<a id="sym-1038328"></a>

## UE::Private::GetFirstAndOnlyVisibleExecInPin::__anon7af27b270202

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 58 · function

```
UE::Private::GetFirstAndOnlyVisibleExecInPin::__anon7af27b270202(UEdGraphPin* Pin)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает UEdGraphSchema_K2::IsExecPin(*Pin)
```

<a id="sym-1038329"></a>

## UE::Private::GetFirstAndOnlyVisibleExecOutPin

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 62 · function

```
UEdGraphPin * UE::Private::GetFirstAndOnlyVisibleExecOutPin(UEdGraphNode * OnNode)
```

AST · строки 62–69

```
64 Возвращает GetOnlyVisiblePinWithDirection( OnNode, EEdGraphPinDirection::EGPD_Output, [](UEdGraphPin* Pin) { return UEdGraphSchema_K2::IsExecPin(*Pin); } )
```

<a id="sym-1038330"></a>

## UE::Private::GetFirstAndOnlyVisibleExecOutPin::__anon7af27b270302

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 67 · function

```
UE::Private::GetFirstAndOnlyVisibleExecOutPin::__anon7af27b270302(UEdGraphPin* Pin)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает UEdGraphSchema_K2::IsExecPin(*Pin)
```

<a id="sym-1038331"></a>

## UE::Private::FindPinConnectedTo

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 71 · function

```
UEdGraphPin * UE::Private::FindPinConnectedTo(UEdGraphNode * Node,UEdGraphPin * Pin)
```

AST · строки 71–82

```
73 Вызывает check(Node && Pin)
74 Перебор — for(UEdGraphPin* LinkedPin : Pin->LinkedTo)
76   Если (LinkedPin->GetOwningNode() == Node)
78     Возвращает LinkedPin
81 Возвращает nullptr
```

<a id="sym-1038332"></a>

## UE::Private::FindFreeCompatiblePin

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 84 · function

```
UEdGraphPin * UE::Private::FindFreeCompatiblePin(UEdGraphNode * OnNode,const UEdGraphPin * WithPin)
```

AST · строки 84–114

```
86 Если (WithPin->LinkedTo.Num() > 0)
88   Возвращает nullptr
91 Объявляет — const UEdGraphSchema* Schema = OnNode->GetSchema();
93 Перебор — for(UEdGraphPin* PinOnNode : OnNode->Pins)
95   Если (PinOnNode->bHidden)
97     Переходит к следующей итерации — continue;
100   Если (PinOnNode->LinkedTo.Num() > 0)
102     Переходит к следующей итерации — continue;
105   Объявляет — const FPinConnectionResponse Response = Schema->CanCreateConnection( PinOnNode, WithPin);
107   Если ( Response.Response == ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE )
109     Возвращает PinOnNode
113 Возвращает nullptr
```

<a id="sym-1038333"></a>

## UE::Private::HasAnyVisibleExecPins

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 116 · function

```
bool UE::Private::HasAnyVisibleExecPins(UEdGraphNode * Node)
```

AST · строки 116–131

```
118 Перебор — for(UEdGraphPin* Pin : Node->Pins)
120   Если (Pin->bHidden)
122     Переходит к следующей итерации — continue;
125   Если (UEdGraphSchema_K2::IsExecPin(*Pin))
127     Возвращает true
130 Возвращает false
```

<a id="sym-1038334"></a>

## UE::Private::GetEdGraphNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 133 · function

```
UEdGraphNode * UE::Private::GetEdGraphNode(TSharedRef<SGraphNode> FromSGraphNode)
```

AST · строки 133–136

```
135 Возвращает CastChecked<UEdGraphNode>(FromSGraphNode->GetObjectBeingDisplayed())
```

<a id="sym-1038335"></a>

## UE::Private::AreCompatibleDirection

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 137 · function

```
bool UE::Private::AreCompatibleDirection(TSharedRef<SGraphPin> Pin,UEdGraphPin * OtherPin)
```

AST · строки 137–140

```
139 Возвращает Pin->GetDirection() != OtherPin->Direction
```

<a id="sym-1038336"></a>

## UE::Private::ConnectAndSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 142 · function

```
bool UE::Private::ConnectAndSnap(UEdGraphPin * PinA,UEdGraphPin * PinB)
```

AST · строки 142–188

```
144 Вызывает check(PinA && PinB)
147 Объявляет — bool bMadeNewConnection = false;
148 Если (!PinA->LinkedTo.Contains(PinB))
150   Записывает в bMadeNewConnection значение GetDefault<UEdGraphSchema_K2>()->TryCreateConnection(PinA, PinB)
153 Если (bMadeNewConnection && !PinA->LinkedTo.Contains(PinB))
155   Вызывает ensure(false)
156   Записывает в bMadeNewConnection значение false
161 Объявляет — UEdGraphPin* FirstPin = PinA;
162 Объявляет — UEdGraphPin* SecondPin = PinB;
163 Если (UEdGraphSchema_K2::IsExecPin(*FirstPin))
165   Если (FirstPin->Direction == EEdGraphPinDirection::EGPD_Input)
167     Вызывает ::Swap(FirstPin, SecondPin)
170 Иначе
174   Если (FirstPin->Direction == EEdGraphPinDirection::EGPD_Output)
176     Вызывает ::Swap(FirstPin, SecondPin)
180 Если (FirstPin->GetSnappedChildPin() == SecondPin)
183   Возвращает bMadeNewConnection
186 Вызывает FirstPin->SetSnappedChild(SecondPin)
187 Возвращает bMadeNewConnection
```

<a id="sym-1038337"></a>

## UE::Private::ForEachDirectlySnappedNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 190 · function

```
void UE::Private::ForEachDirectlySnappedNode(UEdGraphNode * Node,TFunctionRef<void (UEdGraphNode *)> FTor)
```

AST · строки 190–206

```
192 Перебор — for (const UEdGraphPin* Pin : Node->Pins)
194   Объявляет — UEdGraphPin* SnappedChildPin = Pin->GetSnappedChildPin();
195   Если (SnappedChildPin)
197     Вызывает FTor(SnappedChildPin->GetOwningNode())
200   Объявляет — UEdGraphPin* SnappedParentPin = Pin->GetSnappedParentPin();
201   Если (SnappedParentPin)
203     Вызывает FTor(SnappedParentPin->GetOwningNode())
```

<a id="sym-1038338"></a>

## FNodeSnappingManager::FNodeSnappingManager

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 210 · function

```
FNodeSnappingManager::FNodeSnappingManager(TWeakPtr<SGraphPanel> InOwningPanel)
```

AST · строки 210–215

```
211 Инициализирует — : OwningPanel(InOwningPanel) , bIsActivelyDragging(false)
214 Вызывает check(InOwningPanel.Pin())
```

<a id="sym-1038339"></a>

## FNodeSnappingManager::RemoveNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 217 · function

```
void FNodeSnappingManager::RemoveNode(const UEdGraphNode * Node)
```

AST · строки 217–224

```
219 Объявляет — TSharedPtr<SGraphNode> GraphWidget = TryGetGraphNode(Node);
220 Если (GraphWidget)
222   Вызывает ClearAllSnaps(GraphWidget.ToSharedRef())
```

<a id="sym-1038340"></a>

## FNodeSnappingManager::IsDragging

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 226 · function

```
bool FNodeSnappingManager::IsDragging() const
```

AST · строки 226–229

```
228 Возвращает bIsActivelyDragging
```

<a id="sym-1038341"></a>

## FNodeSnappingManager::BeginDragWithSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 231 · function

```
bool FNodeSnappingManager::BeginDragWithSnap(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 231–345

```
233 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
234 Если (!OwningPanelPinned)
236   Возвращает false
239 Объявляет — int32 NodeUnderMouseIndex = INDEX_NONE;
240 Объявляет — FVector2f MousePositionInNode = FVector2f::ZeroVector;
241 Объявляет — TSharedPtr<SGraphNode> NodeStartingDrag = FindNodeForMouseInteraction(MyGeometry, PointerEvent, MousePositionInNode).Widget;
243 Если ( !NodeStartingDrag || !NodeStartingDrag->CanBeSelected(MousePositionInNode) )
245   Возвращает false
248 Записывает в OwningPanelPinned->NodeGrabOffset значение MousePositionInNode
250 Записывает в OwningPanelPinned->TotalMouseDelta значение 0.f
251 Записывает в bIsActivelyDragging значение true
253 Объявляет — UEdGraphNode* ClickedNode = CastChecked<UEdGraphNode>(NodeStartingDrag->GetObjectBeingDisplayed());
257 Объявляет — TSet<TObjectPtr<UObject>> SelectedNodes;
258 Если ( PointerEvent.IsControlDown() || PointerEvent.IsShiftDown() || OwningPanelPinned->SelectionManager.SelectedNodes.Contains(ClickedNode))
261   Записывает в SelectedNodes значение OwningPanelPinned->SelectionManager.SelectedNodes
263 Вызывает SelectedNodes.Add(ClickedNode)
268 Объявляет — TSet<TObjectPtr<UObject>> SelectedNodesPruned;
269 Перебор — for(TObjectPtr<UObject> Object : SelectedNodes)
271   Объявляет — UEdGraphNode* AsNode = CastChecked<UEdGraphNode>(Object);
272   Объявляет — bool bShouldBePruned = AsNode->IsSnappedToAny(SelectedNodes);
273   Если (bShouldBePruned)
276     Записывает в bShouldBePruned значение !UE::Private::HasAnyVisibleExecPins(AsNode)
278   Если (!bShouldBePruned)
280     Вызывает SelectedNodesPruned.Add(Object)
283 Записывает в SelectedNodes значение MoveTemp(SelectedNodesPruned)
285 Если (!SelectedNodes.Contains(ClickedNode))
288   Объявляет — UEdGraphNode* SelectionRoot = ClickedNode->GetRootSnappedParent(SelectedNodes);
289   Вызывает check(SelectionRoot)
291   Объявляет — TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(SelectionRoot);
292   Вызывает check(Widget != nullptr)
293   Записывает в NodeStartingDrag значение StaticCastSharedRef<SGraphNode>(*Widget)
297 Записывает в MoveNodeTransaction значение MakeUnique<FScopedTransaction>( SelectedNodes.Num() > 1 ? NSLOCTEXT("GraphEditor", "MoveNodesAction", "Move Nodes") : NSLOCTEXT("GraphEditor", "MoveNodeAction", "Move Node"))
302 Перебор — for(TObjectPtr<UObject> Node : SelectedNodes)
304   Объявляет — UEdGraphNode* AsEdGraphNode = CastChecked<UEdGraphNode>(Node);
305   Вызывает ModifiedNodes.Add(AsEdGraphNode)
306   Вызывает MovingNodes.Add(AsEdGraphNode)
307   Вызывает Node->Modify()
310 Перебор — for(TObjectPtr<UObject> Node : SelectedNodes)
312   Объявляет — UEdGraphNode* AsEdGraphNode = CastChecked<UEdGraphNode>(Node);
315   Объявляет — FNodeSnappingManager* Self = this;
316   Вызывает UE::Private::ForEachDirectlySnappedNode( AsEdGraphNode, [Self](UEdGraphNode* Node) { if(!Self->ModifiedNodes.Contains(Node)) { Self->ModifiedNodes.Add(Node); Node->Modify(); } } )
329 Вызывает PendingSnaps.SetNum(SelectedNodes.Num())
330 Объявляет — int32 Idx = 0;
331 Перебор — for(TObjectPtr<UObject> Object : SelectedNodes)
333   Объявляет — FPendingSnap& MoveData = PendingSnaps[Idx];
335   Объявляет — TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(Object);
336   Вызывает check(Widget != nullptr)
337   Записывает в MoveData.NodeBeingDragged значение StaticCastSharedRef<SGraphNode>(*Widget)
339   Операция — ++Idx
341 Записывает в RootDragNode значение StaticCastSharedRef<SGraphNode>(NodeStartingDrag.ToSharedRef())
342 Записывает в OwningPanelPinned->NodeUnderMousePtr значение RootDragNode
344 Возвращает true
```

<a id="sym-1038342"></a>

## FNodeSnappingManager::BeginDragWithSnap::__anon7af27b270402

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 319 · function

```
FNodeSnappingManager::BeginDragWithSnap::__anon7af27b270402(UEdGraphNode* Node)
```

Лямбда AST · строки 319–325

```
318 Захват лямбды — [Self]
320 Если (!Self->ModifiedNodes.Contains(Node))
322   Вызывает Self->ModifiedNodes.Add(Node)
323   Вызывает Node->Modify()
```

<a id="sym-1038343"></a>

## FNodeSnappingManager::FinalizeNodeMovements

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 347 · function

```
bool FNodeSnappingManager::FinalizeNodeMovements()
```

AST · строки 347–356

```
349 Если (!IsDragging())
351   Возвращает false
354 Вызывает CommitDrag()
355 Возвращает true
```

<a id="sym-1038344"></a>

## FNodeSnappingManager::UpdateDrag

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 358 · function

```
void FNodeSnappingManager::UpdateDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 358–479

```
360 Вызывает ensure(bIsActivelyDragging)
361 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
362 Если (!OwningPanelPinned)
365   Вызывает ResetDragManager()
366   Завершает вызов без значения
369 Объявляет — TSharedPtr<SGraphNode> NodeBeingDragged = RootDragNode;
370 Если (!ensure(NodeBeingDragged))
372   Завершает вызов без значения
375 Объявляет — const FVector2f CursorDelta = MouseEvent.GetCursorDelta();
376 Обновляет OwningPanelPinned->TotalMouseDelta операцией += с CursorDelta.Size()
379 Вызывает OwningPanelPinned->UpdateViewOffset(MyGeometry, MouseEvent.GetScreenSpacePosition())
381 Объявляет — const bool bCursorInDeadZone = OwningPanelPinned->TotalMouseDelta <= FSlateApplication::Get().GetDragTriggerDistance();
384 Перебор — for(const FPendingConnection& UncommittedConnection : UncommittedConnections)
386   Объявляет — UEdGraphPin* DraggingPinResolved = UncommittedConnection.DraggingPin.Get();
387   Объявляет — UEdGraphPin* StablePinResolved = UncommittedConnection.StablePin.Get();
389   Если (DraggingPinResolved && StablePinResolved)
391     Вызывает GetSchema()->BreakSinglePinLink(DraggingPinResolved, StablePinResolved)
394 Вызывает UncommittedConnections.Reset()
396 Перебор — for(UEdGraphNode* Node : MovingNodes)
400   Перебор — for(UEdGraphPin* Pin : Node->Pins)
402     Если (Pin->GetSnappedChildNode() && UEdGraphSchema_K2::IsExecPin(*Pin) && !MovingNodes.Contains(Pin->GetSnappedChildNode()))
404       Вызывает Pin->ClearSnappedChild()
406     Иначе
406       Если (Pin->LinkedTo.Num() > 0 )
408         Объявляет — UEdGraphPin* OwningPin = Pin->LinkedTo[0];
409         Объявляет — UEdGraphNode* SnappedParentNode = OwningPin->GetSnappedChildNode();
410         Если (MovingNodes.Contains(SnappedParentNode) && !MovingNodes.Contains(OwningPin->GetOwningNode()))
412           Вызывает Pin->LinkedTo[0]->ClearSnappedChild()
418 Перебор — for(FPendingSnap& ExistingPendingSnap : PendingSnaps)
420   Если (TryToSnapDataflow(ExistingPendingSnap))
422     Переходит к следующей итерации — continue;
424   Иначе
426     Вызывает TryToSnapControlflow(ExistingPendingSnap)
432 Если ( NodeBeingDragged.IsValid() )
434   Если ( !bCursorInDeadZone )
437     Объявляет — FVector2f AnchorNodeNewPos = OwningPanelPinned->PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) ) - OwningPanelPinned->NodeGrabOffset;
440     Объявляет — const float SnapSize = static_cast<float>(OwningPanelPinned->GetSnapGridSize());
441     Записывает в AnchorNodeNewPos.X значение SnapSize * FMath::RoundToFloat( AnchorNodeNewPos.X / SnapSize )
442     Записывает в AnchorNodeNewPos.Y значение SnapSize * FMath::RoundToFloat( AnchorNodeNewPos.Y / SnapSize )
445     Вызывает OwningPanelPinned->SelectionManager.StartDraggingNode(NodeBeingDragged->GetObjectBeingDisplayed(), MouseEvent)
448     Объявляет — const FVector2f AnchorNodeOldPos = NodeBeingDragged->GetPosition2f();
449     Объявляет — const FVector2f DeltaPos = AnchorNodeNewPos - AnchorNodeOldPos;
450     Объявляет — SNodePanel::SNode::FNodeSet NodeFilter;
452     Перебор — for (const FPendingSnap& DraggingNode : PendingSnaps)
454       Вызывает DraggingNode.NodeBeingDragged->MoveTo( DraggingNode.NodeBeingDragged->GetPosition2f() + DeltaPos, NodeFilter, false)
463 Перебор — for(UEdGraphNode* Node : ModifiedNodes)
465   Объявляет — TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(Node);
466   Вызывает check(Widget != nullptr)
467   Объявляет — TSharedRef<SGraphNode> NodeTyped = StaticCastSharedRef<SGraphNode>(*Widget);
468   Вызывает ClearAllSnaps(NodeTyped)
472 Перебор — for(UEdGraphNode* Node : ModifiedNodes)
474   Объявляет — TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(Node);
475   Вызывает check(Widget != nullptr)
476   Объявляет — TSharedRef<SGraphNode> NodeTyped = StaticCastSharedRef<SGraphNode>(*Widget);
477   Вызывает UpdateSnapsFromModel(NodeTyped)
```

<a id="sym-1038345"></a>

## FNodeSnappingManager::HandleGraphChanged

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 481 · function

```
void FNodeSnappingManager::HandleGraphChanged()
```

AST · строки 481–508

```
483 Объявляет — TSharedRef<SGraphPanel> OwningPanelPinned = OwningPanel.Pin().ToSharedRef();
484 Объявляет — UEdGraph* DisplayedGraph = OwningPanelPinned->GraphObj;
485 Если (!DisplayedGraph)
487   Завершает вызов без значения
493 Перебор — for(UEdGraphNode* Node : DisplayedGraph->Nodes)
495   Объявляет — TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(Node);
496   Вызывает check(Widget != nullptr)
497   Объявляет — TSharedRef<SGraphNode> NodeTyped = StaticCastSharedRef<SGraphNode>(*Widget);
498   Вызывает ClearAllSnaps(NodeTyped)
501 Перебор — for(UEdGraphNode* Node : DisplayedGraph->Nodes)
503   Объявляет — TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(Node);
504   Вызывает check(Widget != nullptr)
505   Объявляет — TSharedRef<SGraphNode> NodeTyped = StaticCastSharedRef<SGraphNode>(*Widget);
506   Вызывает UpdateSnapsFromModel(NodeTyped)
```

<a id="sym-1038346"></a>

## FNodeSnappingManager::ForEachNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 510 · function

```
void FNodeSnappingManager::ForEachNode(TFunctionRef<void (const TSharedRef<SNodePanel::SNode> &)> Ftor) const
```

AST · строки 510–524

```
512 Объявляет — TSharedRef<SGraphPanel> OwningPanelPinned = OwningPanel.Pin().ToSharedRef();
514 Объявляет — const auto SGraphNodeAdapter = [&Ftor](const TSharedRef<SGraphNode>& GraphNode) { Ftor(GraphNode); };
519 Цикл — for (int32 ChildIndex = 0; ChildIndex < OwningPanelPinned->Children.Num(); ++ChildIndex)
521   Объявляет — TSharedRef<SGraphNode> AsSgraphNode = StaticCastSharedRef<SGraphNode>(OwningPanelPinned->Children[ChildIndex]);
522   Вызывает AsSgraphNode->ForEachNodeIncludingChildren(SGraphNodeAdapter)
```

<a id="sym-1038347"></a>

## FNodeSnappingManager::ForEachNode::__anon7af27b270502

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 515 · function

```
FNodeSnappingManager::ForEachNode::__anon7af27b270502(const TSharedRef<SGraphNode>& GraphNode)
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — [&Ftor]
516 Вызывает Ftor(GraphNode)
```

<a id="sym-1038348"></a>

## FNodeSnappingManager::GetGraphNodeUnderMouse

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 526 · function

```
FArrangedGraphNode FNodeSnappingManager::GetGraphNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 526–530

```
528 Объявляет — FVector2f Discard;
529 Возвращает FindNodeForMouseInteraction(MyGeometry, MouseEvent, Discard)
```

<a id="sym-1038349"></a>

## FNodeSnappingManager::IsNodeSnappingEnabled

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 532 · function

```
bool FNodeSnappingManager::IsNodeSnappingEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 532–535

```
534 Возвращает false
```

<a id="sym-1038350"></a>

## FNodeSnappingManager::CommitDrag

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 537 · function

```
void FNodeSnappingManager::CommitDrag()
```

Передаёт управление ResetDragManager без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 537–543

```
542 Вызывает ResetDragManager()
```

<a id="sym-1038351"></a>

## FNodeSnappingManager::ResetDragManager

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 545 · function

```
void FNodeSnappingManager::ResetDragManager()
```

AST · строки 545–554

```
547 Вызывает MoveNodeTransaction.Reset()
548 Вызывает PendingSnaps.Reset()
549 Записывает в RootDragNode значение nullptr
550 Вызывает MovingNodes.Reset()
551 Вызывает ModifiedNodes.Reset()
552 Вызывает UncommittedConnections.Reset()
553 Записывает в bIsActivelyDragging значение false
```

<a id="sym-1038352"></a>

## FNodeSnappingManager::GetSchema

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 556 · function

```
const UEdGraphSchema * FNodeSnappingManager::GetSchema() const
```

AST · строки 556–561

```
558 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
559 Вызывает check(OwningPanelPinned)
560 Возвращает OwningPanelPinned->GraphObj->GetSchema()
```

<a id="sym-1038353"></a>

## FNodeSnappingManager::TryToSnapDataflow

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 563 · function

```
bool FNodeSnappingManager::TryToSnapDataflow(FPendingSnap & PendingSnap)
```

AST · строки 563–614

```
565 Объявляет — TSharedPtr<SGraphNode> NodeBeingSnapped = PendingSnap.NodeBeingDragged;
566 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
567 Вызывает check(OwningPanelPinned)
568 Объявляет — UEdGraphPin* PinToMatchForSnap = UE::Private::GetFirstAndOnlyVisibleOutputPin(NodeBeingSnapped->GetNodeObj());
569 Если (PinToMatchForSnap && PinToMatchForSnap->LinkedTo.Num() > 1)
571   Записывает в PinToMatchForSnap значение nullptr
574 Объявляет — TSharedPtr<SGraphNode> DestGraphNode = FindNodeForSnap(NodeBeingSnapped);
575 Если (!PinToMatchForSnap || !DestGraphNode)
577   Возвращает false
580 Объявляет — UEdGraphPin* PinToSnapTo = nullptr;
581 Если (PinToMatchForSnap->LinkedTo.Num() == 1)
583   Записывает в PinToSnapTo значение PinToMatchForSnap->LinkedTo[0]
586 Объявляет — TSharedPtr<SGraphPin> DestPin = DestGraphNode->GetHoveredPin(DestGraphNode->GetCachedGeometry(), OwningPanelPinned->LastPointerEvent);
588 Объявляет — bool bIsDestPinValid = DestPin.IsValid();
589 Если (PinToSnapTo && bIsDestPinValid)
591   Записывает в bIsDestPinValid значение (DestPin->GetPinObj() == PinToSnapTo)
594 Если (!bIsDestPinValid )
596   Возвращает false
598 Объявляет — UEdGraphPin* DestGraphPin = DestPin->GetPinObj();
599 Объявляет — const FPinConnectionResponse Response = GetSchema()->CanCreateConnection( DestGraphPin, PinToMatchForSnap);
601 Если ( Response.Response != ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE && !DestGraphPin->LinkedTo.Contains(PinToMatchForSnap))
604   Возвращает false
607 Объявляет — bool bCreatedConnection = TrySnapTo(DestPin.ToSharedRef()->GetPinObj(), PinToMatchForSnap);
608 Если (bCreatedConnection)
610   Вызывает UncommittedConnections.Add({DestGraphPin, PinToMatchForSnap})
613 Возвращает true
```

<a id="sym-1038354"></a>

## FNodeSnappingManager::TryToSnapControlflow

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 616 · function

```
bool FNodeSnappingManager::TryToSnapControlflow(FPendingSnap & PendingSnap)
```

AST · строки 616–646

```
618 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
619 Вызывает check(OwningPanelPinned)
620 Объявляет — TSharedPtr<SGraphNode> NodeBeingSnapped = PendingSnap.NodeBeingDragged;
621 Вызывает check(NodeBeingSnapped)
622 Объявляет — UEdGraphNode* EdGraphNodeBeingSnapped = NodeBeingSnapped->GetNodeObj();
624 Объявляет — UEdGraphPin* ExecutionPinIn = UE::Private::GetFirstAndOnlyVisibleExecInPin(EdGraphNodeBeingSnapped);
625 Объявляет — UEdGraphPin* ExecutionPinOut = UE::Private::GetFirstAndOnlyVisibleExecOutPin(EdGraphNodeBeingSnapped);
627 Если ( !ExecutionPinOut && !ExecutionPinIn )
629   Возвращает false
632 Объявляет — TSharedPtr<SGraphPin> ExecPinOutToSnapTo = FindBestControlFlowForSnap(NodeBeingSnapped, ExecutionPinIn);
633 Объявляет — TSharedPtr<SGraphPin> ExecPinInToSnapTo = FindBestControlFlowForSnap(NodeBeingSnapped, ExecutionPinOut);
634 Объявляет — TSharedPtr<SGraphPin> PreferredPin = GetPreferredControlFlowSnapTarget(ExecPinOutToSnapTo, ExecPinInToSnapTo);
635 Объявляет — UEdGraphPin* PinOnDraggingNode = PreferredPin == ExecPinOutToSnapTo ? ExecutionPinIn : ExecutionPinOut;
636 Если (!PreferredPin)
638   Возвращает false
644 Вызывает SnapControlFlowPeer(PendingSnap, PreferredPin.ToSharedRef(), PinOnDraggingNode)
645 Возвращает true
```

<a id="sym-1038355"></a>

## FNodeSnappingManager::TrySnapTo

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 648 · function

```
bool FNodeSnappingManager::TrySnapTo(UEdGraphPin * OtherPin,UEdGraphPin * PinOnMovingNode)
```

AST · строки 648–653

```
650 Вызывает check(OtherPin && OtherPin != PinOnMovingNode)
651 Вызывает ModifySafe(OtherPin)
652 Возвращает UE::Private::ConnectAndSnap(PinOnMovingNode, OtherPin)
```

<a id="sym-1038356"></a>

## FNodeSnappingManager::SnapControlFlowPeer

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 655 · function

```
void FNodeSnappingManager::SnapControlFlowPeer(FPendingSnap & SnapState,TSharedRef<SGraphPin> PinToSnapTo,UEdGraphPin * PinOnMovingNode)
```

AST · строки 655–674

```
657 Объявляет — UEdGraphPin* OtherPin = PinToSnapTo->GetPinObj();
658 Вызывает check(OtherPin && OtherPin != PinOnMovingNode)
660 Объявляет — TSharedRef<SGraphNode> NodeBeingDragged = SnapState.NodeBeingDragged.ToSharedRef();
661 Объявляет — TSharedRef<SGraphNode> NodeDroppedOn = PinToSnapTo->OwnerNodePtr.Pin().ToSharedRef();
663 Объявляет — TSharedRef<SGraphNode> StartingNode = (PinToSnapTo->GetDirection() == EEdGraphPinDirection::EGPD_Input) ? NodeBeingDragged : NodeDroppedOn;
667 Объявляет — const bool bCreatedConnection = TrySnapTo(PinOnMovingNode, OtherPin);
668 Если (bCreatedConnection)
670   Вызывает UncommittedConnections.Add({PinOnMovingNode, OtherPin})
673 Записывает в SnapState.PinSnappedTo значение PinToSnapTo
```

<a id="sym-1038357"></a>

## FNodeSnappingManager::ClearAllSnaps

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 676 · function

```
void FNodeSnappingManager::ClearAllSnaps(TSharedRef<SGraphNode> OnNode)
```

AST · строки 676–680

```
678 Вызывает ClearControlFlowSnap(OnNode)
679 Вызывает ClearDataSnap(OnNode)
```

<a id="sym-1038358"></a>

## FNodeSnappingManager::ClearControlFlowSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 682 · function

```
void FNodeSnappingManager::ClearControlFlowSnap(TSharedRef<SGraphNode> OnNode)
```

AST · строки 682–724

```
684 Объявляет — const auto IsAlreadySnapped = [](TSharedRef<SGraphNode> NodeSnappingTo, TSharedRef<SGraphNode> NodeToSnap) { const FChildren* Children = NodeSnappingTo->ControlFlowSequence->GetChildren(); for (int32 I = 0; I < Children->Num(); ++I) { TSharedRef<const SWidget> ChildWidget = Children->GetChildAt(I); if (ChildWidget == NodeToSnap) { return true; } } return false; };
699 Объявляет — TSharedPtr<SGraphNode> NodeParent = OnNode->SnapParent.Pin();
700 Если (NodeParent)
702   Объявляет — TSharedRef<SGraphNode> NodeParentRef = NodeParent.ToSharedRef();
703   Если (NodeParentRef->ControlFlowSequence && IsAlreadySnapped(NodeParentRef, OnNode))
705     Вызывает NodeParentRef->ControlFlowSequence->RemoveSlot(OnNode)
706     Вызывает NodeParentRef->GetOwnerPanel()->Children.Add(OnNode)
707     Записывает в OnNode->SnapParent значение nullptr
711 Если (OnNode->ControlFlowSequence)
714   Объявляет — FChildren* Children = OnNode->ControlFlowSequence->GetChildren();
716   Цикл — for (int32 I = Children->Num() - 1; I >= 1 && Children->Num(); --I)
718     Объявляет — TSharedRef<SGraphNode> ChildRef = StaticCastSharedRef<SGraphNode>(Children->GetChildAt(I));
719     Вызывает OnNode->GetOwnerPanel()->Children.Add(ChildRef)
720     Вызывает OnNode->ControlFlowSequence->RemoveSlot(ChildRef)
721     Записывает в ChildRef->SnapParent значение nullptr
```

<a id="sym-1038359"></a>

## FNodeSnappingManager::ClearControlFlowSnap::__anon7af27b270602

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 685 · function

```
FNodeSnappingManager::ClearControlFlowSnap::__anon7af27b270602(TSharedRef<SGraphNode> NodeSnappingTo, TSharedRef<SGraphNode> NodeToSnap)
```

Лямбда AST · строки 685–697

```
684 Захват лямбды — []
686 Объявляет — const FChildren* Children = NodeSnappingTo->ControlFlowSequence->GetChildren();
688 Цикл — for (int32 I = 0; I < Children->Num(); ++I)
690   Объявляет — TSharedRef<const SWidget> ChildWidget = Children->GetChildAt(I);
691   Если (ChildWidget == NodeToSnap)
693     Возвращает true
696 Возвращает false
```

<a id="sym-1038360"></a>

## FNodeSnappingManager::ClearDataSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 726 · function

```
void FNodeSnappingManager::ClearDataSnap(TSharedRef<SGraphNode> OnNode)
```

AST · строки 726–774

```
729 Объявляет — TSharedRef<SGraphPanel> OwningPanelPinned = OnNode->GetOwnerPanel().ToSharedRef();
730 Объявляет — TSharedPtr<SGraphNode> NodeParent = OnNode->SnapParent.Pin();
731 Если (NodeParent)
733   Перебор — for(TSharedRef<SGraphPin> Pin : NodeParent->InputPins)
735     Объявляет — TSharedPtr<SGraphNode> SnappedNode = Pin->SnappedNode.Pin();
736     Если (SnappedNode == OnNode)
738       Вызывает Pin->ClearSnappedSGraphNode()
741   Перебор — for(TSharedRef<SGraphPin> Pin : NodeParent->OutputPins)
743     Объявляет — TSharedPtr<SGraphNode> SnappedNode = Pin->SnappedNode.Pin();
744     Если (SnappedNode== OnNode)
746       Вызывает Pin->ClearSnappedSGraphNode()
749   Вызывает OwningPanelPinned->Children.Add(OnNode)
750   Записывает в OnNode->SnapParent значение nullptr
754 Перебор — for(TSharedRef<SGraphPin> Pin : OnNode->InputPins)
756   Объявляет — TSharedPtr<SGraphNode> SnappedNode = Pin->SnappedNode.Pin();
757   Если (SnappedNode)
759     Вызывает Pin->ClearSnappedSGraphNode()
760     Вызывает OwningPanelPinned->Children.Add(SnappedNode.ToSharedRef())
761     Записывает в SnappedNode->SnapParent значение nullptr
764 Перебор — for(TSharedRef<SGraphPin> Pin : OnNode->OutputPins)
766   Объявляет — TSharedPtr<SGraphNode> SnappedNode = Pin->SnappedNode.Pin();
767   Если (SnappedNode)
769     Вызывает Pin->ClearSnappedSGraphNode()
770     Вызывает OwningPanelPinned->Children.Add(SnappedNode.ToSharedRef())
771     Записывает в SnappedNode->SnapParent значение nullptr
```

<a id="sym-1038361"></a>

## FNodeSnappingManager::UpdateSnapsFromModel

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 776 · function

```
void FNodeSnappingManager::UpdateSnapsFromModel(TSharedRef<SGraphNode> OnNode)
```

AST · строки 776–865

```
778 Объявляет — TSharedRef<SGraphPanel> OwningPanelPinned = OnNode->GetOwnerPanel().ToSharedRef();
779 Объявляет — const UEdGraphNode* NodeObj = OnNode->GetNodeObj();
781 Перебор — for(UEdGraphPin* Pin : NodeObj->Pins)
784   Объявляет — FSnappedEdGraphPin SnappedPins = Pin->GetSnapDescription();
785   Если (SnappedPins == FSnappedEdGraphPin())
787     Переходит к следующей итерации — continue;
792   Объявляет — TSharedRef<SGraphNode> ParentNode = GetSGraphNode(OwningPanelPinned, SnappedPins.ParentPin->GetOwningNode());
793   Объявляет — TSharedRef<SGraphNode> ChildNode = GetSGraphNode(OwningPanelPinned, SnappedPins.ChildPin->GetOwningNode());
794   Если (ChildNode->SnapParent.Pin() != nullptr)
796     Вызывает ensure(ChildNode->SnapParent == ParentNode)
797     Переходит к следующей итерации — continue;
800   Объявляет — const bool bPinIsParent = (SnappedPins.ParentPin == Pin);
801   Объявляет — const bool bPinIsChild = !bPinIsParent;
803   Если (UEdGraphSchema_K2::IsExecPin(*Pin))
807     Если (MovingNodes.Contains(NodeObj) && !MovingNodes.Contains(Pin->GetSnappedChildNode()) && bPinIsParent)
810       Объявляет — FVector2f NodePosition = Pin->GetSnappedChildNode()->GetPosition();
811       Обновляет NodePosition операцией -= с FVector2f(0.f, OnNode->GetDesiredSizeForMarquee2f().Y)
812       Объявляет — SNodePanel::SNode::FNodeSet NodeFilter;
813       Вызывает OnNode->MoveTo(NodePosition, NodeFilter, false)
815     Иначе
815       Если (MovingNodes.Contains(NodeObj) && bPinIsChild)
822         Объявляет — FVector2f NodePosition = ParentNode->GetPosition2f();
823         Обновляет NodePosition операцией += с FVector2f(0.f, ParentNode->GetDesiredSizeForMarquee2f().Y)
824         Объявляет — SNodePanel::SNode::FNodeSet NodeFilter;
825         Вызывает ChildNode->MoveTo(NodePosition, NodeFilter, false)
828     Объявляет — SNodePanel::SNode::FNodeSlot* CenterSlot = ParentNode->GetSlot(ENodeZone::Center);
829     Если (!ParentNode->ControlFlowSequence.IsValid())
831       Записывает в ParentNode->ControlFlowSequence значение SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ CenterSlot->GetWidget() ]
837       Операция — ParentNode->GetOrAddSlot(ENodeZone::Center) [ ParentNode->ControlFlowSequence.ToSharedRef() ]
843     Операция — ParentNode->ControlFlowSequence->AddSlot() .AutoHeight() [ ChildNode ]
848     Записывает в ChildNode->SnapParent значение ParentNode
850     Вызывает OwningPanelPinned->Children.Remove(ChildNode)
851     Вызывает OwningPanelPinned->VisibleChildren.Remove(ChildNode)
853   Иначе
856     Объявляет — TSharedRef<SGraphPin> PinToSnapTo = ParentNode->FindWidgetForPin(SnappedPins.ParentPin).ToSharedRef();
857     Если (PinToSnapTo->SnapSGraphNode(ChildNode))
859       Записывает в ChildNode->SnapParent значение ParentNode
860       Вызывает OwningPanelPinned->Children.Remove(ChildNode)
861       Вызывает OwningPanelPinned->VisibleChildren.Remove(ChildNode)
```

<a id="sym-1038362"></a>

## FNodeSnappingManager::FindNodeForMouseInteraction

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 867 · function

```
FArrangedGraphNode FNodeSnappingManager::FindNodeForMouseInteraction(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,FVector2f & OutPositionInNode) const
```

AST · строки 867–911

```
869 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
870 Если (!OwningPanelPinned)
872   Возвращает FArrangedGraphNode()
874 Объявляет — FVector2f ArrangedSpacePosition = PointerEvent.GetScreenSpacePosition();
875 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
876 Вызывает OwningPanelPinned->ArrangeChildNodes(MyGeometry, ArrangedChildren)
879 Объявляет — const int32 NumChildren = ArrangedChildren.Num();
880 Цикл — for( int32 ChildIndex=NumChildren-1; ChildIndex >= 0; --ChildIndex )
882   Объявляет — const FArrangedWidget& Candidate = ArrangedChildren[ChildIndex];
883   Объявляет — const bool bCandidateUnderCursor = // Candidate is physically under the cursor Candidate.Geometry.IsUnderLocation( ArrangedSpacePosition );
887   Если (bCandidateUnderCursor)
889     Записывает в OutPositionInNode значение Candidate.Geometry.AbsoluteToLocal(ArrangedSpacePosition)
890     Объявляет — TSharedRef<SGraphNode> NodeWidgetUnderMouse = StaticCastSharedRef<SGraphNode>( Candidate.Widget );
893     Объявляет — const bool bIsSelected = (PointerEvent.IsControlDown() || PointerEvent.IsShiftDown()) && OwningPanelPinned->SelectionManager.SelectedNodes.Contains(NodeWidgetUnderMouse->GetObjectBeingDisplayed());
896     Если (!bIsSelected)
898       Объявляет — TSharedPtr<SGraphNode> InnerNode = NodeWidgetUnderMouse->GetSnappedChildForPosition( Candidate.Geometry, ArrangedSpacePosition, OutPositionInNode);
900       Если (InnerNode)
902         Записывает в NodeWidgetUnderMouse значение InnerNode.ToSharedRef()
906     Возвращает {Candidate.Geometry, NodeWidgetUnderMouse}
910 Возвращает FArrangedGraphNode()
```

<a id="sym-1038363"></a>

## FNodeSnappingManager::FindNodeForSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 913 · function

```
TSharedPtr<SGraphNode> FNodeSnappingManager::FindNodeForSnap(TSharedPtr<SGraphNode> NodeBeingMoved)
```

AST · строки 913–975

```
915 Объявляет — TSharedPtr<SGraphPanel> OwningPanelPinned = OwningPanel.Pin();
916 Если (!OwningPanelPinned)
918   Возвращает nullptr
921 Объявляет — const FGeometry& MyGeometry = OwningPanelPinned->LastPointerGeometry;
922 Объявляет — const FPointerEvent& MouseEvent = OwningPanelPinned->LastPointerEvent;
924 Объявляет — FArrangedChildren ArrangedNodes(EVisibility::Visible);
926 Цикл — for (int32 ChildIndex = 0; ChildIndex < OwningPanelPinned->Children.Num(); ++ChildIndex)
928   Объявляет — const TSharedRef<SNodePanel::SNode>& SomeChild = OwningPanelPinned->Children[ChildIndex];
930   Объявляет — FArrangedWidget ArrangedWidget = MyGeometry.MakeChild( SomeChild, SomeChild->GetPosition2f() - OwningPanelPinned->GetViewOffset(), SomeChild->GetDesiredSize(), OwningPanelPinned->GetZoomAmount() );
936   Вызывает ArrangedNodes.AddWidget( ArrangedWidget )
939 Объявляет — const auto FindChildrenUnderMouse = [](const FArrangedChildren& Children, const FPointerEvent& PointerEvent) -> FArrangedChildren { FVector2f AbsoluteCursorLocation = PointerEvent.GetScreenSpacePosition(); FArrangedChildren WidgetsUnderMouse(EVisibility::Visible); const int32 NumChildren = Children.Num(); for( int32 ChildIndex=NumChildren-1; ChildIndex >= 0; --ChildIndex ) { const FArrangedWidget& Candidate = Children[ChildIndex]; const bool bCandidateUnderCursor = // Candidate is physically under the cursor Candidate.Geometry.IsUnderLocation( AbsoluteCursorLocation ); if (bCandidateUnderCursor) { WidgetsUnderMouse.AddWidget(Candidate); } } return WidgetsUnderMouse; };
959 Объявляет — TSharedPtr<SGraphNode> GraphNode;
960 Объявляет — FArrangedChildren WidgetsUnderMouse = FindChildrenUnderMouse(ArrangedNodes, MouseEvent);
961 Перебор — for(const FArrangedWidget& ArrangedWidget : WidgetsUnderMouse.GetInternalArray() )
963   Объявляет — TSharedPtr<SGraphNode> PotentialGraphNode = StaticCastSharedRef<SGraphNode>(ArrangedWidget.Widget);
964   Объявляет — FVector2f Discard;
965   Объявляет — TSharedPtr<SGraphNode> GraphSubNode = PotentialGraphNode->GetSnappedChildForPosition(ArrangedWidget.Geometry, MouseEvent.GetScreenSpacePosition(), Discard);
966   Записывает в PotentialGraphNode значение GraphSubNode.IsValid() ? GraphSubNode.ToSharedRef() : PotentialGraphNode
967   Если (PotentialGraphNode != NodeBeingMoved)
969     Записывает в GraphNode значение PotentialGraphNode
974 Возвращает GraphNode
```

<a id="sym-1038364"></a>

## FNodeSnappingManager::FindNodeForSnap::__anon7af27b270702

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 940 · function

```
FArrangedChildren FNodeSnappingManager::FindNodeForSnap::__anon7af27b270702(const FArrangedChildren& Children, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 940–957

```
939 Захват лямбды — []
941 Объявляет — FVector2f AbsoluteCursorLocation = PointerEvent.GetScreenSpacePosition();
942 Объявляет — FArrangedChildren WidgetsUnderMouse(EVisibility::Visible);
943 Объявляет — const int32 NumChildren = Children.Num();
944 Цикл — for( int32 ChildIndex=NumChildren-1; ChildIndex >= 0; --ChildIndex )
946   Объявляет — const FArrangedWidget& Candidate = Children[ChildIndex];
947   Объявляет — const bool bCandidateUnderCursor = // Candidate is physically under the cursor Candidate.Geometry.IsUnderLocation( AbsoluteCursorLocation );
951   Если (bCandidateUnderCursor)
953     Вызывает WidgetsUnderMouse.AddWidget(Candidate)
956 Возвращает WidgetsUnderMouse
```

<a id="sym-1038365"></a>

## FNodeSnappingManager::FindBestControlFlowForSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 977 · function

```
TSharedPtr<SGraphPin> FNodeSnappingManager::FindBestControlFlowForSnap(TSharedPtr<SGraphNode> NodeBeingMoved,UEdGraphPin * Pin)
```

AST · строки 977–1010

```
979 Если (!Pin)
981   Возвращает nullptr
984 Объявляет — TSharedPtr<SGraphNode> Node = FindNodeForSnap(NodeBeingMoved);
985 Если (!Node)
987   Возвращает nullptr
994 Объявляет — UEdGraphNode* EdGraphNodeBeingSnappedTo = UE::Private::GetEdGraphNode(Node.ToSharedRef());
995 Объявляет — UEdGraphPin* PinToSnap = UE::Private::FindPinConnectedTo(EdGraphNodeBeingSnappedTo, Pin);
997 Если (!PinToSnap)
1001   Записывает в PinToSnap значение UE::Private::FindFreeCompatiblePin(EdGraphNodeBeingSnappedTo, Pin)
1004 Если (!PinToSnap)
1006   Возвращает nullptr
1009 Возвращает Node->FindWidgetForPin(PinToSnap)
```

<a id="sym-1038366"></a>

## FNodeSnappingManager::GetPreferredControlFlowSnapTarget

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 1012 · function

```
TSharedPtr<SGraphPin> FNodeSnappingManager::GetPreferredControlFlowSnapTarget(TSharedPtr<SGraphPin> A,TSharedPtr<SGraphPin> B) const
```

AST · строки 1012–1025

```
1014 Если (!A)
1016   Возвращает B
1018 Иначе
1018   Если (!B)
1020     Возвращает A
1024 Возвращает nullptr
```

<a id="sym-1038367"></a>

## FNodeSnappingManager::GetSGraphNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 1027 · function

```
TSharedRef<SGraphNode> FNodeSnappingManager::GetSGraphNode(TSharedRef<SGraphPanel> FromPanel,const UEdGraphNode * Node)
```

AST · строки 1027–1032

```
1029 Объявляет — const TSharedRef<SNodePanel::SNode>* Widget = FromPanel->NodeToWidgetLookup.Find(Node);
1030 Вызывает check(Widget != nullptr)
1031 Возвращает StaticCastSharedRef<SGraphNode>(*Widget)
```

<a id="sym-1038368"></a>

## FNodeSnappingManager::TryGetGraphNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 1034 · function

```
TSharedPtr<SGraphNode> FNodeSnappingManager::TryGetGraphNode(const UEdGraphNode * Node)
```

AST · строки 1034–1043

```
1036 Объявляет — TSharedRef<SGraphPanel> OwningPanelPinned = OwningPanel.Pin().ToSharedRef();
1037 Объявляет — const TSharedRef<SNodePanel::SNode>* Widget = OwningPanelPinned->NodeToWidgetLookup.Find(Node);
1038 Если (Widget)
1040   Возвращает StaticCastSharedRef<SGraphNode>(*Widget)
1042 Возвращает TSharedPtr<SGraphNode>()
```

<a id="sym-1038369"></a>

## FNodeSnappingManager::ModifySafe

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.cpp, строка 1045 · function

```
void FNodeSnappingManager::ModifySafe(UEdGraphPin * Pin)
```

AST · строки 1045–1053

```
1047 Объявляет — UEdGraphNode* Node = Pin->GetOwningNode();
1048 Если (!ModifiedNodes.Contains(Node))
1050   Вызывает ModifiedNodes.Add(Node)
1051   Вызывает Node->Modify()
```

<a id="sym-1038370"></a>

## FNodeSnappingManager::FNodeSnappingManager

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 16 · prototype

```
FNodeSnappingManager::FNodeSnappingManager(TWeakPtr<SGraphPanel> InOwningPanel)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038338)

<a id="sym-1038371"></a>

## FNodeSnappingManager::RemoveNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 18 · prototype

```
void FNodeSnappingManager::RemoveNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038339)

<a id="sym-1038372"></a>

## FNodeSnappingManager::IsDragging

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 19 · prototype

```
bool FNodeSnappingManager::IsDragging() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038340)

<a id="sym-1038373"></a>

## FNodeSnappingManager::BeginDragWithSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 20 · prototype

```
bool FNodeSnappingManager::BeginDragWithSnap(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038341)

<a id="sym-1038374"></a>

## FNodeSnappingManager::FinalizeNodeMovements

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 21 · prototype

```
bool FNodeSnappingManager::FinalizeNodeMovements()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038343)

<a id="sym-1038375"></a>

## FNodeSnappingManager::UpdateDrag

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 22 · prototype

```
void FNodeSnappingManager::UpdateDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038344)

<a id="sym-1038376"></a>

## FNodeSnappingManager::HandleGraphChanged

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 23 · prototype

```
void FNodeSnappingManager::HandleGraphChanged()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038345)

<a id="sym-1038377"></a>

## FNodeSnappingManager::ForEachNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 24 · prototype

```
void FNodeSnappingManager::ForEachNode(TFunctionRef<void (const TSharedRef<SNodePanel::SNode> &)> Ftor) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038346)

<a id="sym-1038378"></a>

## FNodeSnappingManager::GetGraphNodeUnderMouse

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 25 · prototype

```
FArrangedGraphNode FNodeSnappingManager::GetGraphNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038348)

<a id="sym-1038379"></a>

## FNodeSnappingManager::IsNodeSnappingEnabled

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 27 · prototype

```
bool FNodeSnappingManager::IsNodeSnappingEnabled()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038349)

<a id="sym-1038380"></a>

## FNodeSnappingManager::FPendingSnap::operator ==

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 34 · prototype

```
bool FNodeSnappingManager::FPendingSnap::operator ==(const FPendingSnap & RHS) const
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1038381"></a>

## FNodeSnappingManager::CommitDrag

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 37 · prototype

```
void FNodeSnappingManager::CommitDrag()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038350)

<a id="sym-1038382"></a>

## FNodeSnappingManager::ResetDragManager

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 38 · prototype

```
void FNodeSnappingManager::ResetDragManager()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038351)

<a id="sym-1038383"></a>

## FNodeSnappingManager::GetSchema

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 39 · prototype

```
const UEdGraphSchema * FNodeSnappingManager::GetSchema() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038352)

<a id="sym-1038384"></a>

## FNodeSnappingManager::TryToSnapDataflow

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 40 · prototype

```
bool FNodeSnappingManager::TryToSnapDataflow(FPendingSnap & PendingSnap)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038353)

<a id="sym-1038385"></a>

## FNodeSnappingManager::TryToSnapControlflow

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 41 · prototype

```
bool FNodeSnappingManager::TryToSnapControlflow(FPendingSnap & PendingSnap)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038354)

<a id="sym-1038386"></a>

## FNodeSnappingManager::TrySnapTo

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 42 · prototype

```
bool FNodeSnappingManager::TrySnapTo(UEdGraphPin * OtherPin,UEdGraphPin * PinOnMovingNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038355)

<a id="sym-1038387"></a>

## FNodeSnappingManager::SnapControlFlowPeer

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 43 · prototype

```
void FNodeSnappingManager::SnapControlFlowPeer(FPendingSnap & SnapState,TSharedRef<SGraphPin> PinToSnapTo,UEdGraphPin * PinOnMovingNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038356)

<a id="sym-1038388"></a>

## FNodeSnappingManager::ClearAllSnaps

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 45 · prototype

```
void FNodeSnappingManager::ClearAllSnaps(TSharedRef<SGraphNode> OnNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038357)

<a id="sym-1038389"></a>

## FNodeSnappingManager::ClearControlFlowSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 46 · prototype

```
void FNodeSnappingManager::ClearControlFlowSnap(TSharedRef<SGraphNode> OnNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038358)

<a id="sym-1038390"></a>

## FNodeSnappingManager::ClearDataSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 47 · prototype

```
void FNodeSnappingManager::ClearDataSnap(TSharedRef<SGraphNode> OnNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038360)

<a id="sym-1038391"></a>

## FNodeSnappingManager::UpdateSnapsFromModel

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 48 · prototype

```
void FNodeSnappingManager::UpdateSnapsFromModel(TSharedRef<SGraphNode> OnNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038361)

<a id="sym-1038392"></a>

## FNodeSnappingManager::GetControlFlowInputNodes

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 49 · prototype

```
TArray<TSharedRef<SGraphNode>> FNodeSnappingManager::GetControlFlowInputNodes(TSharedRef<SGraphNode> ForNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1038393"></a>

## FNodeSnappingManager::GetControlFlowOutputNodes

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 50 · prototype

```
TArray<TSharedRef<SGraphNode>> FNodeSnappingManager::GetControlFlowOutputNodes(TSharedRef<SGraphNode> ForNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1038394"></a>

## FNodeSnappingManager::FindNodeForMouseInteraction

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 52 · prototype

```
FArrangedGraphNode FNodeSnappingManager::FindNodeForMouseInteraction(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,FVector2f & OutPositionInNode) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038362)

<a id="sym-1038395"></a>

## FNodeSnappingManager::FindNodeForSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 53 · prototype

```
TSharedPtr<SGraphNode> FNodeSnappingManager::FindNodeForSnap(TSharedPtr<SGraphNode> NodeBeingMoved)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038363)

<a id="sym-1038396"></a>

## FNodeSnappingManager::FindBestControlFlowForSnap

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 54 · prototype

```
TSharedPtr<SGraphPin> FNodeSnappingManager::FindBestControlFlowForSnap(TSharedPtr<SGraphNode> NodeBeingMoved,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038365)

<a id="sym-1038397"></a>

## FNodeSnappingManager::GetPreferredControlFlowSnapTarget

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 55 · prototype

```
TSharedPtr<SGraphPin> FNodeSnappingManager::GetPreferredControlFlowSnapTarget(TSharedPtr<SGraphPin> A,TSharedPtr<SGraphPin> B) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038366)

<a id="sym-1038398"></a>

## FNodeSnappingManager::GetSGraphNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 56 · prototype

```
TSharedRef<SGraphNode> FNodeSnappingManager::GetSGraphNode(TSharedRef<SGraphPanel> FromPanel,const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038367)

<a id="sym-1038399"></a>

## FNodeSnappingManager::TryGetGraphNode

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 57 · prototype

```
TSharedPtr<SGraphNode> FNodeSnappingManager::TryGetGraphNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038368)

<a id="sym-1038400"></a>

## FNodeSnappingManager::ModifySafe

Source/Editor/GraphEditor/Private/GraphEditorSnapping/NodeSnappingManager.h, строка 58 · prototype

```
void FNodeSnappingManager::ModifySafe(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038369)

<a id="sym-1038401"></a>

## FKismetNodeInfoContext::FKismetNodeInfoContext

Source/Editor/GraphEditor/Private/KismetNodes/KismetNodeInfoContext.cpp, строка 28 · function

```
FKismetNodeInfoContext::FKismetNodeInfoContext(UEdGraph * SourceGraph)
```

AST · строки 28–124

```
29 Инициализирует — : ActiveObjectBeingDebugged(NULL)
32 Записывает в SourceBlueprint значение FBlueprintEditorUtils::FindBlueprintForGraph(SourceGraph)
34 Если (SourceBlueprint != NULL)
36   Записывает в ActiveObjectBeingDebugged значение SourceBlueprint->GetObjectBeingDebugged()
39   Если (ActiveObjectBeingDebugged != NULL)
41     Объявляет — UBlueprintGeneratedClass* Class = CastChecked<UBlueprintGeneratedClass>((UObject*)(ActiveObjectBeingDebugged->GetClass()));
42     Объявляет — FBlueprintDebugData const& ClassDebugData = Class->GetDebugData();
44     Объявляет — TSet<UObject*> LatentContextObjects;
46     Объявляет — TArray<UK2Node_CallFunction*> FunctionNodes;
47     Вызывает SourceGraph->GetNodesOfClass<UK2Node_CallFunction>(FunctionNodes)
49     Перебор — for (UK2Node_CallFunction const* FunctionNode : FunctionNodes)
51       Объявляет — UFunction* Function = FunctionNode->GetTargetFunction();
52       Если ((Function == NULL) || !Function->HasMetaData(FBlueprintMetadata::MD_Latent))
54         Переходит к следующей итерации — continue;
57       Объявляет — UObject* NodeWorldContext = ActiveObjectBeingDebugged;
59       Если (Function->HasMetaData(FBlueprintMetadata::MD_WorldContext))
61         Объявляет — const FString& WorldContextPinName = Function->GetMetaData(FBlueprintMetadata::MD_WorldContext);
62         Если (UEdGraphPin* ContextPin = FunctionNode->FindPin(WorldContextPinName))
64           Если (FObjectPropertyBase* ContextProperty = CastField<FObjectPropertyBase>(ClassDebugData.FindClassPropertyForPin(ContextPin)))
66             Объявляет — UObject* PropertyValue = ContextProperty->GetObjectPropertyValue_InContainer(ActiveObjectBeingDebugged);
67             Если (PropertyValue != NULL)
69               Записывает в NodeWorldContext значение PropertyValue
75       Вызывает LatentContextObjects.Add(NodeWorldContext)
78     Перебор — for (UObject* ContextObject : LatentContextObjects)
80       Если (UWorld* World = GEngine->GetWorldFromContextObject(ContextObject, EGetWorldErrorMode::ReturnNull))
82         Объявляет — FLatentActionManager& Manager = World->GetLatentActionManager();
84         Объявляет — TSet<int32> UUIDSet;
85         Вызывает Manager.GetActiveUUIDs(ActiveObjectBeingDebugged, /*out*/ UUIDSet)
87         Цикл — for (TSet<int32>::TConstIterator IterUUID(UUIDSet); IterUUID; ++IterUUID)
89           Объявляет — const int32 UUID = *IterUUID;
91           Если (UEdGraphNode* ParentNode = ClassDebugData.FindNodeFromUUID(UUID))
93             Объявляет — TArray<FObjectUUIDPair>& Pairs = NodesWithActiveLatentActions.FindOrAdd(ParentNode);
94             Операция — new (Pairs) FObjectUUIDPair(ContextObject, UUID)
102   Вызывает FKismetDebugUtilities::ForeachPinWatch( SourceBlueprint, [&WatchedPinSet = WatchedPinSet, &WatchedNodeSet = WatchedNodeSet] (UEdGraphPin* WatchedPin) { if (!ensure(WatchedPin)) { return; // ~continue } UEdGraphNode* OwningNode = WatchedPin->GetOuter(); if (!ensure(OwningNode != NULL)) // shouldn't happen, but just in case a dead pin was added to the WatchedPins array { return; // ~continue } check(OwningNode == WatchedPin->GetOwningNode()); WatchedPinSet.Add(WatchedPin); WatchedNodeSet.Add(OwningNode); } )
```

<a id="sym-1038402"></a>

## FKismetNodeInfoContext::FKismetNodeInfoContext::__anonf6652bd70102

Source/Editor/GraphEditor/Private/KismetNodes/KismetNodeInfoContext.cpp, строка 106 · function

```
FKismetNodeInfoContext::FKismetNodeInfoContext::__anonf6652bd70102(UEdGraphPin* WatchedPin)
```

Лямбда AST · строки 106–121

```
104 Захват лямбды — [&WatchedPinSet = WatchedPinSet, &WatchedNodeSet = WatchedNodeSet]
107 Если (!ensure(WatchedPin))
109   Завершает вызов без значения
112 Объявляет — UEdGraphNode* OwningNode = WatchedPin->GetOuter();
113 Если (!ensure(OwningNode != NULL))
115   Завершает вызов без значения
117 Вызывает check(OwningNode == WatchedPin->GetOwningNode())
119 Вызывает WatchedPinSet.Add(WatchedPin)
120 Вызывает WatchedNodeSet.Add(OwningNode)
```

<a id="sym-1038403"></a>

## SGraphNodeCallParameterCollectionFunction::CreatePinWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeCallParameterCollectionFunction.cpp, строка 25 · function

```
TSharedPtr<SGraphPin> SGraphNodeCallParameterCollectionFunction::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 25–69

```
27 Объявляет — UK2Node_CallMaterialParameterCollectionFunction* CallFunctionNode = Cast<UK2Node_CallMaterialParameterCollectionFunction>(GraphNode);
30 Если (CallFunctionNode && Pin->PinName == TEXT("ParameterName") && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Name)
34   Объявляет — TArray<FName> NameList;
36   Объявляет — UEdGraphPin* CollectionPin = GraphNode->FindPin(TEXT("Collection"));
38   Если (CollectionPin)
40     Объявляет — UMaterialParameterCollection* Collection = Cast<UMaterialParameterCollection>(CollectionPin->DefaultObject);
42     Если (Collection)
45       Объявляет — const bool bVectorParameters = CallFunctionNode->FunctionReference.GetMemberName().ToString().Contains(TEXT("Vector"));
46       Вызывает Collection->GetParameterNames(NameList, bVectorParameters)
49     Вызывает NameList.Sort([](const FName& A, const FName& B) { return A.LexicalLess(B); })
55   Объявляет — TArray<TSharedPtr<FName>> NamePtrList;
57   Перебор — for (FName NameItem : NameList)
59     Вызывает NamePtrList.Add(MakeShareable( new FName(NameItem)))
62   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SGraphPinNameList, Pin, NamePtrList);
63   Возвращает NewPin
65 Иначе
67   Возвращает FNodeFactory::CreatePinWidget(Pin)
```

<a id="sym-1038404"></a>

## SGraphNodeCallParameterCollectionFunction::CreatePinWidget::__anon0521ef4d0102

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeCallParameterCollectionFunction.cpp, строка 50 · function

```
SGraphNodeCallParameterCollectionFunction::CreatePinWidget::__anon0521ef4d0102(const FName& A, const FName& B)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает A.LexicalLess(B)
```

<a id="sym-1038405"></a>

## SGraphNodeCallParameterCollectionFunction::CreatePinWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeCallParameterCollectionFunction.h, строка 16 · prototype

```
TSharedPtr<SGraphPin> SGraphNodeCallParameterCollectionFunction::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038403)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038406"></a>

## SGraphNodeFormatText::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.cpp, строка 30 · function

```
void SGraphNodeFormatText::Construct(const FArguments & InArgs,UK2Node_FormatText * InNode)
```

AST · строки 30–37

```
32 Записывает в this->GraphNode значение InNode
34 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
36 Вызывает this->UpdateGraphNode()
```

<a id="sym-1038407"></a>

## SGraphNodeFormatText::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.cpp, строка 39 · function

```
void SGraphNodeFormatText::CreatePinWidgets()
```

AST · строки 39–53

```
42 Цикл — for (auto PinIt = GraphNode->Pins.CreateConstIterator(); PinIt; ++PinIt)
44   Объявляет — UEdGraphPin* CurrentPin = *PinIt;
45   Если ((!CurrentPin->bHidden))
47     Объявляет — TSharedPtr<SGraphPin> NewPin = FNodeFactory::CreatePinWidget(CurrentPin);
48     Вызывает check(NewPin.IsValid())
50     Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1038408"></a>

## SGraphNodeFormatText::CreateInputSideAddButton

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.cpp, строка 55 · function

```
void SGraphNodeFormatText::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 55–72

```
57 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("FormatTextNode", "FormatTextNodeAddPinButton", "Add pin"), NSLOCTEXT("FormatTextNode", "FormatTextNodeAddPinButton_Tooltip", "Adds an argument to the node"), false);
62 Объявляет — FMargin AddPinPadding = Settings->GetInputPinPadding();
63 Обновляет AddPinPadding.Top операцией += с 6.0f
65 Операция — InputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-1038409"></a>

## SGraphNodeFormatText::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.cpp, строка 74 · function

```
EVisibility SGraphNodeFormatText::IsAddPinButtonVisible() const
```

AST · строки 74–87

```
76 Объявляет — EVisibility VisibilityState = EVisibility::Collapsed;
77 Если (NULL != Cast<UK2Node_FormatText>(GraphNode))
79   Записывает в VisibilityState значение SGraphNode::IsAddPinButtonVisible()
80   Если (VisibilityState == EVisibility::Visible)
82     Объявляет — UK2Node_FormatText* FormatNode = CastChecked<UK2Node_FormatText>(GraphNode);
83     Записывает в VisibilityState значение FormatNode->CanEditArguments()? EVisibility::Visible : EVisibility::Collapsed
86 Возвращает VisibilityState
```

<a id="sym-1038410"></a>

## SGraphNodeFormatText::OnAddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.cpp, строка 89 · function

```
FReply SGraphNodeFormatText::OnAddPin()
```

AST · строки 89–96

```
91 Если (UK2Node_FormatText* FormatText = Cast<UK2Node_FormatText>(GraphNode))
93   Вызывает FormatText->AddArgumentPin()
95 Возвращает FReply::Handled()
```

<a id="sym-1038411"></a>

## SGraphNodeFormatText::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.h, строка 17 · function

```
SGraphNodeFormatText::SLATE_BEGIN_ARGS(SGraphNodeFormatText)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1038412"></a>

## SGraphNodeFormatText::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.h, строка 18 · prototype

```
SGraphNodeFormatText::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038413"></a>

## SGraphNodeFormatText::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.h, строка 23 · prototype

```
void SGraphNodeFormatText::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038407)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038414"></a>

## SGraphNodeFormatText::CreateInputSideAddButton

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.h, строка 26 · prototype

```
void SGraphNodeFormatText::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038408)

<a id="sym-1038415"></a>

## SGraphNodeFormatText::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.h, строка 27 · prototype

```
EVisibility SGraphNodeFormatText::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038409)

<a id="sym-1038416"></a>

## SGraphNodeFormatText::OnAddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeFormatText.h, строка 28 · prototype

```
FReply SGraphNodeFormatText::OnAddPin()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038410)

<a id="sym-1038417"></a>

## SGraphNodeK2Base::UpdateStandardNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 79 · function

```
void SGraphNodeK2Base::UpdateStandardNode()
```

AST · строки 79–84

```
81 Вызывает SGraphNode::UpdateGraphNode()
83 Вызывает SetToolTip(nullptr)
```

<a id="sym-1038418"></a>

## SGraphNodeK2Base::UpdateCompactNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 86 · function

```
void SGraphNodeK2Base::UpdateCompactNode()
```

AST · строки 86–309

```
88 Вызывает InputPins.Empty()
89 Вызывает OutputPins.Empty()
92 Вызывает SetupErrorReporting()
95 Вызывает RightNodeBox.Reset()
96 Вызывает LeftNodeBox.Reset()
98 Объявляет — TSharedPtr< SToolTip > NodeToolTip = SNew( SToolTip );
99 Если (!GraphNode->GetTooltipText().IsEmpty())
101   Записывает в NodeToolTip значение IDocumentation::Get()->CreateToolTip( TAttribute< FText >( this, &SGraphNode::GetNodeTooltip ), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName() )
105 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
106 Вызывает PopulateMetaTag(&TagMeta)
108 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode) .Text(this, &SGraphNodeK2Base::GetNodeCompactTitle);
111 Объявляет — TSharedRef<SOverlay> NodeOverlay = SNew(SOverlay);
114 Объявляет — TSharedPtr<SWidget> OverlayWidget = GraphNode->CreateNodeImage();
115 Если (OverlayWidget.IsValid())
117   Операция — NodeOverlay->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( 70.f ) .HeightOverride( 70.f ) [ OverlayWidget.ToSharedRef() ] ]
130 Операция — NodeOverlay->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(45.f, 0.f, 45.f, 0.f) [ // MIDDLE SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(STextBlock) .TextStyle( GetStyleSet(), "Graph.CompactNode.Title" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .WrapTextAt(128.0f) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ]
155 Объявляет — float PinPaddingTop = 0.f;
157 Объявляет — static float MinNodePadding = 55.f;
159 Объявляет — float PinPaddingRight = MinNodePadding;
161 Объявляет — EVerticalAlignment PinVerticalAlignment = VAlign_Center;
165 Если (UK2Node* K2Node = Cast<UK2Node>(GraphNode))
167   Объявляет — const bool bIsPure = K2Node->IsNodePure();
168   Если (!bIsPure)
170     Обновляет PinPaddingTop операцией += с 8.0f
171     Записывает в PinVerticalAlignment значение VAlign_Top
174   Если (K2Node->ShouldDrawCompact() && bIsPure)
178     Объявляет — static float MaxNodePadding = 180.0f;
179     Объявляет — static float PaddingIncrementSize = 20.0f;
181     Объявляет — int32 HeadTitleLength = NodeTitle.Get() ? NodeTitle.Get()->GetHeadTitle().ToString().Len() : 0;
183     Записывает в PinPaddingRight значение FMath::Clamp(MinNodePadding + ((float)HeadTitleLength * PaddingIncrementSize), MinNodePadding, MaxNodePadding)
187 Операция — NodeOverlay->AddSlot() .HAlign(HAlign_Left) .VAlign(PinVerticalAlignment) .Padding(/* left */ 0.f, PinPaddingTop, PinPaddingRight, /* bottom */ 0.f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ]
196 Операция — NodeOverlay->AddSlot() .HAlign(HAlign_Right) .VAlign(PinVerticalAlignment) .Padding(55.f, PinPaddingTop, 0.f, 0.f) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ]
214 Объявляет — TSharedRef<SVerticalBox> InnerVerticalBox = SNew(SVerticalBox) +SVerticalBox::Slot() [ // NODE CONTENT AREA SNew( SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( GetStyleSet().GetBrush("Graph.VarNode.Body") ) ] + SOverlay::Slot() [ SNew(SImage) .Image( GetStyleSet().GetBrush("Graph.VarNode.Gloss") ) ] +SOverlay::Slot() .Padding( FMargin(0,3) ) [ NodeOverlay ] ];
237 Объявляет — TSharedPtr<SWidget> EnabledStateWidget = GetEnabledStateWidget();
238 Если (EnabledStateWidget.IsValid())
240   Операция — InnerVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(2, 0)) [ EnabledStateWidget.ToSharedRef() ]
250 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding( FMargin(5.0f, 1.0f) ) [ ErrorReporting->AsWidget() ]
257 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ InnerVerticalBox ]
264 Вызывает CreatePinWidgets()
267 Перебор — for (auto InputPin: this->InputPins)
269   Если (InputPin->GetPinObj()->ParentPin == nullptr)
271     Вызывает InputPin->SetShowLabel(false)
275 Перебор — for (auto OutputPin : this->OutputPins)
277   Если (OutputPin->GetPinObj()->ParentPin == nullptr)
279     Вызывает OutputPin->SetShowLabel(false)
284 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
285 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
287 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNodeK2Base::IsHovered )
298 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
307 Вызывает CreateInputSideAddButton(LeftNodeBox)
308 Вызывает CreateOutputSideAddButton(RightNodeBox)
```

<a id="sym-1038419"></a>

## SGraphNodeK2Base::GetComplexTooltip

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 311 · function

```
TSharedPtr<SToolTip> SGraphNodeK2Base::GetComplexTooltip()
```

AST · строки 311–402

```
313 Объявляет — TSharedPtr<SToolTip> NodeToolTip;
314 Объявляет — TSharedRef<SToolTip> DefaultToolTip = IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &SGraphNode::GetNodeTooltip), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName());
316 Операция — struct LocalUtils { static EVisibility IsToolTipVisible(TWeakPtr<SGraphNodeK2Base> const NodeWidget) { TSharedPtr<SGraphNodeK2Base> NodeWidgetPinned = NodeWidget.Pin(); return NodeWidgetPinned && NodeWidgetPinned->GetNodeTooltip().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; } static EVisibility IsToolTipHeadingVisible(TWeakPtr<SGraphNodeK2Base> const NodeWidget) { TSharedPtr<SGraphNodeK2Base> NodeWidgetPinned = NodeWidget.Pin(); return NodeWidgetPinned && NodeWidgetPinned->GetToolTipHeading().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; } static bool IsInteractive() { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); return ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() ); } }
336 Объявляет — TWeakPtr<SGraphNodeK2Base> ThisWeak = SharedThis(this);
338 Объявляет — TSharedPtr< SVerticalBox > VerticalBoxWidget;
339 Операция — SAssignNew(NodeToolTip, SToolTip) .Visibility_Static(&LocalUtils::IsToolTipVisible, ThisWeak) .IsInteractive_Static(&LocalUtils::IsInteractive) // Emulate text-only tool-tip styling that SToolTip uses when no custom content is supplied. We want node tool-tips to // be styled just like text-only tool-tips .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) .TextMargin(FMargin(11.0f)) [ SAssignNew(VerticalBoxWidget, SVerticalBox) // heading container +SVerticalBox::Slot() [ SNew(SVerticalBox) .Visibility_Static(&LocalUtils::IsToolTipHeadingVisible, ThisWeak) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle( GetStyleSet(), "Documentation.SDocumentationTooltipSubdued") .Text(this, &SGraphNodeK2Base::GetToolTipHeading) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f, 0.f, 5.f) [ SNew(SBorder) // use the border's padding to actually create the horizontal line .Padding(1.f) .BorderImage(GetStyleSet().GetBrush(TEXT("Menu.Separator"))) ] ] // tooltip body +SVerticalBox::Slot() .AutoHeight() [ DefaultToolTip->GetContentWidget() ] ]
380 Если (FInternationalization::Get().GetCurrentCulture()->GetTwoLetterISOLanguageName() != TEXT("en"))
382   Операция — struct Local { static EVisibility GetNativeNodeNameVisibility() { return FSlateApplication::Get().GetModifierKeys().IsAltDown()? EVisibility::Collapsed : EVisibility::Visible; } }
390   Операция — VerticalBoxWidget->AddSlot() .AutoHeight() .HAlign( HAlign_Right ) [ SNew( STextBlock ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Text( LOCTEXT( "NativeNodeName", "hold (Alt) for native node name" ) ) .TextStyle( &GetStyleSet().GetWidgetStyle<FTextBlockStyle>(TEXT("Documentation.SDocumentationTooltip")) ) .Visibility_Static(&Local::GetNativeNodeNameVisibility) ]
401 Возвращает NodeToolTip
```

<a id="sym-1038420"></a>

## SGraphNodeK2Base::GetComplexTooltip::LocalUtils::IsToolTipVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 318 · function

```
EVisibility SGraphNodeK2Base::GetComplexTooltip::LocalUtils::IsToolTipVisible(TWeakPtr<SGraphNodeK2Base> const NodeWidget)
```

AST · строки 318–322

```
320 Объявляет — TSharedPtr<SGraphNodeK2Base> NodeWidgetPinned = NodeWidget.Pin();
321 Возвращает NodeWidgetPinned && NodeWidgetPinned->GetNodeTooltip().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1038421"></a>

## SGraphNodeK2Base::GetComplexTooltip::LocalUtils::IsToolTipHeadingVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 324 · function

```
EVisibility SGraphNodeK2Base::GetComplexTooltip::LocalUtils::IsToolTipHeadingVisible(TWeakPtr<SGraphNodeK2Base> const NodeWidget)
```

AST · строки 324–328

```
326 Объявляет — TSharedPtr<SGraphNodeK2Base> NodeWidgetPinned = NodeWidget.Pin();
327 Возвращает NodeWidgetPinned && NodeWidgetPinned->GetToolTipHeading().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1038422"></a>

## SGraphNodeK2Base::GetComplexTooltip::LocalUtils::IsInteractive

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 330 · function

```
bool SGraphNodeK2Base::GetComplexTooltip::LocalUtils::IsInteractive()
```

AST · строки 330–334

```
332 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
333 Возвращает ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() )
```

<a id="sym-1038423"></a>

## SGraphNodeK2Base::GetComplexTooltip::Local::GetNativeNodeNameVisibility

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 384 · function

```
EVisibility SGraphNodeK2Base::GetComplexTooltip::Local::GetNativeNodeNameVisibility()
```

AST · строки 384–387

```
386 Возвращает FSlateApplication::Get().GetModifierKeys().IsAltDown()? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1038424"></a>

## SGraphNodeK2Base::GetToolTipHeading

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 404 · function

```
FText SGraphNodeK2Base::GetToolTipHeading() const
```

AST · строки 404–411

```
406 Если (UK2Node const* K2Node = CastChecked<UK2Node>(GraphNode))
408   Возвращает K2Node->GetToolTipHeading()
410 Возвращает FText::GetEmpty()
```

<a id="sym-1038425"></a>

## SGraphNodeK2Base::GetStyleSet

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 413 · function

```
const ISlateStyle & SGraphNodeK2Base::GetStyleSet() const
```

Границы Ctags · строки 413–416

```
415 Возвращает Style ? *Style : FAppStyle::Get()
```

<a id="sym-1038426"></a>

## SGraphNodeK2Base::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 418 · function

```
void SGraphNodeK2Base::Construct(const FArguments & InArgs)
```

Выполняет присваивание Style из InArgs._Style. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–421

```
420 Записывает в Style значение InArgs._Style
```

<a id="sym-1038427"></a>

## SGraphNodeK2Base::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 426 · function

```
void SGraphNodeK2Base::UpdateGraphNode()
```

AST · строки 426–439

```
428 Объявляет — UK2Node* K2Node = CastChecked<UK2Node>(GraphNode);
429 Объявляет — const bool bCompactMode = K2Node->ShouldDrawCompact();
431 Если (bCompactMode)
433   Вызывает UpdateCompactNode()
435 Иначе
437   Вызывает UpdateStandardNode()
```

<a id="sym-1038428"></a>

## SGraphNodeK2Base::GetNodeCompactTitle

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 441 · function

```
FText SGraphNodeK2Base::GetNodeCompactTitle() const
```

AST · строки 441–445

```
443 Объявляет — UK2Node* K2Node = CastChecked<UK2Node>(GraphNode);
444 Возвращает K2Node->GetCompactNodeTitle()
```

<a id="sym-1038429"></a>

## SGraphNodeK2Base::GetOverlayBrushes

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 448 · function

```
void SGraphNodeK2Base::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 448–549

```
450 Объявляет — UBlueprint* OwnerBlueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode);
453 Объявляет — FBlueprintBreakpoint* Breakpoint = OwnerBlueprint ? FKismetDebugUtilities::FindBreakpointForNode(GraphNode, OwnerBlueprint) : nullptr;
454 Если (Breakpoint != NULL)
456   Объявляет — FOverlayBrushInfo BreakpointOverlayInfo;
458   Если (Breakpoint->IsEnabledByUser())
460     Записывает в BreakpointOverlayInfo.Brush значение GetStyleSet().GetBrush(FKismetDebugUtilities::IsBreakpointValid(*Breakpoint) ? TEXT("Kismet.DebuggerOverlay.Breakpoint.EnabledAndValid") : TEXT("Kismet.DebuggerOverlay.Breakpoint.EnabledAndInvalid"))
462   Иначе
464     Записывает в BreakpointOverlayInfo.Brush значение GetStyleSet().GetBrush(TEXT("Kismet.DebuggerOverlay.Breakpoint.Disabled"))
467   Если (BreakpointOverlayInfo.Brush != NULL)
469     Обновляет BreakpointOverlayInfo.OverlayOffset операцией -= с BreakpointOverlayInfo.Brush->ImageSize/2.f
472   Вызывает Brushes.Add(BreakpointOverlayInfo)
476 Если (FKismetDebugUtilities::GetCurrentInstruction() == GraphNode)
478   Объявляет — FOverlayBrushInfo IPOverlayInfo;
481   Объявляет — const bool bIsOnHitBreakpoint = FKismetDebugUtilities::GetMostRecentBreakpointHit() == GraphNode;
483   Записывает в IPOverlayInfo.Brush значение GetStyleSet().GetBrush( bIsOnHitBreakpoint ? TEXT("Kismet.DebuggerOverlay.InstructionPointerBreakpoint") : TEXT("Kismet.DebuggerOverlay.InstructionPointer") )
485   Если (IPOverlayInfo.Brush != NULL)
487     Объявляет — float Overlap = 10.f;
488     Записывает в IPOverlayInfo.OverlayOffset.X значение (WidgetSize.X/2.f) - (IPOverlayInfo.Brush->ImageSize.X/2.f)
489     Записывает в IPOverlayInfo.OverlayOffset.Y значение (Overlap - IPOverlayInfo.Brush->ImageSize.Y)
492   Записывает в IPOverlayInfo.AnimationEnvelope значение FVector2f(0.f, 10.f)
494   Вызывает Brushes.Add(IPOverlayInfo)
498 Если (const UK2Node_Timeline* Timeline = Cast<const UK2Node_Timeline>(GraphNode))
500   Объявляет — float Offset = 0.0f;
501   Если (Timeline && Timeline->bAutoPlay)
503     Объявляет — FOverlayBrushInfo IPOverlayInfo;
504     Записывает в IPOverlayInfo.Brush значение GetStyleSet().GetBrush( TEXT("Graph.Node.Autoplay") )
506     Если (IPOverlayInfo.Brush != NULL)
508       Объявляет — const float Padding = 2.5f;
509       Записывает в IPOverlayInfo.OverlayOffset.X значение WidgetSize.X - IPOverlayInfo.Brush->ImageSize.X - Padding
510       Записывает в IPOverlayInfo.OverlayOffset.Y значение Padding
511       Записывает в Offset значение IPOverlayInfo.Brush->ImageSize.X
513     Вызывает Brushes.Add(IPOverlayInfo)
515   Если (Timeline && Timeline->bLoop)
517     Объявляет — FOverlayBrushInfo IPOverlayInfo;
518     Записывает в IPOverlayInfo.Brush значение GetStyleSet().GetBrush( TEXT("Graph.Node.Loop") )
520     Если (IPOverlayInfo.Brush != NULL)
522       Объявляет — const float Padding = 2.5f;
523       Записывает в IPOverlayInfo.OverlayOffset.X значение WidgetSize.X - IPOverlayInfo.Brush->ImageSize.X - Padding - Offset
524       Записывает в IPOverlayInfo.OverlayOffset.Y значение Padding
526     Вызывает Brushes.Add(IPOverlayInfo)
531 Если (const UK2Node* K2Node = Cast<const UK2Node>(GraphNode))
533   Объявляет — FName ClientIcon = K2Node->GetCornerIcon();
534   Если ( ClientIcon != NAME_None )
536     Объявляет — FOverlayBrushInfo IPOverlayInfo;
538     Записывает в IPOverlayInfo.Brush значение GetStyleSet().GetBrush( ClientIcon )
540     Если (IPOverlayInfo.Brush != NULL)
542       Записывает в IPOverlayInfo.OverlayOffset.X значение (WidgetSize.X - (IPOverlayInfo.Brush->ImageSize.X/2.f))-3.f
543       Записывает в IPOverlayInfo.OverlayOffset.Y значение (IPOverlayInfo.Brush->ImageSize.Y/-2.f)+2.f
546     Вызывает Brushes.Add(IPOverlayInfo)
```

<a id="sym-1038430"></a>

## SGraphNodeK2Base::GetNodeInfoPopups

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 551 · function

```
void SGraphNodeK2Base::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 551–696

```
553 Объявляет — FKismetNodeInfoContext* K2Context = (FKismetNodeInfoContext*)Context;
556 Если (UObject* ActiveObject = K2Context->ActiveObjectBeingDebugged)
558   Объявляет — TArray<FKismetNodeInfoContext::FObjectUUIDPair>* Pairs = K2Context->NodesWithActiveLatentActions.Find(GraphNode);
559   Если (Pairs != NULL)
561     Цикл — for (int32 Index = 0; Index < Pairs->Num(); ++Index)
563       Объявляет — FKismetNodeInfoContext::FObjectUUIDPair Action = (*Pairs)[Index];
565       Если (Action.Object == ActiveObject)
567         Если (UWorld* World = GEngine->GetWorldFromContextObject(Action.Object, EGetWorldErrorMode::ReturnNull))
569           Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
571           Объявляет — const FString LatentDesc = LatentActionManager.GetDescription(Action.Object, Action.UUID);
572           Объявляет — const FString& ActorLabel = Action.GetDisplayName();
574           Операция — new (Popups) FGraphInformationPopupInfo(NULL, LatentBubbleColor, LatentDesc)
581   Если (K2Context->WatchedNodeSet.Contains(GraphNode))
583     Объявляет — const UBlueprintEditorSettings* BlueprintEditorSettings = GetDefault<UBlueprintEditorSettings>();
584     Объявляет — UBlueprint* Blueprint = K2Context->SourceBlueprint;
585     Объявляет — const UEdGraphSchema* Schema = GraphNode->GetSchema();
587     Объявляет — const FPerBlueprintSettings* FoundSettings = BlueprintEditorSettings->PerBlueprintSettings.Find(Blueprint->GetPathName());
588     Если (FoundSettings)
590       Объявляет — FString PinnedWatchText;
591       Объявляет — int32 ValidWatchCount = 0;
592       Объявляет — TMap<const UEdGraphPin*, TSharedPtr<FPropertyInstanceInfo>> CachedPinInfo;
593       Перебор — for (const FBlueprintWatchedPin& WatchedPin : FoundSettings->WatchedPins)
595         Объявляет — const UEdGraphPin* WatchPin = WatchedPin.Get();
596         Если (WatchPin && WatchPin->GetOwningNode() == GraphNode)
598           Если (ValidWatchCount > 0)
600             Обновляет PinnedWatchText операцией += с TEXT("\n")
602           Объявляет — TSharedPtr<FPropertyInstanceInfo> PinInfo;
603           Если (CachedPinInfo.Find(WatchPin))
605             Записывает в PinInfo значение CachedPinInfo[WatchPin]
607           Иначе
609             Объявляет — const FKismetDebugUtilities::EWatchTextResult WatchStatus = FKismetDebugUtilities::GetDebugInfo(CachedPinInfo.Add(WatchPin), Blueprint, ActiveObject, WatchPin);
611             Если (WatchStatus == FKismetDebugUtilities::EWTR_Valid)
613               Записывает в PinInfo значение CachedPinInfo[WatchPin]
615             Иначе
617               Объявляет — FString PinName = UEdGraphSchema_K2::TypeToText(WatchPin->PinType).ToString();
618               Обновляет PinName операцией += с TEXT(" ")
619               Обновляет PinName операцией += с Schema->GetPinDisplayName(WatchPin).ToString()
621               Выбор ветви — switch (WatchStatus)
623                 Ветка FKismetDebugUtilities::EWTR_Valid
624                   Выходит из ближайшего цикла или switch — break;
626                 Ветка FKismetDebugUtilities::EWTR_NotInScope
627                   Обновляет PinnedWatchText операцией += с FText::Format(LOCTEXT("WatchingWhenNotInScopeFmt", "Watching {0}\n\t(not in scope)"), FText::FromString(PinName)).ToString()
628                   Выходит из ближайшего цикла или switch — break;
630                 Ветка FKismetDebugUtilities::EWTR_NoProperty
631                   Обновляет PinnedWatchText операцией += с FText::Format(LOCTEXT("WatchingUnknownPropertyFmt", "Watching {0}\n\t(no debug data)"), FText::FromString(PinName)).ToString()
632                   Выходит из ближайшего цикла или switch — break;
634                 Ветка default
635                 Ветка FKismetDebugUtilities::EWTR_NoDebugObject
636                   Обновляет PinnedWatchText операцией += с FText::Format(LOCTEXT("WatchingNoDebugObjectFmt", "Watching {0}"), FText::FromString(PinName)).ToString()
637                   Выходит из ближайшего цикла или switch — break;
642           Если (PinInfo.IsValid())
644             Объявляет — FString WatchName;
645             Объявляет — FString WatchText;
646             Если (WatchedPin.GetPathToProperty().IsEmpty())
648               Записывает в WatchName значение UEdGraphSchema_K2::TypeToText(WatchPin->PinType).ToString()
649               Обновляет WatchName операцией += с TEXT(" ")
650               Обновляет WatchName операцией += с Schema->GetPinDisplayName(WatchPin).ToString()
652               Записывает в WatchText значение PinInfo->GetWatchText()
654             Иначе
656               Объявляет — TSharedPtr<FPropertyInstanceInfo> PropWatch = PinInfo->ResolvePathToProperty(WatchedPin.GetPathToProperty());
657               Если (PropWatch.IsValid())
659                 Записывает в WatchName значение UEdGraphSchema_K2::TypeToText(PropWatch->Property.Get()).ToString()
660                 Обновляет WatchName операцией += с TEXT(" ")
662                 Записывает в WatchText значение PropWatch->GetWatchText()
664               Иначе
666                 Записывает в WatchText значение LOCTEXT("NoDebugData", "(no debug data)").ToString()
669               Обновляет WatchName операцией += с Schema->GetPinDisplayName(WatchPin).ToString()
671               Перебор — for (const FName& PathName : WatchedPin.GetPathToProperty())
673                 Если (!PathName.ToString().StartsWith("["))
675                   Обновляет WatchName операцией += с TEXT("/")
678                 Обновляет WatchName операцией += с PathName.ToString()
682             Обновляет PinnedWatchText операцией += с FText::Format(LOCTEXT("WatchingAndValidFmt", "Watching {0}\n\t{1}"), FText::FromString(WatchName), FText::FromString(WatchText)).ToString()
685           Операция — ValidWatchCount++
689       Если (ValidWatchCount)
691         Операция — new (Popups) FGraphInformationPopupInfo(nullptr, PinnedWatchColor, PinnedWatchText)
```

<a id="sym-1038431"></a>

## SGraphNodeK2Base::GetShadowBrush

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 698 · function

```
const FSlateBrush * SGraphNodeK2Base::GetShadowBrush(bool bSelected) const
```

AST · строки 698–711

```
700 Объявляет — const UK2Node* K2Node = CastChecked<UK2Node>(GraphNode);
701 Объявляет — const bool bCompactMode = K2Node->ShouldDrawCompact();
703 Если (bSelected && bCompactMode)
705   Возвращает GetStyleSet().GetBrush( "Graph.VarNode.ShadowSelected" )
707 Иначе
709   Возвращает SGraphNode::GetShadowBrush(bSelected)
```

<a id="sym-1038432"></a>

## SGraphNodeK2Base::GetDiffHighlightBrushes

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 713 · function

```
void SGraphNodeK2Base::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

AST · строки 713–727

```
715 Объявляет — const UK2Node* K2Node = CastChecked<UK2Node>(GraphNode);
717 Если (K2Node->ShouldDrawCompact())
719   Записывает в BackgroundOut значение GetStyleSet().GetBrush(TEXT("Graph.VarNode.DiffHighlight"))
720   Записывает в ForegroundOut значение GetStyleSet().GetBrush(TEXT("Graph.VarNode.DiffHighlightShading"))
722 Иначе
724   Записывает в BackgroundOut значение GetStyleSet().GetBrush(TEXT("Graph.Node.DiffHighlight"))
725   Записывает в ForegroundOut значение GetStyleSet().GetBrush(TEXT("Graph.Node.DiffHighlightShading"))
```

<a id="sym-1038433"></a>

## SGraphNodeK2Base::PerformSecondPassLayout

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Base.cpp, строка 729 · function

```
void SGraphNodeK2Base::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup) const
```

AST · строки 729–762

```
731 Объявляет — TSet<UEdGraphNode*> PrevNodes;
732 Объявляет — TSet<UEdGraphNode*> NextNodes;
735 Цикл — for (int32 PinIndex = 0; PinIndex < GraphNode->Pins.Num(); ++PinIndex)
737   Объявляет — UEdGraphPin* Pin = GraphNode->Pins[PinIndex];
739   Если (Pin->LinkedTo.Num() > 0)
741     Если (Pin->Direction == EGPD_Input)
743       Цикл — for (int32 LinkIndex = 0; LinkIndex < Pin->LinkedTo.Num(); ++LinkIndex)
745         Вызывает PrevNodes.Add(Pin->LinkedTo[LinkIndex]->GetOwningNode())
749     Если (Pin->Direction == EGPD_Output)
751       Цикл — for (int32 LinkIndex = 0; LinkIndex < Pin->LinkedTo.Num(); ++LinkIndex)
753         Вызывает NextNodes.Add(Pin->LinkedTo[LinkIndex]->GetOwningNode())
760 Объявляет — const float Height = 0.0f;
761 Вызывает PositionThisNodeBetweenOtherNodes(NodeToWidgetLookup, PrevNodes, NextNodes, Height)
```

<a id="sym-1038434"></a>

## SGraphNodeK2Composite::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 51 · function

```
void SGraphNodeK2Composite::Construct(const FArguments & InArgs,UK2Node_Composite * InNode)
```

AST · строки 51–58

```
53 Записывает в GraphNode значение InNode
55 Вызывает SetCursor(EMouseCursor::CardinalCross)
57 Вызывает UpdateGraphNode()
```

<a id="sym-1038435"></a>

## SGraphNodeK2Composite::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 60 · function

```
void SGraphNodeK2Composite::UpdateGraphNode()
```

AST · строки 60–183

```
62 Вызывает InputPins.Empty()
63 Вызывает OutputPins.Empty()
66 Вызывает RightNodeBox.Reset()
67 Вызывает LeftNodeBox.Reset()
69 Вызывает SetupErrorReporting()
70 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
83 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.CollapsedNode.Body" ) ) .Padding(0.0f) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.CollapsedNode.BodyColorSpill") ) .ColorAndOpacity( this, &SGraphNode::GetNodeTitleColor ) ] +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) // Graph.CollapsedNode.ColorSpill .Padding( FMargin(10.0f,5.0f,30.0f,3.0f) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SGraphNodeK2Composite::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNodeK2Composite::OnNameTextCommited) .IsReadOnly( this, &SGraphNodeK2Composite::IsNameReadOnly ) .IsSelected(this, &SGraphNodeK2Composite::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ CreateNodeBody() ] +SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ ErrorReporting->AsWidget() ] ] ] ]
159 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
160 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
162 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNode::IsHovered )
173 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
182 Вызывает CreatePinWidgets()
```

<a id="sym-1038436"></a>

## SGraphNodeK2Composite::GetInnerGraph

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 185 · function

```
UEdGraph * SGraphNodeK2Composite::GetInnerGraph() const
```

AST · строки 185–189

```
187 Объявляет — UK2Node_Composite* CompositeNode = CastChecked<UK2Node_Composite>(GraphNode);
188 Возвращает CompositeNode->BoundGraph
```

<a id="sym-1038437"></a>

## SGraphNodeK2Composite::GetComplexTooltip

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 191 · function

```
TSharedPtr<SToolTip> SGraphNodeK2Composite::GetComplexTooltip()
```

AST · строки 191–259

```
193 Если (UEdGraph* BoundGraph = GetInnerGraph())
195   Операция — struct LocalUtils { static bool IsInteractive() { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); return ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() ); } }
204   Объявляет — TSharedPtr<SToolTip> FinalToolTip = NULL;
205   Объявляет — TSharedPtr<SVerticalBox> Container = NULL;
206   Операция — SAssignNew(FinalToolTip, SToolTip) .IsInteractive_Static(&LocalUtils::IsInteractive) [ SAssignNew(Container, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(this, &SGraphNodeK2Composite::GetTooltipTextForNode) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] +SVerticalBox::Slot() .AutoHeight() [ // Create preview for the tooltip, make sure to disable state overlays to prevent // PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(this, &SGraphNodeK2Composite::GetPreviewCornerText) .ShowGraphStateOverlay(false) ] ]
230   Объявляет — TSharedRef<IDocumentationPage> DocPage = IDocumentation::Get()->GetPage(GraphNode->GetDocumentationLink(), NULL);
231   Если (DocPage->HasExcerpt(GraphNode->GetDocumentationExcerptName()))
233     Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin( 0.0f, 5.0f )) [ IDocumentation::Get()->CreateToolTip(FText::FromString("Documentation"), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName()) ]
241   Возвращает FinalToolTip
243 Иначе
245   Возвращает SNew(SToolTip) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(NSLOCTEXT("CompositeNode", "CompositeNodeInvalidGraphMessage", "ERROR: Invalid Graph")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] ]
```

<a id="sym-1038438"></a>

## SGraphNodeK2Composite::GetComplexTooltip::LocalUtils::IsInteractive

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 197 · function

```
bool SGraphNodeK2Composite::GetComplexTooltip::LocalUtils::IsInteractive()
```

AST · строки 197–201

```
199 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
200 Возвращает ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() )
```

<a id="sym-1038439"></a>

## SGraphNodeK2Composite::GetPreviewCornerText

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 261 · function

```
FText SGraphNodeK2Composite::GetPreviewCornerText() const
```

AST · строки 261–265

```
263 Объявляет — UEdGraph* BoundGraph = GetInnerGraph();
264 Возвращает FText::FromString(BoundGraph->GetName())
```

<a id="sym-1038440"></a>

## SGraphNodeK2Composite::GetTooltipTextForNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 267 · function

```
FText SGraphNodeK2Composite::GetTooltipTextForNode() const
```

Возвращает результат GraphNode->GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает GraphNode->GetTooltipText()
```

<a id="sym-1038441"></a>

## SGraphNodeK2Composite::CreateNodeBody

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Composite.cpp, строка 272 · function

```
TSharedRef<SWidget> SGraphNodeK2Composite::CreateNodeBody()
```

AST · строки 272–306

```
274 Если ( GraphNode && GraphNode->Pins.Num() > 0 )
277   Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0.0f,3.0f) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
300 Иначе
303   Возвращает SNew(SSpacer) .Size(FVector2D(100.f, 50.f))
```

<a id="sym-1038442"></a>

## SCopyNodeGraphPin::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 47 · function

```
SCopyNodeGraphPin::SLATE_BEGIN_ARGS(SCopyNodeGraphPin)
```

AST · строки 47–51

```
48 Инициализирует — : _PinLabelStyle(NAME_DefaultPinLabelStyle) , _UsePinColorForText(false) , _SideToSideMargin(0.0f)
51 Пустое тело функции.
```

<a id="sym-1038443"></a>

## SCopyNodeGraphPin::SLATE_ARGUMENT

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 52 · function

```
SCopyNodeGraphPin::SLATE_ARGUMENT(FName,PinLabelStyle)
```

Границы Ctags · строки 52–172

```
59 Записывает в bUsePinColorForText значение InArgs._UsePinColorForText
60 Вызывает this->SetCursor(EMouseCursor::Default)
62 Вызывает SetVisibility(MakeAttributeSP(this, &SCopyNodeGraphPin::GetPinVisiblity))
64 Записывает в GraphPinObj значение InPin
65 Вызывает check(GraphPinObj != NULL)
67 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
68 Вызывает checkf( Schema, TEXT("Missing schema for pin: %s with outer: %s of type %s"), *(GraphPinObj->GetName()), GraphPinObj->GetOuter() ? *(GraphPinObj->GetOuter()->GetName()) : TEXT("NULL OUTER"), GraphPinObj->GetOuter() ? *(GraphPinObj->GetOuter()->GetClass()->GetName()) : TEXT("NULL OUTER") )
76 Объявляет — const bool bCanConnectToPin = !GraphPinObj->bNotConnectable;
77 Объявляет — const bool bIsInput = (GetDirection() == EGPD_Input);
80 Объявляет — TSharedRef<SWidget> ActualPinWidget = SAssignNew(PinImage, SImage) .Image(this, &SCopyNodeGraphPin::GetPinIcon) .IsEnabled(bCanConnectToPin) .ColorAndOpacity(this, &SCopyNodeGraphPin::GetPinColor) .OnMouseButtonDown(this, &SCopyNodeGraphPin::OnPinMouseDown) .Cursor(this, &SCopyNodeGraphPin::GetPinCursor);
89 Объявляет — static const FName NAME_NoBorder("NoBorder");
90 Объявляет — TSharedRef<SWidget> PinStatusIndicator = SNew(SButton) .ButtonStyle(FAppStyle::Get(), NAME_NoBorder) .Visibility(this, &SCopyNodeGraphPin::GetPinStatusIconVisibility) .ContentPadding(0.0f) .OnClicked(this, &SCopyNodeGraphPin::ClickedOnPinStatusIcon) [ SNew(SImage) .Image(this, &SCopyNodeGraphPin::GetPinStatusIcon) ];
102 Объявляет — TSharedRef<SWrapBox> LocalLabelAndValue = SNew(SWrapBox) .PreferredSize(150.f);
106 Операция — LocalLabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinStatusIndicator ]
112 Объявляет — TSharedPtr<SWidget> PinContent;
113 Если (bIsInput)
116   Записывает в PinContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, InArgs._SideToSideMargin, 0.0f) [ ActualPinWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LocalLabelAndValue ]
131 Иначе
134   Записывает в PinContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LocalLabelAndValue ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(InArgs._SideToSideMargin, 0.0f, 0.0f, 0.0f) [ ActualPinWidget ]
151 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(this, &SCopyNodeGraphPin::GetPinBorder) .BorderBackgroundColor(this, &SCopyNodeGraphPin::GetPinColor) .OnMouseButtonDown(this, &SCopyNodeGraphPin::OnPinNameMouseDown) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SCopyNodeGraphPin::UseLowDetailPinNames) .LowDetail() [ //@TODO: Try creating a pin-colored line replacement that doesn't measure text / call delegates but still renders ActualPinWidget ] .HighDetail() [ PinContent.ToSharedRef() ] ] )
170 Объявляет — TAttribute<FText> ToolTipAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SCopyNodeGraphPin::GetTooltipText));
171 Вызывает SetToolTipText(ToolTipAttribute)
```

<a id="sym-1038444"></a>

## SCopyNodeGraphPin::GetPinIcon

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 174 · function

```
const FSlateBrush * SCopyNodeGraphPin::GetPinIcon() const
```

AST · строки 174–198

```
176 Если (GetDirection() == EGPD_Input)
178   Если (IsConnected())
180     Возвращает FAppStyle::GetBrush(TEXT("Graph.Pin.CopyNodePinLeft_Connected"))
182   Иначе
184     Возвращает FAppStyle::GetBrush(TEXT("Graph.Pin.CopyNodePinLeft_Disconnected"))
187 Иначе
189   Если (IsConnected())
191     Возвращает FAppStyle::GetBrush(TEXT("Graph.Pin.CopyNodePinRight_Connected"))
193   Иначе
195     Возвращает FAppStyle::GetBrush(TEXT("Graph.Pin.CopyNodePinRight_Disconnected"))
```

<a id="sym-1038445"></a>

## SGraphNodeK2Copy::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 208 · function

```
void SGraphNodeK2Copy::Construct(const FArguments & InArgs,UK2Node * InNode)
```

AST · строки 208–215

```
210 Записывает в GraphNode значение InNode
212 Вызывает SetCursor(EMouseCursor::CardinalCross)
214 Вызывает UpdateGraphNode()
```

<a id="sym-1038446"></a>

## SGraphNodeK2Copy::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 217 · function

```
void SGraphNodeK2Copy::UpdateGraphNode()
```

AST · строки 217–249

```
219 Вызывает InputPins.Empty()
220 Вызывает OutputPins.Empty()
223 Вызывает RightNodeBox.Reset()
224 Вызывает LeftNodeBox.Reset()
226 Вызывает SetupErrorReporting()
228 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ CreateNodeContentArea() ] + SVerticalBox::Slot() .AutoHeight() .Padding(Settings->GetNonPinNodeBodyPadding()) [ ErrorReporting->AsWidget() ] ]
248 Вызывает CreatePinWidgets()
```

<a id="sym-1038447"></a>

## SGraphNodeK2Copy::CreateNodeContentArea

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 251 · function

```
TSharedRef<SWidget> SGraphNodeK2Copy::CreateNodeContentArea()
```

AST · строки 251–271

```
254 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0.0f, 5.0f, 5.0f, 5.0f) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ]
```

<a id="sym-1038448"></a>

## SGraphNodeK2Copy::AddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 273 · function

```
void SGraphNodeK2Copy::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 273–306

```
275 Вызывает PinToAdd->SetOwner(SharedThis(this))
277 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
278 Объявляет — const bool bAdvancedParameter = (PinObj != nullptr) && PinObj->bAdvancedView;
279 Если (bAdvancedParameter)
281   Вызывает PinToAdd->SetVisibility(TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced))
284 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
286   Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ PinToAdd ]
293   Вызывает InputPins.Add(PinToAdd)
295 Иначе
297   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ PinToAdd ]
304   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1038449"></a>

## SGraphNodeK2Copy::CreatePinWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 308 · function

```
TSharedPtr<SGraphPin> SGraphNodeK2Copy::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SCopyNodeGraphPin, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает SNew(SCopyNodeGraphPin, Pin)
```

<a id="sym-1038450"></a>

## SGraphNodeK2Copy::GetShadowBrush

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.cpp, строка 313 · function

```
const FSlateBrush * SGraphNodeK2Copy::GetShadowBrush(bool bSelected) const
```

AST · строки 313–316

```
315 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.Node.ShadowSelected")) : FAppStyle::GetNoBrush()
```

<a id="sym-1038451"></a>

## SGraphNodeK2Copy::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 20 · function

```
SGraphNodeK2Copy::SLATE_BEGIN_ARGS(SGraphNodeK2Copy)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1038452"></a>

## SGraphNodeK2Copy::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 21 · prototype

```
SGraphNodeK2Copy::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038453"></a>

## SGraphNodeK2Copy::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 26 · prototype

```
UE_API void SGraphNodeK2Copy::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038446)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-1038454"></a>

## SGraphNodeK2Copy::CreateNodeContentArea

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 27 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeK2Copy::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038447)

<a id="sym-1038455"></a>

## SGraphNodeK2Copy::AddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 28 · prototype

```
UE_API void SGraphNodeK2Copy::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038448)

<a id="sym-1038456"></a>

## SGraphNodeK2Copy::GetShadowBrush

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 29 · prototype

```
UE_API const FSlateBrush * SGraphNodeK2Copy::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038450)

<a id="sym-1038457"></a>

## SGraphNodeK2Copy::CreatePinWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Copy.h, строка 30 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNodeK2Copy::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038449)

<a id="sym-1038458"></a>

## UE::SGraphNodeK2::Private::MatchEventGraphPredicate

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 44 · function

```
bool UE::SGraphNodeK2::Private::MatchEventGraphPredicate(const TObjectPtr<UEdGraph> & Entry)
```

AST · строки 44–48

```
46 Вызывает check(Entry)
47 Возвращает Entry->GetFName() == UEdGraphSchema_K2::GN_EventGraph
```

<a id="sym-1038459"></a>

## SGraphNodeK2CreateDelegate::FunctionDescription

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 51 · function

```
FText SGraphNodeK2CreateDelegate::FunctionDescription(const UFunction * Function,const bool bOnlyDescribeSignature,const int32 CharacterLimit)
```

AST · строки 51–149

```
53 Если (!Function || !Function->GetOuter())
55   Возвращает NSLOCTEXT("GraphNodeK2Create", "Error", "Error")
58 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
60 Объявляет — FString Result;
63 Если (!bOnlyDescribeSignature)
65   Записывает в Result значение Function->GetName()
68 Обновляет Result операцией += с TEXT("(")
72 Объявляет — bool bFirst = true;
73 Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
75   Объявляет — FProperty* const Param = *PropIt;
76   Объявляет — const bool bIsFunctionInput = Param && (!Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm));
77   Если (bIsFunctionInput)
79     Если (!bFirst)
81       Обновляет Result операцией += с TEXT(", ")
83     Если (CharacterLimit > INDEX_NONE && Result.Len() > CharacterLimit)
85       Обновляет Result операцией += с TEXT("...")
86       Выходит из ближайшего цикла или switch — break;
88     Обновляет Result операцией += с bOnlyDescribeSignature ? UEdGraphSchema_K2::TypeToText(Param).ToString() : Param->GetName()
89     Записывает в bFirst значение false
94 Обновляет Result операцией += с TEXT(")")
98 Объявляет — TArray<FString> Outputs;
100 Объявляет — FProperty* const FunctionReturnProperty = Function->GetReturnProperty();
101 Если (FunctionReturnProperty)
103   Вызывает Outputs.Add(UEdGraphSchema_K2::TypeToText(FunctionReturnProperty).ToString())
106 Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
108   Объявляет — FProperty* const Param = *PropIt;
109   Объявляет — const bool bIsFunctionOutput = Param && Param->HasAnyPropertyFlags(CPF_OutParm);
110   Если (bIsFunctionOutput)
112     Вызывает Outputs.Add(bOnlyDescribeSignature ? UEdGraphSchema_K2::TypeToText(Param).ToString() : Param->GetName())
116 Если (Outputs.Num() > 0)
118   Обновляет Result операцией += с TEXT(" -> ")
121 Если (Outputs.Num() > 1)
123   Обновляет Result операцией += с TEXT("[")
126 Объявляет — bool bFirst = true;
127 Перебор — for (const FString& Output : Outputs)
129   Если (!bFirst)
131     Обновляет Result операцией += с TEXT(", ")
133   Если (CharacterLimit > INDEX_NONE && Result.Len() > CharacterLimit)
135     Обновляет Result операцией += с TEXT("...")
136     Выходит из ближайшего цикла или switch — break;
138   Обновляет Result операцией += с Output
139   Записывает в bFirst значение false
142 Если (Outputs.Num() > 1)
144   Обновляет Result операцией += с TEXT("]")
148 Возвращает FText::FromString(Result)
```

<a id="sym-1038460"></a>

## SGraphNodeK2CreateDelegate::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 151 · function

```
void SGraphNodeK2CreateDelegate::Construct(const FArguments & InArgs,UK2Node * InNode)
```

AST · строки 151–155

```
153 Записывает в GraphNode значение InNode
154 Вызывает UpdateGraphNode()
```

<a id="sym-1038461"></a>

## SGraphNodeK2CreateDelegate::GetCurrentFunctionDescription

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 157 · function

```
FText SGraphNodeK2CreateDelegate::GetCurrentFunctionDescription() const
```

AST · строки 157–179

```
159 Объявляет — UK2Node_CreateDelegate* Node = Cast<UK2Node_CreateDelegate>(GraphNode);
160 Объявляет — UFunction* FunctionSignature = Node ? Node->GetDelegateSignature() : nullptr;
161 Объявляет — UClass* ScopeClass = Node ? Node->GetScopeClass() : nullptr;
163 Если (!FunctionSignature || !ScopeClass)
165   Возвращает FText::GetEmpty()
168 Если (const UFunction* Func = FindUField<UFunction>(ScopeClass, Node->GetFunctionName()))
170   Возвращает FunctionDescription(Func)
173 Если (Node->GetFunctionName() != NAME_None)
175   Возвращает FText::Format(NSLOCTEXT("GraphNodeK2Create", "ErrorLabelFmt", "Error? {0}"), FText::FromName(Node->GetFunctionName()))
178 Возвращает NSLOCTEXT("GraphNodeK2Create", "SelectFunctionLabel", "Select Function...")
```

<a id="sym-1038462"></a>

## SGraphNodeK2CreateDelegate::OnFunctionSelected

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 181 · function

```
void SGraphNodeK2CreateDelegate::OnFunctionSelected(TSharedPtr<FString> FunctionItemData,ESelectInfo::Type SelectInfo)
```

AST · строки 181–251

```
183 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphNodeK2Create", "CreateMatchingSignature", "Create matching signature"));
185 Если (FunctionItemData.IsValid())
187   Если (UK2Node_CreateDelegate* Node = Cast<UK2Node_CreateDelegate>(GraphNode))
189     Объявляет — UBlueprint* NodeBP = Node->GetBlueprint();
190     Объявляет — UEdGraph* const SourceGraph = Node->GetGraph();
191     Вызывает check(NodeBP && SourceGraph)
192     Вызывает SourceGraph->Modify()
193     Вызывает NodeBP->Modify()
194     Вызывает Node->Modify()
196     Если (FunctionItemData == CreateMatchingFunctionData)
199       Объявляет — FString ProposedFuncName = NodeBP->GetName() + "_AutoGenFunc";
200       Объявляет — FName NewFuncName = FBlueprintEditorUtils::GenerateUniqueGraphName(NodeBP, ProposedFuncName);
202       Объявляет — UEdGraph* NewGraph = nullptr;
203       Записывает в NewGraph значение FBlueprintEditorUtils::CreateNewGraph(NodeBP, NewFuncName, SourceGraph->GetClass(), SourceGraph->GetSchema() ? SourceGraph->GetSchema()->GetClass() : GetDefault<UEdGraphSchema_K2>()->GetClass())
205       Если (NewGraph != nullptr)
207         Вызывает FBlueprintEditorUtils::AddFunctionGraph<UFunction>(NodeBP, NewGraph, true, Node->GetDelegateSignature())
208         Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph)
211       Вызывает Node->SetFunction(NewFuncName)
213     Иначе
213       Если (FunctionItemData == CreateMatchingEventData)
215         Объявляет — TObjectPtr<UEdGraph>* EventGraphPtr = NodeBP->UbergraphPages.FindByPredicate(UE::SGraphNodeK2::Private::MatchEventGraphPredicate);
216         Вызывает check(EventGraphPtr)
217         Объявляет — UEdGraph* EventGraph = *EventGraphPtr;
218         Вызывает check(EventGraph)
220         Объявляет — FName NewEventName = FBlueprintEditorUtils::FindUniqueCustomEventName(NodeBP);
221         Объявляет — UBlueprintEventNodeSpawner* Spawner = UBlueprintEventNodeSpawner::Create(UK2Node_CustomEvent::StaticClass(), NewEventName);
222         Объявляет — FVector2f SpawnPos = EventGraph->GetGoodPlaceForNewNode();
224         Объявляет — UEdGraphNode* NewNode = Spawner->Invoke(EventGraph, IBlueprintNodeBinder::FBindingSet(), FDeprecateSlateVector2D(SpawnPos));
226         Объявляет — UK2Node_CustomEvent* NewEventNode = CastChecked<UK2Node_CustomEvent>(NewNode);
227         Вызывает NewEventNode->SetDelegateSignature(Node->GetDelegateSignature())
229         Вызывает NewEventNode->ReconstructNode()
230         Записывает в NewEventNode->bIsEditable значение true
231         Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewEventNode)
233         Вызывает Node->SetFunction(NewEventName)
234         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(NodeBP)
236       Иначе
238         Объявляет — FName FuncName( **FunctionItemData.Get());
239         Вызывает Node->SetFunction(FuncName)
242     Вызывает Node->HandleAnyChange(true)
244     Объявляет — TSharedPtr<SSearchableComboBox> SelectFunctionWidgetPtr = FunctionOptionComboBox.Pin();
245     Если (SelectFunctionWidgetPtr.IsValid())
247       Вызывает SelectFunctionWidgetPtr->SetIsOpen(false)
```

<a id="sym-1038463"></a>

## SGraphNodeK2CreateDelegate::AddDefaultFunctionDataOption

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 253 · function

```
TSharedPtr<FString> SGraphNodeK2CreateDelegate::AddDefaultFunctionDataOption(const FText & DisplayName)
```

AST · строки 253–258

```
255 Объявляет — TSharedPtr<FString> Res = MakeShareable(new FString(DisplayName.ToString()));
256 Вызывает FunctionOptionList.Add(Res)
257 Возвращает Res
```

<a id="sym-1038464"></a>

## SGraphNodeK2CreateDelegate::CreateBelowPinControls

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 260 · function

```
void SGraphNodeK2CreateDelegate::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 260–372

```
262 Если (UK2Node_CreateDelegate* Node = Cast<UK2Node_CreateDelegate>(GraphNode))
264   Объявляет — const UBlueprint* NodeBP = Node->GetBlueprint();
265   Вызывает check(NodeBP)
267   Объявляет — UFunction* FunctionSignature = Node->GetDelegateSignature();
268   Объявляет — UClass* ScopeClass = Node->GetScopeClass();
270   Если (FunctionSignature && ScopeClass)
272     Объявляет — FText FunctionSignaturePrompt;
274     Объявляет — FFormatNamedArguments FormatArguments;
275     Вызывает FormatArguments.Add(TEXT("FunctionSignature"), FunctionDescription(FunctionSignature, true))
276     Записывает в FunctionSignaturePrompt значение FText::Format(NSLOCTEXT("GraphNodeK2Create", "FunctionSignaturePrompt", "Signature: {FunctionSignature}"), FormatArguments)
279     Объявляет — FText FunctionSignatureToolTipText;
281     Объявляет — FFormatNamedArguments FormatArguments;
282     Вызывает FormatArguments.Add(TEXT("FullFunctionSignature"), FunctionDescription(FunctionSignature, true, INDEX_NONE))
283     Записывает в FunctionSignatureToolTipText значение FText::Format(NSLOCTEXT("GraphNodeK2Create", "FunctionSignatureToolTip", "Signature Syntax: (Inputs) -> [Outputs]\nFull Signature:{FullFunctionSignature}"), FormatArguments)
286     Операция — MainBox->AddSlot() .AutoHeight() .VAlign(VAlign_Fill) .Padding(4.0f) [ SNew(STextBlock) .Text(FunctionSignaturePrompt) .ToolTipText(FunctionSignatureToolTipText) ]
296     Вызывает FunctionOptionList.Empty()
299     Вызывает AddDefaultFunctionDataOption(NSLOCTEXT("GraphNodeK2Create", "EmptyFunctionOption", "[None]"))
302     Записывает в CreateMatchingFunctionData значение AddDefaultFunctionDataOption(NSLOCTEXT("GraphNodeK2Create", "CreateMatchingFunctionOption", "[Create a matching function]"))
306     Объявляет — const bool bCanCreateEvent = !UEdGraphSchema_K2::HasFunctionAnyOutputParameter(FunctionSignature) && NodeBP->UbergraphPages.ContainsByPredicate(UE::SGraphNodeK2::Private::MatchEventGraphPredicate) ;
311     Если (bCanCreateEvent)
313       Записывает в CreateMatchingEventData значение AddDefaultFunctionDataOption(NSLOCTEXT("GraphNodeK2Create", "CreateMatchingEventOption", "[Create a matching event]"))
316     Операция — struct FFunctionItemData { FName Name; FText Description; }
322     Объявляет — TArray<FFunctionItemData> ClassFunctions;
324     Цикл — for (TFieldIterator<UFunction> It(ScopeClass); It; ++It)
326       Объявляет — UFunction* Func = *It;
327       Если (Func && (FKismetCompilerUtilities::DoSignaturesHaveConvertibleFloatTypes(Func, FunctionSignature) != ConvertibleSignatureMatchResult::Different) && UEdGraphSchema_K2::FunctionCanBeUsedInDelegate(Func))
331         Объявляет — FFunctionItemData ItemData;
332         Записывает в ItemData.Name значение Func->GetFName()
333         Записывает в ItemData.Description значение FunctionDescription(Func)
334         Вызывает ClassFunctions.Emplace(MoveTemp(ItemData))
338     Вызывает ClassFunctions.Sort([](const FFunctionItemData& A, const FFunctionItemData& B) { return A.Description.CompareTo(B.Description) < 0; })
342     Перебор — for (const FFunctionItemData& ItemData : ClassFunctions)
345       Вызывает FunctionOptionList.Add(MakeShareable(new FString(ItemData.Name.ToString())))
348     Объявляет — TSharedRef<SSearchableComboBox> SelectFunctionWidgetRef = SNew(SSearchableComboBox) .OptionsSource(&FunctionOptionList) .OnGenerateWidget(this, &SGraphNodeK2CreateDelegate::MakeFunctionOptionComboWidget) .OnSelectionChanged(this, &SGraphNodeK2CreateDelegate::OnFunctionSelected) .ContentPadding(2.0f) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(GetCurrentFunctionDescription()) ];
361     Операция — MainBox->AddSlot() .AutoHeight() .VAlign(VAlign_Fill) .Padding(4.0f) [ SelectFunctionWidgetRef ]
369     Записывает в FunctionOptionComboBox значение SelectFunctionWidgetRef
```

<a id="sym-1038465"></a>

## SGraphNodeK2CreateDelegate::CreateBelowPinControls::__anon95d7eb8a0102

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 338 · function

```
SGraphNodeK2CreateDelegate::CreateBelowPinControls::__anon95d7eb8a0102(const FFunctionItemData& A, const FFunctionItemData& B)
```

Лямбда AST · строки 338–340

```
338 Захват лямбды — []
339 Возвращает A.Description.CompareTo(B.Description) < 0
```

<a id="sym-1038466"></a>

## SGraphNodeK2CreateDelegate::MakeFunctionOptionComboWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 374 · function

```
TSharedRef<SWidget> SGraphNodeK2CreateDelegate::MakeFunctionOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 374–377

```
376 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-1038467"></a>

## SGraphNodeK2CreateDelegate::~SGraphNodeK2CreateDelegate

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.cpp, строка 379 · function

```
SGraphNodeK2CreateDelegate::~SGraphNodeK2CreateDelegate()
```

AST · строки 379–386

```
381 Объявляет — TSharedPtr<SSearchableComboBox> SelectFunctionWidgetPtr = FunctionOptionComboBox.Pin();
382 Если (SelectFunctionWidgetPtr.IsValid())
384   Вызывает SelectFunctionWidgetPtr->SetIsOpen(false)
```

<a id="sym-1038468"></a>

## SGraphNodeK2CreateDelegate::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 27 · function

```
SGraphNodeK2CreateDelegate::SLATE_BEGIN_ARGS(SGraphNodeK2CreateDelegate)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1038469"></a>

## SGraphNodeK2CreateDelegate::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 28 · prototype

```
SGraphNodeK2CreateDelegate::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038470"></a>

## SGraphNodeK2CreateDelegate::~SGraphNodeK2CreateDelegate

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 37 · prototype

```
SGraphNodeK2CreateDelegate::~SGraphNodeK2CreateDelegate()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038467)

<a id="sym-1038471"></a>

## SGraphNodeK2CreateDelegate::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 38 · prototype

```
void SGraphNodeK2CreateDelegate::Construct(const FArguments & InArgs,UK2Node * InNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038460)

<a id="sym-1038472"></a>

## SGraphNodeK2CreateDelegate::CreateBelowPinControls

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 39 · prototype

```
void SGraphNodeK2CreateDelegate::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038464)

<a id="sym-1038473"></a>

## SGraphNodeK2CreateDelegate::FunctionDescription

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 42 · prototype

```
FText SGraphNodeK2CreateDelegate::FunctionDescription(const UFunction * Function,const bool bOnlyDescribeSignature=false,const int32 CharacterLimit=32)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038459)

<a id="sym-1038474"></a>

## SGraphNodeK2CreateDelegate::GetCurrentFunctionDescription

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 44 · prototype

```
FText SGraphNodeK2CreateDelegate::GetCurrentFunctionDescription() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038461)

<a id="sym-1038475"></a>

## SGraphNodeK2CreateDelegate::MakeFunctionOptionComboWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 52 · prototype

```
TSharedRef<SWidget> SGraphNodeK2CreateDelegate::MakeFunctionOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038466)

<a id="sym-1038476"></a>

## SGraphNodeK2CreateDelegate::OnFunctionSelected

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 55 · prototype

```
void SGraphNodeK2CreateDelegate::OnFunctionSelected(TSharedPtr<FString> FunctionItemData,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038462)

Комментарий исходника

```
Callback for when the function selection has changed from the dropdown
```

<a id="sym-1038477"></a>

## SGraphNodeK2CreateDelegate::AddDefaultFunctionDataOption

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2CreateDelegate.h, строка 64 · prototype

```
TSharedPtr<FString> SGraphNodeK2CreateDelegate::AddDefaultFunctionDataOption(const FText & DescriptionName)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038463)

Комментарий исходника

```
Adds a FunctionItemData with a given description to the array of FunctionDataItems. 

@param	DescriptionName		Description of the option to give the user
@return	Shared pointer to the FunctionItemData
```

<a id="sym-1038478"></a>

## SGraphNodeK2Default::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Default.cpp, строка 11 · function

```
void SGraphNodeK2Default::Construct(const FArguments & InArgs,UK2Node * InNode)
```

AST · строки 11–18

```
13 Записывает в this->GraphNode значение InNode
15 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
17 Вызывает this->UpdateGraphNode()
```

<a id="sym-1038479"></a>

## SGraphNodeK2Event::AddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Event.cpp, строка 20 · function

```
void SGraphNodeK2Event::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 20–45

```
22 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
23 Объявляет — const bool bDelegateOutput = (PinObj != nullptr) && (UK2Node_Event::DelegateOutputName == PinObj->PinName);
25 Если (bDelegateOutput && TitleAreaWidget.IsValid())
27   Вызывает PinToAdd->SetOwner(SharedThis(this))
29   Записывает в bHasDelegateOutputPin значение true
30   Вызывает PinToAdd->SetShowLabel(false)
31   Операция — TitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ PinToAdd ]
39   Вызывает OutputPins.Add(PinToAdd)
41 Иначе
43   Вызывает SGraphNodeK2Default::AddPin(PinToAdd)
```

<a id="sym-1038480"></a>

## SGraphNodeK2Event::UseLowDetailNodeTitles

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Event.cpp, строка 47 · function

```
bool SGraphNodeK2Event::UseLowDetailNodeTitles() const
```

AST · строки 47–50

```
49 Возвращает (!bHasDelegateOutputPin) && ParentUseLowDetailNodeTitles()
```

<a id="sym-1038481"></a>

## SGraphNodeK2Event::GetTitleVisibility

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Event.cpp, строка 52 · function

```
EVisibility SGraphNodeK2Event::GetTitleVisibility() const
```

AST · строки 52–55

```
54 Возвращает ParentUseLowDetailNodeTitles() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1038482"></a>

## SGraphNodeK2Event::CreateTitleWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Event.cpp, строка 57 · function

```
TSharedRef<SWidget> SGraphNodeK2Event::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 57–67

```
59 Объявляет — TSharedRef<SWidget> WidgetRef = SGraphNodeK2Default::CreateTitleWidget(NodeTitle);
60 Вызывает WidgetRef->SetVisibility(MakeAttributeSP(this, &SGraphNodeK2Event::GetTitleVisibility))
61 Если (NodeTitle.IsValid())
63   Вызывает NodeTitle->SetVisibility(MakeAttributeSP(this, &SGraphNodeK2Event::GetTitleVisibility))
66 Возвращает WidgetRef
```

<a id="sym-1038483"></a>

## SGraphNodeK2Sequence::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.cpp, строка 25 · function

```
void SGraphNodeK2Sequence::Construct(const FArguments & InArgs,UK2Node * InNode)
```

AST · строки 25–33

```
27 Вызывает ensure(InNode == nullptr || InNode->GetClass()->ImplementsInterface(UK2Node_AddPinInterface::StaticClass()))
28 Записывает в GraphNode значение InNode
30 Вызывает SetCursor( EMouseCursor::CardinalCross )
32 Вызывает UpdateGraphNode()
```

<a id="sym-1038484"></a>

## SGraphNodeK2Sequence::CreateOutputSideAddButton

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.cpp, строка 35 · function

```
void SGraphNodeK2Sequence::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 35–52

```
37 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("SequencerNode", "SequencerNodeAddPinButton", "Add pin"), NSLOCTEXT("SequencerNode", "SequencerNodeAddPinButton_ToolTip", "Add new pin"));
41 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
42 Обновляет AddPinPadding.Top операцией += с 6.0f
44 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-1038485"></a>

## SGraphNodeK2Sequence::OnAddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.cpp, строка 54 · function

```
FReply SGraphNodeK2Sequence::OnAddPin()
```

AST · строки 54–68

```
56 Объявляет — IK2Node_AddPinInterface* AddPinNode = Cast<IK2Node_AddPinInterface>(GraphNode);
57 Вызывает ensure(AddPinNode)
58 Если (AddPinNode && AddPinNode->CanAddPin())
60   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("SequencerNode", "AddPinTransaction", "Add Pin"));
62   Вызывает AddPinNode->AddInputPin()
63   Вызывает UpdateGraphNode()
64   Вызывает GraphNode->GetGraph()->NotifyNodeChanged(GraphNode)
67 Возвращает FReply::Handled()
```

<a id="sym-1038486"></a>

## SGraphNodeK2Sequence::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.cpp, строка 70 · function

```
EVisibility SGraphNodeK2Sequence::IsAddPinButtonVisible() const
```

AST · строки 70–75

```
72 Объявляет — IK2Node_AddPinInterface* AddPinNode = Cast<IK2Node_AddPinInterface>(GraphNode);
73 Вызывает ensure(AddPinNode)
74 Возвращает ((AddPinNode && AddPinNode->CanAddPin()) ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-1038487"></a>

## SGraphNodeK2Sequence::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.h, строка 17 · function

```
SGraphNodeK2Sequence::SLATE_BEGIN_ARGS(SGraphNodeK2Sequence)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1038488"></a>

## SGraphNodeK2Sequence::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.h, строка 18 · prototype

```
SGraphNodeK2Sequence::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038489"></a>

## SGraphNodeK2Sequence::CreateOutputSideAddButton

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.h, строка 24 · prototype

```
void SGraphNodeK2Sequence::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038484)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038490"></a>

## SGraphNodeK2Sequence::OnAddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.h, строка 25 · prototype

```
FReply SGraphNodeK2Sequence::OnAddPin()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038485)

<a id="sym-1038491"></a>

## SGraphNodeK2Sequence::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Sequence.h, строка 26 · prototype

```
EVisibility SGraphNodeK2Sequence::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038486)

<a id="sym-1038492"></a>

## SGraphNodeK2Terminator::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.cpp, строка 33 · function

```
void SGraphNodeK2Terminator::Construct(const FArguments & InArgs,UK2Node * InNode)
```

AST · строки 33–40

```
35 Записывает в this->GraphNode значение InNode
37 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
39 Вызывает this->UpdateGraphNode()
```

<a id="sym-1038493"></a>

## SGraphNodeK2Terminator::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.cpp, строка 42 · function

```
void SGraphNodeK2Terminator::UpdateGraphNode()
```

AST · строки 42–159

```
44 Вызывает check(GraphNode != NULL)
46 Вызывает InputPins.Empty()
47 Вызывает OutputPins.Empty()
50 Вызывает RightNodeBox.Reset()
51 Вызывает LeftNodeBox.Reset()
53 Объявляет — UK2Node* K2Node = CastChecked<UK2Node>(GraphNode);
54 Объявляет — const FSlateBrush* TopBrush = NULL;
55 Объявляет — const FSlateBrush* BottomBrush = NULL;
57 Если (K2Node->DrawNodeAsEntry())
59   Записывает в TopBrush значение FAppStyle::GetBrush(TEXT("Graph.Node.NodeEntryTop"))
60   Записывает в BottomBrush значение FAppStyle::GetBrush(TEXT("Graph.Node.NodeEntryBottom"))
62 Иначе
64   Записывает в TopBrush значение FAppStyle::GetBrush(TEXT("Graph.Node.NodeExitTop"))
65   Записывает в BottomBrush значение FAppStyle::GetBrush(TEXT("Graph.Node.NodeExitBottom"))
80 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .ColorAndOpacity( this, &SGraphNode::GetNodeTitleColor ) .Image(TopBrush) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) . Padding( 3 ) . BorderImage( FAppStyle::GetBrush(TEXT("WhiteTexture")) ) . HAlign(HAlign_Center) . BorderBackgroundColor( this, &SGraphNode::GetNodeTitleColor ) [ SNew(SNodeTitle, GraphNode) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // NODE CONTENT AREA SNew(SBorder) .BorderImage( FAppStyle::GetBrush(TEXT("Graph.Node.NodeBackground")) ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0,3) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .FillWidth(1.0f) [ // MIDDLE SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("WhiteTexture")) ) .ColorAndOpacity(FLinearColor(1.f,1.f,1.f,0.f)) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .ColorAndOpacity( this, &SGraphNode::GetNodeTitleColor ) .Image(BottomBrush) ] ]
158 Вызывает CreatePinWidgets()
```

<a id="sym-1038494"></a>

## SGraphNodeK2Terminator::GetShadowBrush

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.cpp, строка 161 · function

```
const FSlateBrush * SGraphNodeK2Terminator::GetShadowBrush(bool bSelected) const
```

AST · строки 161–173

```
163 Объявляет — UK2Node* K2Node = CastChecked<UK2Node>(GraphNode);
165 Если (K2Node->DrawNodeAsEntry())
167   Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.Node.NodeEntryShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.Node.NodeEntryShadow"))
169 Иначе
171   Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.Node.NodeExitShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.Node.NodeExitShadow"))
```

<a id="sym-1038495"></a>

## SGraphNodeK2Terminator::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.h, строка 14 · function

```
SGraphNodeK2Terminator::SLATE_BEGIN_ARGS(SGraphNodeK2Terminator)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1038496"></a>

## SGraphNodeK2Terminator::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.h, строка 15 · prototype

```
SGraphNodeK2Terminator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038497"></a>

## SGraphNodeK2Terminator::GetShadowBrush

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.h, строка 19 · prototype

```
const FSlateBrush * SGraphNodeK2Terminator::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038494)

<a id="sym-1038498"></a>

## SGraphNodeK2Terminator::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Terminator.h, строка 22 · prototype

```
void SGraphNodeK2Terminator::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038493)

<a id="sym-1038499"></a>

## SGraphNodeK2Timeline::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Timeline.cpp, строка 24 · function

```
void SGraphNodeK2Timeline::Construct(const FArguments & InArgs,UK2Node_Timeline * InNode)
```

AST · строки 24–27

```
26 Вызывает SGraphNodeK2Default::Construct(SGraphNodeK2Default::FArguments(), InNode)
```

<a id="sym-1038500"></a>

## SGraphNodeK2Timeline::GetNodeInfoPopups

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Timeline.cpp, строка 29 · function

```
void SGraphNodeK2Timeline::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 29–77

```
31 Объявляет — FKismetNodeInfoContext* K2Context = (FKismetNodeInfoContext*)Context;
34 Если (UObject* ActiveObject = K2Context->ActiveObjectBeingDebugged)
36   Объявляет — FProperty* NodeProperty = FKismetDebugUtilities::FindClassPropertyForNode(K2Context->SourceBlueprint, GraphNode);
37   Если (FObjectProperty* TimelineProperty = CastField<FObjectProperty>(NodeProperty))
39     Объявляет — UClass* ContainingClass = TimelineProperty->GetTypedOwner<UClass>();
40     Если (!ActiveObject->IsA(ContainingClass))
42       Объявляет — const FString ErrorText = FText::Format(LOCTEXT("StaleDebugDataFmt", "Stale debug data\nProperty is on {0}\nDebugging a {1}"), FText::FromString(ContainingClass->GetName()), FText::FromString(ActiveObject->GetClass()->GetName())).ToString();
43       Операция — new (Popups) FGraphInformationPopupInfo(NULL, TimelineBubbleColor, ErrorText)
45     Иначе
45       Если (UTimelineComponent* Timeline = Cast<UTimelineComponent>(TimelineProperty->GetObjectPropertyValue(TimelineProperty->ContainerPtrToValuePtr<void>(ActiveObject))))
48         Объявляет — const FString State = Timeline->IsPlaying() ? LOCTEXT("Playing", "Playing").ToString() : LOCTEXT("Paused", "Paused").ToString();
51         Объявляет — FString Direction;
52         Если (Timeline->IsReversing())
54           Записывает в Direction значение LOCTEXT("InReverse", " (in reverse)").ToString()
58         Объявляет — const float Percentage = Timeline->GetTimelineLength() > 0.0f ? Timeline->GetPlaybackPosition() / Timeline->GetTimelineLength() * 100.0f : 0.0f;
59         Объявляет — const FString Position = FString::Printf(TEXT(" @ %.2f s (%.1f %%)"), Timeline->GetPlaybackPosition(), Percentage);
62         Объявляет — FString Looping;
63         Если (Timeline->IsPlaying() && Timeline->IsLooping())
65           Записывает в Looping значение LOCTEXT("Looping", " (looping)").ToString()
69         Объявляет — FString TimelineText = FString::Printf(TEXT("%s\n%s%s%s%s"), *(UEditorEngine::GetFriendlyName(TimelineProperty)), *State, *Direction, *Position, *Looping);
71         Операция — new (Popups) FGraphInformationPopupInfo(NULL, TimelineBubbleColor, TimelineText)
76 Вызывает SGraphNodeK2Default::GetNodeInfoPopups(Context, Popups)
```

<a id="sym-1038501"></a>

## SGraphNodeK2Timeline::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Timeline.h, строка 16 · function

```
SGraphNodeK2Timeline::SLATE_BEGIN_ARGS(SGraphNodeK2Timeline)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1038502"></a>

## SGraphNodeK2Timeline::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Timeline.h, строка 17 · prototype

```
SGraphNodeK2Timeline::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038503"></a>

## SGraphNodeK2Timeline::GetNodeInfoPopups

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Timeline.h, строка 22 · prototype

```
void SGraphNodeK2Timeline::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038500)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1038504"></a>

## SGraphNodeK2Var::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Var.cpp, строка 55 · function

```
void SGraphNodeK2Var::Construct(const FArguments & InArgs,UK2Node * InNode)
```

AST · строки 55–62

```
57 Записывает в this->GraphNode значение InNode
59 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
61 Вызывает this->UpdateGraphNode()
```

<a id="sym-1038505"></a>

## SGraphNodeK2Var::GetVariableColor

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Var.cpp, строка 64 · function

```
FSlateColor SGraphNodeK2Var::GetVariableColor() const
```

Возвращает результат GraphNode->GetNodeTitleColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает GraphNode->GetNodeTitleColor()
```

<a id="sym-1038506"></a>

## SGraphNodeK2Var::UpdateTitleWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Var.cpp, строка 69 · function

```
TSharedRef<SWidget> SGraphNodeK2Var::UpdateTitleWidget(FText InTitleText,TSharedPtr<SWidget> InTitleWidget,EHorizontalAlignment & InOutTitleHAlign,FMargin & InOutTitleMargin) const
```

AST · строки 69–86

```
71 Объявляет — TSharedPtr<SWidget> TitleWidget = InTitleWidget;
73 Если (InTitleText.IsEmpty())
75   Записывает в TitleWidget значение SNullWidget::NullWidget
78 Если (!TitleWidget.IsValid())
80   Записывает в TitleWidget значение SNew(STextBlock) .TextStyle( FAppStyle::Get(), "Graph.Node.NodeTitle" ) .Text(InTitleText)
85 Возвращает TitleWidget.ToSharedRef()
```

<a id="sym-1038507"></a>

## SGraphNodeK2Var::UpdateGraphNode

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Var.cpp, строка 88 · function

```
void SGraphNodeK2Var::UpdateGraphNode()
```

AST · строки 88–370

```
90 Вызывает InputPins.Empty()
91 Вызывает OutputPins.Empty()
94 Вызывает RightNodeBox.Reset()
95 Вызывает LeftNodeBox.Reset()
97 Объявляет — FText TitleText;
98 Объявляет — bool bPadTitle = false;
99 Объявляет — float HorizontalTitleMargin = 0.0f;
100 Объявляет — float VerticalTitleMargin = 8.0f;
101 Объявляет — FMargin TitleMargin = FMargin(0.0f, 8.0f);
102 Объявляет — FMargin ContentAreaMargin = FMargin(0.0f, 4.0f);
103 Объявляет — EHorizontalAlignment TitleHAlign = HAlign_Center;
104 Объявляет — TSharedPtr<SWidget> TitleWidget;
106 Если (GraphNode->IsA(UK2Node_VariableSet::StaticClass()))
108   Объявляет — UK2Node_VariableSet *SetNode = Cast<UK2Node_VariableSet>(GraphNode);
109   Объявляет — const bool bHasLocalRepNotify = SetNode->HasLocalRepNotify();
110   Объявляет — const bool bIsFieldNotify = SetNode->IsFieldNotifyProperty();
111   Если (bHasLocalRepNotify && bIsFieldNotify)
113     Записывает в TitleText значение NSLOCTEXT("GraphEditor", "VariableSetWithNotifyWithBroadcast", "SET w/ Notify&Broadcast")
115   Иначе
115     Если (bHasLocalRepNotify)
117       Записывает в TitleText значение NSLOCTEXT("GraphEditor", "VariableSetWithNotify", "SET w/ Notify")
119     Иначе
119       Если (bIsFieldNotify)
121         Записывает в TitleText значение NSLOCTEXT("GraphEditor", "VariableSetWithBroadcast", "SET w/ Broadcast")
123       Иначе
125         Записывает в TitleText значение NSLOCTEXT("GraphEditor", "VariableSet", "SET")
128 Иначе
128   Если (UK2Node_StructOperation* StructOp = Cast<UK2Node_StructOperation>(GraphNode))
130     Объявляет — FFormatNamedArguments Args;
131     Вызывает Args.Add(TEXT("VariableName"), StructOp->GetVarNameText())
132     Если (GraphNode->IsA(UK2Node_StructMemberGet::StaticClass()))
134       Записывает в TitleText значение FText::Format(NSLOCTEXT("GraphEditor", "StructMemberGet", "Get in {VariableName}"), Args)
136     Иначе
136       Если (GraphNode->IsA(UK2Node_StructMemberSet::StaticClass()))
138         Записывает в TitleText значение FText::Format(NSLOCTEXT("GraphEditor", "StructMemberSet", "Set in {VariableName}"), Args)
140       Иначе
140         Если (GraphNode->IsA(UK2Node_MakeStruct::StaticClass()))
142           Записывает в TitleText значение FText::Format(NSLOCTEXT("GraphEditor", "MakeStruct", "Make {VariableName}"), Args)
144         Иначе
146           Вызывает check(false)
148     Записывает в bPadTitle значение true
149     Записывает в HorizontalTitleMargin значение 12.0f
150     Записывает в TitleMargin значение FMargin(12.0f, VerticalTitleMargin)
152   Иначе
152     Если (UK2Node_Literal* LiteralRef = Cast<UK2Node_Literal>(GraphNode))
154       Объявляет — FText SubTitleText;
157       Если (AActor* Actor = Cast<AActor>(LiteralRef->GetObjectRef()))
159         Объявляет — FText LevelName;
161         Если (ULevel* Level = Actor->GetLevel())
163           Если ( Level->IsPersistentLevel() )
165             Записывает в LevelName значение NSLOCTEXT("GraphEditor", "PersistentTag", "Persistent Level")
167           Иначе
169             Записывает в LevelName значение FText::FromString(FPaths::GetCleanFilename(Actor->GetOutermost()->GetName()))
172         Записывает в SubTitleText значение FText::Format(NSLOCTEXT("GraphEditor", "ActorRef", "from {0}"), LevelName)
175       Записывает в TitleText значение GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)
177       Записывает в TitleHAlign значение HAlign_Left
178       Записывает в TitleMargin значение FMargin(12.0f, VerticalTitleMargin, 32.0f, 2.0f)
180       Записывает в TitleWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(LiteralRef->GetObjectRef() ? LiteralRef->GetObjectRef()->GetClass() : NULL)) ] +SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(STextBlock) .WrapTextAt(128.0f) .TextStyle( FAppStyle::Get(), "Graph.Node.NodeTitle" ) .Text(TitleText) ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(STextBlock) .Visibility(TitleText.IsEmpty()? EVisibility::Collapsed : EVisibility::Visible) .WrapTextAt(128.0f) .TextStyle( FAppStyle::Get(), "Graph.Node.NodeTitleExtraLines" ) .Text(SubTitleText) ] ]
220     Иначе
220       Если (UK2Node_VariableGet* VariableGet = Cast<UK2Node_VariableGet>(GraphNode))
222         Если (!VariableGet->IsNodePure())
224           Записывает в TitleText значение NSLOCTEXT("GraphEditor", "VariableGet", "GET")
225           Обновляет ContentAreaMargin.Top операцией += с 16
229 Записывает в TitleWidget значение UpdateTitleWidget(TitleText, TitleWidget, TitleHAlign, TitleMargin)
231 Вызывает SetupErrorReporting()
234 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
235 Вызывает PopulateMetaTag(&TagMeta)
245 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) .AddMetaData<FGraphNodeMetaData>(TagMeta) + SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.Body") ) ] + SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.ColorSpill") ) .ColorAndOpacity( this, &SGraphNodeK2Var::GetVariableColor ) ] + SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.Gloss") ) ] +SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(TitleHAlign) .Padding( TitleMargin ) [ TitleWidget.ToSharedRef() ] + SOverlay::Slot() .Padding( ContentAreaMargin ) [ // NODE CONTENT AREA SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding( FMargin(2,0) ) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding( FMargin(2,0) ) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding( FMargin(5.0f, 1.0f) ) [ ErrorReporting->AsWidget() ] ]
310 Объявляет — float VerticalPaddingAmount = 0.0f;
313 Если (bPadTitle)
315   Обновляет VerticalPaddingAmount операцией += с 16.0f
319 Если (UK2Node* K2Node = Cast<UK2Node>(GraphNode))
321   Если (!K2Node->IsNodePure())
323     Обновляет VerticalPaddingAmount операцией += с 7.0f
327 Если (VerticalPaddingAmount > 0.0f)
329   Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSpacer).Size(FVector2D(0.0f, VerticalPaddingAmount)) ]
336   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSpacer).Size(FVector2D(0.0f, VerticalPaddingAmount)) ]
345 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
346 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
348 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNode::IsHovered )
359 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
369 Вызывает CreatePinWidgets()
```

<a id="sym-1038508"></a>

## SGraphNodeK2Var::GetShadowBrush

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Var.cpp, строка 372 · function

```
const FSlateBrush * SGraphNodeK2Var::GetShadowBrush(bool bSelected) const
```

AST · строки 372–375

```
374 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.VarNode.ShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.VarNode.Shadow"))
```

<a id="sym-1038509"></a>

## SGraphNodeK2Var::GetDiffHighlightBrushes

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeK2Var.cpp, строка 377 · function

```
void SGraphNodeK2Var::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

AST · строки 377–381

```
379 Записывает в BackgroundOut значение FAppStyle::GetBrush(TEXT("Graph.VarNode.DiffHighlight"))
380 Записывает в ForegroundOut значение FAppStyle::GetBrush(TEXT("Graph.VarNode.DiffHighlightShading"))
```

<a id="sym-1038510"></a>

## SOptionalPinStateView::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 27 · function

```
SOptionalPinStateView::SLATE_BEGIN_ARGS(SOptionalPinStateView)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1038511"></a>

## SOptionalPinStateView::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 28 · prototype

```
SOptionalPinStateView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038512"></a>

## SOptionalPinStateView::OnGenerateWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 34 · prototype

```
TSharedRef<SWidget> SOptionalPinStateView::OnGenerateWidget(TSharedPtr<FOptionalPinOverrideState> InItem)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038524)

Комментарий исходника

```
Generates items for the ComboBox's list
```

<a id="sym-1038513"></a>

## SOptionalPinStateView::GetPinOverrideIcon

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 37 · prototype

```
const FSlateBrush * SOptionalPinStateView::GetPinOverrideIcon(FOptionalPinFromProperty * InPropertyEntry) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038527)

Комментарий исходника

```
Callback for display of the current icon for the pin's status
```

<a id="sym-1038514"></a>

## SOptionalPinStateView::GetPinOverrideIconColor

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 40 · prototype

```
FLinearColor SOptionalPinStateView::GetPinOverrideIconColor(FOptionalPinFromProperty * InPropertyEntry) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038528)

Комментарий исходника

```
Callback for display of the current icon color for the pin's status
```

<a id="sym-1038515"></a>

## SOptionalPinStateView::UpdateOptionalPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 48 · prototype

```
void SOptionalPinStateView::UpdateOptionalPin(UEdGraphPin * InGraphPin,FOptionalPinFromProperty * InPropertyEntry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038529)

Комментарий исходника

```
Updates the optional pin's data with the current selection (cached)

@param InGraphPin			The pin being updated
@param InPropertyEntry		The optional pin data associated with the pin
```

<a id="sym-1038516"></a>

## SOptionalPinStateView::OnOverrideStateSelected

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 58 · prototype

```
void SOptionalPinStateView::OnOverrideStateSelected(TSharedPtr<FOptionalPinOverrideState> InItem,ESelectInfo::Type InSelectInfo,UEdGraphPin * InGraphPin,FOptionalPinFromProperty * InPropertyEntry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038530)

Комментарий исходника

```
Callback after selecting a new item in the ComboBox

@param InItem				Selected item
@param InSelectInfo			Info about the method of selection
@param InGraphPin			The pin being updated
@param InPropertyEntry		The optional pin data associated with the pin
```

<a id="sym-1038517"></a>

## SOptionalPinStateView::OnOverrideStateToggled

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 66 · prototype

```
FReply SOptionalPinStateView::OnOverrideStateToggled(UEdGraphPin * InGraphPin,FOptionalPinFromProperty * InPropertyEntry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038531)

Комментарий исходника

```
Toggle button's selection event.

@param InGraphPin			The pin being updated
@param InPropertyEntry		The optional pin data associated with the pin
```

<a id="sym-1038518"></a>

## SOptionalPinStateView::GetIconForOptionalPinOverrideState

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 76 · prototype

```
void SOptionalPinStateView::GetIconForOptionalPinOverrideState(bool bInIsOverrideEnabled,bool bIsSetValuePinVisible,bool bInIsOverridePinVisible,const FSlateBrush * & OutBrush) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038525)

Комментарий исходника

```
Retrieves the icon for display of the current status of the optional pin

@param bInIsOverrideEnabled		TRUE if the optional pin's override is enabled
@param bInIsSetValuePinVisible	TRUE if the optional pin's value pin is visible
@param bInIsOverridePinVisible	TRUE if the optional pin's override is visible
@param OutBrush					Returns the brush
```

<a id="sym-1038519"></a>

## SOptionalPinStateView::GetIconColorForOptionalPinOverrideState

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 86 · prototype

```
void SOptionalPinStateView::GetIconColorForOptionalPinOverrideState(bool bInIsOverrideEnabled,bool bIsSetValuePinVisible,bool bInIsOverridePinVisible,FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038526)

Комментарий исходника

```
Retrieves the icon's color for display of the current status of the optional pin

@param bInIsOverrideEnabled		TRUE if the optional pin's override is enabled
@param bInIsSetValuePinVisible	TRUE if the optional pin's value pin is visible
@param bInIsOverridePinVisible	TRUE if the optional pin's override is visible
@param OutColor					Returns the color
```

<a id="sym-1038520"></a>

## SOptionalPinStateView::CreateSelectionWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 89 · prototype

```
TSharedRef<SWidget> SOptionalPinStateView::CreateSelectionWidget(UEdGraphPin * InPin,FOptionalPinFromProperty & InPropertyEntry,TSharedPtr<FOptionalPinOverrideState> InInitiallySelectedItem)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038523)

Комментарий исходника

```
Generates the selection widget, either a SComboBox or an SButton, used to select valid states for the pin
```

<a id="sym-1038521"></a>

## SOptionalPinStateView::GetCurrentTooltip

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 92 · prototype

```
FText SOptionalPinStateView::GetCurrentTooltip() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038532)

Комментарий исходника

```
Returns the current tooltip for the status of the pin
```

<a id="sym-1038522"></a>

## SOptionalPinStateView::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 109 · function

```
void SOptionalPinStateView::Construct(const FArguments & InArgs,UEdGraphPin * InPin,FOptionalPinFromProperty & InPropertyEntry)
```

AST · строки 109–179

```
111 Объявляет — UK2Node_MakeStruct* SetFieldsNode = CastChecked<UK2Node_MakeStruct>(InPin->GetOwningNode());
112 Записывает в TargetBlueprint значение SetFieldsNode->GetBlueprint()
114 Объявляет — TArray<TSharedPtr<FOptionalPinOverrideState>> AllListItems;
115 Объявляет — FOptionalPinOverrideState CurrentState(FText::GetEmpty(), FText::GetEmpty(), InPropertyEntry.bIsOverridePinVisible, InPropertyEntry.bIsOverrideEnabled, InPropertyEntry.bIsSetValuePinVisible);
117 Объявляет — TSharedPtr<FOptionalPinOverrideState> NoOverrideNoValue = MakeShareable(new FOptionalPinOverrideState( LOCTEXT("DisableOverride", "Disable Override"), LOCTEXT("DisableOverride_Tooltip", "Disables the override value from being used without modifying the value stored in the struct."), true, false, false));
122 Если (SetFieldsNode->GetClass() != UK2Node_MakeStruct::StaticClass() || ALLOW_DEPRECATED_STATES)
124   Вызывает ListItems.Add(NoOverrideNoValue)
126 Иначе
128   Вызывает AllListItems.Add(NoOverrideNoValue)
130 Вызывает ListItems.Add(MakeShareable(new FOptionalPinOverrideState( LOCTEXT("EnableOverride", "Override"), LOCTEXT("EnableOverride_Tooltip", "Enables the override to use the value currently stored in the struct."), true, true, false)))
134 Вызывает ListItems.Add(MakeShareable(new FOptionalPinOverrideState( LOCTEXT("EnableOverrideSetValue", "Override and Set Value"), LOCTEXT("EnableOverrideSetValue_Tooltip", "Overrides and updates the value in the struct."), true, true, true)))
139 Ветка препроцессора — #if ALLOW_DEPRECATED_STATES == 0
140   Вызывает AllListItems.Append(ListItems)
144 Вызывает AllListItems.Add(MakeShareable(new FOptionalPinOverrideState( LOCTEXT("SetValue", "Set Value"), LOCTEXT("SetValue_Tooltip", "Updates only the value inside the struct without changing whether the override is enabled or not.\nWarning: This setting is no longer a supported workflow and it is advised that you refactor your Blueprint to not use it!"), false, false, true)))
148 Вызывает AllListItems.Add(MakeShareable(new FOptionalPinOverrideState( LOCTEXT("DisableOverrideSetValue", "Disable Override and Set Value"), LOCTEXT("DisableOverrideSetValue_Tooltip", "Disables the override and updates the stored value.\nWarning: This setting is no longer a supported workflow and it is advised that you refactor your Blueprint to not use it!"), true, false, true)))
153 Ветка препроцессора — #if ALLOW_DEPRECATED_STATES
154   Вызывает ListItems.Append(AllListItems)
156 Объявляет — TSharedPtr<FOptionalPinOverrideState> InitiallySelectedItem;
157 Перебор — for (TSharedPtr<FOptionalPinOverrideState> State : AllListItems)
159   Если (CurrentState == *State.Get())
161     Записывает в CurrentSelection значение State
162     Если (ListItems.Find(CurrentSelection) != INDEX_NONE)
164       Записывает в InitiallySelectedItem значение CurrentSelection
166     Выходит из ближайшего цикла или switch — break;
170 Операция — ChildSlot [ SAssignNew(WrapperWidget, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateSelectionWidget(InPin, InPropertyEntry, InitiallySelectedItem) ] ]
```

<a id="sym-1038523"></a>

## SOptionalPinStateView::CreateSelectionWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 181 · function

```
TSharedRef<SWidget> SOptionalPinStateView::CreateSelectionWidget(UEdGraphPin * InPin,FOptionalPinFromProperty & InPropertyEntry,TSharedPtr<FOptionalPinOverrideState> InInitiallySelectedItem)
```

AST · строки 181–222

```
183 Если (ListItems.Num() > 2 || ListItems.Find(InInitiallySelectedItem) == INDEX_NONE)
185   Возвращает SNew(SComboBox<TSharedPtr<FOptionalPinOverrideState>>) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .OptionsSource(&ListItems) .InitiallySelectedItem(InInitiallySelectedItem) .OnGenerateWidget(this, &SOptionalPinStateView::OnGenerateWidget) .OnSelectionChanged(this, &SOptionalPinStateView::OnOverrideStateSelected, InPin, &InPropertyEntry) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(this, &SOptionalPinStateView::GetPinOverrideIconColor, &InPropertyEntry) [ SNew(SImage) .Image(this, &SOptionalPinStateView::GetPinOverrideIcon, &InPropertyEntry) .ToolTipText(this, &SOptionalPinStateView::GetCurrentTooltip) ] ]
206 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SOptionalPinStateView::OnOverrideStateToggled, InPin, &InPropertyEntry) .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(this, &SOptionalPinStateView::GetPinOverrideIconColor, &InPropertyEntry) [ SNew(SImage) .Image(this, &SOptionalPinStateView::GetPinOverrideIcon, &InPropertyEntry) .ToolTipText(this, &SOptionalPinStateView::GetCurrentTooltip) ] ]
```

<a id="sym-1038524"></a>

## SOptionalPinStateView::OnGenerateWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 224 · function

```
TSharedRef<SWidget> SOptionalPinStateView::OnGenerateWidget(TSharedPtr<FOptionalPinOverrideState> InItem)
```

AST · строки 224–254

```
226 Объявляет — const FSlateBrush* Brush = nullptr;
227 Объявляет — FLinearColor Color = FColor(64, 64, 64).ReinterpretAsLinear();
228 Вызывает GetIconForOptionalPinOverrideState(InItem->bIsOverrideEnabled, InItem->bIsValuePinVisible, InItem->bIsOverridePinVisible, Brush)
229 Вызывает GetIconColorForOptionalPinOverrideState(InItem->bIsOverrideEnabled, InItem->bIsValuePinVisible, InItem->bIsOverridePinVisible, Color)
230 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(Color) [ SNew(SImage) .Image(Brush) .ToolTipText(InItem->TooltipText) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(InItem->DisplayText) .ToolTipText(InItem->TooltipText) ]
```

<a id="sym-1038525"></a>

## SOptionalPinStateView::GetIconForOptionalPinOverrideState

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 256 · function

```
void SOptionalPinStateView::GetIconForOptionalPinOverrideState(bool bInIsOverrideEnabled,bool bIsSetValuePinVisible,bool bInIsOverridePinVisible,const FSlateBrush * & OutBrush) const
```

AST · строки 256–272

```
258 Объявляет — const FSlateBrush* Brush = nullptr;
259 Если (!bInIsOverridePinVisible || (bInIsOverridePinVisible && !bInIsOverrideEnabled && bIsSetValuePinVisible))
261   Записывает в Brush значение FAppStyle::GetBrush("Icons.Warning")
263 Иначе
263   Если (!bInIsOverrideEnabled && !bIsSetValuePinVisible)
265     Записывает в Brush значение FAppStyle::GetBrush("Kismet.VariableList.HideForInstance")
267   Иначе
269     Записывает в Brush значение FAppStyle::GetBrush("Kismet.VariableList.ExposeForInstance")
271 Записывает в OutBrush значение Brush
```

<a id="sym-1038526"></a>

## SOptionalPinStateView::GetIconColorForOptionalPinOverrideState

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 274 · function

```
void SOptionalPinStateView::GetIconColorForOptionalPinOverrideState(bool bInIsOverrideEnabled,bool bIsSetValuePinVisible,bool bInIsOverridePinVisible,FLinearColor & OutColor) const
```

AST · строки 274–296

```
276 Объявляет — FLinearColor Color = FColor(64, 64, 64).ReinterpretAsLinear();
277 Если (!bInIsOverridePinVisible || (bInIsOverridePinVisible && !bInIsOverrideEnabled && bIsSetValuePinVisible))
279   Записывает в Color значение FLinearColor::White
281 Иначе
281   Если (!bInIsOverrideEnabled && !bIsSetValuePinVisible)
284   Иначе
286     Если (bInIsOverrideEnabled && !bIsSetValuePinVisible)
288       Записывает в Color значение FColor(215, 219, 119).ReinterpretAsLinear()
290     Иначе
292       Записывает в Color значение FColor(130, 219, 119).ReinterpretAsLinear()
295 Записывает в OutColor значение Color
```

<a id="sym-1038527"></a>

## SOptionalPinStateView::GetPinOverrideIcon

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 298 · function

```
const FSlateBrush * SOptionalPinStateView::GetPinOverrideIcon(FOptionalPinFromProperty * InPropertyEntry) const
```

AST · строки 298–303

```
300 Объявляет — const FSlateBrush* Brush = nullptr;
301 Вызывает GetIconForOptionalPinOverrideState(InPropertyEntry->bIsOverrideEnabled, InPropertyEntry->bIsSetValuePinVisible, InPropertyEntry->bIsOverridePinVisible, Brush)
302 Возвращает Brush
```

<a id="sym-1038528"></a>

## SOptionalPinStateView::GetPinOverrideIconColor

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 305 · function

```
FLinearColor SOptionalPinStateView::GetPinOverrideIconColor(FOptionalPinFromProperty * InPropertyEntry) const
```

AST · строки 305–310

```
307 Объявляет — FLinearColor Color = FColor(64, 64, 64).ReinterpretAsLinear();
308 Вызывает GetIconColorForOptionalPinOverrideState(InPropertyEntry->bIsOverrideEnabled, InPropertyEntry->bIsSetValuePinVisible, InPropertyEntry->bIsOverridePinVisible, Color)
309 Возвращает Color
```

<a id="sym-1038529"></a>

## SOptionalPinStateView::UpdateOptionalPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 312 · function

```
void SOptionalPinStateView::UpdateOptionalPin(UEdGraphPin * InGraphPin,FOptionalPinFromProperty * InPropertyEntry)
```

AST · строки 312–320

```
314 Записывает в InGraphPin->bNotConnectable значение !CurrentSelection->bIsValuePinVisible
315 Записывает в InPropertyEntry->bIsOverrideEnabled значение CurrentSelection->bIsOverrideEnabled
316 Записывает в InPropertyEntry->bIsSetValuePinVisible значение CurrentSelection->bIsValuePinVisible
317 Записывает в InPropertyEntry->bIsOverridePinVisible значение CurrentSelection->bIsOverridePinVisible
318 Записывает в InGraphPin->bDefaultValueIsIgnored значение !InPropertyEntry->bIsSetValuePinVisible
319 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(TargetBlueprint)
```

<a id="sym-1038530"></a>

## SOptionalPinStateView::OnOverrideStateSelected

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 322 · function

```
void SOptionalPinStateView::OnOverrideStateSelected(TSharedPtr<FOptionalPinOverrideState> InItem,ESelectInfo::Type InSelectInfo,UEdGraphPin * InGraphPin,FOptionalPinFromProperty * InPropertyEntry)
```

AST · строки 322–338

```
324 Если (InItem.IsValid())
326   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PinOverrideStateChanged", "Pin Override State Changed"));
327   Вызывает InGraphPin->GetOwningNode()->Modify()
328   Вызывает InGraphPin->Modify()
330   Записывает в CurrentSelection значение InItem
331   Вызывает UpdateOptionalPin(InGraphPin, InPropertyEntry)
333   Если (ListItems.Num() == 2 && ListItems.Find(CurrentSelection) != INDEX_NONE)
335     Вызывает WrapperWidget.Pin()->SetContent(CreateSelectionWidget(InGraphPin, *InPropertyEntry, CurrentSelection))
```

<a id="sym-1038531"></a>

## SOptionalPinStateView::OnOverrideStateToggled

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 340 · function

```
FReply SOptionalPinStateView::OnOverrideStateToggled(UEdGraphPin * InGraphPin,FOptionalPinFromProperty * InPropertyEntry)
```

AST · строки 340–357

```
342 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PinOverrideStateChanged", "Pin Override State Changed"));
343 Вызывает InGraphPin->GetOwningNode()->Modify()
344 Вызывает InGraphPin->Modify()
346 Если (CurrentSelection == ListItems[0])
348   Записывает в CurrentSelection значение ListItems[1]
350 Иначе
352   Записывает в CurrentSelection значение ListItems[0]
355 Вызывает UpdateOptionalPin(InGraphPin, InPropertyEntry)
356 Возвращает FReply::Handled()
```

<a id="sym-1038532"></a>

## SOptionalPinStateView::GetCurrentTooltip

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 359 · function

```
FText SOptionalPinStateView::GetCurrentTooltip() const
```

AST · строки 359–366

```
361 Если (CurrentSelection.IsValid())
363   Возвращает CurrentSelection->TooltipText
365 Возвращает FText::GetEmpty()
```

<a id="sym-1038533"></a>

## SGraphNodeMakeStruct::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 371 · function

```
void SGraphNodeMakeStruct::Construct(const FArguments & InArgs,UK2Node_MakeStruct * InNode)
```

AST · строки 371–377

```
373 Записывает в GraphNode значение InNode
375 Вызывает SetCursor( EMouseCursor::CardinalCross )
376 Вызывает UpdateGraphNode()
```

<a id="sym-1038534"></a>

## SGraphNodeMakeStruct::CreatePinWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 379 · function

```
TSharedPtr<SGraphPin> SGraphNodeMakeStruct::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 379–423

```
381 Объявляет — UK2Node_MakeStruct* SetFieldsNode = CastChecked<UK2Node_MakeStruct>(GetNodeObj());
382 Объявляет — TSharedPtr<SGraphPin> ResultPin = FNodeFactory::CreatePinWidget(Pin);
384 Если (!Pin->PinType.bIsReference && Pin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec && Pin->Direction != EGPD_Output)
387   Объявляет — FOptionalPinFromProperty* BoundPropertyEntryPtr = SetFieldsNode->ShowPinForProperties.FindByPredicate([Pin](const FOptionalPinFromProperty& PropertyEntry) { return PropertyEntry.bHasOverridePin && PropertyEntry.PropertyName == Pin->PinName; });
392   Если (BoundPropertyEntryPtr)
394     Объявляет — FOptionalPinFromProperty& PropertyEntry = *BoundPropertyEntryPtr;
397     Объявляет — const FProperty* BoundProperty = FindFProperty<FProperty>(SetFieldsNode->StructType, Pin->PinName);
398     Вызывает check(BoundProperty)
401     Если (const FBoolProperty* OverrideProperty = SetFieldsNode->GetOverrideConditionForProperty(BoundProperty))
403       Объявляет — TWeakPtr<SHorizontalBox> HorizontalPin = ResultPin->GetFullPinHorizontalRowWidget();
404       Если (HorizontalPin.IsValid())
407         Объявляет — TAttribute<bool> IsEditableAttribute;
408         Объявляет — TAttribute<bool>::FGetter IsEditableGetter;
409         Вызывает IsEditableGetter.BindSP(this, &SGraphNodeMakeStruct::IsPinEnabled, &PropertyEntry)
410         Вызывает IsEditableAttribute.Bind(IsEditableGetter)
411         Вызывает ResultPin->SetIsEditable(IsEditableAttribute)
413         Операция — HorizontalPin.Pin()->InsertSlot(1) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SOptionalPinStateView, Pin, PropertyEntry) ]
422 Возвращает ResultPin
```

<a id="sym-1038535"></a>

## SGraphNodeMakeStruct::CreatePinWidget::__anon11d074610102

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 388 · function

```
SGraphNodeMakeStruct::CreatePinWidget::__anon11d074610102(const FOptionalPinFromProperty& PropertyEntry)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [Pin]
389 Возвращает PropertyEntry.bHasOverridePin && PropertyEntry.PropertyName == Pin->PinName
```

<a id="sym-1038536"></a>

## SGraphNodeMakeStruct::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 425 · function

```
void SGraphNodeMakeStruct::CreatePinWidgets()
```

AST · строки 425–437

```
428 Цикл — for (int32 PinIndex = 0; PinIndex < GraphNode->Pins.Num(); ++PinIndex)
430   Объявляет — UEdGraphPin* CurPin = GraphNode->Pins[PinIndex];
432   Если (ShouldPinBeHidden(CurPin))
434     Вызывает AddPin(CreatePinWidget(CurPin).ToSharedRef())
```

<a id="sym-1038537"></a>

## SGraphNodeMakeStruct::IsPinEnabled

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.cpp, строка 439 · function

```
bool SGraphNodeMakeStruct::IsPinEnabled(FOptionalPinFromProperty * InPropertyEntry) const
```

AST · строки 439–442

```
441 Возвращает InPropertyEntry->bIsSetValuePinVisible
```

<a id="sym-1038538"></a>

## FOptionalPinOverrideState::FOptionalPinOverrideState

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 32 · function

```
FOptionalPinOverrideState::FOptionalPinOverrideState(FText InDisplayText,FText InTooltipText,bool bInIsOverridePinVisible,bool bInIsOverrideEnabled,bool bInIsValuePinVisible)
```

AST · строки 32–38

```
33 Инициализирует — : DisplayText(InDisplayText) , TooltipText(InTooltipText) , bIsOverrideEnabled(bInIsOverrideEnabled) , bIsValuePinVisible(bInIsValuePinVisible) , bIsOverridePinVisible(bInIsOverridePinVisible)
38 Пустое тело функции.
```

<a id="sym-1038539"></a>

## FOptionalPinOverrideState::operator ==

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 40 · function

```
bool FOptionalPinOverrideState::operator ==(const FOptionalPinOverrideState & InOther) const
```

AST · строки 40–43

```
42 Возвращает bIsOverrideEnabled == InOther.bIsOverrideEnabled && bIsValuePinVisible == InOther.bIsValuePinVisible && bIsOverridePinVisible == InOther.bIsOverridePinVisible
```

<a id="sym-1038540"></a>

## SGraphNodeMakeStruct::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 49 · function

```
SGraphNodeMakeStruct::SLATE_BEGIN_ARGS(SGraphNodeMakeStruct)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1038541"></a>

## SGraphNodeMakeStruct::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 50 · prototype

```
SGraphNodeMakeStruct::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038542"></a>

## SGraphNodeMakeStruct::IsPinEnabled

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 55 · prototype

```
bool SGraphNodeMakeStruct::IsPinEnabled(FOptionalPinFromProperty * InPropertyEntry) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038537)

Комментарий исходника

```
Callback for the pin for whether the pin should display as enabled
```

<a id="sym-1038543"></a>

## SGraphNodeMakeStruct::CreatePinWidget

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 58 · prototype

```
TSharedPtr<SGraphPin> SGraphNodeMakeStruct::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038534)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038544"></a>

## SGraphNodeMakeStruct::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeMakeStruct.h, строка 59 · prototype

```
void SGraphNodeMakeStruct::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038536)

<a id="sym-1038545"></a>

## SGraphPinActorBasedBlueprintClass::OnClassPicked

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.cpp, строка 49 · function

```
void SGraphPinActorBasedBlueprintClass::OnClassPicked(UClass * InChosenClass)
```

AST · строки 49–65

```
51 Вызывает AssetPickerAnchor->SetIsOpen(false)
53 Если (InChosenClass && GraphPinObj)
55   Вызывает check(InChosenClass->ClassGeneratedBy)
56   Вызывает check(InChosenClass->IsChildOf(AActor::StaticClass()))
57   Если (const UEdGraphSchema* Schema = GraphPinObj->GetSchema())
59     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeClassPinValue", "Change Class Pin Value"));
60     Вызывает GraphPinObj->Modify()
62     Вызывает Schema->TrySetDefaultObject(*GraphPinObj, InChosenClass->ClassGeneratedBy)
```

<a id="sym-1038546"></a>

## SGraphPinActorBasedBlueprintClass::FActorBasedBlueprintClassFilter::IsClassAllowed

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.cpp, строка 71 · function

```
bool SGraphPinActorBasedBlueprintClass::FActorBasedBlueprintClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 71–80

```
73 Если (NULL != InClass)
75   Объявляет — const bool bGeneratedByBlueprint = NULL != Cast<UBlueprint>(InClass->ClassGeneratedBy);
76   Объявляет — const bool bActorBased = InClass->IsChildOf(AActor::StaticClass());
77   Возвращает bGeneratedByBlueprint && bActorBased
79 Возвращает false
```

<a id="sym-1038547"></a>

## SGraphPinActorBasedBlueprintClass::FActorBasedBlueprintClassFilter::IsUnloadedClassAllowed

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.cpp, строка 82 · function

```
bool SGraphPinActorBasedBlueprintClass::FActorBasedBlueprintClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 82–86

```
84 Объявляет — const bool bActorBased = InUnloadedClassData->IsChildOf(AActor::StaticClass());
85 Возвращает bActorBased
```

<a id="sym-1038548"></a>

## SGraphPinActorBasedBlueprintClass::GetDefaultComboText

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.cpp, строка 91 · function

```
FText SGraphPinActorBasedBlueprintClass::GetDefaultComboText() const
```

Возвращает результат LOCTEXT с аргументами  "DefaultComboText", "Select Blueprint" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает LOCTEXT( "DefaultComboText", "Select Blueprint" )
```

<a id="sym-1038549"></a>

## SGraphPinActorBasedBlueprintClass::GenerateAssetPicker

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.cpp, строка 93 · function

```
TSharedRef<SWidget> SGraphPinActorBasedBlueprintClass::GenerateAssetPicker()
```

AST · строки 93–125

```
95 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
97 Объявляет — FClassViewerInitializationOptions Options;
98 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
99 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::DefaultView
102 Записывает в Options.bShowUnloadedBlueprints значение true
103 Записывает в Options.bShowNoneOption значение true
104 Записывает в Options.bShowObjectRootClass значение false
105 Объявляет — TSharedPtr< FActorBasedBlueprintClassFilter > Filter = MakeShareable(new FActorBasedBlueprintClassFilter);
106 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
108 Возвращает SNew(SBox) .WidthOverride(280.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(500.0f) [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SGraphPinActorBasedBlueprintClass::OnClassPicked)) ] ] ]
```

<a id="sym-1038550"></a>

## SGraphNodeSpawnActor::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.cpp, строка 131 · function

```
void SGraphNodeSpawnActor::CreatePinWidgets()
```

AST · строки 131–154

```
133 Объявляет — UK2Node_SpawnActor* SpawnActorNode = CastChecked<UK2Node_SpawnActor>(GraphNode);
134 Объявляет — UEdGraphPin* BlueprintPin = SpawnActorNode->GetBlueprintPin();
137 Цикл — for (auto PinIt = GraphNode->Pins.CreateConstIterator(); PinIt; ++PinIt)
139   Объявляет — UEdGraphPin* CurrentPin = *PinIt;
140   Если (CurrentPin != BlueprintPin)
142     Вызывает CreateStandardPinWidget(CurrentPin)
147 Если ((BlueprintPin != NULL) && (!BlueprintPin->bHidden || (BlueprintPin->LinkedTo.Num() > 0)))
149   Объявляет — TSharedPtr<SGraphPinActorBasedBlueprintClass> NewPin = SNew(SGraphPinActorBasedBlueprintClass, BlueprintPin);
150   Вызывает check(NewPin.IsValid())
152   Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1038551"></a>

## SGraphNodeSpawnActor::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActor.h, строка 12 · prototype

```
void SGraphNodeSpawnActor::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038550)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038552"></a>

## SGraphPinActorBasedClass::FActorBasedClassFilter::IsClassAllowed

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActorFromClass.cpp, строка 55 · function

```
bool SGraphPinActorBasedClass::FActorBasedClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 55–66

```
57 Если (NULL != InClass)
59   Объявляет — const bool bActorBased = InClass->IsChildOf(AActor::StaticClass());
60   Объявляет — const bool bNotBrushBased = !InClass->IsChildOf(ABrush::StaticClass());
61   Объявляет — const bool bBlueprintType = UEdGraphSchema_K2::IsAllowableBlueprintVariableType(InClass);
62   Объявляет — const bool bNotAbstract = !InClass->HasAnyClassFlags(CLASS_Abstract);
63   Возвращает bActorBased && bNotBrushBased && bBlueprintType && bNotAbstract
65 Возвращает false
```

<a id="sym-1038553"></a>

## SGraphPinActorBasedClass::FActorBasedClassFilter::IsUnloadedClassAllowed

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActorFromClass.cpp, строка 68 · function

```
bool SGraphPinActorBasedClass::FActorBasedClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 68–74

```
70 Объявляет — const bool bActorBased = InUnloadedClassData->IsChildOf(AActor::StaticClass());
71 Объявляет — const bool bNotBrushBased = !InUnloadedClassData->IsChildOf(ABrush::StaticClass());
72 Объявляет — const bool bNotAbstract = !InUnloadedClassData->HasAnyClassFlags(CLASS_Abstract);
73 Возвращает bActorBased && bNotBrushBased && bNotAbstract
```

<a id="sym-1038554"></a>

## SGraphPinActorBasedClass::GenerateAssetPicker

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActorFromClass.cpp, строка 79 · function

```
TSharedRef<SWidget> SGraphPinActorBasedClass::GenerateAssetPicker()
```

AST · строки 79–125

```
81 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
83 Объявляет — FClassViewerInitializationOptions Options;
84 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
85 Записывает в Options.bIsActorsOnly значение true
86 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::DefaultView
87 Записывает в Options.bShowUnloadedBlueprints значение true
88 Записывает в Options.bShowNoneOption значение true
89 Записывает в Options.bShowObjectRootClass значение true
90 Объявляет — TSharedPtr< FActorBasedClassFilter > Filter = MakeShareable(new FActorBasedClassFilter);
91 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
93 Если (UEdGraphPin* LocalGraphPin = GetPinObj())
95   Если (UEdGraphNode* LocalNode = LocalGraphPin->GetOwningNode())
97     Если (UEdGraph* LocalGraph = LocalNode->GetGraph())
99       Объявляет — UObject* GraphOuter = LocalGraph->GetOuter();
100       Если (GraphOuter)
102         Вызывает Options.AdditionalReferencingAssets.Add(FAssetData(GraphOuter))
108 Возвращает SNew(SBox) .WidthOverride(280.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(500.0f) [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SGraphPinActorBasedClass::OnPickedNewClass)) ] ] ]
```

<a id="sym-1038555"></a>

## SGraphNodeSpawnActorFromClass::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActorFromClass.cpp, строка 131 · function

```
void SGraphNodeSpawnActorFromClass::CreatePinWidgets()
```

AST · строки 131–152

```
133 Объявляет — UK2Node_SpawnActorFromClass* SpawnActorNode = CastChecked<UK2Node_SpawnActorFromClass>(GraphNode);
134 Объявляет — UEdGraphPin* ClassPin = SpawnActorNode->GetClassPin();
136 Цикл — for (auto PinIt = GraphNode->Pins.CreateConstIterator(); PinIt; ++PinIt)
138   Объявляет — UEdGraphPin* CurrentPin = *PinIt;
139   Если ((!CurrentPin->bHidden) && (CurrentPin != ClassPin))
141     Объявляет — TSharedPtr<SGraphPin> NewPin = FNodeFactory::CreatePinWidget(CurrentPin);
142     Вызывает check(NewPin.IsValid())
143     Вызывает this->AddPin(NewPin.ToSharedRef())
145   Иначе
145     Если ((ClassPin == CurrentPin) && (!ClassPin->bHidden || (ClassPin->LinkedTo.Num() > 0)))
147       Объявляет — TSharedPtr<SGraphPinActorBasedClass> NewPin = SNew(SGraphPinActorBasedClass, ClassPin);
148       Вызывает check(NewPin.IsValid())
149       Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1038556"></a>

## SGraphNodeSpawnActorFromClass::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSpawnActorFromClass.h, строка 12 · prototype

```
void SGraphNodeSpawnActorFromClass::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038555)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038557"></a>

## SGraphPinSwitchNodeDefaultCaseExec::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 40 · function

```
SGraphPinSwitchNodeDefaultCaseExec::SLATE_BEGIN_ARGS(SGraphPinSwitchNodeDefaultCaseExec)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1038558"></a>

## SGraphPinSwitchNodeDefaultCaseExec::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 41 · function

```
SGraphPinSwitchNodeDefaultCaseExec::SLATE_END_ARGS()
```

Границы Ctags · строки 41–48

```
45 Вызывает SGraphPin::Construct(SGraphPin::FArguments().PinLabelStyle(FName("Graph.Node.DefaultPinName")), InPin)
47 Вызывает CachePinIcons()
```

<a id="sym-1038559"></a>

## SGraphNodeSwitchStatement::Construct

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 54 · function

```
void SGraphNodeSwitchStatement::Construct(const FArguments & InArgs,UK2Node_Switch * InNode)
```

AST · строки 54–61

```
56 Записывает в this->GraphNode значение InNode
58 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
60 Вызывает this->UpdateGraphNode()
```

<a id="sym-1038560"></a>

## SGraphNodeSwitchStatement::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 63 · function

```
void SGraphNodeSwitchStatement::CreatePinWidgets()
```

AST · строки 63–100

```
65 Объявляет — UK2Node_Switch* SwitchNode = CastChecked<UK2Node_Switch>(GraphNode);
66 Объявляет — UEdGraphPin* DefaultPin = SwitchNode->GetDefaultPin();
69 Цикл — for (auto PinIt = GraphNode->Pins.CreateConstIterator(); PinIt; ++PinIt)
71   Объявляет — UEdGraphPin* CurrentPin = *PinIt;
72   Если ((!CurrentPin->bHidden) && (CurrentPin != DefaultPin))
74     Объявляет — TSharedPtr<SGraphPin> NewPin = FNodeFactory::CreatePinWidget(CurrentPin);
75     Вызывает check(NewPin.IsValid())
77     Вызывает this->AddPin(NewPin.ToSharedRef())
82 Если (DefaultPin != NULL)
85   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(1.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.Pin.DefaultPinSeparator")) ]
96   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SGraphPinSwitchNodeDefaultCaseExec, DefaultPin);
98   Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1038561"></a>

## SGraphNodeSwitchStatement::CreateOutputSideAddButton

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 102 · function

```
void SGraphNodeSwitchStatement::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 102–118

```
104 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("SwitchStatementNode", "SwitchStatementNodeAddPinButton", "Add pin"), NSLOCTEXT("SwitchStatementNode", "SwitchStatementNodeAddPinButton_Tooltip", "Add new pin"));
108 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
109 Обновляет AddPinPadding.Top операцией += с 6.0f
111 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-1038562"></a>

## SGraphNodeSwitchStatement::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 120 · function

```
EVisibility SGraphNodeSwitchStatement::IsAddPinButtonVisible() const
```

AST · строки 120–128

```
122 Если (UK2Node_Switch* SwitchNode = CastChecked<UK2Node_Switch>(GraphNode) ; SwitchNode && SwitchNode->SupportsAddPinButton())
125   Возвращает SGraphNode::IsAddPinButtonVisible()
127 Возвращает EVisibility::Collapsed
```

<a id="sym-1038563"></a>

## SGraphNodeSwitchStatement::OnAddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.cpp, строка 130 · function

```
FReply SGraphNodeSwitchStatement::OnAddPin()
```

AST · строки 130–144

```
132 Объявляет — UK2Node_Switch* SwitchNode = CastChecked<UK2Node_Switch>(GraphNode);
134 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("Kismet", "AddExecutionPin", "Add Execution Pin") );
135 Вызывает SwitchNode->Modify()
137 Вызывает SwitchNode->AddPinToSwitchNode()
138 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(SwitchNode->GetBlueprint())
140 Вызывает UpdateGraphNode()
141 Вызывает GraphNode->GetGraph()->NotifyNodeChanged(GraphNode)
143 Возвращает FReply::Handled()
```

<a id="sym-1038564"></a>

## SGraphNodeSwitchStatement::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.h, строка 17 · function

```
SGraphNodeSwitchStatement::SLATE_BEGIN_ARGS(SGraphNodeSwitchStatement)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1038565"></a>

## SGraphNodeSwitchStatement::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.h, строка 18 · prototype

```
SGraphNodeSwitchStatement::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038566"></a>

## SGraphNodeSwitchStatement::CreatePinWidgets

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.h, строка 23 · prototype

```
void SGraphNodeSwitchStatement::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038560)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1038567"></a>

## SGraphNodeSwitchStatement::CreateOutputSideAddButton

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.h, строка 26 · prototype

```
void SGraphNodeSwitchStatement::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038561)

<a id="sym-1038568"></a>

## SGraphNodeSwitchStatement::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.h, строка 27 · prototype

```
EVisibility SGraphNodeSwitchStatement::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038562)

<a id="sym-1038569"></a>

## SGraphNodeSwitchStatement::OnAddPin

Source/Editor/GraphEditor/Private/KismetNodes/SGraphNodeSwitchStatement.h, строка 28 · prototype

```
FReply SGraphNodeSwitchStatement::OnAddPin()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038563)

<a id="sym-1038570"></a>

## SGraphPinBool::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinBool.cpp, строка 17 · function

```
void SGraphPinBool::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 17–20

```
19 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038571"></a>

## SGraphPinBool::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinBool.cpp, строка 22 · function

```
TSharedRef<SWidget> SGraphPinBool::GetDefaultValueWidget()
```

AST · строки 22–29

```
24 Возвращает SNew(SCheckBox) .IsChecked(this, &SGraphPinBool::IsDefaultValueChecked) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnCheckStateChanged(this, &SGraphPinBool::OnDefaultValueCheckBoxChanged) .Visibility( this, &SGraphPin::GetDefaultValueVisibility )
```

<a id="sym-1038572"></a>

## SGraphPinBool::IsDefaultValueChecked

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinBool.cpp, строка 31 · function

```
ECheckBoxState SGraphPinBool::IsDefaultValueChecked() const
```

AST · строки 31–35

```
33 Объявляет — FString CurrentValue = GraphPinObj->GetDefaultAsString();
34 Возвращает CurrentValue.ToBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1038573"></a>

## SGraphPinBool::OnDefaultValueCheckBoxChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinBool.cpp, строка 37 · function

```
void SGraphPinBool::OnDefaultValueCheckBoxChanged(ECheckBoxState InIsChecked)
```

AST · строки 37–52

```
39 Если (GraphPinObj->IsPendingKill())
41   Завершает вызов без значения
44 Объявляет — const FString BoolString = (InIsChecked == ECheckBoxState::Checked) ? TEXT("true") : TEXT("false");
45 Если (GraphPinObj->GetDefaultAsString() != BoolString)
47   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeBoolPinValue", "Change Bool Pin Value" ) );
48   Вызывает GraphPinObj->Modify()
50   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, BoolString)
```

<a id="sym-1038574"></a>

## SGraphPinClass::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 55 · function

```
void SGraphPinClass::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 55–59

```
57 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
58 Записывает в bAllowAbstractClasses значение true
```

<a id="sym-1038575"></a>

## SGraphPinClass::OnClickUse

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 61 · function

```
FReply SGraphPinClass::OnClickUse()
```

AST · строки 61–81

```
63 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
65 Если (GraphPinObj && GraphPinObj->GetSchema())
67   Объявляет — const UClass* PinRequiredParentClass = Cast<const UClass>(GraphPinObj->PinType.PinSubCategoryObject.Get());
68   Вызывает ensure(PinRequiredParentClass)
70   Объявляет — const UClass* SelectedClass = GEditor->GetFirstSelectedClass(PinRequiredParentClass);
71   Если (SelectedClass)
73     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeClassPinValue", "Change Class Pin Value"));
74     Вызывает GraphPinObj->Modify()
76     Вызывает GraphPinObj->GetSchema()->TrySetDefaultObject(*GraphPinObj, const_cast<UClass*>(SelectedClass))
80 Возвращает FReply::Handled()
```

<a id="sym-1038576"></a>

## FGraphPinFilter::IsClassAllowed

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 96 · function

```
bool FGraphPinFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 96–115

```
99 Объявляет — bool Result = (InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed);
100 Если (Result)
102   Вызывает check(InClass != nullptr)
103   Объявляет — const UPackage* ClassPackage = InClass->GetOutermost();
104   Вызывает check(ClassPackage != nullptr)
107   Обновляет Result операцией &= с !ClassPackage->ContainsMap() || ClassPackage == GraphPinOutermostPackage
108   Обновляет Result операцией &= с !InClass->HasAnyClassFlags(CLASS_Hidden | CLASS_HideDropDown)
109   Обновляет Result операцией &= с bAllowAbstractClasses || !InClass->HasAnyClassFlags(CLASS_Abstract)
111   Обновляет Result операцией &= с (RequiredInterface == nullptr || InClass->ImplementsInterface(RequiredInterface))
114 Возвращает Result
```

<a id="sym-1038577"></a>

## FGraphPinFilter::IsUnloadedClassAllowed

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 117 · function

```
bool FGraphPinFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 117–124

```
119 Возвращает (InFilterFuncs->IfInChildOfClassesSet( AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed) && (!InUnloadedClassData->HasAnyClassFlags(CLASS_Hidden | CLASS_HideDropDown)) && (bAllowAbstractClasses || !InUnloadedClassData->HasAnyClassFlags(CLASS_Abstract)) // either there is not a required interface, or our target class DOES implement that interface && (RequiredInterface == nullptr || InUnloadedClassData->ImplementsInterface(RequiredInterface))
```

<a id="sym-1038578"></a>

## SGraphPinClass::GenerateAssetPicker

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 127 · function

```
TSharedRef<SWidget> SGraphPinClass::GenerateAssetPicker()
```

AST · строки 127–204

```
129 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
132 Объявляет — FClassViewerInitializationOptions Options;
133 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
134 Записывает в Options.bShowNoneOption значение true
135 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
138 Объявляет — const UClass* PinRequiredParentClass = Cast<const UClass>(GraphPinObj->PinType.PinSubCategoryObject.Get());
139 Вызывает ensure(PinRequiredParentClass)
140 Если (PinRequiredParentClass == NULL)
142   Записывает в PinRequiredParentClass значение UObject::StaticClass()
146 Объявляет — const FString ShowDisplayNamesString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FBlueprintMetadata::MD_ShowDisplayNames);
147 Если (!ShowDisplayNamesString.IsEmpty() && ShowDisplayNamesString.ToBool() == true)
149   Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
152 Объявляет — TSharedPtr<FGraphPinFilter> Filter = MakeShareable(new FGraphPinFilter);
153 Записывает в Filter->bAllowAbstractClasses значение bAllowAbstractClasses
155 Объявляет — FString AllowedClassesString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FBlueprintMetadata::MD_AllowedClasses);
156 Если (!AllowedClassesString.IsEmpty())
158   Вызывает Filter->AllowedChildrenOfClasses.Append(PropertyCustomizationHelpers::GetClassesFromMetadataString(AllowedClassesString))
162 Объявляет — FString AllowAbstractString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FBlueprintMetadata::MD_AllowAbstractClasses);
165 Если (!AllowAbstractString.IsEmpty())
167   Записывает в Filter->bAllowAbstractClasses значение AllowAbstractString.ToBool()
170 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
172 Если (Filter->AllowedChildrenOfClasses.Num() == 0)
174   Вызывает Filter->AllowedChildrenOfClasses.Add(PinRequiredParentClass)
177 Записывает в Filter->GraphPinOutermostPackage значение GraphPinObj->GetOuter()->GetOutermost()
179 Если (UEdGraphNode* ParentNode = GraphPinObj->GetOwningNode())
181   Объявляет — FString PossibleInterface = ParentNode->GetPinMetaData(GraphPinObj->PinName, TEXT("MustImplement"));
182   Если (!PossibleInterface.IsEmpty())
184     Записывает в Filter->RequiredInterface значение UClass::TryFindTypeSlow<UClass>(PossibleInterface)
188 Возвращает SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500.0f) [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SGraphPinClass::OnPickedNewClass)) ] ] ]
```

<a id="sym-1038579"></a>

## SGraphPinClass::GetOnUseButtonDelegate

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 206 · function

```
FOnClicked SGraphPinClass::GetOnUseButtonDelegate()
```

Возвращает результат FOnClicked::CreateSP с аргументами  this, &SGraphPinClass::OnClickUse . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает FOnClicked::CreateSP( this, &SGraphPinClass::OnClickUse )
```

<a id="sym-1038580"></a>

## SGraphPinClass::OnPickedNewClass

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 211 · function

```
void SGraphPinClass::OnPickedNewClass(UClass * ChosenClass)
```

AST · строки 211–232

```
213 Если (GraphPinObj->IsPendingKill())
215   Завершает вызов без значения
218 Объявляет — FString NewPath;
219 Если (ChosenClass)
221   Записывает в NewPath значение ChosenClass->GetPathName()
224 Если (GraphPinObj->GetDefaultAsString() != NewPath)
226   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeClassPinValue", "Change Class Pin Value" ) );
227   Вызывает GraphPinObj->Modify()
229   Вызывает AssetPickerAnchor->SetIsOpen(false)
230   Вызывает GraphPinObj->GetSchema()->TrySetDefaultObject(*GraphPinObj, ChosenClass)
```

<a id="sym-1038581"></a>

## SGraphPinClass::GetDefaultComboText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 234 · function

```
FText SGraphPinClass::GetDefaultComboText() const
```

Возвращает результат LOCTEXT с аргументами  "DefaultComboText", "Select Class" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает LOCTEXT( "DefaultComboText", "Select Class" )
```

<a id="sym-1038582"></a>

## SGraphPinClass::GetAssetData

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinClass.cpp, строка 239 · function

```
const FAssetData & SGraphPinClass::GetAssetData(bool bRuntimePath) const
```

Границы Ctags · строки 239–287

```
241 Если (bRuntimePath)
244   Возвращает SGraphPinObject::GetAssetData(bRuntimePath)
247 Объявляет — FString CachedRuntimePath = CachedEditorAssetData.GetObjectPathString() + TEXT("_C");
249 Если (GraphPinObj->DefaultObject)
251   Если (!GraphPinObj->DefaultObject->GetPathName().Equals(CachedRuntimePath, ESearchCase::CaseSensitive))
254     Записывает в CachedEditorAssetData значение FAssetData(GraphPinObj->DefaultObject, false)
257 Иначе
257   Если (!GraphPinObj->DefaultValue.IsEmpty())
259     Если (!GraphPinObj->DefaultValue.Equals(CachedRuntimePath, ESearchCase::CaseSensitive))
261       Объявляет — FString EditorPath = GraphPinObj->DefaultValue;
262       Вызывает EditorPath.RemoveFromEnd(TEXT("_C"))
263       Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
265       Записывает в CachedEditorAssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(EditorPath))
267       Если (!CachedEditorAssetData.IsValid())
269         Объявляет — FString PackageName = FPackageName::ObjectPathToPackageName(EditorPath);
270         Объявляет — FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
271         Объявляет — FString ObjectName = FPackageName::ObjectPathToObjectName(EditorPath);
274         Записывает в CachedEditorAssetData значение FAssetData(FName(*PackageName), FName(*PackagePath), FName(*ObjectName), UObject::StaticClass()->GetClassPathName())
278   Иначе
280     Если (CachedEditorAssetData.IsValid())
282       Записывает в CachedEditorAssetData значение FAssetData()
286 Возвращает CachedEditorAssetData
```

<a id="sym-1038583"></a>

## SGraphPinCollisionProfile::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 24 · function

```
void SGraphPinCollisionProfile::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 24–27

```
26 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038584"></a>

## SGraphPinCollisionProfile::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 30 · function

```
TSharedRef<SWidget> SGraphPinCollisionProfile::GetDefaultValueWidget()
```

AST · строки 30–48

```
32 Вызывает UCollisionProfile::GetProfileNames(NameList)
34 Объявляет — TSharedPtr<FName> InitialSelectedName = GetSelectedName();
35 Если (InitialSelectedName.IsValid())
37   Вызывает SetPropertyWithName(*InitialSelectedName.Get())
40 Возвращает SAssignNew(NameComboBox, SNameComboBox) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&NameList) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .InitiallySelectedItem(InitialSelectedName) .OnSelectionChanged(this, &SGraphPinCollisionProfile::OnSelectionChanged) .OnComboBoxOpening(this, &SGraphPinCollisionProfile::OnComboBoxOpening) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-1038585"></a>

## SGraphPinCollisionProfile::OnSelectionChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 51 · function

```
void SGraphPinCollisionProfile::OnSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo)
```

AST · строки 51–57

```
53 Если (NameItem.IsValid())
55   Вызывает SetPropertyWithName(*NameItem)
```

<a id="sym-1038586"></a>

## SGraphPinCollisionProfile::OnComboBoxOpening

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 60 · function

```
void SGraphPinCollisionProfile::OnComboBoxOpening()
```

AST · строки 60–68

```
62 Объявляет — TSharedPtr<FName> SelectedName = GetSelectedName();
63 Если (SelectedName.IsValid())
65   Вызывает check(NameComboBox.IsValid())
66   Вызывает NameComboBox->SetSelectedItem(SelectedName)
```

<a id="sym-1038587"></a>

## SGraphPinCollisionProfile::GetSelectedName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 71 · function

```
TSharedPtr<FName> SGraphPinCollisionProfile::GetSelectedName() const
```

AST · строки 71–91

```
73 Объявляет — int32 NameCount = NameList.Num();
74 Если (NameCount <= 0)
76   Возвращает NULL
79 Объявляет — FName Name;
80 Вызывает GetPropertyAsName(Name)
82 Цикл — for (int32 NameIndex = 0; NameIndex < NameCount; ++NameIndex)
84   Если (Name == *NameList[NameIndex].Get())
86     Возвращает NameList[NameIndex]
90 Возвращает NameList[0]
```

<a id="sym-1038588"></a>

## SGraphPinCollisionProfile::SetPropertyWithName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 94 · function

```
void SGraphPinCollisionProfile::SetPropertyWithName(const FName & Name)
```

AST · строки 94–113

```
96 Вызывает check(GraphPinObj)
97 Вызывает check(GraphPinObj->PinType.PinSubCategoryObject == FCollisionProfileName::StaticStruct())
99 Объявляет — FString PinString = TEXT("(Name=\"");
100 Обновляет PinString операцией += с *Name.ToString()
101 Обновляет PinString операцией += с TEXT("\")")
103 Если (GraphPinObj->GetDefaultAsString() != PinString)
105   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeCollisionProfilePinValue", "Change Collision Profile Pin Value" ) );
106   Вызывает GraphPinObj->Modify()
108   Если (PinString != GraphPinObj->GetDefaultAsString())
110     Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, PinString)
```

<a id="sym-1038589"></a>

## SGraphPinCollisionProfile::GetPropertyAsName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.cpp, строка 116 · function

```
void SGraphPinCollisionProfile::GetPropertyAsName(FName & OutName) const
```

AST · строки 116–149

```
118 Вызывает check(GraphPinObj)
119 Вызывает check(GraphPinObj->PinType.PinSubCategoryObject == FCollisionProfileName::StaticStruct())
121 Объявляет — FString PinString = GraphPinObj->GetDefaultAsString();
123 Если (PinString.StartsWith(TEXT("("), ESearchCase::CaseSensitive) && PinString.EndsWith(TEXT(")"), ESearchCase::CaseSensitive))
125   Вызывает PinString.LeftChopInline(1, EAllowShrinking::No)
126   Вызывает PinString.RightChopInline(1, EAllowShrinking::No)
127   Вызывает PinString.Split(TEXT("="), nullptr, &PinString, ESearchCase::CaseSensitive)
129   Если (PinString.StartsWith(TEXT("\""), ESearchCase::CaseSensitive) && PinString.EndsWith(TEXT("\""), ESearchCase::CaseSensitive))
131     Вызывает PinString.LeftChopInline(1, EAllowShrinking::No)
132     Вызывает PinString.RightChopInline(1, EAllowShrinking::No)
136 Если (!PinString.IsEmpty())
138   Записывает в OutName значение *PinString
140   Объявляет — UCollisionProfile* CollisionProfile = UCollisionProfile::Get();
141   Вызывает check(CollisionProfile)
143   Объявляет — const FName* RedirectName = CollisionProfile->LookForProfileRedirect(OutName);
144   Если (RedirectName)
146     Записывает в OutName значение *RedirectName
```

<a id="sym-1038590"></a>

## SGraphPinCollisionProfile::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 23 · function

```
SGraphPinCollisionProfile::SLATE_BEGIN_ARGS(SGraphPinCollisionProfile)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1038591"></a>

## SGraphPinCollisionProfile::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 24 · prototype

```
SGraphPinCollisionProfile::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038592"></a>

## SGraphPinCollisionProfile::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 30 · prototype

```
TSharedRef<SWidget> SGraphPinCollisionProfile::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038584)

<a id="sym-1038593"></a>

## SGraphPinCollisionProfile::OnSelectionChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 32 · prototype

```
void SGraphPinCollisionProfile::OnSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038585)

<a id="sym-1038594"></a>

## SGraphPinCollisionProfile::OnComboBoxOpening

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 33 · prototype

```
void SGraphPinCollisionProfile::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038586)

<a id="sym-1038595"></a>

## SGraphPinCollisionProfile::GetSelectedName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 35 · prototype

```
TSharedPtr<FName> SGraphPinCollisionProfile::GetSelectedName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038587)

<a id="sym-1038596"></a>

## SGraphPinCollisionProfile::SetPropertyWithName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 37 · prototype

```
void SGraphPinCollisionProfile::SetPropertyWithName(const FName & Name)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038588)

<a id="sym-1038597"></a>

## SGraphPinCollisionProfile::GetPropertyAsName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinCollisionProfile.h, строка 38 · prototype

```
void SGraphPinCollisionProfile::GetPropertyAsName(FName & OutName) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038589)

<a id="sym-1038598"></a>

## SGraphPinColor::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinColor.cpp, строка 32 · function

```
void SGraphPinColor::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 32–35

```
34 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038599"></a>

## SGraphPinColor::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinColor.cpp, строка 37 · function

```
TSharedRef<SWidget> SGraphPinColor::GetDefaultValueWidget()
```

AST · строки 37–55

```
39 Возвращает SAssignNew(DefaultValueWidget, SBorder) .BorderImage( FAppStyle::GetBrush("FilledBorder") ) .Visibility( this, &SGraphPin::GetDefaultValueVisibility ) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Padding(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SColorBlock ) .Color( this, &SGraphPinColor::GetColor ) .ShowBackgroundForAlpha(true) .OnMouseButtonDown( this, &SGraphPinColor::OnColorBoxClicked ) ] ]
```

<a id="sym-1038600"></a>

## SGraphPinColor::OnColorBoxClicked

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinColor.cpp, строка 57 · function

```
FReply SGraphPinColor::OnColorBoxClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 57–77

```
59 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
61   Объявляет — FColorPickerArgs PickerArgs;
62   Записывает в PickerArgs.bIsModal значение true
63   Записывает в PickerArgs.ParentWidget значение DefaultValueWidget
64   Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
65   Записывает в PickerArgs.InitialColor значение GetColor()
66   Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SGraphPinColor::OnColorCommitted)
67   Записывает в PickerArgs.bUseAlpha значение true
69   Вызывает OpenColorPicker(PickerArgs)
71   Возвращает FReply::Handled()
73 Иначе
75   Возвращает FReply::Unhandled()
```

<a id="sym-1038601"></a>

## SGraphPinColor::GetColor

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinColor.cpp, строка 79 · function

```
FLinearColor SGraphPinColor::GetColor() const
```

AST · строки 79–90

```
81 Объявляет — FString ColorString = GraphPinObj->GetDefaultAsString();
82 Объявляет — FLinearColor PinColor;
85 Если (!PinColor.InitFromString(ColorString))
87   Записывает в PinColor значение FLinearColor::Black
89 Возвращает PinColor
```

<a id="sym-1038602"></a>

## SGraphPinColor::OnColorCommitted

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinColor.cpp, строка 92 · function

```
void SGraphPinColor::OnColorCommitted(FLinearColor InColor)
```

AST · строки 92–114

```
94 Если (GraphPinObj->IsPendingKill())
96   Завершает вызов без значения
100 Объявляет — FString ColorString = InColor.ToString();
102 Если (GraphPinObj->GetDefaultAsString() != ColorString)
104   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeColorPinValue", "Change Color Pin Value" ) );
105   Вызывает GraphPinObj->Modify()
107   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ColorString)
109   Если (OwnerNodePtr.IsValid())
111     Вызывает OwnerNodePtr.Pin()->UpdateGraphNode()
```

<a id="sym-1038603"></a>

## SGraphPinDataTableRowName::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinDataTableRowName.cpp, строка 13 · function

```
void SGraphPinDataTableRowName::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj,class UDataTable * InDataTable)
```

AST · строки 13–18

```
15 Записывает в DataTable значение InDataTable
16 Вызывает RefreshNameList()
17 Вызывает SGraphPinNameList::Construct(SGraphPinNameList::FArguments(), InGraphPinObj, NameList)
```

<a id="sym-1038604"></a>

## SGraphPinDataTableRowName::SGraphPinDataTableRowName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinDataTableRowName.cpp, строка 20 · function

```
SGraphPinDataTableRowName::SGraphPinDataTableRowName()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1038605"></a>

## SGraphPinDataTableRowName::~SGraphPinDataTableRowName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinDataTableRowName.cpp, строка 24 · function

```
SGraphPinDataTableRowName::~SGraphPinDataTableRowName()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1038606"></a>

## SGraphPinDataTableRowName::PreChange

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinDataTableRowName.cpp, строка 28 · function

```
void SGraphPinDataTableRowName::PreChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1038607"></a>

## SGraphPinDataTableRowName::PostChange

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinDataTableRowName.cpp, строка 32 · function

```
void SGraphPinDataTableRowName::PostChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

AST · строки 32–38

```
34 Если (Changed && (Changed == DataTable.Get()) && (FDataTableEditorUtils::EDataTableChangeInfo::RowList == Info))
36   Вызывает RefreshNameList()
```

<a id="sym-1038608"></a>

## SGraphPinDataTableRowName::RefreshNameList

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinDataTableRowName.cpp, строка 40 · function

```
void SGraphPinDataTableRowName::RefreshNameList()
```

AST · строки 40–52

```
42 Вызывает NameList.Empty()
43 Если (DataTable.IsValid())
45   Объявляет — auto Names = DataTable->GetRowNames();
46   Перебор — for (auto Name : Names)
48     Объявляет — TSharedPtr<FName> RowNameItem = MakeShareable(new FName(Name));
49     Вызывает NameList.Add(RowNameItem)
```

<a id="sym-1038609"></a>

## SPinComboBox::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 44 · function

```
void SPinComboBox::Construct(const FArguments & InArgs)
```

AST · строки 44–87

```
46 Записывает в ComboItemList значение InArgs._ComboItemList.Get()
47 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
48 Записывает в VisibleText значение InArgs._VisibleText
49 Записывает в OnGetDisplayName значение InArgs._OnGetDisplayName
50 Записывает в OnGetTooltip значение InArgs._OnGetTooltip
52 Операция — this->ChildSlot [ SAssignNew( ComboButton, SComboButton ) .ContentPadding(3.0f) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ // Wrap in configurable box to restrain height/width of menu SNew(SBox) .MinDesiredWidth(150.0f) [ SNew( STextBlock ).ToolTipText(NSLOCTEXT("PinComboBox", "ToolTip", "Select enum values from the list")) .Text( this, &SPinComboBox::OnGetVisibleTextInternal ) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) ] ] .MenuContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0.0f) // No padding here so that the inner box controls matching width with padding [ SNew(SBox) .MaxDesiredHeight(450.0f) .MinDesiredWidth(this, &SPinComboBox::GetMenuDesiredWidth) .Padding(3.0f, 6.0f) [ SAssignNew( ComboList, SComboList ) .ListItemsSource( &ComboItemList ) .OnGenerateRow( this, &SPinComboBox::OnGenerateComboWidget ) .OnSelectionChanged( this, &SPinComboBox::OnSelectionChangedInternal ) ] ] ] ]
```

<a id="sym-1038610"></a>

## SPinComboBox::GetMenuDesiredWidth

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 89 · function

```
FOptionalSize SPinComboBox::GetMenuDesiredWidth() const
```

AST · строки 89–96

```
91 Если (ComboButton)
93   Возвращает ComboButton->GetDesiredSize().X
95 Возвращает FOptionalSize(150.0f)
```

<a id="sym-1038611"></a>

## SPinComboBox::RemoveItemByIndex

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 98 · function

```
void SPinComboBox::RemoveItemByIndex(int32 InIndexToRemove)
```

AST · строки 98–108

```
100 Цикл — for(int32 Index=0;Index<ComboItemList.Num();Index++)
102   Если (*ComboItemList[Index] == InIndexToRemove)
104     Вызывает ComboItemList.RemoveAt(Index)
105     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1038612"></a>

## SPinComboBox::OnSelectionChangedInternal

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 111 · function

```
void SPinComboBox::OnSelectionChangedInternal(TSharedPtr<int32> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 111–121

```
113 Если (CurrentSelection.Pin() != NewSelection)
115   Записывает в CurrentSelection значение NewSelection
117   Вызывает ComboButton->SetIsOpen( false )
119   Вызывает OnSelectionChanged.ExecuteIfBound( NewSelection, SelectInfo )
```

<a id="sym-1038613"></a>

## SPinComboBox::OnGenerateComboWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 124 · function

```
TSharedRef<ITableRow> SPinComboBox::OnGenerateComboWidget(TSharedPtr<int32> InComboIndex,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 124–141

```
126 Объявляет — int32 RowIndex = *InComboIndex;
128 Возвращает SNew(STableRow< TSharedPtr<int32> >, OwnerTable) [ SNew(SBox) .MinDesiredWidth(150.0f) .Padding(8.0f, 3.0f) [ SNew(STextBlock) .Text( this, &SPinComboBox::GetRowString, RowIndex ) .ToolTipText( this, &SPinComboBox::GetRowTooltip, RowIndex ) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) ] ]
```

<a id="sym-1038614"></a>

## SGraphPinEnum::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 143 · function

```
void SGraphPinEnum::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 143–147

```
145 Записывает в ValidEnumValues значение InArgs._ValidEnumValues
146 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038615"></a>

## SGraphPinEnum::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 149 · function

```
TSharedRef<SWidget> SGraphPinEnum::GetDefaultValueWidget()
```

AST · строки 149–164

```
152 Объявляет — TArray< TSharedPtr<int32> > ComboItems;
153 Вызывает GenerateComboBoxIndexes( ComboItems )
156 Возвращает SAssignNew(ComboBox, SPinComboBox) .ComboItemList( ComboItems ) .VisibleText( this, &SGraphPinEnum::OnGetText ) .OnSelectionChanged( this, &SGraphPinEnum::ComboBoxSelectionChanged ) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Visibility( this, &SGraphPin::GetDefaultValueVisibility ) .OnGetDisplayName(this, &SGraphPinEnum::OnGetFriendlyName) .OnGetTooltip(this, &SGraphPinEnum::OnGetTooltip)
```

<a id="sym-1038616"></a>

## SGraphPinEnum::OnGetFriendlyName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 166 · function

```
FText SGraphPinEnum::OnGetFriendlyName(int32 EnumIndex)
```

AST · строки 166–180

```
168 Если (GraphPinObj->IsPendingKill())
170   Возвращает FText()
173 Объявляет — UEnum* EnumPtr = Cast<UEnum>(GraphPinObj->PinType.PinSubCategoryObject.Get());
175 Вызывает check(EnumPtr)
176 Вызывает check(EnumIndex < EnumPtr->NumEnums())
178 Объявляет — FText EnumValueName = EnumPtr->GetDisplayNameTextByIndex(EnumIndex);
179 Возвращает EnumValueName
```

<a id="sym-1038617"></a>

## SGraphPinEnum::OnGetTooltip

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 182 · function

```
FText SGraphPinEnum::OnGetTooltip(int32 EnumIndex)
```

AST · строки 182–191

```
184 Объявляет — UEnum* EnumPtr = Cast<UEnum>(GraphPinObj->PinType.PinSubCategoryObject.Get());
186 Вызывает check(EnumPtr)
187 Вызывает check(EnumIndex < EnumPtr->NumEnums())
189 Объявляет — FText EnumValueTooltip = EnumPtr->GetToolTipTextByIndex(EnumIndex);
190 Возвращает EnumValueTooltip
```

<a id="sym-1038618"></a>

## SGraphPinEnum::ComboBoxSelectionChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 193 · function

```
void SGraphPinEnum::ComboBoxSelectionChanged(TSharedPtr<int32> NewSelection,ESelectInfo::Type)
```

AST · строки 193–218

```
195 Объявляет — UEnum* EnumPtr = Cast<UEnum>(GraphPinObj->PinType.PinSubCategoryObject.Get());
196 Вызывает check(EnumPtr)
198 Объявляет — FString EnumSelectionString;
199 Если (NewSelection.IsValid())
201   Вызывает check(*NewSelection < EnumPtr->NumEnums() - 1)
202   Записывает в EnumSelectionString значение EnumPtr->GetNameStringByIndex(*NewSelection)
204 Иначе
206   Записывает в EnumSelectionString значение FName(NAME_None).ToString()
210 Если (GraphPinObj->GetDefaultAsString() != EnumSelectionString)
212   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeEnumPinValue", "Change Enum Pin Value" ) );
213   Вызывает GraphPinObj->Modify()
216   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, EnumSelectionString)
```

<a id="sym-1038619"></a>

## SGraphPinEnum::OnGetText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 220 · function

```
FString SGraphPinEnum::OnGetText() const
```

AST · строки 220–255

```
222 Объявляет — FString SelectedString = GraphPinObj->GetDefaultAsString();
224 Объявляет — UEnum* EnumPtr = Cast<UEnum>(GraphPinObj->PinType.PinSubCategoryObject.Get());
225 Если (EnumPtr && EnumPtr->NumEnums())
227   Объявляет — const int32 MaxIndex = EnumPtr->NumEnums() - 1;
228   Цикл — for (int32 EnumIdx = 0; EnumIdx < MaxIndex; ++EnumIdx)
231     Если ( !EnumPtr->HasMetaData(TEXT("Hidden"), EnumIdx ) )
233       Если (SelectedString == EnumPtr->GetNameStringByIndex(EnumIdx))
235         Объявляет — FString EnumDisplayName = EnumPtr->GetDisplayNameTextByIndex(EnumIdx).ToString();
236         Если (EnumDisplayName.Len() == 0)
238           Возвращает SelectedString
240         Иначе
242           Возвращает EnumDisplayName
248   Если (SelectedString == EnumPtr->GetNameStringByIndex(MaxIndex))
250     Возвращает TEXT("(INVALID)")
254 Возвращает SelectedString
```

<a id="sym-1038620"></a>

## SGraphPinEnum::GenerateComboBoxIndexes

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinEnum.cpp, строка 257 · function

```
void SGraphPinEnum::GenerateComboBoxIndexes(TArray<TSharedPtr<int32>> & OutComboBoxIndexes)
```

AST · строки 257–273

```
259 Объявляет — UEnum* EnumPtr = Cast<UEnum>( GraphPinObj->PinType.PinSubCategoryObject.Get() );
260 Если (EnumPtr)
263   Цикл — for (int32 EnumIndex = 0; EnumIndex < EnumPtr->NumEnums() - 1; ++EnumIndex)
266     Если ( !EnumPtr->HasMetaData(TEXT("Hidden"), EnumIndex ) && (ValidEnumValues.IsEmpty() || ValidEnumValues.Contains(EnumPtr->GetNameByIndex(EnumIndex))))
268       Объявляет — TSharedPtr<int32> EnumIdxPtr(new int32(EnumIndex));
269       Вызывает OutComboBoxIndexes.Add(EnumIdxPtr)
```

<a id="sym-1038621"></a>

## SGraphPinExec::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinExec.cpp, строка 14 · function

```
void SGraphPinExec::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 14–20

```
16 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
19 Вызывает CachePinIcons()
```

<a id="sym-1038622"></a>

## SGraphPinExec::CachePinIcons

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinExec.cpp, строка 22 · function

```
void SGraphPinExec::CachePinIcons()
```

AST · строки 22–28

```
24 Записывает в CachedImg_Pin_ConnectedHovered значение FAppStyle::GetBrush(TEXT("Graph.ExecPin.ConnectedHovered"))
25 Записывает в CachedImg_Pin_Connected значение FAppStyle::GetBrush(TEXT("Graph.ExecPin.Connected"))
26 Записывает в CachedImg_Pin_DisconnectedHovered значение FAppStyle::GetBrush(TEXT("Graph.ExecPin.DisconnectedHovered"))
27 Записывает в CachedImg_Pin_Disconnected значение FAppStyle::GetBrush(TEXT("Graph.ExecPin.Disconnected"))
```

<a id="sym-1038623"></a>

## SGraphPinExec::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinExec.cpp, строка 30 · function

```
TSharedRef<SWidget> SGraphPinExec::GetDefaultValueWidget()
```

Возвращает результат SNew с аргументами SSpacer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает SNew(SSpacer)
```

<a id="sym-1038624"></a>

## SGraphPinExec::GetPinIcon

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinExec.cpp, строка 35 · function

```
const FSlateBrush * SGraphPinExec::GetPinIcon() const
```

AST · строки 35–49

```
37 Объявляет — const FSlateBrush* Brush = NULL;
39 Если (IsConnected())
41   Записывает в Brush значение IsHovered() ? CachedImg_Pin_ConnectedHovered : CachedImg_Pin_Connected
43 Иначе
45   Записывает в Brush значение IsHovered() ? CachedImg_Pin_DisconnectedHovered : CachedImg_Pin_Disconnected
48 Возвращает Brush
```

<a id="sym-1038625"></a>

## SGraphPinIndex::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.cpp, строка 15 · function

```
void SGraphPinIndex::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 15–18

```
17 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038626"></a>

## SGraphPinIndex::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.cpp, строка 20 · function

```
TSharedRef<SWidget> SGraphPinIndex::GetDefaultValueWidget()
```

AST · строки 20–31

```
22 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
24 Возвращает SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &SGraphPinIndex::OnGetPinType) .OnPinTypeChanged(this, &SGraphPinIndex::OnTypeChanged) .Schema(Schema) .TypeTreeFilter(ETypeTreeFilter::IndexTypesOnly) .IsEnabled(true) .bAllowArrays(false)
```

<a id="sym-1038627"></a>

## SGraphPinIndex::OnGetPinType

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.cpp, строка 33 · function

```
FEdGraphPinType SGraphPinIndex::OnGetPinType() const
```

AST · строки 33–36

```
35 Возвращает GraphPinObj->PinType
```

<a id="sym-1038628"></a>

## SGraphPinIndex::OnTypeChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.cpp, строка 38 · function

```
void SGraphPinIndex::OnTypeChanged(const FEdGraphPinType & PinType)
```

AST · строки 38–51

```
40 Если (GraphPinObj)
42   Вызывает GraphPinObj->Modify()
43   Записывает в GraphPinObj->PinType значение PinType
45   Если (UEdGraphNode* OwningNode = GraphPinObj->GetOwningNode())
47     Вызывает OwningNode->PinTypeChanged(GraphPinObj)
48     Вызывает OwningNode->ReconstructNode()
```

<a id="sym-1038629"></a>

## SGraphPinIndex::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.h, строка 15 · function

```
SGraphPinIndex::SLATE_BEGIN_ARGS(SGraphPinIndex)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1038630"></a>

## SGraphPinIndex::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.h, строка 16 · prototype

```
SGraphPinIndex::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038631"></a>

## SGraphPinIndex::OnGetPinType

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.h, строка 20 · prototype

```
FEdGraphPinType SGraphPinIndex::OnGetPinType() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038627)

<a id="sym-1038632"></a>

## SGraphPinIndex::OnTypeChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.h, строка 21 · prototype

```
void SGraphPinIndex::OnTypeChanged(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038628)

<a id="sym-1038633"></a>

## SGraphPinIndex::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIndex.h, строка 25 · prototype

```
TSharedRef<SWidget> SGraphPinIndex::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038626)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1038634"></a>

## SGraphPinInteger::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 40 · function

```
void SGraphPinInteger::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 40–43

```
42 Вызывает SGraphPinNum<int32>::Construct(SGraphPinNum<int32>::FArguments(), InGraphPinObj)
```

<a id="sym-1038635"></a>

## SGraphPinInteger::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 45 · function

```
TSharedRef<SWidget> SGraphPinInteger::GetDefaultValueWidget()
```

AST · строки 45–189

```
47 Вызывает check(GraphPinObj)
49 Объявляет — const FName PinSubCategory = GraphPinObj->PinType.PinSubCategory;
50 Объявляет — const UEnum* BitmaskEnum = Cast<UEnum>(GraphPinObj->PinType.PinSubCategoryObject.Get());
52 Если (PinSubCategory == UEdGraphSchema_K2::PSC_Bitmask)
54   Операция — struct BitmaskFlagInfo { int32 Value; FText DisplayName; FText ToolTipText; }
61   Объявляет — const int32 BitmaskBitCount = sizeof(int32) << 3;
63   Объявляет — TArray<BitmaskFlagInfo> BitmaskFlags;
64   Вызывает BitmaskFlags.Reserve(BitmaskBitCount)
66   Если (BitmaskEnum)
68     Объявляет — const bool bUseEnumValuesAsMaskValues = BitmaskEnum->GetBoolMetaData(FBlueprintMetadata::MD_UseEnumValuesAsMaskValuesInEditor);
69     Объявляет — auto AddNewBitmaskFlagLambda = [BitmaskEnum, &BitmaskFlags](int32 InEnumIndex, int32 InFlagValue) { BitmaskFlagInfo* BitmaskFlag = new(BitmaskFlags) BitmaskFlagInfo(); BitmaskFlag->Value = InFlagValue; BitmaskFlag->DisplayName = BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex); BitmaskFlag->ToolTipText = BitmaskEnum->GetToolTipTextByIndex(InEnumIndex); if (BitmaskFlag->ToolTipText.IsEmpty()) { BitmaskFlag->ToolTipText = FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName); } };
83     Цикл — for(int32 BitmaskEnumIndex = 0; BitmaskEnumIndex < BitmaskEnum->NumEnums() - 1; ++BitmaskEnumIndex)
85       Объявляет — const int64 EnumValue = BitmaskEnum->GetValueByIndex(BitmaskEnumIndex);
86       Объявляет — const bool bIsHidden = BitmaskEnum->HasMetaData(TEXT("Hidden"), BitmaskEnumIndex);
87       Если (EnumValue >= 0 && !bIsHidden)
89         Если (bUseEnumValuesAsMaskValues)
91           Если (EnumValue < MAX_int32 && FMath::IsPowerOfTwo(EnumValue))
93             Вызывает AddNewBitmaskFlagLambda(BitmaskEnumIndex, static_cast<int32>(EnumValue))
96         Иначе
96           Если (EnumValue < BitmaskBitCount)
98             Вызывает AddNewBitmaskFlagLambda(BitmaskEnumIndex, 1 << static_cast<int32>(EnumValue))
103   Иначе
105     Цикл — for(int BitmaskFlagIndex = 0; BitmaskFlagIndex < BitmaskBitCount; ++BitmaskFlagIndex)
107       Объявляет — BitmaskFlagInfo* BitmaskFlag = new(BitmaskFlags) BitmaskFlagInfo();
109       Записывает в BitmaskFlag->Value значение static_cast<int32>(1 << BitmaskFlagIndex)
110       Записывает в BitmaskFlag->DisplayName значение FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagDisplayName", "Flag {0}"), FText::AsNumber(BitmaskFlagIndex + 1))
111       Записывает в BitmaskFlag->ToolTipText значение FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
115   Объявляет — const auto& GetComboButtonText = [this, BitmaskFlags]() -> FText { int32 BitmaskValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); if(BitmaskValue != 0) { if(BitmaskValue & (BitmaskValue - 1)) { return NSLOCTEXT("GraphEditor", "BitmaskButtonContentMultipleBitsSet", "(Multiple)"); } else { for(int i = 0; i < BitmaskFlags.Num(); ++i) { if(BitmaskValue & BitmaskFlags[i].Value) { return BitmaskFlags[i].DisplayName; } } } } return NSLOCTEXT("GraphEditor", "BitmaskButtonContentNoFlagsSet", "(No Flags)"); };
139   Возвращает SNew(SComboButton) .ContentPadding(3.0f) .MenuPlacement(MenuPlacement_BelowAnchor) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .ButtonContent() [ // Wrap in configurable box to restrain height/width of menu SNew(SBox) .MinDesiredWidth(84.0f) [ SNew(STextBlock) .Text_Lambda(GetComboButtonText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] .OnGetMenuContent_Lambda([this, BitmaskFlags]() { FMenuBuilder MenuBuilder(false, nullptr); for(int i = 0; i < BitmaskFlags.Num(); ++i) { MenuBuilder.AddMenuEntry( BitmaskFlags[i].DisplayName, BitmaskFlags[i].ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, BitmaskFlags, i]() { const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value")); const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); GraphPinObj->Modify(); GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FString::FromInt(CurValue ^ BitmaskFlags[i].Value)); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, BitmaskFlags, i]() -> bool { const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); return (CurValue & BitmaskFlags[i].Value) != 0; }) ), NAME_None, EUserInterfaceActionType::Check); } return MenuBuilder.MakeWidget(); })
188 Возвращает SGraphPinNum<int32>::GetDefaultValueWidget()
```

<a id="sym-1038636"></a>

## SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0102

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 70 · function

```
SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0102(int32 InEnumIndex, int32 InFlagValue)
```

Лямбда AST · строки 70–80

```
69 Захват лямбды — [BitmaskEnum, &BitmaskFlags]
71 Объявляет — BitmaskFlagInfo* BitmaskFlag = new(BitmaskFlags) BitmaskFlagInfo();
73 Записывает в BitmaskFlag->Value значение InFlagValue
74 Записывает в BitmaskFlag->DisplayName значение BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex)
75 Записывает в BitmaskFlag->ToolTipText значение BitmaskEnum->GetToolTipTextByIndex(InEnumIndex)
76 Если (BitmaskFlag->ToolTipText.IsEmpty())
78   Записывает в BitmaskFlag->ToolTipText значение FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
```

<a id="sym-1038637"></a>

## SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0202

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 116 · function

```
FText SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0202()
```

Лямбда AST · строки 116–137

```
115 Захват лямбды — [this, BitmaskFlags]
117 Объявляет — int32 BitmaskValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
118 Если (BitmaskValue != 0)
120   Если (BitmaskValue & (BitmaskValue - 1))
122     Возвращает NSLOCTEXT("GraphEditor", "BitmaskButtonContentMultipleBitsSet", "(Multiple)")
124   Иначе
126     Цикл — for(int i = 0; i < BitmaskFlags.Num(); ++i)
128       Если (BitmaskValue & BitmaskFlags[i].Value)
130         Возвращает BitmaskFlags[i].DisplayName
136 Возвращает NSLOCTEXT("GraphEditor", "BitmaskButtonContentNoFlagsSet", "(No Flags)")
```

<a id="sym-1038638"></a>

## SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0302

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 155 · function

```
SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0302()
```

Лямбда AST · строки 155–185

```
154 Захват лямбды — [this, BitmaskFlags]
156 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
158 Цикл — for(int i = 0; i < BitmaskFlags.Num(); ++i)
160   Вызывает MenuBuilder.AddMenuEntry( BitmaskFlags[i].DisplayName, BitmaskFlags[i].ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, BitmaskFlags, i]() { const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value")); const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); GraphPinObj->Modify(); GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FString::FromInt(CurValue ^ BitmaskFlags[i].Value)); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, BitmaskFlags, i]() -> bool { const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); return (CurValue & BitmaskFlags[i].Value) != 0; }) ), NAME_None, EUserInterfaceActionType::Check)
184 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1038639"></a>

## SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0302::__anon1365acce0402

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 167 · function

```
SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0302::__anon1365acce0402()
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [this, BitmaskFlags, i]
168 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
169 Объявляет — const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
170 Вызывает GraphPinObj->Modify()
171 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FString::FromInt(CurValue ^ BitmaskFlags[i].Value))
```

<a id="sym-1038640"></a>

## SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0302::__anon1365acce0502

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinInteger.cpp, строка 175 · function

```
bool SGraphPinInteger::GetDefaultValueWidget::__anon1365acce0302::__anon1365acce0502()
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [this, BitmaskFlags, i]
176 Объявляет — const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
177 Возвращает (CurValue & BitmaskFlags[i].Value) != 0
```

<a id="sym-1038641"></a>

## SGraphPinIntegerSlider::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 40 · function

```
void SGraphPinIntegerSlider::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj,FProperty * InProperty)
```

AST · строки 40–43

```
42 Вызывает SGraphPinNumSlider<int32>::Construct(SGraphPinNumSlider<int32>::FArguments(), InGraphPinObj, InProperty)
```

<a id="sym-1038642"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 45 · function

```
TSharedRef<SWidget> SGraphPinIntegerSlider::GetDefaultValueWidget()
```

AST · строки 45–189

```
47 Вызывает check(GraphPinObj)
49 Объявляет — const FName PinSubCategory = GraphPinObj->PinType.PinSubCategory;
50 Объявляет — const UEnum* BitmaskEnum = Cast<UEnum>(GraphPinObj->PinType.PinSubCategoryObject.Get());
52 Если (PinSubCategory == UEdGraphSchema_K2::PSC_Bitmask)
54   Операция — struct BitmaskFlagInfo { int32 Value; FText DisplayName; FText ToolTipText; }
61   Объявляет — const int32 BitmaskBitCount = sizeof(int32) << 3;
63   Объявляет — TArray<BitmaskFlagInfo> BitmaskFlags;
64   Вызывает BitmaskFlags.Reserve(BitmaskBitCount)
66   Если (BitmaskEnum)
68     Объявляет — const bool bUseEnumValuesAsMaskValues = BitmaskEnum->GetBoolMetaData(FBlueprintMetadata::MD_UseEnumValuesAsMaskValuesInEditor);
69     Объявляет — auto AddNewBitmaskFlagLambda = [BitmaskEnum, &BitmaskFlags](int32 InEnumIndex, int32 InFlagValue) { BitmaskFlagInfo* BitmaskFlag = new(BitmaskFlags) BitmaskFlagInfo(); BitmaskFlag->Value = InFlagValue; BitmaskFlag->DisplayName = BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex); BitmaskFlag->ToolTipText = BitmaskEnum->GetToolTipTextByIndex(InEnumIndex); if (BitmaskFlag->ToolTipText.IsEmpty()) { BitmaskFlag->ToolTipText = FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName); } };
83     Цикл — for(int32 BitmaskEnumIndex = 0; BitmaskEnumIndex < BitmaskEnum->NumEnums() - 1; ++BitmaskEnumIndex)
85       Объявляет — const int64 EnumValue = BitmaskEnum->GetValueByIndex(BitmaskEnumIndex);
86       Объявляет — const bool bIsHidden = BitmaskEnum->HasMetaData(TEXT("Hidden"), BitmaskEnumIndex);
87       Если (EnumValue >= 0 && !bIsHidden)
89         Если (bUseEnumValuesAsMaskValues)
91           Если (EnumValue < MAX_int32 && FMath::IsPowerOfTwo(EnumValue))
93             Вызывает AddNewBitmaskFlagLambda(BitmaskEnumIndex, static_cast<int32>(EnumValue))
96         Иначе
96           Если (EnumValue < BitmaskBitCount)
98             Вызывает AddNewBitmaskFlagLambda(BitmaskEnumIndex, 1 << static_cast<int32>(EnumValue))
103   Иначе
105     Цикл — for(int BitmaskFlagIndex = 0; BitmaskFlagIndex < BitmaskBitCount; ++BitmaskFlagIndex)
107       Объявляет — BitmaskFlagInfo* BitmaskFlag = new(BitmaskFlags) BitmaskFlagInfo();
109       Записывает в BitmaskFlag->Value значение static_cast<int32>(1 << BitmaskFlagIndex)
110       Записывает в BitmaskFlag->DisplayName значение FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagDisplayName", "Flag {0}"), FText::AsNumber(BitmaskFlagIndex + 1))
111       Записывает в BitmaskFlag->ToolTipText значение FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
115   Объявляет — const auto& GetComboButtonText = [this, BitmaskFlags]() -> FText { int32 BitmaskValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); if(BitmaskValue != 0) { if(BitmaskValue & (BitmaskValue - 1)) { return NSLOCTEXT("GraphEditor", "BitmaskButtonContentMultipleBitsSet", "(Multiple)"); } else { for(int i = 0; i < BitmaskFlags.Num(); ++i) { if(BitmaskValue & BitmaskFlags[i].Value) { return BitmaskFlags[i].DisplayName; } } } } return NSLOCTEXT("GraphEditor", "BitmaskButtonContentNoFlagsSet", "(No Flags)"); };
139   Возвращает SNew(SComboButton) .ContentPadding(3.0f) .MenuPlacement(MenuPlacement_BelowAnchor) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .ButtonContent() [ // Wrap in configurable box to restrain height/width of menu SNew(SBox) .MinDesiredWidth(84.0f) [ SNew(STextBlock) .Text_Lambda(GetComboButtonText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] .OnGetMenuContent_Lambda([this, BitmaskFlags]() { FMenuBuilder MenuBuilder(false, nullptr); for(int i = 0; i < BitmaskFlags.Num(); ++i) { MenuBuilder.AddMenuEntry( BitmaskFlags[i].DisplayName, BitmaskFlags[i].ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, BitmaskFlags, i]() { const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value")); const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); GraphPinObj->Modify(); GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FString::FromInt(CurValue ^ BitmaskFlags[i].Value)); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, BitmaskFlags, i]() -> bool { const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); return (CurValue & BitmaskFlags[i].Value) != 0; }) ), NAME_None, EUserInterfaceActionType::Check); } return MenuBuilder.MakeWidget(); })
188 Возвращает SGraphPinNumSlider<int32>::GetDefaultValueWidget()
```

<a id="sym-1038643"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510102

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 70 · function

```
SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510102(int32 InEnumIndex, int32 InFlagValue)
```

Лямбда AST · строки 70–80

```
69 Захват лямбды — [BitmaskEnum, &BitmaskFlags]
71 Объявляет — BitmaskFlagInfo* BitmaskFlag = new(BitmaskFlags) BitmaskFlagInfo();
73 Записывает в BitmaskFlag->Value значение InFlagValue
74 Записывает в BitmaskFlag->DisplayName значение BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex)
75 Записывает в BitmaskFlag->ToolTipText значение BitmaskEnum->GetToolTipTextByIndex(InEnumIndex)
76 Если (BitmaskFlag->ToolTipText.IsEmpty())
78   Записывает в BitmaskFlag->ToolTipText значение FText::Format(NSLOCTEXT("GraphEditor", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
```

<a id="sym-1038644"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510202

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 116 · function

```
FText SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510202()
```

Лямбда AST · строки 116–137

```
115 Захват лямбды — [this, BitmaskFlags]
117 Объявляет — int32 BitmaskValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
118 Если (BitmaskValue != 0)
120   Если (BitmaskValue & (BitmaskValue - 1))
122     Возвращает NSLOCTEXT("GraphEditor", "BitmaskButtonContentMultipleBitsSet", "(Multiple)")
124   Иначе
126     Цикл — for(int i = 0; i < BitmaskFlags.Num(); ++i)
128       Если (BitmaskValue & BitmaskFlags[i].Value)
130         Возвращает BitmaskFlags[i].DisplayName
136 Возвращает NSLOCTEXT("GraphEditor", "BitmaskButtonContentNoFlagsSet", "(No Flags)")
```

<a id="sym-1038645"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510302

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 155 · function

```
SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510302()
```

Лямбда AST · строки 155–185

```
154 Захват лямбды — [this, BitmaskFlags]
156 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
158 Цикл — for(int i = 0; i < BitmaskFlags.Num(); ++i)
160   Вызывает MenuBuilder.AddMenuEntry( BitmaskFlags[i].DisplayName, BitmaskFlags[i].ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, BitmaskFlags, i]() { const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value")); const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); GraphPinObj->Modify(); GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FString::FromInt(CurValue ^ BitmaskFlags[i].Value)); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, BitmaskFlags, i]() -> bool { const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString()); return (CurValue & BitmaskFlags[i].Value) != 0; }) ), NAME_None, EUserInterfaceActionType::Check)
184 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1038646"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510302::__anoned75b5510402

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 167 · function

```
SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510302::__anoned75b5510402()
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [this, BitmaskFlags, i]
168 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
169 Объявляет — const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
170 Вызывает GraphPinObj->Modify()
171 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FString::FromInt(CurValue ^ BitmaskFlags[i].Value))
```

<a id="sym-1038647"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510302::__anoned75b5510502

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinIntegerSlider.cpp, строка 175 · function

```
bool SGraphPinIntegerSlider::GetDefaultValueWidget::__anoned75b5510302::__anoned75b5510502()
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [this, BitmaskFlags, i]
176 Объявляет — const int32 CurValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
177 Возвращает (CurValue & BitmaskFlags[i].Value) != 0
```

<a id="sym-1038648"></a>

## SGraphPinKey::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.cpp, строка 22 · function

```
void SGraphPinKey::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 22–57

```
24 Если (InGraphPinObj->bOrphanedPin)
26   Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
27   Завершает вызов без значения
30 Записывает в SelectedKey значение FKey(*InGraphPinObj->GetDefaultAsString())
32 Записывает в InGraphPinObj->AutogeneratedDefaultValue значение "None"
33 Если (SelectedKey.GetFName() == NAME_None)
35   Вызывает InGraphPinObj->GetSchema()->ResetPinToAutogeneratedDefaultValue(InGraphPinObj, false)
36   Записывает в SelectedKey значение FKey(*InGraphPinObj->GetDefaultAsString())
39 Если (InGraphPinObj->Direction == EEdGraphPinDirection::EGPD_Input)
42   Если (SelectedKey.GetFName() == NAME_None)
44     Записывает в SelectedKey значение EKeys::Invalid
46   Иначе
46     Если (!SelectedKey.IsValid())
49       Объявляет — TArray<FKey> KeyList;
50       Вызывает EKeys::GetAllKeys(KeyList)
51       Записывает в SelectedKey значение KeyList[0]
52       Вызывает InGraphPinObj->GetSchema()->TrySetDefaultValue(*InGraphPinObj, SelectedKey.ToString())
56 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038649"></a>

## SGraphPinKey::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.cpp, строка 59 · function

```
TSharedRef<SWidget> SGraphPinKey::GetDefaultValueWidget()
```

AST · строки 59–66

```
61 Возвращает SNew(SKeySelector) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .CurrentKey(this, &SGraphPinKey::GetCurrentKey) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnKeyChanged(this, &SGraphPinKey::OnKeyChanged)
```

<a id="sym-1038650"></a>

## SGraphPinKey::GetCurrentKey

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.cpp, строка 68 · function

```
TOptional<FKey> SGraphPinKey::GetCurrentKey() const
```

AST · строки 68–71

```
70 Возвращает SelectedKey
```

<a id="sym-1038651"></a>

## SGraphPinKey::OnKeyChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.cpp, строка 73 · function

```
void SGraphPinKey::OnKeyChanged(TSharedPtr<FKey> InSelectedKey)
```

AST · строки 73–88

```
75 Если (GraphPinObj->IsPendingKill())
77   Завершает вызов без значения
80 Если (SelectedKey != *InSelectedKey.Get())
82   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeKeyPinValue", "Change Key Pin Value" ) );
83   Вызывает GraphPinObj->Modify()
85   Записывает в SelectedKey значение *InSelectedKey.Get()
86   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, SelectedKey.ToString())
```

<a id="sym-1038652"></a>

## SGraphPinKey::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.h, строка 17 · function

```
SGraphPinKey::SLATE_BEGIN_ARGS(SGraphPinKey)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1038653"></a>

## SGraphPinKey::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.h, строка 18 · prototype

```
SGraphPinKey::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038654"></a>

## SGraphPinKey::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.h, строка 29 · prototype

```
TSharedRef<SWidget> SGraphPinKey::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038649)

Комментарий исходника

```
Function to create class specific widget.

@return Reference to the newly created widget object
```

<a id="sym-1038655"></a>

## SGraphPinKey::GetCurrentKey

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.h, строка 34 · prototype

```
TOptional<FKey> SGraphPinKey::GetCurrentKey() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038650)

Комментарий исходника

```
Gets the current Key being edited.
```

<a id="sym-1038656"></a>

## SGraphPinKey::OnKeyChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinKey.h, строка 37 · prototype

```
void SGraphPinKey::OnKeyChanged(TSharedPtr<FKey> SelectedKey)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038651)

Комментарий исходника

```
Updates the pin default when a new key is selected.
```

<a id="sym-1038657"></a>

## SGraphPinNameList::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinNameList.cpp, строка 21 · function

```
void SGraphPinNameList::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj,const TArray<TSharedPtr<FName>> & InNameList)
```

AST · строки 21–25

```
23 Записывает в NameList значение InNameList
24 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038658"></a>

## SGraphPinNameList::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinNameList.cpp, строка 27 · function

```
TSharedRef<SWidget> SGraphPinNameList::GetDefaultValueWidget()
```

AST · строки 27–53

```
29 Объявляет — TSharedPtr<FName> CurrentlySelectedName;
31 Если (GraphPinObj)
34   Объявляет — FName PreviousSelection = FName(*GraphPinObj->GetDefaultAsString());
35   Перебор — for (TSharedPtr<FName> ListNamePtr : NameList)
37     Если (PreviousSelection == *ListNamePtr.Get())
39       Записывает в CurrentlySelectedName значение ListNamePtr
40       Выходит из ближайшего цикла или switch — break;
46 Возвращает SAssignNew(ComboBox, SNameComboBox) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&NameList) .InitiallySelectedItem(CurrentlySelectedName) .OnSelectionChanged(this, &SGraphPinNameList::ComboBoxSelectionChanged) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-1038659"></a>

## SGraphPinNameList::ComboBoxSelectionChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinNameList.cpp, строка 55 · function

```
void SGraphPinNameList::ComboBoxSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo)
```

AST · строки 55–69

```
57 Объявляет — FName Name = NameItem.IsValid() ? *NameItem : NAME_None;
58 Если (auto Schema = (GraphPinObj ? GraphPinObj->GetSchema() : NULL))
60   Объявляет — FString NameAsString = Name.ToString();
61   Если (GraphPinObj->GetDefaultAsString() != NameAsString)
63     Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeNameListPinValue", "Change Name List Pin Value" ) );
64     Вызывает GraphPinObj->Modify()
66     Вызывает Schema->TrySetDefaultValue(*GraphPinObj, NameAsString)
```

<a id="sym-1038660"></a>

## SGraphPinObject::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 74 · function

```
void SGraphPinObject::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 74–77

```
76 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038661"></a>

## SGraphPinObject::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 79 · function

```
TSharedRef<SWidget> SGraphPinObject::GetDefaultValueWidget()
```

AST · строки 79–172

```
81 Если (GraphPinObj == nullptr)
83   Возвращает SNullWidget::NullWidget
86 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
88 Если (Schema == nullptr)
90   Возвращает SNullWidget::NullWidget
93 Если (ShouldDisplayAsSelfPin())
95   Возвращает SNew(SEditableTextBox) .Style( FAppStyle::Get(), "Graph.EditableTextBox" ) .Text( this, &SGraphPinObject::GetValue ) .SelectAllTextWhenFocused(false) .Visibility( this, &SGraphPinObject::GetDefaultValueVisibility ) .IsReadOnly( true ) .ForegroundColor( FSlateColor::UseForeground() )
104 Если (Schema->ShouldShowAssetPickerForPin(GraphPinObj))
106   Возвращает SNew(SHorizontalBox) .Visibility( this, &SGraphPin::GetDefaultValueVisibility ) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f,0.0f) .MaxWidth(100.0f) [ SAssignNew(AssetPickerAnchor, SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor( this, &SGraphPinObject::OnGetComboForeground) .ContentPadding( FMargin(2.0f,2.0f,2.0f,1.0f) ) .ButtonColorAndOpacity( this, &SGraphPinObject::OnGetWidgetBackground ) .MenuPlacement(MenuPlacement_BelowAnchor) .IsEnabled(this, &SGraphPin::IsEditingEnabled) .ButtonContent() [ SNew(STextBlock) .ColorAndOpacity( this, &SGraphPinObject::OnGetComboForeground ) .TextStyle( FAppStyle::Get(), "PropertyEditor.AssetClass" ) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .Text( this, &SGraphPinObject::OnGetComboTextValue ) .ToolTipText( this, &SGraphPinObject::GetObjectToolTip ) ] .OnGetMenuContent(this, &SGraphPinObject::GenerateAssetPicker) ] // Use button +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f,0.0f) .VAlign(VAlign_Center) [ SAssignNew(UseButton, SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity( this, &SGraphPinObject::OnGetWidgetBackground ) .OnClicked( GetOnUseButtonDelegate() ) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("GraphEditor", "ObjectGraphPin_Use_Tooltip", "Use asset browser selection")) .IsEnabled(this, &SGraphPin::IsEditingEnabled) [ SNew(SImage) .ColorAndOpacity( this, &SGraphPinObject::OnGetWidgetForeground ) .Image( FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft")) ) ] ] // Browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f,0.0f) .VAlign(VAlign_Center) [ SAssignNew(BrowseButton, SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity( this, &SGraphPinObject::OnGetWidgetBackground ) .OnClicked( GetOnBrowseButtonDelegate() ) .ContentPadding(0.0f) .ToolTipText(NSLOCTEXT("GraphEditor", "ObjectGraphPin_Browse_Tooltip", "Browse")) [ SNew(SImage) .ColorAndOpacity( this, &SGraphPinObject::OnGetWidgetForeground ) .Image( FAppStyle::GetBrush(TEXT("Icons.Search")) ) ] ]
171 Возвращает SNullWidget::NullWidget
```

<a id="sym-1038662"></a>

## SGraphPinObject::GetOnUseButtonDelegate

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 174 · function

```
FOnClicked SGraphPinObject::GetOnUseButtonDelegate()
```

Возвращает результат FOnClicked::CreateSP с аргументами  this, &SGraphPinObject::OnClickUse . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FOnClicked::CreateSP( this, &SGraphPinObject::OnClickUse )
```

<a id="sym-1038663"></a>

## SGraphPinObject::GetOnBrowseButtonDelegate

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 179 · function

```
FOnClicked SGraphPinObject::GetOnBrowseButtonDelegate()
```

Возвращает результат FOnClicked::CreateSP с аргументами  this, &SGraphPinObject::OnClickBrowse . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FOnClicked::CreateSP( this, &SGraphPinObject::OnClickBrowse )
```

<a id="sym-1038664"></a>

## SGraphPinObject::GetObjectToolTip

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 184 · function

```
FText SGraphPinObject::GetObjectToolTip() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает GetValue()
```

<a id="sym-1038665"></a>

## SGraphPinObject::GetObjectToolTipAsString

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 189 · function

```
FString SGraphPinObject::GetObjectToolTipAsString() const
```

AST · строки 189–192

```
191 Возвращает GetValue().ToString()
```

<a id="sym-1038666"></a>

## SGraphPinObject::OnClickUse

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 194 · function

```
FReply SGraphPinObject::OnClickUse()
```

AST · строки 194–212

```
196 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
198 Объявляет — UClass* ObjectClass = Cast<UClass>(GraphPinObj->PinType.PinSubCategoryObject.Get());
199 Если (ObjectClass != NULL)
201   Объявляет — UObject* SelectedObject = GEditor->GetSelectedObjects()->GetTop(ObjectClass);
202   Если (SelectedObject != NULL)
204     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeObjectPinValue", "Change Object Pin Value"));
205     Вызывает GraphPinObj->Modify()
207     Вызывает GraphPinObj->GetSchema()->TrySetDefaultObject(*GraphPinObj, SelectedObject)
211 Возвращает FReply::Handled()
```

<a id="sym-1038667"></a>

## SGraphPinObject::OnClickBrowse

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 214 · function

```
FReply SGraphPinObject::OnClickBrowse()
```

AST · строки 214–225

```
216 Объявляет — const FAssetData& AssetData = GetAssetData(false);
217 Если (AssetData.IsValid())
219   Объявляет — TArray<FAssetData> Objects;
220   Вызывает Objects.Add(AssetData)
222   Вызывает GEditor->SyncBrowserToObjects(Objects)
224 Возвращает FReply::Handled()
```

<a id="sym-1038668"></a>

## SGraphPinObject::GenerateAssetPicker

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 227 · function

```
TSharedRef<SWidget> SGraphPinObject::GenerateAssetPicker()
```

AST · строки 227–299

```
230 Объявляет — UClass* AllowedClass = Cast<UClass>(GraphPinObj->PinType.PinSubCategoryObject.Get());
232 Если (AllowedClass == NULL)
234   Записывает в AllowedClass значение UObject::StaticClass()
237 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
239 Объявляет — FAssetPickerConfig AssetPickerConfig;
240 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(AllowedClass->GetClassPathName())
241 Записывает в AssetPickerConfig.bAllowNullSelection значение true
242 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
243 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SGraphPinObject::OnAssetSelectedFromPicker)
244 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SGraphPinObject::OnAssetEnterPressedInPicker)
245 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
246 Записывает в AssetPickerConfig.bAllowDragging значение false
247 Записывает в AssetPickerConfig.InitialAssetSelection значение CachedAssetData.GetAsset()
249 Объявляет — UObject* OwningAsset = GraphPinObj->GetOwningNode();
250 Цикл с условием — while (OwningAsset && !OwningAsset->IsAsset())
252   Записывает в OwningAsset значение OwningAsset->GetOuter()
254 Если (OwningAsset)
256   Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(OwningAsset))
260 Объявляет — FString AllowedClassesFilterString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FName(TEXT("AllowedClasses")));
261 Если ( !AllowedClassesFilterString.IsEmpty() )
264   Вызывает AssetPickerConfig.Filter.ClassPaths.Empty()
267   Объявляет — TArray<FString> AllowedClassesFilterNames;
268   Вызывает AllowedClassesFilterString.ParseIntoArrayWS(AllowedClassesFilterNames, TEXT(","), true)
269   Перебор — for(const FString& AllowedClassesFilterName : AllowedClassesFilterNames)
271     Вызывает ensureAlwaysMsgf(!FPackageName::IsShortPackageName(AllowedClassesFilterName), TEXT("Short class names are not supported as AllowedClasses on pin \"%s\": class \"%s\""), *GraphPinObj->PinName.ToString(), *AllowedClassesFilterName)
272     Вызывает AssetPickerConfig.Filter.ClassPaths.Add(FTopLevelAssetPath(AllowedClassesFilterName))
276 Объявляет — FString DisallowedClassesFilterString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FName(TEXT("DisallowedClasses")));
277 Если (!DisallowedClassesFilterString.IsEmpty())
279   Объявляет — TArray<FString> DisallowedClassesFilterNames;
280   Вызывает DisallowedClassesFilterString.ParseIntoArrayWS(DisallowedClassesFilterNames, TEXT(","), true)
281   Перебор — for(const FString& DisallowedClassesFilterName : DisallowedClassesFilterNames)
283     Вызывает ensureAlwaysMsgf(!FPackageName::IsShortPackageName(DisallowedClassesFilterName), TEXT("Short class names are not supported as DisallowedClasses on pin \"%s\": class \"%s\""), *GraphPinObj->PinName.ToString(), *DisallowedClassesFilterName)
284     Вызывает AssetPickerConfig.Filter.RecursiveClassPathsExclusionSet.Add(FTopLevelAssetPath(DisallowedClassesFilterName))
288 Возвращает SNew(SBox) .HeightOverride(300.0f) .WidthOverride(300.0f) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-1038669"></a>

## SGraphPinObject::OnAssetSelectedFromPicker

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 301 · function

```
void SGraphPinObject::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

AST · строки 301–320

```
303 Если (GraphPinObj->IsPendingKill())
305   Завершает вызов без значения
308 Объявляет — const FAssetData& CurrentAssetData = GetAssetData(true);
309 Если (CurrentAssetData != AssetData)
311   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeObjectPinValue", "Change Object Pin Value" ) );
312   Вызывает GraphPinObj->Modify()
315   Вызывает AssetPickerAnchor->SetIsOpen(false)
318   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, AssetData.GetObjectPathString())
```

<a id="sym-1038670"></a>

## SGraphPinObject::OnAssetEnterPressedInPicker

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 322 · function

```
void SGraphPinObject::OnAssetEnterPressedInPicker(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 322–328

```
324 Если (InSelectedAssets.Num() > 0)
326   Вызывает OnAssetSelectedFromPicker(InSelectedAssets[0])
```

<a id="sym-1038671"></a>

## SGraphPinObject::ShouldDisplayAsSelfPin

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 330 · function

```
bool SGraphPinObject::ShouldDisplayAsSelfPin() const
```

AST · строки 330–348

```
332 Если (AllowSelfPinWidget() && GraphPinObj)
334   Если (GraphPinObj->GetSchema()->IsSelfPin(*GraphPinObj))
336     Возвращает true
340   Объявляет — const FString DefaultToSelfString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FBlueprintMetadata::MD_DefaultToSelf);
341   Если (DefaultToSelfString == GraphPinObj->PinName.ToString())
343     Возвращает true
347 Возвращает false
```

<a id="sym-1038672"></a>

## SGraphPinObject::GetValue

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 351 · function

```
FText SGraphPinObject::GetValue() const
```

AST · строки 351–375

```
353 Объявляет — const FAssetData& CurrentAssetData = GetAssetData(true);
354 Объявляет — FText Value;
355 Если (CurrentAssetData.IsValid())
357   Записывает в Value значение FText::FromString(CurrentAssetData.GetFullName())
359 Иначе
361   Если (GraphPinObj->GetSchema()->IsSelfPin(*GraphPinObj))
363     Записывает в Value значение FText::FromName(GraphPinObj->PinName)
365   Иначе
365     Если (ShouldDisplayAsSelfPin())
367       Записывает в Value значение FText::FromName(UEdGraphSchema_K2::PN_Self)
369     Иначе
371       Записывает в Value значение FText::GetEmpty()
374 Возвращает Value
```

<a id="sym-1038673"></a>

## SGraphPinObject::GetObjectName

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 377 · function

```
FText SGraphPinObject::GetObjectName() const
```

AST · строки 377–404

```
379 Объявляет — FText Value = FText::GetEmpty();
381 Если (GraphPinObj != NULL)
383   Объявляет — const FAssetData& CurrentAssetData = GetAssetData(true);
384   Если (CurrentAssetData.IsValid())
386     Записывает в Value значение FText::FromString(CurrentAssetData.AssetName.ToString())
387     Объявляет — int32 StringLen = Value.ToString().Len();
390     Объявляет — const int32 MaxAllowedLength = 16;
391     Если (StringLen > MaxAllowedLength)
394       Объявляет — FString TruncatedStr(Value.ToString().Left(4));
395       Обновляет TruncatedStr операцией += с FString( TEXT("..."))
398       Обновляет TruncatedStr операцией += с Value.ToString().Right(4)
399       Записывает в Value значение FText::FromString(TruncatedStr)
403 Возвращает Value
```

<a id="sym-1038674"></a>

## SGraphPinObject::GetDefaultComboText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 406 · function

```
FText SGraphPinObject::GetDefaultComboText() const
```

Возвращает результат LOCTEXT с аргументами  "DefaultComboText", "Select Asset" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает LOCTEXT( "DefaultComboText", "Select Asset" )
```

<a id="sym-1038675"></a>

## SGraphPinObject::OnGetComboTextValue

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 411 · function

```
FText SGraphPinObject::OnGetComboTextValue() const
```

AST · строки 411–430

```
413 Объявляет — FText Value = GetDefaultComboText();
415 Если (GraphPinObj != nullptr)
417   Объявляет — const FAssetData& CurrentAssetData = GetAssetData(true);
419   Объявляет — UObject* DefaultObject = GraphPinObj->DefaultObject;
420   Если (UField* Field = Cast<UField>(DefaultObject))
422     Записывает в Value значение Field->GetDisplayNameText()
424   Иначе
424     Если (CurrentAssetData.IsValid())
426       Записывает в Value значение FText::FromString(CurrentAssetData.AssetName.ToString())
429 Возвращает Value
```

<a id="sym-1038676"></a>

## SGraphPinObject::OnGetComboForeground

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 432 · function

```
FSlateColor SGraphPinObject::OnGetComboForeground() const
```

AST · строки 432–436

```
434 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? GraphPinObjectDefs::ActiveComboAlpha : GraphPinObjectDefs::InActiveComboAlpha;
435 Возвращает FSlateColor( FLinearColor( 1.f, 1.f, 1.f, Alpha ) )
```

<a id="sym-1038677"></a>

## SGraphPinObject::OnGetWidgetForeground

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 438 · function

```
FSlateColor SGraphPinObject::OnGetWidgetForeground() const
```

AST · строки 438–442

```
440 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? GraphPinObjectDefs::ActivePinForegroundAlpha : GraphPinObjectDefs::InactivePinForegroundAlpha;
441 Возвращает FSlateColor( FLinearColor( 1.f, 1.f, 1.f, Alpha ) )
```

<a id="sym-1038678"></a>

## SGraphPinObject::OnGetWidgetBackground

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 444 · function

```
FSlateColor SGraphPinObject::OnGetWidgetBackground() const
```

AST · строки 444–448

```
446 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? GraphPinObjectDefs::ActivePinBackgroundAlpha : GraphPinObjectDefs::InactivePinBackgroundAlpha;
447 Возвращает FSlateColor( FLinearColor( 1.f, 1.f, 1.f, Alpha ) )
```

<a id="sym-1038679"></a>

## SGraphPinObject::GetAssetData

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinObject.cpp, строка 450 · function

```
const FAssetData & SGraphPinObject::GetAssetData(bool bRuntimePath) const
```

Границы Ctags · строки 450–490

```
453 Если (GraphPinObj->DefaultObject)
455   Если (!GraphPinObj->DefaultObject->GetPathName().Equals(CachedAssetData.GetObjectPathString(), ESearchCase::CaseSensitive))
458     Записывает в CachedAssetData значение FAssetData(GraphPinObj->DefaultObject, true)
461 Иначе
461   Если (!GraphPinObj->DefaultValue.IsEmpty())
463     Объявляет — FSoftObjectPath ObjectPath = FSoftObjectPath(GraphPinObj->DefaultValue);
464     Если (ObjectPath != CachedAssetData.GetSoftObjectPath())
466       Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
468       Записывает в CachedAssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(ObjectPath)
470       Если (!CachedAssetData.IsValid())
472         Объявляет — FString PackageName = FPackageName::ObjectPathToPackageName(GraphPinObj->DefaultValue);
473         Объявляет — FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
474         Объявляет — FString ObjectName = FPackageName::ObjectPathToObjectName(GraphPinObj->DefaultValue);
477         Записывает в CachedAssetData значение FAssetData(FName(*PackageName), FName(*PackagePath), FName(*ObjectName), UObject::StaticClass()->GetClassPathName())
481   Иначе
483     Если (CachedAssetData.IsValid())
485       Записывает в CachedAssetData значение FAssetData()
489 Возвращает CachedAssetData
```

<a id="sym-1038680"></a>

## SGraphPinString::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 28 · function

```
void SGraphPinString::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 28–31

```
30 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038681"></a>

## SGraphPinString::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 33 · function

```
TSharedRef<SWidget> SGraphPinString::GetDefaultValueWidget()
```

AST · строки 33–79

```
35 Объявляет — const TSharedPtr<SWidget> DropdownWidget = TryBuildComboBoxWidget();
36 Если (DropdownWidget.Get())
38   Возвращает DropdownWidget.ToSharedRef()
43 Объявляет — const bool bIsMultiLine = GraphPinObj->PinType.PinCategory == UEdGraphSchema_K2::PC_String;
45 Если (bIsMultiLine)
47   Возвращает SNew(SBox) .MinDesiredWidth(18.0f) .MaxDesiredHeight(200.0f) [ SNew(SMultiLineEditableTextBox) .Style(FAppStyle::Get(), "Graph.EditableTextBox") .Text(this, &SGraphPinString::GetTypeInValue) .SelectAllTextWhenFocused(true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsReadOnly(this, &SGraphPinString::GetDefaultValueIsReadOnly) .OnTextCommitted(this, &SGraphPinString::SetTypeInValue) .ForegroundColor(FSlateColor::UseForeground()) .WrapTextAt(400.0f) .ModiferKeyForNewLine(EModifierKey::Shift) ]
63 Иначе
65   Возвращает SNew(SBox) .MinDesiredWidth(18.0f) .MaxDesiredWidth(400.0f) [ SNew(SEditableTextBox) .Style(FAppStyle::Get(), "Graph.EditableTextBox") .Text(this, &SGraphPinString::GetTypeInValue) .SelectAllTextWhenFocused(true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsReadOnly(this, &SGraphPinString::GetDefaultValueIsReadOnly) .OnTextCommitted(this, &SGraphPinString::SetTypeInValue) .ForegroundColor(FSlateColor::UseForeground()) ]
```

<a id="sym-1038682"></a>

## SGraphPinString::GetTypeInValue

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 81 · function

```
FText SGraphPinString::GetTypeInValue() const
```

AST · строки 81–84

```
83 Возвращает FText::FromString( GraphPinObj->GetDefaultAsString() )
```

<a id="sym-1038683"></a>

## SGraphPinString::SetTypeInValue

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 86 · function

```
void SGraphPinString::SetTypeInValue(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 86–100

```
88 Если (GraphPinObj->IsPendingKill())
90   Завершает вызов без значения
93 Если (!GraphPinObj->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
95   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeStringPinValue", "Change String Pin Value" ) );
96   Вызывает GraphPinObj->Modify()
98   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-1038684"></a>

## SGraphPinString::GetDefaultValueIsReadOnly

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 102 · function

```
bool SGraphPinString::GetDefaultValueIsReadOnly() const
```

AST · строки 102–105

```
104 Возвращает GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-1038685"></a>

## SGraphPinString::GenerateComboBoxEntry

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 107 · function

```
TSharedRef<SWidget> SGraphPinString::GenerateComboBoxEntry(const TSharedPtr<FString> Value)
```

AST · строки 107–112

```
109 Возвращает SNew(STextBlock) .Text(FText::FromString(*Value)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-1038686"></a>

## SGraphPinString::HandleComboBoxSelectionChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 114 · function

```
void SGraphPinString::HandleComboBoxSelectionChanged(const TSharedPtr<FString> Value,const ESelectInfo::Type InSelectInfo)
```

AST · строки 114–131

```
117 Если (GraphPinObj->IsPendingKill())
119   Завершает вызов без значения
122 Если (!GraphPinObj->GetDefaultAsString().Equals(*Value))
124   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeStringPinValue", "Change String Pin Value") );
128   Вызывает GraphPinObj->Modify()
129   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, *Value)
```

<a id="sym-1038687"></a>

## SGraphPinString::TryBuildComboBoxWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 133 · function

```
TSharedPtr<SWidget> SGraphPinString::TryBuildComboBoxWidget()
```

AST · строки 133–208

```
135 Объявляет — FString GetOptionsFunctionName = GraphPinObj->GetOwningNode()->GetPinMetaData( GraphPinObj->PinName, FBlueprintMetadata::MD_GetOptions );
140 Если (GetOptionsFunctionName.IsEmpty())
142   Возвращает nullptr
145 Вызывает ComboBoxOptions.Empty()
147 Объявляет — TArray<UObject*> PropertyContainers;
149 Объявляет — const UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(GraphPinObj->GetOwningNode());
150 Если (CallFunctionNode)
152   Объявляет — const UClass* FunctionParentClass = CallFunctionNode->FunctionReference.GetMemberParentClass();
153   Если (!FunctionParentClass)
156     Если (!CallFunctionNode->FunctionReference.IsSelfContext())
158       Возвращает nullptr
162     Объявляет — const UBlueprint* Blueprint = GraphPinObj->GetOwningNode()->GetTypedOuter<UBlueprint>();
163     Если (!Blueprint || !Blueprint->GeneratedClass)
165       Возвращает nullptr
169     Записывает в FunctionParentClass значение Blueprint->GeneratedClass
172   Вызывает PropertyContainers.Add(FunctionParentClass->GetDefaultObject())
175 Вызывает PropertyEditorUtils::GetPropertyOptions(PropertyContainers, GetOptionsFunctionName, ComboBoxOptions)
177 Если (ComboBoxOptions.Num() == 0)
179   Возвращает nullptr
182 Объявляет — const FString DefaultString = GraphPinObj->GetDefaultAsString();
183 Объявляет — const TSharedPtr<FString>* DefaultValue = ComboBoxOptions.FindByPredicate([&DefaultString]( const TSharedPtr<FString>& Value) { return Value.IsValid() ? *Value == DefaultString : false; });
189 Возвращает SNew(SBox) .MinDesiredWidth(18.0f) .MaxDesiredWidth(400.0f) [ SNew(SSearchableComboBox) .OptionsSource(&ComboBoxOptions) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnGenerateWidget(this, &SGraphPinString::GenerateComboBoxEntry) .OnSelectionChanged(this, &SGraphPinString::HandleComboBoxSelectionChanged) .ContentPadding(3.0f) .InitiallySelectedItem(DefaultValue ? *DefaultValue : nullptr) .Content() [ SNew(STextBlock) .Text(this, &SGraphPinString::GetTypeInValue) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
```

<a id="sym-1038688"></a>

## SGraphPinString::TryBuildComboBoxWidget::__anon402019f70102

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinString.cpp, строка 185 · function

```
SGraphPinString::TryBuildComboBoxWidget::__anon402019f70102( const TSharedPtr<FString>& Value)
```

Лямбда AST · строки 185–187

```
183 Захват лямбды — [&DefaultString]
186 Возвращает Value.IsValid() ? *Value == DefaultString : false
```

<a id="sym-1038689"></a>

## SGraphPinStruct::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 40 · function

```
void SGraphPinStruct::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 40–43

```
42 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038690"></a>

## SGraphPinStruct::OnClickUse

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 45 · function

```
FReply SGraphPinStruct::OnClickUse()
```

AST · строки 45–59

```
47 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
49 Объявляет — UObject* SelectedObject = GEditor->GetSelectedObjects()->GetTop(UScriptStruct::StaticClass());
50 Если (SelectedObject)
52   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeStructPinValue", "Change Struct Pin Value"));
53   Вызывает GraphPinObj->Modify()
55   Вызывает GraphPinObj->GetSchema()->TrySetDefaultObject(*GraphPinObj, SelectedObject)
58 Возвращает FReply::Handled()
```

<a id="sym-1038691"></a>

## FGraphPinStructFilter::IsStructAllowed

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 69 · function

```
bool FGraphPinStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 69–86

```
71 Если (InStruct->IsA<UUserDefinedStruct>())
74   Возвращает MetaStruct == nullptr
78 Объявляет — static const FName NAME_HiddenMetaTag = "Hidden";
79 Если (InStruct->HasMetaData(NAME_HiddenMetaTag))
81   Возвращает false
85 Возвращает !MetaStruct || InStruct->IsChildOf(MetaStruct)
```

<a id="sym-1038692"></a>

## FGraphPinStructFilter::IsUnloadedStructAllowed

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 88 · function

```
bool FGraphPinStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Результат определяет оператор == для левого операнда MetaStruct и правого операнда nullptr.

AST · строки 88–92

```
91 Возвращает MetaStruct == nullptr
```

<a id="sym-1038693"></a>

## SGraphPinStruct::GenerateAssetPicker

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 95 · function

```
TSharedRef<SWidget> SGraphPinStruct::GenerateAssetPicker()
```

AST · строки 95–139

```
97 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
100 Объявляет — FStructViewerInitializationOptions Options;
101 Записывает в Options.Mode значение EStructViewerMode::StructPicker
102 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
103 Записывает в Options.bShowNoneOption значение true
105 Объявляет — const UScriptStruct* MetaStruct = nullptr;
106 Объявляет — static const FName NAME_MetaStructMetaTag = "MetaStruct";
107 Объявляет — const FString MetaStructName = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, NAME_MetaStructMetaTag);
108 Если (!MetaStructName.IsEmpty())
110   Записывает в MetaStruct значение UClass::TryFindTypeSlow<UScriptStruct>(MetaStructName, EFindFirstObjectOptions::EnsureIfAmbiguous)
111   Если (!MetaStruct)
113     Записывает в MetaStruct значение LoadObject<UScriptStruct>(nullptr, *MetaStructName)
117 Объявляет — TSharedRef<FGraphPinStructFilter> StructFilter = MakeShared<FGraphPinStructFilter>();
118 Записывает в Options.StructFilter значение StructFilter
119 Записывает в StructFilter->MetaStruct значение MetaStruct
121 Возвращает SNew(SBox) .WidthOverride(280.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500.0f) [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateSP(this, &SGraphPinStruct::OnPickedNewStruct)) ] ] ]
```

<a id="sym-1038694"></a>

## SGraphPinStruct::GetOnUseButtonDelegate

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 141 · function

```
FOnClicked SGraphPinStruct::GetOnUseButtonDelegate()
```

Возвращает результат FOnClicked::CreateSP с аргументами this, &SGraphPinStruct::OnClickUse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FOnClicked::CreateSP(this, &SGraphPinStruct::OnClickUse)
```

<a id="sym-1038695"></a>

## SGraphPinStruct::OnPickedNewStruct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 146 · function

```
void SGraphPinStruct::OnPickedNewStruct(const UScriptStruct * ChosenStruct)
```

AST · строки 146–167

```
148 Если (GraphPinObj->IsPendingKill())
150   Завершает вызов без значения
153 Объявляет — FString NewPath;
154 Если (ChosenStruct)
156   Записывает в NewPath значение ChosenStruct->GetPathName()
159 Если (GraphPinObj->GetDefaultAsString() != NewPath)
161   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeStructPinValue", "Change Struct Pin Value" ) );
162   Вызывает GraphPinObj->Modify()
164   Вызывает AssetPickerAnchor->SetIsOpen(false)
165   Вызывает GraphPinObj->GetSchema()->TrySetDefaultObject(*GraphPinObj, const_cast<UScriptStruct*>(ChosenStruct))
```

<a id="sym-1038696"></a>

## SGraphPinStruct::GetDefaultComboText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.cpp, строка 169 · function

```
FText SGraphPinStruct::GetDefaultComboText() const
```

Возвращает результат LOCTEXT с аргументами "DefaultComboText", "Select Struct". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает LOCTEXT("DefaultComboText", "Select Struct")
```

<a id="sym-1038697"></a>

## SGraphPinStruct::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 22 · function

```
SGraphPinStruct::SLATE_BEGIN_ARGS(SGraphPinStruct)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1038698"></a>

## SGraphPinStruct::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 23 · prototype

```
SGraphPinStruct::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038699"></a>

## SGraphPinStruct::OnPickedNewStruct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 29 · prototype

```
void SGraphPinStruct::OnPickedNewStruct(const UScriptStruct * ChosenStruct)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038695)

Комментарий исходника

```
Called when a new struct was picked via the asset picker
```

<a id="sym-1038700"></a>

## SGraphPinStruct::OnClickUse

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 32 · prototype

```
FReply SGraphPinStruct::OnClickUse()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038690)

Комментарий исходника

```
~ Begin SGraphPinObject Interface
```

<a id="sym-1038701"></a>

## SGraphPinStruct::AllowSelfPinWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 33 · function

```
bool SGraphPinStruct::AllowSelfPinWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1038702"></a>

## SGraphPinStruct::GenerateAssetPicker

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 34 · prototype

```
TSharedRef<SWidget> SGraphPinStruct::GenerateAssetPicker()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038693)

<a id="sym-1038703"></a>

## SGraphPinStruct::GetDefaultComboText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 35 · prototype

```
FText SGraphPinStruct::GetDefaultComboText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038696)

<a id="sym-1038704"></a>

## SGraphPinStruct::GetOnUseButtonDelegate

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStruct.h, строка 36 · prototype

```
FOnClicked SGraphPinStruct::GetOnUseButtonDelegate()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038694)

<a id="sym-1038705"></a>

## SGraphPinStructInstance::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 45 · function

```
void SGraphPinStructInstance::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 45–60

```
47 Если (InGraphPinObj->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && InGraphPinObj->PinType.PinSubCategoryObject.Get())
50   Объявляет — UScriptStruct* DataStruct = Cast<UScriptStruct>(InGraphPinObj->PinType.PinSubCategoryObject.Get());
51   Объявляет — const UScriptStruct* PinEditableStruct = InArgs._StructEditWrapper;
53   Если (DataStruct && PinEditableStruct)
55     Записывает в EditWrapperInstance значение MakeShared<FStructOnScope>(PinEditableStruct)
59 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038706"></a>

## SGraphPinStructInstance::ParseDefaultValueData

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 62 · function

```
void SGraphPinStructInstance::ParseDefaultValueData()
```

AST · строки 62–76

```
64 Объявляет — FPinStructEditWrapper* EditInstance = GetEditWrapper();
66 Если (EditInstance && GraphPinObj)
69   Объявляет — FString DefaultValueString = GraphPinObj->GetDefaultAsString();
71   Объявляет — UScriptStruct* StructDefinition = const_cast<UScriptStruct*>(Cast<UScriptStruct>(EditInstance->GetDataScriptStruct()));
73   Объявляет — FOutputDeviceNull NullOutput;
74   Вызывает StructDefinition->ImportText(*DefaultValueString, EditInstance->GetDataMemory(), nullptr, PPF_SerializedAsImportText, &NullOutput, GraphPinObj->PinName.ToString())
```

<a id="sym-1038707"></a>

## SGraphPinStructInstance::SaveDefaultValueData

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 78 · function

```
void SGraphPinStructInstance::SaveDefaultValueData()
```

AST · строки 78–100

```
80 Объявляет — FPinStructEditWrapper* EditInstance = GetEditWrapper();
82 Вызывает ensureMsgf(EditInstance, TEXT("SaveDefaultValueData must be overriden by any widget that does not use an edit wrapper struct!"))
84 Если (EditInstance && GraphPinObj)
87   Объявляет — FString ExportText;
89   Объявляет — UScriptStruct* StructDefinition = const_cast<UScriptStruct*>(Cast<UScriptStruct>(EditInstance->GetDataScriptStruct()));
90   Вызывает StructDefinition->ExportText(ExportText, EditInstance->GetDataMemory(), EditInstance->GetDataMemory(), nullptr, PPF_SerializedAsImportText, nullptr)
92   Если (ExportText != GraphPinObj->GetDefaultAsString())
94     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
95     Вызывает GraphPinObj->Modify()
96     Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ExportText)
97     Вызывает RefreshCachedData()
```

<a id="sym-1038708"></a>

## SGraphPinStructInstance::RefreshCachedData

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 102 · function

```
void SGraphPinStructInstance::RefreshCachedData()
```

AST · строки 102–110

```
104 Объявляет — FPinStructEditWrapper* EditInstance = GetEditWrapper();
106 Если (EditInstance)
108   Записывает в CachedDescription значение EditInstance->GetPreviewDescription()
```

<a id="sym-1038709"></a>

## SGraphPinStructInstance::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 113 · function

```
TSharedRef<SWidget> SGraphPinStructInstance::GetDefaultValueWidget()
```

AST · строки 113–142

```
115 Если (GraphPinObj == nullptr)
117   Возвращает SNullWidget::NullWidget
120 Вызывает ParseDefaultValueData()
123 Возвращает SNew(SVerticalBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew( ComboButton, SComboButton ) .OnGetMenuContent(this, &SGraphPinStructInstance::GetEditContent) .ContentPadding( FMargin( 2.0f, 2.0f ) ) .ButtonContent() [ SNew( STextBlock ) .Text( LOCTEXT("EditText", "Edit") ) ] ] +SVerticalBox::Slot() .AutoHeight() [ GetDescriptionContent() ]
```

<a id="sym-1038710"></a>

## SGraphPinStructInstance::GetEditContent

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 144 · function

```
TSharedRef<SWidget> SGraphPinStructInstance::GetEditContent()
```

AST · строки 144–177

```
146 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
148 Объявляет — FDetailsViewArgs ViewArgs;
149 Записывает в ViewArgs.bAllowSearch значение false
150 Записывает в ViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
151 Записывает в ViewArgs.bHideSelectionTip значение true
152 Записывает в ViewArgs.bLockable значение false
153 Записывает в ViewArgs.bUpdatesFromSelection значение false
154 Записывает в ViewArgs.bShowOptions значение false
155 Записывает в ViewArgs.bShowModifiedPropertiesOption значение false
157 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
158 Записывает в StructureViewArgs.bShowObjects значение true
159 Записывает в StructureViewArgs.bShowAssets значение true
160 Записывает в StructureViewArgs.bShowClasses значение true
161 Записывает в StructureViewArgs.bShowInterfaces значение true
163 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(ViewArgs, StructureViewArgs, EditWrapperInstance, LOCTEXT("DefaultValue", "Value"))
164 Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &SGraphPinStructInstance::PropertyValueChanged)
166 Возвращает SNew(SBox) .MaxDesiredHeight(350.0f) .MinDesiredWidth(350.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) [ StructureDetailsView->GetWidget().ToSharedRef() ] ]
```

<a id="sym-1038711"></a>

## SGraphPinStructInstance::GetDescriptionContent

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 179 · function

```
TSharedRef<SWidget> SGraphPinStructInstance::GetDescriptionContent()
```

AST · строки 179–186

```
181 Вызывает RefreshCachedData()
183 Возвращает SNew(STextBlock) .Text(this, &SGraphPinStructInstance::GetCachedDescriptionText) .AutoWrapText(true)
```

<a id="sym-1038712"></a>

## SGraphPinStructInstance::GetCachedDescriptionText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 188 · function

```
FText SGraphPinStructInstance::GetCachedDescriptionText() const
```

AST · строки 188–191

```
190 Возвращает CachedDescription
```

<a id="sym-1038713"></a>

## SGraphPinStructInstance::GetEditWrapper

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 193 · function

```
FPinStructEditWrapper * SGraphPinStructInstance::GetEditWrapper() const
```

AST · строки 193–200

```
195 Если (EditWrapperInstance.IsValid() && EditWrapperInstance->IsValid())
197   Возвращает (FPinStructEditWrapper*)EditWrapperInstance->GetStructMemory()
199 Возвращает nullptr
```

<a id="sym-1038714"></a>

## SGraphPinStructInstance::PropertyValueChanged

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinStructInstance.cpp, строка 202 · function

```
void SGraphPinStructInstance::PropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление SaveDefaultValueData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает SaveDefaultValueData()
```

<a id="sym-1038715"></a>

## __anonbddf7f850111::FEditableTextGraphPin::FEditableTextGraphPin

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 14 · function

```
__anonbddf7f850111::FEditableTextGraphPin::FEditableTextGraphPin(UEdGraphPin * InGraphPinObj)
```

AST · строки 14–17

```
15 Инициализирует — : GraphPinObjRef(InGraphPinObj)
16 Пустое тело функции.
```

<a id="sym-1038716"></a>

## __anonbddf7f850111::FEditableTextGraphPin::IsMultiLineText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 19 · function

```
bool __anonbddf7f850111::FEditableTextGraphPin::IsMultiLineText() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1038717"></a>

## __anonbddf7f850111::FEditableTextGraphPin::IsPassword

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 24 · function

```
bool __anonbddf7f850111::FEditableTextGraphPin::IsPassword() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-1038718"></a>

## __anonbddf7f850111::FEditableTextGraphPin::IsReadOnly

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 29 · function

```
bool __anonbddf7f850111::FEditableTextGraphPin::IsReadOnly() const
```

AST · строки 29–37

```
31 Если (const UEdGraphPin* GraphPinObj = GraphPinObjRef.Get())
33   Возвращает GraphPinObj->bDefaultValueIsReadOnly
36 Возвращает false
```

<a id="sym-1038719"></a>

## __anonbddf7f850111::FEditableTextGraphPin::IsDefaultValue

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 39 · function

```
bool __anonbddf7f850111::FEditableTextGraphPin::IsDefaultValue() const
```

AST · строки 39–49

```
41 Если (const UEdGraphPin* GraphPinObj = GraphPinObjRef.Get())
43   Объявляет — FString TextAsString;
44   Вызывает FTextStringHelper::WriteToBuffer(TextAsString, GraphPinObj->DefaultTextValue)
45   Возвращает TextAsString.Equals(GraphPinObj->AutogeneratedDefaultValue, ESearchCase::CaseSensitive)
48 Возвращает false
```

<a id="sym-1038720"></a>

## __anonbddf7f850111::FEditableTextGraphPin::GetToolTipText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 51 · function

```
FText __anonbddf7f850111::FEditableTextGraphPin::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FText::GetEmpty()
```

<a id="sym-1038721"></a>

## __anonbddf7f850111::FEditableTextGraphPin::GetNumTexts

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 56 · function

```
int32 __anonbddf7f850111::FEditableTextGraphPin::GetNumTexts() const
```

AST · строки 56–59

```
58 Возвращает 1
```

<a id="sym-1038722"></a>

## __anonbddf7f850111::FEditableTextGraphPin::GetText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 61 · function

```
FText __anonbddf7f850111::FEditableTextGraphPin::GetText(const int32 InIndex) const
```

AST · строки 61–70

```
63 Вызывает check(InIndex == 0)
64 Если (const UEdGraphPin* GraphPinObj = GraphPinObjRef.Get())
66   Возвращает GraphPinObj->DefaultTextValue
69 Возвращает FText::GetEmpty()
```

<a id="sym-1038723"></a>

## __anonbddf7f850111::FEditableTextGraphPin::SetText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 72 · function

```
void __anonbddf7f850111::FEditableTextGraphPin::SetText(const int32 InIndex,const FText & InText)
```

AST · строки 72–81

```
74 Вызывает check(InIndex == 0)
75 Если (UEdGraphPin* GraphPinObj = GraphPinObjRef.Get())
77   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeTxtPinValue", "Change Text Pin Value"));
78   Вызывает GraphPinObj->Modify()
79   Вызывает GraphPinObj->GetSchema()->TrySetDefaultText(*GraphPinObj, InText)
```

<a id="sym-1038724"></a>

## __anonbddf7f850111::FEditableTextGraphPin::IsValidText

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 83 · function

```
bool __anonbddf7f850111::FEditableTextGraphPin::IsValidText(const FText & InText,FText & OutErrorMsg) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-1038725"></a>

## __anonbddf7f850111::FEditableTextGraphPin::GetStableTextId

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 89 · function

```
void __anonbddf7f850111::FEditableTextGraphPin::GetStableTextId(const int32 InIndex,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey) const
```

AST · строки 89–96

```
91 Вызывает check(InIndex == 0)
92 Если (const UEdGraphPin* GraphPinObj = GraphPinObjRef.Get())
94   Вызывает StaticStableTextId(GraphPinObj->GetOwningNodeUnchecked(), InEditAction, InTextSource, InProposedNamespace, InProposedKey, OutStableNamespace, OutStableKey)
```

<a id="sym-1038726"></a>

## SGraphPinText::Construct

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 104 · function

```
void SGraphPinText::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 104–107

```
106 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1038727"></a>

## SGraphPinText::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.cpp, строка 109 · function

```
TSharedRef<SWidget> SGraphPinText::GetDefaultValueWidget()
```

AST · строки 109–119

```
111 Возвращает SNew(STextPropertyEditableTextBox, MakeShareable(new FEditableTextGraphPin(GraphPinObj))) .Style(FAppStyle::Get(), "Graph.EditableTextBox") .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .WrapTextAt(400.0f) .MinDesiredWidth(18.0f) .MaxDesiredHeight(200.0f)
```

<a id="sym-1038728"></a>

## SGraphPinText::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.h, строка 15 · function

```
SGraphPinText::SLATE_BEGIN_ARGS(SGraphPinText)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1038729"></a>

## SGraphPinText::SLATE_END_ARGS

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.h, строка 16 · prototype

```
SGraphPinText::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1038730"></a>

## SGraphPinText::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/KismetPins/SGraphPinText.h, строка 22 · prototype

```
TSharedRef<SWidget> SGraphPinText::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038727)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1038731"></a>

## SNameComboBox::Construct

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 12 · function

```
void SNameComboBox::Construct(const FArguments & InArgs)
```

AST · строки 12–37

```
14 Записывает в SelectionChanged значение InArgs._OnSelectionChanged
15 Записывает в GetTextLabelForItem значение InArgs._OnGetNameLabelForItem
16 Записывает в Font значение InArgs._Font
19 Операция — this->ChildSlot [ SAssignNew(NameCombo, SComboBox< TSharedPtr<FName> > ) .ComboBoxStyle(InArgs._ComboBoxStyle) .OptionsSource(InArgs._OptionsSource) .OnGenerateWidget(this, &SNameComboBox::MakeItemWidget) .OnSelectionChanged(this, &SNameComboBox::OnSelectionChanged) .OnComboBoxOpening(InArgs._OnComboBoxOpening) .InitiallySelectedItem(InArgs._InitiallySelectedItem) .ContentPadding(InArgs._ContentPadding) [ SNew(STextBlock) .ColorAndOpacity(InArgs._ColorAndOpacity) .Text(this, &SNameComboBox::GetSelectedNameLabel) .Font(InArgs._Font) ] ]
36 Записывает в SelectedItem значение NameCombo->GetSelectedItem()
```

<a id="sym-1038732"></a>

## SNameComboBox::GetItemNameLabel

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 39 · function

```
FText SNameComboBox::GetItemNameLabel(TSharedPtr<FName> NameItem) const
```

AST · строки 39–49

```
41 Если (!NameItem.IsValid())
43   Возвращает FText::GetEmpty()
46 Возвращает (GetTextLabelForItem.IsBound()) ? FText::FromString(GetTextLabelForItem.Execute(NameItem)) : FText::FromName(*NameItem)
```

<a id="sym-1038733"></a>

## SNameComboBox::GetSelectedNameLabel

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 51 · function

```
FText SNameComboBox::GetSelectedNameLabel() const
```

AST · строки 51–55

```
53 Объявляет — TSharedPtr<FName> StringItem = NameCombo->GetSelectedItem();
54 Возвращает GetItemNameLabel(StringItem)
```

<a id="sym-1038734"></a>

## SNameComboBox::MakeItemWidget

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 57 · function

```
TSharedRef<SWidget> SNameComboBox::MakeItemWidget(TSharedPtr<FName> NameItem)
```

AST · строки 57–64

```
59 Вызывает check( NameItem.IsValid() )
61 Возвращает SNew(STextBlock) .Text(this, &SNameComboBox::GetItemNameLabel, NameItem) .Font(Font)
```

<a id="sym-1038735"></a>

## SNameComboBox::OnSelectionChanged

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 66 · function

```
void SNameComboBox::OnSelectionChanged(TSharedPtr<FName> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 66–73

```
68 Если (Selection.IsValid())
70   Записывает в SelectedItem значение Selection
72 Вызывает SelectionChanged.ExecuteIfBound(Selection, SelectInfo)
```

<a id="sym-1038736"></a>

## SNameComboBox::SetSelectedItem

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 75 · function

```
void SNameComboBox::SetSelectedItem(TSharedPtr<FName> NewSelection)
```

Передаёт управление NameCombo->SetSelectedItem с аргументами NewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает NameCombo->SetSelectedItem(NewSelection)
```

<a id="sym-1038737"></a>

## SNameComboBox::RefreshOptions

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 80 · function

```
void SNameComboBox::RefreshOptions()
```

Передаёт управление NameCombo->RefreshOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает NameCombo->RefreshOptions()
```

<a id="sym-1038738"></a>

## SNameComboBox::ClearSelection

Source/Editor/GraphEditor/Private/KismetPins/SNameComboBox.cpp, строка 85 · function

```
void SNameComboBox::ClearSelection()
```

Передаёт управление NameCombo->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает NameCombo->ClearSelection()
```

<a id="sym-1038739"></a>

## FNodeFactory::CreateNodeWidget

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 87 · function

```
TSharedPtr<SGraphNode> FNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

AST · строки 87–194

```
89 Вызывает check(InNode != NULL)
93 Объявляет — TSharedPtr<SGraphNode> NodeCreatedResult = InNode->CreateVisualWidget();
94 Если (NodeCreatedResult.IsValid())
96   Возвращает NodeCreatedResult
101 Цикл — for (auto FactoryIt = FEdGraphUtilities::VisualNodeFactories.CreateIterator(); FactoryIt; ++FactoryIt)
103   Объявляет — TSharedPtr<FGraphPanelNodeFactory> FactoryPtr = *FactoryIt;
104   Если (FactoryPtr.IsValid())
106     Объявляет — TSharedPtr<SGraphNode> ResultVisualNode = FactoryPtr->CreateNode(InNode);
107     Если (ResultVisualNode.IsValid())
109       Возвращает ResultVisualNode
114 Если (UK2Node* K2Node = Cast<UK2Node>(InNode))
116   Если (UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(InNode))
118     Возвращает SNew(SGraphNodeK2Composite, CompositeNode)
120   Иначе
120     Если (K2Node->DrawNodeAsVariable())
122       Возвращает SNew(SGraphNodeK2Var, K2Node)
124     Иначе
124       Если (UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(InNode))
126         Возвращает SNew(SGraphNodeSwitchStatement, SwitchNode)
128       Иначе
128         Если (UK2Node_PromotableOperator* PromotableOperator = Cast<UK2Node_PromotableOperator>(InNode))
130           Возвращает SNew(SGraphNodePromotableOperator, PromotableOperator)
132         Иначе
132           Если (InNode->GetClass()->ImplementsInterface(UK2Node_AddPinInterface::StaticClass()))
134             Возвращает SNew(SGraphNodeK2Sequence, CastChecked<UK2Node>(InNode))
136           Иначе
136             Если (UK2Node_Timeline* TimelineNode = Cast<UK2Node_Timeline>(InNode))
138               Возвращает SNew(SGraphNodeK2Timeline, TimelineNode)
140             Иначе
140               Если (UK2Node_SpawnActor* SpawnActorNode = Cast<UK2Node_SpawnActor>(InNode))
142                 Возвращает SNew(SGraphNodeSpawnActor, SpawnActorNode)
144               Иначе
144                 Если (UK2Node_SpawnActorFromClass* SpawnActorNodeFromClass = Cast<UK2Node_SpawnActorFromClass>(InNode))
146                   Возвращает SNew(SGraphNodeSpawnActorFromClass, SpawnActorNodeFromClass)
148                 Иначе
148                   Если (UK2Node_CreateDelegate* CreateDelegateNode = Cast<UK2Node_CreateDelegate>(InNode))
150                     Возвращает SNew(SGraphNodeK2CreateDelegate, CreateDelegateNode)
152                   Иначе
152                     Если (UK2Node_CallMaterialParameterCollectionFunction* CallFunctionNode = Cast<UK2Node_CallMaterialParameterCollectionFunction>(InNode))
154                       Возвращает SNew(SGraphNodeCallParameterCollectionFunction, CallFunctionNode)
156                     Иначе
156                       Если (UK2Node_Event* EventNode = Cast<UK2Node_Event>(InNode))
158                         Возвращает SNew(SGraphNodeK2Event, EventNode)
160                       Иначе
160                         Если (UK2Node_FormatText* FormatTextNode = Cast<UK2Node_FormatText>(InNode))
162                           Возвращает SNew(SGraphNodeFormatText, FormatTextNode)
164                         Иначе
164                           Если (UK2Node_Knot* Knot = Cast<UK2Node_Knot>(InNode))
166                             Возвращает SNew(SGraphNodeKnot, Knot)
168                           Иначе
168                             Если (UK2Node_MakeStruct* MakeStruct = Cast<UK2Node_MakeStruct>(InNode))
170                               Возвращает SNew(SGraphNodeMakeStruct, MakeStruct)
172                             Иначе
172                               Если (UK2Node_Copy* CopyNode = Cast<UK2Node_Copy>(InNode))
174                                 Возвращает SNew(SGraphNodeK2Copy, CopyNode)
176                               Иначе
178                                 Возвращает SNew(SGraphNodeK2Default, K2Node)
181 Иначе
181   Если (UEdGraphNode_Documentation* DocNode = Cast<UEdGraphNode_Documentation>(InNode))
183     Возвращает SNew(SGraphNodeDocumentation, DocNode)
185   Иначе
185     Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(InNode))
187       Возвращает SNew(SGraphNodeComment, CommentNode)
189     Иначе
191       Возвращает SNew(SGraphNodeDefault) .GraphNodeObj(InNode)
```

<a id="sym-1038740"></a>

## FNodeFactory::CreatePinWidget

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 196 · function

```
TSharedPtr<SGraphPin> FNodeFactory::CreatePinWidget(UEdGraphPin * InPin)
```

AST · строки 196–225

```
198 Вызывает check(InPin != NULL)
201 Цикл — for (auto FactoryIt = FEdGraphUtilities::VisualPinFactories.CreateIterator(); FactoryIt; ++FactoryIt)
203   Объявляет — TSharedPtr<FGraphPanelPinFactory> FactoryPtr = *FactoryIt;
204   Если (FactoryPtr.IsValid())
206     Объявляет — TSharedPtr<SGraphPin> ResultVisualPin = FactoryPtr->CreatePin(InPin);
207     Если (ResultVisualPin.IsValid())
209       Возвращает ResultVisualPin
214 Если (const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(InPin->GetSchema()))
216   Объявляет — TSharedPtr<SGraphPin> K2PinWidget = CreateK2PinWidget(InPin);
217   Если (K2PinWidget.IsValid())
219     Возвращает K2PinWidget
224 Возвращает SNew(SGraphPin, InPin)
```

<a id="sym-1038741"></a>

## FNodeFactory::CreateK2PinWidget

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 228 · function

```
TSharedPtr<SGraphPin> FNodeFactory::CreateK2PinWidget(UEdGraphPin * InPin)
```

AST · строки 228–342

```
230 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
232   Возвращает SNew(SGraphPinBool, InPin)
234 Иначе
234   Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Text)
236     Возвращает SNew(SGraphPinText, InPin)
238   Иначе
238     Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec)
240       Возвращает SNew(SGraphPinExec, InPin)
242     Иначе
242       Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
244         Объявляет — const UClass* ObjectMetaClass = Cast<UClass>(InPin->PinType.PinSubCategoryObject.Get());
245         Если (ObjectMetaClass && ObjectMetaClass->IsChildOf<UScriptStruct>())
247           Возвращает SNew(SGraphPinStruct, InPin)
249         Иначе
251           Возвращает SNew(SGraphPinObject, InPin)
254       Иначе
254         Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface)
256           Возвращает SNew(SGraphPinObject, InPin)
258         Иначе
258           Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject)
260             Возвращает SNew(SGraphPinObject, InPin)
262           Иначе
262             Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Class)
264               Возвращает SNew(SGraphPinClass, InPin)
266             Иначе
266               Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass)
268                 Возвращает SNew(SGraphPinClass, InPin)
270               Иначе
270                 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Int)
272                   Возвращает SNew(SGraphPinInteger, InPin)
274                 Иначе
274                   Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Int64)
276                     Возвращает SNew(SGraphPinNum<int64>, InPin)
278                   Иначе
278                     Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
280                       Возвращает SNew(SGraphPinNum<double>, InPin)
282                     Иначе
282                       Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_String || InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Name)
284                         Возвращает SNew(SGraphPinString, InPin)
286                       Иначе
286                         Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
289                           Объявляет — UScriptStruct* ColorStruct = TBaseStructure<FLinearColor>::Get();
290                           Объявляет — UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
291                           Объявляет — UScriptStruct* Vector3fStruct = TVariantStructure<FVector3f>::Get();
292                           Объявляет — UScriptStruct* Vector2DStruct = TBaseStructure<FVector2D>::Get();
293                           Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
295                           Если (InPin->PinType.PinSubCategoryObject == ColorStruct)
297                             Возвращает SNew(SGraphPinColor, InPin)
299                           Иначе
299                             Если ((InPin->PinType.PinSubCategoryObject == VectorStruct) || (InPin->PinType.PinSubCategoryObject == Vector3fStruct) || (InPin->PinType.PinSubCategoryObject == RotatorStruct))
301                               Возвращает SNew(SGraphPinVector<double>, InPin)
303                             Иначе
303                               Если (InPin->PinType.PinSubCategoryObject == Vector2DStruct)
305                                 Возвращает SNew(SGraphPinVector2D<double>, InPin)
307                               Иначе
307                                 Если (InPin->PinType.PinSubCategoryObject == FKey::StaticStruct())
309                                   Возвращает SNew(SGraphPinKey, InPin)
311                                 Иначе
311                                   Если (InPin->PinType.PinSubCategoryObject == FCollisionProfileName::StaticStruct())
313                                     Возвращает SNew(SGraphPinCollisionProfile, InPin)
316                         Иначе
316                           Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
319                             Если ((InPin->PinType.PinSubCategoryObject != NULL) && (InPin->PinType.PinSubCategoryObject->IsA(UEnum::StaticClass())))
321                               Возвращает SNew(SGraphPinEnum, InPin)
323                             Иначе
325                               Возвращает SNew(SGraphPinInteger, InPin)
328                           Иначе
328                             Если ((InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard) && (InPin->PinType.PinSubCategory == UEdGraphSchema_K2::PSC_Index))
330                               Возвращает SNew(SGraphPinIndex, InPin)
332                             Иначе
332                               Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_MCDelegate)
334                                 Возвращает SNew(SGraphPinString, InPin)
336                               Иначе
336                                 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_FieldPath)
338                                   Возвращает SNew(SGraphPinString, InPin)
341 Возвращает nullptr
```

<a id="sym-1038742"></a>

## FNodeFactory::CreateConnectionPolicy

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 344 · function

```
FConnectionDrawingPolicy * FNodeFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 344–384

```
346 Объявляет — FConnectionDrawingPolicy* ConnectionDrawingPolicy;
349 Записывает в ConnectionDrawingPolicy значение Schema->CreateConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
352 Если (!ConnectionDrawingPolicy)
354   Перебор — for (TSharedPtr<FGraphPanelPinConnectionFactory> FactoryPtr : FEdGraphUtilities::VisualPinConnectionFactories)
356     Если (FactoryPtr.IsValid())
358       Записывает в ConnectionDrawingPolicy значение FactoryPtr->CreateConnectionPolicy(Schema, InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
360       Если (ConnectionDrawingPolicy)
362         Выходит из ближайшего цикла или switch — break;
370 Если (!ConnectionDrawingPolicy)
372   Если (Schema->IsA(UEdGraphSchema_K2::StaticClass()))
374     Записывает в ConnectionDrawingPolicy значение new FKismetConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
376   Иначе
378     Записывает в ConnectionDrawingPolicy значение new FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements)
383 Возвращает ConnectionDrawingPolicy
```

<a id="sym-1038743"></a>

## FGraphNodeFactory::CreateNodeWidget

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 386 · function

```
TSharedPtr<SGraphNode> FGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

Возвращает результат FNodeFactory::CreateNodeWidget с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает FNodeFactory::CreateNodeWidget(InNode)
```

<a id="sym-1038744"></a>

## FGraphNodeFactory::CreatePinWidget

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 391 · function

```
TSharedPtr<SGraphPin> FGraphNodeFactory::CreatePinWidget(UEdGraphPin * InPin)
```

Возвращает результат FNodeFactory::CreatePinWidget с аргументами InPin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает FNodeFactory::CreatePinWidget(InPin)
```

<a id="sym-1038745"></a>

## FGraphNodeFactory::CreateConnectionPolicy

Source/Editor/GraphEditor/Private/NodeFactory.cpp, строка 396 · function

```
FConnectionDrawingPolicy * FGraphNodeFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

Возвращает результат FNodeFactory::CreateConnectionPolicy с аргументами Schema, InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает FNodeFactory::CreateConnectionPolicy(Schema, InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-1038746"></a>

## SCommentBubble::Construct

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 60 · function

```
void SCommentBubble::Construct(const FArguments & InArgs)
```

AST · строки 60–91

```
62 Вызывает check( InArgs._Text.IsBound() )
63 Вызывает check( InArgs._GraphNode )
65 Записывает в GraphNode значение InArgs._GraphNode
66 Записывает в CommentAttribute значение InArgs._Text
67 Записывает в OnTextCommittedDelegate значение InArgs._OnTextCommitted
68 Записывает в OnToggledDelegate значение InArgs._OnToggled
69 Записывает в ColorAndOpacity значение InArgs._ColorAndOpacity
70 Записывает в bAllowPinning значение InArgs._AllowPinning
71 Записывает в bEnableTitleBarBubble значение InArgs._EnableTitleBarBubble
72 Записывает в bEnableBubbleCtrls значение InArgs._EnableBubbleCtrls
73 Записывает в bInvertLODCulling значение InArgs._InvertLODCulling
74 Записывает в GraphLOD значение InArgs._GraphLOD
75 Записывает в IsGraphNodeHovered значение InArgs._IsGraphNodeHovered
76 Записывает в HintText значение InArgs._HintText.IsSet() ? InArgs._HintText : NSLOCTEXT( "CommentBubble", "EditCommentHint", "Click to edit" )
77 Записывает в OpacityValue значение SCommentBubbleDefs::FadeDelay
79 Записывает в ToggleButtonCheck значение InArgs._ToggleButtonCheck.IsBound() ? InArgs._ToggleButtonCheck : TAttribute<ECheckBoxState>( this, &SCommentBubble::GetToggleButtonCheck )
82 Вызывает SetForegroundColor(FStyleColors::Foreground)
83 Записывает в BubbleLuminance значение 0.0f
86 Записывает в CachedComment значение CommentAttribute.Get()
87 Записывает в CachedCommentText значение FText::FromString( CachedComment )
90 Вызывает UpdateBubble()
```

<a id="sym-1038747"></a>

## SCommentBubble::OnCursorQuery

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 93 · function

```
FCursorReply SCommentBubble::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 93–103

```
95 Объявляет — const FVector2f Size( GetDesiredSize().X, GetDesiredSize().Y - SCommentBubbleDefs::BubbleArrowHeight );
96 Объявляет — const FSlateRect TestRect( MyGeometry.AbsolutePosition, MyGeometry.AbsolutePosition + Size );
98 Если ( TestRect.ContainsPoint( CursorEvent.GetScreenSpacePosition() ))
100   Возвращает FCursorReply::Cursor( EMouseCursor::TextEditBeam )
102 Возвращает FCursorReply::Cursor( EMouseCursor::Default )
```

<a id="sym-1038748"></a>

## SCommentBubble::Tick

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 105 · function

```
void SCommentBubble::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 105–143

```
107 Вызывает SCompoundWidget::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
110 Объявляет — const bool bNodeEditable = !IsReadOnly();
111 Объявляет — const bool bEnableTitleHintBubble = bEnableTitleBarBubble && bNodeEditable;
112 Объявляет — const bool bTitleBarBubbleVisible = bEnableTitleHintBubble && IsGraphNodeHovered.IsBound();
114 Если ( bTitleBarBubbleVisible || IsBubbleVisible() )
116   Объявляет — const FLinearColor BubbleColor = GetBubbleColor().GetSpecifiedColor() * SCommentBubbleDefs::LuminanceCoEff;
117   Записывает в BubbleLuminance значение BubbleColor.R + BubbleColor.G + BubbleColor.B
118   Вызывает SetForegroundColor(BubbleLuminance < 0.5f ? FStyleColors::Foreground : FStyleColors::Background)
121 Вызывает TickVisibility(InCurrentTime, InDeltaTime)
123 Если ( CachedComment != CommentAttribute.Get() )
125   Записывает в CachedComment значение CommentAttribute.Get()
126   Записывает в CachedCommentText значение FText::FromString( CachedComment )
129   Если ( !bInvertLODCulling )
132     Если (CachedComment.IsEmpty() == GraphNode->bCommentBubbleVisible)
134       Вызывает OnCommentBubbleToggle(CachedComment.IsEmpty() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked)
136     Иначе
139       Вызывает UpdateBubble()
```

<a id="sym-1038749"></a>

## SCommentBubble::TickVisibility

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 145 · function

```
void SCommentBubble::TickVisibility(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 145–175

```
147 Если ( !GraphNode->bCommentBubbleVisible )
149   Объявляет — const bool bNodeEditable = !IsReadOnly();
150   Объявляет — const bool bEnableTitleHintBubble = bEnableTitleBarBubble && bNodeEditable;
151   Объявляет — const bool bTitleBarBubbleVisible = bEnableTitleHintBubble && IsGraphNodeHovered.IsBound();
153   Если ( bTitleBarBubbleVisible )
155     Объявляет — const bool bIsCommentHovered = IsHovered() || IsGraphNodeHovered.Execute();
157     Если ( bIsCommentHovered )
159       Если ( OpacityValue < 1.f )
161         Объявляет — const float FadeUpAmt = InDeltaTime * SCommentBubbleDefs::FadeDownSpeed;
162         Записывает в OpacityValue значение FMath::Min( OpacityValue + FadeUpAmt, 1.f )
165     Иначе
167       Если ( OpacityValue > SCommentBubbleDefs::FadeDelay )
169         Объявляет — const float FadeDownAmt = InDeltaTime * SCommentBubbleDefs::FadeDownSpeed;
170         Записывает в OpacityValue значение FMath::Max( OpacityValue - FadeDownAmt, SCommentBubbleDefs::FadeDelay )
```

<a id="sym-1038750"></a>

## SCommentBubble::UpdateBubble

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 176 · function

```
void SCommentBubble::UpdateBubble()
```

AST · строки 176–342

```
178 Если ( GraphNode->bCommentBubbleVisible )
180   Объявляет — const FSlateBrush* CommentCalloutArrowBrush = FAppStyle::GetBrush(TEXT("Graph.Node.CommentArrow"));
181   Объявляет — const FMargin BubblePadding = FAppStyle::GetMargin( TEXT("Graph.Node.Comment.BubbleWidgetMargin"));
182   Объявляет — const FMargin PinIconPadding = FAppStyle::GetMargin( TEXT("Graph.Node.Comment.PinIconPadding"));
183   Объявляет — const FMargin BubbleOffset = FAppStyle::GetMargin( TEXT("Graph.Node.Comment.BubbleOffset"));
185   Объявляет — TSharedPtr<SWidget> BubbleControls = SNullWidget::NullWidget;
187   Если ( bEnableBubbleCtrls )
189     Если ( bAllowPinning )
191       Операция — SAssignNew( BubbleControls, SVerticalBox ) .Visibility( this, &SCommentBubble::GetBubbleVisibility ) +SVerticalBox::Slot() .Padding( 1.f ) .AutoHeight() .VAlign( VAlign_Top ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( PinIconPadding ) [ SNew( SCheckBox ) .Style( &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>( "CommentBubblePin" )) .IsChecked( this, &SCommentBubble::GetPinnedButtonCheck ) .OnCheckStateChanged( this, &SCommentBubble::OnPinStateToggle ) .ToolTipText( this, &SCommentBubble::GetScaleButtonTooltip ) .Cursor( EMouseCursor::Default ) .ForegroundColor( this, &SCommentBubble::GetForegroundColor ) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding( 1.f ) .VAlign( VAlign_Top ) [ SNew( SCheckBox ) .Style( &FAppStyle::Get().GetWidgetStyle< FCheckBoxStyle >( "CommentBubbleButton" )) .IsChecked( ToggleButtonCheck ) .OnCheckStateChanged( this, &SCommentBubble::OnCommentBubbleToggle ) .ToolTipText( NSLOCTEXT( "CommentBubble", "ToggleCommentTooltip", "Toggle Comment Bubble" )) .Cursor( EMouseCursor::Default ) .ForegroundColor(FStyleColors::Foreground) ]
226     Иначе
228       Операция — SAssignNew( BubbleControls, SVerticalBox ) .Visibility( this, &SCommentBubble::GetBubbleVisibility ) +SVerticalBox::Slot() .AutoHeight() .Padding( 1.f ) .VAlign( VAlign_Top ) [ SNew( SCheckBox ) .Style( &FAppStyle::Get().GetWidgetStyle< FCheckBoxStyle >( "CommentBubbleButton" )) .IsChecked( ToggleButtonCheck ) .OnCheckStateChanged( this, &SCommentBubble::OnCommentBubbleToggle ) .ToolTipText( NSLOCTEXT( "CommentBubble", "ToggleCommentTooltip", "Toggle Comment Bubble" )) .Cursor( EMouseCursor::Default ) .ForegroundColor( FStyleColors::Foreground ) ]
246   Операция — ChildSlot [ SNew(SVerticalBox) .Visibility( this, &SCommentBubble::GetBubbleVisibility ) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush( TEXT("Graph.Node.CommentBubble")) ) .ColorAndOpacity( this, &SCommentBubble::GetBubbleColor ) ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( BubblePadding ) .AutoWidth() [ SAssignNew(TextBlock, SMultiLineEditableTextBox) .Text(MakeAttributeLambda([this] { return CachedCommentText; })) .Style(FAppStyle::Get(), "Graph.CommentBubble.EditableText") .HintText( NSLOCTEXT( "CommentBubble", "EditCommentHint", "Click to edit" )) .IsReadOnly(this, &SCommentBubble::IsReadOnly) .SelectAllTextWhenFocused( true ) .RevertTextOnEscape( true ) .ClearKeyboardFocusOnCommit( true ) .ModiferKeyForNewLine(EModifierKey::Shift) .OnTextCommitted(this, &SCommentBubble::OnCommentTextCommitted) .ForegroundColor(this, &SCommentBubble::GetTextForegroundColor) .ReadOnlyForegroundColor(this, &SCommentBubble::GetReadOnlyTextForegroundColor) .BackgroundColor(this, &SCommentBubble::GetTextBackgroundColor) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Right ) .Padding( 0.f ) [ BubbleControls.ToSharedRef() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( BubbleOffset ) .MaxWidth( CommentCalloutArrowBrush->ImageSize.X ) [ SNew(SImage) .Image( CommentCalloutArrowBrush ) .ColorAndOpacity( this, &SCommentBubble::GetBubbleColor ) ] ] ]
312 Иначе
314   Объявляет — TSharedPtr<SWidget> TitleBarBubble = SNullWidget::NullWidget;
316   Если ( bEnableTitleBarBubble )
318     Объявляет — const FMargin BubbleOffset = FAppStyle::GetMargin( TEXT("Graph.Node.Comment.BubbleOffset"));
320     Операция — SAssignNew( TitleBarBubble, SHorizontalBox ) .Visibility( this, &SCommentBubble::GetToggleButtonVisibility ) +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Center ) .VAlign( VAlign_Top ) .Padding( BubbleOffset ) [ SNew( SCheckBox ) .Style( &FAppStyle::Get().GetWidgetStyle< FCheckBoxStyle >( "CommentTitleButton" )) .IsChecked( ToggleButtonCheck ) .OnCheckStateChanged( this, &SCommentBubble::OnCommentBubbleToggle ) .ToolTipText( NSLOCTEXT( "CommentBubble", "ToggleCommentTooltip", "Toggle Comment Bubble" )) .Cursor( EMouseCursor::Default ) .ForegroundColor( this, &SCommentBubble::GetToggleButtonColor ) ]
337   Операция — ChildSlot [ TitleBarBubble.ToSharedRef() ]
```

<a id="sym-1038751"></a>

## SCommentBubble::UpdateBubble::__anond77661f00102

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 274 · function

```
SCommentBubble::UpdateBubble::__anond77661f00102
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [this]
274 Возвращает CachedCommentText
```

<a id="sym-1038752"></a>

## SCommentBubble::TextBlockHasKeyboardFocus

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 344 · function

```
bool SCommentBubble::TextBlockHasKeyboardFocus() const
```

AST · строки 344–351

```
346 Если (TextBlock.IsValid())
348   Возвращает TextBlock->HasKeyboardFocus()
350 Возвращает false
```

<a id="sym-1038753"></a>

## SCommentBubble::GetOffset

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 353 · function

```
FVector2D SCommentBubble::GetOffset() const
```

AST · строки 353–356

```
355 Возвращает FVector2D(GetOffset2f())
```

<a id="sym-1038754"></a>

## SCommentBubble::GetOffset2f

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 358 · function

```
FVector2f SCommentBubble::GetOffset2f() const
```

AST · строки 358–361

```
360 Возвращает FVector2f( 0.f, -GetDesiredSize().Y )
```

<a id="sym-1038755"></a>

## SCommentBubble::GetArrowCenterOffset

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 363 · function

```
float SCommentBubble::GetArrowCenterOffset() const
```

AST · строки 363–373

```
365 Объявляет — float CentreOffset = GraphNode->bCommentBubbleVisible ? SCommentBubbleDefs::ArrowCentreOffset : SCommentBubbleDefs::ToggleButtonCentreOffset;
366 Объявляет — const bool bVisibleAndUnpinned = !GraphNode->bCommentBubblePinned && GraphNode->bCommentBubbleVisible;
367 Если (bVisibleAndUnpinned && GraphNode->DEPRECATED_NodeWidget.IsValid())
369   Объявляет — TSharedPtr<SGraphPanel> GraphPanel = GraphNode->DEPRECATED_NodeWidget.Pin()->GetOwnerPanel();
370   Обновляет CentreOffset операцией *= с GraphPanel.IsValid() ? GraphPanel->GetZoomAmount() : 1.f
372 Возвращает CentreOffset
```

<a id="sym-1038756"></a>

## SCommentBubble::GetSize

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 375 · function

```
FVector2D SCommentBubble::GetSize() const
```

AST · строки 375–378

```
377 Возвращает FVector2D(GetSize2f())
```

<a id="sym-1038757"></a>

## SCommentBubble::GetSize2f

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 380 · function

```
FVector2f SCommentBubble::GetSize2f() const
```

Возвращает результат GetDesiredSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает GetDesiredSize()
```

<a id="sym-1038758"></a>

## SCommentBubble::IsBubbleVisible

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 385 · function

```
bool SCommentBubble::IsBubbleVisible() const
```

AST · строки 385–396

```
387 Объявляет — EGraphRenderingLOD::Type CurrLOD = GraphLOD.Get();
388 Объявляет — const bool bShowScaled = CurrLOD > EGraphRenderingLOD::LowDetail;
389 Объявляет — const bool bShowPinned = CurrLOD <= EGraphRenderingLOD::MediumDetail;
391 Если ( bAllowPinning && !bInvertLODCulling )
393   Возвращает GraphNode->bCommentBubblePinned ? true : bShowScaled
395 Возвращает bInvertLODCulling ? bShowPinned : !bShowPinned
```

<a id="sym-1038759"></a>

## SCommentBubble::IsScalingAllowed

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 398 · function

```
bool SCommentBubble::IsScalingAllowed() const
```

AST · строки 398–401

```
400 Возвращает !GraphNode->bCommentBubblePinned || !GraphNode->bCommentBubbleVisible
```

<a id="sym-1038760"></a>

## SCommentBubble::GetScaleButtonTooltip

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 403 · function

```
FText SCommentBubble::GetScaleButtonTooltip() const
```

AST · строки 403–413

```
405 Если ( GraphNode->bCommentBubblePinned )
407   Возвращает NSLOCTEXT( "CommentBubble", "AllowScaleButtonTooltip", "Allow this bubble to scale with zoom" )
409 Иначе
411   Возвращает NSLOCTEXT( "CommentBubble", "PreventScaleButtonTooltip", "Prevent this bubble scaling with zoom" )
```

<a id="sym-1038761"></a>

## SCommentBubble::GetToggleButtonColor

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 415 · function

```
FSlateColor SCommentBubble::GetToggleButtonColor() const
```

AST · строки 415–419

```
417 Объявляет — const FLinearColor BubbleColor = ColorAndOpacity.Get().GetSpecifiedColor();
418 Возвращает FLinearColor( 1.f, 1.f, 1.f, OpacityValue * OpacityValue )
```

<a id="sym-1038762"></a>

## SCommentBubble::GetBubbleColor

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 421 · function

```
FSlateColor SCommentBubble::GetBubbleColor() const
```

AST · строки 421–430

```
423 Объявляет — FLinearColor ReturnColor = ColorAndOpacity.Get().GetSpecifiedColor();
425 Если (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || GraphNode->IsNodeUnrelated())
427   Обновляет ReturnColor.A операцией *= с 0.6f
429 Возвращает ReturnColor
```

<a id="sym-1038763"></a>

## SCommentBubble::OnCommentTextCommitted

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 431 · function

```
void SCommentBubble::OnCommentTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 431–439

```
433 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
435   Записывает в CachedComment значение NewText.ToString()
436   Записывает в CachedCommentText значение NewText
437   Вызывает OnTextCommittedDelegate.ExecuteIfBound(CachedCommentText, CommitInfo)
```

<a id="sym-1038764"></a>

## SCommentBubble::GetTextBackgroundColor

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 441 · function

```
FSlateColor SCommentBubble::GetTextBackgroundColor() const
```

AST · строки 441–444

```
443 Возвращает TextBlock->HasKeyboardFocus() ? FSlateColor::UseStyle() : SCommentBubbleDefs::TextClearBackground
```

<a id="sym-1038765"></a>

## SCommentBubble::GetTextForegroundColor

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 446 · function

```
FSlateColor SCommentBubble::GetTextForegroundColor() const
```

AST · строки 446–456

```
448 Если (TextBlock->HasKeyboardFocus())
450   Возвращает BubbleLuminance < 0.5f ? FStyleColors::Background : FStyleColors::Foreground
452 Иначе
454   Возвращает BubbleLuminance < 0.5f ? FStyleColors::Foreground : FStyleColors::Background
```

<a id="sym-1038766"></a>

## SCommentBubble::GetReadOnlyTextForegroundColor

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 458 · function

```
FSlateColor SCommentBubble::GetReadOnlyTextForegroundColor() const
```

AST · строки 458–461

```
460 Возвращает TextBlock->HasKeyboardFocus() ? FStyleColors::Foreground : FSlateColor::UseStyle()
```

<a id="sym-1038767"></a>

## SCommentBubble::GetToggleButtonVisibility

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 463 · function

```
EVisibility SCommentBubble::GetToggleButtonVisibility() const
```

AST · строки 463–472

```
465 Объявляет — EVisibility ButtonVisibility = EVisibility::Collapsed;
467 Если ( OpacityValue > 0.f && !GraphNode->bCommentBubbleVisible )
469   Записывает в ButtonVisibility значение EVisibility::Visible
471 Возвращает ButtonVisibility
```

<a id="sym-1038768"></a>

## SCommentBubble::GetBubbleVisibility

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 474 · function

```
EVisibility SCommentBubble::GetBubbleVisibility() const
```

AST · строки 474–477

```
476 Возвращает IsBubbleVisible() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1038769"></a>

## SCommentBubble::GetToggleButtonCheck

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 479 · function

```
ECheckBoxState SCommentBubble::GetToggleButtonCheck() const
```

AST · строки 479–487

```
481 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
482 Если ( GraphNode )
484   Записывает в CheckState значение GraphNode->bCommentBubbleVisible ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
486 Возвращает CheckState
```

<a id="sym-1038770"></a>

## SCommentBubble::OnCommentBubbleToggle

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 489 · function

```
void SCommentBubble::OnCommentBubbleToggle(ECheckBoxState State)
```

AST · строки 489–499

```
491 Объявляет — const bool bNewVisibilityState = (State == ECheckBoxState::Checked);
492 Если ( !IsReadOnly() && bNewVisibilityState != GraphNode->bCommentBubbleVisible)
494   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT( "CommentBubble", "BubbleVisibility", "Comment Bubble Visibility" ) );
495   Вызывает GraphNode->Modify()
496   Вызывает SetCommentBubbleVisibility(bNewVisibilityState)
497   Вызывает OnToggledDelegate.ExecuteIfBound(GraphNode->bCommentBubbleVisible)
```

<a id="sym-1038771"></a>

## SCommentBubble::SetCommentBubbleVisibility

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 501 · function

```
void SCommentBubble::SetCommentBubbleVisibility(bool bVisible)
```

AST · строки 501–509

```
503 Если (!IsReadOnly() && bVisible != GraphNode->bCommentBubbleVisible)
505   Записывает в GraphNode->bCommentBubbleVisible значение bVisible
506   Записывает в OpacityValue значение 0.f
507   Вызывает UpdateBubble()
```

<a id="sym-1038772"></a>

## SCommentBubble::GetPinnedButtonCheck

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 511 · function

```
ECheckBoxState SCommentBubble::GetPinnedButtonCheck() const
```

AST · строки 511–519

```
513 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
514 Если ( GraphNode )
516   Записывает в CheckState значение GraphNode->bCommentBubblePinned ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
518 Возвращает CheckState
```

<a id="sym-1038773"></a>

## SCommentBubble::OnPinStateToggle

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 521 · function

```
void SCommentBubble::OnPinStateToggle(ECheckBoxState State) const
```

AST · строки 521–529

```
523 Если ( !IsReadOnly() )
525   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT( "CommentBubble", "BubblePinned", "Comment Bubble Pin" ) );
526   Вызывает GraphNode->Modify()
527   Записывает в GraphNode->bCommentBubblePinned значение State == ECheckBoxState::Checked
```

<a id="sym-1038774"></a>

## SCommentBubble::IsReadOnly

Source/Editor/GraphEditor/Private/SCommentBubble.cpp, строка 531 · function

```
bool SCommentBubble::IsReadOnly() const
```

AST · строки 531–539

```
533 Объявляет — bool bReadOnly = true;
534 Если (GraphNode && GraphNode->DEPRECATED_NodeWidget.IsValid())
536   Записывает в bReadOnly значение !GraphNode->DEPRECATED_NodeWidget.Pin()->IsNodeEditable()
538 Возвращает bReadOnly
```

<a id="sym-1038775"></a>

## SCategoryHeaderTableRow::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 75 · function

```
SCategoryHeaderTableRow::SLATE_BEGIN_ARGS(SCategoryHeaderTableRow)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1038776"></a>

## SCategoryHeaderTableRow::SLATE_DEFAULT_SLOT

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 77 · function

```
SCategoryHeaderTableRow::SLATE_DEFAULT_SLOT(typename SCategoryHeaderTableRow::FArguments,Content)
```

Границы Ctags с фрагментами · строки 77–112

```
82 Операция — STableRow<ItemType>::ChildSlot .Padding(0.0f, 2.0f, .0f, 0.0f) [ SAssignNew(ContentBorder, SBorder) .BorderImage(this, &SCategoryHeaderTableRow::GetBackgroundImage) .Padding(FMargin(3.0f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f) .AutoWidth() [ SNew(SExpanderArrow, STableRow< ItemType >::SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InArgs._Content.Widget ] ] ]
106 Фрагмент с неоднозначным синтаксисом — STableRow < ItemType >::ConstructInternal( typename STableRow< ItemType >::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
111 Операция — ;
```

<a id="sym-1038777"></a>

## SCategoryHeaderTableRow::GetBackgroundImage

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 114 · function

```
const FSlateBrush * SCategoryHeaderTableRow::GetBackgroundImage() const
```

AST · строки 114–124

```
116 Если ( STableRow<ItemType>::IsHovered() )
118   Возвращает FAppStyle::Get().GetBrush("Brushes.Secondary")
120 Иначе
122   Возвращает FAppStyle::Get().GetBrush("Brushes.Header")
```

<a id="sym-1038778"></a>

## SCategoryHeaderTableRow::SetContent

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 126 · function

```
void SCategoryHeaderTableRow::SetContent(TSharedRef<SWidget> InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-1038779"></a>

## SCategoryHeaderTableRow::SetRowContent

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 131 · function

```
void SCategoryHeaderTableRow::SetRowContent(TSharedRef<SWidget> InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-1038780"></a>

## SCategoryHeaderTableRow::GetBorder

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 136 · function

```
const FSlateBrush * SCategoryHeaderTableRow::GetBorder() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 136–139

```
138 Возвращает nullptr
```

<a id="sym-1038781"></a>

## SCategoryHeaderTableRow::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 141 · function

```
FReply SCategoryHeaderTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 141–152

```
143 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
145   Вызывает STableRow<ItemType>::ToggleExpansion()
146   Возвращает FReply::Handled()
148 Иначе
150   Возвращает FReply::Unhandled()
```

<a id="sym-1038782"></a>

## GraphActionMenuHelpers::ActionMatchesName

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 161 · function

```
bool GraphActionMenuHelpers::ActionMatchesName(const FEdGraphSchemaAction * InGraphAction,const FName & ItemName)
```

AST · строки 161–186

```
163 Объявляет — bool bCheck = false;
165 Обновляет bCheck операцией |= с (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId() && ((FEdGraphSchemaAction_K2Var*)InGraphAction)->GetVariableName() == ItemName)
167 Обновляет bCheck операцией |= с (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId() && ((FEdGraphSchemaAction_K2LocalVar*)InGraphAction)->GetVariableName() == ItemName)
169 Обновляет bCheck операцией |= с (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId() && ((FEdGraphSchemaAction_K2Graph*)InGraphAction)->EdGraph && ((FEdGraphSchemaAction_K2Graph*)InGraphAction)->EdGraph->GetFName() == ItemName)
172 Обновляет bCheck операцией |= с (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId() && ((FEdGraphSchemaAction_K2Enum*)InGraphAction)->GetPathName() == ItemName)
174 Обновляет bCheck операцией |= с (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2Struct::StaticGetTypeId() && ((FEdGraphSchemaAction_K2Struct*)InGraphAction)->GetPathName() == ItemName)
176 Обновляет bCheck операцией |= с (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId() && ((FEdGraphSchemaAction_K2Delegate*)InGraphAction)->GetDelegateName() == ItemName)
179 Объявляет — const bool bIsTargetNodeSubclass = (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId()) || (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId()) || (InGraphAction->GetTypeId() == FEdGraphSchemaAction_K2InputAction::StaticGetTypeId());
182 Обновляет bCheck операцией |= с (bIsTargetNodeSubclass && ((FEdGraphSchemaAction_K2TargetNode*)InGraphAction)->NodeTemplate->GetNodeTitle(ENodeTitleType::EditableTitle).ToString() == ItemName.ToString())
185 Возвращает bCheck
```

<a id="sym-1038783"></a>

## SDefaultGraphActionWidget::Construct

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 191 · function

```
void SDefaultGraphActionWidget::Construct(const FArguments & InArgs,const FCreateWidgetForActionData * InCreateData)
```

AST · строки 191–210

```
193 Записывает в ActionPtr значение InCreateData->Action
194 Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
196 Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InCreateData->Action->GetTooltipDescription()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Text(InCreateData->Action->GetMenuDescription()) .HighlightText(InArgs._HighlightText.IsSet() ? InArgs._HighlightText : InCreateData->HighlightText) ] ]
```

<a id="sym-1038784"></a>

## SDefaultGraphActionWidget::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 212 · function

```
FReply SDefaultGraphActionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 212–220

```
214 Если ( MouseButtonDownDelegate.Execute( ActionPtr ) )
216   Возвращает FReply::Handled()
219 Возвращает FReply::Unhandled()
```

<a id="sym-1038785"></a>

## SGraphActionCategoryWidget::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 226 · function

```
SGraphActionCategoryWidget::SLATE_BEGIN_ARGS(SGraphActionCategoryWidget)
```

AST · строки 226–227

```
227 Пустое тело функции.
```

<a id="sym-1038786"></a>

## SGraphActionCategoryWidget::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 228 · prototype

```
SGraphActionCategoryWidget::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1038787"></a>

## SGraphActionCategoryWidget::Construct

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 239 · function

```
void SGraphActionCategoryWidget::Construct(const FArguments & InArgs,TSharedPtr<FGraphActionNode> InActionNode)
```

AST · строки 239–267

```
241 Записывает в ActionNode значение InActionNode
243 Объявляет — FText CategoryTooltip;
244 Объявляет — FString CategoryLink, CategoryExcerpt;
245 Вызывает FEditorCategoryUtils::GetCategoryTooltipInfo(*InActionNode->GetDisplayName().ToString(), CategoryTooltip, CategoryLink, CategoryExcerpt)
247 Объявляет — TSharedRef<SToolTip> ToolTipWidget = IDocumentation::Get()->CreateToolTip(CategoryTooltip, NULL, CategoryLink, CategoryExcerpt);
248 Записывает в IsReadOnly значение InArgs._IsReadOnly
250 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 9) ) .Text( FEditorCategoryUtils::GetCategoryDisplayString(InActionNode->GetDisplayName()) ) .ToolTip( ToolTipWidget ) .HighlightText( InArgs._HighlightText ) .OnVerifyTextChanged( this, &SGraphActionCategoryWidget::OnVerifyTextChanged ) .OnTextCommitted( InArgs._OnTextCommitted ) .IsSelected( InArgs._IsSelected ) .IsReadOnly( InArgs._IsReadOnly ) ] ]
```

<a id="sym-1038788"></a>

## SGraphActionCategoryWidget::OnDrop

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 270 · function

```
FReply SGraphActionCategoryWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 270–279

```
272 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
273 Если (GraphDropOp.IsValid())
275   Вызывает GraphDropOp->DroppedOnCategory( ActionNode.Pin()->GetCategoryPath() )
276   Возвращает FReply::Handled()
278 Возвращает FReply::Unhandled()
```

<a id="sym-1038789"></a>

## SGraphActionCategoryWidget::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 281 · function

```
void SGraphActionCategoryWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 281–288

```
283 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
284 Если (GraphDropOp.IsValid())
286   Вызывает GraphDropOp->SetHoveredCategoryName( ActionNode.Pin()->GetDisplayName() )
```

<a id="sym-1038790"></a>

## SGraphActionCategoryWidget::OnDragLeave

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 290 · function

```
void SGraphActionCategoryWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 290–297

```
292 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
293 Если (GraphDropOp.IsValid())
295   Вызывает GraphDropOp->SetHoveredCategoryName( FText::GetEmpty() )
```

<a id="sym-1038791"></a>

## SGraphActionCategoryWidget::OnVerifyTextChanged

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 302 · function

```
bool SGraphActionCategoryWidget::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 302–311

```
304 Если (InText.ToString().Len() >= NAME_SIZE)
306   Записывает в OutErrorMessage значение LOCTEXT("CategoryNameTooLong_Error", "Name too long!")
307   Возвращает false
310 Возвращает true
```

<a id="sym-1038792"></a>

## SGraphActionMenu::Construct

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 318 · function

```
void SGraphActionMenu::Construct(const FArguments & InArgs,bool bIsReadOnly)
```

AST · строки 318–434

```
320 Записывает в this->SelectedSuggestionScore значение TNumericLimits<float>::Lowest()
321 Записывает в this->SelectedSuggestionSourceIndex значение INDEX_NONE
322 Записывает в this->SelectedAction значение TSharedPtr<FGraphActionNode>()
323 Записывает в this->bIgnoreUIUpdate значение false
324 Записывает в this->bUseSectionStyling значение InArgs._UseSectionStyling
325 Записывает в this->bIsKeyboardNavigating значение false
326 Записывает в this->bAllowPreselectedItemActivation значение InArgs._bAllowPreselectedItemActivation
327 Записывает в this->bAutomaticallySelectSingleAction значение InArgs._bAutomaticallySelectSingleAction
328 Записывает в this->DefaultRowExpanderBaseIndentLevel значение InArgs._DefaultRowExpanderBaseIndentLevel
329 Записывает в this->DisplayIndex значение UE::GraphEditor::Private::PREFERRED_TOP_INDEX
331 Записывает в this->bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
332 Записывает в this->bShowFilterTextBox значение InArgs._ShowFilterTextBox
333 Записывает в this->bAlphaSortItems значение InArgs._AlphaSortItems
334 Записывает в this->bSortItemsRecursively значение InArgs._SortItemsRecursively
335 Записывает в this->OnActionSelected значение InArgs._OnActionSelected
336 Записывает в this->OnActionDoubleClicked значение InArgs._OnActionDoubleClicked
337 Записывает в this->OnActionDragged значение InArgs._OnActionDragged
338 Записывает в this->OnCategoryDragged значение InArgs._OnCategoryDragged
339 Записывает в this->OnCreateWidgetForAction значение InArgs._OnCreateWidgetForAction
340 Записывает в this->OnCreateCustomRowExpander значение InArgs._OnCreateCustomRowExpander
341 Записывает в this->OnGetActionList значение InArgs._OnGetActionList
342 Записывает в this->OnCollectAllActions значение InArgs._OnCollectAllActions
343 Записывает в this->OnCollectStaticSections значение InArgs._OnCollectStaticSections
344 Записывает в this->OnCategoryTextCommitted значение InArgs._OnCategoryTextCommitted
345 Записывает в this->OnCanRenameSelectedAction значение InArgs._OnCanRenameSelectedAction
346 Записывает в this->OnGetSectionTitle значение InArgs._OnGetSectionTitle
347 Записывает в this->OnGetSectionToolTip значение InArgs._OnGetSectionToolTip
348 Записывает в this->OnGetSectionWidget значение InArgs._OnGetSectionWidget
349 Записывает в this->FilteredRootAction значение FGraphActionNode::NewRootNode()
350 Записывает в this->OnActionMatchesName значение InArgs._OnActionMatchesName
351 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
352 Записывает в this->GraphObj значение InArgs._GraphObj
355 Записывает в AllActions значение MakeShared<FGraphActionListBuilderBase>()
357 Если (OnGetActionList.IsBound())
360   Если (!ensureMsgf(!OnCollectAllActions.IsBound(), TEXT("The OnCollectAllActions delegate is bound, but will not be invoked, because OnGetActionList has also been bound and will be used to obtain the action list for this menu. To resolve this, one of these events should be removed from its construction.")))
362     Вызывает OnCollectAllActions.Unbind()
367 Если (InArgs._OnGetFilterText.IsBound())
369   Записывает в this->OnGetFilterText значение InArgs._OnGetFilterText
372 Записывает в TreeView значение SNew(STreeView< TSharedPtr<FGraphActionNode> >) .TreeItemsSource(&(this->FilteredRootAction->Children)) .OnGenerateRow(this, &SGraphActionMenu::MakeWidget, bIsReadOnly) .OnSelectionChanged(this, &SGraphActionMenu::OnItemSelected) .OnMouseButtonDoubleClick(this, &SGraphActionMenu::OnItemDoubleClicked) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnGetChildren(this, &SGraphActionMenu::OnGetChildrenForCategory) .SelectionMode(ESelectionMode::Single) .OnItemScrolledIntoView(this, &SGraphActionMenu::OnItemScrolledIntoView) .OnSetExpansionRecursive(this, &SGraphActionMenu::OnSetExpansionRecursive) .HighlightParentNodesForSelection(true)
385 Операция — this->ChildSlot [ SNew(SVerticalBox) // FILTER BOX +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterTextBox, SSearchBox) // If there is an external filter delegate, do not display this filter box .Visibility(InArgs._OnGetFilterText.IsBound()? EVisibility::Collapsed : EVisibility::Visible) .OnTextChanged( this, &SGraphActionMenu::OnFilterTextChanged ) .OnTextCommitted( this, &SGraphActionMenu::OnFilterTextCommitted ) .DelayChangeNotificationsWhileTyping(false) ] // ACTION LIST +SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .FillHeight(1.f) [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] ]
414 Вызывает FilterTextBox->SetOnKeyDownHandler(FOnKeyDown::CreateSP(this, &SGraphActionMenu::OnKeyDown))
416 Если (!InArgs._ShowFilterTextBox)
418   Вызывает FilterTextBox->SetVisibility(EVisibility::Collapsed)
422 Вызывает RefreshAllActions(false)
424 Если (bAutomaticallySelectSingleAction)
426   Объявляет — TArray<TSharedPtr<FGraphActionNode>> ActionNodes;
427   Вызывает FilteredRootAction->GetAllActionNodes(ActionNodes)
429   Если (ActionNodes.Num() == 1)
431     Вызывает OnItemSelected(ActionNodes[0], ESelectInfo::Direct)
```

<a id="sym-1038793"></a>

## SGraphActionMenu::RefreshAllActions

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 436 · function

```
void SGraphActionMenu::RefreshAllActions(bool bPreserveExpansion,bool bHandleOnSelectionEvent)
```

AST · строки 436–476

```
438 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SGraphActionMenu::RefreshAllActions)
441 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = TreeView->GetSelectedItems();
442 Объявляет — TSharedPtr<FGraphActionNode> CurrentSelectedAction = SelectedNodes.Num() > 0 ? SelectedNodes[0] : nullptr;
444 Если (OnGetActionList.IsBound())
447   Записывает в AllActions значение OnGetActionList.Execute()
449 Иначе
451   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SGraphActionMenu::CollectAllActions)
454   Вызывает AllActions->Empty()
455   Вызывает OnCollectAllActions.ExecuteIfBound(*AllActions)
458 Вызывает GenerateFilteredItems(bPreserveExpansion)
461 Если (CurrentSelectedAction.IsValid())
464   Вызывает TreeView->ClearSelection()
466   Если (bHandleOnSelectionEvent)
468     Вызывает SelectItemByName(*CurrentSelectedAction->GetDisplayName().ToString(), ESelectInfo::OnMouseClick, CurrentSelectedAction->SectionID, SelectedNodes[0]->IsCategoryNode())
470   Иначе
473     Вызывает SelectItemByName(*CurrentSelectedAction->GetDisplayName().ToString(), ESelectInfo::Direct, CurrentSelectedAction->SectionID, SelectedNodes[0]->IsCategoryNode())
```

<a id="sym-1038794"></a>

## SGraphActionMenu::GetSectionExpansion

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 478 · function

```
void SGraphActionMenu::GetSectionExpansion(TMap<int32,bool> & SectionExpansion) const
```

AST · строки 478–481

```
479 Пустое тело функции.
```

<a id="sym-1038795"></a>

## SGraphActionMenu::SetSectionExpansion

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 483 · function

```
void SGraphActionMenu::SetSectionExpansion(const TMap<int32,bool> & InSectionExpansion)
```

AST · строки 483–496

```
485 Перебор — for ( auto& PossibleSection : FilteredRootAction->Children )
487   Если ( PossibleSection->IsSectionHeadingNode() )
489     Объявляет — const bool* IsExpanded = InSectionExpansion.Find(PossibleSection->SectionID);
490     Если ( IsExpanded != nullptr )
492       Вызывает TreeView->SetItemExpansion(PossibleSection, *IsExpanded)
```

<a id="sym-1038796"></a>

## SGraphActionMenu::GetFilterTextBox

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 498 · function

```
TSharedRef<SEditableTextBox> SGraphActionMenu::GetFilterTextBox()
```

Возвращает результат FilterTextBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает FilterTextBox.ToSharedRef()
```

<a id="sym-1038797"></a>

## SGraphActionMenu::GetSelectedActions

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 503 · function

```
void SGraphActionMenu::GetSelectedActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutSelectedActions) const
```

AST · строки 503–515

```
505 Вызывает OutSelectedActions.Empty()
507 Объявляет — TArray<TSharedPtr<FGraphActionNode>> SelectedNodes = TreeView->GetSelectedItems();
508 Перебор — for (TSharedPtr<FGraphActionNode>& SelectedNode : SelectedNodes)
510   Если (SelectedNode.IsValid() && SelectedNode->IsActionNode())
512     Вызывает OutSelectedActions.Add(SelectedNode->Action)
```

<a id="sym-1038798"></a>

## SGraphActionMenu::OnRequestRenameOnActionNode

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 517 · function

```
void SGraphActionMenu::OnRequestRenameOnActionNode()
```

AST · строки 517–527

```
519 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = TreeView->GetSelectedItems();
520 Если (SelectedNodes.Num() > 0)
522   Если (!SelectedNodes[0]->BroadcastRenameRequest())
524     Вызывает TreeView->RequestScrollIntoView(SelectedNodes[0])
```

<a id="sym-1038799"></a>

## SGraphActionMenu::CanRequestRenameOnActionNode

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 529 · function

```
bool SGraphActionMenu::CanRequestRenameOnActionNode() const
```

AST · строки 529–538

```
531 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = TreeView->GetSelectedItems();
532 Если (SelectedNodes.Num() == 1 && OnCanRenameSelectedAction.IsBound())
534   Возвращает OnCanRenameSelectedAction.Execute(SelectedNodes[0])
537 Возвращает false
```

<a id="sym-1038800"></a>

## SGraphActionMenu::GetSelectedCategoryName

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 540 · function

```
FString SGraphActionMenu::GetSelectedCategoryName() const
```

AST · строки 540–544

```
542 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = TreeView->GetSelectedItems();
543 Возвращает (SelectedNodes.Num() > 0) ? SelectedNodes[0]->GetDisplayName().ToString() : FString()
```

<a id="sym-1038801"></a>

## SGraphActionMenu::GetSelectedCategorySubActions

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 546 · function

```
void SGraphActionMenu::GetSelectedCategorySubActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

AST · строки 546–556

```
548 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = TreeView->GetSelectedItems();
549 Цикл — for ( int32 SelectionIndex = 0; SelectionIndex < SelectedNodes.Num(); SelectionIndex++ )
551   Если ( SelectedNodes[SelectionIndex].IsValid() )
553     Вызывает GetCategorySubActions(SelectedNodes[SelectionIndex], OutActions)
```

<a id="sym-1038802"></a>

## SGraphActionMenu::GetCategorySubActions

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 558 · function

```
void SGraphActionMenu::GetCategorySubActions(TWeakPtr<FGraphActionNode> InAction,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

AST · строки 558–576

```
560 Если (InAction.IsValid())
562   Объявляет — TSharedPtr<FGraphActionNode> CategoryNode = InAction.Pin();
563   Объявляет — TArray<TSharedPtr<FGraphActionNode>> Children;
564   Вызывает CategoryNode->GetLeafNodes(Children)
566   Цикл — for (int32 i = 0; i < Children.Num(); ++i)
568     Объявляет — TSharedPtr<FGraphActionNode> CurrentChild = Children[i];
570     Если (CurrentChild.IsValid() && CurrentChild->IsActionNode())
572       Вызывает OutActions.Add(CurrentChild->Action)
```

<a id="sym-1038803"></a>

## SGraphActionMenu::SelectItemByName

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 578 · function

```
bool SGraphActionMenu::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo,int32 SectionId,bool bIsCategory)
```

AST · строки 578–668

```
580 Если (ItemName != NAME_None)
582   Объявляет — TSharedPtr<FGraphActionNode> SelectionNode;
584   Объявляет — TArray<TSharedPtr<FGraphActionNode>> GraphNodes;
585   Вызывает FilteredRootAction->GetAllNodes(GraphNodes)
586   Цикл — for (int32 i = 0; i < GraphNodes.Num() && !SelectionNode.IsValid(); ++i)
588     Объявляет — TSharedPtr<FGraphActionNode> CurrentGraphNode = GraphNodes[i];
589     Объявляет — FEdGraphSchemaAction* GraphAction = CurrentGraphNode->GetPrimaryAction().Get();
592     Если ( CurrentGraphNode->IsCategoryNode() == bIsCategory )
594       Если (SectionId == INDEX_NONE || CurrentGraphNode->SectionID == SectionId)
596         Если (GraphAction)
598           Если ((OnActionMatchesName.IsBound() && OnActionMatchesName.Execute(GraphAction, ItemName)) || GraphActionMenuHelpers::ActionMatchesName(GraphAction, ItemName))
600             Записывает в SelectionNode значение GraphNodes[i]
602             Выходит из ближайшего цикла или switch — break;
606         Если (CurrentGraphNode->GetDisplayName().ToString() == FName::NameToDisplayString(ItemName.ToString(), false))
608           Записывает в SelectionNode значение CurrentGraphNode
610           Выходит из ближайшего цикла или switch — break;
616     Цикл — for(int32 ChildIdx = 0; ChildIdx < CurrentGraphNode->Children.Num() && !SelectionNode.IsValid(); ++ChildIdx)
618       Объявляет — TSharedPtr<FGraphActionNode> CurrentChildNode = CurrentGraphNode->Children[ChildIdx];
620       Если (FEdGraphSchemaAction* ChildGraphAction = CurrentChildNode->Action.Get())
623         Если ( CurrentChildNode->IsCategoryNode() == bIsCategory )
625           Если (SectionId == INDEX_NONE || CurrentChildNode->SectionID == SectionId)
627             Если (ChildGraphAction)
629               Если ((OnActionMatchesName.IsBound() && OnActionMatchesName.Execute(ChildGraphAction, ItemName)) || GraphActionMenuHelpers::ActionMatchesName(ChildGraphAction, ItemName))
631                 Записывает в SelectionNode значение GraphNodes[i]->Children[ChildIdx]
633                 Выходит из ближайшего цикла или switch — break;
636             Иначе
636               Если (CurrentChildNode->GetDisplayName().ToString() == FName::NameToDisplayString(ItemName.ToString(), false))
638                 Записывает в SelectionNode значение CurrentChildNode
640                 Выходит из ближайшего цикла или switch — break;
648   Если (SelectionNode.IsValid())
651     Цикл — for (TSharedPtr<FGraphActionNode> ParentAction = SelectionNode->GetParentNode().Pin(); ParentAction.IsValid(); ParentAction = ParentAction->GetParentNode().Pin())
653       Вызывает TreeView->SetItemExpansion(ParentAction, true)
657     Вызывает TreeView->SetSelection(SelectionNode,SelectInfo)
658     Вызывает TreeView->RequestScrollIntoView(SelectionNode)
659     Возвращает true
662 Иначе
664   Вызывает TreeView->ClearSelection()
665   Возвращает true
667 Возвращает false
```

<a id="sym-1038804"></a>

## SGraphActionMenu::ExpandCategory

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 670 · function

```
void SGraphActionMenu::ExpandCategory(const FText & CategoryName)
```

AST · строки 670–684

```
672 Если (!CategoryName.IsEmpty())
674   Объявляет — TArray<TSharedPtr<FGraphActionNode>> GraphNodes;
675   Вызывает FilteredRootAction->GetAllNodes(GraphNodes)
676   Цикл — for (int32 i = 0; i < GraphNodes.Num(); ++i)
678     Если (GraphNodes[i]->GetDisplayName().EqualTo(CategoryName))
680       Вызывает GraphNodes[i]->ExpandAllChildren(TreeView)
```

<a id="sym-1038805"></a>

## CompareGraphActionNode

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 686 · function

```
bool CompareGraphActionNode(TSharedPtr<FGraphActionNode> A,TSharedPtr<FGraphActionNode> B)
```

AST · строки 686–714

```
688 Вызывает check(A.IsValid())
689 Вызывает check(B.IsValid())
692 Если (A->GetDisplayName().ToString() != B->GetDisplayName().ToString())
694   Возвращает false
697 Если (A->SectionID != B->SectionID)
699   Возвращает false
702 Если (A->HasValidAction() && B->HasValidAction())
704   Возвращает A->GetPrimaryAction()->GetMenuDescription().CompareTo(B->GetPrimaryAction()->GetMenuDescription()) == 0
706 Иначе
706   Если (!A->HasValidAction() && !B->HasValidAction())
708     Возвращает true
710   Иначе
712     Возвращает false
```

<a id="sym-1038806"></a>

## RestoreExpansionState

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 717 · function

```
void RestoreExpansionState(TSharedPtr<STreeView<ItemType>> InTree,const TArray<ItemType> & ItemSource,const TSet<ItemType> & OldExpansionState,ComparisonType ComparisonFunction)
```

AST · строки 717–738

```
719 Вызывает check(InTree.IsValid())
722 Цикл — for(int32 ItemIdx=0; ItemIdx<ItemSource.Num(); ItemIdx++)
724   Объявляет — ItemType NewItem = ItemSource[ItemIdx];
727   Цикл — for (typename TSet<ItemType>::TConstIterator OldExpansionIter(OldExpansionState); OldExpansionIter; ++OldExpansionIter)
729     Объявляет — const ItemType OldItem = *OldExpansionIter;
731     Если (ComparisonFunction(OldItem, NewItem))
734       Вызывает InTree->SetItemExpansion(NewItem, true)
```

<a id="sym-1038807"></a>

## SGraphActionMenu::UpdateForNewActions

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 740 · function

```
void SGraphActionMenu::UpdateForNewActions(int32 IdxStart)
```

AST · строки 740–754

```
742 Вызывает check(bAlphaSortItems && bSortItemsRecursively)
744 Вызывает ScoreAndAddActions(IdxStart)
745 Вызывает MarkActiveSuggestion()
747 Если (ShouldExpandNodes())
750   Вызывает FilteredRootAction->ExpandAllChildren(TreeView)
753 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1038808"></a>

## SGraphActionMenu::GenerateFilteredItems

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 756 · function

```
void SGraphActionMenu::GenerateFilteredItems(bool bPreserveExpansion)
```

AST · строки 756–808

```
758 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SGraphActionMenu::GenerateFilteredItems)
760 Записывает в SelectedSuggestionScore значение TNumericLimits<float>::Lowest()
761 Записывает в SelectedSuggestionSourceIndex значение INDEX_NONE
762 Записывает в SelectedAction значение TSharedPtr<FGraphActionNode>()
765 Объявляет — TSet< TSharedPtr<FGraphActionNode> > OldExpansionState;
766 Если (bPreserveExpansion)
768   Вызывает TreeView->GetExpandedItems(OldExpansionState)
772 Вызывает FilteredRootAction->ClearChildren()
775 Если ( OnCollectStaticSections.IsBound() )
777   Объявляет — TArray<int32> StaticSectionIDs;
778   Вызывает OnCollectStaticSections.Execute(StaticSectionIDs)
780   Цикл — for ( int32 i = 0; i < StaticSectionIDs.Num(); i++ )
782     Вызывает FilteredRootAction->AddSection(0, StaticSectionIDs[i])
786 Вызывает ScoreAndAddActions()
788 Вызывает FilteredRootAction->SortChildren(bAlphaSortItems, bSortItemsRecursively)
790 Вызывает TreeView->RequestTreeRefresh()
792 Вызывает MarkActiveSuggestion()
794 Если (ShouldExpandNodes())
797   Вызывает FilteredRootAction->ExpandAllChildren(TreeView)
799 Иначе
802   Объявляет — TArray< TSharedPtr<FGraphActionNode> > AllNodes;
803   Вызывает FilteredRootAction->GetAllNodes(AllNodes)
806   Вызывает RestoreExpansionState< TSharedPtr<FGraphActionNode> >(TreeView, AllNodes, OldExpansionState, CompareGraphActionNode)
```

<a id="sym-1038809"></a>

## SGraphActionMenu::ShouldExpandNodes

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 811 · function

```
bool SGraphActionMenu::ShouldExpandNodes() const
```

AST · строки 811–818

```
814 Объявляет — const bool bFilterActive = !GetFilterText().IsEmpty();
815 Объявляет — const bool bOnlyAFewTotal = AllActions->GetNumActions() < 10;
817 Возвращает bFilterActive || bOnlyAFewTotal || bAutoExpandActionMenu
```

<a id="sym-1038810"></a>

## SGraphActionMenu::CanRenameNode

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 820 · function

```
bool SGraphActionMenu::CanRenameNode(TWeakPtr<FGraphActionNode> InNode) const
```

AST · строки 820–827

```
822 Если (OnCanRenameSelectedAction.IsBound())
824   Возвращает OnCanRenameSelectedAction.Execute(InNode)
826 Возвращает false
```

<a id="sym-1038811"></a>

## SGraphActionMenu::OnFilterTextChanged

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 829 · function

```
void SGraphActionMenu::OnFilterTextChanged(const FText & InFilterText)
```

Передаёт управление GenerateFilteredItems с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 829–832

```
831 Вызывает GenerateFilteredItems(false)
```

<a id="sym-1038812"></a>

## SGraphActionMenu::OnFilterTextCommitted

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 834 · function

```
void SGraphActionMenu::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 834–840

```
836 Если (CommitInfo == ETextCommit::OnEnter)
838   Вызывает TryToSpawnActiveSuggestion()
```

<a id="sym-1038813"></a>

## SGraphActionMenu::TryToSpawnActiveSuggestion

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 842 · function

```
bool SGraphActionMenu::TryToSpawnActiveSuggestion()
```

AST · строки 842–859

```
844 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectionList = TreeView->GetSelectedItems();
846 Если (SelectionList.Num() == 1)
849   Вызывает OnItemSelected( SelectionList[0], ESelectInfo::OnKeyPress )
850   Возвращает true
852 Иначе
852   Если (GetTotalLeafNodes() == 1)
854     Вызывает OnItemSelected( GetFirstAction(), ESelectInfo::OnKeyPress)
855     Возвращает true
858 Возвращает false
```

<a id="sym-1038814"></a>

## SGraphActionMenu::OnGetChildrenForCategory

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 861 · function

```
void SGraphActionMenu::OnGetChildrenForCategory(TSharedPtr<FGraphActionNode> InItem,TArray<TSharedPtr<FGraphActionNode>> & OutChildren)
```

AST · строки 861–867

```
863 Если (InItem->Children.Num())
865   Записывает в OutChildren значение InItem->Children
```

<a id="sym-1038815"></a>

## SGraphActionMenu::OnNameTextCommitted

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 869 · function

```
void SGraphActionMenu::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FGraphActionNode> InAction)
```

AST · строки 869–875

```
871 Если (OnCategoryTextCommitted.IsBound())
873   Вызывает OnCategoryTextCommitted.Execute(NewText, InTextCommit, InAction)
```

<a id="sym-1038816"></a>

## SGraphActionMenu::OnItemScrolledIntoView

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 877 · function

```
void SGraphActionMenu::OnItemScrolledIntoView(TSharedPtr<FGraphActionNode> InActionNode,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 877–883

```
879 Если (InActionNode->IsRenameRequestPending())
881   Вызывает InActionNode->BroadcastRenameRequest()
```

<a id="sym-1038817"></a>

## SGraphActionMenu::MakeWidget

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 885 · function

```
TSharedRef<ITableRow> SGraphActionMenu::MakeWidget(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bIsReadOnly)
```

AST · строки 885–1073

```
887 Объявляет — TSharedPtr<IToolTip> SectionToolTip;
889 Если ( InItem->IsSectionHeadingNode() )
891   Если ( OnGetSectionToolTip.IsBound() )
893     Записывает в SectionToolTip значение OnGetSectionToolTip.Execute(InItem->SectionID)
903 Объявляет — TSharedPtr< STableRow< TSharedPtr<FGraphActionNode> > > TableRow;
905 Если ( InItem->IsSectionHeadingNode() )
907   Записывает в TableRow значение SNew(SCategoryHeaderTableRow< TSharedPtr<FGraphActionNode> >, OwnerTable) .ToolTip(SectionToolTip)
910 Иначе
912   Записывает в TableRow значение SNew(STableRow< TSharedPtr<FGraphActionNode> >, OwnerTable) .OnDragDetected(this, &SGraphActionMenu::OnItemDragDetected) .ShowSelection(!InItem->IsSeparator()) .bAllowPreselectedItemActivation(bAllowPreselectedItemActivation)
918 Объявляет — TSharedPtr<SHorizontalBox> RowContainer;
919 Вызывает TableRow->SetRowContent ( SAssignNew(RowContainer, SHorizontalBox) )
924 Объявляет — TSharedPtr<SWidget> RowContent;
925 Объявляет — FMargin RowPadding = FMargin(0, 2);
927 Если ( InItem->IsActionNode() )
929   Вызывает check(InItem->HasValidAction())
931   Объявляет — FCreateWidgetForActionData CreateData(&InItem->OnRenameRequest());
932   Записывает в CreateData.Action значение InItem->GetPrimaryAction()
933   Записывает в CreateData.HighlightText значение TAttribute<FText>(this, &SGraphActionMenu::GetFilterText)
934   Записывает в CreateData.MouseButtonDownDelegate значение FCreateWidgetMouseButtonDown::CreateSP( this, &SGraphActionMenu::OnMouseButtonDownEvent )
936   Если (OnCreateWidgetForAction.IsBound())
938     Записывает в CreateData.IsRowSelectedDelegate значение FIsSelected::CreateSP( TableRow.Get(), &STableRow< TSharedPtr<FGraphActionNode> >::IsSelected )
939     Записывает в CreateData.bIsReadOnly значение bIsReadOnly
940     Записывает в CreateData.bHandleMouseButtonDown значение false
941     Записывает в RowContent значение OnCreateWidgetForAction.Execute( &CreateData )
943   Иначе
945     Записывает в RowContent значение SNew(SDefaultGraphActionWidget, &CreateData)
948 Иначе
948   Если ( InItem->IsCategoryNode() )
950     Объявляет — TWeakPtr< FGraphActionNode > WeakItem = InItem;
953     Объявляет — SGraphActionCategoryWidget::FArguments ReadOnlyArgument;
954     Если (bIsReadOnly)
956       Вызывает ReadOnlyArgument.IsReadOnly(bIsReadOnly)
958     Иначе
960       Вызывает ReadOnlyArgument.IsReadOnly_Lambda([WeakThis = this->AsWeak(), WeakItem] { const TSharedPtr AsSharedWidget = WeakThis.Pin(); if (const SGraphActionMenu* Menu = static_cast<SGraphActionMenu*>(AsSharedWidget.Get())) { return !Menu->CanRenameNode(WeakItem); } return true; })
971     Объявляет — TSharedRef<SGraphActionCategoryWidget> CategoryWidget = SNew(SGraphActionCategoryWidget, InItem) .HighlightText(this, &SGraphActionMenu::GetFilterText) .OnTextCommitted(this, &SGraphActionMenu::OnNameTextCommitted, TWeakPtr< FGraphActionNode >(InItem)) .IsSelected(TableRow.Get(), &STableRow< TSharedPtr<FGraphActionNode> >::IsSelectedExclusively) .IsReadOnly(ReadOnlyArgument._IsReadOnly);
978     Если (!bIsReadOnly)
980       Вызывает InItem->OnRenameRequest().BindSP( CategoryWidget->InlineWidget.Pin().Get(), &SInlineEditableTextBlock::EnterEditingMode )
983     Записывает в RowContent значение CategoryWidget
985   Иначе
985     Если ( InItem->IsSeparator() )
987       Записывает в RowPadding значение FMargin(0)
989       Объявляет — FText SectionTitle;
990       Если ( OnGetSectionTitle.IsBound() )
992         Записывает в SectionTitle значение OnGetSectionTitle.Execute(InItem->SectionID)
995       Если ( SectionTitle.IsEmpty() )
997         Записывает в RowContent значение SNew( SVerticalBox ) .Visibility(EVisibility::HitTestInvisible) + SVerticalBox::Slot() .VAlign(VAlign_Center) // Add some empty space before the line, and a tiny bit after it .Padding( 0.0f, 1.f, 0.0f, 1.f ) [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Menu.Separator")) .Thickness(1.0f) ]
1010       Иначе
1012         Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(SectionTitle) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(0,0,2,0)) [ OnGetSectionWidget.IsBound() ? OnGetSectionWidget.Execute(TableRow.ToSharedRef(), InItem->SectionID) : SNullWidget::NullWidget ]
1035 Объявляет — TSharedPtr<SExpanderArrow> ExpanderWidget;
1036 Если (OnCreateCustomRowExpander.IsBound())
1038   Объявляет — FCustomExpanderData CreateData;
1039   Записывает в CreateData.TableRow значение TableRow
1040   Записывает в CreateData.WidgetContainer значение RowContainer
1042   Если (InItem->IsActionNode())
1044     Вызывает check(InItem->HasValidAction())
1045     Записывает в CreateData.RowAction значение InItem->GetPrimaryAction()
1048   Записывает в ExpanderWidget значение OnCreateCustomRowExpander.Execute(CreateData)
1050 Иначе
1052   Записывает в ExpanderWidget значение SNew(SExpanderArrow, TableRow) .BaseIndentLevel(DefaultRowExpanderBaseIndentLevel)
1057 Операция — RowContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Right) [ ExpanderWidget.ToSharedRef() ]
1065 Операция — RowContainer->AddSlot() .FillWidth(1.0) .Padding(RowPadding) [ RowContent.ToSharedRef() ]
1072 Возвращает TableRow.ToSharedRef()
```

<a id="sym-1038818"></a>

## SGraphActionMenu::MakeWidget::__anon8ce926960102

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 961 · function

```
SGraphActionMenu::MakeWidget::__anon8ce926960102
```

Лямбда AST · строки 961–968

```
960 Захват лямбды — [WeakThis = this->AsWeak(), WeakItem]
962 Объявляет — const TSharedPtr AsSharedWidget = WeakThis.Pin();
963 Если (const SGraphActionMenu* Menu = static_cast<SGraphActionMenu*>(AsSharedWidget.Get()))
965   Возвращает !Menu->CanRenameNode(WeakItem)
967 Возвращает true
```

<a id="sym-1038819"></a>

## SGraphActionMenu::GetFilterText

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1075 · function

```
FText SGraphActionMenu::GetFilterText() const
```

AST · строки 1075–1084

```
1078 Если (OnGetFilterText.IsBound())
1080   Возвращает OnGetFilterText.Execute()
1083 Возвращает FilterTextBox->GetText()
```

<a id="sym-1038820"></a>

## SGraphActionMenu::OnItemSelected

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1086 · function

```
void SGraphActionMenu::OnItemSelected(TSharedPtr<FGraphActionNode> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1086–1092

```
1088 Если (!bIgnoreUIUpdate)
1090   Вызывает HandleSelection(InSelectedItem, SelectInfo)
```

<a id="sym-1038821"></a>

## SGraphActionMenu::OnItemDoubleClicked

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1094 · function

```
void SGraphActionMenu::OnItemDoubleClicked(TSharedPtr<FGraphActionNode> InClickedItem)
```

AST · строки 1094–1107

```
1096 Если ( InClickedItem.IsValid() && !bIgnoreUIUpdate )
1098   Если ( InClickedItem->IsActionNode() )
1100     Вызывает OnActionDoubleClicked.ExecuteIfBound({InClickedItem->Action})
1102   Иначе
1102     Если (InClickedItem->Children.Num())
1104       Вызывает TreeView->SetItemExpansion(InClickedItem, !TreeView->IsItemExpanded(InClickedItem))
```

<a id="sym-1038822"></a>

## SGraphActionMenu::OnItemDragDetected

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1109 · function

```
FReply SGraphActionMenu::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1109–1140

```
1112 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1114   Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = TreeView->GetSelectedItems();
1115   Если (SelectedNodes.Num() > 0)
1117     Объявляет — TSharedPtr<FGraphActionNode> Node = SelectedNodes[0];
1119     Если (Node.IsValid() && Node->IsCategoryNode())
1121       Если (OnCategoryDragged.IsBound())
1123         Возвращает OnCategoryDragged.Execute(Node->GetCategoryPath(), MouseEvent)
1127     Иначе
1129       Если (OnActionDragged.IsBound())
1131         Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > Actions;
1132         Вызывает GetSelectedActions(Actions)
1133         Возвращает OnActionDragged.Execute(Actions, MouseEvent)
1139 Возвращает FReply::Unhandled()
```

<a id="sym-1038823"></a>

## SGraphActionMenu::OnMouseButtonDownEvent

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1142 · function

```
bool SGraphActionMenu::OnMouseButtonDownEvent(TWeakPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 1142–1151

```
1144 Объявляет — bool bResult = false;
1145 Если ( (!bIgnoreUIUpdate) && InAction.IsValid() && OnActionSelected.IsBound())
1147   Вызывает OnActionSelected.Execute({InAction.Pin()}, ESelectInfo::OnMouseClick)
1148   Записывает в bResult значение true
1150 Возвращает bResult
```

<a id="sym-1038824"></a>

## SGraphActionMenu::OnKeyDown

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1153 · function

```
FReply SGraphActionMenu::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 1153–1215

```
1155 Объявляет — int32 SelectionDelta = 0;
1156 Записывает в bIsKeyboardNavigating значение false
1159 Если (KeyEvent.GetKey() == EKeys::Escape)
1161   Вызывает FSlateApplication::Get().DismissAllMenus()
1162   Возвращает FReply::Handled()
1164 Иначе
1164   Если ((KeyEvent.GetKey() == EKeys::Enter) && !bIgnoreUIUpdate)
1166     Возвращает TryToSpawnActiveSuggestion() ? FReply::Handled() : FReply::Unhandled()
1168   Иначе
1168     Если (!FilterTextBox->GetText().IsEmpty())
1171       Если (GetTotalLeafNodes() == 0)
1173         Возвращает FReply::Unhandled()
1176       Если (KeyEvent.GetKey() == EKeys::Up)
1178         Вызывает SelectPreviousAction()
1180       Иначе
1180         Если (KeyEvent.GetKey() == EKeys::Down)
1182           Вызывает SelectNextAction()
1184         Иначе
1184           Если (KeyEvent.GetKey() == EKeys::PageUp)
1186             Объявляет — const int32 NumItemsInAPage = 15;
1187             Вызывает SelectPreviousAction(NumItemsInAPage)
1189           Иначе
1189             Если (KeyEvent.GetKey() == EKeys::PageDown)
1191               Объявляет — const int32 NumItemsInAPage = 15;
1192               Вызывает SelectNextAction(NumItemsInAPage)
1194             Иначе
1194               Если (KeyEvent.GetKey() == EKeys::Home && KeyEvent.IsControlDown())
1196                 Вызывает SelectFirstAction()
1198               Иначе
1198                 Если (KeyEvent.GetKey() == EKeys::End && KeyEvent.IsControlDown())
1200                   Вызывает SelectLastAction()
1202                 Иначе
1204                   Возвращает FReply::Unhandled()
1207       Вызывает MarkActiveSuggestion()
1208       Возвращает FReply::Handled()
1210     Иначе
1213       Возвращает TreeView->OnKeyDown(FindChildGeometry(MyGeometry, TreeView.ToSharedRef()), KeyEvent)
```

<a id="sym-1038825"></a>

## SGraphActionMenu::MarkActiveSuggestion

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1217 · function

```
void SGraphActionMenu::MarkActiveSuggestion()
```

AST · строки 1217–1231

```
1219 Объявляет — TGuardValue<bool> PreventSelectionFromTriggeringCommit(bIgnoreUIUpdate, true);
1221 Если (SelectedAction.IsValid())
1223   Вызывает TreeView->SetSelection(SelectedAction)
1224   Объявляет — int32 Idx = FilteredRootAction->GetLinearizedIndex(SelectedAction);
1225   Вызывает TreeView->SetScrollOffset(FMath::Max(((float)Idx) - (float)DisplayIndex, 0.f))
1227 Иначе
1229   Вызывает TreeView->ClearSelection()
```

<a id="sym-1038826"></a>

## SGraphActionMenu::AddReferencedObjects

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1233 · function

```
void SGraphActionMenu::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1233–1240

```
1235 Цикл — for (int32 CurTypeIndex = 0; CurTypeIndex < AllActions->GetNumActions(); ++CurTypeIndex)
1237   Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = AllActions->GetSchemaAction(CurTypeIndex);
1238   Вызывает Action->AddReferencedObjects(Collector)
```

<a id="sym-1038827"></a>

## SGraphActionMenu::GetReferencerName

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1242 · function

```
FString SGraphActionMenu::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SGraphActionMenu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1242–1245

```
1244 Возвращает TEXT("SGraphActionMenu")
```

<a id="sym-1038828"></a>

## SGraphActionMenu::HandleSelection

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1247 · function

```
bool SGraphActionMenu::HandleSelection(TSharedPtr<FGraphActionNode> & InSelectedItem,ESelectInfo::Type InSelectionType)
```

AST · строки 1247–1264

```
1249 Объявляет — bool bResult = false;
1250 Если ( OnActionSelected.IsBound() )
1252   Если ( InSelectedItem.IsValid() && InSelectedItem->IsActionNode() )
1254     Вызывает OnActionSelected.Execute({InSelectedItem->Action}, InSelectionType)
1255     Записывает в bResult значение true
1257   Иначе
1259     Вызывает OnActionSelected.Execute(TArray< TSharedPtr<FEdGraphSchemaAction> >(), InSelectionType)
1260     Записывает в bResult значение true
1263 Возвращает bResult
```

<a id="sym-1038829"></a>

## SGraphActionMenu::OnSetExpansionRecursive

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1266 · function

```
void SGraphActionMenu::OnSetExpansionRecursive(TSharedPtr<FGraphActionNode> InTreeNode,bool bInIsItemExpanded)
```

AST · строки 1266–1277

```
1268 Если (InTreeNode.IsValid() && InTreeNode->Children.Num())
1270   Вызывает TreeView->SetItemExpansion(InTreeNode, bInIsItemExpanded)
1272   Перебор — for (TSharedPtr<FGraphActionNode> Child : InTreeNode->Children)
1274     Вызывает OnSetExpansionRecursive(Child, bInIsItemExpanded)
```

<a id="sym-1038830"></a>

## SGraphActionMenu::ScoreAndAddActions

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1279 · function

```
void SGraphActionMenu::ScoreAndAddActions(int32 StartingIndex)
```

AST · строки 1279–1386

```
1282 Объявляет — FString TrimmedFilterString = FText::TrimPrecedingAndTrailing(GetFilterText()).ToString();
1285 Записывает в LastUsedFilterText значение TrimmedFilterString
1288 Объявляет — TArray<FString> FilterTerms;
1289 Вызывает TrimmedFilterString.ParseIntoArray(FilterTerms, TEXT(" "), true)
1290 Перебор — for (FString& String : FilterTerms)
1292   Записывает в String значение String.ToLower()
1296 Объявляет — TArray<FString> SanitizedFilterTerms;
1297 Цикл — for (int32 iFilters = 0; iFilters < FilterTerms.Num(); iFilters++)
1299   Объявляет — FString EachString = FName::NameToDisplayString(FilterTerms[iFilters], false);
1300   Записывает в EachString значение EachString.Replace(TEXT(" "), TEXT(""))
1301   Вызывает SanitizedFilterTerms.Add(EachString)
1303 Вызывает ensure(SanitizedFilterTerms.Num() == FilterTerms.Num())
1305 Объявляет — const bool bRequiresFiltering = FilterTerms.Num() > 0 && !bIsKeyboardNavigating;
1306 Объявляет — float BestMatchCount = SelectedSuggestionScore;
1307 Объявляет — int32 BestMatchIndex = SelectedSuggestionSourceIndex;
1310 Объявляет — const UEdGraphSchema* ActionSchema = GraphObj ? GraphObj->GetSchema() : GetDefault<UEdGraphSchema>();
1311 Вызывает check(ActionSchema)
1313 Объявляет — bool bIsPartialBuild = StartingIndex != INDEX_NONE;
1314 Объявляет — const int32 NumActions = AllActions->GetNumActions();
1315 Цикл — for (int32 CurTypeIndex = bIsPartialBuild ? StartingIndex : 0; CurTypeIndex < NumActions; ++CurTypeIndex)
1317   Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = AllActions->GetSchemaAction(CurTypeIndex);
1320   Объявляет — bool bShowAction = true;
1321   Объявляет — float EachWeight = TNumericLimits<float>::Lowest();
1322   Объявляет — const bool bFuzzyFiltering = ActionSchema->AllowsFuzzyActionFiltering(*CurrentAction);
1325   Если (!bFuzzyFiltering)
1327     Объявляет — const FString& SearchText = CurrentAction->GetFullSearchText();
1328     Цикл — for (int32 FilterIndex = 0; (FilterIndex < FilterTerms.Num()) && bShowAction; ++FilterIndex)
1330       Объявляет — const bool bMatchesTerm = (SearchText.Contains(FilterTerms[FilterIndex], ESearchCase::CaseSensitive) || (SearchText.Contains(SanitizedFilterTerms[FilterIndex], ESearchCase::CaseSensitive) == true));
1331       Записывает в bShowAction значение bMatchesTerm
1334     Если (!bShowAction)
1336       Переходит к следующей итерации — continue;
1340   Объявляет — bool bAddedAndSelected = false;
1341   Если (bRequiresFiltering)
1344     Записывает в EachWeight значение ActionSchema->GetActionFilteredWeight(*CurrentAction, FilterTerms, SanitizedFilterTerms, DraggedFromPins)
1347     Если (bFuzzyFiltering && EachWeight <= SMALL_NUMBER)
1349       Переходит к следующей итерации — continue;
1353     Если (EachWeight > BestMatchCount)
1355       Записывает в BestMatchCount значение EachWeight
1356       Записывает в BestMatchIndex значение CurTypeIndex
1359       Если (bIsPartialBuild)
1361         Записывает в SelectedAction значение FilteredRootAction->AddChildAlphabetical(CurrentAction)
1363       Иначе
1365         Записывает в SelectedAction значение FilteredRootAction->AddChild(CurrentAction)
1367       Записывает в bAddedAndSelected значение true
1371   Если (!bAddedAndSelected)
1373     Если (bIsPartialBuild)
1375       Вызывает FilteredRootAction->AddChildAlphabetical(CurrentAction)
1377     Иначе
1379       Вызывает FilteredRootAction->AddChild(CurrentAction)
1384 Записывает в SelectedSuggestionScore значение BestMatchCount
1385 Записывает в SelectedSuggestionSourceIndex значение BestMatchIndex
```

<a id="sym-1038831"></a>

## SGraphActionMenu::SelectPreviousAction

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1388 · function

```
void SGraphActionMenu::SelectPreviousAction(int32 Num)
```

AST · строки 1388–1398

```
1391 Записывает в bIsKeyboardNavigating значение true
1392 Объявляет — int32 SelectedIndex = INDEX_NONE;
1393 Объявляет — const TArray< TSharedPtr<FGraphActionNode> >& CurrentFilteredActionNodes = GetFilteredActionNodes(&SelectedIndex);
1394 Записывает в SelectedIndex значение FMath::Max(0, SelectedIndex - Num)
1395 Записывает в SelectedAction значение CurrentFilteredActionNodes.Num() > 0 ? CurrentFilteredActionNodes[SelectedIndex] : TSharedPtr<FGraphActionNode>()
1395 Операция — ;
1396 Объявляет — int32 NextIndex = DisplayIndex - Num;
1397 Записывает в DisplayIndex значение NextIndex < UE::GraphEditor::Private::PREFERRED_TOP_INDEX ? UE::GraphEditor::Private::PREFERRED_BOTTOM_INDEX : NextIndex
```

<a id="sym-1038832"></a>

## SGraphActionMenu::SelectNextAction

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1400 · function

```
void SGraphActionMenu::SelectNextAction(int32 Num)
```

AST · строки 1400–1410

```
1403 Записывает в bIsKeyboardNavigating значение true
1404 Объявляет — int32 SelectedIndex = INDEX_NONE;
1405 Объявляет — const TArray< TSharedPtr<FGraphActionNode> >& CurrentFilteredActionNodes = GetFilteredActionNodes(&SelectedIndex);
1406 Записывает в SelectedIndex значение FMath::Min(CurrentFilteredActionNodes.Num() - 1, SelectedIndex + Num)
1407 Записывает в SelectedAction значение CurrentFilteredActionNodes.Num() > 0 ? CurrentFilteredActionNodes[SelectedIndex] : TSharedPtr<FGraphActionNode>()
1407 Операция — ;
1408 Объявляет — int32 NextIndex = DisplayIndex + Num;
1409 Записывает в DisplayIndex значение NextIndex > UE::GraphEditor::Private::PREFERRED_BOTTOM_INDEX ? UE::GraphEditor::Private::PREFERRED_TOP_INDEX : NextIndex
```

<a id="sym-1038833"></a>

## SGraphActionMenu::SelectFirstAction

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1412 · function

```
void SGraphActionMenu::SelectFirstAction()
```

AST · строки 1412–1417

```
1414 Записывает в bIsKeyboardNavigating значение true
1415 Записывает в DisplayIndex значение UE::GraphEditor::Private::PREFERRED_TOP_INDEX
1416 Записывает в SelectedAction значение GetFirstAction()
```

<a id="sym-1038834"></a>

## SGraphActionMenu::SelectLastAction

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1419 · function

```
void SGraphActionMenu::SelectLastAction()
```

AST · строки 1419–1426

```
1421 Записывает в bIsKeyboardNavigating значение true
1422 Записывает в DisplayIndex значение UE::GraphEditor::Private::PREFERRED_TOP_INDEX
1424 Объявляет — const TArray< TSharedPtr<FGraphActionNode> >& CurrentFilteredActionNodes = GetFilteredActionNodes();
1425 Записывает в SelectedAction значение CurrentFilteredActionNodes.Num() > 0 ? CurrentFilteredActionNodes.Last() : TSharedPtr<FGraphActionNode>()
```

<a id="sym-1038835"></a>

## SGraphActionMenu::GetFirstAction

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1428 · function

```
TSharedPtr<FGraphActionNode> SGraphActionMenu::GetFirstAction()
```

AST · строки 1428–1432

```
1430 Объявляет — const TArray< TSharedPtr<FGraphActionNode> >& Nodes = GetFilteredActionNodes();
1431 Возвращает Nodes.Num() > 0 ? FilteredActionNodes[0] : TSharedPtr<FGraphActionNode>()
```

<a id="sym-1038836"></a>

## SGraphActionMenu::GetFilteredActionNodes

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1434 · function

```
const TArray<TSharedPtr<FGraphActionNode>> & SGraphActionMenu::GetFilteredActionNodes(int32 * OutSelectedIndex)
```

Границы Ctags · строки 1434–1453

```
1438 Вызывает FilteredActionNodes.Reset()
1439 Вызывает FilteredRootAction->GetLeafNodes(FilteredActionNodes)
1440 Вызывает ensureMsgf(GetTotalLeafNodes() == FilteredActionNodes.Num(), TEXT("FilteredActionNodes and GetTotalLeafNodes should match"))
1442 Если (OutSelectedIndex && SelectedAction)
1444   Цикл — for (int32 Idx = 0; Idx < FilteredActionNodes.Num(); ++Idx)
1446     Если (FilteredActionNodes[Idx] == SelectedAction)
1448       Записывает в *OutSelectedIndex значение Idx
1452 Возвращает FilteredActionNodes
```

<a id="sym-1038837"></a>

## SGraphActionMenu::GetTotalLeafNodes

Source/Editor/GraphEditor/Private/SGraphActionMenu.cpp, строка 1455 · function

```
int32 SGraphActionMenu::GetTotalLeafNodes() const
```

Возвращает результат FilteredRootAction->GetTotalLeafNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1455–1458

```
1457 Возвращает FilteredRootAction->GetTotalLeafNodes()
```

<a id="sym-1038838"></a>

## SGraphEditorActionMenu::~SGraphEditorActionMenu

Source/Editor/GraphEditor/Private/SGraphEditorActionMenu.cpp, строка 15 · function

```
SGraphEditorActionMenu::~SGraphEditorActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-1038839"></a>

## SGraphEditorActionMenu::Construct

Source/Editor/GraphEditor/Private/SGraphEditorActionMenu.cpp, строка 20 · function

```
void SGraphEditorActionMenu::Construct(const FArguments & InArgs)
```

AST · строки 20–51

```
24 Записывает в this->GraphObj значение InArgs._GraphObj
25 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
26 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
27 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
28 Записывает в this->AutoExpandActionMenu значение InArgs._AutoExpandActionMenu
29 Записывает в this->OnCreateWidgetForAction значение InArgs._OnCreateWidgetForAction
32 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5.0f) [ // Achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SGraphEditorActionMenu::OnActionSelected) .OnCollectAllActions(this, &SGraphEditorActionMenu::CollectAllActions) .AutoExpandActionMenu(AutoExpandActionMenu) .DraggedFromPins(DraggedFromPins) .GraphObj(GraphObj) .OnCreateWidgetForAction(OnCreateWidgetForAction) ] ] )
```

<a id="sym-1038840"></a>

## SGraphEditorActionMenu::RefreshAllActions

Source/Editor/GraphEditor/Private/SGraphEditorActionMenu.cpp, строка 53 · function

```
void SGraphEditorActionMenu::RefreshAllActions()
```

AST · строки 53–61

```
55 Если (GraphActionMenu)
57   Объявляет — constexpr bool bPreserveExpansion = true;
58   Объявляет — constexpr bool bHandleOnSelectionEvent = false;
59   Вызывает GraphActionMenu->RefreshAllActions(bPreserveExpansion, bHandleOnSelectionEvent)
```

<a id="sym-1038841"></a>

## SGraphEditorActionMenu::CollectAllActions

Source/Editor/GraphEditor/Private/SGraphEditorActionMenu.cpp, строка 63 · function

```
void SGraphEditorActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 63–78

```
66 Объявляет — FGraphContextMenuBuilder ContextMenuBuilder(GraphObj);
67 Если (DraggedFromPins.Num() > 0)
69   Записывает в ContextMenuBuilder.FromPin значение DraggedFromPins[0]
73 Вызывает GraphObj->GetSchema()->GetGraphContextActions(ContextMenuBuilder)
77 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-1038842"></a>

## SGraphEditorActionMenu::GetFilterTextBox

Source/Editor/GraphEditor/Private/SGraphEditorActionMenu.cpp, строка 80 · function

```
TSharedRef<SEditableTextBox> SGraphEditorActionMenu::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-1038843"></a>

## SGraphEditorActionMenu::OnActionSelected

Source/Editor/GraphEditor/Private/SGraphEditorActionMenu.cpp, строка 86 · function

```
void SGraphEditorActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 86–111

```
88 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedAction.Num() == 0)
90   Объявляет — bool bDoDismissMenus = true;
92   Если ( GraphObj != NULL )
94     Цикл — for ( int32 ActionIndex = 0; ActionIndex < SelectedAction.Num(); ActionIndex++ )
96       Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedAction[ActionIndex];
98       Если ( CurrentAction.IsValid() )
100         Если ( bDoDismissMenus )
102           Вызывает FSlateApplication::Get().DismissAllMenus()
103           Записывает в bDoDismissMenus значение false
106         Вызывает CurrentAction->PerformAction(GraphObj, DraggedFromPins, NewNodePosition)
```

<a id="sym-1038844"></a>

## GetNodeSize

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 77 · function

```
FVector2f GetNodeSize(const SGraphEditor & GraphEditor,const UEdGraphNode * Node)
```

AST · строки 77–86

```
79 Объявляет — FSlateRect Rect;
80 Если (GraphEditor.GetBoundsForNode(Node, Rect, 0.f))
82   Возвращает Rect.GetSize()
85 Возвращает Node->GetSize()
```

<a id="sym-1038845"></a>

## FAlignmentHelper::GetAlignmentDataForNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 91 · function

```
FAlignmentData FAlignmentHelper::GetAlignmentDataForNode(UEdGraphNode * Node)
```

AST · строки 91–104

```
93 Объявляет — float PropertyOffset = 0.f;
95 Объявляет — const float NodeSize = Orientation == Orient_Horizontal ? GetNodeSize(*GraphEditor, Node).X : GetNodeSize(*GraphEditor, Node).Y;
96 Выбор ветви — switch (AlignType)
98   Ветка EAlignType::Minimum
98     Записывает в PropertyOffset значение 0.f
98     Выходит из ближайшего цикла или switch — break;
99   Ветка EAlignType::Middle
99     Записывает в PropertyOffset значение NodeSize * .5f
99     Выходит из ближайшего цикла или switch — break;
100   Ветка EAlignType::Maximum
100     Записывает в PropertyOffset значение NodeSize
100     Выходит из ближайшего цикла или switch — break;
102 Объявляет — int32* Property = Orientation == Orient_Horizontal ? &Node->NodePosX : &Node->NodePosY;
103 Возвращает FAlignmentData(Node, *Property, PropertyOffset)
```

<a id="sym-1038846"></a>

## SGraphEditorImpl::GetPasteLocation2f

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 109 · function

```
UE::Slate::FDeprecateVector2DResult SGraphEditorImpl::GetPasteLocation2f() const
```

Возвращает результат GraphPanel->GetPastePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает GraphPanel->GetPastePosition()
```

<a id="sym-1038847"></a>

## SGraphEditorImpl::IsNodeTitleVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 114 · function

```
bool SGraphEditorImpl::IsNodeTitleVisible(const UEdGraphNode * Node,bool bEnsureVisible)
```

Возвращает результат GraphPanel->IsNodeTitleVisible с аргументами Node, bEnsureVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает GraphPanel->IsNodeTitleVisible(Node, bEnsureVisible)
```

<a id="sym-1038848"></a>

## SGraphEditorImpl::JumpToNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 119 · function

```
void SGraphEditorImpl::JumpToNode(const UEdGraphNode * JumpToMe,bool bRequestRename,bool bSelectNode)
```

AST · строки 119–123

```
121 Вызывает GraphPanel->JumpToNode(JumpToMe, bRequestRename, bSelectNode)
122 Вызывает FocusLockedEditorHere()
```

<a id="sym-1038849"></a>

## SGraphEditorImpl::JumpToPin

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 126 · function

```
void SGraphEditorImpl::JumpToPin(const UEdGraphPin * JumpToMe)
```

AST · строки 126–130

```
128 Вызывает GraphPanel->JumpToPin(JumpToMe)
129 Вызывает FocusLockedEditorHere()
```

<a id="sym-1038850"></a>

## SGraphEditorImpl::SupportsKeyboardFocus

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 133 · function

```
bool SGraphEditorImpl::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–136

```
135 Возвращает true
```

<a id="sym-1038851"></a>

## SGraphEditorImpl::OnFocusReceived

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 138 · function

```
FReply SGraphEditorImpl::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 138–142

```
140 Вызывает OnFocused.ExecuteIfBound(SharedThis(this))
141 Возвращает FReply::Handled()
```

<a id="sym-1038852"></a>

## SGraphEditorImpl::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 144 · function

```
FReply SGraphEditorImpl::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 144–155

```
146 Если (MouseEvent.IsMouseButtonDown(EKeys::ThumbMouseButton))
148   Вызывает OnNavigateHistoryBack.ExecuteIfBound()
150 Иначе
150   Если (MouseEvent.IsMouseButtonDown(EKeys::ThumbMouseButton2))
152     Вызывает OnNavigateHistoryForward.ExecuteIfBound()
154 Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Mouse)
```

<a id="sym-1038853"></a>

## SGraphEditorImpl::OnMouseMove

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 157 · function

```
FReply SGraphEditorImpl::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 157–165

```
159 Если (!MouseEvent.GetCursorDelta().IsZero())
161   Записывает в NumNodesAddedSinceLastPointerPosition значение 0
164 Возвращает SGraphEditor::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1038854"></a>

## SGraphEditorImpl::OnKeyDown

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 167 · function

```
FReply SGraphEditorImpl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 167–184

```
169 Объявляет — int32 NumNodes = GetCurrentGraph()->Nodes.Num();
170 Если (Commands->ProcessCommandBindings( InKeyEvent ) )
172   Объявляет — bool bPasteOperation = InKeyEvent.IsControlDown() && InKeyEvent.GetKey() == EKeys::V;
174   Если ( !bPasteOperation && GetCurrentGraph()->Nodes.Num() > NumNodes )
176     Вызывает OnNodeSpawnedByKeymap.ExecuteIfBound()
178   Возвращает FReply::Handled()
180 Иначе
182   Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1038855"></a>

## SGraphEditorImpl::NotifyGraphChanged

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 186 · function

```
void SGraphEditorImpl::NotifyGraphChanged()
```

AST · строки 186–189

```
188 Вызывает GetCurrentGraph()->NotifyGraphChanged()
```

<a id="sym-1038856"></a>

## SGraphEditorImpl::OnGraphChanged

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 191 · function

```
void SGraphEditorImpl::OnGraphChanged(const FEdGraphEditAction & InAction)
```

AST · строки 191–198

```
193 Объявляет — const bool bWasAddAction = (InAction.Action & GRAPHACTION_AddNode) != 0;
194 Если (bWasAddAction)
196   Операция — NumNodesAddedSinceLastPointerPosition++
```

<a id="sym-1038857"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 200 · function

```
void SGraphEditorImpl::GetPinContextMenuActionsForSchema(UToolMenu * InMenu) const
```

AST · строки 200–427

```
202 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("EdGraphSchemaPinActions");
203 Вызывает Section.InitSection("EdGraphSchemaPinActions", LOCTEXT("PinActionsMenuHeader", "Pin Actions"), FToolMenuInsert())
207 Объявляет — FToolUIAction SelectConnectedNodesAction;
208 Записывает в SelectConnectedNodesAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SGraphEditorImpl::ExecuteSelectConnectedNodesFromPin)
209 Записывает в SelectConnectedNodesAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::IsSelectConnectedNodesFromPinVisible, EEdGraphPinDirection::EGPD_Output)
210 Объявляет — TSharedPtr<FUICommandInfo> SelectAllOutputNodesCommand = FGraphEditorCommands::Get().SelectAllOutputNodes;
211 Вызывает Section.AddMenuEntry( SelectAllOutputNodesCommand->GetCommandName(), SelectAllOutputNodesCommand->GetLabel(), SelectAllOutputNodesCommand->GetDescription(), SelectAllOutputNodesCommand->GetIcon(), SelectConnectedNodesAction )
219 Записывает в SelectConnectedNodesAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::IsSelectConnectedNodesFromPinVisible, EEdGraphPinDirection::EGPD_Input)
220 Объявляет — TSharedPtr<FUICommandInfo> SelectAllInputNodesCommand = FGraphEditorCommands::Get().SelectAllInputNodes;
221 Вызывает Section.AddMenuEntry( SelectAllInputNodesCommand->GetCommandName(), SelectAllInputNodesCommand->GetLabel(), SelectAllInputNodesCommand->GetDescription(), SelectAllInputNodesCommand->GetIcon(), SelectConnectedNodesAction )
230 Объявляет — auto GetMenuEntryForPin = [](const UEdGraphPin* TargetPin, const FToolUIAction& Action, const FText& SingleDescFormat, const FText& MultiDescFormat, TMap< FString, uint32 >& LinkTitleCount) { FText Title = TargetPin->GetOwningNode()->GetNodeTitle(ENodeTitleType::ListView); const FText PinDisplayName = TargetPin->GetDisplayName(); if (!PinDisplayName.IsEmpty()) { // Add name of connection if possible FFormatNamedArguments Args; Args.Add(TEXT("NodeTitle"), Title); Args.Add(TEXT("PinName"), PinDisplayName); Title = FText::Format(LOCTEXT("JumpToDescPin", "{NodeTitle} ({PinName})"), Args); } uint32& Count = LinkTitleCount.FindOrAdd(Title.ToString()); FText Description; FFormatNamedArguments Args; Args.Add(TEXT("NodeTitle"), Title); Args.Add(TEXT("NumberOfNodes"), Count); if (Count == 0) { Description = FText::Format(SingleDescFormat, Args); } else { Description = FText::Format(MultiDescFormat, Args); } ++Count; return FToolMenuEntry::InitMenuEntry( NAME_None, Description, Description, FSlateIcon(), Action); };
270 Объявляет — FToolUIAction BreakPinLinksAction;
271 Записывает в BreakPinLinksAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SGraphEditorImpl::ExecuteBreakPinLinks)
272 Записывает в BreakPinLinksAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::IsBreakPinLinksVisible)
274 Объявляет — TSharedPtr<FUICommandInfo> BreakPinLinksCommand = FGraphEditorCommands::Get().BreakPinLinks;
275 Вызывает Section.AddMenuEntry( BreakPinLinksCommand->GetCommandName(), BreakPinLinksCommand->GetLabel(), BreakPinLinksCommand->GetDescription(), BreakPinLinksCommand->GetIcon(), BreakPinLinksAction )
286 Объявляет — FToolUIAction BreakLinksMenuVisibility;
287 Записывает в BreakLinksMenuVisibility.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::IsBreakPinLinksVisible)
289 Вызывает Section.AddSubMenu("BreakLinkTo", LOCTEXT("BreakLinkTo", "Break Link To..."), LOCTEXT("BreakSpecificLinks", "Break a specific link..."), FNewToolMenuDelegate::CreateLambda([this, GetMenuEntryForPin](UToolMenu* InToolMenu) { UGraphNodeContextMenuContext* NodeContext = InToolMenu->FindContext<UGraphNodeContextMenuContext>(); if (NodeContext && NodeContext->Pin) { FText SingleDescFormat = LOCTEXT("BreakDesc", "Break Link to {NodeTitle}"); FText MultiDescFormat = LOCTEXT("BreakDescMulti", "Break Link to {NodeTitle} ({NumberOfNodes})"); TMap< FString, uint32 > LinkTitleCount; for (UEdGraphPin* TargetPin : NodeContext->Pin->LinkedTo) { FToolUIAction BreakSpecificLinkAction; BreakSpecificLinkAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this, TargetPin](const FToolMenuContext& InMenuContext) { UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>(); check(NodeContext && NodeContext->Pin); NodeContext->Pin->GetSchema()->BreakSinglePinLink(const_cast<UEdGraphPin*>(NodeContext->Pin), TargetPin); }); InToolMenu->AddMenuEntry(NAME_None, GetMenuEntryForPin(TargetPin, BreakSpecificLinkAction, SingleDescFormat, MultiDescFormat, LinkTitleCount)); } } }), BreakLinksMenuVisibility, EUserInterfaceActionType::Button)
320 Объявляет — FToolUIAction BreakThisLinkAction;
321 Записывает в BreakThisLinkAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SGraphEditorImpl::ExecuteBreakPinLinks)
322 Записывает в BreakThisLinkAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::IsBreakThisLinkVisible)
324 Объявляет — TSharedPtr<FUICommandInfo> BreakThisLinkCommand = FGraphEditorCommands::Get().BreakThisLink;
325 Вызывает Section.AddMenuEntry( BreakThisLinkCommand->GetCommandName(), BreakThisLinkCommand->GetLabel(), BreakThisLinkCommand->GetDescription(), BreakThisLinkCommand->GetIcon(), BreakThisLinkAction )
335 Объявляет — FToolUIAction PinActionSubMenuVisibiliity;
336 Записывает в PinActionSubMenuVisibiliity.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::HasAnyLinkedPins)
340 Вызывает Section.AddSubMenu("JumpToConnection", LOCTEXT("JumpToConnection", "Jump to Connection..."), LOCTEXT("JumpToSpecificConnection", "Jump to specific connection..."), FNewToolMenuDelegate::CreateLambda([this, GetMenuEntryForPin](UToolMenu* InToolMenu) { UGraphNodeContextMenuContext* NodeContext = InToolMenu->FindContext<UGraphNodeContextMenuContext>(); check(NodeContext&& NodeContext->Pin); const SGraphEditor* ThisAsGraphEditor = this; FText SingleDescFormat = LOCTEXT("JumpDesc", "Jump to {NodeTitle}"); FText MultiDescFormat = LOCTEXT("JumpDescMulti", "Jump to {NodeTitle} ({NumberOfNodes})"); TMap< FString, uint32 > LinkTitleCount; for (UEdGraphPin* TargetPin : NodeContext->Pin->LinkedTo) { FToolUIAction JumpToConnectionAction; JumpToConnectionAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([ThisAsGraphEditor, TargetPin](const FToolMenuContext& InMenuContext) { const_cast<SGraphEditor*>(ThisAsGraphEditor)->JumpToPin(TargetPin); }); InToolMenu->AddMenuEntry(NAME_None, GetMenuEntryForPin(TargetPin, JumpToConnectionAction, SingleDescFormat, MultiDescFormat, LinkTitleCount)); } }), PinActionSubMenuVisibiliity, EUserInterfaceActionType::Button)
369 Вызывает Section.AddSubMenu("StraightenPinConnection", LOCTEXT("StraightenConnection", "Straighten Connection..."), LOCTEXT("StraightenSpecificConnection", "Straighten specific connection..."), FNewToolMenuDelegate::CreateLambda([this, GetMenuEntryForPin](UToolMenu* InToolMenu) { const UGraphNodeContextMenuContext* NodeContext = InToolMenu->FindContext<UGraphNodeContextMenuContext>(); // Add straighten all connected pins { FToolUIAction StraightenConnectionsAction; StraightenConnectionsAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& Context) { UGraphNodeContextMenuContext* NodeContext = Context.FindContext<UGraphNodeContextMenuContext>(); StraightenConnections(const_cast<UEdGraphPin*>(NodeContext->Pin), nullptr); }); StraightenConnectionsAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::HasAnyLinkedPins); InToolMenu->AddMenuEntry( NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, LOCTEXT("StraightenAllConnections", "Straighten All Pin Connections"), LOCTEXT("StraightenAllConnectionsTooltip", "Straightens all connected pins"), FGraphEditorCommands::Get().StraightenConnections->GetIcon(), StraightenConnectionsAction) ); } check(NodeContext && NodeContext->Pin); // Add individual pin connections FText SingleDescFormat = LOCTEXT("StraightenDesc", "Straighten Connection to {NodeTitle}"); FText MultiDescFormat = LOCTEXT("StraightenDescMulti", "Straighten Connection to {NodeTitle} ({NumberOfNodes})"); TMap< FString, uint32 > LinkTitleCount; for (UEdGraphPin* TargetPin : NodeContext->Pin->LinkedTo) { FToolUIAction StraightenConnectionAction; StraightenConnectionAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this, TargetPin](const FToolMenuContext& InMenuContext) { UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>(); if (NodeContext && NodeContext->Pin) { this->StraightenConnections(const_cast<UEdGraphPin*>(NodeContext->Pin), const_cast<UEdGraphPin*>(TargetPin)); } }); InToolMenu->AddMenuEntry(NAME_None, GetMenuEntryForPin(TargetPin, StraightenConnectionAction, SingleDescFormat, MultiDescFormat, LinkTitleCount)); } }), PinActionSubMenuVisibiliity, EUserInterfaceActionType::Button)
422 Объявляет — UAssetEditorToolkitMenuContext* AssetToolkitContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>();
423 Если (AssetToolkitContext && AssetToolkitContext->Toolkit.IsValid())
425   Вызывает AssetToolkitContext->Toolkit.Pin()->AddGraphEditorPinActionsToContextMenu(Section)
```

<a id="sym-1038858"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0102

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 231 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0102(const UEdGraphPin* TargetPin, const FToolUIAction& Action, const FText& SingleDescFormat, const FText& MultiDescFormat, TMap< FString, uint32 >& LinkTitleCount)
```

Лямбда AST · строки 231–266

```
230 Захват лямбды — []
232 Объявляет — FText Title = TargetPin->GetOwningNode()->GetNodeTitle(ENodeTitleType::ListView);
233 Объявляет — const FText PinDisplayName = TargetPin->GetDisplayName();
234 Если (!PinDisplayName.IsEmpty())
237   Объявляет — FFormatNamedArguments Args;
238   Вызывает Args.Add(TEXT("NodeTitle"), Title)
239   Вызывает Args.Add(TEXT("PinName"), PinDisplayName)
240   Записывает в Title значение FText::Format(LOCTEXT("JumpToDescPin", "{NodeTitle} ({PinName})"), Args)
243 Объявляет — uint32& Count = LinkTitleCount.FindOrAdd(Title.ToString());
245 Объявляет — FText Description;
246 Объявляет — FFormatNamedArguments Args;
247 Вызывает Args.Add(TEXT("NodeTitle"), Title)
248 Вызывает Args.Add(TEXT("NumberOfNodes"), Count)
250 Если (Count == 0)
252   Записывает в Description значение FText::Format(SingleDescFormat, Args)
254 Иначе
256   Записывает в Description значение FText::Format(MultiDescFormat, Args)
258 Операция — ++Count
260 Возвращает FToolMenuEntry::InitMenuEntry( NAME_None, Description, Description, FSlateIcon(), Action)
```

<a id="sym-1038859"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0202

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 293 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 293–314

```
292 Захват лямбды — [this, GetMenuEntryForPin]
294 Объявляет — UGraphNodeContextMenuContext* NodeContext = InToolMenu->FindContext<UGraphNodeContextMenuContext>();
295 Если (NodeContext && NodeContext->Pin)
297   Объявляет — FText SingleDescFormat = LOCTEXT("BreakDesc", "Break Link to {NodeTitle}");
298   Объявляет — FText MultiDescFormat = LOCTEXT("BreakDescMulti", "Break Link to {NodeTitle} ({NumberOfNodes})");
300   Объявляет — TMap< FString, uint32 > LinkTitleCount;
301   Перебор — for (UEdGraphPin* TargetPin : NodeContext->Pin->LinkedTo)
303     Объявляет — FToolUIAction BreakSpecificLinkAction;
304     Записывает в BreakSpecificLinkAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this, TargetPin](const FToolMenuContext& InMenuContext) { UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>(); check(NodeContext && NodeContext->Pin); NodeContext->Pin->GetSchema()->BreakSinglePinLink(const_cast<UEdGraphPin*>(NodeContext->Pin), TargetPin); })
311     Вызывает InToolMenu->AddMenuEntry(NAME_None, GetMenuEntryForPin(TargetPin, BreakSpecificLinkAction, SingleDescFormat, MultiDescFormat, LinkTitleCount))
```

<a id="sym-1038860"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0202::__anonf693a87c0302

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 305 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0202::__anonf693a87c0302(const FToolMenuContext& InMenuContext)
```

Лямбда AST · строки 305–309

```
304 Захват лямбды — [this, TargetPin]
306 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
307 Вызывает check(NodeContext && NodeContext->Pin)
308 Вызывает NodeContext->Pin->GetSchema()->BreakSinglePinLink(const_cast<UEdGraphPin*>(NodeContext->Pin), TargetPin)
```

<a id="sym-1038861"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0402

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 344 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0402(UToolMenu* InToolMenu)
```

Лямбда AST · строки 344–362

```
343 Захват лямбды — [this, GetMenuEntryForPin]
345 Объявляет — UGraphNodeContextMenuContext* NodeContext = InToolMenu->FindContext<UGraphNodeContextMenuContext>();
346 Вызывает check(NodeContext&& NodeContext->Pin)
348 Объявляет — const SGraphEditor* ThisAsGraphEditor = this;
349 Объявляет — FText SingleDescFormat = LOCTEXT("JumpDesc", "Jump to {NodeTitle}");
350 Объявляет — FText MultiDescFormat = LOCTEXT("JumpDescMulti", "Jump to {NodeTitle} ({NumberOfNodes})");
351 Объявляет — TMap< FString, uint32 > LinkTitleCount;
352 Перебор — for (UEdGraphPin* TargetPin : NodeContext->Pin->LinkedTo)
354   Объявляет — FToolUIAction JumpToConnectionAction;
355   Записывает в JumpToConnectionAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([ThisAsGraphEditor, TargetPin](const FToolMenuContext& InMenuContext) { const_cast<SGraphEditor*>(ThisAsGraphEditor)->JumpToPin(TargetPin); })
360   Вызывает InToolMenu->AddMenuEntry(NAME_None, GetMenuEntryForPin(TargetPin, JumpToConnectionAction, SingleDescFormat, MultiDescFormat, LinkTitleCount))
```

<a id="sym-1038862"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0402::__anonf693a87c0502

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 356 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0402::__anonf693a87c0502(const FToolMenuContext& InMenuContext)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [ThisAsGraphEditor, TargetPin]
357 Вызывает const_cast<SGraphEditor*>(ThisAsGraphEditor)->JumpToPin(TargetPin)
```

<a id="sym-1038863"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0602

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 373 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0602(UToolMenu* InToolMenu)
```

Лямбда AST · строки 373–416

```
372 Захват лямбды — [this, GetMenuEntryForPin]
374 Объявляет — const UGraphNodeContextMenuContext* NodeContext = InToolMenu->FindContext<UGraphNodeContextMenuContext>();
378 Объявляет — FToolUIAction StraightenConnectionsAction;
379 Записывает в StraightenConnectionsAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& Context) { UGraphNodeContextMenuContext* NodeContext = Context.FindContext<UGraphNodeContextMenuContext>(); StraightenConnections(const_cast<UEdGraphPin*>(NodeContext->Pin), nullptr); })
384 Записывает в StraightenConnectionsAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &SGraphEditorImpl::HasAnyLinkedPins)
386 Вызывает InToolMenu->AddMenuEntry( NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, LOCTEXT("StraightenAllConnections", "Straighten All Pin Connections"), LOCTEXT("StraightenAllConnectionsTooltip", "Straightens all connected pins"), FGraphEditorCommands::Get().StraightenConnections->GetIcon(), StraightenConnectionsAction) )
396 Вызывает check(NodeContext && NodeContext->Pin)
399 Объявляет — FText SingleDescFormat = LOCTEXT("StraightenDesc", "Straighten Connection to {NodeTitle}");
400 Объявляет — FText MultiDescFormat = LOCTEXT("StraightenDescMulti", "Straighten Connection to {NodeTitle} ({NumberOfNodes})");
401 Объявляет — TMap< FString, uint32 > LinkTitleCount;
402 Перебор — for (UEdGraphPin* TargetPin : NodeContext->Pin->LinkedTo)
404   Объявляет — FToolUIAction StraightenConnectionAction;
405   Записывает в StraightenConnectionAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this, TargetPin](const FToolMenuContext& InMenuContext) { UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>(); if (NodeContext && NodeContext->Pin) { this->StraightenConnections(const_cast<UEdGraphPin*>(NodeContext->Pin), const_cast<UEdGraphPin*>(TargetPin)); } })
414   Вызывает InToolMenu->AddMenuEntry(NAME_None, GetMenuEntryForPin(TargetPin, StraightenConnectionAction, SingleDescFormat, MultiDescFormat, LinkTitleCount))
```

<a id="sym-1038864"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0602::__anonf693a87c0702

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 380 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0602::__anonf693a87c0702(const FToolMenuContext& Context)
```

Лямбда AST · строки 380–383

```
379 Захват лямбды — [this]
381 Объявляет — UGraphNodeContextMenuContext* NodeContext = Context.FindContext<UGraphNodeContextMenuContext>();
382 Вызывает StraightenConnections(const_cast<UEdGraphPin*>(NodeContext->Pin), nullptr)
```

<a id="sym-1038865"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0602::__anonf693a87c0802

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 406 · function

```
SGraphEditorImpl::GetPinContextMenuActionsForSchema::__anonf693a87c0602::__anonf693a87c0802(const FToolMenuContext& InMenuContext)
```

Лямбда AST · строки 406–412

```
405 Захват лямбды — [this, TargetPin]
407 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
408 Если (NodeContext && NodeContext->Pin)
410   Вызывает this->StraightenConnections(const_cast<UEdGraphPin*>(NodeContext->Pin), const_cast<UEdGraphPin*>(TargetPin))
```

<a id="sym-1038866"></a>

## SGraphEditorImpl::ExecuteBreakPinLinks

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 429 · function

```
void SGraphEditorImpl::ExecuteBreakPinLinks(const FToolMenuContext & InContext) const
```

AST · строки 429–437

```
431 Объявляет — UGraphNodeContextMenuContext* NodeContext = InContext.FindContext<UGraphNodeContextMenuContext>();
432 Если (NodeContext && NodeContext->Pin)
434   Объявляет — const UEdGraphSchema* Schema = NodeContext->Pin->GetSchema();
435   Вызывает Schema->BreakPinLinks(const_cast<UEdGraphPin&>(*(NodeContext->Pin)), true)
```

<a id="sym-1038867"></a>

## SGraphEditorImpl::IsBreakPinLinksVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 439 · function

```
bool SGraphEditorImpl::IsBreakPinLinksVisible(const FToolMenuContext & InContext) const
```

AST · строки 439–448

```
441 Объявляет — UGraphNodeContextMenuContext* NodeContext = InContext.FindContext<UGraphNodeContextMenuContext>();
442 Если (NodeContext && NodeContext->Pin)
444   Возвращает !NodeContext->bIsDebugging && (NodeContext->Pin->LinkedTo.Num() > 1)
447 Возвращает false
```

<a id="sym-1038868"></a>

## SGraphEditorImpl::IsBreakThisLinkVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 450 · function

```
bool SGraphEditorImpl::IsBreakThisLinkVisible(const FToolMenuContext & InContext) const
```

AST · строки 450–459

```
452 Объявляет — UGraphNodeContextMenuContext* NodeContext = InContext.FindContext<UGraphNodeContextMenuContext>();
453 Если (NodeContext && NodeContext->Pin)
455   Возвращает !NodeContext->bIsDebugging && (NodeContext->Pin->LinkedTo.Num() == 1)
458 Возвращает false
```

<a id="sym-1038869"></a>

## SGraphEditorImpl::HasAnyLinkedPins

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 461 · function

```
bool SGraphEditorImpl::HasAnyLinkedPins(const FToolMenuContext & InContext) const
```

AST · строки 461–470

```
463 Объявляет — UGraphNodeContextMenuContext* NodeContext = InContext.FindContext<UGraphNodeContextMenuContext>();
464 Если (NodeContext && NodeContext->Pin)
466   Возвращает (NodeContext->Pin->LinkedTo.Num() > 0)
469 Возвращает false
```

<a id="sym-1038870"></a>

## SGraphEditorImpl::ExecuteSelectConnectedNodesFromPin

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 472 · function

```
void SGraphEditorImpl::ExecuteSelectConnectedNodesFromPin(const FToolMenuContext & InContext) const
```

AST · строки 472–479

```
474 Объявляет — UGraphNodeContextMenuContext* NodeContext = InContext.FindContext<UGraphNodeContextMenuContext>();
475 Если (NodeContext && NodeContext->Pin)
477   Вызывает SelectAllNodesInDirection(NodeContext->Pin)
```

<a id="sym-1038871"></a>

## SGraphEditorImpl::SelectAllNodesInDirection

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 481 · function

```
void SGraphEditorImpl::SelectAllNodesInDirection(const UEdGraphPin * InGraphPin) const
```

AST · строки 481–528

```
484 Операция — struct FDirectionalNodeVisitor { FDirectionalNodeVisitor(const UEdGraphPin* StartingPin, EEdGraphPinDirection TargetDirection) : Direction(TargetDirection) { TraversePin(StartingPin); } /** If the pin is the right direction, visits each of its attached nodes */ void TraversePin(const UEdGraphPin* Pin) { if (Pin->Direction == Direction) { for (UEdGraphPin* LinkedPin : Pin->LinkedTo) { VisitNode(LinkedPin->GetOwningNode()); } } } /** If the node has already been visited, does nothing. Otherwise it traverses each of its pins. */ void VisitNode(const UEdGraphNode* Node) { bool bAlreadyVisited = false; VisitedNodes.Add(Node, &bAlreadyVisited); if (!bAlreadyVisited) { for (UEdGraphPin* Pin : Node->Pins) { TraversePin(Pin); } } } EEdGraphPinDirection Direction; TSet<const UEdGraphNode*> VisitedNodes; }
523 Объявляет — FDirectionalNodeVisitor NodeVisitor(InGraphPin, InGraphPin->Direction);
524 Перебор — for (const UEdGraphNode* Node : NodeVisitor.VisitedNodes)
526   Вызывает const_cast<SGraphEditorImpl*>(this)->SetNodeSelection(const_cast<UEdGraphNode*>(Node), true)
```

<a id="sym-1038872"></a>

## SGraphEditorImpl::SelectAllNodesInDirection::FDirectionalNodeVisitor::FDirectionalNodeVisitor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 486 · function

```
SGraphEditorImpl::SelectAllNodesInDirection::FDirectionalNodeVisitor::FDirectionalNodeVisitor(const UEdGraphPin * StartingPin,EEdGraphPinDirection TargetDirection)
```

AST · строки 486–490

```
487 Инициализирует — : Direction(TargetDirection)
489 Вызывает TraversePin(StartingPin)
```

<a id="sym-1038873"></a>

## SGraphEditorImpl::SelectAllNodesInDirection::FDirectionalNodeVisitor::TraversePin

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 493 · function

```
void SGraphEditorImpl::SelectAllNodesInDirection::FDirectionalNodeVisitor::TraversePin(const UEdGraphPin * Pin)
```

AST · строки 493–502

```
495 Если (Pin->Direction == Direction)
497   Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
499     Вызывает VisitNode(LinkedPin->GetOwningNode())
```

<a id="sym-1038874"></a>

## SGraphEditorImpl::SelectAllNodesInDirection::FDirectionalNodeVisitor::VisitNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 505 · function

```
void SGraphEditorImpl::SelectAllNodesInDirection::FDirectionalNodeVisitor::VisitNode(const UEdGraphNode * Node)
```

AST · строки 505–517

```
507 Объявляет — bool bAlreadyVisited = false;
508 Вызывает VisitedNodes.Add(Node, &bAlreadyVisited)
510 Если (!bAlreadyVisited)
512   Перебор — for (UEdGraphPin* Pin : Node->Pins)
514     Вызывает TraversePin(Pin)
```

<a id="sym-1038875"></a>

## SGraphEditorImpl::IsSelectConnectedNodesFromPinVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 530 · function

```
bool SGraphEditorImpl::IsSelectConnectedNodesFromPinVisible(const FToolMenuContext & InContext,EEdGraphPinDirection DirectionToSelect) const
```

AST · строки 530–539

```
532 Объявляет — UGraphNodeContextMenuContext* NodeContext = InContext.FindContext<UGraphNodeContextMenuContext>();
533 Если (NodeContext && NodeContext->Pin)
535   Возвращает (NodeContext->Pin->Direction == DirectionToSelect) && NodeContext->Pin->HasAnyConnections()
538 Возвращает false
```

<a id="sym-1038876"></a>

## SGraphEditorImpl::GetSelectedNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 546 · function

```
const TSet<class UObject * > & SGraphEditorImpl::GetSelectedNodes() const
```

Возвращает результат GraphPanel->SelectionManager.GetSelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 546–549

```
548 Возвращает GraphPanel->SelectionManager.GetSelectedNodes()
```

<a id="sym-1038877"></a>

## SGraphEditorImpl::ClearSelectionSet

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 551 · function

```
void SGraphEditorImpl::ClearSelectionSet()
```

Передаёт управление GraphPanel->SelectionManager.ClearSelectionSet без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает GraphPanel->SelectionManager.ClearSelectionSet()
```

<a id="sym-1038878"></a>

## SGraphEditorImpl::SetNodeSelection

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 556 · function

```
void SGraphEditorImpl::SetNodeSelection(UEdGraphNode * Node,bool bSelect)
```

Передаёт управление GraphPanel->SelectionManager.SetNodeSelection с аргументами Node, bSelect. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает GraphPanel->SelectionManager.SetNodeSelection(Node, bSelect)
```

<a id="sym-1038879"></a>

## SGraphEditorImpl::SelectAllNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 561 · function

```
void SGraphEditorImpl::SelectAllNodes()
```

AST · строки 561–574

```
563 Объявляет — FGraphPanelSelectionSet NewSet;
564 Цикл — for (int32 NodeIndex = 0; NodeIndex < EdGraphObj->Nodes.Num(); ++NodeIndex)
566   Объявляет — UEdGraphNode* Node = EdGraphObj->Nodes[NodeIndex];
567   Если (Node)
569     Вызывает ensureMsgf(Node->IsValidLowLevel(), TEXT("Node is invalid"))
570     Вызывает NewSet.Add(Node)
573 Вызывает GraphPanel->SelectionManager.SetSelectionSet(NewSet)
```

<a id="sym-1038880"></a>

## SGraphEditorImpl::GetGraphPinForMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 576 · function

```
UEdGraphPin * SGraphEditorImpl::GetGraphPinForMenu()
```

Возвращает результат GraphPinForMenu.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает GraphPinForMenu.Get()
```

<a id="sym-1038881"></a>

## SGraphEditorImpl::GetGraphNodeForMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 581 · function

```
UEdGraphNode * SGraphEditorImpl::GetGraphNodeForMenu()
```

Возвращает результат GraphNodeForMenu.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает GraphNodeForMenu.Get()
```

<a id="sym-1038882"></a>

## SGraphEditorImpl::ZoomToFit

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 586 · function

```
void SGraphEditorImpl::ZoomToFit(bool bOnlySelection)
```

Передаёт управление GraphPanel->ZoomToFit с аргументами bOnlySelection. Сам вызов записан как отдельная инструкция.

AST · строки 586–589

```
588 Вызывает GraphPanel->ZoomToFit(bOnlySelection)
```

<a id="sym-1038883"></a>

## SGraphEditorImpl::GetBoundsForSelectedNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 590 · function

```
bool SGraphEditorImpl::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

Возвращает результат GraphPanel->GetBoundsForSelectedNodes с аргументами Rect, Padding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает GraphPanel->GetBoundsForSelectedNodes(Rect, Padding)
```

<a id="sym-1038884"></a>

## SGraphEditorImpl::GetBoundsForNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 595 · function

```
bool SGraphEditorImpl::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & Rect,float Padding) const
```

AST · строки 595–607

```
597 Объявляет — FVector2f TopLeft, BottomRight;
598 Если (GraphPanel->GetBoundsForNode(InNode, TopLeft, BottomRight, Padding))
600   Записывает в Rect.Left значение TopLeft.X
601   Записывает в Rect.Top значение TopLeft.Y
602   Записывает в Rect.Bottom значение BottomRight.Y
603   Записывает в Rect.Right значение BottomRight.X
604   Возвращает true
606 Возвращает false
```

<a id="sym-1038885"></a>

## SGraphEditorImpl::StraightenConnections

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 609 · function

```
void SGraphEditorImpl::StraightenConnections()
```

AST · строки 609–613

```
611 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().StraightenConnections->GetLabel());
612 Вызывает GraphPanel->StraightenConnections()
```

<a id="sym-1038886"></a>

## SGraphEditorImpl::StraightenConnections

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 615 · function

```
void SGraphEditorImpl::StraightenConnections(UEdGraphPin * SourcePin,UEdGraphPin * PinToAlign) const
```

AST · строки 615–619

```
617 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().StraightenConnections->GetLabel());
618 Вызывает GraphPanel->StraightenConnections(SourcePin, PinToAlign)
```

<a id="sym-1038887"></a>

## SGraphEditorImpl::RefreshNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 621 · function

```
void SGraphEditorImpl::RefreshNode(UEdGraphNode & Node)
```

Передаёт управление GraphPanel->RefreshNode с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает GraphPanel->RefreshNode(Node)
```

<a id="sym-1038888"></a>

## SGraphEditorImpl::Construct

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 626 · function

```
void SGraphEditorImpl::Construct(const FArguments & InArgs)
```

Текст тела в диапазоне Ctags · строки 626–890

```
628 Строка реализации — Commands = MakeShareable( new FUICommandList() );
629 Строка реализации — IsEditable = InArgs._IsEditable;
630 Строка реализации — DisplayAsReadOnly = InArgs._DisplayAsReadOnly;
631 Строка реализации — Appearance = InArgs._Appearance;
632 Строка реализации — TitleBar	= InArgs._TitleBar;
633 Строка реализации — bAutoExpandActionMenu = InArgs._AutoExpandActionMenu;
634 Строка реализации — ShowGraphStateOverlay = InArgs._ShowGraphStateOverlay;
636 Строка реализации — OnNavigateHistoryBack = InArgs._OnNavigateHistoryBack;
637 Строка реализации — OnNavigateHistoryForward = InArgs._OnNavigateHistoryForward;
638 Строка реализации — OnNodeSpawnedByKeymap = InArgs._GraphEvents.OnNodeSpawnedByKeymap;
639 Строка реализации — OnTickDelegate = InArgs._OnTick;
641 Строка реализации — NumNodesAddedSinceLastPointerPosition = 0;
645 Строка реализации — FGraphEditorCommands::Register();
649 Строка реализации — Commands->MapAction( FGraphEditorCommands::Get().ReconstructNodes,
650 Строка реализации — FExecuteAction::CreateSP( this, &SGraphEditorImpl::ReconstructNodes ),
651 Строка реализации — FCanExecuteAction::CreateSP( this, &SGraphEditorImpl::CanReconstructNodes )
652 Строка реализации — );
654 Строка реализации — Commands->MapAction( FGraphEditorCommands::Get().BreakNodeLinks,
655 Строка реализации — FExecuteAction::CreateSP( this, &SGraphEditorImpl::BreakNodeLinks ),
656 Строка реализации — FCanExecuteAction::CreateSP( this, &SGraphEditorImpl::CanBreakNodeLinks )
657 Строка реализации — );
659 Строка реализации — Commands->MapAction(FGraphEditorCommands::Get().SummonCreateNodeMenu,
660 Строка реализации — FExecuteAction::CreateSP(this, &SGraphEditorImpl::SummonCreateNodeMenu),
661 Строка реализации — FCanExecuteAction::CreateSP(this, &SGraphEditorImpl::CanSummonCreateNodeMenu)
662 Строка реализации — );
664 Строка реализации — Commands->MapAction(FGraphEditorCommands::Get().StraightenConnections,
665 Строка реализации — FExecuteAction::CreateSP(this, &SGraphEditorImpl::StraightenConnections)
666 Строка реализации — );
669 Строка реализации — const TSharedPtr<FUICommandList>& AdditionalCommands = InArgs._AdditionalCommands;
670 Условие в исходнике — if ( AdditionalCommands.IsValid() )
672 Строка реализации — Commands->Append( AdditionalCommands.ToSharedRef() );
677 Строка реализации — bResetMenuContext = false;
678 Строка реализации — GraphPinForMenu.SetPin(nullptr);
679 Строка реализации — EdGraphObj = InArgs._GraphToEdit;
681 Строка реализации — OnFocused = InArgs._GraphEvents.OnFocused;
682 Строка реализации — OnCreateActionMenuAtLocation = InArgs._GraphEvents.OnCreateActionMenuAtLocation;
683 Строка реализации — OnCreateNodeOrPinMenu = InArgs._GraphEvents.OnCreateNodeOrPinMenu;
685 Строка реализации — struct Local
687 Строка реализации — static FText GetCornerText(TAttribute<FGraphAppearanceInfo> Appearance, FText DefaultText)
689 Строка реализации — FText OverrideText = Appearance.Get().CornerText;
690 Возвращает — return !OverrideText.IsEmpty() ? OverrideText : DefaultText;
693 Строка реализации — static FText GetPIENotifyText(TAttribute<FGraphAppearanceInfo> Appearance, FText DefaultText)
695 Строка реализации — FText OverrideText = Appearance.Get().PIENotifyText;
696 Возвращает — return !OverrideText.IsEmpty() ? OverrideText : DefaultText;
699 Строка реализации — static FText GetReadOnlyText(TAttribute<FGraphAppearanceInfo>Appearance, FText DefaultText)
701 Строка реализации — FText OverrideText = Appearance.Get().ReadOnlyText;
702 Возвращает — return !OverrideText.IsEmpty() ? OverrideText : DefaultText;
705 Строка реализации — static FText GetWarningText(TAttribute<FGraphAppearanceInfo> Appearance, FText DefaultText)
707 Строка реализации — FText OverrideText = Appearance.Get().WarningText;
708 Возвращает — return !OverrideText.IsEmpty() ? OverrideText : DefaultText;
712 Строка реализации — FText DefaultCornerText = Appearance.Get().CornerText;
713 Строка реализации — TAttribute<FText> CornerText = Appearance.IsBound() ?
714 Строка реализации — TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::GetCornerText, Appearance, DefaultCornerText)) :
715 Строка реализации — TAttribute<FText>(DefaultCornerText);
717 Строка реализации — FText DefaultPIENotify(LOCTEXT("GraphSimulatingText", "SIMULATING"));
718 Строка реализации — TAttribute<FText> PIENotifyText = Appearance.IsBound() ?
719 Строка реализации — TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::GetPIENotifyText, Appearance, DefaultPIENotify)) :
720 Строка реализации — TAttribute<FText>(DefaultPIENotify);
722 Строка реализации — FText DefaultReadOnlyText(LOCTEXT("GraphReadOnlyText", "READ-ONLY"));
723 Строка реализации — TAttribute<FText> ReadOnlyText = Appearance.IsBound() ?
724 Строка реализации — TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::GetReadOnlyText, Appearance, DefaultReadOnlyText)) :
725 Строка реализации — TAttribute<FText>(DefaultReadOnlyText);
727 Строка реализации — FText DefaultWarningText;
728 Строка реализации — TAttribute<FText> WarningText = Appearance.IsBound() ?
729 Строка реализации — TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::GetWarningText, Appearance, DefaultWarningText)) :
730 Строка реализации — TAttribute<FText>(DefaultWarningText);
732 Строка реализации — TSharedPtr<SOverlay> OverlayWidget;
734 Строка реализации — GraphPanel = SNew(SGraphPanel)
735 Строка реализации — .GraphObj( EdGraphObj )
736 Строка реализации — .DiffResults( InArgs._DiffResults)
737 Строка реализации — .FocusedDiffResult( InArgs._FocusedDiffResult)
738 Строка реализации — .OnGetContextMenuFor( this, &SGraphEditorImpl::GraphEd_OnGetContextMenuFor )
739 Строка реализации — .OnSelectionChanged( InArgs._GraphEvents.OnSelectionChanged )
740 Строка реализации — .OnNodeDoubleClicked( InArgs._GraphEvents.OnNodeDoubleClicked )
741 Строка реализации — .IsEditable( this, &SGraphEditorImpl::IsGraphEditable )
742 Строка реализации — .DisplayAsReadOnly( this, &SGraphEditorImpl::DisplayGraphAsReadOnly )
743 Строка реализации — .OnDropActors(InArgs._GraphEvents.OnDropActors)
744 Строка реализации — .OnDropStreamingLevels( InArgs._GraphEvents.OnDropStreamingLevels )
745 Строка реализации — .OnVerifyTextCommit( InArgs._GraphEvents.OnVerifyTextCommit )
746 Строка реализации — .OnTextCommitted( InArgs._GraphEvents.OnTextCommitted )
747 Строка реализации — .OnSpawnNodeByShortcutAtLocation( InArgs._GraphEvents.OnSpawnNodeByShortcutAtLocation)
749 Строка реализации — .OnDisallowedPinConnection( InArgs._GraphEvents.OnDisallowedPinConnection )
750 Строка реализации — .ShowGraphStateOverlay(InArgs._ShowGraphStateOverlay)
751 Строка реализации — .AllowConnectionSlicing(InArgs._AllowConnectionSlicing)
752 Строка реализации — .OnDoubleClicked(InArgs._GraphEvents.OnDoubleClicked)
753 Строка реализации — .OnMouseButtonDown(InArgs._GraphEvents.OnMouseButtonDown)
754 Строка реализации — .OnNodeSingleClicked(InArgs._GraphEvents.OnNodeSingleClicked);
756 Строка реализации — TSharedPtr<SWidget> GraphPanelWidget;
757 Директива препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
758 Условие в исходнике — if (InArgs._GraphSupportsInvalidation)
760 Строка реализации — GraphPanelWidget = SNew(SInvalidationPanel)
761 Строка реализации — .UseDynamicInvalidation(true)
763 Строка реализации — [
764 Строка реализации — GraphPanel.ToSharedRef()
765 Строка реализации — ];
767 Альтернативная ветвь — else
769 Директива препроцессора — #endif
770 Строка реализации — GraphPanelWidget = GraphPanel;
771 Директива препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
773 Директива препроцессора — #endif
775 Строка реализации — this->ChildSlot
776 Строка реализации — [
777 Строка реализации — SAssignNew(OverlayWidget, SOverlay)
780 Строка реализации — +SOverlay::Slot()
781 Строка реализации — .Expose(GraphPanelSlot)
782 Строка реализации — [
783 Строка реализации — GraphPanelWidget.ToSharedRef()
784 Строка реализации — ]
787 Строка реализации — +SOverlay::Slot()
788 Строка реализации — .Padding(5)
789 Строка реализации — .VAlign(VAlign_Top)
790 Строка реализации — .HAlign(HAlign_Right)
791 Строка реализации — [
792 Строка реализации — SNew(STextBlock)
793 Строка реализации — .TextStyle( FAppStyle::Get(), "Graph.ZoomText" )
794 Строка реализации — .Text( this, &SGraphEditorImpl::GetZoomText )
795 Строка реализации — .ColorAndOpacity( this, &SGraphEditorImpl::GetZoomTextColorAndOpacity )
796 Строка реализации — ]
799 Строка реализации — +SOverlay::Slot()
800 Строка реализации — .VAlign(VAlign_Top)
801 Строка реализации — [
802 Строка реализации — SNew(SVerticalBox)
803 Строка реализации — + SVerticalBox::Slot()
804 Строка реализации — [
805 Строка реализации — InArgs._TitleBar.IsValid() ? InArgs._TitleBar.ToSharedRef() : (TSharedRef<SWidget>)SNullWidget::NullWidget
806 Строка реализации — ]
807 Строка реализации — + SVerticalBox::Slot()
808 Строка реализации — .Padding(20.f, 20.f, 20.f, 0.f)
809 Строка реализации — .VAlign(VAlign_Top)
810 Строка реализации — .HAlign(HAlign_Center)
811 Строка реализации — .AutoHeight()
812 Строка реализации — [
813 Строка реализации — SNew(SBorder)
814 Строка реализации — .Padding(FMargin(10.f, 4.f))
815 Строка реализации — .BorderImage(FAppStyle::GetBrush(TEXT("Graph.InstructionBackground")))
816 Строка реализации — .BorderBackgroundColor(this, &SGraphEditorImpl::InstructionBorderColor)
817 Строка реализации — .HAlign(HAlign_Center)
818 Строка реализации — .ColorAndOpacity(this, &SGraphEditorImpl::InstructionTextTint)
819 Строка реализации — .Visibility(this, &SGraphEditorImpl::InstructionTextVisibility)
820 Строка реализации — [
821 Строка реализации — SNew(STextBlock)
822 Строка реализации — .TextStyle(FAppStyle::Get(), "Graph.InstructionText")
823 Строка реализации — .Text(this, &SGraphEditorImpl::GetInstructionText)
824 Строка реализации — ]
825 Строка реализации — ]
826 Строка реализации — ]
829 Строка реализации — +SOverlay::Slot()
830 Строка реализации — .Padding(10)
831 Строка реализации — .VAlign(VAlign_Bottom)
832 Строка реализации — .HAlign(HAlign_Left)
833 Строка реализации — [
834 Строка реализации — SNew(STextBlock)
835 Строка реализации — .Visibility(EVisibility::Visible)
836 Строка реализации — .TextStyle(FAppStyle::Get(), "Graph.WarningText")
837 Строка реализации — .Text(WarningText)
838 Строка реализации — ]
841 Строка реализации — +SOverlay::Slot()
842 Строка реализации — .Padding(10)
843 Строка реализации — .VAlign(VAlign_Bottom)
844 Строка реализации — .HAlign(HAlign_Right)
845 Строка реализации — [
846 Строка реализации — SNew(STextBlock)
847 Строка реализации — .Visibility( EVisibility::HitTestInvisible )
848 Строка реализации — .TextStyle( FAppStyle::Get(), "Graph.CornerText" )
849 Строка реализации — .Text(CornerText)
850 Строка реализации — ]
853 Строка реализации — +SOverlay::Slot()
854 Строка реализации — .Padding(20)
855 Строка реализации — .VAlign(VAlign_Top)
856 Строка реализации — .HAlign(HAlign_Right)
857 Строка реализации — [
858 Строка реализации — SNew(STextBlock)
859 Строка реализации — .Visibility(this, &SGraphEditorImpl::PIENotification)
860 Строка реализации — .TextStyle( FAppStyle::Get(), "Graph.SimulatingText" )
861 Строка реализации — .Text( PIENotifyText )
862 Строка реализации — ]
865 Строка реализации — + SOverlay::Slot()
866 Строка реализации — .Padding(20)
867 Строка реализации — .VAlign(VAlign_Top)
868 Строка реализации — .HAlign(HAlign_Right)
869 Строка реализации — [
870 Строка реализации — SNew(STextBlock)
871 Строка реализации — .Visibility(this, &SGraphEditorImpl::ReadOnlyVisibility)
872 Строка реализации — .TextStyle(FAppStyle::Get(), "Graph.CornerText")
873 Строка реализации — .Text(ReadOnlyText)
874 Строка реализации — ]
877 Строка реализации — +SOverlay::Slot()
878 Строка реализации — .Padding(15.f)
879 Строка реализации — .VAlign(VAlign_Bottom)
880 Строка реализации — .HAlign(HAlign_Right)
881 Строка реализации — [
882 Строка реализации — SAssignNew(NotificationListPtr, SNotificationList)
883 Строка реализации — .Visibility(EVisibility::Visible)
884 Строка реализации — ]
885 Строка реализации — ];
887 Строка реализации — GraphPanel->RestoreViewSettings(FVector2f::ZeroVector, -1.0f);
889 Строка реализации — NotifyGraphChanged();
```

<a id="sym-1038889"></a>

## SGraphEditorImpl::Construct::Local::GetCornerText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 687 · function

```
FText SGraphEditorImpl::Construct::Local::GetCornerText(TAttribute<FGraphAppearanceInfo> Appearance,FText DefaultText)
```

AST · строки 687–691

```
689 Объявляет — FText OverrideText = Appearance.Get().CornerText;
690 Возвращает !OverrideText.IsEmpty() ? OverrideText : DefaultText
```

<a id="sym-1038890"></a>

## SGraphEditorImpl::Construct::Local::GetPIENotifyText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 693 · function

```
FText SGraphEditorImpl::Construct::Local::GetPIENotifyText(TAttribute<FGraphAppearanceInfo> Appearance,FText DefaultText)
```

AST · строки 693–697

```
695 Объявляет — FText OverrideText = Appearance.Get().PIENotifyText;
696 Возвращает !OverrideText.IsEmpty() ? OverrideText : DefaultText
```

<a id="sym-1038891"></a>

## SGraphEditorImpl::Construct::Local::GetReadOnlyText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 699 · function

```
FText SGraphEditorImpl::Construct::Local::GetReadOnlyText(TAttribute<FGraphAppearanceInfo> Appearance,FText DefaultText)
```

AST · строки 699–703

```
701 Объявляет — FText OverrideText = Appearance.Get().ReadOnlyText;
702 Возвращает !OverrideText.IsEmpty() ? OverrideText : DefaultText
```

<a id="sym-1038892"></a>

## SGraphEditorImpl::Construct::Local::GetWarningText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 705 · function

```
FText SGraphEditorImpl::Construct::Local::GetWarningText(TAttribute<FGraphAppearanceInfo> Appearance,FText DefaultText)
```

AST · строки 705–709

```
707 Объявляет — FText OverrideText = Appearance.Get().WarningText;
708 Возвращает !OverrideText.IsEmpty() ? OverrideText : DefaultText
```

<a id="sym-1038893"></a>

## SGraphEditorImpl::PIENotification

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 892 · function

```
EVisibility SGraphEditorImpl::PIENotification() const
```

AST · строки 892–899

```
894 Если (ShowGraphStateOverlay.Get() && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != NULL))
896   Возвращает EVisibility::Visible
898 Возвращает EVisibility::Hidden
```

<a id="sym-1038894"></a>

## SGraphEditorImpl::~SGraphEditorImpl

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 901 · function

```
SGraphEditorImpl::~SGraphEditorImpl()
```

AST · строки 901–907

```
903 Если (FocusEditorTimer.IsValid())
905   Вызывает UnRegisterActiveTimer(FocusEditorTimer.Pin().ToSharedRef())
```

<a id="sym-1038895"></a>

## SGraphEditorImpl::Tick

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 909 · function

```
void SGraphEditorImpl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 909–931

```
911 Если (bResetMenuContext)
913   Вызывает GraphPinForMenu.SetPin(nullptr)
914   Вызывает GraphNodeForMenu.Reset()
915   Записывает в bResetMenuContext значение false
919 Если ((EdGraphObj != NULL) && GraphPanel.IsValid())
921   Если (GraphPanel->HasMoved() && IsLocked())
923     Вызывает FocusLockedEditorHere()
927 Если (OnTickDelegate.IsBound())
929   Вызывает OnTickDelegate.Execute(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1038896"></a>

## SGraphEditorImpl::OnClosedActionMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 933 · function

```
void SGraphEditorImpl::OnClosedActionMenu()
```

Передаёт управление GraphPanel->OnStopMakingConnection с аргументами /*bForceStop=*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает GraphPanel->OnStopMakingConnection(/*bForceStop=*/ true)
```

<a id="sym-1038897"></a>

## SGraphEditorImpl::AddContextMenuCommentSection

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 938 · function

```
void SGraphEditorImpl::AddContextMenuCommentSection(UToolMenu * InMenu)
```

AST · строки 938–1066

```
940 Объявляет — UGraphNodeContextMenuContext* Context = InMenu->FindContext<UGraphNodeContextMenuContext>();
941 Если (!Context)
943   Завершает вызов без значения
946 Объявляет — const UEdGraphSchema* GraphSchema = Context->Graph->GetSchema();
947 Если (!GraphSchema || GraphSchema->GetParentContextMenuName() == NAME_None)
949   Завершает вызов без значения
953 Операция — struct Local { // Called by the EditableText widget to get the current comment for the node static FString GetNodeComment(TWeakObjectPtr<UEdGraphNode> NodeWeakPtr) { if (UEdGraphNode* SelectedNode = NodeWeakPtr.Get()) { return SelectedNode->NodeComment; } return FString(); } // Called by the EditableText widget when the user types a new comment for the selected node static void OnNodeCommentTextCommitted(const FText& NewText, ETextCommit::Type CommitInfo, TWeakObjectPtr<UEdGraphNode> NodeWeakPtr) { // Apply the change to the selected actor UEdGraphNode* SelectedNode = NodeWeakPtr.Get(); FString NewString = NewText.ToString(); if (SelectedNode && !SelectedNode->NodeComment.Equals(NewString, ESearchCase::CaseSensitive)) { // send property changed events const FScopedTransaction Transaction(LOCTEXT("EditNodeComment", "Change Node Comment")); SelectedNode->Modify(); FProperty* NodeCommentProperty = FindFProperty<FProperty>(SelectedNode->GetClass(), "NodeComment"); if (NodeCommentProperty != nullptr) { SelectedNode->PreEditChange(NodeCommentProperty); SelectedNode->NodeComment = NewString; SelectedNode->SetMakeCommentBubbleVisible(true); FPropertyChangedEvent NodeCommentPropertyChangedEvent(NodeCommentProperty); SelectedNode->PostEditChangeProperty(NodeCommentPropertyChangedEvent); } } // Only dismiss all menus if the text was committed via some user action. // ETextCommit::Default implies that focus was switched by some other means. If this is because a submenu was opened, we don't want to close all the menus as a consequence. if (CommitInfo != ETextCommit::Default) { FSlateApplication::Get().DismissAllMenus(); } } }
998 Если (!Context->Pin)
1000   Объявляет — int32 SelectionCount = GraphSchema->GetNodeSelectionCount(Context->Graph);
1002   Если (SelectionCount == 1)
1005     Объявляет — TSharedRef<SHorizontalBox> NodeCommentBox = SNew(SHorizontalBox);
1008     Объявляет — FToolMenuSection& Section = InMenu->AddSection("GraphNodeComment", LOCTEXT("NodeCommentMenuHeader", "Node Comment"));
1009     Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("NodeCommentBox", NodeCommentBox, FText::GetEmpty()))
1011     Объявляет — TWeakObjectPtr<UEdGraphNode> SelectedNodeWeakPtr = MakeWeakObjectPtr(const_cast<UEdGraphNode*>(ToRawPtr(Context->Node)));
1013     Объявляет — FText NodeCommentText;
1014     Если (UEdGraphNode* SelectedNode = SelectedNodeWeakPtr.Get())
1016       Записывает в NodeCommentText значение FText::FromString(SelectedNode->NodeComment)
1019     Объявляет — const FSlateBrush* NodeIcon = FCoreStyle::Get().GetDefaultBrush();
1022     Операция — NodeCommentBox->AddSlot() .VAlign(VAlign_Center) .FillWidth(1.0f) .MaxWidth(250.0f) .Padding(FMargin(10.0f, 0.0f)) [ SNew(SMultiLineEditableTextBox) .Text(NodeCommentText) .ToolTipText(LOCTEXT("NodeComment_ToolTip", "Comment for this node")) .OnTextCommitted_Static(&Local::OnNodeCommentTextCommitted, SelectedNodeWeakPtr) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .AutoWrapText(true) .ModiferKeyForNewLine(EModifierKey::Control) ]
1038   Иначе
1038     Если (SelectionCount > 1)
1040       Операция — struct SCommentUtility { static void CreateComment(const UEdGraphSchema* Schema, UEdGraph* Graph) { if (Schema && Graph) { TSharedPtr<FEdGraphSchemaAction> Action = Schema->GetCreateCommentAction(); if (Action.IsValid()) { Action->PerformAction(Graph, nullptr, FVector2f()); } } } }
1056       Объявляет — FToolMenuSection& Section = InMenu->AddSection("SchemaActionComment", LOCTEXT("MultiCommentHeader", "Comment Group"));
1057       Вызывает Section.AddMenuEntry( "MultiCommentDesc", LOCTEXT("MultiCommentDesc", "Create Comment from Selection"), LOCTEXT("CommentToolTip", "Create a resizable comment box around selection."), FSlateIcon(), FExecuteAction::CreateStatic(SCommentUtility::CreateComment, GraphSchema, const_cast<UEdGraph*>(ToRawPtr(Context->Graph)) ))
```

<a id="sym-1038898"></a>

## SGraphEditorImpl::AddContextMenuCommentSection::Local::GetNodeComment

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 956 · function

```
FString SGraphEditorImpl::AddContextMenuCommentSection::Local::GetNodeComment(TWeakObjectPtr<UEdGraphNode> NodeWeakPtr)
```

AST · строки 956–963

```
958 Если (UEdGraphNode* SelectedNode = NodeWeakPtr.Get())
960   Возвращает SelectedNode->NodeComment
962 Возвращает FString()
```

<a id="sym-1038899"></a>

## SGraphEditorImpl::AddContextMenuCommentSection::Local::OnNodeCommentTextCommitted

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 966 · function

```
void SGraphEditorImpl::AddContextMenuCommentSection::Local::OnNodeCommentTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo,TWeakObjectPtr<UEdGraphNode> NodeWeakPtr)
```

AST · строки 966–995

```
969 Объявляет — UEdGraphNode* SelectedNode = NodeWeakPtr.Get();
970 Объявляет — FString NewString = NewText.ToString();
971 Если (SelectedNode && !SelectedNode->NodeComment.Equals(NewString, ESearchCase::CaseSensitive))
974   Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditNodeComment", "Change Node Comment"));
975   Вызывает SelectedNode->Modify()
976   Объявляет — FProperty* NodeCommentProperty = FindFProperty<FProperty>(SelectedNode->GetClass(), "NodeComment");
977   Если (NodeCommentProperty != nullptr)
979     Вызывает SelectedNode->PreEditChange(NodeCommentProperty)
981     Записывает в SelectedNode->NodeComment значение NewString
982     Вызывает SelectedNode->SetMakeCommentBubbleVisible(true)
984     Объявляет — FPropertyChangedEvent NodeCommentPropertyChangedEvent(NodeCommentProperty);
985     Вызывает SelectedNode->PostEditChangeProperty(NodeCommentPropertyChangedEvent)
991 Если (CommitInfo != ETextCommit::Default)
993   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1038900"></a>

## SGraphEditorImpl::AddContextMenuCommentSection::SCommentUtility::CreateComment

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1042 · function

```
void SGraphEditorImpl::AddContextMenuCommentSection::SCommentUtility::CreateComment(const UEdGraphSchema * Schema,UEdGraph * Graph)
```

AST · строки 1042–1053

```
1044 Если (Schema && Graph)
1046   Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = Schema->GetCreateCommentAction();
1048   Если (Action.IsValid())
1050     Вызывает Action->PerformAction(Graph, nullptr, FVector2f())
```

<a id="sym-1038901"></a>

## SGraphEditorImpl::GetNodeParentContextMenuName

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1068 · function

```
FName SGraphEditorImpl::GetNodeParentContextMenuName(UClass * InClass)
```

AST · строки 1068–1082

```
1070 Если (InClass && InClass != UEdGraphNode::StaticClass())
1072   Если (InClass->GetDefaultObject<UEdGraphNode>()->IncludeParentNodeContextMenu())
1074     Если (UClass* SuperClass = InClass->GetSuperClass())
1076       Возвращает GetNodeContextMenuName(SuperClass)
1081 Возвращает NAME_None
```

<a id="sym-1038902"></a>

## SGraphEditorImpl::GetNodeContextMenuName

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1084 · function

```
FName SGraphEditorImpl::GetNodeContextMenuName(UClass * InClass)
```

AST · строки 1084–1087

```
1086 Возвращает FName(*(FString(TEXT("GraphEditor.GraphNodeContextMenu.")) + InClass->GetName()))
```

<a id="sym-1038903"></a>

## SGraphEditorImpl::RegisterContextMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1089 · function

```
void SGraphEditorImpl::RegisterContextMenu(const UEdGraphSchema * Schema,FToolMenuContext & MenuContext) const
```

AST · строки 1089–1249

```
1091 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1092 Объявляет — const FName SchemaMenuName = Schema->GetContextMenuName();
1093 Объявляет — UGraphNodeContextMenuContext* Context = MenuContext.FindContext<UGraphNodeContextMenuContext>();
1098 Объявляет — const FName CommonRootMenuName = "GraphEditor.GraphContextMenu.Common";
1099 Если (!ToolMenus->IsMenuRegistered(CommonRootMenuName))
1101   Вызывает ToolMenus->RegisterMenu(CommonRootMenuName)
1104 Объявляет — bool bDidRegisterGraphSchemaMenu = false;
1105 Объявляет — const FName EdGraphSchemaContextMenuName = UEdGraphSchema::GetContextMenuName(UEdGraphSchema::StaticClass());
1106 Если (!ToolMenus->IsMenuRegistered(EdGraphSchemaContextMenuName))
1108   Вызывает ToolMenus->RegisterMenu(EdGraphSchemaContextMenuName)
1109   Записывает в bDidRegisterGraphSchemaMenu значение true
1113 Цикл — for (UClass* CurrentClass = Schema->GetClass(); CurrentClass && CurrentClass->IsChildOf(UEdGraphSchema::StaticClass()); CurrentClass = CurrentClass->GetSuperClass())
1115   Объявляет — const UEdGraphSchema* CurrentSchema = CurrentClass->GetDefaultObject<UEdGraphSchema>();
1116   Объявляет — const FName CheckMenuName = CurrentSchema->GetContextMenuName();
1120   Объявляет — const FName CheckParentName = CurrentSchema->GetParentContextMenuName();
1122   Если (!ToolMenus->IsMenuRegistered(CheckMenuName))
1124     Объявляет — FName ParentNameToUse = CheckParentName;
1127     Если (ParentNameToUse == NAME_None)
1129       Записывает в ParentNameToUse значение CommonRootMenuName
1132     Вызывает ToolMenus->RegisterMenu(CheckMenuName, ParentNameToUse)
1135   Если (CheckParentName == NAME_None)
1137     Выходит из ближайшего цикла или switch — break;
1142 Объявляет — bool bDidRegisterNodeMenu = false;
1143 Если (Context->Node)
1145   Цикл — for (UClass* CurrentClass = Context->Node->GetClass(); CurrentClass && CurrentClass->IsChildOf(UEdGraphNode::StaticClass()); CurrentClass = CurrentClass->GetSuperClass())
1147     Объявляет — const FName CheckMenuName = GetNodeContextMenuName(CurrentClass);
1148     Объявляет — const FName CheckParentName = GetNodeParentContextMenuName(CurrentClass);
1150     Если (!ToolMenus->IsMenuRegistered(CheckMenuName))
1152       Объявляет — FName ParentNameToUse = CheckParentName;
1155       Если (CheckParentName == NAME_None)
1157         Записывает в ParentNameToUse значение EdGraphSchemaContextMenuName
1160       Вызывает ToolMenus->RegisterMenu(CheckMenuName, ParentNameToUse)
1161       Записывает в bDidRegisterNodeMenu значение true
1164     Если (CheckParentName == NAME_None)
1166       Выходит из ближайшего цикла или switch — break;
1172 Если (bDidRegisterGraphSchemaMenu)
1174   Объявляет — UToolMenu* Menu = ToolMenus->FindMenu(EdGraphSchemaContextMenuName);
1176   Вызывает Menu->AddDynamicSection("EdGraphSchemaPinActions", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UGraphNodeContextMenuContext* NodeContext = InMenu->FindContext<UGraphNodeContextMenuContext>(); if (NodeContext && NodeContext->Graph && NodeContext->Pin) { if (TSharedPtr<SGraphEditorImpl> GraphEditor = StaticCastSharedPtr<SGraphEditorImpl>(FindGraphEditorForGraph(NodeContext->Graph))) { GraphEditor->GetPinContextMenuActionsForSchema(InMenu); } } }))
1188   Вызывает Menu->AddDynamicSection("GetContextMenuActions", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UGraphNodeContextMenuContext* ContextObject = InMenu->FindContext<UGraphNodeContextMenuContext>()) { if (const UEdGraphSchema* GraphSchema = ContextObject->Graph->GetSchema()) { GraphSchema->GetContextMenuActions(InMenu, ContextObject); } } }))
1199   Вызывает Menu->AddDynamicSection("EdGraphSchema", FNewToolMenuDelegate::CreateStatic(&SGraphEditorImpl::AddContextMenuCommentSection))
1201   Если (Substrate::IsSubstrateEnabled())
1203     Вызывает Menu->AddDynamicSection("SubstrateRootActions", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UGraphNodeContextMenuContext * ContextObject = InMenu->FindContext<UGraphNodeContextMenuContext>()) { if (const UEdGraphSchema* GraphSchema = ContextObject->Graph->GetSchema()) { if (ContextObject->Node->IsA<UMaterialGraphNode_Root>() && !ContextObject->Pin) { const UMaterialGraphNode_Root* RootNode = Cast<UMaterialGraphNode_Root>(ContextObject->Node); TSharedRef<SButton> SubstrateConvertButton = SNew(SButton) .Text(LOCTEXT("SubstrateConvertButtonLabel", "\u26A0 Convert To Substrate \u26A0")) .ToolTipText(LOCTEXT("SubstrateConvertButtonToolTip", "Convert the root node to a Substrate graph. This material will then use Substrate more advanced features and topology processes.\nTo go back to the previous Non-Substrate material, you can use CTRL+Z or you will need to manually relink the graph.")) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked_Lambda([RootNode]() { if (RootNode && RootNode->Material) { RootNode->Material->UserRequestsConvertMaterialToSubstrateMaterial(); } return FReply::Handled(); }); FToolMenuSection& SubstrateSection = InMenu->AddSection("Substrate", LOCTEXT("SubstrateMenuHeader", "Substrate")); SubstrateSection.AddEntry(FToolMenuEntry::InitWidget("NodeCommentBox", SubstrateConvertButton, FText::GetEmpty())); } } } }))
1236 Если (bDidRegisterNodeMenu)
1238   Объявляет — UToolMenu* Menu = ToolMenus->FindMenu(GetNodeContextMenuName(Context->Node->GetClass()));
1240   Вызывает Menu->AddDynamicSection("GetNodeContextMenuActions", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UGraphNodeContextMenuContext* Context = InMenu->FindContext<UGraphNodeContextMenuContext>(); if (Context && Context->Node) { Context->Node->GetNodeContextMenuActions(InMenu, Context); } }))
```

<a id="sym-1038904"></a>

## SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0902

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1177 · function

```
SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0902(UToolMenu* InMenu)
```

Лямбда AST · строки 1177–1186

```
1176 Захват лямбды — []
1178 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenu->FindContext<UGraphNodeContextMenuContext>();
1179 Если (NodeContext && NodeContext->Graph && NodeContext->Pin)
1181   Если (TSharedPtr<SGraphEditorImpl> GraphEditor = StaticCastSharedPtr<SGraphEditorImpl>(FindGraphEditorForGraph(NodeContext->Graph)))
1183     Вызывает GraphEditor->GetPinContextMenuActionsForSchema(InMenu)
```

<a id="sym-1038905"></a>

## SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0a02

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1189 · function

```
SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0a02(UToolMenu* InMenu)
```

Лямбда AST · строки 1189–1197

```
1188 Захват лямбды — []
1190 Если (UGraphNodeContextMenuContext* ContextObject = InMenu->FindContext<UGraphNodeContextMenuContext>())
1192   Если (const UEdGraphSchema* GraphSchema = ContextObject->Graph->GetSchema())
1194     Вызывает GraphSchema->GetContextMenuActions(InMenu, ContextObject)
```

<a id="sym-1038906"></a>

## SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0b02

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1204 · function

```
SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0b02(UToolMenu* InMenu)
```

Лямбда AST · строки 1204–1231

```
1203 Захват лямбды — []
1205 Если (UGraphNodeContextMenuContext * ContextObject = InMenu->FindContext<UGraphNodeContextMenuContext>())
1207   Если (const UEdGraphSchema* GraphSchema = ContextObject->Graph->GetSchema())
1209     Если (ContextObject->Node->IsA<UMaterialGraphNode_Root>() && !ContextObject->Pin)
1211       Объявляет — const UMaterialGraphNode_Root* RootNode = Cast<UMaterialGraphNode_Root>(ContextObject->Node);
1213       Объявляет — TSharedRef<SButton> SubstrateConvertButton = SNew(SButton) .Text(LOCTEXT("SubstrateConvertButtonLabel", "\u26A0 Convert To Substrate \u26A0")) .ToolTipText(LOCTEXT("SubstrateConvertButtonToolTip", "Convert the root node to a Substrate graph. This material will then use Substrate more advanced features and topology processes.\nTo go back to the previous Non-Substrate material, you can use CTRL+Z or you will need to manually relink the graph.")) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked_Lambda([RootNode]() { if (RootNode && RootNode->Material) { RootNode->Material->UserRequestsConvertMaterialToSubstrateMaterial(); } return FReply::Handled(); });
1226       Объявляет — FToolMenuSection& SubstrateSection = InMenu->AddSection("Substrate", LOCTEXT("SubstrateMenuHeader", "Substrate"));
1227       Вызывает SubstrateSection.AddEntry(FToolMenuEntry::InitWidget("NodeCommentBox", SubstrateConvertButton, FText::GetEmpty()))
```

<a id="sym-1038907"></a>

## SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0b02::__anonf693a87c0c02

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1218 · function

```
SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0b02::__anonf693a87c0c02()
```

Лямбда AST · строки 1218–1224

```
1217 Захват лямбды — [RootNode]
1219 Если (RootNode && RootNode->Material)
1221   Вызывает RootNode->Material->UserRequestsConvertMaterialToSubstrateMaterial()
1223 Возвращает FReply::Handled()
```

<a id="sym-1038908"></a>

## SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0d02

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1241 · function

```
SGraphEditorImpl::RegisterContextMenu::__anonf693a87c0d02(UToolMenu* InMenu)
```

Лямбда AST · строки 1241–1247

```
1240 Захват лямбды — []
1242 Объявляет — UGraphNodeContextMenuContext* Context = InMenu->FindContext<UGraphNodeContextMenuContext>();
1243 Если (Context && Context->Node)
1245   Вызывает Context->Node->GetNodeContextMenuActions(InMenu, Context)
```

<a id="sym-1038909"></a>

## SGraphEditorImpl::GenerateContextMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1251 · function

```
UToolMenu * SGraphEditorImpl::GenerateContextMenu(const UEdGraphSchema * Schema,FToolMenuContext & MenuContext) const
```

AST · строки 1251–1270

```
1254 Вызывает RegisterContextMenu(Schema, MenuContext)
1256 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1257 Объявляет — UGraphNodeContextMenuContext* Context = MenuContext.FindContext<UGraphNodeContextMenuContext>();
1259 Объявляет — FName MenuName = NAME_None;
1260 Если (Context->Node)
1262   Записывает в MenuName значение GetNodeContextMenuName(Context->Node->GetClass())
1264 Иначе
1266   Записывает в MenuName значение Schema->GetContextMenuName()
1269 Возвращает ToolMenus->GenerateMenu(MenuName, MenuContext)
```

<a id="sym-1038910"></a>

## SGraphEditorImpl::GraphEd_OnGetContextMenuFor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1272 · function

```
FActionMenuContent SGraphEditorImpl::GraphEd_OnGetContextMenuFor(const FGraphContextMenuArguments & SpawnInfo)
```

AST · строки 1272–1383

```
1274 Объявляет — FActionMenuContent Result;
1276 Если (EdGraphObj != NULL)
1278   Записывает в Result значение FActionMenuContent( SNew(STextBlock) .Text( NSLOCTEXT("GraphEditor", "NoNodes", "No Nodes") ) )
1280   Объявляет — const UEdGraphSchema* Schema = EdGraphObj->GetSchema();
1281   Вызывает check(Schema)
1283   Вызывает GraphPinForMenu.SetPin(SpawnInfo.GraphPin)
1284   Записывает в GraphNodeForMenu значение SpawnInfo.GraphNode
1286   Если ((SpawnInfo.GraphPin != NULL) || (SpawnInfo.GraphNode != NULL))
1289     Объявляет — FGraphEditorModule& GraphEditorModule = FModuleManager::GetModuleChecked<FGraphEditorModule>( TEXT("GraphEditor") );
1290     Объявляет — TArray<FGraphEditorModule::FGraphEditorMenuExtender_SelectedNode> MenuExtenderDelegates = GraphEditorModule.GetAllGraphEditorContextMenuExtender();
1292     Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
1293     Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
1295       Если (MenuExtenderDelegates[i].IsBound())
1297         Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute(this->Commands.ToSharedRef(), EdGraphObj, SpawnInfo.GraphNode, SpawnInfo.GraphPin, !IsEditable.Get()))
1300     Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
1302     Если (OnCreateNodeOrPinMenu.IsBound())
1305       Объявляет — const bool bShouldCloseAfterAction = true;
1306       Объявляет — FMenuBuilder MenuBuilder( bShouldCloseAfterAction, this->Commands, MenuExtender );
1308       Записывает в Result значение OnCreateNodeOrPinMenu.Execute(EdGraphObj, SpawnInfo.GraphNode, SpawnInfo.GraphPin, &MenuBuilder, !IsEditable.Get())
1310     Иначе
1312       Объявляет — UGraphNodeContextMenuContext* ContextObject = NewObject<UGraphNodeContextMenuContext>();
1313       Вызывает ContextObject->Init(EdGraphObj, SpawnInfo.GraphNode, SpawnInfo.GraphPin, !IsEditable.Get())
1315       Объявляет — FToolMenuContext Context(this->Commands, MenuExtender, ContextObject);
1317       Объявляет — UAssetEditorToolkitMenuContext* ToolkitMenuContext = NewObject<UAssetEditorToolkitMenuContext>();
1318       Записывает в ToolkitMenuContext->Toolkit значение AssetEditorToolkit
1319       Вызывает Context.AddObject(ToolkitMenuContext)
1321       Если (TSharedPtr<FAssetEditorToolkit> SharedToolKit = AssetEditorToolkit.Pin())
1323         Вызывает SharedToolKit->InitToolMenuContext(Context)
1328       Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1329       Объявляет — UToolMenu* GeneratedMenu = GenerateContextMenu(Schema, Context);
1330       Записывает в Result значение FActionMenuContent(ToolMenus->GenerateWidget(GeneratedMenu))
1333   Иначе
1333     Если (IsEditable.Get())
1335       Если (EdGraphObj->GetSchema() != NULL )
1337         Если (OnCreateActionMenuAtLocation.IsBound())
1339           Записывает в Result значение OnCreateActionMenuAtLocation.Execute( EdGraphObj, SpawnInfo.NodeAddPosition, SpawnInfo.DragFromPins, bAutoExpandActionMenu, SGraphEditor::FActionMenuClosed::CreateSP(this, &SGraphEditorImpl::OnClosedActionMenu) )
1347         Иначе
1349           Объявляет — TSharedRef<SGraphEditorActionMenu> Menu = SNew(SGraphEditorActionMenu) .GraphObj( EdGraphObj ) .NewNodePosition(SpawnInfo.NodeAddPosition) .DraggedFromPins(SpawnInfo.DragFromPins) .AutoExpandActionMenu(bAutoExpandActionMenu) .OnClosedCallback( SGraphEditor::FActionMenuClosed::CreateSP(this, &SGraphEditorImpl::OnClosedActionMenu) );
1358           Записывает в Result значение FActionMenuContent( Menu, Menu->GetFilterTextBox() )
1361         Если (SpawnInfo.DragFromPins.Num() > 0)
1363           Вызывает GraphPanel->PreservePinPreviewUntilForced()
1367     Иначе
1369       Записывает в Result значение FActionMenuContent( SNew(STextBlock) .Text( NSLOCTEXT("GraphEditor", "CannotCreateWhileDebugging", "Cannot create new nodes in a read only graph") ) )
1372 Иначе
1374   Записывает в Result значение FActionMenuContent( SNew(STextBlock) .Text( NSLOCTEXT("GraphEditor", "GraphObjectIsNull", "Graph Object is Null") ) )
1377 Вызывает Result.OnMenuDismissed.AddLambda([this]() { bResetMenuContext = true; })
1382 Возвращает Result
```

<a id="sym-1038911"></a>

## SGraphEditorImpl::GraphEd_OnGetContextMenuFor::__anonf693a87c0e02

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1378 · function

```
SGraphEditorImpl::GraphEd_OnGetContextMenuFor::__anonf693a87c0e02()
```

Лямбда AST · строки 1378–1380

```
1377 Захват лямбды — [this]
1379 Записывает в bResetMenuContext значение true
```

<a id="sym-1038912"></a>

## SGraphEditorImpl::CanReconstructNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1385 · function

```
bool SGraphEditorImpl::CanReconstructNodes() const
```

AST · строки 1385–1388

```
1387 Возвращает IsGraphEditable() && (GraphPanel->SelectionManager.AreAnyNodesSelected())
```

<a id="sym-1038913"></a>

## SGraphEditorImpl::CanBreakNodeLinks

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1390 · function

```
bool SGraphEditorImpl::CanBreakNodeLinks() const
```

AST · строки 1390–1393

```
1392 Возвращает IsGraphEditable() && (GraphPanel->SelectionManager.AreAnyNodesSelected())
```

<a id="sym-1038914"></a>

## SGraphEditorImpl::CanSummonCreateNodeMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1395 · function

```
bool SGraphEditorImpl::CanSummonCreateNodeMenu() const
```

AST · строки 1395–1398

```
1397 Возвращает IsGraphEditable() && GraphPanel->IsHovered() && GetDefault<UGraphEditorSettings>()->bOpenCreateMenuOnBlankGraphAreas
```

<a id="sym-1038915"></a>

## SGraphEditorImpl::ReconstructNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1400 · function

```
void SGraphEditorImpl::ReconstructNodes()
```

AST · строки 1400–1421

```
1402 Объявляет — const UEdGraphSchema* Schema = this->EdGraphObj->GetSchema();
1404 Объявляет — FScopedTransaction const Transaction(LOCTEXT("ReconstructNodeTransaction", "Refresh Node(s)"));
1406 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( GraphPanel->SelectionManager.GetSelectedNodes() ); NodeIt; ++NodeIt)
1408   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
1410     Объявляет — const bool bCurDisableOrphanSaving = Node->bDisableOrphanPinSaving;
1411     Записывает в Node->bDisableOrphanPinSaving значение true
1413     Вызывает Schema->ReconstructNode(*Node)
1414     Вызывает Node->ClearCompilerMessage()
1416     Записывает в Node->bDisableOrphanPinSaving значение bCurDisableOrphanSaving
1420 Вызывает NotifyGraphChanged()
```

<a id="sym-1038916"></a>

## SGraphEditorImpl::BreakNodeLinks

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1423 · function

```
void SGraphEditorImpl::BreakNodeLinks()
```

AST · строки 1423–1435

```
1425 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_BreakNodeLinks", "Break Node Links") );
1427 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( GraphPanel->SelectionManager.GetSelectedNodes() ); NodeIt; ++NodeIt)
1429   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
1431     Объявляет — const UEdGraphSchema* Schema = Node->GetSchema();
1432     Вызывает Schema->BreakNodeLinks(*Node)
```

<a id="sym-1038917"></a>

## SGraphEditorImpl::SummonCreateNodeMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1437 · function

```
void SGraphEditorImpl::SummonCreateNodeMenu()
```

Передаёт управление GraphPanel->SummonCreateNodeMenuFromUICommand с аргументами NumNodesAddedSinceLastPointerPosition. Сам вызов записан как отдельная инструкция.

AST · строки 1437–1440

```
1439 Вызывает GraphPanel->SummonCreateNodeMenuFromUICommand(NumNodesAddedSinceLastPointerPosition)
```

<a id="sym-1038918"></a>

## SGraphEditorImpl::GetZoomText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1442 · function

```
FText SGraphEditorImpl::GetZoomText() const
```

Возвращает результат GraphPanel->GetZoomText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1442–1445

```
1444 Возвращает GraphPanel->GetZoomText()
```

<a id="sym-1038919"></a>

## SGraphEditorImpl::GetZoomTextColorAndOpacity

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1447 · function

```
FSlateColor SGraphEditorImpl::GetZoomTextColorAndOpacity() const
```

Возвращает результат GraphPanel->GetZoomTextColorAndOpacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1447–1450

```
1449 Возвращает GraphPanel->GetZoomTextColorAndOpacity()
```

<a id="sym-1038920"></a>

## SGraphEditorImpl::IsGraphEditable

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1452 · function

```
bool SGraphEditorImpl::IsGraphEditable() const
```

AST · строки 1452–1455

```
1454 Возвращает (EdGraphObj != NULL) && IsEditable.Get()
```

<a id="sym-1038921"></a>

## SGraphEditorImpl::DisplayGraphAsReadOnly

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1457 · function

```
bool SGraphEditorImpl::DisplayGraphAsReadOnly() const
```

AST · строки 1457–1460

```
1459 Возвращает (EdGraphObj != NULL) && DisplayAsReadOnly.Get()
```

<a id="sym-1038922"></a>

## SGraphEditorImpl::IsLocked

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1462 · function

```
bool SGraphEditorImpl::IsLocked() const
```

AST · строки 1462–1472

```
1464 Перебор — for( auto LockedGraph : LockedGraphs )
1466   Если ( LockedGraph.IsValid() )
1468     Возвращает true
1471 Возвращает false
```

<a id="sym-1038923"></a>

## SGraphEditorImpl::GetTitleBar

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1474 · function

```
TSharedPtr<SWidget> SGraphEditorImpl::GetTitleBar() const
```

AST · строки 1474–1477

```
1476 Возвращает TitleBar
```

<a id="sym-1038924"></a>

## SGraphEditorImpl::SetViewLocation

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1479 · function

```
void SGraphEditorImpl::SetViewLocation(const FVector2f & Location,float ZoomAmount,const FGuid & BookmarkId)
```

AST · строки 1479–1485

```
1481 Если ( GraphPanel.IsValid() && EdGraphObj && (!IsLocked() || !GraphPanel->HasDeferredObjectFocus()))
1483   Вызывает GraphPanel->RestoreViewSettings(Location, ZoomAmount, BookmarkId)
```

<a id="sym-1038925"></a>

## SGraphEditorImpl::GetViewLocation

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1487 · function

```
void SGraphEditorImpl::GetViewLocation(FVector2f & Location,float & ZoomAmount)
```

AST · строки 1487–1494

```
1489 Если ( GraphPanel.IsValid() && EdGraphObj && (!IsLocked() || !GraphPanel->HasDeferredObjectFocus()))
1491   Записывает в Location значение GraphPanel->GetViewOffset()
1492   Записывает в ZoomAmount значение GraphPanel->GetZoomAmount()
```

<a id="sym-1038926"></a>

## SGraphEditorImpl::GetViewBookmark

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1496 · function

```
void SGraphEditorImpl::GetViewBookmark(FGuid & BookmarkId)
```

AST · строки 1496–1502

```
1498 Если (GraphPanel.IsValid())
1500   Записывает в BookmarkId значение GraphPanel->GetViewBookmarkId()
```

<a id="sym-1038927"></a>

## SGraphEditorImpl::LockToGraphEditor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1504 · function

```
void SGraphEditorImpl::LockToGraphEditor(TWeakPtr<SGraphEditor> Other)
```

AST · строки 1504–1515

```
1506 Если ( !LockedGraphs.Contains(Other) )
1508   Вызывает LockedGraphs.Push(Other)
1511 Если (GraphPanel.IsValid())
1513   Вызывает FocusLockedEditorHere()
```

<a id="sym-1038928"></a>

## SGraphEditorImpl::UnlockFromGraphEditor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1517 · function

```
void SGraphEditorImpl::UnlockFromGraphEditor(TWeakPtr<SGraphEditor> Other)
```

AST · строки 1517–1525

```
1519 Вызывает check(Other.IsValid())
1520 Объявляет — int idx = LockedGraphs.Find(Other);
1521 Если (idx != INDEX_NONE)
1523   Вызывает LockedGraphs.RemoveAtSwap(idx)
```

<a id="sym-1038929"></a>

## SGraphEditorImpl::AddNotification

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1527 · function

```
void SGraphEditorImpl::AddNotification(FNotificationInfo & Info,bool bSuccess)
```

AST · строки 1527–1538

```
1530 Записывает в Info.bUseLargeFont значение true
1532 Объявляет — TSharedPtr<SNotificationItem> Notification = NotificationListPtr->AddNotification(Info);
1533 Если ( Notification.IsValid() )
1535   Вызывает Notification->SetVisibility(EVisibility::HitTestInvisible)
1536   Вызывает Notification->SetCompletionState( bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail )
```

<a id="sym-1038930"></a>

## SGraphEditorImpl::AddNotification

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1540 · function

```
TSharedPtr<SNotificationItem> SGraphEditorImpl::AddNotification(FNotificationInfo & Info)
```

AST · строки 1540–1552

```
1543 Записывает в Info.bUseLargeFont значение true
1545 Объявляет — TSharedPtr<SNotificationItem> Notification = NotificationListPtr->AddNotification(Info);
1546 Если (Notification.IsValid())
1548   Вызывает Notification->SetVisibility(EVisibility::HitTestInvisible)
1549   Возвращает Notification
1551 Возвращает nullptr
```

<a id="sym-1038931"></a>

## SGraphEditorImpl::HandleFocusEditorDeferred

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1554 · function

```
EActiveTimerReturnType SGraphEditorImpl::HandleFocusEditorDeferred(double InCurrentTime,float InDeltaTime)
```

AST · строки 1554–1599

```
1558 Если (GraphPanel->HasDeferredZoomDestination())
1560   Возвращает EActiveTimerReturnType::Continue
1563 Цикл — for( int i = 0; i < LockedGraphs.Num(); ++i )
1565   Объявляет — TSharedPtr<SGraphEditor> LockedGraph = LockedGraphs[i].Pin();
1566   Если (LockedGraph != TSharedPtr<SGraphEditor>())
1569     Если (LockedGraph->GetGraphPanel()->HasDeferredZoomDestination())
1571       Возвращает EActiveTimerReturnType::Continue
1574     Объявляет — FVector2f TopLeft, BottomRight;
1578     Если (LockedGraph->GetGraphPanel()->GetZoomTargetRect(TopLeft, BottomRight))
1580       Переходит к следующей итерации — continue;
1584     Если (GraphPanel->GetZoomTargetRect(TopLeft, BottomRight))
1586       Вызывает LockedGraph->GetGraphPanel()->JumpToRect(TopLeft, BottomRight)
1588     Иначе
1590       Вызывает LockedGraph->SetViewLocation(GraphPanel->GetViewOffset(), GraphPanel->GetZoomAmount())
1593   Иначе
1595     Вызывает LockedGraphs.RemoveAtSwap(i--)
1598 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1038932"></a>

## SGraphEditorImpl::FocusLockedEditorHere

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1601 · function

```
void SGraphEditorImpl::FocusLockedEditorHere()
```

AST · строки 1601–1611

```
1603 Если (!FocusEditorTimer.IsValid())
1605   Записывает в FocusEditorTimer значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SGraphEditorImpl::HandleFocusEditorDeferred) )
```

<a id="sym-1038933"></a>

## SGraphEditorImpl::SetPinVisibility

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1613 · function

```
void SGraphEditorImpl::SetPinVisibility(SGraphEditor::EPinVisibility InVisibility)
```

AST · строки 1613–1624

```
1615 Если ( GraphPanel.IsValid())
1617   Объявляет — SGraphEditor::EPinVisibility CachedVisibility = GraphPanel->GetPinVisibility();
1618   Вызывает GraphPanel->SetPinVisibility(InVisibility)
1619   Если (CachedVisibility != InVisibility)
1621     Вызывает NotifyGraphChanged()
```

<a id="sym-1038934"></a>

## SGraphEditorImpl::RegisterActiveTimer

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1626 · function

```
TSharedRef<FActiveTimerHandle> SGraphEditorImpl::RegisterActiveTimer(float TickPeriod,FWidgetActiveTimerDelegate TickFunction)
```

Возвращает результат SWidget::RegisterActiveTimer с аргументами TickPeriod, TickFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1626–1629

```
1628 Возвращает SWidget::RegisterActiveTimer(TickPeriod, TickFunction)
```

<a id="sym-1038935"></a>

## SGraphEditorImpl::ReadOnlyVisibility

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1631 · function

```
EVisibility SGraphEditorImpl::ReadOnlyVisibility() const
```

AST · строки 1631–1638

```
1633 Если (ShowGraphStateOverlay.Get() && PIENotification() == EVisibility::Hidden && !IsEditable.Get())
1635   Возвращает EVisibility::Visible
1637 Возвращает EVisibility::Hidden
```

<a id="sym-1038936"></a>

## SGraphEditorImpl::GetInstructionText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1640 · function

```
FText SGraphEditorImpl::GetInstructionText() const
```

AST · строки 1640–1647

```
1642 Если (Appearance.IsBound())
1644   Возвращает Appearance.Get().InstructionText
1646 Возвращает FText::GetEmpty()
```

<a id="sym-1038937"></a>

## SGraphEditorImpl::InstructionTextVisibility

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1649 · function

```
EVisibility SGraphEditorImpl::InstructionTextVisibility() const
```

AST · строки 1649–1656

```
1651 Если (!GetInstructionText().IsEmpty() && (GetInstructionTextFade() > 0.0f))
1653   Возвращает EVisibility::HitTestInvisible
1655 Возвращает EVisibility::Hidden
```

<a id="sym-1038938"></a>

## SGraphEditorImpl::GetInstructionTextFade

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1658 · function

```
float SGraphEditorImpl::GetInstructionTextFade() const
```

AST · строки 1658–1666

```
1660 Объявляет — float InstructionOpacity = 1.0f;
1661 Если (Appearance.IsBound())
1663   Записывает в InstructionOpacity значение Appearance.Get().InstructionFade.Get()
1665 Возвращает InstructionOpacity
```

<a id="sym-1038939"></a>

## SGraphEditorImpl::InstructionTextTint

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1668 · function

```
FLinearColor SGraphEditorImpl::InstructionTextTint() const
```

AST · строки 1668–1671

```
1670 Возвращает FLinearColor(1.f, 1.f, 1.f, GetInstructionTextFade())
```

<a id="sym-1038940"></a>

## SGraphEditorImpl::InstructionBorderColor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1673 · function

```
FSlateColor SGraphEditorImpl::InstructionBorderColor() const
```

AST · строки 1673–1678

```
1675 Объявляет — FLinearColor BorderColor(0.1f, 0.1f, 0.1f, 0.7f);
1676 Обновляет BorderColor.A операцией *= с GetInstructionTextFade()
1677 Возвращает BorderColor
```

<a id="sym-1038941"></a>

## SGraphEditorImpl::CaptureKeyboard

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1680 · function

```
void SGraphEditorImpl::CaptureKeyboard()
```

AST · строки 1680–1683

```
1682 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphPanel)
```

<a id="sym-1038942"></a>

## SGraphEditorImpl::SetNodeFactory

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1685 · function

```
void SGraphEditorImpl::SetNodeFactory(const TSharedRef<class FGraphNodeFactory> & NewNodeFactory)
```

Передаёт управление GraphPanel->SetNodeFactory с аргументами NewNodeFactory. Сам вызов записан как отдельная инструкция.

AST · строки 1685–1688

```
1687 Вызывает GraphPanel->SetNodeFactory(NewNodeFactory)
```

<a id="sym-1038943"></a>

## SGraphEditorImpl::OnAlignTop

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1691 · function

```
void SGraphEditorImpl::OnAlignTop()
```

AST · строки 1691–1697

```
1693 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().AlignNodesTop->GetLabel());
1695 Объявляет — FAlignmentHelper Helper(SharedThis(this), Orient_Vertical, EAlignType::Minimum);
1696 Вызывает Helper.Align()
```

<a id="sym-1038944"></a>

## SGraphEditorImpl::OnAlignMiddle

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1699 · function

```
void SGraphEditorImpl::OnAlignMiddle()
```

AST · строки 1699–1705

```
1701 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().AlignNodesMiddle->GetLabel());
1703 Объявляет — FAlignmentHelper Helper(SharedThis(this), Orient_Vertical, EAlignType::Middle);
1704 Вызывает Helper.Align()
```

<a id="sym-1038945"></a>

## SGraphEditorImpl::OnAlignBottom

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1707 · function

```
void SGraphEditorImpl::OnAlignBottom()
```

AST · строки 1707–1713

```
1709 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().AlignNodesBottom->GetLabel());
1711 Объявляет — FAlignmentHelper Helper(SharedThis(this), Orient_Vertical, EAlignType::Maximum);
1712 Вызывает Helper.Align()
```

<a id="sym-1038946"></a>

## SGraphEditorImpl::OnAlignLeft

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1715 · function

```
void SGraphEditorImpl::OnAlignLeft()
```

AST · строки 1715–1721

```
1717 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().AlignNodesLeft->GetLabel());
1719 Объявляет — FAlignmentHelper Helper(SharedThis(this), Orient_Horizontal, EAlignType::Minimum);
1720 Вызывает Helper.Align()
```

<a id="sym-1038947"></a>

## SGraphEditorImpl::OnAlignCenter

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1723 · function

```
void SGraphEditorImpl::OnAlignCenter()
```

AST · строки 1723–1729

```
1725 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().AlignNodesCenter->GetLabel());
1727 Объявляет — FAlignmentHelper Helper(SharedThis(this), Orient_Horizontal, EAlignType::Middle);
1728 Вызывает Helper.Align()
```

<a id="sym-1038948"></a>

## SGraphEditorImpl::OnAlignRight

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1731 · function

```
void SGraphEditorImpl::OnAlignRight()
```

AST · строки 1731–1737

```
1733 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().AlignNodesRight->GetLabel());
1735 Объявляет — FAlignmentHelper Helper(SharedThis(this), Orient_Horizontal, EAlignType::Maximum);
1736 Вызывает Helper.Align()
```

<a id="sym-1038949"></a>

## SGraphEditorImpl::OnStraightenConnections

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1739 · function

```
void SGraphEditorImpl::OnStraightenConnections()
```

Передаёт управление StraightenConnections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1739–1742

```
1741 Вызывает StraightenConnections()
```

<a id="sym-1038950"></a>

## DistributeNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1745 · function

```
void DistributeNodes(TArray<FAlignmentData> & InData,bool bIsHorizontal)
```

AST · строки 1745–1810

```
1748 Вызывает InData.Sort([](const FAlignmentData& A, const FAlignmentData& B) { return A.TargetProperty + FMath::RoundToInt(A.TargetOffset / 2) < B.TargetProperty + FMath::RoundToInt(B.TargetOffset / 2); })
1753 Объявляет — float TotalWidthOfNodes = 0.f;
1754 Цикл — for (int32 Index = 1; Index < InData.Num() - 1; ++Index)
1756   Обновляет TotalWidthOfNodes операцией += с InData[Index].TargetOffset
1759 Объявляет — const float SpaceToDistributeIn = static_cast<float>(InData.Last().TargetProperty) - InData[0].GetTarget();
1760 Объявляет — const float PaddingAmount = ((SpaceToDistributeIn - TotalWidthOfNodes) / static_cast<float>(InData.Num() - 1));
1762 Объявляет — float TargetPosition = InData[0].GetTarget() + PaddingAmount;
1765 Если (InData.Num() > 1)
1767   Объявляет — UEdGraph* Graph = InData[0].Node->GetGraph();
1768   Если (Graph)
1770     Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
1773     Если (Schema)
1775       Цикл — for (int32 Index = 1; Index < InData.Num() - 1; ++Index)
1777         Объявляет — FAlignmentData& Entry = InData[Index];
1779         Объявляет — FVector2f Target2DPosition = Entry.Node->GetPosition();
1781         Если (bIsHorizontal)
1783           Записывает в Target2DPosition.X значение TargetPosition
1785         Иначе
1787           Записывает в Target2DPosition.Y значение TargetPosition
1790         Вызывает Schema->SetNodePosition(Entry.Node, Target2DPosition)
1792         Записывает в TargetPosition значение Entry.GetTarget() + PaddingAmount
1795       Завершает вызов без значения
1800   Цикл — for (int32 Index = 1; Index < InData.Num() - 1; ++Index)
1802     Объявляет — FAlignmentData& Entry = InData[Index];
1804     Вызывает Entry.Node->Modify()
1805     Записывает в Entry.TargetProperty значение UE::LWC::FloatToIntCastChecked<int32>(TargetPosition)
1807     Записывает в TargetPosition значение Entry.GetTarget() + PaddingAmount
```

<a id="sym-1038951"></a>

## DistributeNodes::__anonf693a87c0f02

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1748 · function

```
DistributeNodes::__anonf693a87c0f02(const FAlignmentData& A, const FAlignmentData& B)
```

Лямбда AST · строки 1748–1750

```
1748 Захват лямбды — []
1749 Возвращает A.TargetProperty + FMath::RoundToInt(A.TargetOffset / 2) < B.TargetProperty + FMath::RoundToInt(B.TargetOffset / 2)
```

<a id="sym-1038952"></a>

## SGraphEditorImpl::OnDistributeNodesH

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1812 · function

```
void SGraphEditorImpl::OnDistributeNodesH()
```

AST · строки 1812–1828

```
1814 Объявляет — TArray<FAlignmentData> AlignData;
1815 Перебор — for (UObject* It : GetSelectedNodes())
1817   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(It))
1819     Вызывает AlignData.Add(FAlignmentData(Node, Node->NodePosX, GetNodeSize(*this, Node).X))
1823 Если (AlignData.Num() > 2)
1825   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().DistributeNodesHorizontally->GetLabel());
1826   Вызывает DistributeNodes(AlignData, true)
```

<a id="sym-1038953"></a>

## SGraphEditorImpl::OnDistributeNodesV

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1830 · function

```
void SGraphEditorImpl::OnDistributeNodesV()
```

AST · строки 1830–1846

```
1832 Объявляет — TArray<FAlignmentData> AlignData;
1833 Перебор — for (UObject* It : GetSelectedNodes())
1835   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(It))
1837     Вызывает AlignData.Add(FAlignmentData(Node, Node->NodePosY, GetNodeSize(*this, Node).Y))
1841 Если (AlignData.Num() > 2)
1843   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().DistributeNodesVertically->GetLabel());
1844   Вызывает DistributeNodes(AlignData, false)
```

<a id="sym-1038954"></a>

## StackNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1849 · function

```
void StackNodes(TArray<FAlignmentData> & InData,bool bIsHorizontal)
```

AST · строки 1849–1917

```
1852 Вызывает InData.Sort([](const FAlignmentData& A, const FAlignmentData& B) { return A.TargetProperty < B.TargetProperty; })
1856 Объявляет — float TargetPosition = static_cast<float>(InData[0].TargetProperty);
1857 Объявляет — float StackAxisPosition = 0.0f;
1858 Объявляет — float PaddingAmount = static_cast<float>(SNodePanel::GetSnapGridSize());
1860 Если (bIsHorizontal)
1862   Записывает в StackAxisPosition значение InData[0].Node->GetNodePosY()
1863   Обновляет PaddingAmount операцией *= с 2.0f
1865 Иначе
1867   Записывает в StackAxisPosition значение InData[0].Node->GetNodePosX()
1871 Если (InData.Num() > 1)
1873   Объявляет — UEdGraph* Graph = InData[0].Node->GetGraph();
1874   Если (Graph)
1876     Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
1878     Если (Schema)
1880       Цикл — for (int32 Index = 0; Index < InData.Num(); ++Index)
1882         Объявляет — FAlignmentData& Entry = InData[Index];
1884         Объявляет — FVector2f AdjustedTargetPosition = Entry.Node->GetPosition();
1886         Если (bIsHorizontal)
1888           Записывает в AdjustedTargetPosition.X значение TargetPosition
1889           Записывает в AdjustedTargetPosition.Y значение StackAxisPosition
1891         Иначе
1893           Записывает в AdjustedTargetPosition.X значение StackAxisPosition
1894           Записывает в AdjustedTargetPosition.Y значение TargetPosition
1897         Вызывает Schema->SetNodePosition(Entry.Node, AdjustedTargetPosition)
1899         Записывает в TargetPosition значение Entry.GetTarget() + PaddingAmount
1902       Завершает вызов без значения
1907   Цикл — for (int32 Index = 0; Index < InData.Num() - 1; ++Index)
1909     Объявляет — FAlignmentData& Entry = InData[Index];
1911     Вызывает Entry.Node->Modify()
1912     Записывает в Entry.TargetProperty значение UE::LWC::FloatToIntCastChecked<int32>(TargetPosition)
1914     Записывает в TargetPosition значение Entry.GetTarget() + PaddingAmount
```

<a id="sym-1038955"></a>

## StackNodes::__anonf693a87c1002

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1852 · function

```
StackNodes::__anonf693a87c1002(const FAlignmentData& A, const FAlignmentData& B)
```

Лямбда AST · строки 1852–1854

```
1852 Захват лямбды — []
1853 Возвращает A.TargetProperty < B.TargetProperty
```

<a id="sym-1038956"></a>

## SGraphEditorImpl::OnStackNodesH

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1919 · function

```
void SGraphEditorImpl::OnStackNodesH()
```

AST · строки 1919–1935

```
1921 Объявляет — TArray<FAlignmentData> AlignData;
1922 Перебор — for (UObject* It : GetSelectedNodes())
1924   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(It))
1926     Вызывает AlignData.Add(FAlignmentData(Node, Node->NodePosX, GetNodeSize(*this, Node).X))
1930 Если (AlignData.Num() > 1)
1932   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().StackNodesHorizontally->GetLabel());
1933   Вызывает StackNodes(AlignData, true)
```

<a id="sym-1038957"></a>

## SGraphEditorImpl::OnStackNodesV

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1937 · function

```
void SGraphEditorImpl::OnStackNodesV()
```

AST · строки 1937–1953

```
1939 Объявляет — TArray<FAlignmentData> AlignData;
1940 Перебор — for (UObject* It : GetSelectedNodes())
1942   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(It))
1944     Вызывает AlignData.Add(FAlignmentData(Node, Node->NodePosY, GetNodeSize(*this, Node).Y))
1948 Если (AlignData.Num() > 1)
1950   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().StackNodesVertically->GetLabel());
1951   Вызывает StackNodes(AlignData, false)
```

<a id="sym-1038958"></a>

## SGraphEditorImpl::GetNumberOfSelectedNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1955 · function

```
int32 SGraphEditorImpl::GetNumberOfSelectedNodes() const
```

AST · строки 1955–1958

```
1957 Возвращает GetSelectedNodes().Num()
```

<a id="sym-1038959"></a>

## SGraphEditorImpl::GetSingleSelectedNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1960 · function

```
UEdGraphNode * SGraphEditorImpl::GetSingleSelectedNode() const
```

AST · строки 1960–1964

```
1962 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1963 Возвращает (SelectedNodes.Num() == 1) ? Cast<UEdGraphNode>(*SelectedNodes.CreateConstIterator()) : nullptr
```

<a id="sym-1038960"></a>

## SGraphEditorImpl::GetGraphPanel

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1966 · function

```
SGraphPanel * SGraphEditorImpl::GetGraphPanel() const
```

Возвращает результат GraphPanel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1966–1969

```
1968 Возвращает GraphPanel.Get()
```

<a id="sym-1038961"></a>

## SGraphEditorImpl::SetOnTick

Source/Editor/GraphEditor/Private/SGraphEditorImpl.cpp, строка 1971 · function

```
void SGraphEditorImpl::SetOnTick(FOnGraphEditorTickDelegate InOnTickDelegate)
```

Выполняет присваивание OnTickDelegate из InOnTickDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1971–1974

```
1973 Записывает в OnTickDelegate значение InOnTickDelegate
```

<a id="sym-1038962"></a>

## FAlignmentData::FAlignmentData

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 57 · function

```
FAlignmentData::FAlignmentData(UEdGraphNode * InNode,int32 & InTargetProperty,float InTargetOffset)
```

AST · строки 57–59

```
58 Инициализирует — : Node(InNode), TargetProperty(InTargetProperty), TargetOffset(InTargetOffset)
59 Пустое тело функции.
```

<a id="sym-1038963"></a>

## FAlignmentData::GetTarget

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 69 · function

```
float FAlignmentData::GetTarget() const
```

AST · строки 69–72

```
71 Возвращает float(TargetProperty) + TargetOffset
```

<a id="sym-1038964"></a>

## FAlignmentHelper::FAlignmentHelper

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 84 · function

```
FAlignmentHelper::FAlignmentHelper(TSharedRef<SGraphEditor> InGraphEditor,EOrientation InOrientation,EAlignType InAlignType)
```

AST · строки 84–106

```
85 Инициализирует — : GraphEditor(MoveTemp(InGraphEditor))
88 Записывает в CardinalNode значение GraphEditor->GetGraphNodeForMenu()
90 Записывает в Orientation значение InOrientation
91 Записывает в AlignType значение InAlignType
94 Перебор — for (UObject* It : GraphEditor->GetSelectedNodes())
96   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(It))
98     Вызывает AlignmentData.Add(GetAlignmentDataForNode(Node))
103 Вызывает AlignmentData.Sort([](const FAlignmentData& A, const FAlignmentData& B) { return A.GetTarget() < B.GetTarget(); })
```

<a id="sym-1038965"></a>

## FAlignmentHelper::FAlignmentHelper::__anonba6882a10102

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 103 · function

```
FAlignmentHelper::FAlignmentHelper::__anonba6882a10102(const FAlignmentData& A, const FAlignmentData& B)
```

Лямбда AST · строки 103–105

```
103 Захват лямбды — []
104 Возвращает A.GetTarget() < B.GetTarget()
```

<a id="sym-1038966"></a>

## FAlignmentHelper::Align

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 109 · function

```
void FAlignmentHelper::Align()
```

AST · строки 109–142

```
111 Если (AlignmentData.Num() > 1)
113   Объявляет — UEdGraph* Graph = AlignmentData[0].Node->GetGraph();
115   Если (Graph)
117     Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
119     Если (Schema)
121       Объявляет — float Target = DetermineAlignmentTarget();
123       Перебор — for (FAlignmentData& Entry : AlignmentData)
125         Объявляет — float TargetProperty = Target - Entry.TargetOffset;
126         Объявляет — FVector2f TargetPosition = Entry.Node->GetPosition();
128         Если (Orientation == EOrientation::Orient_Horizontal)
130           Записывает в TargetPosition.X значение TargetProperty
132         Иначе
134           Записывает в TargetPosition.Y значение TargetProperty
137         Вызывает Schema->SetNodePosition(Entry.Node, TargetPosition)
```

<a id="sym-1038967"></a>

## FAlignmentHelper::GetAlignmentDataForNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 147 · prototype

```
FAlignmentData FAlignmentHelper::GetAlignmentDataForNode(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038845)

Комментарий исходника

```
Collect alignment data for a given node, based on our settings
```

<a id="sym-1038968"></a>

## FAlignmentHelper::DetermineAlignmentTarget

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 150 · function

```
float FAlignmentHelper::DetermineAlignmentTarget()
```

AST · строки 150–185

```
152 Если (CardinalNode)
154   Возвращает GetAlignmentDataForNode(CardinalNode).GetTarget()
157 Если (AlignType == EAlignType::Minimum)
159   Объявляет — float Target = TNumericLimits<float>::Max();
160   Перебор — for (const FAlignmentData& Entry : AlignmentData)
162     Записывает в Target значение FMath::Min(Target, Entry.GetTarget())
164   Возвращает Target
166 Иначе
166   Если (AlignType == EAlignType::Maximum)
168     Объявляет — float Target = TNumericLimits<float>::Lowest();
169     Перебор — for (const FAlignmentData& Entry : AlignmentData)
171       Записывает в Target значение FMath::Max(Target, Entry.GetTarget())
173     Возвращает Target
175   Иначе
178     Объявляет — float SumTotal = 0.f;
179     Перебор — for (const FAlignmentData& Entry : AlignmentData)
181       Обновляет SumTotal операцией += с Entry.GetTarget()
183     Возвращает SumTotal / static_cast<float>(AlignmentData.Num())
```

<a id="sym-1038969"></a>

## SGraphEditorImpl::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 207 · function

```
SGraphEditorImpl::SLATE_BEGIN_ARGS(SGraphEditorImpl)
```

AST · строки 207–213

```
208 Инициализирует — : _AdditionalCommands( TSharedPtr<FUICommandList>() ) , _IsEditable(true) , _DisplayAsReadOnly(false) , _AllowConnectionSlicing(true) , _GraphSupportsInvalidation(false)
213 Пустое тело функции.
```

<a id="sym-1038970"></a>

## SGraphEditorImpl::SLATE_ARGUMENT

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 216 · prototype

```
SGraphEditorImpl::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,AdditionalCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1038971"></a>

## SGraphEditorImpl::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 231 · prototype

```
SGraphEditorImpl::SLATE_ATTRIBUTE(bool,ShowGraphStateOverlay)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Show overlay elements for the graph state such as the PIE and read-only borders and text
```

<a id="sym-1038972"></a>

## SGraphEditorImpl::PIENotification

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 274 · prototype

```
EVisibility SGraphEditorImpl::PIENotification() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038893)

Комментарий исходника

```
Function to check whether PIE is active to display "Simulating" text in graph panel
```

<a id="sym-1038973"></a>

## SGraphEditorImpl::ReadOnlyVisibility

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 277 · prototype

```
EVisibility SGraphEditorImpl::ReadOnlyVisibility() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038935)

Комментарий исходника

```
Function to check whether we should show read-only text in the panel
```

<a id="sym-1038974"></a>

## SGraphEditorImpl::GetInstructionText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 280 · prototype

```
FText SGraphEditorImpl::GetInstructionText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038936)

Комментарий исходника

```
Returns dynamic text, meant to passively instruct the user on what to do in the graph
```

<a id="sym-1038975"></a>

## SGraphEditorImpl::InstructionTextVisibility

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 282 · prototype

```
EVisibility SGraphEditorImpl::InstructionTextVisibility() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038937)

Комментарий исходника

```
Function to check whether we should show instruction text to the user
```

<a id="sym-1038976"></a>

## SGraphEditorImpl::GetInstructionTextFade

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 284 · prototype

```
float SGraphEditorImpl::GetInstructionTextFade() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038938)

Комментарий исходника

```
Returns a 0.0 to 1.0 value, denoting the instruction text's fade percent
```

<a id="sym-1038977"></a>

## SGraphEditorImpl::InstructionTextTint

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 286 · prototype

```
FLinearColor SGraphEditorImpl::InstructionTextTint() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038939)

Комментарий исходника

```
A dynamic tint for the instruction text (allows us to nicely fade it in/out)
```

<a id="sym-1038978"></a>

## SGraphEditorImpl::InstructionBorderColor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 288 · prototype

```
FSlateColor SGraphEditorImpl::InstructionBorderColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038940)

Комментарий исходника

```
Determines the color of the box containing the instruction text
```

<a id="sym-1038979"></a>

## SGraphEditorImpl::~SGraphEditorImpl

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 308 · prototype

```
SGraphEditorImpl::~SGraphEditorImpl()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038894)

<a id="sym-1038980"></a>

## SGraphEditorImpl::OnClosedActionMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 310 · prototype

```
void SGraphEditorImpl::OnClosedActionMenu()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038896)

<a id="sym-1038981"></a>

## SGraphEditorImpl::GraphEd_OnGetContextMenuFor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 312 · prototype

```
FActionMenuContent SGraphEditorImpl::GraphEd_OnGetContextMenuFor(const FGraphContextMenuArguments & SpawnInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038910)

<a id="sym-1038982"></a>

## SGraphEditorImpl::Tick

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 317 · prototype

```
void SGraphEditorImpl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038895)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1038983"></a>

## SGraphEditorImpl::FocusLockedEditorHere

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 319 · prototype

```
void SGraphEditorImpl::FocusLockedEditorHere()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038932)

<a id="sym-1038984"></a>

## SGraphEditorImpl::OnFocusReceived

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 321 · prototype

```
FReply SGraphEditorImpl::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038851)

<a id="sym-1038985"></a>

## SGraphEditorImpl::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 322 · prototype

```
FReply SGraphEditorImpl::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038852)

<a id="sym-1038986"></a>

## SGraphEditorImpl::OnMouseMove

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 323 · prototype

```
FReply SGraphEditorImpl::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038853)

<a id="sym-1038987"></a>

## SGraphEditorImpl::OnKeyDown

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 324 · prototype

```
FReply SGraphEditorImpl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038854)

<a id="sym-1038988"></a>

## SGraphEditorImpl::SupportsKeyboardFocus

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 325 · prototype

```
bool SGraphEditorImpl::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038850)

<a id="sym-1038989"></a>

## SGraphEditorImpl::GetSelectedNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 329 · prototype

```
const TSet<class UObject * > & SGraphEditorImpl::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038876)

Комментарий исходника

```
SGraphEditor interface
```

<a id="sym-1038990"></a>

## SGraphEditorImpl::ClearSelectionSet

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 330 · prototype

```
void SGraphEditorImpl::ClearSelectionSet()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038877)

<a id="sym-1038991"></a>

## SGraphEditorImpl::SetNodeSelection

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 331 · prototype

```
void SGraphEditorImpl::SetNodeSelection(UEdGraphNode * Node,bool bSelect)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038878)

<a id="sym-1038992"></a>

## SGraphEditorImpl::SelectAllNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 332 · prototype

```
void SGraphEditorImpl::SelectAllNodes()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038879)

<a id="sym-1038993"></a>

## SGraphEditorImpl::GetPasteLocation2f

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 334 · prototype

```
UE::Slate::FDeprecateVector2DResult SGraphEditorImpl::GetPasteLocation2f() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038846)

<a id="sym-1038994"></a>

## SGraphEditorImpl::IsNodeTitleVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 335 · prototype

```
bool SGraphEditorImpl::IsNodeTitleVisible(const UEdGraphNode * Node,bool bRequestRename)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038847)

<a id="sym-1038995"></a>

## SGraphEditorImpl::JumpToNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 336 · prototype

```
void SGraphEditorImpl::JumpToNode(const UEdGraphNode * JumpToMe,bool bRequestRename=false,bool bSelectNode=true)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038848)

<a id="sym-1038996"></a>

## SGraphEditorImpl::JumpToPin

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 337 · prototype

```
void SGraphEditorImpl::JumpToPin(const UEdGraphPin * JumpToMe)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038849)

<a id="sym-1038997"></a>

## SGraphEditorImpl::GetGraphPinForMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 338 · prototype

```
UEdGraphPin * SGraphEditorImpl::GetGraphPinForMenu()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038880)

<a id="sym-1038998"></a>

## SGraphEditorImpl::GetGraphNodeForMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 339 · prototype

```
UEdGraphNode * SGraphEditorImpl::GetGraphNodeForMenu()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038881)

<a id="sym-1038999"></a>

## SGraphEditorImpl::ZoomToFit

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 340 · prototype

```
void SGraphEditorImpl::ZoomToFit(bool bOnlySelection)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038882)

<a id="sym-1039000"></a>

## SGraphEditorImpl::GetBoundsForSelectedNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 341 · prototype

```
bool SGraphEditorImpl::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038883)

