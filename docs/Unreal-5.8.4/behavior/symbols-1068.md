# Записи 1067001–1068000

[По модулям](README.md) · [Предыдущий том](symbols-1067.md) · [Следующий том](symbols-1069.md)

<a id="sym-1067001"></a>

## FPIEAndroidDeviceProperties::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 82 · prototype

```
FPIEAndroidDeviceProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1067002"></a>

## FPIEIOSDeviceProperties::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 120 · prototype

```
FPIEIOSDeviceProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1067003"></a>

## FPIESwitchDeviceProperties::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 136 · prototype

```
FPIESwitchDeviceProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1067004"></a>

## FPIEPreviewDeviceBezelViewportRect::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 147 · prototype

```
FPIEPreviewDeviceBezelViewportRect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1067005"></a>

## FPIEBezelProperties::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 162 · prototype

```
FPIEBezelProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1067006"></a>

## FPIEPreviewDeviceSpecifications::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 176 · prototype

```
FPIEPreviewDeviceSpecifications::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1067007"></a>

## IMPLEMENT_MODULE

Source/Editor/PListEditor/Private/PListEditor.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FPListEditor,PListEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1067008"></a>

## CreatePListEditorTab

Source/Editor/PListEditor/Private/PListEditor.cpp, строка 23 · function

```
TSharedRef<SDockTab> CreatePListEditorTab(const FSpawnTabArgs & Args)
```

AST · строки 23–35

```
25 Объявляет — TSharedPtr<SPListEditorPanel> EditorPanel;
27 Возвращает SNew(SDockTab) .TabRole( ETabRole::NomadTab ) .Label( NSLOCTEXT("PListEditorApp", "TabTitle", "PList Editor") ) .OnCanCloseTab(EditorPanel.ToSharedRef(), &SPListEditorPanel::OnTabClose) .Content() [ SAssignNew(EditorPanel, SPListEditorPanel) ]
```

<a id="sym-1067009"></a>

## FPListEditor::StartupModule

Source/Editor/PListEditor/Private/PListEditor.cpp, строка 37 · function

```
void FPListEditor::StartupModule()
```

AST · строки 37–46

```
40 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( PListEditorApp, FOnSpawnTab::CreateStatic( &CreatePListEditorTab ) ) .SetDisplayName( NSLOCTEXT("PListEditorApp", "TabTitle", "PList Editor") ) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
45 Вызывает FPListEditorCommands::Register()
```

<a id="sym-1067010"></a>

## FPListEditor::ShutdownModule

Source/Editor/PListEditor/Private/PListEditor.cpp, строка 48 · function

```
void FPListEditor::ShutdownModule()
```

AST · строки 48–54

```
50 Если (FSlateApplication::IsInitialized())
52   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner( PListEditorApp )
```

<a id="sym-1067011"></a>

## GenerateInvalidRow

Source/Editor/PListEditor/Private/PListNode.cpp, строка 20 · function

```
TSharedRef<ITableRow> GenerateInvalidRow(const TSharedRef<STableViewBase> & OwnerTable,const FText & ErrorMessage)
```

AST · строки 20–36

```
22 Возвращает SNew(STableRow<TSharedPtr<ITableRow> >, OwnerTable) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 1) [ SNew(STextBlock) .Text(ErrorMessage) ] ]
```

<a id="sym-1067012"></a>

## GenerateInvalidRow

Source/Editor/PListEditor/Private/PListNode.cpp, строка 39 · function

```
TSharedRef<SWidget> GenerateInvalidRow(const FText & ErrorMessage)
```

AST · строки 39–51

```
41 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 1) [ SNew(STextBlock) .Text(ErrorMessage) ]
```

<a id="sym-1067013"></a>

## GenerateTabString

Source/Editor/PListEditor/Private/PListNode.cpp, строка 54 · function

```
FString GenerateTabString(int32 NumTabs)
```

AST · строки 54–64

```
56 Вызывает check(NumTabs >= 0)
58 Объявляет — FString ToRet;
59 Цикл — for(int32 i = 0; i < NumTabs; ++i)
61   Обновляет ToRet операцией += с TEXT("\t")
63 Возвращает ToRet
```

<a id="sym-1067014"></a>

## IPListNode::SetKey

Source/Editor/PListEditor/Private/PListNode.cpp, строка 67 · function

```
void IPListNode::SetKey(FString NewKey)
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1067015"></a>

## IPListNode::SetValue

Source/Editor/PListEditor/Private/PListNode.cpp, строка 72 · function

```
void IPListNode::SetValue(FString NewValue)
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1067016"></a>

## IPListNode::SetValue

Source/Editor/PListEditor/Private/PListNode.cpp, строка 77 · function

```
void IPListNode::SetValue(bool bNewValue)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1067017"></a>

## IPListNode::SetArrayMember

Source/Editor/PListEditor/Private/PListNode.cpp, строка 82 · function

```
void IPListNode::SetArrayMember(bool bArrayMember)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1067018"></a>

## IPListNode::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNode.cpp, строка 87 · function

```
const FSlateBrush * IPListNode::GetOverlayBrush()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 87–90

```
89 Возвращает nullptr
```

<a id="sym-1067019"></a>

## IPListNode::IsKeyStringValid

Source/Editor/PListEditor/Private/PListNode.cpp, строка 93 · function

```
bool IPListNode::IsKeyStringValid(FString ToCheck)
```

AST · строки 93–96

```
95 Возвращает ToCheck.Len() > 0
```

<a id="sym-1067020"></a>

## IPListNode::IsValueStringValid

Source/Editor/PListEditor/Private/PListNode.cpp, строка 99 · function

```
bool IPListNode::IsValueStringValid(FString ToCheck)
```

AST · строки 99–102

```
101 Возвращает ToCheck.Len() > 0
```

<a id="sym-1067021"></a>

## IPListNode::GetOverlayBrushDelegate

Source/Editor/PListEditor/Private/PListNode.cpp, строка 105 · function

```
const FSlateBrush * IPListNode::GetOverlayBrushDelegate(const TSharedRef<class IPListNode> In)
```

Возвращает результат In->GetOverlayBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает In->GetOverlayBrush()
```

<a id="sym-1067022"></a>

## IPListNode::SetDepth

Source/Editor/PListEditor/Private/PListNode.cpp, строка 111 · function

```
void IPListNode::SetDepth(int32 InDepth)
```

Выполняет присваивание Depth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в Depth значение InDepth
```

<a id="sym-1067023"></a>

## IPListNode::GetDepth

Source/Editor/PListEditor/Private/PListNode.cpp, строка 117 · function

```
int32 IPListNode::GetDepth()
```

AST · строки 117–120

```
119 Возвращает Depth
```

<a id="sym-1067024"></a>

## GenerateInvalidRow

Source/Editor/PListEditor/Private/PListNode.h, строка 35 · prototype

```
TSharedRef<ITableRow> GenerateInvalidRow(const TSharedRef<STableViewBase> & OwnerTable,const FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067011)

Комментарий исходника

```
A default function to return an invalid row widget
```

<a id="sym-1067025"></a>

## GenerateInvalidRow

Source/Editor/PListEditor/Private/PListNode.h, строка 37 · prototype

```
TSharedRef<SWidget> GenerateInvalidRow(const FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067012)

Комментарий исходника

```
A default function to return an invalid row widget with columns
```

<a id="sym-1067026"></a>

## GenerateTabString

Source/Editor/PListEditor/Private/PListNode.h, строка 39 · prototype

```
FString GenerateTabString(int32 NumTabs)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067013)

Комментарий исходника

```
Helper function to generate an FString with the specified number of tabs
```

<a id="sym-1067027"></a>

## IPListNode::IPListNode

Source/Editor/PListEditor/Private/PListNode.h, строка 45 · function

```
IPListNode::IPListNode(SPListEditorPanel * InEditorWidget)
```

AST · строки 45–47

```
46 Инициализирует — : EditorWidget(InEditorWidget), Depth(-1)
47 Пустое тело функции.
```

<a id="sym-1067028"></a>

## IPListNode::~IPListNode

Source/Editor/PListEditor/Private/PListNode.h, строка 52 · prototype

```
IPListNode::~IPListNode()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1067029"></a>

## IPListNode::IsValid

Source/Editor/PListEditor/Private/PListNode.h, строка 55 · prototype

```
bool IPListNode::IsValid()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067030"></a>

## IPListNode::GetChildren

Source/Editor/PListEditor/Private/PListNode.h, строка 58 · prototype

```
TArray<TSharedPtr<IPListNode>> & IPListNode::GetChildren()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067031"></a>

## IPListNode::AddChild

Source/Editor/PListEditor/Private/PListNode.h, строка 61 · prototype

```
void IPListNode::AddChild(TSharedPtr<IPListNode> InChild)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067032"></a>

## IPListNode::GetType

Source/Editor/PListEditor/Private/PListNode.h, строка 64 · prototype

```
EPLNTypes IPListNode::GetType()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067033"></a>

## IPListNode::UsesColumns

Source/Editor/PListEditor/Private/PListNode.h, строка 67 · prototype

```
bool IPListNode::UsesColumns()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067034"></a>

## IPListNode::GenerateWidget

Source/Editor/PListEditor/Private/PListNode.h, строка 71 · prototype

```
TSharedRef<ITableRow> IPListNode::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067035"></a>

## IPListNode::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNode.h, строка 74 · prototype

```
TSharedRef<SWidget> IPListNode::GenerateWidgetForColumn(const FName & ColumnName,int32 Depth,ITableRow * RowPtr)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067036"></a>

## IPListNode::ToXML

Source/Editor/PListEditor/Private/PListNode.h, строка 77 · prototype

```
FString IPListNode::ToXML(const int32 indent=0,bool bOutputKey=true)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067037"></a>

## IPListNode::Refresh

Source/Editor/PListEditor/Private/PListNode.h, строка 80 · prototype

```
void IPListNode::Refresh()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067038"></a>

## IPListNode::GetNumPairs

Source/Editor/PListEditor/Private/PListNode.h, строка 83 · prototype

```
int32 IPListNode::GetNumPairs()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067039"></a>

## IPListNode::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNode.h, строка 86 · prototype

```
void IPListNode::OnFilterTextChanged(FString NewFilter)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067040"></a>

## IPListNode::SetIndex

Source/Editor/PListEditor/Private/PListNode.h, строка 89 · prototype

```
void IPListNode::SetIndex(int32 NewIndex)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067041"></a>

## IPListNode::SetKey

Source/Editor/PListEditor/Private/PListNode.h, строка 94 · prototype

```
void IPListNode::SetKey(FString NewKey)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067014)

Комментарий исходника

```
Sets the KeyString of the node, needed for telling children to set their keys. Default do nothing.
```

<a id="sym-1067042"></a>

## IPListNode::SetValue

Source/Editor/PListEditor/Private/PListNode.h, строка 96 · prototype

```
void IPListNode::SetValue(FString NewValue)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067015)

Комментарий исходника

```
Sets the value of the node. Default do nothing
```

<a id="sym-1067043"></a>

## IPListNode::SetValue

Source/Editor/PListEditor/Private/PListNode.h, строка 98 · prototype

```
void IPListNode::SetValue(bool bNewValue)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067016)

Комментарий исходника

```
Sets the value of the node. Default do nothing
```

<a id="sym-1067044"></a>

## IPListNode::SetArrayMember

Source/Editor/PListEditor/Private/PListNode.h, строка 100 · prototype

```
void IPListNode::SetArrayMember(bool bArrayMember)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067017)

Комментарий исходника

```
Sets a flag denoting whether the element is in an array. Default do nothing
```

<a id="sym-1067045"></a>

## IPListNode::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNode.h, строка 102 · prototype

```
const FSlateBrush * IPListNode::GetOverlayBrush()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067018)

Комментарий исходника

```
Gets the overlay brush dynamically
```

<a id="sym-1067046"></a>

## IPListNode::IsKeyStringValid

Source/Editor/PListEditor/Private/PListNode.h, строка 107 · prototype

```
bool IPListNode::IsKeyStringValid(FString ToCheck)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067019)

Комментарий исходника

```
Checks if a key string is valid
```

<a id="sym-1067047"></a>

## IPListNode::IsValueStringValid

Source/Editor/PListEditor/Private/PListNode.h, строка 109 · prototype

```
bool IPListNode::IsValueStringValid(FString ToCheck)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067020)

Комментарий исходника

```
Checks if a value string is valid
```

<a id="sym-1067048"></a>

## IPListNode::GetOverlayBrushDelegate

Source/Editor/PListEditor/Private/PListNode.h, строка 114 · prototype

```
const FSlateBrush * IPListNode::GetOverlayBrushDelegate(const TSharedRef<class IPListNode> In)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067021)

Комментарий исходника

```
Delegate: Gets the overlay brush from derived children classes
```

<a id="sym-1067049"></a>

## IPListNode::SetDepth

Source/Editor/PListEditor/Private/PListNode.h, строка 119 · prototype

```
void IPListNode::SetDepth(int32 InDepth)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067022)

Комментарий исходника

```
Sets the depth of the node
```

<a id="sym-1067050"></a>

## IPListNode::GetDepth

Source/Editor/PListEditor/Private/PListNode.h, строка 121 · prototype

```
int32 IPListNode::GetDepth()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067023)

Комментарий исходника

```
Gets the depth of the node
```

<a id="sym-1067051"></a>

## FPListNodeArray::IsValid

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 35 · function

```
bool FPListNodeArray::IsValid()
```

AST · строки 35–54

```
38 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
40   Если (!Children[i]->IsValid())
42     Возвращает false
47 Если (KeyString.Len() == 0)
49   Возвращает false
53 Возвращает true
```

<a id="sym-1067052"></a>

## FPListNodeArray::GetChildren

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 57 · function

```
TArray<TSharedPtr<IPListNode>> & FPListNodeArray::GetChildren()
```

Границы Ctags · строки 57–60

```
59 Возвращает Children
```

<a id="sym-1067053"></a>

## FPListNodeArray::AddChild

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 63 · function

```
void FPListNodeArray::AddChild(TSharedPtr<IPListNode> InChild)
```

Передаёт управление Children.Add с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Children.Add(InChild)
```

<a id="sym-1067054"></a>

## FPListNodeArray::GetType

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 69 · function

```
EPLNTypes FPListNodeArray::GetType()
```

AST · строки 69–72

```
71 Возвращает EPLNTypes::PLN_Array
```

<a id="sym-1067055"></a>

## FPListNodeArray::UsesColumns

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 75 · function

```
bool FPListNodeArray::UsesColumns()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-1067056"></a>

## FPListNodeArray::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 81 · function

```
TSharedRef<ITableRow> FPListNodeArray::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 81–84

```
83 Возвращает GenerateInvalidRow(OwnerTable, NSLOCTEXT("PListNodeArray", "ArrayUsesColumns", "PListNodeArray uses columns") )
```

<a id="sym-1067057"></a>

## FPListNodeArray::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 87 · function

```
TSharedRef<SWidget> FPListNodeArray::GenerateWidgetForColumn(const FName & ColumnName,int32 InDepth,ITableRow * RowPtr)
```

AST · строки 87–191

```
89 Записывает в TableRow значение RowPtr
90 Вызывает check(TableRow)
92 Если (ColumnName == "PListKeyColumn")
94   Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) // Space before expander + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(20 * InDepth, 0)) ] // Editable key value + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(KeyStringTextBox, SEditableTextBox) .BackgroundColor(this, &FPListNodeArray::GetKeyBackgroundColor) .ForegroundColor(this, &FPListNodeArray::GetKeyForegroundColor) .Text(bArrayMember ? FText::FromString(FString::FromInt(ArrayIndex)) : FText::FromString(KeyString)) .OnTextChanged(this, &FPListNodeArray::OnKeyStringChanged) .IsReadOnly(bArrayMember) ] // Space before type column + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(30, 0)) ] ] // Expander button + SOverlay::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ // Space before expander SNew(SSpacer) .Size(FVector2D(20 * (InDepth - 1), 0)) ] + SHorizontalBox::Slot() [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ClickMethod( EButtonClickMethod::MouseDown ) .Visibility( this, &FPListNodeArray::GetExpanderVisibility ) .OnClicked( this, &FPListNodeArray::OnArrowClicked ) .ContentPadding(2.1f) .ForegroundColor( FSlateColor::UseForeground() ) [ SNew(SImage) .Image( FAppStyle::GetBrush( TEXT("TreeArrow_Collapsed") ) ) .Image( this, &FPListNodeArray::GetExpanderImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] ]
164 Иначе
164   Если (ColumnName == "PListValueTypeColumn")
166     Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "arrayValueTypeLabel", "array")) ]
175   Иначе
175     Если (ColumnName == "PListValueColumn")
177       Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SAssignNew(InfoTextWidget, STextBlock) .Text(FText::Format(NSLOCTEXT("PListEditor", "NumKeyValuePairsFmt", "[{0} key/value pairs]"), FText::AsNumber(GetNumPairs()))) ]
187     Иначе
189       Возвращает SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "UnknownColumn", "Unknown Column"))
```

<a id="sym-1067058"></a>

## FPListNodeArray::ToXML

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 194 · function

```
FString FPListNodeArray::ToXML(const int32 indent,bool bOutputKey)
```

AST · строки 194–222

```
196 Объявляет — FString Output;
199 Обновляет Output операцией += с GenerateTabString(indent)
200 Обновляет Output операцией += с TEXT("<key>")
201 Обновляет Output операцией += с KeyString
202 Обновляет Output операцией += с TEXT("</key>")
203 Обновляет Output операцией += с LINE_TERMINATOR
206 Обновляет Output операцией += с GenerateTabString(indent)
207 Обновляет Output операцией += с TEXT("<array>")
208 Обновляет Output операцией += с LINE_TERMINATOR
211 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
213   Обновляет Output операцией += с Children[i]->ToXML(indent + 1, false)
217 Обновляет Output операцией += с GenerateTabString(indent)
218 Обновляет Output операцией += с TEXT("</array>")
219 Обновляет Output операцией += с LINE_TERMINATOR
221 Возвращает Output
```

<a id="sym-1067059"></a>

## FPListNodeArray::Refresh

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 225 · function

```
void FPListNodeArray::Refresh()
```

AST · строки 225–251

```
228 Если (InfoTextWidget.IsValid())
230   Вызывает InfoTextWidget->SetText(FText::Format(NSLOCTEXT("PListEditor", "NumKeyValuePairsFmt", "[{0} key/value pairs]"), FText::AsNumber(GetNumPairs())))
234 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
236   Вызывает Children[i]->SetIndex(i)
237   Вызывает Children[i]->Refresh()
241 Если (bArrayMember)
243   Если (KeyStringTextBox.IsValid())
245     Вызывает KeyStringTextBox->SetText(FText::FromString(FString::FromInt(ArrayIndex)))
250 Записывает в bKeyValid значение IsKeyStringValid(KeyString)
```

<a id="sym-1067060"></a>

## FPListNodeArray::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 254 · function

```
int32 FPListNodeArray::GetNumPairs()
```

AST · строки 254–262

```
256 Объявляет — int32 NumPairs = 0;
257 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
259   Обновляет NumPairs операцией += с Children[i]->GetNumPairs()
261 Возвращает NumPairs
```

<a id="sym-1067061"></a>

## FPListNodeArray::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 265 · function

```
void FPListNodeArray::OnFilterTextChanged(FString NewFilter)
```

AST · строки 265–301

```
268 Если (NewFilter.Len() == 0)
270   Записывает в bFiltered значение false
272 Иначе
275   Если (NewFilter.Len() > KeyString.Len() && NewFilter.Len() > 5)
278     Записывает в bFiltered значение false
280   Иначе
282     Объявляет — FString FilterTextLower = NewFilter.ToLower();
283     Объявляет — FString ArrayString = TEXT("array");
284     Если ( ( KeyString.Len() && FCString::Strstr(KeyString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) || ( ArrayString.Len() && FCString::Strstr(ArrayString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) )
287       Записывает в bFiltered значение true
289     Иначе
291       Записывает в bFiltered значение false
297 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
299   Вызывает Children[i]->OnFilterTextChanged(NewFilter)
```

<a id="sym-1067062"></a>

## FPListNodeArray::SetIndex

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 304 · function

```
void FPListNodeArray::SetIndex(int32 NewIndex)
```

AST · строки 304–308

```
306 Вызывает check(NewIndex >= -1)
307 Записывает в ArrayIndex значение NewIndex
```

<a id="sym-1067063"></a>

## FPListNodeArray::SetKey

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 311 · function

```
void FPListNodeArray::SetKey(FString NewString)
```

AST · строки 311–323

```
314 Записывает в KeyString значение NewString
315 Если (KeyStringTextBox.IsValid())
317   Вызывает KeyStringTextBox->SetText(FText::FromString(NewString))
321 Вызывает check(EditorWidget)
322 Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067064"></a>

## FPListNodeArray::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 326 · function

```
void FPListNodeArray::SetArrayMember(bool bInArrayMember)
```

Выполняет присваивание bArrayMember из bInArrayMember. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в bArrayMember значение bInArrayMember
```

<a id="sym-1067065"></a>

## FPListNodeArray::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 332 · function

```
const FSlateBrush * FPListNodeArray::GetOverlayBrush()
```

AST · строки 332–342

```
334 Если (bFiltered)
336   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.FilteredColor") )
338 Иначе
340   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.NoOverlayColor") )
```

<a id="sym-1067066"></a>

## FPListNodeArray::OnKeyStringChanged

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 345 · function

```
void FPListNodeArray::OnKeyStringChanged(const FText & NewString)
```

AST · строки 345–355

```
347 Если (KeyString != NewString.ToString())
349   Записывает в KeyString значение NewString.ToString()
350   Записывает в bKeyValid значение IsKeyStringValid(KeyString)
352   Вызывает check(EditorWidget)
353   Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067067"></a>

## FPListNodeArray::GetExpanderImage

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 358 · function

```
const FSlateBrush * FPListNodeArray::GetExpanderImage() const
```

AST · строки 358–389

```
360 Вызывает check(TableRow != nullptr)
362 Объявляет — const bool bIsItemExpanded = TableRow->IsItemExpanded();
364 Объявляет — FName ResourceName;
365 Если (bIsItemExpanded)
367   Если ( ExpanderArrow->IsHovered() )
369     Записывает в ResourceName значение "TreeArrow_Expanded_Hovered"
371   Иначе
373     Записывает в ResourceName значение "TreeArrow_Expanded"
376 Иначе
378   Если ( ExpanderArrow->IsHovered() )
380     Записывает в ResourceName значение "TreeArrow_Collapsed_Hovered"
382   Иначе
384     Записывает в ResourceName значение "TreeArrow_Collapsed"
388 Возвращает FAppStyle::GetBrush( ResourceName )
```

<a id="sym-1067068"></a>

## FPListNodeArray::GetExpanderVisibility

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 392 · function

```
EVisibility FPListNodeArray::GetExpanderVisibility() const
```

AST · строки 392–402

```
394 Если (Children.Num())
396   Возвращает EVisibility::Visible
398 Иначе
400   Возвращает EVisibility::Hidden
```

<a id="sym-1067069"></a>

## FPListNodeArray::OnArrowClicked

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 405 · function

```
FReply FPListNodeArray::OnArrowClicked()
```

AST · строки 405–410

```
407 Вызывает check(TableRow)
408 Вызывает TableRow->ToggleExpansion()
409 Возвращает FReply::Handled()
```

<a id="sym-1067070"></a>

## FPListNodeArray::GetKeyBackgroundColor

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 413 · function

```
FSlateColor FPListNodeArray::GetKeyBackgroundColor() const
```

AST · строки 413–428

```
415 Если (bArrayMember)
417   Возвращает FLinearColor::White
420 Если (!bKeyValid)
422   Возвращает FAppStyle::GetColor("ErrorReporting.BackgroundColor")
424 Иначе
426   Возвращает FLinearColor::White
```

<a id="sym-1067071"></a>

## FPListNodeArray::GetKeyForegroundColor

Source/Editor/PListEditor/Private/PListNodeArray.cpp, строка 431 · function

```
FSlateColor FPListNodeArray::GetKeyForegroundColor() const
```

AST · строки 431–450

```
433 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
435 Если (bArrayMember)
438   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
441 Если (!bKeyValid)
443   Объявляет — static const FName ForegroundColor("ErrorReporting.ForegroundColor");
444   Возвращает FAppStyle::GetColor(ForegroundColor)
446 Иначе
448   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
```

<a id="sym-1067072"></a>

## FPListNodeArray::FPListNodeArray

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 29 · function

```
FPListNodeArray::FPListNodeArray(SPListEditorPanel * InEditorWidget)
```

AST · строки 29–31

```
30 Инициализирует — : IPListNode(InEditorWidget), TableRow(nullptr), ArrayIndex(-1), bFiltered(false), bArrayMember(false), bKeyValid(false)
31 Пустое тело функции.
```

<a id="sym-1067073"></a>

## FPListNodeArray::IsValid

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 36 · prototype

```
bool FPListNodeArray::IsValid()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067051)

Комментарий исходника

```
Validation check
```

<a id="sym-1067074"></a>

## FPListNodeArray::GetChildren

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 39 · prototype

```
TArray<TSharedPtr<IPListNode>> & FPListNodeArray::GetChildren()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067052)

Комментарий исходника

```
Returns the array of children
```

<a id="sym-1067075"></a>

## FPListNodeArray::AddChild

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 42 · prototype

```
void FPListNodeArray::AddChild(TSharedPtr<IPListNode> InChild)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067053)

Комментарий исходника

```
Adds a child to the internal array of the class
```

<a id="sym-1067076"></a>

## FPListNodeArray::GetType

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 45 · prototype

```
EPLNTypes FPListNodeArray::GetType()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067054)

Комментарий исходника

```
Gets the type of the node via enum
```

<a id="sym-1067077"></a>

## FPListNodeArray::UsesColumns

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 48 · prototype

```
bool FPListNodeArray::UsesColumns()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067055)

Комментарий исходника

```
Determines whether the node needs to generate widgets for columns, or just use the whole row without columns
```

<a id="sym-1067078"></a>

## FPListNodeArray::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 51 · prototype

```
TSharedRef<ITableRow> FPListNodeArray::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067056)

Комментарий исходника

```
Generates a widget for a TableView row
```

<a id="sym-1067079"></a>

## FPListNodeArray::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 54 · prototype

```
TSharedRef<SWidget> FPListNodeArray::GenerateWidgetForColumn(const FName & ColumnName,int32 Depth,ITableRow * RowPtr)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067057)

Комментарий исходника

```
Generate a widget for the specified column name
```

<a id="sym-1067080"></a>

## FPListNodeArray::ToXML

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 57 · prototype

```
FString FPListNodeArray::ToXML(const int32 indent=0,bool bOutputKey=true)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067058)

Комментарий исходника

```
Gets an XML representation of the node's internals
```

<a id="sym-1067081"></a>

## FPListNodeArray::Refresh

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 60 · prototype

```
void FPListNodeArray::Refresh()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067059)

Комментарий исходника

```
Refreshes anything necessary in the node, such as a text used in information displaying
```

<a id="sym-1067082"></a>

## FPListNodeArray::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 63 · prototype

```
int32 FPListNodeArray::GetNumPairs()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067060)

Комментарий исходника

```
Calculate how many key/value pairs exist for this node.
```

<a id="sym-1067083"></a>

## FPListNodeArray::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 66 · prototype

```
void FPListNodeArray::OnFilterTextChanged(FString NewFilter)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067061)

Комментарий исходника

```
Called when the filter changes
```

<a id="sym-1067084"></a>

## FPListNodeArray::SetIndex

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 69 · prototype

```
void FPListNodeArray::SetIndex(int32 NewIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067062)

Комментарий исходника

```
When parents are refreshed, they can set the index of their children for proper displaying
```

<a id="sym-1067085"></a>

## FPListNodeArray::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 74 · prototype

```
const FSlateBrush * FPListNodeArray::GetOverlayBrush()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067065)

Комментарий исходника

```
Gets the overlay brush to use
```

<a id="sym-1067086"></a>

## FPListNodeArray::SetKey

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 76 · prototype

```
void FPListNodeArray::SetKey(FString NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067063)

Комментарий исходника

```
Sets the KeyString of the node, needed for telling children to set their keys
```

<a id="sym-1067087"></a>

## FPListNodeArray::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 78 · prototype

```
void FPListNodeArray::SetArrayMember(bool bArrayMember)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067064)

Комментарий исходника

```
Sets a flag denoting whether the element is in an array. Default do nothing
```

<a id="sym-1067088"></a>

## FPListNodeArray::OnKeyStringChanged

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 82 · prototype

```
void FPListNodeArray::OnKeyStringChanged(const FText & NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067066)

Комментарий исходника

```
Delegate: When key string changes
```

<a id="sym-1067089"></a>

## FPListNodeArray::GetExpanderImage

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 84 · prototype

```
const FSlateBrush * FPListNodeArray::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067067)

Комментарий исходника

```
Delegate: Gets the image for the expander button
```

<a id="sym-1067090"></a>

## FPListNodeArray::GetExpanderVisibility

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 86 · prototype

```
EVisibility FPListNodeArray::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067068)

Комментарий исходника

```
Delegate: Gets the visibility of the expander arrow
```

<a id="sym-1067091"></a>

## FPListNodeArray::OnArrowClicked

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 88 · prototype

```
FReply FPListNodeArray::OnArrowClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067069)

Комментарий исходника

```
Delegate: Handles when the arrow is clicked
```

<a id="sym-1067092"></a>

## FPListNodeArray::GetKeyBackgroundColor

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 90 · prototype

```
FSlateColor FPListNodeArray::GetKeyBackgroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067070)

Комментарий исходника

```
Delegate: Changes the color of the key string text box based on validity
```

<a id="sym-1067093"></a>

## FPListNodeArray::GetKeyForegroundColor

Source/Editor/PListEditor/Private/PListNodeArray.h, строка 92 · prototype

```
FSlateColor FPListNodeArray::GetKeyForegroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067071)

Комментарий исходника

```
Delegate: Changes the color of the key string text box based on validity
```

<a id="sym-1067094"></a>

## FPListNodeBoolean::IsValid

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 26 · function

```
bool FPListNodeBoolean::IsValid()
```

AST · строки 26–37

```
29 Если (bArrayMember)
31   Возвращает IsKeyStringValid(KeyString)
33 Иначе
35   Возвращает true
```

<a id="sym-1067095"></a>

## FPListNodeBoolean::GetChildren

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 40 · function

```
TArray<TSharedPtr<IPListNode>> & FPListNodeBoolean::GetChildren()
```

Границы Ctags · строки 40–45

```
43 Объявляет — static TArray<TSharedPtr<IPListNode> > Empty;
44 Возвращает Empty
```

<a id="sym-1067096"></a>

## FPListNodeBoolean::AddChild

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 48 · function

```
void FPListNodeBoolean::AddChild(TSharedPtr<IPListNode> InChild)
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1067097"></a>

## FPListNodeBoolean::GetType

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 54 · function

```
EPLNTypes FPListNodeBoolean::GetType()
```

AST · строки 54–57

```
56 Возвращает EPLNTypes::PLN_Boolean
```

<a id="sym-1067098"></a>

## FPListNodeBoolean::UsesColumns

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 60 · function

```
bool FPListNodeBoolean::UsesColumns()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-1067099"></a>

## FPListNodeBoolean::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 66 · function

```
TSharedRef<ITableRow> FPListNodeBoolean::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 66–69

```
68 Возвращает GenerateInvalidRow(OwnerTable, NSLOCTEXT("PListNodeArray", "FPListNodeBooleanArrayUsesColumns", "FPListNodeBoolean uses columns"))
```

<a id="sym-1067100"></a>

## FPListNodeBoolean::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 72 · function

```
TSharedRef<SWidget> FPListNodeBoolean::GenerateWidgetForColumn(const FName & ColumnName,int32 InDepth,ITableRow * RowPtr)
```

AST · строки 72–145

```
74 Если (ColumnName == "PListKeyColumn")
76   Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(SHorizontalBox) // Space before item representing expansion + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(20 * InDepth, 0)) ] // Editable key value + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(KeyStringTextBox, SEditableTextBox) .BackgroundColor(this, &FPListNodeBoolean::GetKeyBackgroundColor) .ForegroundColor(this, &FPListNodeBoolean::GetKeyForegroundColor) .Text(bArrayMember ? FText::FromString(FString::FromInt(ArrayIndex)) : FText::FromString(KeyString)) .OnTextChanged(this, &FPListNodeBoolean::OnKeyStringChanged) .IsReadOnly(bArrayMember) ] // Space before type column + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(30, 0)) ] ]
110 Иначе
110   Если (ColumnName == "PListValueTypeColumn")
112     Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "booleanValueTypeLabel", "boolean")) ]
121   Иначе
121     Если (ColumnName == "PListValueColumn")
123       Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(SHorizontalBox) // Editable "value" value + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ValueCheckBox, SCheckBox) .IsChecked(bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FPListNodeBoolean::OnValueChanged) ] ]
141     Иначе
143       Возвращает SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "UnknownColumn", "Unknown Column"))
```

<a id="sym-1067101"></a>

## FPListNodeBoolean::ToXML

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 148 · function

```
FString FPListNodeBoolean::ToXML(const int32 indent,bool bOutputKey)
```

AST · строки 148–177

```
150 Объявляет — FString Output;
153 Если (bOutputKey)
155   Обновляет Output операцией += с GenerateTabString(indent)
156   Обновляет Output операцией += с TEXT("<key>")
157   Обновляет Output операцией += с KeyString
158   Обновляет Output операцией += с TEXT("</key>")
159   Обновляет Output операцией += с LINE_TERMINATOR
163 Если (bValue)
165   Обновляет Output операцией += с GenerateTabString(indent)
166   Обновляет Output операцией += с TEXT("<true />")
167   Обновляет Output операцией += с LINE_TERMINATOR
169 Иначе
171   Обновляет Output операцией += с GenerateTabString(indent)
172   Обновляет Output операцией += с TEXT("<false />")
173   Обновляет Output операцией += с LINE_TERMINATOR
176 Возвращает Output
```

<a id="sym-1067102"></a>

## FPListNodeBoolean::Refresh

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 180 · function

```
void FPListNodeBoolean::Refresh()
```

AST · строки 180–193

```
183 Если (bArrayMember)
185   Если (KeyStringTextBox.IsValid())
187     Вызывает KeyStringTextBox->SetText(FText::FromString(FString::FromInt(ArrayIndex)))
192 Записывает в bKeyValid значение IsKeyStringValid(KeyString)
```

<a id="sym-1067103"></a>

## FPListNodeBoolean::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 196 · function

```
int32 FPListNodeBoolean::GetNumPairs()
```

AST · строки 196–199

```
198 Возвращает 1
```

<a id="sym-1067104"></a>

## FPListNodeBoolean::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 202 · function

```
void FPListNodeBoolean::OnFilterTextChanged(FString NewFilter)
```

AST · строки 202–234

```
205 Если (NewFilter.Len() == 0)
207   Записывает в bFiltered значение false
209 Иначе
212   Если (NewFilter.Len() > KeyString.Len() && NewFilter.Len() > 7)
215     Записывает в bFiltered значение false
217   Иначе
219     Объявляет — FString FilterTextLower = NewFilter.ToLower();
220     Объявляет — FString ValueString = bValue ? TEXT("true") : TEXT("false");
221     Объявляет — FString BooleanString = TEXT("boolean");
222     Если ( (KeyString.Len() && FCString::Strstr(KeyString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) || (BooleanString.Len() && FCString::Strstr(BooleanString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) || (ValueString.Len() && FCString::Strstr(ValueString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) )
226       Записывает в bFiltered значение true
228     Иначе
230       Записывает в bFiltered значение false
```

<a id="sym-1067105"></a>

## FPListNodeBoolean::SetIndex

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 237 · function

```
void FPListNodeBoolean::SetIndex(int32 NewIndex)
```

AST · строки 237–241

```
239 Вызывает check(NewIndex >= -1)
240 Записывает в ArrayIndex значение NewIndex
```

<a id="sym-1067106"></a>

## FPListNodeBoolean::SetKey

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 244 · function

```
void FPListNodeBoolean::SetKey(FString NewString)
```

AST · строки 244–256

```
247 Записывает в KeyString значение NewString
248 Если (KeyStringTextBox.IsValid())
250   Вызывает KeyStringTextBox->SetText(FText::FromString(NewString))
254 Вызывает check(EditorWidget)
255 Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067107"></a>

## FPListNodeBoolean::SetValue

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 259 · function

```
void FPListNodeBoolean::SetValue(bool bNewValue)
```

AST · строки 259–274

```
262 Если (bNewValue != bValue)
264   Записывает в bValue значение bNewValue
265   Если (ValueCheckBox.IsValid())
267     Вызывает ValueCheckBox->ToggleCheckedState()
271   Вызывает check(EditorWidget)
272   Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067108"></a>

## FPListNodeBoolean::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 277 · function

```
void FPListNodeBoolean::SetArrayMember(bool bNewArrayMember)
```

Выполняет присваивание bArrayMember из bNewArrayMember. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–282

```
281 Записывает в bArrayMember значение bNewArrayMember
```

<a id="sym-1067109"></a>

## FPListNodeBoolean::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 285 · function

```
const FSlateBrush * FPListNodeBoolean::GetOverlayBrush()
```

AST · строки 285–295

```
287 Если (bFiltered)
289   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.FilteredColor") )
291 Иначе
293   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.NoOverlayColor") )
```

<a id="sym-1067110"></a>

## FPListNodeBoolean::OnKeyStringChanged

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 298 · function

```
void FPListNodeBoolean::OnKeyStringChanged(const FText & NewString)
```

AST · строки 298–310

```
300 Если (KeyString != NewString.ToString())
302   Записывает в KeyString значение NewString.ToString()
304   Вызывает check(KeyStringTextBox.IsValid())
305   Записывает в bKeyValid значение IsKeyStringValid(KeyString)
307   Вызывает check(EditorWidget)
308   Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067111"></a>

## FPListNodeBoolean::OnValueChanged

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 313 · function

```
void FPListNodeBoolean::OnValueChanged(ECheckBoxState NewValue)
```

AST · строки 313–347

```
315 Если (NewValue == ECheckBoxState::Checked)
318   Если (bValue == true)
320     Завершает вызов без значения
323   Записывает в bValue значение true
326   Вызывает check(EditorWidget)
327   Вызывает EditorWidget->MarkDirty()
329 Иначе
329   Если (NewValue == ECheckBoxState::Unchecked)
332     Если (bValue == false)
334       Завершает вызов без значения
337     Записывает в bValue значение false
340     Вызывает check(EditorWidget)
341     Вызывает EditorWidget->MarkDirty()
343   Иначе
345     Вызывает check(!TEXT("Checkbox was uninitialized and has an undetermined value!"))
```

<a id="sym-1067112"></a>

## FPListNodeBoolean::GetKeyBackgroundColor

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 350 · function

```
FSlateColor FPListNodeBoolean::GetKeyBackgroundColor() const
```

AST · строки 350–365

```
352 Если (bArrayMember)
354   Возвращает FLinearColor::White
357 Если (!bKeyValid)
359   Возвращает FAppStyle::GetColor("ErrorReporting.BackgroundColor")
361 Иначе
363   Возвращает FLinearColor::White
```

<a id="sym-1067113"></a>

## FPListNodeBoolean::GetKeyForegroundColor

Source/Editor/PListEditor/Private/PListNodeBoolean.cpp, строка 368 · function

```
FSlateColor FPListNodeBoolean::GetKeyForegroundColor() const
```

AST · строки 368–386

```
370 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
372 Если (bArrayMember)
374   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
377 Если (!bKeyValid)
379   Объявляет — static const FName ForegroundColor("ErrorReporting.ForegroundColor");
380   Возвращает FAppStyle::GetColor(ForegroundColor)
382 Иначе
384   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
```

<a id="sym-1067114"></a>

## FPListNodeBoolean::FPListNodeBoolean

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 28 · function

```
FPListNodeBoolean::FPListNodeBoolean(SPListEditorPanel * InEditorWidget)
```

AST · строки 28–30

```
29 Инициализирует — : IPListNode(InEditorWidget), bValue(false), ArrayIndex(-1), bFiltered(false), bArrayMember(false), bKeyValid(false)
30 Пустое тело функции.
```

<a id="sym-1067115"></a>

## FPListNodeBoolean::IsValid

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 35 · prototype

```
bool FPListNodeBoolean::IsValid()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067094)

Комментарий исходника

```
Validation check
```

<a id="sym-1067116"></a>

## FPListNodeBoolean::GetChildren

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 38 · prototype

```
TArray<TSharedPtr<IPListNode>> & FPListNodeBoolean::GetChildren()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067095)

Комментарий исходника

```
Returns the array of children
```

<a id="sym-1067117"></a>

## FPListNodeBoolean::AddChild

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 41 · prototype

```
void FPListNodeBoolean::AddChild(TSharedPtr<IPListNode> InChild)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067096)

Комментарий исходника

```
Adds a child to the internal array of the class
```

<a id="sym-1067118"></a>

## FPListNodeBoolean::GetType

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 44 · prototype

```
EPLNTypes FPListNodeBoolean::GetType()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067097)

Комментарий исходника

```
Gets the type of the node via enum
```

<a id="sym-1067119"></a>

## FPListNodeBoolean::UsesColumns

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 47 · prototype

```
bool FPListNodeBoolean::UsesColumns()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067098)

Комментарий исходника

```
Determines whether the node needs to generate widgets for columns, or just use the whole row without columns
```

<a id="sym-1067120"></a>

## FPListNodeBoolean::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 50 · prototype

```
TSharedRef<ITableRow> FPListNodeBoolean::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067099)

Комментарий исходника

```
Generates a widget for a TableView row
```

<a id="sym-1067121"></a>

## FPListNodeBoolean::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 53 · prototype

```
TSharedRef<SWidget> FPListNodeBoolean::GenerateWidgetForColumn(const FName & ColumnName,int32 Depth,ITableRow * RowPtr)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067100)

Комментарий исходника

```
Generate a widget for the specified column name
```

<a id="sym-1067122"></a>

## FPListNodeBoolean::ToXML

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 56 · prototype

```
FString FPListNodeBoolean::ToXML(const int32 indent=0,bool bOutputKey=true)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067101)

Комментарий исходника

```
Gets an XML representation of the node's internals
```

<a id="sym-1067123"></a>

## FPListNodeBoolean::Refresh

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 59 · prototype

```
void FPListNodeBoolean::Refresh()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067102)

Комментарий исходника

```
Refreshes anything necessary in the node, such as a text used in information displaying
```

<a id="sym-1067124"></a>

## FPListNodeBoolean::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 62 · prototype

```
int32 FPListNodeBoolean::GetNumPairs()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067103)

Комментарий исходника

```
Calculate how many key/value pairs exist for this node.
```

<a id="sym-1067125"></a>

## FPListNodeBoolean::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 65 · prototype

```
void FPListNodeBoolean::OnFilterTextChanged(FString NewFilter)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067104)

Комментарий исходника

```
Called when the filter changes
```

<a id="sym-1067126"></a>

## FPListNodeBoolean::SetIndex

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 68 · prototype

```
void FPListNodeBoolean::SetIndex(int32 NewIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067105)

Комментарий исходника

```
When parents are refreshed, they can set the index of their children for proper displaying
```

<a id="sym-1067127"></a>

## FPListNodeBoolean::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 73 · prototype

```
const FSlateBrush * FPListNodeBoolean::GetOverlayBrush()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067109)

Комментарий исходника

```
Gets the brush to use based on filter status
```

<a id="sym-1067128"></a>

## FPListNodeBoolean::SetKey

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 75 · prototype

```
void FPListNodeBoolean::SetKey(FString NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067106)

Комментарий исходника

```
Sets the KeyString of the node, needed for telling children to set their keys
```

<a id="sym-1067129"></a>

## FPListNodeBoolean::SetValue

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 77 · prototype

```
void FPListNodeBoolean::SetValue(bool bNewValue)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067107)

Комментарий исходника

```
Sets the value of the boolean
```

<a id="sym-1067130"></a>

## FPListNodeBoolean::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 79 · prototype

```
void FPListNodeBoolean::SetArrayMember(bool bArrayMember)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067108)

Комментарий исходника

```
Sets a flag denoting whether the element is in an array
```

<a id="sym-1067131"></a>

## FPListNodeBoolean::OnKeyStringChanged

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 84 · prototype

```
void FPListNodeBoolean::OnKeyStringChanged(const FText & NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067110)

Комментарий исходника

```
Delegate: When key string changes
```

<a id="sym-1067132"></a>

## FPListNodeBoolean::OnValueChanged

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 86 · prototype

```
void FPListNodeBoolean::OnValueChanged(ECheckBoxState NewValue)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067111)

Комментарий исходника

```
Delegate: When the checkbox changes
```

<a id="sym-1067133"></a>

## FPListNodeBoolean::GetKeyBackgroundColor

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 88 · prototype

```
FSlateColor FPListNodeBoolean::GetKeyBackgroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067112)

Комментарий исходника

```
Delegate: Changes the color of the key string text box based on validity
```

<a id="sym-1067134"></a>

## FPListNodeBoolean::GetKeyForegroundColor

Source/Editor/PListEditor/Private/PListNodeBoolean.h, строка 90 · prototype

```
FSlateColor FPListNodeBoolean::GetKeyForegroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067113)

Комментарий исходника

```
Delegate: Changes the color of the key string text box based on validity
```

<a id="sym-1067135"></a>

## FPListNodeDictionary::IsValid

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 30 · function

```
bool FPListNodeDictionary::IsValid()
```

AST · строки 30–43

```
33 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
35   Если (!Children[i]->IsValid())
37     Возвращает false
42 Возвращает true
```

<a id="sym-1067136"></a>

## FPListNodeDictionary::GetChildren

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 46 · function

```
TArray<TSharedPtr<IPListNode>> & FPListNodeDictionary::GetChildren()
```

Границы Ctags · строки 46–49

```
48 Возвращает Children
```

<a id="sym-1067137"></a>

## FPListNodeDictionary::AddChild

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 52 · function

```
void FPListNodeDictionary::AddChild(TSharedPtr<IPListNode> InChild)
```

Передаёт управление Children.Add с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Children.Add(InChild)
```

<a id="sym-1067138"></a>

## FPListNodeDictionary::GetType

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 58 · function

```
EPLNTypes FPListNodeDictionary::GetType()
```

AST · строки 58–61

```
60 Возвращает EPLNTypes::PLN_Dictionary
```

<a id="sym-1067139"></a>

## FPListNodeDictionary::UsesColumns

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 64 · function

```
bool FPListNodeDictionary::UsesColumns()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-1067140"></a>

## FPListNodeDictionary::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 70 · function

```
TSharedRef<ITableRow> FPListNodeDictionary::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 70–73

```
72 Возвращает GenerateInvalidRow(OwnerTable, NSLOCTEXT("PListNodeArray", "FPListNodeDictionaryArrayUsesColumns", "FPListNodeDictionary uses columns"))
```

<a id="sym-1067141"></a>

## FPListNodeDictionary::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 76 · function

```
TSharedRef<SWidget> FPListNodeDictionary::GenerateWidgetForColumn(const FName & ColumnName,int32 InDepth,ITableRow * RowPtr)
```

AST · строки 76–175

```
78 Записывает в TableRow значение RowPtr
79 Вызывает check(TableRow)
81 Если (ColumnName == "PListKeyColumn")
83   Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) // Space item representing item expansion + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(20 * InDepth, 0)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(KeyStringTextBox, SEditableTextBox) .Text(bArrayMember ? FText::FromString(FString::FromInt(ArrayIndex)) : FText::FromString(TEXT("dictionary"))) .IsReadOnly(true) ] // Spacer between type + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(30, 0)) ] ] // Expander for innards + SOverlay::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ // Space before expander SNew(SSpacer) .Size(FVector2D(20 * (InDepth - 1), 0)) ] + SHorizontalBox::Slot() [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ClickMethod( EButtonClickMethod::MouseDown ) .Visibility( this, &FPListNodeDictionary::GetExpanderVisibility ) .OnClicked( this, &FPListNodeDictionary::OnArrowClicked ) .ContentPadding(2.1f) .ForegroundColor( FSlateColor::UseForeground() ) [ SNew(SImage) .Image( this, &FPListNodeDictionary::GetExpanderImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] ]
148 Иначе
148   Если (ColumnName == "PListValueTypeColumn")
150     Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "dictionaryValueTypeLabel", "dictionary")) ]
159   Иначе
159     Если (ColumnName == "PListValueColumn")
161       Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SAssignNew(InfoTextWidget, STextBlock) .Text(FText::Format(NSLOCTEXT("PListEditor", "NumKeyValuePairsFmt", "[{0} key/value pairs]"), FText::AsNumber(GetNumPairs()))) ]
171     Иначе
173       Возвращает SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "UnknownColumn", "Unknown Column"))
```

<a id="sym-1067142"></a>

## FPListNodeDictionary::ToXML

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 178 · function

```
FString FPListNodeDictionary::ToXML(const int32 indent,bool bOutputKey)
```

AST · строки 178–199

```
180 Объявляет — FString Output;
183 Обновляет Output операцией += с GenerateTabString(indent)
184 Обновляет Output операцией += с TEXT("<dict>")
185 Обновляет Output операцией += с LINE_TERMINATOR
188 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
190   Обновляет Output операцией += с Children[i]->ToXML(indent + 1)
194 Обновляет Output операцией += с GenerateTabString(indent)
195 Обновляет Output операцией += с TEXT("</dict>")
196 Обновляет Output операцией += с LINE_TERMINATOR
198 Возвращает Output
```

<a id="sym-1067143"></a>

## FPListNodeDictionary::Refresh

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 202 · function

```
void FPListNodeDictionary::Refresh()
```

AST · строки 202–224

```
205 Если (InfoTextWidget.IsValid())
207   Вызывает InfoTextWidget->SetText(FText::Format(NSLOCTEXT("PListEditor", "NumKeyValuePairsFmt", "[{0} key/value pairs]"), FText::AsNumber(GetNumPairs())))
211 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
213   Вызывает Children[i]->Refresh()
217 Если (bArrayMember)
219   Если (KeyStringTextBox.IsValid())
221     Вызывает KeyStringTextBox->SetText(FText::FromString(FString::FromInt(ArrayIndex)))
```

<a id="sym-1067144"></a>

## FPListNodeDictionary::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 227 · function

```
int32 FPListNodeDictionary::GetNumPairs()
```

AST · строки 227–235

```
229 Объявляет — int32 NumPairs = 0;
230 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
232   Обновляет NumPairs операцией += с Children[i]->GetNumPairs()
234 Возвращает NumPairs
```

<a id="sym-1067145"></a>

## FPListNodeDictionary::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 238 · function

```
void FPListNodeDictionary::OnFilterTextChanged(FString NewFilter)
```

AST · строки 238–272

```
241 Если (NewFilter.Len() == 0)
243   Записывает в bFiltered значение false
245 Иначе
248   Если (NewFilter.Len() > 10)
250     Записывает в bFiltered значение false
252   Иначе
254     Объявляет — FString FilterTextLower = NewFilter.ToLower();
255     Объявляет — FString DictString = TEXT("dictionary");
256     Если ( FCString::Strstr(DictString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) )
258       Записывает в bFiltered значение true
260     Иначе
262       Записывает в bFiltered значение false
268 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
270   Вызывает Children[i]->OnFilterTextChanged(NewFilter)
```

<a id="sym-1067146"></a>

## FPListNodeDictionary::SetIndex

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 275 · function

```
void FPListNodeDictionary::SetIndex(int32 NewIndex)
```

AST · строки 275–279

```
277 Вызывает check(NewIndex >= -1)
278 Записывает в ArrayIndex значение NewIndex
```

<a id="sym-1067147"></a>

## FPListNodeDictionary::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 282 · function

```
void FPListNodeDictionary::SetArrayMember(bool bInArrayMember)
```

Выполняет присваивание bArrayMember из bInArrayMember. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в bArrayMember значение bInArrayMember
```

<a id="sym-1067148"></a>

## FPListNodeDictionary::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 288 · function

```
const FSlateBrush * FPListNodeDictionary::GetOverlayBrush()
```

AST · строки 288–298

```
290 Если (bFiltered)
292   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.FilteredColor") )
294 Иначе
296   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.NoOverlayColor") )
```

<a id="sym-1067149"></a>

## FPListNodeDictionary::GetExpanderImage

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 301 · function

```
const FSlateBrush * FPListNodeDictionary::GetExpanderImage() const
```

AST · строки 301–332

```
303 Вызывает check(TableRow != nullptr)
305 Объявляет — const bool bIsItemExpanded = TableRow->IsItemExpanded();
307 Объявляет — FName ResourceName;
308 Если (bIsItemExpanded)
310   Если ( ExpanderArrow->IsHovered() )
312     Записывает в ResourceName значение "TreeArrow_Expanded_Hovered"
314   Иначе
316     Записывает в ResourceName значение "TreeArrow_Expanded"
319 Иначе
321   Если ( ExpanderArrow->IsHovered() )
323     Записывает в ResourceName значение "TreeArrow_Collapsed_Hovered"
325   Иначе
327     Записывает в ResourceName значение "TreeArrow_Collapsed"
331 Возвращает FAppStyle::GetBrush( ResourceName )
```

<a id="sym-1067150"></a>

## FPListNodeDictionary::GetExpanderVisibility

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 335 · function

```
EVisibility FPListNodeDictionary::GetExpanderVisibility() const
```

AST · строки 335–345

```
337 Если (Children.Num())
339   Возвращает EVisibility::Visible
341 Иначе
343   Возвращает EVisibility::Hidden
```

<a id="sym-1067151"></a>

## FPListNodeDictionary::OnArrowClicked

Source/Editor/PListEditor/Private/PListNodeDictionary.cpp, строка 348 · function

```
FReply FPListNodeDictionary::OnArrowClicked()
```

AST · строки 348–353

```
350 Вызывает check(TableRow)
351 Вызывает TableRow->ToggleExpansion()
352 Возвращает FReply::Handled()
```

<a id="sym-1067152"></a>

## FPListNodeDictionary::FPListNodeDictionary

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 27 · function

```
FPListNodeDictionary::FPListNodeDictionary(SPListEditorPanel * InEditorWidget)
```

AST · строки 27–29

```
28 Инициализирует — : IPListNode(InEditorWidget), TableRow(nullptr), ArrayIndex(-1), bArrayMember(false), bFiltered(false)
29 Пустое тело функции.
```

<a id="sym-1067153"></a>

## FPListNodeDictionary::IsValid

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 34 · prototype

```
bool FPListNodeDictionary::IsValid()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067135)

Комментарий исходника

```
Validation check
```

<a id="sym-1067154"></a>

## FPListNodeDictionary::GetChildren

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 37 · prototype

```
TArray<TSharedPtr<IPListNode>> & FPListNodeDictionary::GetChildren()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067136)

Комментарий исходника

```
Returns the array of children
```

<a id="sym-1067155"></a>

## FPListNodeDictionary::AddChild

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 40 · prototype

```
void FPListNodeDictionary::AddChild(TSharedPtr<IPListNode> InChild)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067137)

Комментарий исходника

```
Adds a child to the internal array of the class
```

<a id="sym-1067156"></a>

## FPListNodeDictionary::GetType

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 43 · prototype

```
EPLNTypes FPListNodeDictionary::GetType()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067138)

Комментарий исходника

```
Gets the type of the node via enum
```

<a id="sym-1067157"></a>

## FPListNodeDictionary::UsesColumns

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 46 · prototype

```
bool FPListNodeDictionary::UsesColumns()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067139)

Комментарий исходника

```
Determines whether the node needs to generate widgets for columns, or just use the whole row without columns
```

<a id="sym-1067158"></a>

## FPListNodeDictionary::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 49 · prototype

```
TSharedRef<ITableRow> FPListNodeDictionary::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067140)

Комментарий исходника

```
Generates a widget for a TableView row
```

<a id="sym-1067159"></a>

## FPListNodeDictionary::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 52 · prototype

```
TSharedRef<SWidget> FPListNodeDictionary::GenerateWidgetForColumn(const FName & ColumnName,int32 Depth,ITableRow * RowPtr)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067141)

Комментарий исходника

```
Generate a widget for the specified column name
```

<a id="sym-1067160"></a>

## FPListNodeDictionary::ToXML

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 55 · prototype

```
FString FPListNodeDictionary::ToXML(const int32 indent=0,bool bOutputKey=true)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067142)

Комментарий исходника

```
Gets an XML representation of the node's internals
```

<a id="sym-1067161"></a>

## FPListNodeDictionary::Refresh

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 58 · prototype

```
void FPListNodeDictionary::Refresh()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067143)

Комментарий исходника

```
Refreshes anything necessary in the node, such as a text used in information displaying
```

<a id="sym-1067162"></a>

## FPListNodeDictionary::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 61 · prototype

```
int32 FPListNodeDictionary::GetNumPairs()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067144)

Комментарий исходника

```
Calculate how many key/value pairs exist for this node.
```

<a id="sym-1067163"></a>

## FPListNodeDictionary::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 64 · prototype

```
void FPListNodeDictionary::OnFilterTextChanged(FString NewFilter)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067145)

Комментарий исходника

```
Called when the filter changes
```

<a id="sym-1067164"></a>

## FPListNodeDictionary::SetIndex

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 67 · prototype

```
void FPListNodeDictionary::SetIndex(int32 NewIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067146)

Комментарий исходника

```
When parents are refreshed, they can set the index of their children for proper displaying
```

<a id="sym-1067165"></a>

## FPListNodeDictionary::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 72 · prototype

```
void FPListNodeDictionary::SetArrayMember(bool bArrayMember)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067147)

Комментарий исходника

```
Sets a flag denoting whether the element is in an array. Default do nothing
```

<a id="sym-1067166"></a>

## FPListNodeDictionary::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 74 · prototype

```
const FSlateBrush * FPListNodeDictionary::GetOverlayBrush()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067148)

Комментарий исходника

```
Gets the overlay brush dynamically
```

<a id="sym-1067167"></a>

## FPListNodeDictionary::GetExpanderImage

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 79 · prototype

```
const FSlateBrush * FPListNodeDictionary::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067149)

Комментарий исходника

```
Delegate: Gets the image for the expander button
```

<a id="sym-1067168"></a>

## FPListNodeDictionary::GetExpanderVisibility

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 81 · prototype

```
EVisibility FPListNodeDictionary::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067150)

Комментарий исходника

```
Delegate: Gets the visibility of the expander arrow
```

<a id="sym-1067169"></a>

## FPListNodeDictionary::OnArrowClicked

Source/Editor/PListEditor/Private/PListNodeDictionary.h, строка 83 · prototype

```
FReply FPListNodeDictionary::OnArrowClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067151)

Комментарий исходника

```
Delegate: Handles when the arrow is clicked
```

<a id="sym-1067170"></a>

## FPListNodeFile::IsValid

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 21 · function

```
bool FPListNodeFile::IsValid()
```

AST · строки 21–32

```
24 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
26   Если (!Children[i]->IsValid())
28     Возвращает false
31 Возвращает true
```

<a id="sym-1067171"></a>

## FPListNodeFile::GetChildren

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 35 · function

```
TArray<TSharedPtr<IPListNode>> & FPListNodeFile::GetChildren()
```

Границы Ctags · строки 35–38

```
37 Возвращает Children
```

<a id="sym-1067172"></a>

## FPListNodeFile::AddChild

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 41 · function

```
void FPListNodeFile::AddChild(TSharedPtr<IPListNode> InChild)
```

Передаёт управление Children.Add с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Children.Add(InChild)
```

<a id="sym-1067173"></a>

## FPListNodeFile::GetType

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 47 · function

```
EPLNTypes FPListNodeFile::GetType()
```

AST · строки 47–50

```
49 Возвращает EPLNTypes::PLN_File
```

<a id="sym-1067174"></a>

## FPListNodeFile::UsesColumns

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 53 · function

```
bool FPListNodeFile::UsesColumns()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-1067175"></a>

## FPListNodeFile::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 59 · function

```
TSharedRef<ITableRow> FPListNodeFile::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 59–75

```
61 Возвращает SNew(STableRow<TSharedPtr<ITableRow> >, OwnerTable) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 1) [ SAssignNew(TextWidget, STextBlock) .Text(FText::Format(NSLOCTEXT("PListEditor", "FileAndNumKeyValuePairsFmt", "file [{0} key/value pairs]"), FText::AsNumber(GetNumPairs()))) ] ]
```

<a id="sym-1067176"></a>

## FPListNodeFile::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 78 · function

```
TSharedRef<SWidget> FPListNodeFile::GenerateWidgetForColumn(const FName & ColumnName,int32 InDepth,ITableRow * RowPtr)
```

AST · строки 78–81

```
80 Возвращает GenerateInvalidRow(NSLOCTEXT("PListNodeArray", "PListNodeFileArrayUsesColumns", "PListNodeFile does not use columns"))
```

<a id="sym-1067177"></a>

## FPListNodeFile::ToXML

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 84 · function

```
FString FPListNodeFile::ToXML(const int32 indent,bool)
```

AST · строки 84–102

```
87 Объявляет — FString Output;
88 Обновляет (Output += GenerateTabString(indent) + TEXT("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")) операцией += с LINE_TERMINATOR
89 Обновляет (Output += GenerateTabString(indent) + TEXT("<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">")) операцией += с LINE_TERMINATOR
90 Обновляет (Output += GenerateTabString(indent) + TEXT("<plist version=\"1.0\">")) операцией += с LINE_TERMINATOR
93 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
95   Обновляет Output операцией += с Children[i]->ToXML(indent + 1)
99 Операция — (Output += GenerateTabString(indent) + TEXT("</plist>"))
101 Возвращает Output
```

<a id="sym-1067178"></a>

## FPListNodeFile::Refresh

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 105 · function

```
void FPListNodeFile::Refresh()
```

AST · строки 105–118

```
108 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
110   Вызывает Children[i]->Refresh()
114 Если (TextWidget.IsValid())
116   Вызывает TextWidget->SetText(FText::Format(NSLOCTEXT("PListEditor", "FileAndNumKeyValuePairsFmt", "file [{0} key/value pairs]"), FText::AsNumber(GetNumPairs())))
```

<a id="sym-1067179"></a>

## FPListNodeFile::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 121 · function

```
int32 FPListNodeFile::GetNumPairs()
```

AST · строки 121–129

```
123 Объявляет — int32 Total = 0;
124 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
126   Обновляет Total операцией += с Children[i]->GetNumPairs()
128 Возвращает Total
```

<a id="sym-1067180"></a>

## FPListNodeFile::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 132 · function

```
void FPListNodeFile::OnFilterTextChanged(FString NewFilter)
```

AST · строки 132–139

```
135 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
137   Вызывает Children[i]->OnFilterTextChanged(NewFilter)
```

<a id="sym-1067181"></a>

## FPListNodeFile::SetIndex

Source/Editor/PListEditor/Private/PListNodeFile.cpp, строка 142 · function

```
void FPListNodeFile::SetIndex(int32)
```

AST · строки 142–145

```
143 Пустое тело функции.
```

<a id="sym-1067182"></a>

## FPListNodeFile::FPListNodeFile

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 22 · function

```
FPListNodeFile::FPListNodeFile(SPListEditorPanel * InEditorWidget)
```

AST · строки 22–24

```
23 Инициализирует — : IPListNode(InEditorWidget)
24 Пустое тело функции.
```

<a id="sym-1067183"></a>

## FPListNodeFile::IsValid

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 29 · prototype

```
bool FPListNodeFile::IsValid()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067170)

Комментарий исходника

```
Validation check
```

<a id="sym-1067184"></a>

## FPListNodeFile::GetChildren

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 32 · prototype

```
TArray<TSharedPtr<IPListNode>> & FPListNodeFile::GetChildren()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067171)

Комментарий исходника

```
Returns the array of children
```

<a id="sym-1067185"></a>

## FPListNodeFile::AddChild

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 35 · prototype

```
void FPListNodeFile::AddChild(TSharedPtr<IPListNode> InChild)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067172)

Комментарий исходника

```
Adds a child to the internal array of the class
```

<a id="sym-1067186"></a>

## FPListNodeFile::GetType

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 38 · prototype

```
EPLNTypes FPListNodeFile::GetType()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067173)

Комментарий исходника

```
Gets the type of the node via enum
```

<a id="sym-1067187"></a>

## FPListNodeFile::UsesColumns

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 41 · prototype

```
bool FPListNodeFile::UsesColumns()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067174)

Комментарий исходника

```
Determines whether the node needs to generate widgets for columns, or just use the whole row without columns
```

<a id="sym-1067188"></a>

## FPListNodeFile::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 44 · prototype

```
TSharedRef<ITableRow> FPListNodeFile::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067175)

Комментарий исходника

```
Generates a widget for a TableView row
```

<a id="sym-1067189"></a>

## FPListNodeFile::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 47 · prototype

```
TSharedRef<SWidget> FPListNodeFile::GenerateWidgetForColumn(const FName & ColumnName,int32 Depth,ITableRow * RowPtr)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067176)

Комментарий исходника

```
Generate a widget for the specified column name
```

<a id="sym-1067190"></a>

## FPListNodeFile::ToXML

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 50 · prototype

```
FString FPListNodeFile::ToXML(const int32 indent=0,bool bOutputKey=true)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067177)

Комментарий исходника

```
Gets an XML representation of the node's internals
```

<a id="sym-1067191"></a>

## FPListNodeFile::Refresh

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 53 · prototype

```
void FPListNodeFile::Refresh()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067178)

Комментарий исходника

```
Refreshes anything necessary in the node, such as a text used in information displaying
```

<a id="sym-1067192"></a>

## FPListNodeFile::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 56 · prototype

```
int32 FPListNodeFile::GetNumPairs()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067179)

Комментарий исходника

```
Calculate how many key/value pairs exist for this node.
```

<a id="sym-1067193"></a>

## FPListNodeFile::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 59 · prototype

```
void FPListNodeFile::OnFilterTextChanged(FString NewFilter)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067180)

Комментарий исходника

```
Called when the filter changes
```

<a id="sym-1067194"></a>

## FPListNodeFile::SetIndex

Source/Editor/PListEditor/Private/PListNodeFile.h, строка 62 · prototype

```
void FPListNodeFile::SetIndex(int32 NewIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067181)

Комментарий исходника

```
When parents are refreshed, they can set the index of their children for proper displaying
```

<a id="sym-1067195"></a>

## FPListNodeString::IsValid

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 24 · function

```
bool FPListNodeString::IsValid()
```

AST · строки 24–43

```
27 Если (bArrayMember)
29   Если (KeyString.Len() == 0)
31     Возвращает false
36 Если (ValueString.Len() == 0)
38   Возвращает false
42 Возвращает true
```

<a id="sym-1067196"></a>

## FPListNodeString::GetChildren

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 46 · function

```
TArray<TSharedPtr<IPListNode>> & FPListNodeString::GetChildren()
```

Границы Ctags · строки 46–51

```
49 Объявляет — static TArray<TSharedPtr<IPListNode> > Empty;
50 Возвращает Empty
```

<a id="sym-1067197"></a>

## FPListNodeString::AddChild

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 54 · function

```
void FPListNodeString::AddChild(TSharedPtr<IPListNode> InChild)
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-1067198"></a>

## FPListNodeString::GetType

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 60 · function

```
EPLNTypes FPListNodeString::GetType()
```

AST · строки 60–63

```
62 Возвращает EPLNTypes::PLN_String
```

<a id="sym-1067199"></a>

## FPListNodeString::UsesColumns

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 66 · function

```
bool FPListNodeString::UsesColumns()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-1067200"></a>

## FPListNodeString::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 72 · function

```
TSharedRef<ITableRow> FPListNodeString::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 72–75

```
74 Возвращает GenerateInvalidRow(OwnerTable, NSLOCTEXT("FPListNodeString", "ArrayUsesColumns", "FPListNodeString uses columns"))
```

<a id="sym-1067201"></a>

## FPListNodeString::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 78 · function

```
TSharedRef<SWidget> FPListNodeString::GenerateWidgetForColumn(const FName & ColumnName,int32 InDepth,ITableRow * RowPtr)
```

AST · строки 78–153

```
80 Если (ColumnName == "PListKeyColumn")
82   Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(SHorizontalBox) // Space item representing item expansion + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(20 * InDepth, 0)) ] // Editable key value + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(KeyStringTextBox, SEditableTextBox) .BackgroundColor(this, &FPListNodeString::GetKeyBackgroundColor) .ForegroundColor(this, &FPListNodeString::GetKeyForegroundColor) .Text(bArrayMember ? FText::FromString(FString::FromInt(ArrayIndex)) : FText::FromString(KeyString)) .OnTextChanged(this, &FPListNodeString::OnKeyStringChanged) .IsReadOnly(bArrayMember) ] // Spacer between type + SHorizontalBox::Slot() [ SNew(SSpacer) .Size(FVector2D(30, 0)) ] ]
116 Иначе
116   Если (ColumnName == "PListValueTypeColumn")
118     Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "stringValueTypeLabel", "string")) ]
127   Иначе
127     Если (ColumnName == "PListValueColumn")
129       Возвращает SNew(SBorder) .BorderImage_Static(&IPListNode::GetOverlayBrushDelegate, AsShared()) [ SNew(SHorizontalBox) // Editable "value" value + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ValueStringTextBox, SEditableTextBox) .BackgroundColor(this, &FPListNodeString::GetValueBackgroundColor) .ForegroundColor(this, &FPListNodeString::GetValueForegroundColor) .Text(FText::FromString(ValueString)) .OnTextChanged(this, &FPListNodeString::OnValueStringChanged) ] ]
149     Иначе
151       Возвращает SNew(STextBlock) .Text(NSLOCTEXT("PListEditor", "UnknownColumn", "Unknown Column"))
```

<a id="sym-1067202"></a>

## FPListNodeString::ToXML

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 156 · function

```
FString FPListNodeString::ToXML(const int32 indent,bool bOutputKey)
```

AST · строки 156–178

```
158 Объявляет — FString Output;
161 Если (bOutputKey)
163   Обновляет Output операцией += с GenerateTabString(indent)
164   Обновляет Output операцией += с TEXT("<key>")
165   Обновляет Output операцией += с KeyString
166   Обновляет Output операцией += с TEXT("</key>")
167   Обновляет Output операцией += с LINE_TERMINATOR
171 Обновляет Output операцией += с GenerateTabString(indent)
172 Обновляет Output операцией += с TEXT("<string>")
173 Обновляет Output операцией += с ValueString
174 Обновляет Output операцией += с TEXT("</string>")
175 Обновляет Output операцией += с LINE_TERMINATOR
177 Возвращает Output
```

<a id="sym-1067203"></a>

## FPListNodeString::Refresh

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 181 · function

```
void FPListNodeString::Refresh()
```

AST · строки 181–195

```
184 Если (bArrayMember)
186   Если (KeyStringTextBox.IsValid())
188     Вызывает KeyStringTextBox->SetText(FText::FromString(FString::FromInt(ArrayIndex)))
193 Записывает в bKeyValid значение IsKeyStringValid(KeyString)
194 Записывает в bValueValid значение IsValueStringValid(ValueString)
```

<a id="sym-1067204"></a>

## FPListNodeString::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 198 · function

```
int32 FPListNodeString::GetNumPairs()
```

AST · строки 198–201

```
200 Возвращает 1
```

<a id="sym-1067205"></a>

## FPListNodeString::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 204 · function

```
void FPListNodeString::OnFilterTextChanged(FString NewFilter)
```

AST · строки 204–236

```
207 Если (NewFilter.Len() == 0)
209   Записывает в bFiltered значение false
211 Иначе
214   Если (NewFilter.Len() > KeyString.Len() && NewFilter.Len() > ValueString.Len() && NewFilter.Len() > 6)
218     Записывает в bFiltered значение false
220   Иначе
222     Объявляет — FString FilterTextLower = NewFilter.ToLower();
223     Объявляет — FString StringText = TEXT("string");
224     Если ( (KeyString.Len() && FCString::Strstr(KeyString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) || (StringText.Len() && FCString::Strstr(StringText.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) || (ValueString.Len() && FCString::Strstr(ValueString.ToLower().GetCharArray().GetData(), FilterTextLower.GetCharArray().GetData()) ) )
228       Записывает в bFiltered значение true
230     Иначе
232       Записывает в bFiltered значение false
```

<a id="sym-1067206"></a>

## FPListNodeString::SetIndex

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 239 · function

```
void FPListNodeString::SetIndex(int32 NewIndex)
```

AST · строки 239–243

```
241 Вызывает check(NewIndex >= -1)
242 Записывает в ArrayIndex значение NewIndex
```

<a id="sym-1067207"></a>

## FPListNodeString::SetKey

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 246 · function

```
void FPListNodeString::SetKey(FString NewString)
```

AST · строки 246–258

```
249 Записывает в KeyString значение NewString
250 Если (KeyStringTextBox.IsValid())
252   Вызывает KeyStringTextBox->SetText(FText::FromString(NewString))
256 Вызывает check(EditorWidget)
257 Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067208"></a>

## FPListNodeString::SetValue

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 261 · function

```
void FPListNodeString::SetValue(FString NewValue)
```

AST · строки 261–273

```
264 Записывает в ValueString значение NewValue
265 Если (ValueStringTextBox.IsValid())
267   Вызывает ValueStringTextBox->SetText(FText::FromString(ValueString))
271 Вызывает check(EditorWidget)
272 Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067209"></a>

## FPListNodeString::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 276 · function

```
void FPListNodeString::SetArrayMember(bool bNewArrayMember)
```

Выполняет присваивание bArrayMember из bNewArrayMember. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–281

```
280 Записывает в bArrayMember значение bNewArrayMember
```

<a id="sym-1067210"></a>

## FPListNodeString::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 284 · function

```
const FSlateBrush * FPListNodeString::GetOverlayBrush()
```

AST · строки 284–294

```
286 Если (bFiltered)
288   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.FilteredColor") )
290 Иначе
292   Возвращает FAppStyle::GetBrush( TEXT("PListEditor.NoOverlayColor") )
```

<a id="sym-1067211"></a>

## FPListNodeString::OnKeyStringChanged

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 297 · function

```
void FPListNodeString::OnKeyStringChanged(const FText & NewString)
```

AST · строки 297–309

```
299 Если (KeyString != NewString.ToString())
301   Записывает в KeyString значение NewString.ToString()
303   Вызывает check(KeyStringTextBox.IsValid())
304   Записывает в bKeyValid значение IsKeyStringValid(KeyString)
306   Вызывает check(EditorWidget)
307   Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067212"></a>

## FPListNodeString::OnValueStringChanged

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 312 · function

```
void FPListNodeString::OnValueStringChanged(const FText & NewString)
```

AST · строки 312–324

```
314 Если (ValueString != NewString.ToString())
316   Записывает в ValueString значение NewString.ToString()
318   Вызывает check(ValueStringTextBox.IsValid())
319   Записывает в bValueValid значение IsValueStringValid(ValueString)
321   Вызывает check(EditorWidget)
322   Вызывает EditorWidget->MarkDirty()
```

<a id="sym-1067213"></a>

## FPListNodeString::GetKeyBackgroundColor

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 327 · function

```
FSlateColor FPListNodeString::GetKeyBackgroundColor() const
```

AST · строки 327–342

```
329 Если (bArrayMember)
331   Возвращает FLinearColor::White
334 Если (!bKeyValid)
336   Возвращает FAppStyle::GetColor("ErrorReporting.BackgroundColor")
338 Иначе
340   Возвращает FLinearColor::White
```

<a id="sym-1067214"></a>

## FPListNodeString::GetKeyForegroundColor

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 345 · function

```
FSlateColor FPListNodeString::GetKeyForegroundColor() const
```

AST · строки 345–363

```
347 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
349 Если (bArrayMember)
351   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
354 Если (!bKeyValid)
356   Объявляет — static const FName ForegroundColor("ErrorReporting.ForegroundColor");
357   Возвращает FAppStyle::GetColor(ForegroundColor)
359 Иначе
361   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
```

<a id="sym-1067215"></a>

## FPListNodeString::GetValueBackgroundColor

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 367 · function

```
FSlateColor FPListNodeString::GetValueBackgroundColor() const
```

AST · строки 367–378

```
369 Если (!bValueValid)
371   Объявляет — static const FName BackgroundColor("ErrorReporting.BackgroundColor");
372   Возвращает FAppStyle::GetColor(BackgroundColor)
374 Иначе
376   Возвращает FLinearColor::White
```

<a id="sym-1067216"></a>

## FPListNodeString::GetValueForegroundColor

Source/Editor/PListEditor/Private/PListNodeString.cpp, строка 381 · function

```
FSlateColor FPListNodeString::GetValueForegroundColor() const
```

AST · строки 381–393

```
383 Если (!bValueValid)
385   Объявляет — static const FName ForegroundColor("ErrorReporting.ForegroundColor");
386   Возвращает FAppStyle::GetSlateColor(ForegroundColor)
388 Иначе
390   Объявляет — static const FName InvertedForegroundName("InvertedForeground");
391   Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
```

<a id="sym-1067217"></a>

## FPListNodeString::FPListNodeString

Source/Editor/PListEditor/Private/PListNodeString.h, строка 25 · function

```
FPListNodeString::FPListNodeString(SPListEditorPanel * InEditorWidget)
```

AST · строки 25–27

```
26 Инициализирует — : IPListNode(InEditorWidget), ArrayIndex(-1), bFiltered(false), bArrayMember(false), bKeyValid(false), bValueValid(false)
27 Пустое тело функции.
```

<a id="sym-1067218"></a>

## FPListNodeString::IsValid

Source/Editor/PListEditor/Private/PListNodeString.h, строка 32 · prototype

```
bool FPListNodeString::IsValid()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067195)

Комментарий исходника

```
Validation check
```

<a id="sym-1067219"></a>

## FPListNodeString::GetChildren

Source/Editor/PListEditor/Private/PListNodeString.h, строка 35 · prototype

```
TArray<TSharedPtr<IPListNode>> & FPListNodeString::GetChildren()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067196)

Комментарий исходника

```
Returns the array of children
```

<a id="sym-1067220"></a>

## FPListNodeString::AddChild

Source/Editor/PListEditor/Private/PListNodeString.h, строка 38 · prototype

```
void FPListNodeString::AddChild(TSharedPtr<IPListNode> InChild)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067197)

Комментарий исходника

```
Adds a child to the internal array of the class
```

<a id="sym-1067221"></a>

## FPListNodeString::GetType

Source/Editor/PListEditor/Private/PListNodeString.h, строка 41 · prototype

```
EPLNTypes FPListNodeString::GetType()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067198)

Комментарий исходника

```
Gets the type of the node via enum
```

<a id="sym-1067222"></a>

## FPListNodeString::UsesColumns

Source/Editor/PListEditor/Private/PListNodeString.h, строка 44 · prototype

```
bool FPListNodeString::UsesColumns()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067199)

Комментарий исходника

```
Determines whether the node needs to generate widgets for columns, or just use the whole row without columns
```

<a id="sym-1067223"></a>

## FPListNodeString::GenerateWidget

Source/Editor/PListEditor/Private/PListNodeString.h, строка 47 · prototype

```
TSharedRef<ITableRow> FPListNodeString::GenerateWidget(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067200)

Комментарий исходника

```
Generates a widget for a TableView row
```

<a id="sym-1067224"></a>

## FPListNodeString::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/PListNodeString.h, строка 50 · prototype

```
TSharedRef<SWidget> FPListNodeString::GenerateWidgetForColumn(const FName & ColumnName,int32 Depth,ITableRow * RowPtr)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067201)

Комментарий исходника

```
Generate a widget for the specified column name
```

<a id="sym-1067225"></a>

## FPListNodeString::ToXML

Source/Editor/PListEditor/Private/PListNodeString.h, строка 53 · prototype

```
FString FPListNodeString::ToXML(const int32 indent=0,bool bOutputKey=true)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067202)

Комментарий исходника

```
Gets an XML representation of the node's internals
```

<a id="sym-1067226"></a>

## FPListNodeString::Refresh

Source/Editor/PListEditor/Private/PListNodeString.h, строка 56 · prototype

```
void FPListNodeString::Refresh()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067203)

Комментарий исходника

```
Refreshes anything necessary in the node, such as a text used in information displaying
```

<a id="sym-1067227"></a>

## FPListNodeString::GetNumPairs

Source/Editor/PListEditor/Private/PListNodeString.h, строка 59 · prototype

```
int32 FPListNodeString::GetNumPairs()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067204)

Комментарий исходника

```
Calculate how many key/value pairs exist for this node.
```

<a id="sym-1067228"></a>

## FPListNodeString::OnFilterTextChanged

Source/Editor/PListEditor/Private/PListNodeString.h, строка 62 · prototype

```
void FPListNodeString::OnFilterTextChanged(FString NewFilter)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067205)

Комментарий исходника

```
Called when the filter changes
```

<a id="sym-1067229"></a>

## FPListNodeString::SetIndex

Source/Editor/PListEditor/Private/PListNodeString.h, строка 65 · prototype

```
void FPListNodeString::SetIndex(int32 NewIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067206)

Комментарий исходника

```
When parents are refreshed, they can set the index of their children for proper displaying
```

<a id="sym-1067230"></a>

## FPListNodeString::GetOverlayBrush

Source/Editor/PListEditor/Private/PListNodeString.h, строка 70 · prototype

```
const FSlateBrush * FPListNodeString::GetOverlayBrush()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067210)

Комментарий исходника

```
Gets the brush to use based on filter status
```

<a id="sym-1067231"></a>

## FPListNodeString::SetKey

Source/Editor/PListEditor/Private/PListNodeString.h, строка 72 · prototype

```
void FPListNodeString::SetKey(FString NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067207)

Комментарий исходника

```
Sets the KeyString of the node, needed for telling children to set their keys
```

<a id="sym-1067232"></a>

## FPListNodeString::SetValue

Source/Editor/PListEditor/Private/PListNodeString.h, строка 74 · prototype

```
void FPListNodeString::SetValue(FString NewValue)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067208)

Комментарий исходника

```
Sets the value of the boolean
```

<a id="sym-1067233"></a>

## FPListNodeString::SetArrayMember

Source/Editor/PListEditor/Private/PListNodeString.h, строка 76 · prototype

```
void FPListNodeString::SetArrayMember(bool bArrayMember)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067209)

Комментарий исходника

```
Sets a flag denoting whether the element is in an array
```

<a id="sym-1067234"></a>

## FPListNodeString::OnKeyStringChanged

Source/Editor/PListEditor/Private/PListNodeString.h, строка 81 · prototype

```
void FPListNodeString::OnKeyStringChanged(const FText & NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067211)

Комментарий исходника

```
Delegate: When key string changes
```

<a id="sym-1067235"></a>

## FPListNodeString::OnValueStringChanged

Source/Editor/PListEditor/Private/PListNodeString.h, строка 83 · prototype

```
void FPListNodeString::OnValueStringChanged(const FText & NewString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067212)

Комментарий исходника

```
Delegate: When the value changes
```

<a id="sym-1067236"></a>

## FPListNodeString::GetKeyBackgroundColor

Source/Editor/PListEditor/Private/PListNodeString.h, строка 85 · prototype

```
FSlateColor FPListNodeString::GetKeyBackgroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067213)

Комментарий исходника

```
Delegate: Changes the color of the key string text box based on validity
```

<a id="sym-1067237"></a>

## FPListNodeString::GetKeyForegroundColor

Source/Editor/PListEditor/Private/PListNodeString.h, строка 87 · prototype

```
FSlateColor FPListNodeString::GetKeyForegroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067214)

Комментарий исходника

```
Delegate: Changes the color of the key string text box based on validity
```

<a id="sym-1067238"></a>

## FPListNodeString::GetValueBackgroundColor

Source/Editor/PListEditor/Private/PListNodeString.h, строка 89 · prototype

```
FSlateColor FPListNodeString::GetValueBackgroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067215)

Комментарий исходника

```
Delegate: Changes the color of the value string text box based on validity
```

<a id="sym-1067239"></a>

## FPListNodeString::GetValueForegroundColor

Source/Editor/PListEditor/Private/PListNodeString.h, строка 91 · prototype

```
FSlateColor FPListNodeString::GetValueForegroundColor() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067216)

Комментарий исходника

```
Delegate: Changes the color of the value string text box based on validity
```

<a id="sym-1067240"></a>

## SPListEditorPanel::Construct

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 55 · function

```
void SPListEditorPanel::Construct(const FArguments & InArgs)
```

AST · строки 55–259

```
58 Объявляет — FString LoadedFileName = LOCTEXT("PListNoFileLoaded", "No File Loaded").ToString();
59 Записывает в bFileLoaded значение false
60 Записывает в InOutLastPath значение FPaths::ProjectDir() + TEXT("Build/IOS/")
61 Записывает в bPromptSave значение true
62 Записывает в bNewFile значение false
63 Записывает в bDirty значение false
64 Записывает в bPromptDelete значение true
65 Записывает в FramesToSkip значение 0
67 Операция — ChildSlot .Padding(1) [ SNew(SOverlay) // Main Content + SOverlay::Slot() [ SNew(SBorder) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("PListEditor.HeaderRow.Background") ) .Content() [ SNew(SVerticalBox) // Add/New/etc buttons +SVerticalBox::Slot() .Padding(2) [ SNew(SHorizontalBox) // File Menu +SHorizontalBox::Slot() .Padding(0, 0, 2, 0) .AutoWidth() [ SNew(SExpandableArea) .InitiallyCollapsed(true) .AreaTitle(LOCTEXT("PListMenuTitle", "File")) .BodyContent() [ SNew(SHorizontalBox) // New Button +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("PListNew", "New")) .ToolTipText(LOCTEXT("PListNewToolTip", "Create a new plist file")) .OnClicked(this, &SPListEditorPanel::OnNewClicked) ] // Open Button +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("PListOpen", "Open...")) .ToolTipText(LOCTEXT("PListOpenToolTip", "Open an existing plist file")) .OnClicked(this, &SPListEditorPanel::OnOpenClicked) ] // Save Button +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("PListSave", "Save")) .ToolTipText(LOCTEXT("PListSaveToolTip", "Save current working plist")) .OnClicked(this, &SPListEditorPanel::OnSaveClicked) ] // Save As Button +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("PListSaveAs", "Save As...")) .ToolTipText(LOCTEXT("PListSaveAsToolTip", "Save current working plist with a specified filename")) .OnClicked(this, &SPListEditorPanel::OnSaveAsClicked) ] ] ] // Text to display opened file name +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) [ SAssignNew(FileNameWidget, SEditableText) .Text(FText::FromString(LoadedFileName)) .IsReadOnly(true) ] ] // Rows for any extra buttons + SVerticalBox::Slot() .Padding(10, 2) [ SNew(SHorizontalBox) // Note: Removed this button in lieu of performing most actions with right-clicking //// RemoveSelectedRows button //+SHorizontalBox::Slot() //.Padding(0, 0, 10, 0) //.AutoWidth() //.HAlign(HAlign_Left) //[ // SAssignNew(RemoveSelectedButton, SButton) // .Text(LOCTEXT("PListRemoveSelected", "Remove Selected Rows")) // .ToolTipText(LOCTEXT("PListRemoveSelectedToolTip", "Removes the selected rows from the plist below")) // .OnClicked(this, &SPListEditorPanel::OnDeleteSelectedClicked) // .IsEnabled(false) //] // Search Bar +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchBox, SSearchBox) .IsEnabled(this, &SPListEditorPanel::IsSearchBarEnabled) .OnTextChanged(this, &SPListEditorPanel::OnFilterTextChanged) ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ // Add a ListView for plist members SAssignNew(InternalTree, STreeView<TSharedPtr<IPListNode> >) .TreeItemsSource(&PListNodes) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SPListEditorPanel::OnContextMenuOpen) .OnGetChildren(this, &SPListEditorPanel::OnGetChildren) .OnGenerateRow(this, &SPListEditorPanel::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FName(TEXT("PListKeyColumn"))) .FillWidth(0.5f) .HeaderContentPadding(FMargin(6)) [ SNew(STextBlock) .Text(LOCTEXT("PListKeySectionTitle", "Key")) ] + SHeaderRow::Column(FName(TEXT("PListValueTypeColumn"))) .FillWidth(0.1f) .HeaderContentPadding(FMargin(6)) [ SNew(STextBlock) .Text(LOCTEXT("PListValueTypeSectionTitle", "Value Type")) ] + SHeaderRow::Column(FName(TEXT("PListValueColumn"))) .FillWidth(0.4f) .HeaderContentPadding(FMargin(6)) [ SNew(STextBlock) .Text(LOCTEXT("PListValueSectionTitle", "Value")) ] ) ] ] ] // Notifications + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(15) [ SAssignNew(NotificationListPtr, SNotificationList) .Visibility(EVisibility::HitTestInvisible) ] ]
253 Объявляет — FString DefaultFile = FString(FApp::GetProjectName()) + TEXT("-Info.plist");
254 Обновляет InOutLastPath операцией += с DefaultFile
255 Вызывает OpenFile(InOutLastPath)
258 Вызывает BindCommands()
```

<a id="sym-1067241"></a>

## SPListEditorPanel::BindCommands

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 262 · function

```
void SPListEditorPanel::BindCommands()
```

AST · строки 262–316

```
264 Объявляет — const FPListEditorCommands& Commands = FPListEditorCommands::Get();
266 Вызывает UICommandList->MapAction( Commands.NewCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnNew))
270 Вызывает UICommandList->MapAction( Commands.OpenCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnOpen))
274 Вызывает UICommandList->MapAction( Commands.SaveCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnSave))
278 Вызывает UICommandList->MapAction( Commands.SaveAsCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnSaveAs))
282 Вызывает UICommandList->MapAction( Commands.DeleteSelectedCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnDeleteSelected), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineDeleteSelectedContext))
287 Вызывает UICommandList->MapAction( Commands.MoveUpCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnMoveUp), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineMoveUpContext))
292 Вызывает UICommandList->MapAction( Commands.MoveDownCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnMoveDown), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineMoveDownContext))
297 Вызывает UICommandList->MapAction( Commands.AddDictionaryCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnAddDictionary), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineAddDictionaryContext))
302 Вызывает UICommandList->MapAction( Commands.AddArrayCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnAddArray), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineAddArrayContext))
307 Вызывает UICommandList->MapAction( Commands.AddStringCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnAddString), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineAddStringContext))
312 Вызывает UICommandList->MapAction( Commands.AddBooleanCommand, FExecuteAction::CreateSP(this, &SPListEditorPanel::OnAddBoolean), FCanExecuteAction::CreateSP(this, &SPListEditorPanel::DetermineAddBooleanContext))
```

<a id="sym-1067242"></a>

## SPListNodeRow::SLATE_BEGIN_ARGS

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 322 · function

```
SPListNodeRow::SLATE_BEGIN_ARGS(SPListNodeRow)
```

AST · строки 322–323

```
323 Пустое тело функции.
```

<a id="sym-1067243"></a>

## SPListNodeRow::SLATE_END_ARGS

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 325 · function

```
SPListNodeRow::SLATE_END_ARGS()
```

Границы Ctags · строки 325–332

```
329 Записывает в Item значение InItem
331 Вызывает SMultiColumnTableRow<TSharedPtr<IPListNode> >::Construct( FSuperRowType::FArguments(), InOwnerTable )
```

<a id="sym-1067244"></a>

## SPListNodeRow::GenerateWidgetForColumn

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 334 · function

```
TSharedRef<SWidget> SPListNodeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 334–338

```
336 Возвращает Item->GenerateWidgetForColumn(ColumnName, Item->GetDepth(), this)
```

<a id="sym-1067245"></a>

## SPListEditorPanel::OnGenerateRow

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 345 · function

```
TSharedRef<ITableRow> SPListEditorPanel::OnGenerateRow(TSharedPtr<IPListNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 345–357

```
348 Если (InItem->UsesColumns())
350   Возвращает SNew(SPListNodeRow, OwnerTable, InItem)
353 Иначе
355   Возвращает InItem->GenerateWidget(OwnerTable)
```

<a id="sym-1067246"></a>

## SPListEditorPanel::OnGetChildren

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 360 · function

```
void SPListEditorPanel::OnGetChildren(TSharedPtr<IPListNode> InItem,TArray<TSharedPtr<IPListNode>> & OutItems)
```

AST · строки 360–363

```
362 Записывает в OutItems значение InItem->GetChildren()
```

<a id="sym-1067247"></a>

## RecursivelyBuildTree

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 366 · function

```
bool RecursivelyBuildTree(SPListEditorPanel * EditorPtr,TSharedPtr<IPListNode> ParentNode,const FXmlNode * XmlNode,FString & OutError,int32 ParentDepth,bool bFillingArray=false)
```

AST · строки 366–735

```
369 Если (XmlNode == nullptr)
371   Возвращает true
381 Объявляет — FString NodeName = XmlNode->GetTag();
382 Записывает в NodeName значение NodeName.ToLower()
385 Если (NodeName == TEXT("dict"))
388   Объявляет — TSharedPtr<FPListNodeDictionary> DictNode = TSharedPtr<FPListNodeDictionary>(new FPListNodeDictionary(EditorPtr));
391   Вызывает DictNode->SetArrayMember(bFillingArray)
394   Вызывает DictNode->SetDepth(ParentDepth + 1)
397   Если (!RecursivelyBuildTree(EditorPtr, DictNode, XmlNode->GetFirstChildNode(), OutError, ParentDepth + 1))
399     Возвращает false
403   Вызывает ParentNode->AddChild(DictNode)
406   Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth, bFillingArray))
408     Возвращает false
411   Возвращает true
415 Иначе
415   Если (NodeName == TEXT("key"))
418     Объявляет — FString Key = XmlNode->GetContent();
421     Если (!Key.Len())
423       Записывает в OutError значение LOCTEXT("PListXMLErrorMissingKeyString", "Error while parsing plist: Key found without a string").ToString()
424       Возвращает false
428     Записывает в XmlNode значение XmlNode->GetNextNode()
431     Если (XmlNode == nullptr)
433       Записывает в OutError значение LOCTEXT("PListXMLErrorMissingKeyValue", "Error while parsing plist: Got a key without an associated value").ToString()
434       Возвращает false
438     Записывает в NodeName значение XmlNode->GetTag()
439     Записывает в NodeName значение NodeName.ToLower()
442     Если (NodeName == TEXT("array"))
445       Объявляет — TSharedPtr<FPListNodeArray> ArrayNode = TSharedPtr<FPListNodeArray>(new FPListNodeArray(EditorPtr));
448       Вызывает ArrayNode->SetDepth(ParentDepth + 1)
451       Вызывает ArrayNode->SetKey(Key)
454       Если (!RecursivelyBuildTree(EditorPtr, ArrayNode, XmlNode->GetFirstChildNode(), OutError, ParentDepth + 1, true))
456         Возвращает false
460       Вызывает ParentNode->AddChild(ArrayNode)
463       Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth))
465         Возвращает false
468       Возвращает true
472     Иначе
472       Если (NodeName == TEXT("string"))
475         Объявляет — TSharedPtr<FPListNodeString> StringNode = TSharedPtr<FPListNodeString>(new FPListNodeString(EditorPtr));
478         Вызывает StringNode->SetDepth(ParentDepth + 1)
481         Вызывает StringNode->SetKey(Key)
484         Объявляет — FString Value = XmlNode->GetContent();
485         Если (Value.Len() == 0)
487           Записывает в OutError значение LOCTEXT("PListXMLErrorNullValueString", "Error while parsing plist: Value found is null (empty string)").ToString()
488           Возвращает false
492         Вызывает StringNode->SetValue(Value)
495         Вызывает ParentNode->AddChild(StringNode)
498         Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth))
500           Возвращает false
503         Возвращает true
507       Иначе
507         Если (NodeName == TEXT("true"))
510           Объявляет — TSharedPtr<FPListNodeBoolean> BooleanNode = TSharedPtr<FPListNodeBoolean>(new FPListNodeBoolean(EditorPtr));
513           Вызывает BooleanNode->SetDepth(ParentDepth + 1)
516           Вызывает BooleanNode->SetKey(Key)
519           Вызывает BooleanNode->SetValue(true)
522           Вызывает ParentNode->AddChild(BooleanNode)
525           Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth))
527             Возвращает false
530           Возвращает true
534         Иначе
534           Если (NodeName == TEXT("false"))
537             Объявляет — TSharedPtr<FPListNodeBoolean> BooleanNode = TSharedPtr<FPListNodeBoolean>(new FPListNodeBoolean(EditorPtr));
540             Вызывает BooleanNode->SetDepth(ParentDepth + 1)
543             Вызывает BooleanNode->SetKey(Key)
546             Вызывает BooleanNode->SetValue(false)
549             Вызывает ParentNode->AddChild(BooleanNode)
552             Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth))
554               Возвращает false
557             Возвращает true
561           Иначе
563             Записывает в OutError значение LOCTEXT("PListXMLErrorUnexpectedTag", "Error while parsing plist: Got unexpected XML tag").ToString()
564             Обновляет OutError операцией += с FString::Printf(TEXT(" (%s)"), NodeName.GetCharArray().GetData())
565             Возвращает false
570   Иначе
570     Если (NodeName == TEXT("array"))
572       Если (bFillingArray)
575         Объявляет — TSharedPtr<FPListNodeArray> ArrayNode = TSharedPtr<FPListNodeArray>(new FPListNodeArray(EditorPtr));
578         Вызывает ArrayNode->SetDepth(ParentDepth + 1)
581         Вызывает ArrayNode->SetKey(TEXT("FIXME"))
582         Вызывает ArrayNode->SetArrayMember(true)
585         Если (!RecursivelyBuildTree(EditorPtr, ArrayNode, XmlNode->GetFirstChildNode(), OutError, ParentDepth + 1, true))
587           Возвращает false
591         Вызывает ParentNode->AddChild(ArrayNode)
594         Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth, true))
596           Возвращает false
599         Возвращает true
601       Иначе
604         Записывает в OutError значение LOCTEXT("PListXMLErrorUnexpectedArray", "Error while parsing plist: Got unexpected array tag without preceeding key").ToString()
605         Возвращает false
610     Иначе
610       Если (NodeName == TEXT("string"))
612         Если (bFillingArray)
615           Объявляет — TSharedPtr<FPListNodeString> StringNode = TSharedPtr<FPListNodeString>(new FPListNodeString(EditorPtr));
618           Вызывает StringNode->SetDepth(ParentDepth + 1)
621           Вызывает StringNode->SetKey(TEXT("NOKEY"))
622           Вызывает StringNode->SetArrayMember(true)
625           Объявляет — FString Value = XmlNode->GetContent();
626           Если (Value.Len() == 0)
628             Записывает в OutError значение LOCTEXT("PListXMLErrorNullValueString", "Error while parsing plist: Value found is null (empty string)").ToString()
629             Возвращает false
633           Вызывает StringNode->SetValue(Value)
636           Вызывает ParentNode->AddChild(StringNode)
639           Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth, true))
641             Возвращает false
644           Возвращает true
646         Иначе
649           Записывает в OutError значение LOCTEXT("PListXMLErrorUnexpectedString", "Error while parsing plist: Got unexpected string tag without preceeding key").ToString()
650           Возвращает false
655       Иначе
655         Если (NodeName == TEXT("true"))
657           Если (bFillingArray)
660             Объявляет — TSharedPtr<FPListNodeBoolean> BooleanNode = TSharedPtr<FPListNodeBoolean>(new FPListNodeBoolean(EditorPtr));
663             Вызывает BooleanNode->SetDepth(ParentDepth + 1)
666             Вызывает BooleanNode->SetKey(TEXT("NOKEY"))
667             Вызывает BooleanNode->SetArrayMember(true)
670             Вызывает BooleanNode->SetValue(true)
673             Вызывает ParentNode->AddChild(BooleanNode)
676             Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth, true))
678               Возвращает false
681             Возвращает true
683           Иначе
686             Записывает в OutError значение LOCTEXT("PListXMLErrorUnexpectedTrue", "Error while parsing plist: Got unexpected true tag without preceeding key").ToString()
687             Возвращает false
692         Иначе
692           Если (NodeName == TEXT("false"))
694             Если (bFillingArray)
697               Объявляет — TSharedPtr<FPListNodeBoolean> BooleanNode = TSharedPtr<FPListNodeBoolean>(new FPListNodeBoolean(EditorPtr));
700               Вызывает BooleanNode->SetDepth(ParentDepth + 1)
703               Вызывает BooleanNode->SetKey(TEXT("NOKEY"))
704               Вызывает BooleanNode->SetArrayMember(true)
707               Вызывает BooleanNode->SetValue(false)
710               Вызывает ParentNode->AddChild(BooleanNode)
713               Если (!RecursivelyBuildTree(EditorPtr, ParentNode, XmlNode->GetNextNode(), OutError, ParentDepth + 1, true))
715                 Возвращает false
718               Возвращает true
720             Иначе
723               Записывает в OutError значение LOCTEXT("PListXMLErrorUnexpectedFalse", "Error while parsing plist: Got unexpected false tag without preceeding key").ToString()
724               Возвращает false
729           Иначе
731             Записывает в OutError значение LOCTEXT("PListXMLErrorUnexpectedTag", "Error while parsing plist: Got unexpected XML tag").ToString()
732             Обновляет OutError операцией += с FString::Printf(TEXT(" (%s)"), NodeName.GetCharArray().GetData())
733             Возвращает false
```

<a id="sym-1067248"></a>

## SPListEditorPanel::ParseXmlTree

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 738 · function

```
bool SPListEditorPanel::ParseXmlTree(FXmlFile & Doc,FString & OutError)
```

AST · строки 738–788

```
741 Если (!Doc.IsValid())
743   Записывает в OutError значение Doc.GetLastError()
744   Возвращает false
748 Вызывает PListNodes.Empty()
751 Объявляет — TSharedPtr<FPListNodeFile> FileNode = TSharedPtr<FPListNodeFile>(new FPListNodeFile(this));
754 Вызывает FileNode->SetDepth(0)
757 Объявляет — const FXmlNode* XmlRoot = Doc.GetRootNode();
758 Если (!XmlRoot)
760   Возвращает false
762 Объявляет — FString RootName = XmlRoot->GetTag();
763 Если (RootName != TEXT("plist"))
765   Возвращает false
767 Записывает в XmlRoot значение XmlRoot->GetFirstChildNode()
770 Объявляет — FString ErrorMessage;
771 Объявляет — bool bSuccess = RecursivelyBuildTree(this, FileNode, XmlRoot, ErrorMessage, 0);
774 Если (!bSuccess)
776   Записывает в OutError значение ErrorMessage
777   Возвращает false
781 Вызывает PListNodes.Add(FileNode)
784 Вызывает FileNode->Refresh()
787 Возвращает true
```

<a id="sym-1067249"></a>

## SPListEditorPanel::OnTabClose

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 791 · function

```
bool SPListEditorPanel::OnTabClose()
```

AST · строки 791–807

```
794 Если (!bNewFile && !bFileLoaded)
796   Возвращает true
800 Если (!bDirty)
802   Возвращает true
806 Возвращает PromptSave()
```

<a id="sym-1067250"></a>

## SPListEditorPanel::OnNew

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 810 · function

```
void SPListEditorPanel::OnNew()
```

Передаёт управление OnNewClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 810–813

```
812 Вызывает OnNewClicked()
```

<a id="sym-1067251"></a>

## SPListEditorPanel::OnNewClicked

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 816 · function

```
FReply SPListEditorPanel::OnNewClicked()
```

AST · строки 816–848

```
819 Если (bDirty)
821   Если (!PromptSave())
823     Возвращает FReply::Handled()
828 Вызывает PListNodes.Empty()
831 Объявляет — TSharedPtr<FPListNodeFile> FileNode = TSharedPtr<FPListNodeFile>(new FPListNodeFile(this));
832 Вызывает FileNode->SetDepth(0)
833 Вызывает FileNode->Refresh()
834 Вызывает PListNodes.Add(FileNode)
837 Вызывает InternalTree->RequestTreeRefresh()
840 Записывает в InOutLastPath значение FPaths::ProjectDir() + TEXT("Build/IOS/UnnamedPList")
841 Записывает в bFileLoaded значение false
842 Записывает в bPromptSave значение false
843 Записывает в bNewFile значение true
844 Записывает в bPromptDelete значение true
845 Вызывает MarkDirty()
847 Возвращает FReply::Handled()
```

<a id="sym-1067252"></a>

## SPListEditorPanel::OpenFile

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 851 · function

```
bool SPListEditorPanel::OpenFile(FString FilePath)
```

AST · строки 851–920

```
854 Записывает в InOutLastPath значение FilePath
857 Объявляет — FXmlFile Doc;
858 Объявляет — bool bLoadResult = Doc.LoadFile(FilePath);
860 Объявляет — FString OutError;
861 Если ( !bLoadResult )
864   Записывает в FilePath значение FilePath.Replace(*(FString(FApp::GetProjectName()) + TEXT("-")), TEXT(""))
865   Записывает в bLoadResult значение Doc.LoadFile(FilePath)
868 Если ( !bLoadResult || !ParseXmlTree(Doc, OutError) )
870   Вызывает DisplayNotification( LOCTEXT("PListLoadFail", "Load Failed"), NTF_Fail )
872   Объявляет — FFormatNamedArguments Arguments;
873   Вызывает Arguments.Add(TEXT("Filepath"), FText::FromString( InOutLastPath ))
874   Вызывает Arguments.Add(TEXT("ErrorDetails"), FText::FromString( OutError ))
875   Объявляет — FText ErrorMessageFormatting = LOCTEXT("PListXMLLoadErrorFormatting", "Failed to Load PList File: {Filepath}\n\n{ErrorDetails}");
876   Объявляет — FText ErrorMessage = FText::Format( ErrorMessageFormatting, Arguments );
878   Объявляет — FText ErrorTitle = LOCTEXT("PListLoadFailDialogCaption", "Error");
881   Вызывает FMessageDialog::Open( EAppMsgType::Ok, ErrorMessage, ErrorTitle )
882   Возвращает false
884 Иначе
887   Вызывает FileNameWidget->SetText(FText::FromString(InOutLastPath))
888   Записывает в bFileLoaded значение true
889   Записывает в bPromptSave значение true
890   Записывает в bNewFile значение false
891   Записывает в bPromptDelete значение true
894   Объявляет — class TreeExpander { public: void ExpandRecursively(TSharedPtr<STreeView<TSharedPtr<IPListNode> > > TreeWidget, TSharedPtr<IPListNode> In) { if(In.Get()) { TreeWidget->SetItemExpansion(In, true); auto Children = In->GetChildren(); for(int32 i = 0; i < Children.Num(); ++i) { ExpandRecursively(TreeWidget, Children[i]); } } } } TreeExpander;
910   Вызывает TreeExpander.ExpandRecursively(InternalTree, PListNodes[0])
913   Вызывает InternalTree->RequestTreeRefresh()
916   Вызывает DisplayNotification(LOCTEXT("PListLoadSuccess", "Load Successful"), NTF_Success)
917   Вызывает ClearDirty()
918   Возвращает true
```

<a id="sym-1067253"></a>

## SPListEditorPanel::OpenFile::TreeExpander::ExpandRecursively

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 897 · function

```
void SPListEditorPanel::OpenFile::TreeExpander::ExpandRecursively(TSharedPtr<STreeView<TSharedPtr<IPListNode>>> TreeWidget,TSharedPtr<IPListNode> In)
```

AST · строки 897–908

```
899 Если (In.Get())
901   Вызывает TreeWidget->SetItemExpansion(In, true)
902   Объявляет — auto Children = In->GetChildren();
903   Цикл — for(int32 i = 0; i < Children.Num(); ++i)
905     Вызывает ExpandRecursively(TreeWidget, Children[i])
```

<a id="sym-1067254"></a>

## SPListEditorPanel::OnOpen

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 923 · function

```
void SPListEditorPanel::OnOpen()
```

Передаёт управление OnOpenClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 923–926

```
925 Вызывает OnOpenClicked()
```

<a id="sym-1067255"></a>

## SPListEditorPanel::OnOpenClicked

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 929 · function

```
FReply SPListEditorPanel::OnOpenClicked()
```

AST · строки 929–965

```
932 Если (bDirty)
934   Если (!PromptSave())
936     Возвращает FReply::Handled()
941 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
942 Объявляет — TArray<FString> OutOpenFilenames;
943 Если ( DesktopPlatform )
947   Объявляет — FString FileTypes = TEXT("Property List (*.plist)|*.plist|All Files (*.*)|*.*");
948   Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("PListOpenDialogTitle", "Open").ToString(), InOutLastPath, TEXT(""), FileTypes, EFileDialogFlags::None, OutOpenFilenames )
959 Если ( OutOpenFilenames.Num() > 0 )
961   Вызывает OpenFile(OutOpenFilenames[0])
964 Возвращает FReply::Handled()
```

<a id="sym-1067256"></a>

## SPListEditorPanel::ValidatePListNodes

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 968 · function

```
bool SPListEditorPanel::ValidatePListNodes()
```

AST · строки 968–979

```
971 Цикл — for(int32 i = 0; i < PListNodes.Num(); ++i)
973   Если ( !PListNodes[i]->IsValid() )
975     Возвращает false
978 Возвращает true
```

<a id="sym-1067257"></a>

## SPListEditorPanel::SerializePListNodes

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 982 · function

```
void SPListEditorPanel::SerializePListNodes(FArchive * Writer)
```

AST · строки 982–994

```
984 Вызывает check(Writer != NULL)
988 Вызывает check(PListNodes.Num() == 1)
989 Вызывает check(PListNodes[0]->GetType() == EPLNTypes::PLN_File)
990 Объявляет — FString XMLOutput = PListNodes[0]->ToXML();
993 Вызывает Writer->Serialize(TCHAR_TO_UTF8(*XMLOutput), XMLOutput.Len())
```

<a id="sym-1067258"></a>

## SPListEditorPanel::CheckFileExists

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 997 · function

```
bool SPListEditorPanel::CheckFileExists(FString Path)
```

AST · строки 997–1010

```
999 Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*Path);
1000 Если (FileReader)
1002   Вызывает FileReader->Close()
1003   Операция — delete FileReader
1004   Возвращает true
1006 Иначе
1008   Возвращает false
```

<a id="sym-1067259"></a>

## SPListEditorPanel::PromptDelete

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1013 · function

```
bool SPListEditorPanel::PromptDelete()
```

AST · строки 1013–1040

```
1015 Если (!bPromptDelete)
1017   Возвращает true
1020 Объявляет — FText DeleteMessage = LOCTEXT("PListDeleteConfirmation", "Are you sure you want to remove the selected entries? (This action is irreversible!)");
1021 Объявляет — FText DeleteTitle = LOCTEXT("PListDeleteConfirmationCaption", "Confirm Removal");
1022 Объявляет — EAppReturnType::Type ret = FMessageDialog::Open( EAppMsgType::YesNoYesAll, DeleteMessage, DeleteTitle );
1023 Если (ret == EAppReturnType::Yes)
1025   Возвращает true
1027 Иначе
1027   Если (ret == EAppReturnType::No)
1029     Возвращает false
1031   Иначе
1031     Если (ret == EAppReturnType::YesAll)
1033       Записывает в bPromptDelete значение false
1034       Возвращает true
1036     Иначе
1038       Возвращает false
```

<a id="sym-1067260"></a>

## SPListEditorPanel::PromptSave

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1043 · function

```
bool SPListEditorPanel::PromptSave()
```

AST · строки 1043–1163

```
1046 Объявляет — FFormatNamedArguments Arguments;
1047 Вызывает Arguments.Add(TEXT("FilePath"), FText::FromString( InOutLastPath ))
1048 Объявляет — FText DialogText = FText::Format( LOCTEXT("PListCloseTabSaveTextFormatting", "Save {FilePath}?"), Arguments );
1049 Объявляет — FText DialogTitle = LOCTEXT("PListCloseTabSaveCaption", "Save");
1051 Объявляет — EAppReturnType::Type ret = FMessageDialog::Open(EAppMsgType::YesNoCancel, DialogText, DialogTitle );
1052 Если (ret == EAppReturnType::Yes)
1055   Если (bNewFile)
1058     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1059     Объявляет — TArray<FString> OutFilenames;
1060     Если (DesktopPlatform)
1062       Объявляет — FString FileTypes = TEXT("Property List (*.plist)|*.plist|All Files (*.*)|*.*");
1063       Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("PListSaveDialogTitle", "Save").ToString(), InOutLastPath, TEXT(""), FileTypes, EFileDialogFlags::None, OutFilenames )
1074     Если (OutFilenames.Num() > 0)
1077       Объявляет — FString OutFilename = OutFilenames[0];
1078       Если ( !OutFilename.EndsWith(TEXT(".plist")) )
1080         Обновляет OutFilename операцией += с TEXT(".plist")
1083         Если (CheckFileExists(OutFilename))
1085           Объявляет — FFormatNamedArguments Args;
1086           Вызывает Args.Add(TEXT("Filename"), FText::FromString(OutFilename))
1087           Объявляет — FText OverwriteMessageFormatting = LOCTEXT("PListCloseTabOverwriteTextFormatting", "Overwrite existing file {Filename}?");
1088           Объявляет — FText OverwriteDialogText = FText::Format(OverwriteMessageFormatting, Args);
1089           Объявляет — FText OverwriteDialogTitle = LOCTEXT("PListWarningCaption", "Warning");
1091           Объявляет — EAppReturnType::Type RetVal = FMessageDialog::Open(EAppMsgType::YesNo, OverwriteDialogText, OverwriteDialogTitle);
1092           Если (RetVal != EAppReturnType::Yes)
1095             Возвращает false
1101       Записывает в InOutLastPath значение OutFilename
1103     Иначе
1106       Возвращает false
1111   Объявляет — FString OutPath = InOutLastPath;
1114   Если (!ValidatePListNodes())
1116     Вызывает DisplayNotification(LOCTEXT("PListSaveFail", "Save Failed"), NTF_Fail)
1119     Объявляет — FText ValidationFailMessage = LOCTEXT("PListNodeValidationFail", "Cannot save file: Not all plist entries have valid input");
1120     Объявляет — FText Title = LOCTEXT("PListWarningCaption", "Warning");
1121     Вызывает FMessageDialog::Open( EAppMsgType::Ok, ValidationFailMessage, Title )
1124     Возвращает false
1128   Объявляет — FArchive* OutputFile = IFileManager::Get().CreateFileWriter(*OutPath, FILEWRITE_EvenIfReadOnly);
1129   Вызывает checkSlow(OutputFile != NULL)
1131   Если (OutputFile)
1133     Вызывает SerializePListNodes(OutputFile)
1136     Вызывает OutputFile->Close()
1137     Операция — delete OutputFile
1140     Вызывает FileNameWidget->SetText(FText::FromString(InOutLastPath))
1141     Записывает в bNewFile значение false
1142     Записывает в bFileLoaded значение true
1143     Записывает в bPromptSave значение false
1146     Вызывает DisplayNotification(LOCTEXT("PListSaveSuccess", "Save Successful"), NTF_Success)
1147     Вызывает ClearDirty()
1151   Возвращает true
1153 Иначе
1153   Если (ret == EAppReturnType::No)
1156     Возвращает true
1158   Иначе
1161     Возвращает false
```

<a id="sym-1067261"></a>

## SPListEditorPanel::OnSave

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1166 · function

```
void SPListEditorPanel::OnSave()
```

Передаёт управление OnSaveClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1166–1169

```
1168 Вызывает OnSaveClicked()
```

<a id="sym-1067262"></a>

## SPListEditorPanel::OnSaveClicked

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1172 · function

```
FReply SPListEditorPanel::OnSaveClicked()
```

AST · строки 1172–1291

```
1175 Если (!bNewFile && !bFileLoaded)
1177   Возвращает FReply::Handled()
1181 Если (bPromptSave)
1183   Объявляет — FFormatNamedArguments Arguments;
1184   Вызывает Arguments.Add(TEXT("FilePath"), FText::FromString( InOutLastPath ))
1185   Объявляет — FText DialogText = FText::Format( LOCTEXT("PListOverwriteMessageFormatting", "Overwrite {FilePath}?"), Arguments );
1186   Объявляет — FText DialogTitle = LOCTEXT("PListOverwriteCaption", "Warning");
1188   Объявляет — EAppReturnType::Type ret = FMessageDialog::Open( EAppMsgType::YesNo, DialogText, DialogTitle );
1189   Если (ret != EAppReturnType::Yes)
1191     Возвращает FReply::Handled()
1196 Если (bNewFile)
1199   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1200   Объявляет — TArray<FString> OutFilenames;
1201   Если (DesktopPlatform)
1203     Объявляет — FString FileTypes = TEXT("Property List (*.plist)|*.plist|All Files (*.*)|*.*");
1204     Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("PListSaveDialogTitle", "Save").ToString(), InOutLastPath, TEXT(""), FileTypes, EFileDialogFlags::None, OutFilenames )
1215   Если (OutFilenames.Num() > 0)
1218     Объявляет — FString OutFilename = OutFilenames[0];
1219     Если ( !OutFilename.EndsWith(TEXT(".plist")) )
1221       Обновляет OutFilename операцией += с TEXT(".plist")
1224       Если (CheckFileExists(OutFilename))
1226         Объявляет — FFormatNamedArguments Arguments;
1227         Вызывает Arguments.Add(TEXT("Filename"), FText::FromString( OutFilename ))
1228         Объявляет — FText OverwriteMessageFormatting = LOCTEXT("PListFileExistsMessageFormatting", "Overwrite existing file {Filename}?");
1229         Объявляет — FText DialogText = FText::Format( OverwriteMessageFormatting, Arguments );
1230         Объявляет — FText DialogTitle = LOCTEXT("PListWarningCaption", "Warning");
1232         Объявляет — EAppReturnType::Type RetVal = FMessageDialog::Open( EAppMsgType::YesNo, DialogText, DialogTitle );
1233         Если (RetVal != EAppReturnType::Yes)
1236           Возвращает FReply::Handled()
1242     Записывает в InOutLastPath значение OutFilename
1244   Иначе
1247     Возвращает FReply::Handled()
1252 Объявляет — FString OutPath = InOutLastPath;
1255 Если (!ValidatePListNodes())
1257   Вызывает DisplayNotification(LOCTEXT("PListSaveFail", "Save Failed"), NTF_Fail)
1260   Объявляет — FText OverwriteMessage = LOCTEXT("PListNodeValidationFail", "Cannot save file: Not all plist entries have valid input");
1261   Объявляет — FText DialogTitle = LOCTEXT("PListWarningCaption", "Warning");
1262   Вызывает FMessageDialog::Open(EAppMsgType::Ok, OverwriteMessage, DialogTitle )
1264   Возвращает FReply::Handled()
1268 Объявляет — FArchive* OutputFile = IFileManager::Get().CreateFileWriter(*OutPath, FILEWRITE_EvenIfReadOnly);
1269 Вызывает checkSlow(OutputFile != NULL)
1271 Если (OutputFile)
1273   Вызывает SerializePListNodes(OutputFile)
1276   Вызывает OutputFile->Close()
1277   Операция — delete OutputFile
1280   Вызывает FileNameWidget->SetText(FText::FromString(InOutLastPath))
1281   Записывает в bNewFile значение false
1282   Записывает в bFileLoaded значение true
1283   Записывает в bPromptSave значение false
1286   Вызывает DisplayNotification(LOCTEXT("PListSaveSuccess", "Save Successful"), NTF_Success)
1287   Вызывает ClearDirty()
1290 Возвращает FReply::Handled()
```

<a id="sym-1067263"></a>

## SPListEditorPanel::OnSaveAs

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1294 · function

```
void SPListEditorPanel::OnSaveAs()
```

Передаёт управление OnSaveAsClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1294–1297

```
1296 Вызывает OnSaveAsClicked()
```

<a id="sym-1067264"></a>

## SPListEditorPanel::OnSaveAsClicked

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1300 · function

```
FReply SPListEditorPanel::OnSaveAsClicked()
```

AST · строки 1300–1407

```
1303 Если (!bNewFile && !bFileLoaded)
1304   Возвращает FReply::Handled()
1307 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1308 Объявляет — TArray<FString> OutFilenames;
1309 Если (DesktopPlatform)
1311   Объявляет — FString FileTypes = TEXT("Property List (*.plist)|*.plist|All Files (*.*)|*.*");
1312   Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("PListSaveAsDialogTitle", "Save As").ToString(), InOutLastPath, TEXT(""), FileTypes, EFileDialogFlags::None, OutFilenames )
1323 Если (OutFilenames.Num() > 0)
1326   Объявляет — FString OutFilename = OutFilenames[0];
1327   Если ( !OutFilename.EndsWith(TEXT(".plist")) )
1329     Обновляет OutFilename операцией += с TEXT(".plist")
1332     Если (CheckFileExists(OutFilename))
1334       Объявляет — FFormatNamedArguments Arguments;
1335       Вызывает Arguments.Add(TEXT("Filename"), FText::FromString( InOutLastPath ))
1336       Объявляет — FText OverwriteMessageFormatting = LOCTEXT("PListFileExistsMessageFormatting", "Overwrite existing file {Filename}?");
1337       Объявляет — FText DialogText = FText::Format( OverwriteMessageFormatting, Arguments );
1338       Объявляет — FText DialogTitle = LOCTEXT("PListWarningCaption", "Warning");
1340       Объявляет — EAppReturnType::Type RetVal = FMessageDialog::Open( EAppMsgType::YesNo, DialogText, DialogTitle );
1341       Если (RetVal != EAppReturnType::Yes)
1344         Возвращает FReply::Handled()
1350   Записывает в InOutLastPath значение OutFilename
1352 Иначе
1355   Возвращает FReply::Handled()
1359 Если (!ValidatePListNodes())
1361   Вызывает DisplayNotification(LOCTEXT("PListSaveFail", "Save Failed"), NTF_Fail)
1364   Объявляет — FText OverwriteMessage = LOCTEXT("PListNodeValidationFail", "Cannot save file: Not all plist entries have valid input");
1365   Объявляет — FText DialogTitle = LOCTEXT("PListWarningCaption", "Warning");
1367   Вызывает FMessageDialog::Open( EAppMsgType::Ok, OverwriteMessage, DialogTitle )
1369   Возвращает FReply::Handled()
1373 Объявляет — FString OutPath = InOutLastPath;
1376 Объявляет — FArchive* OutputFile = IFileManager::Get().CreateFileWriter(*OutPath, FILEWRITE_EvenIfReadOnly);
1378 Если (OutputFile)
1380   Вызывает SerializePListNodes(OutputFile)
1383   Вызывает OutputFile->Close()
1384   Операция — delete OutputFile
1387   Вызывает FileNameWidget->SetText(FText::FromString(InOutLastPath))
1388   Записывает в bNewFile значение false
1389   Записывает в bFileLoaded значение true
1390   Записывает в bPromptSave значение false
1393   Вызывает DisplayNotification(LOCTEXT("PListSaveSuccess", "Save Successful"), NTF_Success)
1394   Вызывает ClearDirty()
1398 Иначе
1403   Вызывает check(!TEXT("Opening file to read failed which should never happen!"))
1406 Возвращает FReply::Handled()
```

<a id="sym-1067265"></a>

## FindParentRecursively

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1410 · function

```
bool FindParentRecursively(const TSharedPtr<IPListNode> & InParent,const TSharedPtr<IPListNode> & InChildNode,TSharedPtr<IPListNode> & OutFoundNode)
```

AST · строки 1410–1432

```
1412 Объявляет — auto Children = InParent->GetChildren();
1414 Цикл — for(int32 i = 0; i < Children.Num(); ++i)
1416   Если (Children[i] == InChildNode)
1418     Записывает в OutFoundNode значение InParent
1419     Возвращает true
1421   Иначе
1423     Объявляет — bool bFound = FindParentRecursively(Children[i], InChildNode, OutFoundNode);
1424     Если (bFound)
1426       Возвращает true
1431 Возвращает false
```

<a id="sym-1067266"></a>

## SPListEditorPanel::FindParent

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1435 · function

```
bool SPListEditorPanel::FindParent(const TSharedPtr<IPListNode> & InChildNode,TSharedPtr<IPListNode> & OutFoundNode) const
```

AST · строки 1435–1443

```
1438 Вызывает check(PListNodes.Num() == 1)
1439 Объявляет — TSharedPtr<IPListNode> Head = PListNodes[0];
1442 Возвращает FindParentRecursively(Head, InChildNode, OutFoundNode)
```

<a id="sym-1067267"></a>

## SPListEditorPanel::OnDeleteSelected

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1446 · function

```
void SPListEditorPanel::OnDeleteSelected()
```

AST · строки 1446–1510

```
1448 Вызывает check(InternalTree.IsValid())
1449 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1450 Если (SelectedNodes.Num() == 0)
1452   Завершает вызов без значения
1456 Объявляет — bool bGoodToContinue = false;
1457 Цикл — for(int32 i = 0; i < SelectedNodes.Num(); ++i)
1459   Если (SelectedNodes[i]->GetType() != EPLNTypes::PLN_File)
1461     Записывает в bGoodToContinue значение true
1462     Выходит из ближайшего цикла или switch — break;
1465 Если (bGoodToContinue)
1468   Если (!PromptDelete())
1470     Завершает вызов без значения
1475   Цикл — for(int32 i = 0; i < SelectedNodes.Num(); ++i)
1477     Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[i];
1480     Если (SelectedNode->GetType() == EPLNTypes::PLN_File)
1482       Переходит к следующей итерации — continue;
1486     Объявляет — TSharedPtr<IPListNode> ParentNode;
1487     Объявляет — bool bFound = FindParent(SelectedNode, ParentNode);
1491     Если (!bFound)
1493       Переходит к следующей итерации — continue;
1497     Объявляет — TArray<TSharedPtr<IPListNode> >& ChildrenList = ParentNode->GetChildren();
1500     Вызывает ChildrenList.Remove(SelectedNode)
1503     Вызывает check(InternalTree.IsValid())
1504     Вызывает InternalTree->RequestTreeRefresh()
1505     Вызывает PListNodes[0]->Refresh()
1507     Вызывает MarkDirty()
```

<a id="sym-1067268"></a>

## SPListEditorPanel::DetermineDeleteSelectedContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1513 · function

```
bool SPListEditorPanel::DetermineDeleteSelectedContext() const
```

AST · строки 1513–1535

```
1516 Вызывает check(InternalTree.IsValid())
1517 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1519 Если (SelectedNodes.Num() == 0)
1521   Возвращает false
1523 Иначе
1525   Цикл — for(int32 i = 0; i < SelectedNodes.Num(); ++i)
1527     Если (SelectedNodes[i]->GetType() != EPLNTypes::PLN_File)
1529       Возвращает true
1533   Возвращает false
```

<a id="sym-1067269"></a>

## SPListEditorPanel::OnMoveUp

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1538 · function

```
void SPListEditorPanel::OnMoveUp()
```

AST · строки 1538–1588

```
1541 Вызывает check(InternalTree.IsValid())
1542 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1543 Если (SelectedNodes.Num() == 1)
1545   Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1548   Если (SelectedNode->GetType() == EPLNTypes::PLN_File)
1550     Завершает вызов без значения
1554   Объявляет — TSharedPtr<IPListNode> Parent;
1555   Объявляет — bool bFound = FindParent(SelectedNode, Parent);
1556   Если (bFound)
1559     Объявляет — TArray<TSharedPtr<IPListNode> >& ChildList = Parent->GetChildren();
1560     Объявляет — int32 ListIndex = -1;
1561     Цикл — for(int32 i = 0; i < ChildList.Num(); ++i)
1563       Если (ChildList[i] == SelectedNode)
1565         Записывает в ListIndex значение i
1566         Выходит из ближайшего цикла или switch — break;
1569     Вызывает check(ListIndex != -1)
1572     Если (ListIndex > 0)
1575       Вызывает ChildList.RemoveAt(ListIndex)
1578       Вызывает ChildList.Insert(SelectedNode, ListIndex - 1)
1581       Вызывает InternalTree->RequestTreeRefresh()
1582       Вызывает Parent->Refresh()
1584       Вызывает MarkDirty()
```

<a id="sym-1067270"></a>

## SPListEditorPanel::DetermineMoveUpContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1591 · function

```
bool SPListEditorPanel::DetermineMoveUpContext() const
```

AST · строки 1591–1643

```
1594 Вызывает check(InternalTree.IsValid())
1595 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1596 Если (SelectedNodes.Num() != 1)
1598   Возвращает false
1601 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1604 Если (SelectedNode->GetType() == EPLNTypes::PLN_File)
1606   Возвращает false
1610 Иначе
1613   Объявляет — TSharedPtr<IPListNode> Parent;
1614   Объявляет — bool bFound = FindParent(SelectedNode, Parent);
1615   Вызывает check(bFound)
1616   Если (bFound)
1619     Объявляет — auto ChildList = Parent->GetChildren();
1620     Объявляет — int32 ListIndex = -1;
1621     Цикл — for(int32 i = 0; i < ChildList.Num(); ++i)
1623       Если (ChildList[i] == SelectedNode)
1625         Записывает в ListIndex значение i
1626         Выходит из ближайшего цикла или switch — break;
1629     Вызывает check(ListIndex != -1)
1631     Если (ListIndex > 0)
1633       Возвращает true
1635     Иначе
1637       Возвращает false
1641   Возвращает false
```

<a id="sym-1067271"></a>

## SPListEditorPanel::OnMoveDown

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1646 · function

```
void SPListEditorPanel::OnMoveDown()
```

AST · строки 1646–1696

```
1649 Вызывает check(InternalTree.IsValid())
1650 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1651 Если (SelectedNodes.Num() == 1)
1653   Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1656   Если (SelectedNode->GetType() == EPLNTypes::PLN_File)
1658     Завершает вызов без значения
1662   Объявляет — TSharedPtr<IPListNode> Parent;
1663   Объявляет — bool bFound = FindParent(SelectedNode, Parent);
1664   Если (bFound)
1667     Объявляет — TArray<TSharedPtr<IPListNode> >& ChildList = Parent->GetChildren();
1668     Объявляет — int32 ListIndex = -1;
1669     Цикл — for(int32 i = 0; i < ChildList.Num(); ++i)
1671       Если (ChildList[i] == SelectedNode)
1673         Записывает в ListIndex значение i
1674         Выходит из ближайшего цикла или switch — break;
1677     Вызывает check(ListIndex != -1)
1680     Если (ListIndex < ChildList.Num() - 1)
1683       Вызывает ChildList.RemoveAt(ListIndex)
1686       Вызывает ChildList.Insert(SelectedNode, ListIndex + 1)
1689       Вызывает InternalTree->RequestTreeRefresh()
1690       Вызывает Parent->Refresh()
1692       Вызывает MarkDirty()
```

<a id="sym-1067272"></a>

## SPListEditorPanel::DetermineMoveDownContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1699 · function

```
bool SPListEditorPanel::DetermineMoveDownContext() const
```

AST · строки 1699–1751

```
1702 Вызывает check(InternalTree.IsValid())
1703 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1704 Если (SelectedNodes.Num() != 1)
1706   Возвращает false
1709 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1712 Если (SelectedNode->GetType() == EPLNTypes::PLN_File)
1714   Возвращает false
1718 Иначе
1721   Объявляет — TSharedPtr<IPListNode> Parent;
1722   Объявляет — bool bFound = FindParent(SelectedNode, Parent);
1723   Вызывает check(bFound)
1724   Если (bFound)
1727     Объявляет — auto ChildList = Parent->GetChildren();
1728     Объявляет — int32 ListIndex = -1;
1729     Цикл — for(int32 i = 0; i < ChildList.Num(); ++i)
1731       Если (ChildList[i] == SelectedNode)
1733         Записывает в ListIndex значение i
1734         Выходит из ближайшего цикла или switch — break;
1737     Вызывает check(ListIndex != -1)
1739     Если (ListIndex < ChildList.Num() - 1)
1741       Возвращает true
1743     Иначе
1745       Возвращает false
1749   Возвращает false
```

<a id="sym-1067273"></a>

## SPListEditorPanel::OnAddDictionary

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1754 · function

```
void SPListEditorPanel::OnAddDictionary()
```

AST · строки 1754–1789

```
1757 Вызывает check(InternalTree.IsValid())
1758 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1759 Если (SelectedNodes.Num() != 1)
1761   Завершает вызов без значения
1763 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1766 Если (SelectedNode->GetType() == EPLNTypes::PLN_File || SelectedNode->GetType() == EPLNTypes::PLN_Array)
1770   Объявляет — TSharedPtr<FPListNodeDictionary> DictNode = TSharedPtr<FPListNodeDictionary>(new FPListNodeDictionary(this));
1771   Вызывает DictNode->SetArrayMember(SelectedNode->GetType() == EPLNTypes::PLN_Array ? true : false)
1772   Вызывает DictNode->SetDepth(SelectedNode->GetDepth() + 1)
1775   Вызывает SelectedNode->AddChild(DictNode)
1778   Вызывает check(SearchBox.IsValid())
1779   Вызывает SelectedNode->OnFilterTextChanged(SearchBox->GetText().ToString())
1782   Вызывает check(InternalTree.IsValid())
1783   Вызывает InternalTree->RequestTreeRefresh()
1784   Вызывает SelectedNode->Refresh()
1785   Вызывает InternalTree->SetItemExpansion(SelectedNode, true)
1787   Вызывает MarkDirty()
```

<a id="sym-1067274"></a>

## SPListEditorPanel::DetermineAddDictionaryContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1792 · function

```
bool SPListEditorPanel::DetermineAddDictionaryContext() const
```

AST · строки 1792–1818

```
1794 Объявляет — bool bAbleToAdd = true;
1797 Вызывает check(InternalTree.IsValid())
1798 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1799 Записывает в bAbleToAdd значение SelectedNodes.Num() == 1
1802 Если (SelectedNodes.Num() == 0)
1804   Возвращает false
1809 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1810 Вызывает check(SelectedNode.IsValid())
1811 Если (SelectedNode->GetType() != EPLNTypes::PLN_File && SelectedNode->GetType() != EPLNTypes::PLN_Array)
1814   Записывает в bAbleToAdd значение false
1817 Возвращает bAbleToAdd
```

<a id="sym-1067275"></a>

## SPListEditorPanel::OnAddString

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1821 · function

```
void SPListEditorPanel::OnAddString()
```

AST · строки 1821–1859

```
1824 Вызывает check(InternalTree.IsValid())
1825 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1826 Если (SelectedNodes.Num() != 1)
1828   Завершает вызов без значения
1830 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1833 Если (SelectedNode->GetType() == EPLNTypes::PLN_File || SelectedNode->GetType() == EPLNTypes::PLN_Dictionary || SelectedNode->GetType() == EPLNTypes::PLN_Array)
1838   Объявляет — TSharedPtr<FPListNodeString> StringNode = TSharedPtr<FPListNodeString>(new FPListNodeString(this));
1839   Вызывает StringNode->SetArrayMember(SelectedNode->GetType() == EPLNTypes::PLN_Array ? true : false)
1840   Вызывает StringNode->SetDepth(SelectedNode->GetDepth() + 1)
1841   Вызывает StringNode->SetKey(TEXT(""))
1842   Вызывает StringNode->SetValue(TEXT(""))
1845   Вызывает SelectedNode->AddChild(StringNode)
1848   Вызывает check(SearchBox.IsValid())
1849   Вызывает SelectedNode->OnFilterTextChanged(SearchBox->GetText().ToString())
1852   Вызывает check(InternalTree.IsValid())
1853   Вызывает InternalTree->RequestTreeRefresh()
1854   Вызывает SelectedNode->Refresh()
1855   Вызывает InternalTree->SetItemExpansion(SelectedNode, true)
1857   Вызывает MarkDirty()
```

<a id="sym-1067276"></a>

## SPListEditorPanel::DetermineAddStringContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1862 · function

```
bool SPListEditorPanel::DetermineAddStringContext() const
```

AST · строки 1862–1889

```
1864 Объявляет — bool bAbleToAdd = true;
1867 Вызывает check(InternalTree.IsValid())
1868 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1869 Записывает в bAbleToAdd значение SelectedNodes.Num() == 1
1872 Если (SelectedNodes.Num() == 0)
1874   Возвращает false
1879 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1880 Вызывает check(SelectedNode.IsValid())
1881 Если (SelectedNode->GetType() != EPLNTypes::PLN_File && SelectedNode->GetType() != EPLNTypes::PLN_Dictionary && SelectedNode->GetType() != EPLNTypes::PLN_Array)
1885   Записывает в bAbleToAdd значение false
1888 Возвращает bAbleToAdd
```

<a id="sym-1067277"></a>

## SPListEditorPanel::OnAddBoolean

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1892 · function

```
void SPListEditorPanel::OnAddBoolean()
```

AST · строки 1892–1930

```
1895 Вызывает check(InternalTree.IsValid())
1896 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1897 Если (SelectedNodes.Num() != 1)
1899   Завершает вызов без значения
1901 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1904 Если (SelectedNode->GetType() == EPLNTypes::PLN_File || SelectedNode->GetType() == EPLNTypes::PLN_Dictionary || SelectedNode->GetType() == EPLNTypes::PLN_Array)
1909   Объявляет — TSharedPtr<FPListNodeBoolean> BooleanNode = TSharedPtr<FPListNodeBoolean>(new FPListNodeBoolean(this));
1910   Вызывает BooleanNode->SetArrayMember(SelectedNode->GetType() == EPLNTypes::PLN_Array ? true : false)
1911   Вызывает BooleanNode->SetDepth(SelectedNode->GetDepth() + 1)
1912   Вызывает BooleanNode->SetKey(TEXT(""))
1913   Вызывает BooleanNode->SetValue(false)
1916   Вызывает SelectedNode->AddChild(BooleanNode)
1919   Вызывает check(SearchBox.IsValid())
1920   Вызывает SelectedNode->OnFilterTextChanged(SearchBox->GetText().ToString())
1923   Вызывает check(InternalTree.IsValid())
1924   Вызывает InternalTree->RequestTreeRefresh()
1925   Вызывает SelectedNode->Refresh()
1926   Вызывает InternalTree->SetItemExpansion(SelectedNode, true)
1928   Вызывает MarkDirty()
```

<a id="sym-1067278"></a>

## SPListEditorPanel::DetermineAddBooleanContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1933 · function

```
bool SPListEditorPanel::DetermineAddBooleanContext() const
```

AST · строки 1933–1960

```
1935 Объявляет — bool bAbleToAdd = true;
1938 Вызывает check(InternalTree.IsValid())
1939 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1940 Записывает в bAbleToAdd значение SelectedNodes.Num() == 1
1943 Если (SelectedNodes.Num() == 0)
1945   Возвращает false
1950 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1951 Вызывает check(SelectedNode.IsValid())
1952 Если (SelectedNode->GetType() != EPLNTypes::PLN_File && SelectedNode->GetType() != EPLNTypes::PLN_Dictionary && SelectedNode->GetType() != EPLNTypes::PLN_Array)
1956   Записывает в bAbleToAdd значение false
1959 Возвращает bAbleToAdd
```

<a id="sym-1067279"></a>

## SPListEditorPanel::OnAddArray

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 1963 · function

```
void SPListEditorPanel::OnAddArray()
```

AST · строки 1963–1999

```
1966 Вызывает check(InternalTree.IsValid())
1967 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
1968 Если (SelectedNodes.Num() != 1)
1970   Завершает вызов без значения
1972 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
1975 Если (SelectedNode->GetType() == EPLNTypes::PLN_File || SelectedNode->GetType() == EPLNTypes::PLN_Dictionary)
1979   Объявляет — TSharedPtr<FPListNodeArray> ArrayNode = TSharedPtr<FPListNodeArray>(new FPListNodeArray(this));
1980   Вызывает ArrayNode->SetArrayMember(SelectedNode->GetType() == EPLNTypes::PLN_Array ? true : false)
1981   Вызывает ArrayNode->SetDepth(SelectedNode->GetDepth() + 1)
1982   Вызывает ArrayNode->SetKey(TEXT(""))
1985   Вызывает SelectedNode->AddChild(ArrayNode)
1988   Вызывает check(SearchBox.IsValid())
1989   Вызывает SelectedNode->OnFilterTextChanged(SearchBox->GetText().ToString())
1992   Вызывает check(InternalTree.IsValid())
1993   Вызывает InternalTree->RequestTreeRefresh()
1994   Вызывает SelectedNode->Refresh()
1995   Вызывает InternalTree->SetItemExpansion(SelectedNode, true)
1997   Вызывает MarkDirty()
```

<a id="sym-1067280"></a>

## SPListEditorPanel::DetermineAddArrayContext

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2002 · function

```
bool SPListEditorPanel::DetermineAddArrayContext() const
```

AST · строки 2002–2028

```
2004 Объявляет — bool bAbleToAdd = true;
2007 Вызывает check(InternalTree.IsValid())
2008 Объявляет — TArray<TSharedPtr<IPListNode> > SelectedNodes = InternalTree->GetSelectedItems();
2009 Записывает в bAbleToAdd значение SelectedNodes.Num() == 1
2012 Если (SelectedNodes.Num() == 0)
2014   Возвращает false
2019 Объявляет — TSharedPtr<IPListNode> SelectedNode = SelectedNodes[0];
2020 Вызывает check(SelectedNode.IsValid())
2021 Если (SelectedNode->GetType() != EPLNTypes::PLN_File && SelectedNode->GetType() != EPLNTypes::PLN_Dictionary)
2024   Записывает в bAbleToAdd значение false
2027 Возвращает bAbleToAdd
```

<a id="sym-1067281"></a>

## SPListEditorPanel::OnKeyDown

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2031 · function

```
FReply SPListEditorPanel::OnKeyDown(const FGeometry &,const FKeyEvent & InKeyEvent)
```

AST · строки 2031–2041

```
2034 Объявляет — FReply Reply = FReply::Unhandled();
2035 Если ( UICommandList->ProcessCommandBindings( InKeyEvent ) )
2038   Записывает в Reply значение FReply::Handled()
2040 Возвращает Reply
```

<a id="sym-1067282"></a>

## SPListEditorPanel::OnMouseButtonDown

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2043 · function

```
FReply SPListEditorPanel::OnMouseButtonDown(const FGeometry &,const FPointerEvent & MouseEvent)
```

AST · строки 2043–2053

```
2046 Объявляет — FReply Reply = FReply::Unhandled();
2047 Если ( UICommandList->ProcessCommandBindings( MouseEvent ) )
2050   Записывает в Reply значение FReply::Handled()
2052 Возвращает Reply
```

<a id="sym-1067283"></a>

## SPListEditorPanel::OnContextMenuOpen

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2056 · function

```
TSharedPtr<SWidget> SPListEditorPanel::OnContextMenuOpen()
```

AST · строки 2056–2083

```
2058 Объявляет — FMenuBuilder MenuBuilder(true, UICommandList);
2060 Вызывает MenuBuilder.BeginSection("EntryModifications", LOCTEXT("PListContextHeadingElements", "Entry Modifications"))
2062 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().MoveUpCommand)
2064 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().MoveDownCommand)
2066 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().DeleteSelectedCommand)
2068 Вызывает MenuBuilder.EndSection()
2070 Вызывает MenuBuilder.BeginSection("AddOperations", LOCTEXT("PListContextHeadingAdd", "Add Operations"))
2072 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().AddStringCommand)
2074 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().AddBooleanCommand)
2076 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().AddArrayCommand)
2078 Вызывает MenuBuilder.AddMenuEntry(FPListEditorCommands::Get().AddDictionaryCommand)
2080 Вызывает MenuBuilder.EndSection()
2082 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1067284"></a>

## SPListEditorPanel::OnPopupTextChosen

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2086 · function

```
void SPListEditorPanel::OnPopupTextChosen(const FString & ChosenText)
```

AST · строки 2086–2089

```
2088 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1067285"></a>

## SPListEditorPanel::DisplayDeferredNotifications

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2091 · function

```
EActiveTimerReturnType SPListEditorPanel::DisplayDeferredNotifications(double InCurrentTime,float InDeltaTime)
```

AST · строки 2091–2121

```
2093 Если ( --FramesToSkip == 0 )
2095   Цикл — for ( int32 i = 0; i < QueuedNotifications.Num(); ++i )
2097     Если ( QueuedNotifications[i].NotificationType() == NTF_Normal )
2099       Вызывает NotificationListPtr->AddNotification( FNotificationInfo( QueuedNotifications[i].Notification() ) )
2101     Иначе
2101       Если ( QueuedNotifications[i].NotificationType() == NTF_Success )
2103         Объявляет — FNotificationInfo info( QueuedNotifications[i].Notification() );
2104         Объявляет — TWeakPtr<SNotificationItem> PendingProgressPtr = NotificationListPtr->AddNotification( info );
2105         Вызывает PendingProgressPtr.Pin()->SetCompletionState( SNotificationItem::CS_Success )
2107       Иначе
2109         Объявляет — FNotificationInfo info( QueuedNotifications[i].Notification() );
2110         Объявляет — TWeakPtr<SNotificationItem> PendingProgressPtr = NotificationListPtr->AddNotification( info );
2111         Вызывает PendingProgressPtr.Pin()->SetCompletionState( SNotificationItem::CS_Fail )
2115   Вызывает QueuedNotifications.Empty()
2117   Возвращает EActiveTimerReturnType::Stop
2120 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1067286"></a>

## SPListEditorPanel::DisplayNotification

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2124 · function

```
void SPListEditorPanel::DisplayNotification(const FText & ToDisplay,const ENTF_Types NotificationType)
```

AST · строки 2124–2134

```
2127 Если ( FramesToSkip == 0 )
2129   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SPListEditorPanel::DisplayDeferredNotifications ) )
2132 Вызывает QueuedNotifications.Add( FQueuedNotification( ToDisplay, NotificationType ) )
2133 Записывает в FramesToSkip значение 15
```

<a id="sym-1067287"></a>

## SPListEditorPanel::MarkDirty

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2137 · function

```
void SPListEditorPanel::MarkDirty()
```

AST · строки 2137–2143

```
2139 Записывает в bDirty значение true
2142 Вызывает FileNameWidget->SetText(FText::FromString(FString(TEXT("* ")) + InOutLastPath))
```

<a id="sym-1067288"></a>

## SPListEditorPanel::ClearDirty

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2146 · function

```
void SPListEditorPanel::ClearDirty()
```

AST · строки 2146–2152

```
2148 Записывает в bDirty значение false
2151 Вызывает FileNameWidget->SetText(FText::FromString(InOutLastPath))
```

<a id="sym-1067289"></a>

## SPListEditorPanel::IsSearchBarEnabled

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2155 · function

```
bool SPListEditorPanel::IsSearchBarEnabled() const
```

AST · строки 2155–2158

```
2157 Возвращает PListNodes.Num() > 0
```

<a id="sym-1067290"></a>

## SPListEditorPanel::OnFilterTextChanged

Source/Editor/PListEditor/Private/SPlistEditor.cpp, строка 2161 · function

```
void SPListEditorPanel::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 2161–2169

```
2164 Если (PListNodes.Num())
2166   Вызывает check(PListNodes.Num() == 1)
2167   Вызывает PListNodes[0]->OnFilterTextChanged(InFilterText.ToString())
```

<a id="sym-1067291"></a>

## FPListEditor::StartupModule

Source/Editor/PListEditor/Public/PListEditor.h, строка 18 · prototype

```
void FPListEditor::StartupModule()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067009)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1067292"></a>

## FPListEditor::ShutdownModule

Source/Editor/PListEditor/Public/PListEditor.h, строка 23 · prototype

```
void FPListEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067010)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1067293"></a>

## FQueuedNotification::FQueuedNotification

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 68 · function

```
FQueuedNotification::FQueuedNotification(const FText & InNotif,const ENTF_Types InNotifType)
```

AST · строки 68–71

```
69 Инициализирует — : Notif(InNotif), NotifType(InNotifType)
70 Пустое тело функции.
```

<a id="sym-1067294"></a>

## FQueuedNotification::Notification

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 76 · function

```
const FText FQueuedNotification::Notification() const
```

AST · строки 76–79

```
78 Возвращает Notif
```

<a id="sym-1067295"></a>

## FQueuedNotification::NotificationType

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 81 · function

```
const ENTF_Types FQueuedNotification::NotificationType() const
```

AST · строки 81–84

```
83 Возвращает NotifType
```

<a id="sym-1067296"></a>

## FPListEditorCommands::FPListEditorCommands

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 100 · function

```
FPListEditorCommands::FPListEditorCommands()
```

AST · строки 100–103

```
101 Инициализирует — : TCommands<FPListEditorCommands>("PListEditor", NSLOCTEXT("PListEditor", "PListEditor", "PList Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
102 Пустое тело функции.
```

<a id="sym-1067297"></a>

## FPListEditorCommands::RegisterCommands

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 129 · function

```
void FPListEditorCommands::RegisterCommands()
```

AST · строки 129–142

```
131 Вызывает UI_COMMAND( NewCommand, "New", "Creates a new plist file", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::N) )
132 Вызывает UI_COMMAND( OpenCommand, "Open", "Opens an existing plist file", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::O) )
133 Вызывает UI_COMMAND( SaveCommand, "Save", "Saves the current plist file", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S) )
134 Вызывает UI_COMMAND( SaveAsCommand, "Save As", "Saves the current plist file to a specific location", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::S) )
135 Вызывает UI_COMMAND( DeleteSelectedCommand, "Remove Selected", "Removed the selected entries from the plist", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::R) )
136 Вызывает UI_COMMAND( MoveUpCommand, "Move Up", "Moves the selected entry up within its parent", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::U) )
137 Вызывает UI_COMMAND( MoveDownCommand, "Move Down", "Moves the selected entry down within its parent", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::D) )
138 Вызывает UI_COMMAND( AddDictionaryCommand, "Add Dictionary", "Adds a new dictionary to the selected file or array", EUserInterfaceActionType::Button, FInputChord())
139 Вызывает UI_COMMAND( AddArrayCommand, "Add Array", "Adds a new array to the selected file, array, or dictionary", EUserInterfaceActionType::Button, FInputChord())
140 Вызывает UI_COMMAND( AddStringCommand, "Add String", "Adds a new string to the selected file, array, or dictionary", EUserInterfaceActionType::Button, FInputChord())
141 Вызывает UI_COMMAND( AddBooleanCommand, "Add Boolean", "Adds a new boolean to the selected file, array, or dictionary", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1067298"></a>

## SPListEditorPanel::SLATE_BEGIN_ARGS

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 148 · function

```
SPListEditorPanel::SLATE_BEGIN_ARGS(SPListEditorPanel)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1067299"></a>

## SPListEditorPanel::SPListEditorPanel

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 153 · function

```
SLATE_END_ARGS () SPListEditorPanel::SPListEditorPanel()
```

AST · строки 153–156

```
154 Инициализирует — : UICommandList(new FUICommandList())
155 Пустое тело функции.
```

<a id="sym-1067300"></a>

## SPListEditorPanel::OnKeyDown

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 159 · prototype

```
FReply SPListEditorPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067281)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1067301"></a>

## SPListEditorPanel::OnMouseButtonDown

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 160 · prototype

```
FReply SPListEditorPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067282)

<a id="sym-1067302"></a>

## SPListEditorPanel::Construct

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 164 · prototype

```
void SPListEditorPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067240)

Комментарий исходника

```
Construct the widget when opened
```

<a id="sym-1067303"></a>

## SPListEditorPanel::OnTabClose

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 167 · prototype

```
bool SPListEditorPanel::OnTabClose()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067249)

Комментарий исходника

```
Handles when the tab is trying to be closed (prompt saving if necessary)
```

<a id="sym-1067304"></a>

## SPListEditorPanel::OnGenerateRow

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 207 · prototype

```
TSharedRef<ITableRow> SPListEditorPanel::OnGenerateRow(TSharedPtr<IPListNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067245)

Комментарий исходника

```
Delegate to generate a row for each member of the internal SList
```

<a id="sym-1067305"></a>

## SPListEditorPanel::OnGetChildren

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 209 · prototype

```
void SPListEditorPanel::OnGetChildren(TSharedPtr<IPListNode> InItem,TArray<TSharedPtr<IPListNode>> & OutItems)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067246)

Комментарий исходника

```
Delegate to get the children of the stored items
```

<a id="sym-1067306"></a>

## SPListEditorPanel::OnAddArray

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 214 · prototype

```
void SPListEditorPanel::OnAddArray()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067279)

Комментарий исходника

```
Delegate to add a new array to the plist as a child of the selected node
```

<a id="sym-1067307"></a>

## SPListEditorPanel::OnNew

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 216 · prototype

```
void SPListEditorPanel::OnNew()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067250)

Комментарий исходника

```
Delegate for New ui command
```

<a id="sym-1067308"></a>

## SPListEditorPanel::OnNewClicked

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 218 · prototype

```
FReply SPListEditorPanel::OnNewClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067251)

Комментарий исходника

```
Delegate to create a new plist when the button is clicked
```

<a id="sym-1067309"></a>

## SPListEditorPanel::OnOpen

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 220 · prototype

```
void SPListEditorPanel::OnOpen()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067254)

Комментарий исходника

```
Delegate for Open ui command
```

<a id="sym-1067310"></a>

## SPListEditorPanel::OnOpenClicked

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 222 · prototype

```
FReply SPListEditorPanel::OnOpenClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067255)

Комментарий исходника

```
Delegate to open an existing plist when the button is clicked
```

<a id="sym-1067311"></a>

## SPListEditorPanel::OnSave

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 224 · prototype

```
void SPListEditorPanel::OnSave()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067261)

Комментарий исходника

```
Delegate for Save ui command
```

<a id="sym-1067312"></a>

## SPListEditorPanel::OnSaveClicked

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 226 · prototype

```
FReply SPListEditorPanel::OnSaveClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067262)

Комментарий исходника

```
Delegate to save the working plist when the button is clicked
```

<a id="sym-1067313"></a>

## SPListEditorPanel::OnSaveAs

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 228 · prototype

```
void SPListEditorPanel::OnSaveAs()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067263)

Комментарий исходника

```
Delegate for SaveAs ui command
```

<a id="sym-1067314"></a>

## SPListEditorPanel::OnSaveAsClicked

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 230 · prototype

```
FReply SPListEditorPanel::OnSaveAsClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067264)

Комментарий исходника

```
Delegate to save the working plist with a specified name when the button is clicked
```

<a id="sym-1067315"></a>

## SPListEditorPanel::OnDeleteSelected

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 232 · prototype

```
void SPListEditorPanel::OnDeleteSelected()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067267)

Комментарий исходника

```
Delegate for DeleteSelected ui command
```

<a id="sym-1067316"></a>

## SPListEditorPanel::OnMoveUp

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 234 · prototype

```
void SPListEditorPanel::OnMoveUp()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067269)

Комментарий исходника

```
Delegate for MoveUp command
```

<a id="sym-1067317"></a>

## SPListEditorPanel::OnMoveDown

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 236 · prototype

```
void SPListEditorPanel::OnMoveDown()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067271)

Комментарий исходника

```
Delegate for MoveDown command
```

<a id="sym-1067318"></a>

## SPListEditorPanel::OnAddDictionary

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 238 · prototype

```
void SPListEditorPanel::OnAddDictionary()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067273)

Комментарий исходника

```
Delegate for adding a dictionary
```

<a id="sym-1067319"></a>

## SPListEditorPanel::OnAddString

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 240 · prototype

```
void SPListEditorPanel::OnAddString()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067275)

Комментарий исходника

```
Delegate for adding a string
```

<a id="sym-1067320"></a>

## SPListEditorPanel::OnAddBoolean

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 242 · prototype

```
void SPListEditorPanel::OnAddBoolean()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067277)

Комментарий исходника

```
Delegate for adding a boolean
```

<a id="sym-1067321"></a>

## SPListEditorPanel::OnPopupTextChosen

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 244 · prototype

```
void SPListEditorPanel::OnPopupTextChosen(const FString & ChosenText)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067284)

Комментарий исходника

```
Delegate to handle when a text option is chosen from right-click menu
```

<a id="sym-1067322"></a>

## SPListEditorPanel::OnContextMenuOpen

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 247 · prototype

```
TSharedPtr<SWidget> SPListEditorPanel::OnContextMenuOpen()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067283)

Комментарий исходника

```
Delegate to generate the context menu for the ListView
```

<a id="sym-1067323"></a>

## SPListEditorPanel::DetermineDeleteSelectedContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 249 · prototype

```
bool SPListEditorPanel::DetermineDeleteSelectedContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067268)

Комментарий исходника

```
Delegate that determines when the delete selected context button can be clicked
```

<a id="sym-1067324"></a>

## SPListEditorPanel::DetermineAddArrayContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 251 · prototype

```
bool SPListEditorPanel::DetermineAddArrayContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067280)

Комментарий исходника

```
Delegate that determines when the AddArray button can be clicked in the context menu
```

<a id="sym-1067325"></a>

## SPListEditorPanel::DetermineMoveUpContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 253 · prototype

```
bool SPListEditorPanel::DetermineMoveUpContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067270)

Комментарий исходника

```
Delegate for determining when MoveUp can be used
```

<a id="sym-1067326"></a>

## SPListEditorPanel::DetermineMoveDownContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 255 · prototype

```
bool SPListEditorPanel::DetermineMoveDownContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067272)

Комментарий исходника

```
Delegate for determining when MoveDown can be used
```

<a id="sym-1067327"></a>

## SPListEditorPanel::DetermineAddDictionaryContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 257 · prototype

```
bool SPListEditorPanel::DetermineAddDictionaryContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067274)

Комментарий исходника

```
Delegate for determining when AddDictionary can be used
```

<a id="sym-1067328"></a>

## SPListEditorPanel::DetermineAddStringContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 259 · prototype

```
bool SPListEditorPanel::DetermineAddStringContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067276)

Комментарий исходника

```
Delegate for determining when AddString can be used
```

<a id="sym-1067329"></a>

## SPListEditorPanel::DetermineAddBooleanContext

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 261 · prototype

```
bool SPListEditorPanel::DetermineAddBooleanContext() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067278)

Комментарий исходника

```
Delegate for determining when AddBoolean can be used
```

<a id="sym-1067330"></a>

## SPListEditorPanel::IsSearchBarEnabled

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 264 · prototype

```
bool SPListEditorPanel::IsSearchBarEnabled() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067289)

Комментарий исходника

```
Delegate to check if the SearchBar is/should be enabled
```

<a id="sym-1067331"></a>

## SPListEditorPanel::OnFilterTextChanged

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 266 · prototype

```
void SPListEditorPanel::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067290)

Комментарий исходника

```
Delegate to handle when the user changes filter text
```

<a id="sym-1067332"></a>

## SPListEditorPanel::MarkDirty

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 271 · prototype

```
void SPListEditorPanel::MarkDirty()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067287)

Комментарий исходника

```
Marks the widget as being dirty, forcing a prompt on saving before some actions
```

<a id="sym-1067333"></a>

## SPListEditorPanel::DisplayDeferredNotifications

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 275 · prototype

```
EActiveTimerReturnType SPListEditorPanel::DisplayDeferredNotifications(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067285)

Комментарий исходника

```
Displays queued notifications
```

<a id="sym-1067334"></a>

## SPListEditorPanel::PerformDisplayNotifications

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 277 · prototype

```
void SPListEditorPanel::PerformDisplayNotifications()
```

Комментарий исходника

```
Helper method to display queued notifications
```

<a id="sym-1067335"></a>

## SPListEditorPanel::ParseXmlTree

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 281 · prototype

```
bool SPListEditorPanel::ParseXmlTree(FXmlFile & Doc,FString & OutError)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067248)

Комментарий исходника

```
Helper method to parse through and load an Xml tree into an internal intermediate format for Slate
```

<a id="sym-1067336"></a>

## SPListEditorPanel::SerializePListNodes

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 283 · prototype

```
void SPListEditorPanel::SerializePListNodes(FArchive * Writer)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067257)

Комментарий исходника

```
Helper method to write out the contents of PListNodes using a valid FileWriter
```

<a id="sym-1067337"></a>

## SPListEditorPanel::ValidatePListNodes

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 285 · prototype

```
bool SPListEditorPanel::ValidatePListNodes()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067256)

Комментарий исходника

```
Helper function to check if PListNodes is valid (every element being valid)
```

<a id="sym-1067338"></a>

## SPListEditorPanel::DisplayNotification

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 287 · prototype

```
void SPListEditorPanel::DisplayNotification(const FText & ToDisplay,const ENTF_Types NotificationType=NTF_Normal)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067286)

Комментарий исходника

```
Helper function to display notifications in the current tab
```

<a id="sym-1067339"></a>

## SPListEditorPanel::ClearDirty

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 289 · prototype

```
void SPListEditorPanel::ClearDirty()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067288)

Комментарий исходника

```
Clears the dirty flag, internal use only
```

<a id="sym-1067340"></a>

## SPListEditorPanel::PromptSave

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 291 · prototype

```
bool SPListEditorPanel::PromptSave()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067260)

Комментарий исходника

```
Helper method to perform a save prompt. Returns true if the caller can pass the prompt and false if the caller should not continue its routine
```

<a id="sym-1067341"></a>

## SPListEditorPanel::PromptDelete

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 293 · prototype

```
bool SPListEditorPanel::PromptDelete()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067259)

Комментарий исходника

```
Helper method to prompt the user to delete element(s)
```

<a id="sym-1067342"></a>

## SPListEditorPanel::CheckFileExists

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 295 · prototype

```
bool SPListEditorPanel::CheckFileExists(FString Path)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067258)

Комментарий исходника

```
Helper method to check if a file exists
```

<a id="sym-1067343"></a>

## SPListEditorPanel::OpenFile

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 297 · prototype

```
bool SPListEditorPanel::OpenFile(FString FilePath)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067252)

Комментарий исходника

```
Helper function to open a file. Does not perform any checks before performing operation (such as bDirty)!!
```

<a id="sym-1067344"></a>

## SPListEditorPanel::BindCommands

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 299 · prototype

```
void SPListEditorPanel::BindCommands()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067241)

Комментарий исходника

```
Helper method to bind commands
```

<a id="sym-1067345"></a>

## SPListEditorPanel::FindParent

Source/Editor/PListEditor/Public/SPlistEditor.h, строка 301 · prototype

```
bool SPListEditorPanel::FindParent(const TSharedPtr<IPListNode> & InChildNode,TSharedPtr<IPListNode> & OutFoundNode) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067266)

Комментарий исходника

```
Helper function to search through nodes to find a specific node's parent
```

<a id="sym-1067346"></a>

## IMPLEMENT_MODULE

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FPackagesDialogModule,PackagesDialog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1067347"></a>

## FPackagesDialogModule::StartupModule

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 24 · function

```
void FPackagesDialogModule::StartupModule()
```

AST · строки 24–27

```
26 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw( this, &FPackagesDialogModule::OnModulesChanged )
```

<a id="sym-1067348"></a>

## FPackagesDialogModule::ShutdownModule

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 32 · function

```
void FPackagesDialogModule::ShutdownModule()
```

AST · строки 32–42

```
34 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll( this )
37 Объявляет — TSharedPtr< SWindow > PinnedEditorPackagesDialogWindow( EditorPackagesDialogWindow.Pin() );
38 Если ( PinnedEditorPackagesDialogWindow.IsValid() )
40   Вызывает PinnedEditorPackagesDialogWindow->DestroyWindowImmediately()
```

<a id="sym-1067349"></a>

## FPackagesDialogModule::CreatePackagesDialog

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 44 · function

```
void FPackagesDialogModule::CreatePackagesDialog(const FText & Title,const FText & Message,bool InReadOnly,bool InAllowSourceControlConnection,const FSimpleDelegate & InOnSourceControlStateChanged)
```

AST · строки 44–52

```
46 Записывает в PackageDialogTitle значение Title
47 Записывает в PackagesDialogWidget значение SNew(SPackagesDialog) .ReadOnly(InReadOnly) .AllowSourceControlConnection(InAllowSourceControlConnection) .Message(Message) .OnSourceControlStateChanged(InOnSourceControlStateChanged)
```

<a id="sym-1067350"></a>

## FPackagesDialogModule::ShowPackagesDialog

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 59 · function

```
EDialogReturnType FPackagesDialogModule::ShowPackagesDialog()
```

AST · строки 59–63

```
61 Объявляет — TSet<FString> DummyList;
62 Возвращает ShowPackagesDialog(DummyList)
```

<a id="sym-1067351"></a>

## FPackagesDialogModule::ShowPackagesDialog

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 71 · function

```
EDialogReturnType FPackagesDialogModule::ShowPackagesDialog(OUT TSet<FString> & InOutIgnoredPackages)
```

AST · строки 71–132

```
74 Вызывает check(!EditorPackagesDialogWindow.IsValid())
75 Вызывает check(PackagesDialogWidget.IsValid())
78 Вызывает PackagesDialogWidget->Reset()
81 Вызывает PackagesDialogWidget->PopulateIgnoreForSaveItems(InOutIgnoredPackages)
84 Объявляет — FVector2D WindowSize = DEFAULT_WINDOW_SIZE;
85 Если (PackagesDialogWidget->IsSourceControlConnectionAllowed())
88   Обновляет WindowSize операцией += с EXTRA_WINDOW_WIDTH
91 Объявляет — TSharedRef< SWindow > EditorPackagesDialogWindowRef = SNew(SWindow) .Title(PackageDialogTitle) .ClientSize(WindowSize);
96 Записывает в EditorPackagesDialogWindow значение EditorPackagesDialogWindowRef
99 Вызывает EditorPackagesDialogWindowRef->SetContent(PackagesDialogWidget.ToSharedRef())
102 Объявляет — TSharedPtr< SWidget > WidgetToFocusOn( PackagesDialogWidget->GetWidgetToFocusOnActivate() );
103 Если ( WidgetToFocusOn.IsValid() )
105   Вызывает EditorPackagesDialogWindowRef->SetWidgetToFocusOnActivate( WidgetToFocusOn )
109 Если (TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow())
111   Если (RootWindow->GetNativeWindow() && !RootWindow->GetNativeWindow()->IsForegroundWindow())
113     Вызывает RootWindow->DrawAttention(FWindowDrawAttentionParameters())
118 Вызывает GEditor->EditorAddModalWindow( EditorPackagesDialogWindowRef )
121 Вызывает CheckedPackages.Empty()
122 Вызывает UncheckedPackages.Empty()
123 Вызывает UndeterminedPackages.Empty()
126 Объявляет — const EDialogReturnType DialogReturnType = PackagesDialogWidget.Get()->GetReturnType(CheckedPackages, UncheckedPackages, UndeterminedPackages);
129 Вызывает PackagesDialogWidget->PopulateIgnoreForSaveArray(InOutIgnoredPackages)
131 Возвращает DialogReturnType
```

<a id="sym-1067352"></a>

## FPackagesDialogModule::RemovePackagesDialog

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 137 · function

```
void FPackagesDialogModule::RemovePackagesDialog()
```

AST · строки 137–148

```
139 Объявляет — const TSharedPtr<SWindow> PinnedWindow = EditorPackagesDialogWindow.Pin();
141 Вызывает check( PinnedWindow.IsValid() )
144 Если (PinnedWindow)
146   Вызывает PinnedWindow->RequestDestroyWindow()
```

<a id="sym-1067353"></a>

## FPackagesDialogModule::SetMessage

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 150 · function

```
void FPackagesDialogModule::SetMessage(const FText & InMessage)
```

AST · строки 150–154

```
152 Вызывает check(PackagesDialogWidget.IsValid())
153 Вызывает PackagesDialogWidget->SetMessage(InMessage)
```

<a id="sym-1067354"></a>

## FPackagesDialogModule::SetWarning

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 156 · function

```
void FPackagesDialogModule::SetWarning(const FText & InMessage)
```

AST · строки 156–160

```
158 Вызывает check(PackagesDialogWidget.IsValid())
159 Вызывает PackagesDialogWidget->SetWarning(InMessage)
```

<a id="sym-1067355"></a>

## FPackagesDialogModule::GetResults

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 168 · function

```
void FPackagesDialogModule::GetResults(OUT TArray<UPackage * > & OutPackages,ECheckBoxState InChecked)
```

AST · строки 168–191

```
170 Если (InChecked == ECheckBoxState::Checked)
172   Цикл — for(int32 PackageIndex = 0; PackageIndex < CheckedPackages.Num(); ++PackageIndex)
174     Вызывает OutPackages.Add(CheckedPackages[PackageIndex])
177 Иначе
177   Если (InChecked == ECheckBoxState::Unchecked)
179     Цикл — for(int32 PackageIndex = 0; PackageIndex < UncheckedPackages.Num(); ++PackageIndex)
181       Вызывает OutPackages.Add(UncheckedPackages[PackageIndex])
184   Иначе
184     Если (InChecked == ECheckBoxState::Undetermined)
186       Цикл — for(int32 PackageIndex = 0; PackageIndex < UndeterminedPackages.Num(); ++PackageIndex)
188         Вызывает OutPackages.Add(UndeterminedPackages[PackageIndex])
```

<a id="sym-1067356"></a>

## FPackagesDialogModule::RemoveAllPackageItems

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 196 · function

```
void FPackagesDialogModule::RemoveAllPackageItems()
```

AST · строки 196–199

```
198 Вызывает PackagesDialogWidget.Get()->RemoveAll()
```

<a id="sym-1067357"></a>

## FPackagesDialogModule::AddPackageItem

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 211 · function

```
void FPackagesDialogModule::AddPackageItem(UPackage * InPackage,ECheckBoxState InChecked,bool InDisabled,FString InIconName,FString InIconToolTip)
```

AST · строки 211–254

```
214 Объявляет — FString AssetDisplayName;
215 Объявляет — UE::Core::FVersePath VersePath;
216 Объявляет — FString OwnerName;
218 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
221 Если (UObject* FoundAsset = InPackage->FindAssetInPackage())
223   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(FoundAsset->GetClass());
224   Если (AssetTypeActions.IsValid())
226     Записывает в AssetDisplayName значение AssetTypeActions.Pin()->GetObjectDisplayName(FoundAsset)
228   Иначе
230     Записывает в AssetDisplayName значение FoundAsset->GetName()
233   Если (AssetToolsModule.Get().ShowingContentVersePath())
235     Записывает в VersePath значение FoundAsset->GetVersePath()
238   Записывает в OwnerName значение FoundAsset->GetOutermostObject()->GetName()
242 Если (AssetDisplayName.IsEmpty())
244   Записывает в AssetDisplayName значение FPackageName::GetShortName(InPackage->GetFName())
247 Объявляет — const FString& Extension = (InPackage->GetPackageFlags() & PKG_ContainsMap) ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
248 Объявляет — FString FileName = FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(InPackage->GetName(), Extension));
251 Вызывает FPaths::MakePlatformFilename(FileName)
253 Вызывает PackagesDialogWidget.Get()->Add(MakeShareable(new FPackageItem(InPackage, MoveTemp(AssetDisplayName), MoveTemp(FileName), MoveTemp(VersePath), MoveTemp(OwnerName), InChecked, InDisabled, MoveTemp(InIconName), MoveTemp(InIconToolTip))))
```

<a id="sym-1067358"></a>

## FPackagesDialogModule::AddButton

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 264 · function

```
void FPackagesDialogModule::AddButton(EDialogReturnType Type,const FText & Name,const FText & ToolTip,TAttribute<bool> Disabled)
```

AST · строки 264–268

```
266 Объявляет — EDialogButtonStyle Style = (Type == DRT_Save) || (Type == DRT_CheckOut) ? DBS_Primary : DBS_Normal;
267 Вызывает PackagesDialogWidget.Get()->AddButton(MakeShareable(new FPackageButton(this, Type, Style, Name, ToolTip, Disabled)))
```

<a id="sym-1067359"></a>

## FPackagesDialogModule::AddButton

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 279 · function

```
void FPackagesDialogModule::AddButton(EDialogReturnType Type,EDialogButtonStyle Style,const FText & Name,const FText & ToolTip,TAttribute<bool> Disabled)
```

AST · строки 279–282

```
281 Вызывает PackagesDialogWidget.Get()->AddButton(MakeShareable(new FPackageButton(this, Type, Style, Name, ToolTip, Disabled)))
```

<a id="sym-1067360"></a>

## FPackagesDialogModule::IsWindowInitialized

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 289 · function

```
bool FPackagesDialogModule::IsWindowInitialized() const
```

Возвращает результат EditorPackagesDialogWindow.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает EditorPackagesDialogWindow.IsValid()
```

<a id="sym-1067361"></a>

## FPackagesDialogModule::OnModulesChanged

Source/Editor/PackagesDialog/Private/PackagesDialog.cpp, строка 297 · function

```
void FPackagesDialogModule::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

AST · строки 297–300

```
298 Пустое тело функции.
```

<a id="sym-1067362"></a>

## FPackageItem::GetPackageObject

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 68 · function

```
UObject * FPackageItem::GetPackageObject() const
```

AST · строки 68–76

```
70 Объявляет — UObject* FoundObject = nullptr;
71 Если ( !FileName.StartsWith(TEXT("/Temp/Untitled")) )
73   Записывает в FoundObject значение Package->FindAssetInPackage()
75 Возвращает FoundObject
```

<a id="sym-1067363"></a>

## FPackageItem::HasMultipleAssets

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 78 · function

```
bool FPackageItem::HasMultipleAssets() const
```

AST · строки 78–102

```
80 Если ( !FileName.StartsWith(TEXT("/Temp/Untitled")) )
82   Объявляет — int32 NumAssets = 0;
83   Объявляет — int32 NumDeleted = 0;
84   Вызывает ForEachObjectWithPackage(Package, [&NumAssets,&NumDeleted](UObject* Obj) { if (Obj->IsAsset() && !UE::AssetRegistry::FFiltering::ShouldSkipAsset(Obj)) { ++NumAssets; if (!IsValid(Obj)) { ++NumDeleted; } } return true; }, EGetObjectsFlags::None)
98   Возвращает (NumAssets - NumDeleted) > 1
101 Возвращает false
```

<a id="sym-1067364"></a>

## FPackageItem::HasMultipleAssets::__anon0230df160102

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 85 · function

```
FPackageItem::HasMultipleAssets::__anon0230df160102(UObject* Obj)
```

Лямбда AST · строки 85–96

```
84 Захват лямбды — [&NumAssets,&NumDeleted]
86 Если (Obj->IsAsset() && !UE::AssetRegistry::FFiltering::ShouldSkipAsset(Obj))
88   Операция — ++NumAssets
90   Если (!IsValid(Obj))
92     Операция — ++NumDeleted
95 Возвращает true
```

<a id="sym-1067365"></a>

## FPackageItem::GetTypeNameAndColor

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 104 · function

```
bool FPackageItem::GetTypeNameAndColor(FText & OutName,FColor & OutColor) const
```

AST · строки 104–156

```
106 Если (HasMultipleAssets())
108   Записывает в OutColor значение FColor::White
109   Записывает в OutName значение LOCTEXT("MultipleAssets", "Multiple Assets")
110   Возвращает true
114 Если (!Object.IsValid())
116   Записывает в Object значение GetPackageObject()
119 Если (Object.IsValid(/*bEvenIfPendingKill*/true, /*bThreadsafeTest*/false))
122   Объявляет — UObject* ObjectPtr = Object.Get(/*bEvenIfPendingKill*/true);
124   Объявляет — FAssetData AssetData(ObjectPtr);
125   Записывает в OutName значение FText::FromString(AssetData.AssetClassPath.ToString())
127   Если (!IsValidChecked(ObjectPtr) || UPackage::IsEmptyPackage(GetPackage()))
129     Записывает в OutColor значение FColor::Red
131   Иначе
133     Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
134     Объявляет — const TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(ObjectPtr->GetClass()).Pin();
135     Если ( AssetTypeActions.IsValid() )
137       Записывает в OutColor значение AssetTypeActions->GetTypeColor()
139     Иначе
141       Записывает в OutColor значение FColor::White
144   Возвращает true
148 Записывает в OutName значение LOCTEXT("NoAssets", "Empty Package")
149 Записывает в OutColor значение FColor( // Copied from ContentBrowserCLR.cpp 127 + FColor::Red.R / 2, // Desaturate the colors a bit (GB colors were too.. much) 127 + FColor::Red.G / 2, 127 + FColor::Red.B / 2, 200)
155 Возвращает true
```

<a id="sym-1067366"></a>

## SPackagesDialog::Construct

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 163 · function

```
void SPackagesDialog::Construct(const FArguments & InArgs)
```

AST · строки 163–370

```
165 Записывает в bSortDirty значение false
166 Записывает в bReadOnly значение InArgs._ReadOnly.Get()
167 Записывает в bAllowSourceControlConnection значение InArgs._AllowSourceControlConnection.Get()
168 Записывает в Message значение InArgs._Message
169 Записывает в Warning значение InArgs._Warning
170 Записывает в OnSourceControlStateChanged значение InArgs._OnSourceControlStateChanged
171 Записывает в SortByColumn значение SPackagesDialogDefs::ColumnID_AssetLabel
172 Записывает в SortMode значение EColumnSortMode::Ascending
174 Записывает в ButtonsBox значение SNew( SHorizontalBox )
176 Если (bAllowSourceControlConnection)
178   Операция — ButtonsBox->AddSlot() .AutoWidth() .Padding( 2 ) [ SNew(SButton) .Text(LOCTEXT("ConnectToSourceControl", "Connect To Revision Control")) .ToolTipText(LOCTEXT("ConnectToSourceControl_Tooltip", "Connect to a revision control system for tracking changes to your content and levels.")) .ContentPadding(FMargin(10, 3)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Visibility(this, &SPackagesDialog::GetConnectToSourceControlVisibility) .OnClicked(this, &SPackagesDialog::OnConnectToSourceControlClicked) ]
193 Объявляет — TSharedRef< SHeaderRow > HeaderRowWidget = SNew( SHeaderRow );
195 Если (!bReadOnly)
198   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column( SPackagesDialogDefs::ColumnID_CheckBoxLabel ) [ SNew(SBox) .Padding(FMargin(6,3,6,3)) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda( [this]() { bool bAllChecked = true; bool bAllUnchecked = true; for (const TSharedPtr<FPackageItem>& Item : Items) { if (Item->GetState() != ECheckBoxState::Checked) { bAllChecked = false; } if (Item->GetState() != ECheckBoxState::Unchecked) { bAllUnchecked = false; } } if (bAllChecked) { return ECheckBoxState::Checked; } else if (bAllUnchecked) { return ECheckBoxState::Unchecked; } else { return ECheckBoxState::Undetermined; } } ) .OnCheckStateChanged_Lambda( [this](ECheckBoxState InNewState) { for (const TSharedPtr<FPackageItem>& Item : Items) { if (InNewState == ECheckBoxState::Checked) { if (Item->IsDisabled()) { Item->SetState(ECheckBoxState::Undetermined); } else { Item->SetState(ECheckBoxState::Checked); } } else { Item->SetState(ECheckBoxState::Unchecked); } } ItemListView->RequestListRefresh(); } ) ] ] .FixedWidth( SPackagesDialogDefs::CheckBoxColumnWidth ) )
269 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column( SPackagesDialogDefs::ColumnID_IconLabel ) [ SNew(SSpacer) ] .SortMode( this, &SPackagesDialog::GetColumnSortMode, SPackagesDialogDefs::ColumnID_IconLabel ) .OnSort( this, &SPackagesDialog::OnColumnSortModeChanged ) .FixedWidth( SPackagesDialogDefs::IconColumnWidth ) )
279 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column( SPackagesDialogDefs::ColumnID_AssetLabel ) .DefaultLabel( LOCTEXT("AssetColumnLabel", "Asset" ) ) .SortMode( this, &SPackagesDialog::GetColumnSortMode, SPackagesDialogDefs::ColumnID_AssetLabel ) .OnSort( this, &SPackagesDialog::OnColumnSortModeChanged ) .FillWidth( 5.0f ) )
297 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column( SPackagesDialogDefs::ColumnID_PackageLabel ) .DefaultLabel( LOCTEXT("FileColumnLabel", "File" ) ) .SortMode( this, &SPackagesDialog::GetColumnSortMode, SPackagesDialogDefs::ColumnID_PackageLabel ) .OnSort( this, &SPackagesDialog::OnColumnSortModeChanged ) .FillWidth( 7.0f ) )
305 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column( SPackagesDialogDefs::ColumnID_TypeLabel ) .DefaultLabel( LOCTEXT("TypeColumnLabel", "Type" ) ) .SortMode( this, &SPackagesDialog::GetColumnSortMode, SPackagesDialogDefs::ColumnID_TypeLabel ) .OnSort( this, &SPackagesDialog::OnColumnSortModeChanged ) .FillWidth( 2.0f ) )
313 Если (bAllowSourceControlConnection)
315   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SPackagesDialogDefs::ColumnID_CheckedOutByLabel) .DefaultLabel(LOCTEXT("CheckedOutByColumnLabel", "Checked Out By")) .SortMode(this, &SPackagesDialog::GetColumnSortMode, SPackagesDialogDefs::ColumnID_CheckedOutByLabel) .OnSort(this, &SPackagesDialog::OnColumnSortModeChanged) .FillWidth(4.0f) )
325 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f,0.0f,0.0f,8.0f) [ SNew(STextBlock) .Text(this, &SPackagesDialog::GetMessage) .AutoWrapText(true) ] +SVerticalBox::Slot() .FillHeight(0.8) [ SAssignNew(ItemListView, SListView< TSharedPtr<FPackageItem> >) .ListItemsSource(&Items) .OnGenerateRow(this, &SPackagesDialog::MakePackageListItemWidget) .OnContextMenuOpening(this, &SPackagesDialog::MakePackageListContextMenu) .HeaderRow( HeaderRowWidget ) .SelectionMode( ESelectionMode::Multi ) ] + SVerticalBox::Slot() .Padding(0, 16.0f, 0, 0) .AutoHeight() [ SNew(SWarningOrErrorBox) .Visibility(this, &SPackagesDialog::GetWarningVisibility) .Message(this, &SPackagesDialog::GetWarning) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ ButtonsBox.ToSharedRef() ] ] ]
```

<a id="sym-1067367"></a>

## SPackagesDialog::Construct::__anon0230df160202

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 208 · function

```
SPackagesDialog::Construct::__anon0230df160202()
```

Лямбда AST · строки 208–235

```
207 Захват лямбды — [this]
209 Объявляет — bool bAllChecked = true;
210 Объявляет — bool bAllUnchecked = true;
211 Перебор — for (const TSharedPtr<FPackageItem>& Item : Items)
213   Если (Item->GetState() != ECheckBoxState::Checked)
215     Записывает в bAllChecked значение false
217   Если (Item->GetState() != ECheckBoxState::Unchecked)
219     Записывает в bAllUnchecked значение false
223 Если (bAllChecked)
225   Возвращает ECheckBoxState::Checked
227 Иначе
227   Если (bAllUnchecked)
229     Возвращает ECheckBoxState::Unchecked
231   Иначе
233     Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1067368"></a>

## SPackagesDialog::Construct::__anon0230df160302

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 239 · function

```
SPackagesDialog::Construct::__anon0230df160302(ECheckBoxState InNewState)
```

Лямбда AST · строки 239–260

```
238 Захват лямбды — [this]
240 Перебор — for (const TSharedPtr<FPackageItem>& Item : Items)
242   Если (InNewState == ECheckBoxState::Checked)
244     Если (Item->IsDisabled())
246       Вызывает Item->SetState(ECheckBoxState::Undetermined)
248     Иначе
250       Вызывает Item->SetState(ECheckBoxState::Checked)
253   Иначе
255     Вызывает Item->SetState(ECheckBoxState::Unchecked)
259 Вызывает ItemListView->RequestListRefresh()
```

<a id="sym-1067369"></a>

## SPackagesDialog::RemoveAll

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 375 · function

```
void SPackagesDialog::RemoveAll()
```

Передаёт управление Items.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает Items.Reset()
```

<a id="sym-1067370"></a>

## SPackagesDialog::Add

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 385 · function

```
void SPackagesDialog::Add(TSharedPtr<FPackageItem> Item)
```

AST · строки 385–391

```
387 Объявляет — FSimpleDelegate RefreshCallback = FSimpleDelegate::CreateSP(this, &SPackagesDialog::RefreshButtons);
388 Вызывает Item->SetRefreshCallback(RefreshCallback)
389 Вызывает Items.Add(Item)
390 Вызывает RequestSort()
```

<a id="sym-1067371"></a>

## SPackagesDialog::AddButton

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 398 · function

```
void SPackagesDialog::AddButton(TSharedPtr<FPackageButton> Button)
```

AST · строки 398–416

```
400 Вызывает Buttons.Add(Button)
402 Операция — ButtonsBox->AddSlot() .AutoWidth() .Padding(5, 0) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get(), (Button->GetStyle() == DBS_Primary) ? "PrimaryButton" : "Button") .TextStyle(&FAppStyle::Get(), (Button->GetStyle() == DBS_Primary) ? "PrimaryButtonText" : "ButtonText") .Text(Button->GetName()) .ToolTipText(Button->GetToolTip()) .IsEnabled(Button.Get(), &FPackageButton::IsEnabled) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .OnClicked(Button.Get(), &FPackageButton::OnButtonClicked) ]
```

<a id="sym-1067372"></a>

## SPackagesDialog::SetMessage

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 423 · function

```
void SPackagesDialog::SetMessage(const FText & InMessage)
```

Выполняет присваивание Message из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–426

```
425 Записывает в Message значение InMessage
```

<a id="sym-1067373"></a>

## SPackagesDialog::SetWarning

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 433 · function

```
void SPackagesDialog::SetWarning(const FText & InWarning)
```

Выполняет присваивание Warning из InWarning. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в Warning значение InWarning
```

<a id="sym-1067374"></a>

## SPackagesDialog::GetReturnType

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 447 · function

```
EDialogReturnType SPackagesDialog::GetReturnType(OUT TArray<UPackage * > & OutCheckedPackages,OUT TArray<UPackage * > & OutUncheckedPackages,OUT TArray<UPackage * > & OutUndeterminedPackages)
```

AST · строки 447–483

```
450 Объявляет — EDialogReturnType ReturnType = DRT_None;
451 Цикл — for( int32 ButtonIndex = 0; ButtonIndex < Buttons.Num(); ++ButtonIndex)
453   Объявляет — FPackageButton& Button = *Buttons[ButtonIndex];
454   Если (Button.IsClicked())
456     Записывает в ReturnType значение Button.GetType()
457     Выходит из ближайшего цикла или switch — break;
462 Если (ReturnType != DRT_Cancel && ReturnType != DRT_None)
464   Цикл — for( int32 ItemIndex = 0; ItemIndex < Items.Num(); ++ItemIndex)
466     Объявляет — FPackageItem& item = *Items[ItemIndex];
467     Если (item.GetState() == ECheckBoxState::Checked)
469       Вызывает OutCheckedPackages.Add(item.GetPackage())
471     Иначе
471       Если (item.GetState() == ECheckBoxState::Unchecked)
473         Вызывает OutUncheckedPackages.Add(item.GetPackage())
475       Иначе
477         Вызывает OutUndeterminedPackages.Add(item.GetPackage())
482 Возвращает ReturnType
```

<a id="sym-1067375"></a>

## SPackagesDialog::GetWidgetToFocusOnActivate

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 490 · function

```
TSharedPtr<SWidget> SPackagesDialog::GetWidgetToFocusOnActivate() const
```

AST · строки 490–504

```
493 Объявляет — FChildren* ButtonBoxChildren = ButtonsBox->GetChildren();
494 Цикл — for( int ButtonIndex = 0; ButtonIndex < ButtonBoxChildren->Num(); ++ButtonIndex )
496   Объявляет — TSharedPtr<SWidget> ButtonWidget = ButtonBoxChildren->GetChildAt(ButtonIndex);
497   Если (ButtonWidget.IsValid() && ButtonWidget->GetVisibility() == EVisibility::Visible)
499     Возвращает ButtonWidget
503 Возвращает TSharedPtr< SWidget >()
```

<a id="sym-1067376"></a>

## SPackagesDialog::RefreshButtons

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 509 · function

```
void SPackagesDialog::RefreshButtons()
```

AST · строки 509–550

```
511 Объявляет — int32 CheckedItems = 0;
512 Объявляет — int32 UncheckedItems = 0;
513 Объявляет — int32 UndeterminedItems = 0;
516 Цикл — for( int32 ItemIndex = 0; ItemIndex < Items.Num(); ++ItemIndex)
518   Объявляет — FPackageItem& item = *Items[ItemIndex];
519   Если (item.GetState() == ECheckBoxState::Checked)
521     Операция — CheckedItems++
523   Иначе
523     Если (item.GetState() == ECheckBoxState::Unchecked)
525       Операция — UncheckedItems++
527     Иначе
529       Операция — UndeterminedItems++
534 Цикл — for( int32 ButtonIndex = 0; ButtonIndex < Buttons.Num(); ++ButtonIndex)
536   Объявляет — FPackageButton& Button = *Buttons[ButtonIndex];
537   Если (Button.GetType() == DRT_MakeWritable)
539     Вызывает Button.SetDisabled(UndeterminedItems == 0 && CheckedItems == 0)
541   Иначе
541     Если (Button.GetType() == DRT_CheckOut)
543       Вызывает Button.SetDisabled(CheckedItems == 0)
545     Иначе
545       Если (Button.GetType() == DRT_Skip)
547         Вызывает Button.SetDisabled(CheckedItems > 0)
```

<a id="sym-1067377"></a>

## SPackagesDialog::MakePackageListItemWidget

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 555 · function

```
TSharedRef<ITableRow> SPackagesDialog::MakePackageListItemWidget(TSharedPtr<FPackageItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 555–560

```
557 Возвращает SNew( SPackageItemsListRow, OwnerTable ) .PackagesDialog( SharedThis( this ) ) .Item( Item )
```

<a id="sym-1067378"></a>

## SPackagesDialog::GenerateWidgetForItemAndColumn

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 563 · function

```
TSharedRef<SWidget> SPackagesDialog::GenerateWidgetForItemAndColumn(TSharedPtr<FPackageItem> Item,const FName ColumnID) const
```

AST · строки 563–723

```
565 Вызывает check(Item.IsValid())
567 Объявляет — const FMargin RowPadding(3, 3, 3, 3);
569 Объявляет — TSharedPtr<SWidget> ItemContentWidget;
571 Если (ColumnID == SPackagesDialogDefs::ColumnID_CheckBoxLabel)
574   Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(10, 3, 6, 3)) [ SNew(SCheckBox) .IsChecked(Item.Get(), &FPackageItem::OnGetDisplayCheckState) .OnCheckStateChanged_Lambda( [this, WeakItem = Item.ToWeakPtr()](ECheckBoxState InNewState) { if (TSharedPtr<FPackageItem> PinnedItem = WeakItem.Pin()) { const bool bAllIfNone = false; const TArray<TSharedPtr<FPackageItem>> SelectedItems = this->GetSelectedItems(bAllIfNone); const bool bItemIsSelected = SelectedItems.Contains(PinnedItem); // If this item is selected, check/uncheck it together with all other checked items. if (bItemIsSelected) { for (const TSharedPtr<FPackageItem>& SelectedItem : SelectedItems) { SelectedItem->SetState(InNewState); } } // If this item is NOT in the current selection, just check/uncheck the current item. else { PinnedItem->SetState(InNewState); } } } ) ]
608 Иначе
608   Если (ColumnID == SPackagesDialogDefs::ColumnID_IconLabel)
611     Объявляет — const FSlateBrush* IconBrush = Item->GetIconName().IsEmpty() ? FStyleDefaults::GetNoBrush() : FAppStyle::GetBrush(*(Item->GetIconName()));
613     Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image( IconBrush ) .ToolTipText(FText::FromString(Item->GetToolTip())) .IsEnabled(!Item->IsDisabled()) ]
624   Иначе
624     Если (ColumnID == SPackagesDialogDefs::ColumnID_AssetLabel)
626       Объявляет — const FString& AssetDisplayName = Item->GetAssetDisplayName();
627       Объявляет — const FSlateIcon& AssetIcon = Item->GetAssetIcon();
628       Объявляет — FText TypeName;
629       Объявляет — FColor TypeColor;
630       Вызывает Item->GetTypeNameAndColor(TypeName, TypeColor)
632       Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(RowPadding) [ SNew(SBox) .MaxAspectRatio(1.f) .HeightOverride(16.f) .WidthOverride(16.f) [ SNew(SImage) .ToolTipText(TypeName) .ColorAndOpacity(TypeColor) .Image(AssetIcon.GetIcon()) .IsEnabled(!Item->IsDisabled()) ] ] +SHorizontalBox::Slot() .Padding(RowPadding) .FillWidth(1.f) [ SNew(STextBlock) .Text(FText::FromString(AssetDisplayName)) .IsEnabled(!Item->IsDisabled()) ]
660     Иначе
660       Если (ColumnID == SPackagesDialogDefs::ColumnID_OwnerLabel)
662         Объявляет — const FString& OwnerName = Item->GetOwnerName();
664         Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(FText::FromString(OwnerName)) .ToolTipText(FText::FromString(OwnerName)) .IsEnabled(!Item->IsDisabled()) ]
674       Иначе
674         Если (ColumnID == SPackagesDialogDefs::ColumnID_PackageLabel)
676           Объявляет — const FString& PackageName = Item->GetPackageName();
677           Объявляет — const FString& FileName = Item->GetFileName();
678           Объявляет — const UE::Core::FVersePath& VersePath = Item->GetVersePath();
681           Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(FText::FromString(VersePath.IsValid() ? VersePath.ToString() : PackageName)) .ToolTipText(FText::FromString(FileName)) .IsEnabled(!Item->IsDisabled()) ]
691         Иначе
691           Если (ColumnID == SPackagesDialogDefs::ColumnID_TypeLabel)
693             Объявляет — const FText PackageType = Item->GetTypeName();
695             Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(PackageType) .ToolTipText(PackageType) .IsEnabled(!Item->IsDisabled()) ]
705           Иначе
705             Если (ColumnID == SPackagesDialogDefs::ColumnID_CheckedOutByLabel)
707               Вызывает check(bAllowSourceControlConnection)
709               Объявляет — FString CheckedOutByString = Item->GetCheckedOutByString();
711               Записывает в ItemContentWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(FText::FromString(CheckedOutByString)) .ToolTipText(FText::FromString(CheckedOutByString)) .IsEnabled(!Item->IsDisabled()) ]
722 Возвращает ItemContentWidget.ToSharedRef()
```

<a id="sym-1067379"></a>

## SPackagesDialog::GenerateWidgetForItemAndColumn::__anon0230df160402

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 582 · function

```
SPackagesDialog::GenerateWidgetForItemAndColumn::__anon0230df160402(ECheckBoxState InNewState)
```

Лямбда AST · строки 582–603

```
581 Захват лямбды — [this, WeakItem = Item.ToWeakPtr()]
583 Если (TSharedPtr<FPackageItem> PinnedItem = WeakItem.Pin())
585   Объявляет — const bool bAllIfNone = false;
586   Объявляет — const TArray<TSharedPtr<FPackageItem>> SelectedItems = this->GetSelectedItems(bAllIfNone);
587   Объявляет — const bool bItemIsSelected = SelectedItems.Contains(PinnedItem);
590   Если (bItemIsSelected)
592     Перебор — for (const TSharedPtr<FPackageItem>& SelectedItem : SelectedItems)
594       Вызывает SelectedItem->SetState(InNewState)
598   Иначе
600     Вызывает PinnedItem->SetState(InNewState)
```

<a id="sym-1067380"></a>

## SPackagesDialog::MakePackageListContextMenu

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 725 · function

```
TSharedPtr<SWidget> SPackagesDialog::MakePackageListContextMenu() const
```

AST · строки 725–827

```
727 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
729 Объявляет — const TArray< TSharedPtr<FPackageItem> > SelectedItems = GetSelectedItems( false );
730 Если ( SelectedItems.Num() > 0 )
732   Вызывает MenuBuilder.BeginSection("FilePackage", LOCTEXT("PackageHeading", "Asset"))
734   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SCCDiffAgainstDepot", "Diff Against Depot"), LOCTEXT("SCCDiffAgainstDepotTooltip", "Look at differences between your version of the asset and that in revision control."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SPackagesDialog::ExecuteSCCDiffAgainstDepot ), FCanExecuteAction::CreateSP( this, &SPackagesDialog::CanExecuteSCCDiffAgainstDepot ) ) )
743   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SCCCopyFilePathToClipboard", "Copy File Path"), LOCTEXT("SCCCopyFilePathToClipboardTooltip", "Copies the file path on disk to the clipboard."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [SelectedItems] () { TArray<FString> Paths; Paths.Reserve(SelectedItems.Num()); for (const TSharedPtr<FPackageItem>& PackageItem: SelectedItems) { if (!PackageItem->GetFileName().IsEmpty()) { Paths.Add(PackageItem->GetFileName()); } } FPlatformApplicationMisc::ClipboardCopy(*FString::Join(Paths, LINE_TERMINATOR)); } ), FCanExecuteAction::CreateLambda( [SelectedItems] () { return Algo::AnyOf(SelectedItems, [](const TSharedPtr<FPackageItem>& PackageItem) { return !PackageItem->GetFileName().IsEmpty(); }); } ) ) )
770   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SCCCopyPackagePathToClipboard", "Copy Package Path"), LOCTEXT("SCCCopyPackagePathToClipboardTooltip", "Copies the package path to the clipboard."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [SelectedItems] () { TArray<FString> Paths; Paths.Reserve(SelectedItems.Num()); for (const TSharedPtr<FPackageItem>& PackageItem: SelectedItems) { if (!PackageItem->GetFileName().IsEmpty()) { Paths.Add(PackageItem->GetPackageName()); } } FPlatformApplicationMisc::ClipboardCopy(*FString::Join(Paths, LINE_TERMINATOR)); } ) ) )
791   Объявляет — const FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
792   Если (AssetToolsModule.Get().ShowingContentVersePath())
794     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SCCCopyVersePathToClipboard", "Copy Verse Path"), LOCTEXT("SCCCopyVersePathToClipboardTooltip", "Copies the Verse path to the clipboard."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SelectedItems]() { TArray<FString> VersePaths; VersePaths.Reserve(SelectedItems.Num()); for (const TSharedPtr<FPackageItem>& PackageItem: SelectedItems) { if (PackageItem->GetVersePath().IsValid()) { VersePaths.Add(PackageItem->GetVersePath().ToString()); } } FPlatformApplicationMisc::ClipboardCopy(*FString::Join(VersePaths, LINE_TERMINATOR)); } ), FCanExecuteAction::CreateLambda([SelectedItems]() { return Algo::AnyOf(SelectedItems, [](const TSharedPtr<FPackageItem>& PackageItem) { return PackageItem->GetVersePath().IsValid(); }); }) ) )
823   Вызывает MenuBuilder.EndSection()
826 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1067381"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160502

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 749 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160502()
```

Лямбда AST · строки 749–760

```
748 Захват лямбды — [SelectedItems]
750 Объявляет — TArray<FString> Paths;
751 Вызывает Paths.Reserve(SelectedItems.Num())
752 Перебор — for (const TSharedPtr<FPackageItem>& PackageItem: SelectedItems)
754   Если (!PackageItem->GetFileName().IsEmpty())
756     Вызывает Paths.Add(PackageItem->GetFileName())
759 Вызывает FPlatformApplicationMisc::ClipboardCopy(*FString::Join(Paths, LINE_TERMINATOR))
```

<a id="sym-1067382"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160602

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 762 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160602()
```

Лямбда AST · строки 762–767

```
761 Захват лямбды — [SelectedItems]
763 Возвращает Algo::AnyOf(SelectedItems, [](const TSharedPtr<FPackageItem>& PackageItem) { return !PackageItem->GetFileName().IsEmpty(); })
```

<a id="sym-1067383"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160602::__anon0230df160702

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 764 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160602::__anon0230df160702(const TSharedPtr<FPackageItem>& PackageItem)
```

Лямбда AST · строки 764–766

```
763 Захват лямбды — []
765 Возвращает !PackageItem->GetFileName().IsEmpty()
```

<a id="sym-1067384"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160802

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 776 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160802()
```

Лямбда AST · строки 776–787

```
775 Захват лямбды — [SelectedItems]
777 Объявляет — TArray<FString> Paths;
778 Вызывает Paths.Reserve(SelectedItems.Num())
779 Перебор — for (const TSharedPtr<FPackageItem>& PackageItem: SelectedItems)
781   Если (!PackageItem->GetFileName().IsEmpty())
783     Вызывает Paths.Add(PackageItem->GetPackageName())
786 Вызывает FPlatformApplicationMisc::ClipboardCopy(*FString::Join(Paths, LINE_TERMINATOR))
```

<a id="sym-1067385"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160902

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 800 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160902()
```

Лямбда AST · строки 800–811

```
799 Захват лямбды — [SelectedItems]
801 Объявляет — TArray<FString> VersePaths;
802 Вызывает VersePaths.Reserve(SelectedItems.Num())
803 Перебор — for (const TSharedPtr<FPackageItem>& PackageItem: SelectedItems)
805   Если (PackageItem->GetVersePath().IsValid())
807     Вызывает VersePaths.Add(PackageItem->GetVersePath().ToString())
810 Вызывает FPlatformApplicationMisc::ClipboardCopy(*FString::Join(VersePaths, LINE_TERMINATOR))
```

<a id="sym-1067386"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160a02

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 813 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160a02()
```

Лямбда AST · строки 813–818

```
812 Захват лямбды — [SelectedItems]
814 Возвращает Algo::AnyOf(SelectedItems, [](const TSharedPtr<FPackageItem>& PackageItem) { return PackageItem->GetVersePath().IsValid(); })
```

<a id="sym-1067387"></a>

## SPackagesDialog::MakePackageListContextMenu::__anon0230df160a02::__anon0230df160b02

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 815 · function

```
SPackagesDialog::MakePackageListContextMenu::__anon0230df160a02::__anon0230df160b02(const TSharedPtr<FPackageItem>& PackageItem)
```

Лямбда AST · строки 815–817

```
814 Захват лямбды — []
816 Возвращает PackageItem->GetVersePath().IsValid()
```

<a id="sym-1067388"></a>

## SPackagesDialog::CanExecuteSCCDiffAgainstDepot

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 829 · function

```
bool SPackagesDialog::CanExecuteSCCDiffAgainstDepot() const
```

AST · строки 829–832

```
831 Возвращает ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable()
```

<a id="sym-1067389"></a>

## SPackagesDialog::ExecuteSCCDiffAgainstDepot

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 834 · function

```
void SPackagesDialog::ExecuteSCCDiffAgainstDepot() const
```

AST · строки 834–852

```
836 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
838 Объявляет — const TArray< TSharedPtr<FPackageItem> > SelectedItems = GetSelectedItems( false );
839 Цикл — for(int32 ItemIdx=0; ItemIdx<SelectedItems.Num(); ItemIdx++)
841   Объявляет — const TSharedPtr<FPackageItem> SelectedItem = SelectedItems[ItemIdx];
842   Вызывает check( SelectedItem.IsValid() )
844   Объявляет — UObject* Object = SelectedItem->GetPackageObject();
845   Если ( Object )
847     Объявляет — const FString PackagePath = SelectedItem->GetFileName();
848     Объявляет — const FString PackageName = FPaths::GetBaseFilename( PackagePath );
849     Вызывает AssetToolsModule.Get().DiffAgainstDepot( Object, PackagePath, PackageName )
```

<a id="sym-1067390"></a>

## SPackagesDialog::GetSelectedItems

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 854 · function

```
TArray<TSharedPtr<FPackageItem>> SPackagesDialog::GetSelectedItems(bool bAllIfNone) const
```

AST · строки 854–865

```
857 Объявляет — TArray< TSharedPtr<FPackageItem> > SelectedItems = ItemListView->GetSelectedItems();
858 Если ( SelectedItems.Num() == 0 && bAllIfNone )
861   Записывает в SelectedItems значение Items
864 Возвращает SelectedItems
```

<a id="sym-1067391"></a>

## SPackagesDialog::Tick

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 867 · function

```
void SPackagesDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 867–880

```
869 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
871 Если (bSortDirty)
873   Записывает в bSortDirty значение false
876   Вызывает SortTree()
878   Вызывает ItemListView->RequestListRefresh()
```

<a id="sym-1067392"></a>

## SPackagesDialog::OnKeyDown

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 883 · function

```
FReply SPackagesDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 883–898

```
885 Если ( InKeyEvent.GetKey() == EKeys::Escape )
887   Цикл — for( int32 ButtonIndex = 0; ButtonIndex < Buttons.Num(); ++ButtonIndex )
889     Объявляет — FPackageButton& Button = *Buttons[ ButtonIndex ];
890     Если ( Button.GetType() == DRT_Cancel )
892       Возвращает Button.OnButtonClicked()
897 Возвращает SCompoundWidget::OnKeyDown( MyGeometry, InKeyEvent )
```

<a id="sym-1067393"></a>

## SPackagesDialog::GetConnectToSourceControlVisibility

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 900 · function

```
EVisibility SPackagesDialog::GetConnectToSourceControlVisibility() const
```

AST · строки 900–911

```
902 Если (bAllowSourceControlConnection)
904   Если (!ISourceControlModule::Get().IsEnabled() || !ISourceControlModule::Get().GetProvider().IsAvailable())
906     Возвращает EVisibility::Visible
910 Возвращает EVisibility::Collapsed
```

<a id="sym-1067394"></a>

## SPackagesDialog::OnConnectToSourceControlClicked

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 913 · function

```
FReply SPackagesDialog::OnConnectToSourceControlClicked() const
```

AST · строки 913–918

```
915 Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modal)
916 Вызывает OnSourceControlStateChanged.ExecuteIfBound()
917 Возвращает FReply::Handled()
```

<a id="sym-1067395"></a>

## SPackagesDialog::PopulateIgnoreForSaveItems

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 920 · function

```
void SPackagesDialog::PopulateIgnoreForSaveItems(const TSet<FString> & InIgnorePackages)
```

AST · строки 920–933

```
922 Цикл — for( auto ItItem=Items.CreateIterator(); ItItem; ++ItItem )
924   Объявляет — const FString& ItemName = (*ItItem)->GetFileName();
926   Объявляет — const ECheckBoxState CheckedStatus = (InIgnorePackages.Find(ItemName) != NULL) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked;
928   Если (!(*ItItem)->IsDisabled())
930     Вызывает (*ItItem)->SetState(CheckedStatus)
```

<a id="sym-1067396"></a>

## SPackagesDialog::PopulateIgnoreForSaveArray

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 935 · function

```
void SPackagesDialog::PopulateIgnoreForSaveArray(OUT TSet<FString> & InOutIgnorePackages) const
```

AST · строки 935–948

```
937 Цикл — for( auto ItItem=Items.CreateConstIterator(); ItItem; ++ItItem )
939   Если ((*ItItem)->GetState()==ECheckBoxState::Unchecked)
941     Вызывает InOutIgnorePackages.Add( (*ItItem)->GetFileName() )
943   Иначе
945     Вызывает InOutIgnorePackages.Remove( (*ItItem)->GetFileName() )
```

<a id="sym-1067397"></a>

## SPackagesDialog::Reset

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 950 · function

```
void SPackagesDialog::Reset()
```

AST · строки 950–956

```
952 Цикл — for( int32 ButtonIndex = 0; ButtonIndex < Buttons.Num(); ++ButtonIndex)
954   Вызывает Buttons[ButtonIndex]->Reset()
```

<a id="sym-1067398"></a>

## SPackagesDialog::GetMessage

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 958 · function

```
FText SPackagesDialog::GetMessage() const
```

AST · строки 958–961

```
960 Возвращает Message
```

<a id="sym-1067399"></a>

## SPackagesDialog::GetWarning

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 963 · function

```
FText SPackagesDialog::GetWarning() const
```

AST · строки 963–966

```
965 Возвращает Warning
```

<a id="sym-1067400"></a>

## SPackagesDialog::GetWarningVisibility

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 968 · function

```
EVisibility SPackagesDialog::GetWarningVisibility() const
```

AST · строки 968–971

```
970 Возвращает (Warning.IsEmpty()) ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-1067401"></a>

## SPackagesDialog::GetColumnSortMode

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 973 · function

```
EColumnSortMode::Type SPackagesDialog::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 973–981

```
975 Если ( SortByColumn != ColumnId )
977   Возвращает EColumnSortMode::None
980 Возвращает SortMode
```

<a id="sym-1067402"></a>

## SPackagesDialog::OnColumnSortModeChanged

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 983 · function

```
void SPackagesDialog::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 983–989

```
985 Записывает в SortByColumn значение ColumnId
986 Записывает в SortMode значение InSortMode
988 Вызывает RequestSort()
```

<a id="sym-1067403"></a>

## SPackagesDialog::RequestSort

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 991 · function

```
void SPackagesDialog::RequestSort()
```

Выполняет присваивание bSortDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 991–994

```
993 Записывает в bSortDirty значение true
```

<a id="sym-1067404"></a>

## SPackagesDialog::SortTree

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 996 · function

```
void SPackagesDialog::SortTree()
```

AST · строки 996–1105

```
998 Объявляет — int32 Sign;
999 Если (SortMode == EColumnSortMode::Ascending)
1001   Записывает в Sign значение 1
1003 Иначе
1003   Если (SortMode == EColumnSortMode::Descending)
1005     Записывает в Sign значение -1
1007   Иначе
1009     Завершает вызов без значения
1012 Объявляет — constexpr int32 MaxComparers = 3;
1013 Объявляет — TArray<TFunction<int32(const TSharedPtr<FPackageItem>&, const TSharedPtr<FPackageItem>&)>, TInlineAllocator<MaxComparers>> CompareColumns;
1014 Вызывает CompareColumns.Reserve(MaxComparers)
1016 Объявляет — auto CompareAssetColumn = [](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { return A->GetAssetDisplayName().Compare(B->GetAssetDisplayName()); };
1022 Объявляет — auto ComparePackageColumn = [](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { if (A->GetVersePath().IsValid() && B->GetVersePath().IsValid()) { return A->GetVersePath().Compare(B->GetVersePath()); } else if (A->GetVersePath().IsValid()) { return A->GetVersePath().ToString().Compare(B->GetPackageName()); } else if (B->GetVersePath().IsValid()) { return A->GetPackageName().Compare(B->GetVersePath().ToString()); } else { return A->GetPackageName().Compare(B->GetPackageName()); } };
1042 Если (SortByColumn == SPackagesDialogDefs::ColumnID_AssetLabel)
1044   Вызывает CompareColumns.Emplace(MoveTemp(CompareAssetColumn))
1047   Вызывает CompareColumns.Emplace(MoveTemp(ComparePackageColumn))
1049 Иначе
1049   Если (SortByColumn == SPackagesDialogDefs::ColumnID_PackageLabel)
1051     Вызывает CompareColumns.Emplace(MoveTemp(ComparePackageColumn))
1053   Иначе
1055     Если (SortByColumn == SPackagesDialogDefs::ColumnID_IconLabel)
1057       Вызывает CompareColumns.Emplace([](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { return A->GetIconName().Compare(B->GetIconName()); })
1062     Иначе
1062       Если (SortByColumn == SPackagesDialogDefs::ColumnID_OwnerLabel)
1064         Вызывает CompareColumns.Emplace([](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { return A->GetOwnerName().Compare(B->GetOwnerName()); })
1069       Иначе
1069         Если (SortByColumn == SPackagesDialogDefs::ColumnID_TypeLabel)
1071           Вызывает CompareColumns.Emplace([](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { return A->GetTypeName().CompareTo(B->GetTypeName()); })
1076         Иначе
1076           Если (SortByColumn == SPackagesDialogDefs::ColumnID_CheckedOutByLabel)
1078             Вызывает CompareColumns.Emplace([](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { return A->GetCheckedOutByString().Compare(B->GetCheckedOutByString()); })
1083           Иначе
1085             Завершает вызов без значения
1089     Вызывает CompareColumns.Emplace(MoveTemp(CompareAssetColumn))
1090     Вызывает CompareColumns.Emplace(MoveTemp(ComparePackageColumn))
1093 Вызывает Items.Sort([&CompareColumns, Sign](const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B) { for (const TFunction<int32(const TSharedPtr<FPackageItem>&, const TSharedPtr<FPackageItem>&)>& CompareColumn : CompareColumns) { const int32 Result = CompareColumn(A, B); if (Result != 0) { return Sign * Result < 0; } } return false; })
```

<a id="sym-1067405"></a>

## SPackagesDialog::SortTree::__anon0230df160c02

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1017 · function

```
SPackagesDialog::SortTree::__anon0230df160c02(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1017–1019

```
1016 Захват лямбды — []
1018 Возвращает A->GetAssetDisplayName().Compare(B->GetAssetDisplayName())
```

<a id="sym-1067406"></a>

## SPackagesDialog::SortTree::__anon0230df160d02

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1023 · function

```
SPackagesDialog::SortTree::__anon0230df160d02(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1023–1040

```
1022 Захват лямбды — []
1024 Если (A->GetVersePath().IsValid() && B->GetVersePath().IsValid())
1026   Возвращает A->GetVersePath().Compare(B->GetVersePath())
1028 Иначе
1028   Если (A->GetVersePath().IsValid())
1030     Возвращает A->GetVersePath().ToString().Compare(B->GetPackageName())
1032   Иначе
1032     Если (B->GetVersePath().IsValid())
1034       Возвращает A->GetPackageName().Compare(B->GetVersePath().ToString())
1036     Иначе
1038       Возвращает A->GetPackageName().Compare(B->GetPackageName())
```

<a id="sym-1067407"></a>

## SPackagesDialog::SortTree::__anon0230df160e02

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1058 · function

```
SPackagesDialog::SortTree::__anon0230df160e02(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1058–1060

```
1057 Захват лямбды — []
1059 Возвращает A->GetIconName().Compare(B->GetIconName())
```

<a id="sym-1067408"></a>

## SPackagesDialog::SortTree::__anon0230df160f02

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1065 · function

```
SPackagesDialog::SortTree::__anon0230df160f02(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1065–1067

```
1064 Захват лямбды — []
1066 Возвращает A->GetOwnerName().Compare(B->GetOwnerName())
```

<a id="sym-1067409"></a>

## SPackagesDialog::SortTree::__anon0230df161002

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1072 · function

```
SPackagesDialog::SortTree::__anon0230df161002(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1072–1074

```
1071 Захват лямбды — []
1073 Возвращает A->GetTypeName().CompareTo(B->GetTypeName())
```

<a id="sym-1067410"></a>

## SPackagesDialog::SortTree::__anon0230df161102

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1079 · function

```
SPackagesDialog::SortTree::__anon0230df161102(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1079–1081

```
1078 Захват лямбды — []
1080 Возвращает A->GetCheckedOutByString().Compare(B->GetCheckedOutByString())
```

<a id="sym-1067411"></a>

## SPackagesDialog::SortTree::__anon0230df161202

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1094 · function

```
SPackagesDialog::SortTree::__anon0230df161202(const TSharedPtr<FPackageItem>& A, const TSharedPtr<FPackageItem>& B)
```

Лямбда AST · строки 1094–1104

```
1093 Захват лямбды — [&CompareColumns, Sign]
1095 Перебор — for (const TFunction<int32(const TSharedPtr<FPackageItem>&, const TSharedPtr<FPackageItem>&)>& CompareColumn : CompareColumns)
1097   Объявляет — const int32 Result = CompareColumn(A, B);
1098   Если (Result != 0)
1100     Возвращает Sign * Result < 0
1103 Возвращает false
```

<a id="sym-1067412"></a>

## SPackageItemsListRow::Construct

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1107 · function

```
void SPackageItemsListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1107–1115

```
1109 Записывает в PackagesDialogWeak значение InArgs._PackagesDialog
1110 Записывает в Item значение InArgs._Item
1112 Вызывает SMultiColumnTableRow< TSharedPtr<FPackageItem> >::Construct( FSuperRowType::FArguments() ,InOwnerTableView )
```

<a id="sym-1067413"></a>

## SPackageItemsListRow::GenerateWidgetForColumn

Source/Editor/PackagesDialog/Private/SPackagesDialog.cpp, строка 1117 · function

```
TSharedRef<SWidget> SPackageItemsListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1117–1128

```
1120 Объявляет — auto PackagesDialogShared = PackagesDialogWeak.Pin();
1121 Если (PackagesDialogShared.IsValid())
1123   Возвращает PackagesDialogShared->GenerateWidgetForItemAndColumn( Item, ColumnName )
1127 Возвращает SNullWidget::NullWidget
```

<a id="sym-1067414"></a>

## FPackageButton::FPackageButton

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 54 · function

```
FPackageButton::FPackageButton(FPackagesDialogModule * InModule,EDialogReturnType InType,EDialogButtonStyle InStyle,const FText & InName,const FText & InToolTip,TAttribute<bool> InDisabled=false)
```

AST · строки 54–62

```
55 Инициализирует — : Module(InModule) , Name(InName) , ToolTip(InToolTip) , Type(InType) , Style(InStyle) , Clicked(false) , Disabled(InDisabled)
62 Пустое тело функции.
```

<a id="sym-1067415"></a>

## FPackageButton::OnButtonClicked

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 67 · function

```
FReply FPackageButton::OnButtonClicked()
```

AST · строки 67–75

```
69 Записывает в Clicked значение true
70 Если (Module)
72   Вызывает Module->RemovePackagesDialog()
74 Возвращает FReply::Handled()
```

<a id="sym-1067416"></a>

## FPackageButton::IsEnabled

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 82 · function

```
bool FPackageButton::IsEnabled() const
```

AST · строки 82–82

```
82 Возвращает !Disabled.Get()
```

<a id="sym-1067417"></a>

## FPackageButton::GetName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 89 · function

```
FText FPackageButton::GetName() const
```

AST · строки 89–89

```
89 Возвращает Name
```

<a id="sym-1067418"></a>

## FPackageButton::GetToolTip

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 96 · function

```
FText FPackageButton::GetToolTip() const
```

AST · строки 96–96

```
96 Возвращает ToolTip
```

<a id="sym-1067419"></a>

## FPackageButton::IsClicked

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 103 · function

```
bool FPackageButton::IsClicked() const
```

AST · строки 103–103

```
103 Возвращает Clicked
```

<a id="sym-1067420"></a>

## FPackageButton::GetType

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 110 · function

```
EDialogReturnType FPackageButton::GetType() const
```

AST · строки 110–110

```
110 Возвращает Type
```

<a id="sym-1067421"></a>

## FPackageButton::GetStyle

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 117 · function

```
EDialogButtonStyle FPackageButton::GetStyle() const
```

AST · строки 117–117

```
117 Возвращает Style
```

<a id="sym-1067422"></a>

## FPackageButton::SetDisabled

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 124 · function

```
void FPackageButton::SetDisabled(bool InDisabled)
```

AST · строки 124–130

```
126 Если ( !Disabled.IsBound() )
128   Вызывает Disabled.Set( InDisabled )
```

<a id="sym-1067423"></a>

## FPackageButton::Reset

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 135 · function

```
void FPackageButton::Reset()
```

Выполняет присваивание Clicked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в Clicked значение false
```

<a id="sym-1067424"></a>

## FPackageItem::FPackageItem

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 156 · function

```
FPackageItem::FPackageItem(UPackage * InPackage,FString && InAssetDisplayName,FString && InFileName,UE::Core::FVersePath && InVersePath,FString && InOwnerName,ECheckBoxState InState,bool InDisabled,FString && InIconName,FString && InIconToolTip)
```

AST · строки 156–185

```
157 Инициализирует — : Package(InPackage) , AssetDisplayName(MoveTemp(InAssetDisplayName)) , PackageName(FPackageName::ObjectPathToPackageName(InPackage->GetName())) , FileName(MoveTemp(InFileName)) , VersePath(MoveTemp(InVersePath)) , OwnerName(MoveTemp(InOwnerName)) , State(InState) , Disabled(InDisabled) , IconName(MoveTemp(InIconName)) , IconToolTip(MoveTemp(InIconToolTip))
169 Если (State == ECheckBoxState::Checked && Disabled)
171   Записывает в State значение ECheckBoxState::Undetermined
175 Если (const UObject* AssetObject = GetPackageObject())
177   Записывает в AssetIcon значение FSlateIconFinder::FindIconForClass(AssetObject->GetClass())
181 Если (!AssetIcon.IsSet())
183   Записывает в AssetIcon значение FSlateIconFinder::FindIconForClass(UObject::StaticClass())
```

<a id="sym-1067425"></a>

## FPackageItem::GetAssetIcon

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 190 · function

```
const FSlateIcon & FPackageItem::GetAssetIcon() const
```

Границы Ctags · строки 190–190

```
190 Возвращает AssetIcon
```

<a id="sym-1067426"></a>

## FPackageItem::OnGetDisplayCheckState

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 197 · function

```
ECheckBoxState FPackageItem::OnGetDisplayCheckState() const
```

AST · строки 197–201

```
199 Вызывает RefreshButtonCallback.ExecuteIfBound()
200 Возвращает State
```

<a id="sym-1067427"></a>

## FPackageItem::OnDisplayCheckStateChanged

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 208 · function

```
void FPackageItem::OnDisplayCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 208–217

```
210 Записывает в State значение InNewState
213 Если ( State == ECheckBoxState::Checked && Disabled )
215   Записывает в State значение ECheckBoxState::Undetermined
```

<a id="sym-1067428"></a>

## FPackageItem::SetRefreshCallback

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 224 · function

```
void FPackageItem::SetRefreshCallback(FSimpleDelegate InRefreshButtonCallback)
```

Выполняет присваивание RefreshButtonCallback из InRefreshButtonCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–227

```
226 Записывает в RefreshButtonCallback значение InRefreshButtonCallback
```

<a id="sym-1067429"></a>

## FPackageItem::GetState

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 234 · function

```
ECheckBoxState FPackageItem::GetState() const
```

AST · строки 234–234

```
234 Возвращает State
```

<a id="sym-1067430"></a>

## FPackageItem::GetPackage

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 241 · function

```
UPackage * FPackageItem::GetPackage() const
```

AST · строки 241–241

```
241 Возвращает Package
```

<a id="sym-1067431"></a>

## FPackageItem::GetPackageObject

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 248 · prototype

```
UObject * FPackageItem::GetPackageObject() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067362)

Комментарий исходника

```
Get the object belonging to the package, if any

@return the object which is in the package, if any
```

<a id="sym-1067432"></a>

## FPackageItem::HasMultipleAssets

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 256 · prototype

```
bool FPackageItem::HasMultipleAssets() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067363)

Комментарий исходника

```
Get whether the package contains multiple assets

@return whether the package contains multiple assets
```

<a id="sym-1067433"></a>

## FPackageItem::IsDisabled

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 263 · function

```
bool FPackageItem::IsDisabled() const
```

AST · строки 263–263

```
263 Возвращает Disabled
```

<a id="sym-1067434"></a>

## FPackageItem::GetAssetDisplayName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 270 · function

```
const FString & FPackageItem::GetAssetDisplayName() const
```

Границы Ctags · строки 270–270

```
270 Возвращает AssetDisplayName
```

<a id="sym-1067435"></a>

## FPackageItem::GetPackageName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 277 · function

```
const FString & FPackageItem::GetPackageName() const
```

Границы Ctags · строки 277–277

```
277 Возвращает PackageName
```

<a id="sym-1067436"></a>

## FPackageItem::GetFileName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 284 · function

```
const FString & FPackageItem::GetFileName() const
```

Границы Ctags · строки 284–284

```
284 Возвращает FileName
```

<a id="sym-1067437"></a>

## FPackageItem::GetVersePath

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 291 · function

```
const UE::Core::FVersePath & FPackageItem::GetVersePath() const
```

Границы Ctags · строки 291–291

```
291 Возвращает VersePath
```

<a id="sym-1067438"></a>

## FPackageItem::GetOwnerName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 298 · function

```
const FString & FPackageItem::GetOwnerName() const
```

Границы Ctags · строки 298–298

```
298 Возвращает OwnerName
```

<a id="sym-1067439"></a>

## FPackageItem::GetIconName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 305 · function

```
const FString & FPackageItem::GetIconName() const
```

Границы Ctags · строки 305–305

```
305 Возвращает IconName
```

<a id="sym-1067440"></a>

## FPackageItem::GetCheckedOutByString

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 312 · function

```
FString FPackageItem::GetCheckedOutByString() const
```

AST · строки 312–345

```
314 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
315 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Package, EStateCacheUsage::Use);
317 Объявляет — FString CheckedOutBy;
318 Если (SourceControlState.IsValid())
320   Вызывает SourceControlState->IsCheckedOutOther(&CheckedOutBy)
323   Если (!CheckedOutBy.Len())
326     Если (SourceControlState->IsModifiedInOtherBranch())
328       Объявляет — FString HeadBranch, HeadAction;
329       Объявляет — int32 HeadCL;
330       Вызывает SourceControlState->GetOtherBranchHeadModification(HeadBranch, HeadAction, HeadCL)
332       Объявляет — FNumberFormattingOptions NoCommas;
333       Записывает в NoCommas.UseGrouping значение false
334       Возвращает FString::Format(TEXT("Modified in {0} CL:{1} ({2})"), { HeadBranch, FText::AsNumber(HeadCL, &NoCommas).ToString(), HeadAction })
337     Если (SourceControlState->IsCheckedOutInOtherBranch())
339       Возвращает SourceControlState->GetOtherUserBranchCheckedOuts()
344 Возвращает CheckedOutBy
```

<a id="sym-1067441"></a>

## FPackageItem::GetTypeNameAndColor

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 355 · prototype

```
bool FPackageItem::GetTypeNameAndColor(FText & OutName,FColor & OutColor) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067365)

Комментарий исходника

```
Gets the type name and color of the package item

@param OutName	FText into which the type name will be placed, or an empty string if type cannot be obtained
@param OutColor	FColor into which the type color will be placed

@return Whether the details were successfully fetched.
```

<a id="sym-1067442"></a>

## FPackageItem::GetTypeName

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 362 · function

```
FText FPackageItem::GetTypeName() const
```

AST · строки 362–368

```
364 Объявляет — FText OutName;
365 Объявляет — FColor OutColor;
366 Вызывает GetTypeNameAndColor(OutName, OutColor)
367 Возвращает OutName
```

<a id="sym-1067443"></a>

## FPackageItem::GetToolTip

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 375 · function

```
FString FPackageItem::GetToolTip() const
```

AST · строки 375–375

```
375 Возвращает IconToolTip
```

<a id="sym-1067444"></a>

## FPackageItem::SetState

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 382 · function

```
void FPackageItem::SetState(ECheckBoxState NewState)
```

Выполняет присваивание State из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–382

```
382 Записывает в State значение NewState
```

<a id="sym-1067445"></a>

## SPackagesDialog::SLATE_BEGIN_ARGS

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 408 · function

```
SPackagesDialog::SLATE_BEGIN_ARGS(SPackagesDialog)
```

AST · строки 408–413

```
409 Инициализирует — : _ReadOnly(false) , _AllowSourceControlConnection(false) , _Message() , _Warning()
413 Пустое тело функции.
```

<a id="sym-1067446"></a>

## SPackagesDialog::SLATE_ATTRIBUTE

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 416 · prototype

```
SPackagesDialog::SLATE_ATTRIBUTE(bool,ReadOnly)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
When true, this dialog only shows a list of packages without the ability to filter
```

<a id="sym-1067447"></a>

## SPackagesDialog::GenerateWidgetForItemAndColumn

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 447 · prototype

```
TSharedRef<SWidget> SPackagesDialog::GenerateWidgetForItemAndColumn(TSharedPtr<FPackageItem> Item,const FName ColumnID) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067378)

Комментарий исходника

```
Create and return a widget for the given item and column ID

@param	Item		The item being queried
@param	ColumnID	The column ID being queried

@return	The widget which was created
```

<a id="sym-1067448"></a>

## SPackagesDialog::RemoveAll

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 452 · prototype

```
void SPackagesDialog::RemoveAll()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067369)

Комментарий исходника

```
Removes all checkbox items from the dialog
```

<a id="sym-1067449"></a>

## SPackagesDialog::Add

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 459 · prototype

```
void SPackagesDialog::Add(TSharedPtr<FPackageItem> Item)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067370)

Комментарий исходника

```
Adds a new checkbox item to the dialog

@param	Item	The item to be added
```

<a id="sym-1067450"></a>

## SPackagesDialog::AddButton

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 466 · prototype

```
void SPackagesDialog::AddButton(TSharedPtr<FPackageButton> Button)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067371)

Комментарий исходника

```
Adds a new button to the dialog

@param	Button	The button to be added
```

<a id="sym-1067451"></a>

## SPackagesDialog::SetMessage

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 473 · prototype

```
void SPackagesDialog::SetMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067372)

Комментарий исходника

```
Sets the message of the widget

@param	InMessage	The string that the message should be set to
```

<a id="sym-1067452"></a>

## SPackagesDialog::SetWarning

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 480 · prototype

```
void SPackagesDialog::SetWarning(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067373)

Комментарий исходника

```
Sets the warning message of the widget

@param	InMessage	The string that the warning message should be set to
```

<a id="sym-1067453"></a>

## SPackagesDialog::GetReturnType

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 491 · prototype

```
EDialogReturnType SPackagesDialog::GetReturnType(OUT TArray<UPackage * > & OutCheckedPackages,OUT TArray<UPackage * > & OutUncheckedPackages,OUT TArray<UPackage * > & OutUndeterminedPackages)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067374)

Комментарий исходника

```
Gets the return type of the dialog and it populates the package array results

@param	OutCheckedPackages		Will be populated with the checked packages
@param	OutUncheckedPackages	Will be populated with the unchecked packages
@param	OutUndeterminedPackages	Will be populated with the undetermined packages

@return	returns the button that was pressed to remove the dialog
```

<a id="sym-1067454"></a>

## SPackagesDialog::GetWidgetToFocusOnActivate

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 498 · prototype

```
TSharedPtr<SWidget> SPackagesDialog::GetWidgetToFocusOnActivate() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067375)

Комментарий исходника

```
Gets the widget which is to have keyboard focus on activating the dialog

@return	returns the widget
```

<a id="sym-1067455"></a>

## SPackagesDialog::GetConnectToSourceControlVisibility

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 503 · prototype

```
EVisibility SPackagesDialog::GetConnectToSourceControlVisibility() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067393)

Комментарий исходника

```
Get the visibility of the 'Connect to Source Control' button
```

<a id="sym-1067456"></a>

## SPackagesDialog::OnConnectToSourceControlClicked

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 508 · prototype

```
FReply SPackagesDialog::OnConnectToSourceControlClicked() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067394)

Комментарий исходника

```
Delegate used when the 'Connect to Source Control' button is clicked
```

<a id="sym-1067457"></a>

## SPackagesDialog::PopulateIgnoreForSaveItems

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 514 · prototype

```
void SPackagesDialog::PopulateIgnoreForSaveItems(const TSet<FString> & InIgnorePackages)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067395)

Комментарий исходника

```
Populate the items with their current ignore status
@param	InIgnorePackages	Container to populate the items from.
```

<a id="sym-1067458"></a>

## SPackagesDialog::PopulateIgnoreForSaveArray

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 520 · prototype

```
void SPackagesDialog::PopulateIgnoreForSaveArray(OUT TSet<FString> & InOutIgnorePackages) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067396)

Комментарий исходника

```
Populate current ignore status array with the item status
@param	InOutIgnorePackages	Container to populate with the current ignore status of the items.
```

<a id="sym-1067459"></a>

## SPackagesDialog::Reset

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 525 · prototype

```
void SPackagesDialog::Reset()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067397)

Комментарий исходника

```
Reset the state of this dialogs buttons
```

<a id="sym-1067460"></a>

## SPackagesDialog::IsSourceControlConnectionAllowed

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 530 · function

```
bool SPackagesDialog::IsSourceControlConnectionAllowed() const
```

AST · строки 530–530

```
530 Возвращает bAllowSourceControlConnection
```

<a id="sym-1067461"></a>

## SPackagesDialog::Tick

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 535 · prototype

```
void SPackagesDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067391)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1067462"></a>

## SPackagesDialog::OnKeyDown

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 536 · prototype

```
FReply SPackagesDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067392)

<a id="sym-1067463"></a>

## SPackagesDialog::RefreshButtons

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 542 · prototype

```
void SPackagesDialog::RefreshButtons()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067376)

Комментарий исходника

```
Called when the checkbox items have changed state
```

<a id="sym-1067464"></a>

## SPackagesDialog::MakePackageListItemWidget

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 547 · prototype

```
TSharedRef<ITableRow> SPackagesDialog::MakePackageListItemWidget(TSharedPtr<FPackageItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067377)

Комментарий исходника

```
Makes the widget for the checkbox items in the list view
```

<a id="sym-1067465"></a>

## SPackagesDialog::MakePackageListContextMenu

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 552 · prototype

```
TSharedPtr<SWidget> SPackagesDialog::MakePackageListContextMenu() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067380)

Комментарий исходника

```
Makes the widget for the context menu in the list view
```

<a id="sym-1067466"></a>

## SPackagesDialog::CanExecuteSCCDiffAgainstDepot

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 557 · prototype

```
bool SPackagesDialog::CanExecuteSCCDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067388)

Комментарий исходника

```
Handler to check to see if "Diff Against Depot" can be executed
```

<a id="sym-1067467"></a>

## SPackagesDialog::ExecuteSCCDiffAgainstDepot

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 562 · prototype

```
void SPackagesDialog::ExecuteSCCDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067389)

Комментарий исходника

```
Handler for when "Diff Against Depot" is selected
```

<a id="sym-1067468"></a>

## SPackagesDialog::GetSelectedItems

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 570 · prototype

```
TArray<TSharedPtr<FPackageItem>> SPackagesDialog::GetSelectedItems(bool bAllIfNone) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067390)

Комментарий исходника

```
Get all the selected items in the dialog.

@param bAllIfNone - if true, returns all items when none are selected
@return the array of selected packages
```

<a id="sym-1067469"></a>

## SPackagesDialog::GetMessage

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 573 · prototype

```
FText SPackagesDialog::GetMessage() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067398)

Комментарий исходника

```
Delegate used to supply message text to the widget
```

<a id="sym-1067470"></a>

## SPackagesDialog::GetWarning

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 576 · prototype

```
FText SPackagesDialog::GetWarning() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067399)

Комментарий исходника

```
Delegate used to supply warning text to the widget
```

<a id="sym-1067471"></a>

## SPackagesDialog::GetWarningVisibility

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 579 · prototype

```
EVisibility SPackagesDialog::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067400)

Комментарий исходника

```
Delegate used to determine visibility of the warning
```

<a id="sym-1067472"></a>

## SPackagesDialog::GetColumnSortMode

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 589 · prototype

```
EColumnSortMode::Type SPackagesDialog::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067401)

Комментарий исходника

```
Returns the current column sort mode (ascending or descending) if the ColumnId parameter matches the current
column to be sorted by, otherwise returns EColumnSortMode_None.

@param	ColumnId	Column ID to query sort mode for.

@return	The sort mode for the column, or EColumnSortMode_None if it is not known.
```

<a id="sym-1067473"></a>

## SPackagesDialog::OnColumnSortModeChanged

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 597 · prototype

```
void SPackagesDialog::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067402)

Комментарий исходника

```
Callback for SHeaderRow::Column::OnSort, called when the column to sort by is changed.

@param	ColumnId	The new column to sort by
@param	InSortMode	The sort mode (ascending or descending)
```

<a id="sym-1067474"></a>

## SPackagesDialog::RequestSort

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 603 · prototype

```
void SPackagesDialog::RequestSort()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067403)

Комментарий исходника

```
Requests that the source list data be sorted according to the current sort column and mode,
and refreshes the list view.
```

<a id="sym-1067475"></a>

## SPackagesDialog::SortTree

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 608 · prototype

```
void SPackagesDialog::SortTree()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067404)

Комментарий исходника

```
Sorts the source list data according to the current sort column and mode.
```

<a id="sym-1067476"></a>

## SPackageItemsListRow::SLATE_BEGIN_ARGS

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 663 · function

```
SPackageItemsListRow::SLATE_BEGIN_ARGS(SPackageItemsListRow)
```

AST · строки 663–663

```
663 Пустое тело функции.
```

<a id="sym-1067477"></a>

## SPackageItemsListRow::SLATE_ARGUMENT

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 666 · prototype

```
SPackageItemsListRow::SLATE_ARGUMENT(TSharedPtr<SPackagesDialog>,PackagesDialog)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The Packages Dialog that owns the tree.  We'll only keep a weak reference to it.
```

<a id="sym-1067478"></a>

## SPackageItemsListRow::GenerateWidgetForColumn

Source/Editor/PackagesDialog/Private/SPackagesDialog.h, строка 678 · prototype

```
TSharedRef<SWidget> SPackageItemsListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067413)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the list row.
```

<a id="sym-1067479"></a>

## FPackagesDialogModule::StartupModule

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 38 · prototype

```
void FPackagesDialogModule::StartupModule()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067347)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1067480"></a>

## FPackagesDialogModule::ShutdownModule

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 43 · prototype

```
void FPackagesDialogModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067348)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1067481"></a>

## FPackagesDialogModule::CreatePackagesDialog

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 54 · prototype

```
void FPackagesDialogModule::CreatePackagesDialog(const FText & Title,const FText & Message,bool InReadOnly=false,bool InAllowSourceControlConnection=false,const FSimpleDelegate & InOnSourceControlStateChanged=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-1068.md#sym-1067349)

Комментарий исходника

```
Used to create the package dialog window

@param	Title							The title of the package dialog window
@param	Message							The message that gets displayed in the package dialog window
@param	InReadOnly						When true, this dialog only shows a list of packages without the ability to filter
@param	InAllowSourceControlConnection	When true, this dialog displays a 'connect to source control' button when needed
@param	InOnSourceControlStateChanged	Delegate called when the source control state changes
```

<a id="sym-1067482"></a>

## FPackagesDialogModule::ShowPackagesDialog

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 61 · prototype

```
EDialogReturnType FPackagesDialogModule::ShowPackagesDialog()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067350)

Комментарий исходника

```
Shows the package dialog window as a modal window

@return	Which button was pressed to terminate the window
```

<a id="sym-1067483"></a>

## FPackagesDialogModule::ShowPackagesDialog

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 70 · prototype

```
EDialogReturnType FPackagesDialogModule::ShowPackagesDialog(OUT TSet<FString> & InOutIgnoredPackages)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067351)

Комментарий исходника

```
Shows the package dialog window as a modal window

@param	InPackagedToIgnore	The Set of packages to ignore when saving.

@return	Which button was pressed to terminate the window
```

<a id="sym-1067484"></a>

## FPackagesDialogModule::RemovePackagesDialog

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 75 · prototype

```
void FPackagesDialogModule::RemovePackagesDialog()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067352)

Комментарий исходника

```
Removes the package dialog window
```

<a id="sym-1067485"></a>

## FPackagesDialogModule::SetMessage

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 81 · prototype

```
void FPackagesDialogModule::SetMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067353)

Комментарий исходника

```
Sets the message displayed in the package dialog
@param InMessage		The message to display
```

<a id="sym-1067486"></a>

## FPackagesDialogModule::SetWarning

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 87 · prototype

```
void FPackagesDialogModule::SetWarning(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067354)

Комментарий исходника

```
Sets the warning message displayed in the package dialog
@param InMessage		The warning to display
```

<a id="sym-1067487"></a>

## FPackagesDialogModule::GetResults

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 95 · prototype

```
void FPackagesDialogModule::GetResults(TArray<UPackage * > & OutPackages,ECheckBoxState InChecked)
```

Комментарий исходника

```
Populates the passed in array with the desired packages

@param	OutPackages		The array that should be populated with the desired packages
@param	InChecked		The type of packages that we want to retrieve
```

<a id="sym-1067488"></a>

## FPackagesDialogModule::RemoveAllPackageItems

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 100 · prototype

```
void FPackagesDialogModule::RemoveAllPackageItems()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067356)

Комментарий исходника

```
Removes all package items from the dialog
```

<a id="sym-1067489"></a>

## FPackagesDialogModule::AddPackageItem

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 111 · prototype

```
void FPackagesDialogModule::AddPackageItem(UPackage * InPackage,ECheckBoxState InChecked,bool InDisabled=false,FString InIconName=TEXT (""),FString InIconToolTip=TEXT (""))
```

[Разбор связанной реализации](symbols-1068.md#sym-1067357)

Комментарий исходника

```
Adds a new item to the checkbox that represents a package

@param	InPackage		The package that will be represented as a checkbox
@param	InChecked		The state of the checkbox
@param	InDisabled		If the item should be disabled
@param	InIconName		The name of the icon to display
@param	InIconToolTip	The tooltip to display
```

<a id="sym-1067490"></a>

## FPackagesDialogModule::AddButton

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 122 · prototype

```
void FPackagesDialogModule::AddButton(EDialogReturnType Type,const FText & Name,const FText & ToolTip=FText (),TAttribute<bool> Disabled=false)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067358)

Комментарий исходника

```
Adds a new button to the package dialog window

@param	Type		The type of this button
@param	ButtonStyle	The style of this button
@param	Name		The name to display
@param	ToolTip		The tooltip to display
@param	Disabled	If the button should be disabled
```

<a id="sym-1067491"></a>

## FPackagesDialogModule::AddButton

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 123 · prototype

```
void FPackagesDialogModule::AddButton(EDialogReturnType Type,EDialogButtonStyle ButtonStyle,const FText & Name,const FText & ToolTip=FText (),TAttribute<bool> Disabled=false)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067359)

<a id="sym-1067492"></a>

## FPackagesDialogModule::SupportsDynamicReloading

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 130 · function

```
bool FPackagesDialogModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–133

```
132 Возвращает true
```

<a id="sym-1067493"></a>

## FPackagesDialogModule::IsWindowInitialized

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 140 · prototype

```
bool FPackagesDialogModule::IsWindowInitialized() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067360)

Комментарий исходника

```
Checks to see if the package dialog window is currently initialized

@return	True if initialized, otherwise false
```

<a id="sym-1067494"></a>

## FPackagesDialogModule::OnModulesChanged

Source/Editor/PackagesDialog/Public/PackagesDialog.h, строка 146 · prototype

```
void FPackagesDialogModule::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067361)

Комментарий исходника

```
Called when a module has been changed (unloaded, loaded, etc)
```

<a id="sym-1067495"></a>

## SAutoCompleteSearchBox::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 25 · function

```
SAutoCompleteSearchBox::SLATE_BEGIN_ARGS(SAutoCompleteSearchBox)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1067496"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 28 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE(FText,HintText)
```

Границы Ctags · строки 28–127

```
43 Записывает в AutoCompleteItems значение InArgs._AutoCompleteItems
45 Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .Method(EPopupMethod::CreateNewWindow) .Placement(EMenuPlacement::MenuPlacement_BelowAnchor) .MenuContent ( SNew(SBox) .MaxDesiredHeight(200.0f) .MinDesiredWidth(200.0f) [ SAssignNew(AutoCompleteList, SListView<TSharedPtr<FString>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&FilteredAutoCompleteItems) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> InString, ESelectInfo::Type InSelectInfo) { if(InString.IsValid() && InSelectInfo == ESelectInfo::OnMouseClick) { TGuardValue<bool> GuardValue(bSettingTextFromSearchItem, true); SearchBox->SetText(FText::FromString(*InString.Get())); MenuAnchor->SetIsOpen(false); } }) .OnGenerateRow_Lambda([this](TSharedPtr<FString> InString, const TSharedRef<STableViewBase>& InTableView) { if(InString.IsValid()) { return SNew(STableRow<TSharedPtr<FString>>, InTableView) .Content() [ SNew(STextBlock) .Text(FText::FromString(*InString.Get())) .HighlightText_Lambda([this]() { return SearchBox->GetText(); }) ]; } return SNew(STableRow<TSharedPtr<FString>>, InTableView); }) .OnKeyDownHandler_Lambda([this](const FGeometry& InGeometry, const FKeyEvent& InKeyEvent) { if(InKeyEvent.GetKey() == EKeys::Enter) { TArray<TSharedPtr<FString>> SelectedItems; AutoCompleteList->GetSelectedItems(SelectedItems); if(SelectedItems.Num() > 0 && SelectedItems[0].IsValid()) { TGuardValue<bool> GuardValue(bSettingTextFromSearchItem, true); SearchBox->SetText(FText::FromString(*SelectedItems[0].Get())); MenuAnchor->SetIsOpen(false); return FReply::Handled(); } } return FReply::Unhandled(); }) ] ) [ SAssignNew(SearchBox, SSearchBox) .HintText(InArgs._HintText) .InitialText(InArgs._InitialText) .OnTextChanged_Lambda([this, OnTextChanged = InArgs._OnTextChanged](const FText& InText) { RefreshAutoCompleteItems(); if(!bSettingTextFromSearchItem) { MenuAnchor->SetIsOpen(FilteredAutoCompleteItems.Num() > 0, false); } OnTextChanged.ExecuteIfBound(InText); }) .OnVerifyTextChanged_Lambda([](const FText& InText, FText& OutErrorMessage) { return FName::IsValidXName(InText.ToString(), FString(INVALID_NAME_CHARACTERS), &OutErrorMessage); }) ] ]
126 Вызывает RefreshAutoCompleteItems()
```

<a id="sym-1067497"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0102

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 60 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0102(TSharedPtr<FString> InString, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — [this]
61 Если (InString.IsValid() && InSelectInfo == ESelectInfo::OnMouseClick)
63   Объявляет — TGuardValue<bool> GuardValue(bSettingTextFromSearchItem, true);
64   Вызывает SearchBox->SetText(FText::FromString(*InString.Get()))
65   Вызывает MenuAnchor->SetIsOpen(false)
```

<a id="sym-1067498"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0202

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 69 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0202(TSharedPtr<FString> InString, const TSharedRef<STableViewBase>& InTableView)
```

Лямбда AST · строки 69–85

```
68 Захват лямбды — [this]
70 Если (InString.IsValid())
72   Возвращает SNew(STableRow<TSharedPtr<FString>>, InTableView) .Content() [ SNew(STextBlock) .Text(FText::FromString(*InString.Get())) .HighlightText_Lambda([this]() { return SearchBox->GetText(); }) ]
84 Возвращает SNew(STableRow<TSharedPtr<FString>>, InTableView)
```

<a id="sym-1067499"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0202::__anond3be657f0302

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 79 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0202::__anond3be657f0302()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает SearchBox->GetText()
```

<a id="sym-1067500"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0402

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 87 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0402(const FGeometry& InGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 87–101

```
86 Захват лямбды — [this]
88 Если (InKeyEvent.GetKey() == EKeys::Enter)
90   Объявляет — TArray<TSharedPtr<FString>> SelectedItems;
91   Вызывает AutoCompleteList->GetSelectedItems(SelectedItems)
92   Если (SelectedItems.Num() > 0 && SelectedItems[0].IsValid())
94     Объявляет — TGuardValue<bool> GuardValue(bSettingTextFromSearchItem, true);
95     Вызывает SearchBox->SetText(FText::FromString(*SelectedItems[0].Get()))
96     Вызывает MenuAnchor->SetIsOpen(false)
97     Возвращает FReply::Handled()
100 Возвращает FReply::Unhandled()
```

<a id="sym-1067501"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0502

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 109 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0502(const FText& InText)
```

Лямбда AST · строки 109–118

```
108 Захват лямбды — [this, OnTextChanged = InArgs._OnTextChanged]
110 Вызывает RefreshAutoCompleteItems()
112 Если (!bSettingTextFromSearchItem)
114   Вызывает MenuAnchor->SetIsOpen(FilteredAutoCompleteItems.Num() > 0, false)
117 Вызывает OnTextChanged.ExecuteIfBound(InText)
```

<a id="sym-1067502"></a>

## SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0602

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 120 · function

```
SAutoCompleteSearchBox::SLATE_ATTRIBUTE::__anond3be657f0602(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает FName::IsValidXName(InText.ToString(), FString(INVALID_NAME_CHARACTERS), &OutErrorMessage)
```

<a id="sym-1067503"></a>

## SAutoCompleteSearchBox::FilterItems

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 129 · function

```
void SAutoCompleteSearchBox::FilterItems(const FText & InText)
```

AST · строки 129–140

```
131 Вызывает FilteredAutoCompleteItems.Empty()
133 Перебор — for(TSharedPtr<FString> String : *AutoCompleteItems.Get())
135   Если (String.Get()->Contains(InText.ToString()))
137     Вызывает FilteredAutoCompleteItems.Add(String)
```

<a id="sym-1067504"></a>

## SAutoCompleteSearchBox::RefreshAutoCompleteItems

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 142 · function

```
void SAutoCompleteSearchBox::RefreshAutoCompleteItems()
```

AST · строки 142–146

```
144 Вызывает FilterItems(SearchBox->GetText())
145 Вызывает AutoCompleteList->RequestListRefresh()
```

<a id="sym-1067505"></a>

## SAutoCompleteSearchBox::GetSearchBox

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 148 · function

```
TSharedRef<SSearchBox> SAutoCompleteSearchBox::GetSearchBox() const
```

Возвращает результат SearchBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-1067506"></a>

## SAutoCompleteSearchBox::OnFocusChanging

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 153 · function

```
void SAutoCompleteSearchBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 153–160

```
155 Если (PreviousFocusPath.ContainsWidget(SearchBox.Get()) && !NewWidgetPath.ContainsWidget(MenuAnchor->GetMenuWindow().Get()))
157   Вызывает MenuAnchor->SetIsOpen(false)
159 Вызывает SCompoundWidget::OnFocusChanging(PreviousFocusPath, NewWidgetPath, InFocusEvent)
```

<a id="sym-1067507"></a>

## SAutoCompleteSearchBox::OnPreviewKeyDown

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 162 · function

```
FReply SAutoCompleteSearchBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 162–170

```
164 Если (InKeyEvent.GetKey() == EKeys::Down && MenuAnchor->IsOpen())
167   Возвращает FReply::Handled().SetUserFocus(AutoCompleteList.ToSharedRef(), EFocusCause::Navigation)
169 Возвращает SCompoundWidget::OnPreviewKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1067508"></a>

## UAnimAssetFindReplaceProcessor::Initialize

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 181 · function

```
void UAnimAssetFindReplaceProcessor::Initialize(TSharedRef<SAnimAssetFindReplace> InWidget)
```

Выполняет присваивание Widget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в Widget значение InWidget
```

<a id="sym-1067509"></a>

## UAnimAssetFindReplaceProcessor::RequestRefreshUI

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 186 · function

```
void UAnimAssetFindReplaceProcessor::RequestRefreshUI()
```

AST · строки 186–192

```
188 Если (TSharedPtr<SAnimAssetFindReplace> PinnedWidget = Widget.Pin())
190   Вызывает PinnedWidget->RequestRefreshUI()
```

<a id="sym-1067510"></a>

## UAnimAssetFindReplaceProcessor::RequestRefreshCachedData

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 194 · function

```
void UAnimAssetFindReplaceProcessor::RequestRefreshCachedData()
```

AST · строки 194–200

```
196 Если (TSharedPtr<SAnimAssetFindReplace> PinnedWidget = Widget.Pin())
198   Вызывает PinnedWidget->RequestRefreshCachedData()
```

<a id="sym-1067511"></a>

## UAnimAssetFindReplaceProcessor::RequestRefreshSearchResults

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 202 · function

```
void UAnimAssetFindReplaceProcessor::RequestRefreshSearchResults()
```

AST · строки 202–208

```
204 Если (TSharedPtr<SAnimAssetFindReplace> PinnedWidget = Widget.Pin())
206   Вызывает PinnedWidget->RequestRefreshSearchResults()
```

<a id="sym-1067512"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetFindString

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 210 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::SetFindString(const FString & InString)
```

AST · строки 210–214

```
212 Записывает в FindString значение InString
213 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067513"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetReplaceString

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 216 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::SetReplaceString(const FString & InString)
```

AST · строки 216–220

```
218 Записывает в ReplaceString значение InString
219 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067514"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetSkeletonFilter

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 222 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::SetSkeletonFilter(const FAssetData & InSkeletonFilter)
```

AST · строки 222–226

```
224 Записывает в SkeletonFilter значение InSkeletonFilter
225 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067515"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetFindWholeWord

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 228 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::SetFindWholeWord(bool bInFindWholeWord)
```

AST · строки 228–232

```
230 Записывает в bFindWholeWord значение bInFindWholeWord
231 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067516"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetSearchCase

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 234 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::SetSearchCase(ESearchCase::Type InSearchCase)
```

AST · строки 234–238

```
236 Записывает в SearchCase значение InSearchCase
237 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067517"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 240 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar(FToolMenuSection & InSection)
```

AST · строки 240–320

```
242 Объявляет — FToolUIAction MatchCaseCheckbox;
243 Записывает в MatchCaseCheckbox.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { SetSearchCase(GetSearchCase() == ESearchCase::CaseSensitive ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive); })
248 Записывает в MatchCaseCheckbox.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([this](const FToolMenuContext& InContext) { return GetSearchCase() == ESearchCase::CaseSensitive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
253 Вызывает InSection.AddEntry( FToolMenuEntry::InitToolBarButton( "MatchCase", MatchCaseCheckbox, LOCTEXT("MatchCaseCheckboxLabel", "Match Case"), LOCTEXT("MatchCaseCheckboxTooltip", "Whether to match case when searching."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.FindReplace.MatchCase"), EUserInterfaceActionType::ToggleButton))
262 Объявляет — FToolUIAction MatchWholeWordCheckbox;
263 Записывает в MatchWholeWordCheckbox.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { SetFindWholeWord(!GetFindWholeWord()); })
268 Записывает в MatchWholeWordCheckbox.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([this](const FToolMenuContext& InContext) { return GetFindWholeWord() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
273 Вызывает InSection.AddEntry( FToolMenuEntry::InitToolBarButton( "MatchWholeWord", MatchWholeWordCheckbox, LOCTEXT("MatchWholeWordCheckboxLabel", "Match Whole Word"), LOCTEXT("MatchWholeWordCheckboxTooltip", "Whether to match the whole word or just part of the word when searching."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.FindReplace.MatchWholeWord"), EUserInterfaceActionType::ToggleButton))
282 Вызывает InSection.AddSeparator(NAME_None)
284 Вызывает InSection.AddDynamicEntry("SkeletonFilter", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if(TSharedPtr<SAnimAssetFindReplace> Widget = AnimAssetFindReplacePrivate::GetWidgetFromContext(InSection.Context)) { InSection.AddEntry( FToolMenuEntry::InitWidget( "SkeletonFilterWidget", SNew(SHorizontalBox) .ToolTipText(LOCTEXT("SkeletonFilterTooltip", "Choose a Skeleton asset to filter results by.")) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("SkeletonFilterLabel", "Skeleton")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([this]() { return GetSkeletonFilter().GetObjectPathString(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { SetSkeletonFilter(InAssetData); }) .AllowedClass(USkeleton::StaticClass()) ], FText::GetEmpty(), true, true, true)); } }))
```

<a id="sym-1067518"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0702

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 244 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0702(const FToolMenuContext& InContext)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this]
245 Вызывает SetSearchCase(GetSearchCase() == ESearchCase::CaseSensitive ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive)
```

<a id="sym-1067519"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0802

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 249 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0802(const FToolMenuContext& InContext)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [this]
250 Возвращает GetSearchCase() == ESearchCase::CaseSensitive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1067520"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0902

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 264 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0902(const FToolMenuContext& InContext)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this]
265 Вызывает SetFindWholeWord(!GetFindWholeWord())
```

<a id="sym-1067521"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0a02

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 269 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0a02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Возвращает GetFindWholeWord() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1067522"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0b02

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 285 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0b02(FToolMenuSection& InSection)
```

Лямбда AST · строки 285–319

```
284 Захват лямбды — [this]
286 Если (TSharedPtr<SAnimAssetFindReplace> Widget = AnimAssetFindReplacePrivate::GetWidgetFromContext(InSection.Context))
288   Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "SkeletonFilterWidget", SNew(SHorizontalBox) .ToolTipText(LOCTEXT("SkeletonFilterTooltip", "Choose a Skeleton asset to filter results by.")) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("SkeletonFilterLabel", "Skeleton")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([this]() { return GetSkeletonFilter().GetObjectPathString(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { SetSkeletonFilter(InAssetData); }) .AllowedClass(USkeleton::StaticClass()) ], FText::GetEmpty(), true, true, true))
```

<a id="sym-1067523"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0b02::__anond3be657f0c02

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 307 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0b02::__anond3be657f0c02()
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [this]
308 Возвращает GetSkeletonFilter().GetObjectPathString()
```

<a id="sym-1067524"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0b02::__anond3be657f0d02

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 311 · function

```
UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar::__anond3be657f0b02::__anond3be657f0d02(const FAssetData& InAssetData)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [this]
312 Вызывает SetSkeletonFilter(InAssetData)
```

<a id="sym-1067525"></a>

## UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 322 · function

```
TSharedRef<SWidget> UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget()
```

AST · строки 322–352

```
324 Возвращает SAssignNew(FindReplaceWidget, SVerticalBox) +SVerticalBox::Slot() .Padding(6.0f, 2.0f) [ SAssignNew(FindSearchBox, SAutoCompleteSearchBox) .AutoCompleteItems(AutoCompleteItems) .HintText(LOCTEXT("FindLabel", "Find")) .ToolTipText(LOCTEXT("FindLabel", "Find")) .InitialText_Lambda([this](){ return FText::FromString(FindString); }) .OnTextChanged_Lambda([this](const FText& InText) { FindString = InText.ToString(); RequestRefreshSearchResults(); }) ] +SVerticalBox::Slot() .Padding(6.0f, 2.0f) [ SAssignNew(ReplaceSearchBox, SAutoCompleteSearchBox) .AutoCompleteItems(AutoCompleteItems) .HintText(LOCTEXT("ReplaceLabel", "Replace With")) .ToolTipText(LOCTEXT("ReplaceLabel", "Replace With")) .InitialText_Lambda([this](){ return FText::FromString(ReplaceString); }) .OnTextChanged_Lambda([this](const FText& InText) { ReplaceString = InText.ToString(); }) ]
```

<a id="sym-1067526"></a>

## UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f0e02

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 332 · function

```
UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f0e02()
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Возвращает FText::FromString(FindString)
```

<a id="sym-1067527"></a>

## UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f0f02

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 334 · function

```
UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f0f02(const FText& InText)
```

Лямбда AST · строки 334–337

```
333 Захват лямбды — [this]
335 Записывает в FindString значение InText.ToString()
336 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067528"></a>

## UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f1002

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 346 · function

```
UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f1002()
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — [this]
346 Возвращает FText::FromString(ReplaceString)
```

<a id="sym-1067529"></a>

## UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f1102

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 348 · function

```
UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget::__anond3be657f1102(const FText& InText)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [this]
349 Записывает в ReplaceString значение InText.ToString()
```

<a id="sym-1067530"></a>

## UAnimAssetFindReplaceProcessor_StringBase::FocusInitialWidget

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 354 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::FocusInitialWidget()
```

AST · строки 354–363

```
356 Если (FindSearchBox.IsValid())
358   Объявляет — FWidgetPath WidgetToFocusPath;
359   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(FindSearchBox.Pin()->GetSearchBox(), WidgetToFocusPath)
360   Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
361   Вызывает WidgetToFocusPath.GetWindow()->SetWidgetToFocusOnActivate(FindSearchBox.Pin()->GetSearchBox())
```

<a id="sym-1067531"></a>

## UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyReplace

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 365 · function

```
bool UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyReplace() const
```

AST · строки 365–368

```
367 Возвращает !ReplaceString.IsEmpty()
```

<a id="sym-1067532"></a>

## UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyRemove

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 370 · function

```
bool UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyRemove() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 370–373

```
372 Возвращает true
```

<a id="sym-1067533"></a>

## UAnimAssetFindReplaceProcessor_StringBase::RefreshCachedData

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 375 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::RefreshCachedData()
```

AST · строки 375–415

```
377 Вызывает AutoCompleteItems->Empty()
380 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
382 Объявляет — FARFilter Filter;
383 Перебор — for(const UClass* AssetClass : GetSupportedAssetTypes())
385   Вызывает Filter.ClassPaths.Add(AssetClass->GetClassPathName())
387 Записывает в Filter.bRecursiveClasses значение true
389 Объявляет — TArray<FAssetData> FoundAssetData;
390 Вызывает AssetRegistryModule.Get().GetAssets(Filter, FoundAssetData)
392 Объявляет — TSet<FString> UniqueNames;
394 Вызывает GetAutoCompleteNames(FoundAssetData, UniqueNames)
396 Перебор — for(FString& UniqueName : UniqueNames)
398   Вызывает AutoCompleteItems->Add(MakeShared<FString>(MoveTemp(UniqueName)))
401 Вызывает AutoCompleteItems->Sort([](TSharedPtr<FString> InLHS, TSharedPtr<FString> InRHS) { return *InLHS.Get() < *InRHS.Get(); })
406 Если (TSharedPtr<SAutoCompleteSearchBox> FindWidget = FindSearchBox.Pin())
408   Вызывает FindWidget->RefreshAutoCompleteItems()
411 Если (TSharedPtr<SAutoCompleteSearchBox> ReplaceWidget = ReplaceSearchBox.Pin())
413   Вызывает ReplaceWidget->RefreshAutoCompleteItems()
```

<a id="sym-1067534"></a>

## UAnimAssetFindReplaceProcessor_StringBase::RefreshCachedData::__anond3be657f1202

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 402 · function

```
UAnimAssetFindReplaceProcessor_StringBase::RefreshCachedData::__anond3be657f1202(TSharedPtr<FString> InLHS, TSharedPtr<FString> InRHS)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — []
403 Возвращает *InLHS.Get() < *InRHS.Get()
```

<a id="sym-1067535"></a>

## UAnimAssetFindReplaceProcessor_StringBase::NameMatches

Source/Editor/Persona/Private/AnimAssetFindReplace.cpp, строка 417 · function

```
bool UAnimAssetFindReplaceProcessor_StringBase::NameMatches(FStringView InNameStringView) const
```

AST · строки 417–438

```
419 Если (!FindString.IsEmpty())
421   Если (bFindWholeWord)
423     Если (InNameStringView.Compare(FindString, SearchCase) == 0)
425       Возвращает true
428   Иначе
430     Если (UE::String::FindFirst(InNameStringView, FindString, SearchCase) != INDEX_NONE)
432       Возвращает true
437 Возвращает false
```

<a id="sym-1067536"></a>

## UE::AnimAssetFindReplaceCurves::Private::RenameMaterialParameter

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 28 · function

```
void UE::AnimAssetFindReplaceCurves::Private::RenameMaterialParameter(USkeletalMesh * InSkeletalMesh,FName InOldName,FName InNewName)
```

AST · строки 28–71

```
30 Перебор — for(const FSkeletalMaterial& SkeletalMaterial : InSkeletalMesh->GetMaterials())
32   Объявляет — UMaterial* Material = (SkeletalMaterial.MaterialInterface != nullptr) ? SkeletalMaterial.MaterialInterface->GetMaterial() : nullptr;
33   Если (Material == nullptr)
35     Переходит к следующей итерации — continue;
39   Перебор — for(UMaterialExpression* Expression : Material->GetExpressions())
41     Объявляет — UMaterialExpressionParameter* Parameter = Cast<UMaterialExpressionParameter>(Expression);
42     Если (Parameter == nullptr)
44       Переходит к следующей итерации — continue;
47     Объявляет — FMaterialParameterMetadata ParameterMeta;
48     Если (!Parameter->GetParameterValue(ParameterMeta))
50       Переходит к следующей итерации — continue;
53     Если (ParameterMeta.Value.Type != EMaterialParameterType::Scalar)
55       Переходит к следующей итерации — continue;
58     Если (Parameter->GetParameterName() == InOldName)
60       Объявляет — FProperty* ParameterNameProperty = UMaterialExpressionParameter::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMaterialExpressionParameter, ParameterName));
61       Вызывает check(ParameterNameProperty)
62       Вызывает Parameter->PreEditChange(ParameterNameProperty)
64       Записывает в Parameter->ParameterName значение InNewName
66       Объявляет — FPropertyChangedEvent ChangedEvent(ParameterNameProperty);
67       Вызывает Parameter->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-1067537"></a>

## UE::AnimAssetFindReplaceCurves::Private::RemoveMaterialParameters

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 74 · function

```
void UE::AnimAssetFindReplaceCurves::Private::RemoveMaterialParameters(USkeletalMesh * InSkeletalMesh,TConstArrayView<FName> InMaterialParameterNames)
```

AST · строки 74–120

```
76 Перебор — for(const FSkeletalMaterial& SkeletalMaterial : InSkeletalMesh->GetMaterials())
78   Объявляет — bool bMaterialModified = false;
79   Объявляет — UMaterial* Material = (SkeletalMaterial.MaterialInterface != nullptr) ? SkeletalMaterial.MaterialInterface->GetMaterial() : nullptr;
80   Если (Material == nullptr)
82     Переходит к следующей итерации — continue;
86   Перебор — for(UMaterialExpression* Expression : Material->GetExpressions())
88     Объявляет — UMaterialExpressionParameter* Parameter = Cast<UMaterialExpressionParameter>(Expression);
89     Если (Parameter == nullptr)
91       Переходит к следующей итерации — continue;
94     Объявляет — FMaterialParameterMetadata ParameterMeta;
95     Если (!Parameter->GetParameterValue(ParameterMeta))
97       Переходит к следующей итерации — continue;
100     Если (ParameterMeta.Value.Type != EMaterialParameterType::Scalar)
102       Переходит к следующей итерации — continue;
105     Перебор — for(FName NameToRemove : InMaterialParameterNames)
107       Если (Parameter->GetParameterName() == NameToRemove)
109         Вызывает Material->PreEditChange(nullptr)
111         Вызывает Material->GetExpressionCollection().RemoveExpression(Parameter)
112         Вызывает Material->RemoveExpressionParameter(Parameter)
113         Вызывает Parameter->MarkAsGarbage()
115         Вызывает Material->PostEditChange()
```

<a id="sym-1067538"></a>

## UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 124 · function

```
FString UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

AST · строки 124–224

```
126 Если (GetFindString().IsEmpty())
128   Возвращает FString()
131 Объявляет — auto GetMatchingCurveNamesForAsset = [this](const FAssetData& InAssetData, TArray<FString>& OutCurveNames, FName InTag, const FString& InDelimiter) { const FString TagValue = InAssetData.GetTagValueRef<FString>(InTag); if (!TagValue.IsEmpty()) { UE::String::ParseTokens(TagValue, *InDelimiter, [this, &OutCurveNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutCurveNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutCurveNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty); } };
156 Объявляет — TStringBuilder<128> Builder;
157 Объявляет — TArray<FString> CurveNames;
158 Вызывает GetMatchingCurveNamesForAsset(InAssetData, CurveNames, USkeleton::CurveNameTag, USkeleton::CurveTagDelimiter)
159 Если (CurveNames.Num() > 0)
161   Цикл — for(int32 NameIndex = 0; NameIndex < CurveNames.Num(); ++NameIndex)
163     Вызывает Builder.Append(CurveNames[NameIndex])
164     Если (NameIndex != CurveNames.Num() - 1)
166       Вызывает Builder.Append(TEXT(", "))
171 Если (GetSearchMorphTargets())
173   Объявляет — UClass* AssetClass = InAssetData.GetClass();
174   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
176     Объявляет — TArray<FString> MorphNames;
177     Вызывает GetMatchingCurveNamesForAsset(InAssetData, MorphNames, USkeletalMesh::MorphNamesTag, USkeletalMesh::MorphNamesTagDelimiter)
178     Если (MorphNames.Num() > 0)
180       Если (Builder.Len() > 0)
182         Вызывает Builder.Append(TEXT(" "))
184       Вызывает Builder.Append(LOCTEXT("MorphTargets", "Morph targets: ").ToString())
185       Цикл — for(int32 NameIndex = 0; NameIndex < MorphNames.Num(); ++NameIndex)
187         Вызывает Builder.Append(MorphNames[NameIndex])
188         Если (NameIndex != MorphNames.Num() - 1)
190           Вызывает Builder.Append(TEXT(", "))
197 Если (GetSearchMaterials())
199   Объявляет — UClass* AssetClass = InAssetData.GetClass();
200   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
202     Объявляет — TArray<FString> MaterialNames;
203     Вызывает GetMatchingCurveNamesForAsset(InAssetData, MaterialNames, USkeletalMesh::MaterialParamNamesTag, USkeletalMesh::MaterialParamNamesTagDelimiter)
204     Если (MaterialNames.Num() > 0)
206       Если (Builder.Len() > 0)
208         Вызывает Builder.Append(TEXT(" "))
210       Вызывает Builder.Append(LOCTEXT("MaterialParameters", "Material parameters: ").ToString())
211       Цикл — for(int32 NameIndex = 0; NameIndex < MaterialNames.Num(); ++NameIndex)
213         Вызывает Builder.Append(MaterialNames[NameIndex])
214         Если (NameIndex != MaterialNames.Num() - 1)
216           Вызывает Builder.Append(TEXT(", "))
223 Возвращает FString(Builder.ToString())
```

<a id="sym-1067539"></a>

## UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData::__anon342e2fb70102

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 132 · function

```
UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData::__anon342e2fb70102(const FAssetData& InAssetData, TArray<FString>& OutCurveNames, FName InTag, const FString& InDelimiter)
```

Лямбда AST · строки 132–154

```
131 Захват лямбды — [this]
133 Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(InTag);
134 Если (!TagValue.IsEmpty())
136   Вызывает UE::String::ParseTokens(TagValue, *InDelimiter, [this, &OutCurveNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutCurveNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutCurveNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1067540"></a>

## UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData::__anon342e2fb70102::__anon342e2fb70202

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 137 · function

```
UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData::__anon342e2fb70102::__anon342e2fb70202(FStringView InToken)
```

Лямбда AST · строки 137–152

```
136 Захват лямбды — [this, &OutCurveNames]
138 Если (GetFindWholeWord())
140   Если (InToken.Compare(GetFindString(), GetSearchCase()) == 0)
142     Вызывает OutCurveNames.Add(FString(InToken))
145 Иначе
147   Если (UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE)
149     Вызывает OutCurveNames.Add(FString(InToken))
```

<a id="sym-1067541"></a>

## UAnimAssetFindReplaceCurves::GetSupportedAssetTypes

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 226 · function

```
TConstArrayView<UClass * > UAnimAssetFindReplaceCurves::GetSupportedAssetTypes() const
```

AST · строки 226–230

```
228 Объявляет — static UClass* Types[] = { UPoseAsset::StaticClass(), UAnimSequenceBase::StaticClass(), USkeleton::StaticClass(), USkeletalMesh::StaticClass() };
229 Возвращает Types
```

<a id="sym-1067542"></a>

## UAnimAssetFindReplaceCurves::ShouldFilterOutAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 232 · function

```
bool UAnimAssetFindReplaceCurves::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

AST · строки 232–398

```
234 Объявляет — UClass* AssetClass = InAssetData.GetClass();
236 Объявляет — FString TagValue;
237 Если (InAssetData.GetTagValue<FString>(USkeleton::CurveNameTag, TagValue))
239   Записывает в bOutIsOldAsset значение false
241 Иначе
243   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
244   Если (AssetClass->IsChildOf(UAnimSequenceBase::StaticClass()))
248     Объявляет — FAssetPackageData PackageData;
249     Объявляет — const UE::AssetRegistry::EExists PackageExists = AssetRegistryModule.Get().TryGetAssetPackageData(InAssetData.PackageName, PackageData);
250     Если (PackageExists == UE::AssetRegistry::EExists::Exists)
252       Записывает в bOutIsOldAsset значение PackageData.FileVersionUE < VER_UE4_SKELETON_ADD_SMARTNAMES
254     Иначе
257       Записывает в bOutIsOldAsset значение true
260   Иначе
260     Если (AssetClass->IsChildOf(UPoseAsset::StaticClass()))
264       Объявляет — FAssetPackageData PackageData;
265       Объявляет — const UE::AssetRegistry::EExists PackageExists = AssetRegistryModule.Get().TryGetAssetPackageData(InAssetData.PackageName, PackageData);
266       Если (PackageExists == UE::AssetRegistry::EExists::Exists)
268         Перебор — for(const UE::AssetRegistry::FPackageCustomVersion& CustomVersion : PackageData.GetCustomVersions())
270           Если (CustomVersion.Key == FAnimPhysObjectVersion::GUID)
272             Записывает в bOutIsOldAsset значение CustomVersion.Version < FAnimPhysObjectVersion::SmartNameRefactorForDeterministicCooking
277         Записывает в bOutIsOldAsset значение true
279       Иначе
282         Записывает в bOutIsOldAsset значение true
285     Иначе
285       Если (AssetClass->IsChildOf(USkeleton::StaticClass()))
287         Записывает в bOutIsOldAsset значение true
289       Иначе
289         Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
292           Записывает в bOutIsOldAsset значение false
294         Иначе
297           Записывает в bOutIsOldAsset значение false
301 Если (GetSearchMorphTargets())
303   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
305     Объявляет — FString MorphTagValue;
306     Если (!InAssetData.GetTagValue<FString>(USkeletalMesh::MorphNamesTag, MorphTagValue))
308       Записывает в bOutIsOldAsset значение true
313 Если (GetSearchMaterials())
315   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
317     Объявляет — FString MaterialParamTagValue;
318     Если (!InAssetData.GetTagValue<FString>(USkeletalMesh::MaterialParamNamesTag, MaterialParamTagValue))
320       Записывает в bOutIsOldAsset значение true
325 Если (GetFindString().IsEmpty())
327   Возвращает true
330 Если (GetSkeletonFilter().IsValid() )
332   Если (InAssetData.GetClass() != USkeleton::StaticClass())
334     Объявляет — FString SkeletonPath;
335     Если (InAssetData.GetTagValue<FString>(TEXT("Skeleton"), SkeletonPath))
337       Если (SkeletonPath != GetSkeletonFilter().GetExportTextName())
339         Возвращает true
343   Иначе
345     Если (InAssetData.ToSoftObjectPath() != GetSkeletonFilter().ToSoftObjectPath())
347       Возвращает true
352 Объявляет — bool bFoundMatch = false;
353 Вызывает UE::String::ParseTokens(TagValue, *USkeleton::CurveTagDelimiter, [this, &bFoundMatch](FStringView InToken) { if(NameMatches(InToken)) { bFoundMatch = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
361 Если (GetSearchMorphTargets())
363   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
365     Объявляет — FString MorphTagValue;
366     Если (InAssetData.GetTagValue<FString>(USkeletalMesh::MorphNamesTag, MorphTagValue))
368       Вызывает UE::String::ParseTokens(MorphTagValue, *USkeletalMesh::MorphNamesTagDelimiter, [this, &bFoundMatch](FStringView InToken) { if(NameMatches(InToken)) { bFoundMatch = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
379 Если (GetSearchMaterials())
381   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
383     Объявляет — FString MaterialParamTagValue;
384     Если (InAssetData.GetTagValue<FString>(USkeletalMesh::MaterialParamNamesTag, MaterialParamTagValue))
386       Вызывает UE::String::ParseTokens(MaterialParamTagValue, *USkeletalMesh::MaterialParamNamesTagDelimiter, [this, &bFoundMatch](FStringView InToken) { if(NameMatches(InToken)) { bFoundMatch = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
397 Возвращает !bFoundMatch
```

<a id="sym-1067543"></a>

## UAnimAssetFindReplaceCurves::ShouldFilterOutAsset::__anon342e2fb70302

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 354 · function

```
UAnimAssetFindReplaceCurves::ShouldFilterOutAsset::__anon342e2fb70302(FStringView InToken)
```

Лямбда AST · строки 354–359

```
353 Захват лямбды — [this, &bFoundMatch]
355 Если (NameMatches(InToken))
357   Записывает в bFoundMatch значение true
```

<a id="sym-1067544"></a>

## UAnimAssetFindReplaceCurves::ShouldFilterOutAsset::__anon342e2fb70402

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 369 · function

```
UAnimAssetFindReplaceCurves::ShouldFilterOutAsset::__anon342e2fb70402(FStringView InToken)
```

Лямбда AST · строки 369–374

```
368 Захват лямбды — [this, &bFoundMatch]
370 Если (NameMatches(InToken))
372   Записывает в bFoundMatch значение true
```

<a id="sym-1067545"></a>

## UAnimAssetFindReplaceCurves::ShouldFilterOutAsset::__anon342e2fb70502

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 387 · function

```
UAnimAssetFindReplaceCurves::ShouldFilterOutAsset::__anon342e2fb70502(FStringView InToken)
```

Лямбда AST · строки 387–392

```
386 Захват лямбды — [this, &bFoundMatch]
388 Если (NameMatches(InToken))
390   Записывает в bFoundMatch значение true
```

<a id="sym-1067546"></a>

## UAnimAssetFindReplaceCurves::ReplaceInAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 400 · function

```
void UAnimAssetFindReplaceCurves::ReplaceInAsset(const FAssetData & InAssetData) const
```

AST · строки 400–650

```
402 Если (UObject* Asset = InAssetData.GetAsset())
404   Если (UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(Asset))
406     Вызывает Asset->MarkPackageDirty()
408     Если (GetFindWholeWord())
410       Объявляет — const FAnimationCurveIdentifier FindCurveId(FName(GetFindString()), ERawCurveTrackTypes::RCT_Float);
411       Объявляет — const FAnimationCurveIdentifier ReplaceCurveId(FName(GetReplaceString()), ERawCurveTrackTypes::RCT_Float);
412       Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(AnimSequenceBase->GetController(), LOCTEXT("ReplaceCurves", "Replace Curves"));
413       Вызывает AnimSequenceBase->GetController().RenameCurve(FindCurveId, ReplaceCurveId)
415     Иначе
417       Объявляет — TArray<TPair<FAnimationCurveIdentifier, FAnimationCurveIdentifier>> FindReplacePairs;
418       Объявляет — const TArray<FFloatCurve>& Curves = AnimSequenceBase->GetDataModel()->GetFloatCurves();
419       Перебор — for(const FFloatCurve& Curve : Curves)
421         Объявляет — FString CurveName = Curve.GetName().ToString();
422         Если (NameMatches(CurveName))
424           Объявляет — const FAnimationCurveIdentifier FindCurveId(*CurveName, ERawCurveTrackTypes::RCT_Float);
425           Объявляет — const FString NewName = CurveName.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
426           Объявляет — const FAnimationCurveIdentifier ReplaceCurveId(*NewName, ERawCurveTrackTypes::RCT_Float);
428           Вызывает FindReplacePairs.Emplace(FindCurveId, ReplaceCurveId)
432       Если (FindReplacePairs.Num() > 0)
434         Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(AnimSequenceBase->GetController(), LOCTEXT("ReplaceCurves", "Replace Curves"));
436         Перебор — for(const TPair<FAnimationCurveIdentifier, FAnimationCurveIdentifier>& FindReplacePair : FindReplacePairs)
438           Вызывает AnimSequenceBase->GetController().RenameCurve(FindReplacePair.Key, FindReplacePair.Value)
443   Иначе
443     Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(Asset))
445       Если (GetFindWholeWord())
447         Вызывает Asset->Modify()
449         Объявляет — const FName FindCurveName(GetFindString());
450         Объявляет — const FName ReplaceCurveName(GetReplaceString());
451         Вызывает PoseAsset->RenamePoseOrCurveName(FindCurveName, ReplaceCurveName)
453       Иначе
455         Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
457         Перебор — for(const FName& PoseName : PoseAsset->GetPoseFNames())
459           Объявляет — FString CurveName = PoseName.ToString();
460           Если (NameMatches(CurveName))
462             Объявляет — const FName FindCurveName(*CurveName);
463             Объявляет — const FString NewName = CurveName.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
464             Объявляет — const FName ReplaceCurveName(*NewName);
466             Вызывает FindReplacePairs.Emplace(FindCurveName, ReplaceCurveName)
470         Если (FindReplacePairs.Num() > 0)
472           Вызывает Asset->Modify()
474           Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
476             Вызывает PoseAsset->RenamePoseOrCurveName(FindReplacePair.Key, FindReplacePair.Value)
481     Иначе
481       Если (USkeleton* Skeleton = Cast<USkeleton>(Asset))
483         Если (GetFindWholeWord())
485           Вызывает Asset->Modify()
487           Объявляет — const FName FindCurveName(GetFindString());
488           Объявляет — const FName ReplaceCurveName(GetReplaceString());
489           Вызывает Skeleton->RenameCurveMetaData(FindCurveName, ReplaceCurveName)
491         Иначе
493           Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
495           Вызывает Skeleton->ForEachCurveMetaData([this, &FindReplacePairs](FName InCurveName, const FCurveMetaData& InMetaData) { const FString CurveNameString = InCurveName.ToString(); if(NameMatches(CurveNameString)) { const FName FindCurveName(InCurveName); const FString NewName = CurveNameString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase()); const FName ReplaceCurveName(*NewName); FindReplacePairs.Emplace(FindCurveName, ReplaceCurveName); } })
508           Если (FindReplacePairs.Num() > 0)
510             Вызывает Asset->Modify()
512             Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
514               Вызывает Skeleton->RenameCurveMetaData(FindReplacePair.Key, FindReplacePair.Value)
519       Иначе
519         Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset))
521           Если (UAnimCurveMetaData* AnimCurveMetaData = SkeletalMesh->GetAssetUserData<UAnimCurveMetaData>())
523             Если (GetFindWholeWord())
525               Вызывает Asset->Modify()
527               Объявляет — const FName FindCurveName(GetFindString());
528               Объявляет — const FName ReplaceCurveName(GetReplaceString());
529               Вызывает AnimCurveMetaData->RenameCurveMetaData(FindCurveName, ReplaceCurveName)
531             Иначе
533               Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
535               Вызывает AnimCurveMetaData->ForEachCurveMetaData([this, &FindReplacePairs](FName InCurveName, const FCurveMetaData& InMetaData) { const FString CurveNameString = InCurveName.ToString(); if(NameMatches(CurveNameString)) { const FName FindCurveName(InCurveName); const FString NewName = CurveNameString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase()); const FName ReplaceCurveName(*NewName); FindReplacePairs.Emplace(FindCurveName, ReplaceCurveName); } })
548               Если (FindReplacePairs.Num() > 0)
550                 Вызывает Asset->Modify()
552                 Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
554                   Вызывает AnimCurveMetaData->RenameCurveMetaData(FindReplacePair.Key, FindReplacePair.Value)
560           Если (GetSearchMorphTargets())
562             Если (GetFindWholeWord())
564               Вызывает Asset->Modify()
566               Объявляет — const FName FindMorphName(GetFindString());
567               Объявляет — const FName ReplaceMorphName(GetReplaceString());
568               Вызывает SkeletalMesh->RenameMorphTarget(FindMorphName, ReplaceMorphName)
570             Иначе
572               Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
574               Перебор — for(UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
576                 Объявляет — const FString MorphNameString = MorphTarget->GetName();
577                 Если (NameMatches(MorphNameString))
579                   Объявляет — const FName FindMorphName(MorphTarget->GetFName());
580                   Объявляет — const FString NewName = MorphNameString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
581                   Объявляет — const FName ReplaceMorphName(*NewName);
583                   Вызывает FindReplacePairs.Emplace(FindMorphName, ReplaceMorphName)
587               Если (FindReplacePairs.Num() > 0)
589                 Вызывает Asset->Modify()
591                 Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
593                   Вызывает SkeletalMesh->RenameMorphTarget(FindReplacePair.Key, FindReplacePair.Value)
599           Если (GetSearchMaterials())
601             Если (GetFindWholeWord())
603               Вызывает Asset->Modify()
605               Объявляет — const FName FindMorphName(GetFindString());
606               Объявляет — const FName ReplaceMorphName(GetReplaceString());
607               Вызывает UE::AnimAssetFindReplaceCurves::Private::RenameMaterialParameter(SkeletalMesh, FindMorphName, ReplaceMorphName)
609             Иначе
611               Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
613               Перебор — for (const FSkeletalMaterial& SkeletalMaterial : SkeletalMesh->GetMaterials())
615                 Объявляет — UMaterial* Material = (SkeletalMaterial.MaterialInterface != nullptr) ? SkeletalMaterial.MaterialInterface->GetMaterial() : nullptr;
616                 Если (Material)
618                   Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
619                   Объявляет — TArray<FGuid> OutParameterIds;
620                   Вызывает SkeletalMaterial.MaterialInterface->GetAllScalarParameterInfo(OutParameterInfo, OutParameterIds)
622                   Перебор — for (const FMaterialParameterInfo& MaterialParameterInfo : OutParameterInfo)
624                     Объявляет — const FString ParameterNameString = MaterialParameterInfo.Name.ToString();
625                     Если (NameMatches(ParameterNameString))
627                       Объявляет — const FName FindMorphName(MaterialParameterInfo.Name);
628                       Объявляет — const FString NewName = ParameterNameString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
629                       Объявляет — const FName ReplaceMorphName(*NewName);
631                       Вызывает FindReplacePairs.Emplace(FindMorphName, ReplaceMorphName)
637               Если (FindReplacePairs.Num() > 0)
639                 Вызывает Asset->Modify()
641                 Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
643                   Вызывает UE::AnimAssetFindReplaceCurves::Private::RenameMaterialParameter(SkeletalMesh, FindReplacePair.Key, FindReplacePair.Value)
```

<a id="sym-1067547"></a>

## UAnimAssetFindReplaceCurves::ReplaceInAsset::__anon342e2fb70602

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 496 · function

```
UAnimAssetFindReplaceCurves::ReplaceInAsset::__anon342e2fb70602(FName InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 496–506

```
495 Захват лямбды — [this, &FindReplacePairs]
497 Объявляет — const FString CurveNameString = InCurveName.ToString();
498 Если (NameMatches(CurveNameString))
500   Объявляет — const FName FindCurveName(InCurveName);
501   Объявляет — const FString NewName = CurveNameString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
502   Объявляет — const FName ReplaceCurveName(*NewName);
504   Вызывает FindReplacePairs.Emplace(FindCurveName, ReplaceCurveName)
```

<a id="sym-1067548"></a>

## UAnimAssetFindReplaceCurves::ReplaceInAsset::__anon342e2fb70702

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 536 · function

```
UAnimAssetFindReplaceCurves::ReplaceInAsset::__anon342e2fb70702(FName InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 536–546

```
535 Захват лямбды — [this, &FindReplacePairs]
537 Объявляет — const FString CurveNameString = InCurveName.ToString();
538 Если (NameMatches(CurveNameString))
540   Объявляет — const FName FindCurveName(InCurveName);
541   Объявляет — const FString NewName = CurveNameString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
542   Объявляет — const FName ReplaceCurveName(*NewName);
544   Вызывает FindReplacePairs.Emplace(FindCurveName, ReplaceCurveName)
```

<a id="sym-1067549"></a>

## UAnimAssetFindReplaceCurves::RemoveInAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 652 · function

```
void UAnimAssetFindReplaceCurves::RemoveInAsset(const FAssetData & InAssetData) const
```

AST · строки 652–830

```
654 Если (UObject* Asset = InAssetData.GetAsset())
656   Если (UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(Asset))
658     Вызывает Asset->MarkPackageDirty()
660     Если (GetFindWholeWord())
662       Объявляет — const FAnimationCurveIdentifier CurveId(FName(GetFindString()), ERawCurveTrackTypes::RCT_Float);
663       Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(AnimSequenceBase->GetController(), LOCTEXT("RemoveCurves", "Remove Curves"));
664       Вызывает AnimSequenceBase->GetController().RemoveCurve(CurveId)
666     Иначе
668       Объявляет — TSet<FAnimationCurveIdentifier> CurveIdsToRemove;
669       Объявляет — const TArray<FFloatCurve>& Curves = AnimSequenceBase->GetDataModel()->GetFloatCurves();
670       Перебор — for(const FFloatCurve& Curve : Curves)
672         Объявляет — FString CurveName = Curve.GetName().ToString();
673         Если (NameMatches(CurveName))
675           Объявляет — const FAnimationCurveIdentifier CurveId(*CurveName, ERawCurveTrackTypes::RCT_Float);
676           Вызывает CurveIdsToRemove.Add(CurveId)
680       Если (CurveIdsToRemove.Num() > 0)
682         Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(AnimSequenceBase->GetController(), LOCTEXT("RemoveCurves", "Remove Curves"));
683         Перебор — for(const FAnimationCurveIdentifier& CurveIdToRemove : CurveIdsToRemove)
685           Вызывает AnimSequenceBase->GetController().RemoveCurve(CurveIdToRemove)
690   Иначе
690     Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(Asset))
692       Если (GetFindWholeWord())
694         Вызывает Asset->Modify()
695         Вызывает PoseAsset->RemovePoseOrCurveNames({ FName(GetFindString()) })
697       Иначе
699         Объявляет — TArray<FName> CurveIdsToRemove;
701         Перебор — for(const FName& PoseName : PoseAsset->GetPoseFNames())
703           Если (NameMatches(PoseName.ToString()))
705             Вызывает CurveIdsToRemove.AddUnique(PoseName)
709         Перебор — for(const FName& CurveName : PoseAsset->GetCurveFNames())
711           Если (NameMatches(CurveName.ToString()))
713             Вызывает CurveIdsToRemove.AddUnique(CurveName)
717         Если (CurveIdsToRemove.Num() > 0)
719           Вызывает Asset->Modify()
720           Вызывает PoseAsset->RemovePoseOrCurveNames(CurveIdsToRemove)
724     Иначе
724       Если (USkeleton* Skeleton = Cast<USkeleton>(Asset))
726         Если (GetFindWholeWord())
728           Вызывает Asset->Modify()
729           Вызывает Skeleton->RemoveCurveMetaData(FName(GetFindString()))
731         Иначе
733           Объявляет — TArray<FName> CurvesToRemove;
734           Вызывает Skeleton->ForEachCurveMetaData([this, &CurvesToRemove](FName InCurveName, const FCurveMetaData& InCurveMetaData) { if(NameMatches(InCurveName.ToString())) { CurvesToRemove.AddUnique(InCurveName); } })
742           Если (CurvesToRemove.Num() > 0)
744             Вызывает Asset->Modify()
745             Вызывает Skeleton->RemoveCurveMetaData(CurvesToRemove)
749       Иначе
749         Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset))
751           Если (UAnimCurveMetaData* AnimCurveMetaData = SkeletalMesh->GetAssetUserData<UAnimCurveMetaData>())
753             Если (GetFindWholeWord())
755               Вызывает Asset->Modify()
756               Вызывает AnimCurveMetaData->RemoveCurveMetaData(FName(GetFindString()))
758             Иначе
760               Объявляет — TArray<FName> CurvesToRemove;
761               Вызывает AnimCurveMetaData->ForEachCurveMetaData([this, &CurvesToRemove](FName InCurveName, const FCurveMetaData& InCurveMetaData) { if(NameMatches(InCurveName.ToString())) { CurvesToRemove.AddUnique(InCurveName); } })
769               Если (CurvesToRemove.Num() > 0)
771                 Вызывает Asset->Modify()
772                 Вызывает AnimCurveMetaData->RemoveCurveMetaData(CurvesToRemove)
777           Если (GetSearchMorphTargets())
779             Если (GetFindWholeWord())
781               Вызывает Asset->Modify()
782               Вызывает SkeletalMesh->RemoveMorphTargets({FName(GetFindString())})
784             Иначе
786               Объявляет — TArray<FName> MorphsToRemove;
787               Перебор — for(UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
789                 Если (NameMatches(MorphTarget->GetFName().ToString()))
791                   Вызывает MorphsToRemove.AddUnique(MorphTarget->GetFName())
795               Если (MorphsToRemove.Num() > 0)
797                 Вызывает Asset->Modify()
798                 Вызывает SkeletalMesh->RemoveMorphTargets(MorphsToRemove)
803           Если (GetSearchMaterials())
805             Если (GetFindWholeWord())
807               Вызывает Asset->Modify()
808               Вызывает UE::AnimAssetFindReplaceCurves::Private::RemoveMaterialParameters(SkeletalMesh, {FName(GetFindString())})
810             Иначе
812               Объявляет — TArray<FName> MaterialParametersToRemove;
813               Перебор — for(UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
815                 Если (NameMatches(MorphTarget->GetFName().ToString()))
817                   Вызывает MaterialParametersToRemove.AddUnique(MorphTarget->GetFName())
821               Если (MaterialParametersToRemove.Num() > 0)
823                 Вызывает Asset->Modify()
824                 Вызывает UE::AnimAssetFindReplaceCurves::Private::RemoveMaterialParameters(SkeletalMesh, MaterialParametersToRemove)
```

<a id="sym-1067550"></a>

## UAnimAssetFindReplaceCurves::RemoveInAsset::__anon342e2fb70802

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 735 · function

```
UAnimAssetFindReplaceCurves::RemoveInAsset::__anon342e2fb70802(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 735–740

```
734 Захват лямбды — [this, &CurvesToRemove]
736 Если (NameMatches(InCurveName.ToString()))
738   Вызывает CurvesToRemove.AddUnique(InCurveName)
```

<a id="sym-1067551"></a>

## UAnimAssetFindReplaceCurves::RemoveInAsset::__anon342e2fb70902

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 762 · function

```
UAnimAssetFindReplaceCurves::RemoveInAsset::__anon342e2fb70902(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 762–767

```
761 Захват лямбды — [this, &CurvesToRemove]
763 Если (NameMatches(InCurveName.ToString()))
765   Вызывает CurvesToRemove.AddUnique(InCurveName)
```

<a id="sym-1067552"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 832 · function

```
void UAnimAssetFindReplaceCurves::ExtendToolbar(FToolMenuSection & InSection)
```

AST · строки 832–878

```
834 Вызывает Super::ExtendToolbar(InSection)
836 Вызывает InSection.AddDynamicEntry("CurveSearchOptions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { FToolUIAction SearchMorphTargetsCheckbox; SearchMorphTargetsCheckbox.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { SetSearchMorphTargets(!GetSearchMorphTargets()); }); SearchMorphTargetsCheckbox.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([this](const FToolMenuContext& InContext) { return GetSearchMorphTargets() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); InSection.AddEntry( FToolMenuEntry::InitToolBarButton( "SearchMorphTargets", SearchMorphTargetsCheckbox, LOCTEXT("SearchMorphTargetsCheckboxLabel", "Morph Targets"), LOCTEXT("SearchMorphTargetsCheckboxTooltip", "Whether to search morph targets in skeletal meshes while searching for curves."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.MorphTargetPreviewer"), EUserInterfaceActionType::ToggleButton)); FToolUIAction SearchMaterialsCheckbox; SearchMaterialsCheckbox.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { SetSearchMaterials(!GetSearchMaterials()); }); SearchMaterialsCheckbox.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([this](const FToolMenuContext& InContext) { return GetSearchMaterials() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); InSection.AddEntry( FToolMenuEntry::InitToolBarButton( "SearchMaterials", SearchMaterialsCheckbox, LOCTEXT("SearchMaterialsCheckboxLabel", "Materials"), LOCTEXT("SearchMaterialsCheckboxTooltip", "Whether to search material parameters in skeletal meshes while searching for curves."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"), EUserInterfaceActionType::ToggleButton)); }))
```

<a id="sym-1067553"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 837 · function

```
UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 837–877

```
836 Захват лямбды — [this]
838 Объявляет — FToolUIAction SearchMorphTargetsCheckbox;
839 Записывает в SearchMorphTargetsCheckbox.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { SetSearchMorphTargets(!GetSearchMorphTargets()); })
844 Записывает в SearchMorphTargetsCheckbox.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([this](const FToolMenuContext& InContext) { return GetSearchMorphTargets() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
849 Вызывает InSection.AddEntry( FToolMenuEntry::InitToolBarButton( "SearchMorphTargets", SearchMorphTargetsCheckbox, LOCTEXT("SearchMorphTargetsCheckboxLabel", "Morph Targets"), LOCTEXT("SearchMorphTargetsCheckboxTooltip", "Whether to search morph targets in skeletal meshes while searching for curves."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.MorphTargetPreviewer"), EUserInterfaceActionType::ToggleButton))
858 Объявляет — FToolUIAction SearchMaterialsCheckbox;
859 Записывает в SearchMaterialsCheckbox.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { SetSearchMaterials(!GetSearchMaterials()); })
864 Записывает в SearchMaterialsCheckbox.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([this](const FToolMenuContext& InContext) { return GetSearchMaterials() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
869 Вызывает InSection.AddEntry( FToolMenuEntry::InitToolBarButton( "SearchMaterials", SearchMaterialsCheckbox, LOCTEXT("SearchMaterialsCheckboxLabel", "Materials"), LOCTEXT("SearchMaterialsCheckboxTooltip", "Whether to search material parameters in skeletal meshes while searching for curves."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"), EUserInterfaceActionType::ToggleButton))
```

<a id="sym-1067554"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70b02

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 840 · function

```
UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70b02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 840–842

```
839 Захват лямбды — [this]
841 Вызывает SetSearchMorphTargets(!GetSearchMorphTargets())
```

<a id="sym-1067555"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70c02

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 845 · function

```
UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70c02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 845–847

```
844 Захват лямбды — [this]
846 Возвращает GetSearchMorphTargets() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1067556"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70d02

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 860 · function

```
UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70d02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [this]
861 Вызывает SetSearchMaterials(!GetSearchMaterials())
```

<a id="sym-1067557"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70e02

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 865 · function

```
UAnimAssetFindReplaceCurves::ExtendToolbar::__anon342e2fb70a02::__anon342e2fb70e02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 865–867

```
864 Захват лямбды — [this]
866 Возвращает GetSearchMaterials() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1067558"></a>

## UAnimAssetFindReplaceCurves::GetAutoCompleteNames

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 880 · function

```
void UAnimAssetFindReplaceCurves::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

AST · строки 880–905

```
882 Перебор — for (const FAssetData& AssetData : InAssetDatas)
884   Объявляет — auto GetNamesForAsset = [this, &OutUniqueNames](const FAssetData& InAssetData, FName InTag, const FString& InDelimiter) { const FString TagValue = InAssetData.GetTagValueRef<FString>(InTag); if (!TagValue.IsEmpty()) { UE::String::ParseTokens(TagValue, *USkeleton::CurveTagDelimiter, [&OutUniqueNames](FStringView InToken) { OutUniqueNames.Add(FString(InToken)); }, UE::String::EParseTokensOptions::SkipEmpty); } };
896   Вызывает GetNamesForAsset(AssetData, USkeleton::CurveNameTag, USkeleton::CurveTagDelimiter)
898   Объявляет — UClass* AssetClass = AssetData.GetClass();
899   Если (AssetClass->IsChildOf(USkeletalMesh::StaticClass()))
901     Вызывает GetNamesForAsset(AssetData, USkeletalMesh::MorphNamesTag, USkeletalMesh::MorphNamesTagDelimiter)
902     Вызывает GetNamesForAsset(AssetData, USkeletalMesh::MaterialParamNamesTag, USkeletalMesh::MaterialParamNamesTagDelimiter)
```

<a id="sym-1067559"></a>

## UAnimAssetFindReplaceCurves::GetAutoCompleteNames::__anon342e2fb70f02

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 885 · function

```
UAnimAssetFindReplaceCurves::GetAutoCompleteNames::__anon342e2fb70f02(const FAssetData& InAssetData, FName InTag, const FString& InDelimiter)
```

Лямбда AST · строки 885–894

```
884 Захват лямбды — [this, &OutUniqueNames]
886 Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(InTag);
887 Если (!TagValue.IsEmpty())
889   Вызывает UE::String::ParseTokens(TagValue, *USkeleton::CurveTagDelimiter, [&OutUniqueNames](FStringView InToken) { OutUniqueNames.Add(FString(InToken)); }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1067560"></a>

## UAnimAssetFindReplaceCurves::GetAutoCompleteNames::__anon342e2fb70f02::__anon342e2fb71002

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 890 · function

```
UAnimAssetFindReplaceCurves::GetAutoCompleteNames::__anon342e2fb70f02::__anon342e2fb71002(FStringView InToken)
```

Лямбда AST · строки 890–892

```
889 Захват лямбды — [&OutUniqueNames]
891 Вызывает OutUniqueNames.Add(FString(InToken))
```

<a id="sym-1067561"></a>

## UAnimAssetFindReplaceCurves::SetSearchMorphTargets

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 907 · function

```
void UAnimAssetFindReplaceCurves::SetSearchMorphTargets(bool bInSearchMorphTargets)
```

AST · строки 907–911

```
909 Записывает в bSearchMorphTargets значение bInSearchMorphTargets
910 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067562"></a>

## UAnimAssetFindReplaceCurves::SetSearchMaterials

Source/Editor/Persona/Private/AnimAssetFindReplaceCurves.cpp, строка 913 · function

```
void UAnimAssetFindReplaceCurves::SetSearchMaterials(bool bInSearchMaterials)
```

AST · строки 913–917

```
915 Записывает в bSearchMaterials значение bInSearchMaterials
916 Вызывает RequestRefreshSearchResults()
```

<a id="sym-1067563"></a>

## UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 19 · function

```
FString UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

AST · строки 19–67

```
21 Если (GetFindString().IsEmpty())
23   Возвращает FString()
26 Объявляет — auto GetMatchingNotifyNamesForAsset = [this](const FAssetData& InAssetData, TArray<FString>& OutNotifyNames) { const FString TagValue = InAssetData.GetTagValueRef<FString>(USkeleton::AnimNotifyTag); if (!TagValue.IsEmpty()) { UE::String::ParseTokens(TagValue, *USkeleton::AnimNotifyTagDelimiter, [this, &OutNotifyNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutNotifyNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutNotifyNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty); } };
51 Объявляет — TStringBuilder<128> Builder;
52 Объявляет — TArray<FString> NotifyNames;
53 Вызывает GetMatchingNotifyNamesForAsset(InAssetData, NotifyNames)
54 Если (NotifyNames.Num() > 0)
56   Цикл — for(int32 NameIndex = 0; NameIndex < NotifyNames.Num(); ++NameIndex)
58     Вызывает Builder.Append(NotifyNames[NameIndex])
59     Если (NameIndex != NotifyNames.Num() - 1)
61       Вызывает Builder.Append(TEXT(", "))
66 Возвращает FString(Builder.ToString())
```

<a id="sym-1067564"></a>

## UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData::__anon7c4980e00102

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 27 · function

```
UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData::__anon7c4980e00102(const FAssetData& InAssetData, TArray<FString>& OutNotifyNames)
```

Лямбда AST · строки 27–49

```
26 Захват лямбды — [this]
28 Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(USkeleton::AnimNotifyTag);
29 Если (!TagValue.IsEmpty())
31   Вызывает UE::String::ParseTokens(TagValue, *USkeleton::AnimNotifyTagDelimiter, [this, &OutNotifyNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutNotifyNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutNotifyNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1067565"></a>

## UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData::__anon7c4980e00102::__anon7c4980e00202

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 32 · function

```
UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData::__anon7c4980e00102::__anon7c4980e00202(FStringView InToken)
```

Лямбда AST · строки 32–47

```
31 Захват лямбды — [this, &OutNotifyNames]
33 Если (GetFindWholeWord())
35   Если (InToken.Compare(GetFindString(), GetSearchCase()) == 0)
37     Вызывает OutNotifyNames.Add(FString(InToken))
40 Иначе
42   Если (UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE)
44     Вызывает OutNotifyNames.Add(FString(InToken))
```

<a id="sym-1067566"></a>

## UAnimAssetFindReplaceNotifies::GetSupportedAssetTypes

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 69 · function

```
TConstArrayView<UClass * > UAnimAssetFindReplaceNotifies::GetSupportedAssetTypes() const
```

AST · строки 69–93

```
71 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
73 Объявляет — static TArray<UClass*> Types;
74 Объявляет — static uint32 Version = 0;
75 Если (Types.Num() == 0 || Version != PersonaModule.GetNotifyHostAssetVersion())
77   Вызывает Types.Reset()
78   Вызывает Types.Append({ UAnimSequenceBase::StaticClass(), USkeleton::StaticClass() })
80   Перебор — for(const FTopLevelAssetPath& TopLevelAssetPath : PersonaModule.GetAllNotifyHostAssetClassPaths())
82     Объявляет — FSoftClassPath SoftClassPath(TopLevelAssetPath.ToString());
83     Если (UClass* ResolvedClass = SoftClassPath.ResolveClass())
85       Вызывает Types.Add(ResolvedClass)
89   Записывает в Version значение PersonaModule.GetNotifyHostAssetVersion()
92 Возвращает Types
```

<a id="sym-1067567"></a>

## UAnimAssetFindReplaceNotifies::ShouldFilterOutAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 95 · function

```
bool UAnimAssetFindReplaceNotifies::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

AST · строки 95–162

```
97 Объявляет — FString TagValue;
98 Если (InAssetData.GetTagValue<FString>(USkeleton::AnimNotifyTag, TagValue))
100   Записывает в bOutIsOldAsset значение false
102   Если (GetFindString().IsEmpty())
104     Возвращает true
107   Если (GetSkeletonFilter().IsValid() )
109     Если (InAssetData.GetClass() != USkeleton::StaticClass())
111       Объявляет — FString SkeletonPath;
112       Если (InAssetData.GetTagValue<FString>(TEXT("Skeleton"), SkeletonPath))
114         Если (SkeletonPath != GetSkeletonFilter().GetExportTextName())
116           Возвращает true
120     Иначе
122       Если (InAssetData.ToSoftObjectPath() != GetSkeletonFilter().ToSoftObjectPath())
124         Возвращает true
129   Объявляет — bool bFoundMatch = false;
130   Вызывает UE::String::ParseTokens(TagValue, *USkeleton::AnimNotifyTagDelimiter, [this, &bFoundMatch](FStringView InToken) { if(NameMatches(InToken)) { bFoundMatch = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
138   Если (bFoundMatch)
140     Возвращает false
143 Иначе
145   Объявляет — const UClass* AssetClass = InAssetData.GetClass();
146   Если (AssetClass->IsChildOf(UAnimSequenceBase::StaticClass()))
148     Записывает в bOutIsOldAsset значение true
150   Иначе
150     Если (AssetClass->IsChildOf(USkeleton::StaticClass()))
152       Записывает в bOutIsOldAsset значение true
154     Иначе
157       Записывает в bOutIsOldAsset значение false
161 Возвращает true
```

<a id="sym-1067568"></a>

## UAnimAssetFindReplaceNotifies::ShouldFilterOutAsset::__anon7c4980e00302

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 131 · function

```
UAnimAssetFindReplaceNotifies::ShouldFilterOutAsset::__anon7c4980e00302(FStringView InToken)
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — [this, &bFoundMatch]
132 Если (NameMatches(InToken))
134   Записывает в bFoundMatch значение true
```

<a id="sym-1067569"></a>

## UAnimAssetFindReplaceNotifies::ReplaceInAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 164 · function

```
void UAnimAssetFindReplaceNotifies::ReplaceInAsset(const FAssetData & InAssetData) const
```

AST · строки 164–248

```
166 Если (UObject* Asset = InAssetData.GetAsset())
168   Если (UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(Asset))
170     Если (GetFindWholeWord())
172       Вызывает Asset->Modify()
173       Вызывает AnimSequenceBase->RenameNotifies(FName(GetFindString()), FName(GetReplaceString()))
175     Иначе
177       Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
179       Перебор — for(const FAnimNotifyEvent& Notify : AnimSequenceBase->Notifies)
183         Объявляет — FString NotifyName = Notify.NotifyName.ToString();
184         Если (NameMatches(NotifyName))
186           Объявляет — const FName FindNotifyName(*NotifyName);
187           Объявляет — const FString NewName = NotifyName.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
188           Объявляет — const FName ReplaceNotifyName(*NewName);
189           Вызывает FindReplacePairs.AddUnique(TPair<FName, FName>(FindNotifyName, ReplaceNotifyName))
194       Если (FindReplacePairs.Num() > 0)
196         Вызывает Asset->Modify()
198         Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
200           Вызывает AnimSequenceBase->RenameNotifies(FindReplacePair.Key, FindReplacePair.Value)
205   Иначе
205     Если (USkeleton* Skeleton = Cast<USkeleton>(Asset))
207       Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
208       Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(Skeleton);
209       Если (GetFindWholeWord())
211         Вызывает Asset->Modify()
212         Вызывает EditableSkeleton->RenameNotify(FName(GetReplaceString()), FName(GetFindString()), false)
214       Иначе
216         Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
218         Перебор — for(const FName& NotifyName : Skeleton->AnimationNotifies)
220           Объявляет — FString NotifyString = NotifyName.ToString();
221           Если (NameMatches(NotifyString))
223             Объявляет — const FString NewName = NotifyString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
224             Объявляет — const FName ReplaceNotifyName(*NewName);
225             Вызывает FindReplacePairs.AddUnique(TPair<FName, FName>(NotifyName, ReplaceNotifyName))
229         Если (FindReplacePairs.Num() > 0)
231           Вызывает Asset->Modify()
232           Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
234             Вызывает EditableSkeleton->RenameNotify(FindReplacePair.Value, FindReplacePair.Key, false)
239     Иначе
241       Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
242       Если (const FPersonaModule::FNotifyHostAssetParameters* NotifyHostParameters = PersonaModule.FindNotifyHostAsset(Asset))
244         Вызывает NotifyHostParameters->OnReplaceNotify.ExecuteIfBound(Asset, GetFindStringRef(), GetReplaceStringRef(), GetFindWholeWord(), GetSearchCase())
```

<a id="sym-1067570"></a>

## UAnimAssetFindReplaceNotifies::RemoveInAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 250 · function

```
void UAnimAssetFindReplaceNotifies::RemoveInAsset(const FAssetData & InAssetData) const
```

AST · строки 250–315

```
252 Если (UObject* Asset = InAssetData.GetAsset())
254   Если (UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(Asset))
256     Если (GetFindWholeWord())
258       Вызывает Asset->Modify()
259       Вызывает AnimSequenceBase->RemoveNotifies( { FName(GetFindString()) } )
261     Иначе
263       Объявляет — TArray<FName> NotifiesToRemove;
264       Перебор — for(const FAnimNotifyEvent& Notify : AnimSequenceBase->Notifies)
266         Объявляет — FString NotifyNameString = Notify.NotifyName.ToString();
267         Если (NameMatches(NotifyNameString))
269           Вызывает NotifiesToRemove.AddUnique(Notify.NotifyName)
273       Если (NotifiesToRemove.Num() > 0)
275         Вызывает Asset->Modify()
276         Вызывает AnimSequenceBase->RemoveNotifies(NotifiesToRemove)
280   Иначе
280     Если (USkeleton* Skeleton = Cast<USkeleton>(Asset))
282       Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
283       Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(Skeleton);
284       Если (GetFindWholeWord())
286         Вызывает EditableSkeleton->DeleteAnimNotifies( { FName(GetFindString()) }, false)
288       Иначе
290         Объявляет — TArray<FName> NotifiesToRemove;
292         Перебор — for(const FName& NotifyName : Skeleton->AnimationNotifies)
294           Если (NameMatches(NotifyName.ToString()))
296             Вызывает NotifiesToRemove.AddUnique(NotifyName)
300         Если (NotifiesToRemove.Num() > 0)
302           Вызывает EditableSkeleton->DeleteAnimNotifies(NotifiesToRemove, false)
307 Иначе
309   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
310   Если (const FPersonaModule::FNotifyHostAssetParameters* NotifyHostParameters = PersonaModule.FindNotifyHostAsset(Asset))
312     Вызывает NotifyHostParameters->OnRemoveNotify.ExecuteIfBound(Asset, GetFindStringRef(), GetFindWholeWord(), GetSearchCase())
```

<a id="sym-1067571"></a>

## UAnimAssetFindReplaceNotifies::GetAutoCompleteNames

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 317 · function

```
void UAnimAssetFindReplaceNotifies::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

AST · строки 317–330

```
319 Перебор — for (const FAssetData& AssetData : InAssetDatas)
321   Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(USkeleton::AnimNotifyTag);
322   Если (!TagValue.IsEmpty())
324     Вызывает UE::String::ParseTokens(TagValue, *USkeleton::AnimNotifyTagDelimiter, [&OutUniqueNames](FStringView InToken) { OutUniqueNames.Add(FString(InToken)); }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1067572"></a>

## UAnimAssetFindReplaceNotifies::GetAutoCompleteNames::__anon7c4980e00402

Source/Editor/Persona/Private/AnimAssetFindReplaceNotifies.cpp, строка 325 · function

```
UAnimAssetFindReplaceNotifies::GetAutoCompleteNames::__anon7c4980e00402(FStringView InToken)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [&OutUniqueNames]
326 Вызывает OutUniqueNames.Add(FString(InToken))
```

<a id="sym-1067573"></a>

## UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 18 · function

```
FString UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

AST · строки 18–66

```
20 Если (GetFindString().IsEmpty())
22   Возвращает FString()
25 Объявляет — auto GetMatchingSyncMarkerNamesForAsset = [this](const FAssetData& InAssetData, TArray<FString>& OutSyncMarkerNames) { const FString TagValue = InAssetData.GetTagValueRef<FString>(USkeleton::AnimSyncMarkerTag); if (!TagValue.IsEmpty()) { UE::String::ParseTokens(TagValue, *USkeleton::AnimSyncMarkerTagDelimiter, [this, &OutSyncMarkerNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutSyncMarkerNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutSyncMarkerNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty); } };
50 Объявляет — TStringBuilder<128> Builder;
51 Объявляет — TArray<FString> SyncMarkerNames;
52 Вызывает GetMatchingSyncMarkerNamesForAsset(InAssetData, SyncMarkerNames)
53 Если (SyncMarkerNames.Num() > 0)
55   Цикл — for(int32 NameIndex = 0; NameIndex < SyncMarkerNames.Num(); ++NameIndex)
57     Вызывает Builder.Append(SyncMarkerNames[NameIndex])
58     Если (NameIndex != SyncMarkerNames.Num() - 1)
60       Вызывает Builder.Append(TEXT(", "))
65 Возвращает FString(Builder.ToString())
```

<a id="sym-1067574"></a>

## UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData::__anond80265b10102

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 26 · function

```
UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData::__anond80265b10102(const FAssetData& InAssetData, TArray<FString>& OutSyncMarkerNames)
```

Лямбда AST · строки 26–48

```
25 Захват лямбды — [this]
27 Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(USkeleton::AnimSyncMarkerTag);
28 Если (!TagValue.IsEmpty())
30   Вызывает UE::String::ParseTokens(TagValue, *USkeleton::AnimSyncMarkerTagDelimiter, [this, &OutSyncMarkerNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutSyncMarkerNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutSyncMarkerNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1067575"></a>

## UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData::__anond80265b10102::__anond80265b10202

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 31 · function

```
UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData::__anond80265b10102::__anond80265b10202(FStringView InToken)
```

Лямбда AST · строки 31–46

```
30 Захват лямбды — [this, &OutSyncMarkerNames]
32 Если (GetFindWholeWord())
34   Если (InToken.Compare(GetFindString(), GetSearchCase()) == 0)
36     Вызывает OutSyncMarkerNames.Add(FString(InToken))
39 Иначе
41   Если (UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE)
43     Вызывает OutSyncMarkerNames.Add(FString(InToken))
```

<a id="sym-1067576"></a>

## UAnimAssetFindReplaceSyncMarkers::GetSupportedAssetTypes

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 68 · function

```
TConstArrayView<UClass * > UAnimAssetFindReplaceSyncMarkers::GetSupportedAssetTypes() const
```

AST · строки 68–72

```
70 Объявляет — static UClass* Types[] = { UAnimSequence::StaticClass(), USkeleton::StaticClass() };
71 Возвращает Types
```

<a id="sym-1067577"></a>

## UAnimAssetFindReplaceSyncMarkers::ShouldFilterOutAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 74 · function

```
bool UAnimAssetFindReplaceSyncMarkers::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

AST · строки 74–141

```
76 Объявляет — FString TagValue;
77 Если (InAssetData.GetTagValue<FString>(USkeleton::AnimSyncMarkerTag, TagValue))
79   Записывает в bOutIsOldAsset значение false
81   Если (GetFindString().IsEmpty())
83     Возвращает true
86   Если (GetSkeletonFilter().IsValid() )
88     Если (InAssetData.GetClass() != USkeleton::StaticClass())
90       Объявляет — FString SkeletonPath;
91       Если (InAssetData.GetTagValue<FString>(TEXT("Skeleton"), SkeletonPath))
93         Если (SkeletonPath != GetSkeletonFilter().GetExportTextName())
95           Возвращает true
99     Иначе
101       Если (InAssetData.ToSoftObjectPath() != GetSkeletonFilter().ToSoftObjectPath())
103         Возвращает true
108   Объявляет — bool bFoundMatch = false;
109   Вызывает UE::String::ParseTokens(TagValue, *USkeleton::AnimSyncMarkerTagDelimiter, [this, &bFoundMatch](FStringView InToken) { if(NameMatches(InToken)) { bFoundMatch = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
117   Если (bFoundMatch)
119     Возвращает false
122 Иначе
124   Объявляет — const UClass* AssetClass = InAssetData.GetClass();
125   Если (AssetClass->IsChildOf(UAnimSequence::StaticClass()))
127     Записывает в bOutIsOldAsset значение true
129   Иначе
129     Если (AssetClass->IsChildOf(USkeleton::StaticClass()))
131       Записывает в bOutIsOldAsset значение true
133     Иначе
136       Записывает в bOutIsOldAsset значение false
140 Возвращает true
```

<a id="sym-1067578"></a>

## UAnimAssetFindReplaceSyncMarkers::ShouldFilterOutAsset::__anond80265b10302

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 110 · function

```
UAnimAssetFindReplaceSyncMarkers::ShouldFilterOutAsset::__anond80265b10302(FStringView InToken)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [this, &bFoundMatch]
111 Если (NameMatches(InToken))
113   Записывает в bFoundMatch значение true
```

<a id="sym-1067579"></a>

## UAnimAssetFindReplaceSyncMarkers::ReplaceInAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 143 · function

```
void UAnimAssetFindReplaceSyncMarkers::ReplaceInAsset(const FAssetData & InAssetData) const
```

AST · строки 143–216

```
145 Если (UObject* Asset = InAssetData.GetAsset())
147   Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Asset))
149     Если (GetFindWholeWord())
151       Вызывает Asset->Modify()
152       Вызывает AnimSequence->RenameSyncMarkers(FName(GetFindString()), FName(GetReplaceString()))
154     Иначе
156       Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
158       Перебор — for(const FAnimSyncMarker& SyncMarker : AnimSequence->AuthoredSyncMarkers)
160         Объявляет — FString SyncMarkerName = SyncMarker.MarkerName.ToString();
161         Если (NameMatches(SyncMarkerName))
163           Объявляет — const FName FindSyncMarkerName(*SyncMarkerName);
164           Объявляет — const FString NewName = SyncMarkerName.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
165           Объявляет — const FName ReplaceSyncMarkerName(*NewName);
166           Вызывает FindReplacePairs.AddUnique(TPair<FName, FName>(FindSyncMarkerName, ReplaceSyncMarkerName))
170       Если (FindReplacePairs.Num() > 0)
172         Вызывает Asset->Modify()
174         Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
176           Вызывает AnimSequence->RenameSyncMarkers(FindReplacePair.Key, FindReplacePair.Value)
181   Иначе
181     Если (USkeleton* Skeleton = Cast<USkeleton>(Asset))
183       Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
184       Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(Skeleton);
185       Если (GetFindWholeWord())
187         Вызывает Asset->Modify()
188         Вызывает EditableSkeleton->RenameSyncMarker(FName(GetReplaceString()), FName(GetFindString()))
190       Иначе
192         Объявляет — TArray<TPair<FName, FName>> FindReplacePairs;
194         Перебор — for(const FName& SyncMarkerName : Skeleton->GetExistingMarkerNames())
196           Объявляет — FString SyncMarkerString = SyncMarkerName.ToString();
197           Если (NameMatches(SyncMarkerString))
199             Объявляет — const FString NewName = SyncMarkerString.Replace(*GetFindStringRef(), *GetReplaceStringRef(), GetSearchCase());
200             Объявляет — const FName ReplaceSyncMarkerName(*NewName);
201             Вызывает FindReplacePairs.AddUnique(TPair<FName, FName>(SyncMarkerName, ReplaceSyncMarkerName))
205         Если (FindReplacePairs.Num() > 0)
207           Вызывает Asset->Modify()
208           Перебор — for(const TPair<FName, FName>& FindReplacePair : FindReplacePairs)
210             Вызывает EditableSkeleton->RenameSyncMarker(FindReplacePair.Value, FindReplacePair.Key)
```

<a id="sym-1067580"></a>

## UAnimAssetFindReplaceSyncMarkers::RemoveInAsset

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 218 · function

```
void UAnimAssetFindReplaceSyncMarkers::RemoveInAsset(const FAssetData & InAssetData) const
```

AST · строки 218–275

```
220 Если (UObject* Asset = InAssetData.GetAsset())
222   Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Asset))
224     Если (GetFindWholeWord())
226       Вызывает Asset->Modify()
227       Вызывает AnimSequence->RemoveSyncMarkers( { FName(GetFindString()) } )
229     Иначе
231       Объявляет — TArray<FName> SyncMarkerToRemove;
232       Перебор — for(const FAnimSyncMarker& SyncMarker : AnimSequence->AuthoredSyncMarkers)
234         Объявляет — FString SyncMarkerNameString = SyncMarker.MarkerName.ToString();
235         Если (NameMatches(SyncMarkerNameString))
237           Вызывает SyncMarkerToRemove.AddUnique(SyncMarker.MarkerName)
241       Если (SyncMarkerToRemove.Num() > 0)
243         Вызывает Asset->Modify()
244         Вызывает AnimSequence->RemoveSyncMarkers(SyncMarkerToRemove)
248   Иначе
248     Если (USkeleton* Skeleton = Cast<USkeleton>(Asset))
250       Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
251       Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(Skeleton);
252       Если (GetFindWholeWord())
254         Вызывает EditableSkeleton->DeleteSyncMarkers( { FName(GetFindString()) } )
256       Иначе
258         Объявляет — TArray<FName> SyncMarkersToRemove;
260         Перебор — for(const FName& SyncMarkerName : Skeleton->GetExistingMarkerNames())
262           Если (NameMatches(SyncMarkerName.ToString()))
264             Вызывает SyncMarkersToRemove.AddUnique(SyncMarkerName)
268         Если (SyncMarkersToRemove.Num() > 0)
270           Вызывает EditableSkeleton->DeleteSyncMarkers(SyncMarkersToRemove)
```

<a id="sym-1067581"></a>

## UAnimAssetFindReplaceSyncMarkers::GetAutoCompleteNames

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 277 · function

```
void UAnimAssetFindReplaceSyncMarkers::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

AST · строки 277–290

```
279 Перебор — for (const FAssetData& AssetData : InAssetDatas)
281   Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(USkeleton::AnimSyncMarkerTag);
282   Если (!TagValue.IsEmpty())
284     Вызывает UE::String::ParseTokens(TagValue, *USkeleton::AnimSyncMarkerTagDelimiter, [&OutUniqueNames](FStringView InToken) { OutUniqueNames.Add(FString(InToken)); }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1067582"></a>

## UAnimAssetFindReplaceSyncMarkers::GetAutoCompleteNames::__anond80265b10402

Source/Editor/Persona/Private/AnimAssetFindReplaceSyncMarkers.cpp, строка 285 · function

```
UAnimAssetFindReplaceSyncMarkers::GetAutoCompleteNames::__anond80265b10402(FStringView InToken)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [&OutUniqueNames]
286 Вызывает OutUniqueNames.Add(FString(InToken))
```

<a id="sym-1067583"></a>

## FAnimGraphNodeDetails::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 57 · function

```
TSharedRef<IDetailCustomization> FAnimGraphNodeDetails::MakeInstance()
```

AST · строки 57–60

```
59 Возвращает MakeShareable(new FAnimGraphNodeDetails())
```

<a id="sym-1067584"></a>

## FAnimGraphNodeDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 62 · function

```
void FAnimGraphNodeDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 62–264

```
64 Записывает в DetailLayoutBuilder значение &DetailBuilder
66 Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjectsList;
67 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjectsList)
70 Объявляет — IDetailCategoryBuilder& PinOptionsCategory = DetailBuilder.EditCategory("PinOptions");
71 Объявляет — TSharedRef<IPropertyHandle> AvailablePins = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, ShowPinForProperties));
72 Вызывает DetailBuilder.HideProperty(AvailablePins)
75 Объявляет — UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(SelectedObjectsList[0].Get());
76 Если (AnimGraphNode == nullptr)
78   Завершает вызов без значения
82 Объявляет — IDetailCategoryBuilder& BindingCategory = DetailBuilder.EditCategory("Bindings");
83 Вызывает BindingCategory.SetSortOrder(MAX_int32)
85 Объявляет — TSharedRef<IPropertyHandle> BindingProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, Binding));
86 Вызывает BindingProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailBuilder]() { DetailBuilder.ForceRefreshDetails(); }))
91 Вызывает AnimGraphNode->OnPinVisibilityChanged().AddSP(this, &FAnimGraphNodeDetails::OnPinVisibilityChanged)
94 Объявляет — const UAnimGraphNode_Base* FirstNodeType = AnimGraphNode;
95 Цикл — for (int32 Index = 1; Index < SelectedObjectsList.Num(); ++Index)
97   Объявляет — UAnimGraphNode_Base* CurrentNode = Cast<UAnimGraphNode_Base>(SelectedObjectsList[Index].Get());
98   Если (!CurrentNode || CurrentNode->GetClass() != FirstNodeType->GetClass())
101     Завершает вызов без значения
103   Иначе
105     Вызывает CurrentNode->OnPinVisibilityChanged().AddSP(this, &FAnimGraphNodeDetails::OnPinVisibilityChanged)
109 Записывает в TargetSkeleton значение AnimGraphNode->HasValidBlueprint() ? AnimGraphNode->GetAnimBlueprint()->TargetSkeleton.Get() : nullptr
110 Записывает в TargetSkeletonName значение TargetSkeleton ? FObjectPropertyBase::GetExportPath(TargetSkeleton) : FString(TEXT(""))
111 Записывает в bIsAnimBPTemplate значение AnimGraphNode->HasValidBlueprint() ? AnimGraphNode->GetAnimBlueprint()->bIsTemplate : false
114 Объявляет — const FStructProperty* NodeProperty = AnimGraphNode->GetFNodeProperty();
115 Если (NodeProperty == nullptr)
117   Завершает вызов без значения
121 Если (DetailBuilder.GetDetailsViewSharedPtr() == nullptr)
123   Завершает вызов без значения
127 Вызывает AnimGraphNode->CustomizeDetails(DetailBuilder)
130 Если (AnimGraphNode->HasValidBlueprint() && AnimGraphNode->GetBlueprint()->BlueprintType == BPTYPE_Interface)
132   Вызывает DetailBuilder.HideCategory("Functions")
133   Вызывает DetailBuilder.HideCategory("Tag")
137 Объявляет — TSharedRef<IPropertyHandle> NodePropertyHandle = DetailBuilder.GetProperty(NodeProperty->GetFName(), AnimGraphNode->GetClass());
138 Вызывает DetailBuilder.HideProperty(NodePropertyHandle)
140 Объявляет — uint32 NumChildHandles = 0;
141 Объявляет — FPropertyAccess::Result Result = NodePropertyHandle->GetNumChildren(NumChildHandles);
142 Если (Result != FPropertyAccess::Fail)
144   Цикл — for (uint32 ChildHandleIndex = 0; ChildHandleIndex < NumChildHandles; ++ChildHandleIndex)
146     Объявляет — TSharedPtr<IPropertyHandle> TargetPropertyHandle = NodePropertyHandle->GetChildHandle(ChildHandleIndex);
147     Если (TargetPropertyHandle.IsValid())
149       Объявляет — FProperty* TargetProperty = TargetPropertyHandle->GetProperty();
150       Объявляет — IDetailCategoryBuilder& CurrentCategory = DetailBuilder.EditCategory(FObjectEditorUtils::GetCategoryFName(TargetProperty));
152       Объявляет — int32 CustomPinIndex = AnimGraphNode->ShowPinForProperties.IndexOfByPredicate([TargetProperty](const FOptionalPinFromProperty& InOptionalPin) { return TargetProperty->GetFName() == InOptionalPin.PropertyName; });
157       Если (CustomPinIndex != INDEX_NONE)
159         Объявляет — const FOptionalPinFromProperty& OptionalPin = AnimGraphNode->ShowPinForProperties[CustomPinIndex];
162         Если (!OptionalPin.bCanToggleVisibility && OptionalPin.bShowPin)
165           Вызывает DetailBuilder.HideProperty(TargetPropertyHandle)
166           Переходит к следующей итерации — continue;
169         Если (!TargetPropertyHandle->GetProperty())
171           Переходит к следующей итерации — continue;
175         Если (TargetPropertyHandle->IsCustomized())
177           Переходит к следующей итерации — continue;
185         Если (OptionalPin.bPropertyIsCustomized)
187           Переходит к следующей итерации — continue;
190         Объявляет — TSharedRef<SWidget> InternalCustomWidget = CreatePropertyWidget(TargetProperty, TargetPropertyHandle.ToSharedRef(), AnimGraphNode->GetClass());
192         Если (OptionalPin.bCanToggleVisibility)
194           Объявляет — IDetailPropertyRow& PropertyRow = CurrentCategory.AddProperty(TargetPropertyHandle);
196           Объявляет — TSharedPtr<SWidget> NameWidget;
197           Объявляет — TSharedPtr<SWidget> ValueWidget;
198           Объявляет — FDetailWidgetRow Row;
199           Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
201           Записывает в ValueWidget значение (InternalCustomWidget == SNullWidget::NullWidget) ? ValueWidget : InternalCustomWidget
203           Объявляет — const FName OptionalPinArrayEntryName(*FString::Printf(TEXT("ShowPinForProperties[%d].bShowPin"), CustomPinIndex));
204           Объявляет — TSharedRef<IPropertyHandle> ShowHidePropertyHandle = DetailBuilder.GetProperty(OptionalPinArrayEntryName);
206           Вызывает ShowHidePropertyHandle->MarkHiddenByCustomization()
208           Вызывает ValueWidget->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAnimGraphNodeDetails::GetVisibilityOfProperty, ShowHidePropertyHandle)))
211           Объявляет — TSharedPtr<SWidget> PropertyNameWidget;
212           Если (TargetProperty->HasMetaData(TEXT("EditCondition")))
214             Записывает в PropertyNameWidget значение SNew(STextBlock) .Text(TargetProperty->GetDisplayNameText()) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(TargetProperty->GetToolTipText())
219           Иначе
221             Записывает в PropertyNameWidget значение NameWidget
224           Записывает в NameWidget значение PropertyNameWidget
226           Объявляет — const bool bShowChildren = GetVisibilityOfProperty(ShowHidePropertyHandle) == EVisibility::Visible;
227           Операция — PropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
241         Иначе
241           Если (InternalCustomWidget != SNullWidget::NullWidget)
245             Объявляет — IDetailPropertyRow& PropertyRow = CurrentCategory.AddProperty(TargetPropertyHandle);
246             Операция — PropertyRow.CustomWidget() .NameContent() [ TargetPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InternalCustomWidget ]
256           Иначе
258             Вызывает CurrentCategory.AddProperty(TargetPropertyHandle)
```

<a id="sym-1067585"></a>

## FAnimGraphNodeDetails::CustomizeDetails::__anon5df2c4600102

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 87 · function

```
FAnimGraphNodeDetails::CustomizeDetails::__anon5df2c4600102()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [&DetailBuilder]
88 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-1067586"></a>

## FAnimGraphNodeDetails::CustomizeDetails::__anon5df2c4600202

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 153 · function

```
FAnimGraphNodeDetails::CustomizeDetails::__anon5df2c4600202(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [TargetProperty]
154 Возвращает TargetProperty->GetFName() == InOptionalPin.PropertyName
```

<a id="sym-1067587"></a>

## FAnimGraphNodeDetails::CreatePropertyWidget

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 267 · function

```
TSharedRef<SWidget> FAnimGraphNodeDetails::CreatePropertyWidget(FProperty * TargetProperty,TSharedRef<IPropertyHandle> TargetPropertyHandle,UClass * NodeClass)
```

AST · строки 267–284

```
269 Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>( TargetProperty ))
271   Если (ObjectProperty->PropertyClass->IsChildOf(UAnimationAsset::StaticClass()))
273     Объявляет — bool bAllowClear = !(ObjectProperty->PropertyFlags & CPF_NoClear);
275     Возвращает SNew(SObjectPropertyEntryBox) .PropertyHandle(TargetPropertyHandle) .AllowedClass(ObjectProperty->PropertyClass) .AllowClear(bAllowClear) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(this, &FAnimGraphNodeDetails::OnShouldFilterAnimAsset, NodeClass))
283 Возвращает SNullWidget::NullWidget
```

<a id="sym-1067588"></a>

## FAnimGraphNodeDetails::OnShouldFilterAnimAsset

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 286 · function

```
bool FAnimGraphNodeDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData,UClass * NodeToFilterFor) const
```

AST · строки 286–313

```
288 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag("Skeleton");
289 Если (Result.IsSet())
291   Объявляет — bool bIsAssetCompatible;
292   Если (bIsAnimBPTemplate)
295     Записывает в bIsAssetCompatible значение true
297   Иначе
299     Записывает в bIsAssetCompatible значение TargetSkeleton && TargetSkeleton->IsCompatibleForEditor(AssetData)
302   Если (bIsAssetCompatible)
304     Объявляет — const UClass* AssetClass = AssetData.GetClass();
306     Если (!NodeToFilterFor->IsChildOf(UAnimGraphNode_AssetPlayerBase::StaticClass()) || (AssetClass && SupportNodeClassForAsset(AssetClass, NodeToFilterFor)))
308       Возвращает false
312 Возвращает true
```

<a id="sym-1067589"></a>

## FAnimGraphNodeDetails::GetVisibilityOfProperty

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 315 · function

```
EVisibility FAnimGraphNodeDetails::GetVisibilityOfProperty(TSharedRef<IPropertyHandle> Handle) const
```

AST · строки 315–326

```
317 Объявляет — bool bShowAsPin;
318 Если (FPropertyAccess::Success == Handle->GetValue(/*out*/ bShowAsPin))
320   Возвращает bShowAsPin ? EVisibility::Hidden : EVisibility::Visible
322 Иначе
324   Возвращает EVisibility::Visible
```

<a id="sym-1067590"></a>

## FAnimGraphNodeDetails::OnBlendProfileChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 328 · function

```
void FAnimGraphNodeDetails::OnBlendProfileChanged(UBlendProfile * NewProfile,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 328–334

```
330 Если (PropertyHandle.IsValid())
332   Вызывает PropertyHandle->SetValue(NewProfile)
```

<a id="sym-1067591"></a>

## FAnimGraphNodeDetails::OnPinVisibilityChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 336 · function

```
void FAnimGraphNodeDetails::OnPinVisibilityChanged(bool bInIsVisible,int32 InOptionalPinIndex)
```

Передаёт управление DetailLayoutBuilder->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1067592"></a>

## FInputScaleBiasCustomization::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 341 · function

```
TSharedRef<IPropertyTypeCustomization> FInputScaleBiasCustomization::MakeInstance()
```

AST · строки 341–344

```
343 Возвращает MakeShareable(new FInputScaleBiasCustomization())
```

<a id="sym-1067593"></a>

## GetMinValue

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 346 · function

```
float GetMinValue(float Scale,float Bias)
```

AST · строки 346–349

```
348 Возвращает Scale != 0.0f ? (FMath::Abs(Bias) < SMALL_NUMBER ? 0.0f : -Bias) / Scale : 0.0f
```

<a id="sym-1067594"></a>

## GetMaxValue

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 351 · function

```
float GetMaxValue(float Scale,float Bias)
```

AST · строки 351–354

```
353 Возвращает Scale != 0.0f ? (1.0f - Bias) / Scale : 0.0f
```

<a id="sym-1067595"></a>

## UpdateInputScaleBiasWithMinValue

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 356 · function

```
void UpdateInputScaleBiasWithMinValue(float MinValue,TSharedRef<class IPropertyHandle> InputBiasScaleStructPropertyHandle)
```

AST · строки 356–381

```
358 Вызывает InputBiasScaleStructPropertyHandle->NotifyPreChange()
360 Объявляет — TSharedRef<class IPropertyHandle> BiasProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Bias").ToSharedRef();
361 Объявляет — TSharedRef<class IPropertyHandle> ScaleProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Scale").ToSharedRef();
362 Объявляет — TArray<void*> BiasDataArray;
363 Объявляет — TArray<void*> ScaleDataArray;
364 Вызывает BiasProperty->AccessRawData(BiasDataArray)
365 Вызывает ScaleProperty->AccessRawData(ScaleDataArray)
366 Вызывает check(BiasDataArray.Num() == ScaleDataArray.Num())
367 Цикл — for(int32 DataIndex = 0; DataIndex < BiasDataArray.Num(); ++DataIndex)
369   Объявляет — float* BiasPtr = (float*)BiasDataArray[DataIndex];
370   Объявляет — float* ScalePtr = (float*)ScaleDataArray[DataIndex];
371   Вызывает check(BiasPtr)
372   Вызывает check(ScalePtr)
374   Объявляет — const float MaxValue = GetMaxValue(*ScalePtr, *BiasPtr);
375   Объявляет — const float Difference = MaxValue - MinValue;
376   Записывает в *ScalePtr значение Difference != 0.0f? 1.0f / Difference : 0.0f
377   Записывает в *BiasPtr значение -MinValue * *ScalePtr
380 Вызывает InputBiasScaleStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1067596"></a>

## UpdateInputScaleBiasWithMaxValue

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 383 · function

```
void UpdateInputScaleBiasWithMaxValue(float MaxValue,TSharedRef<class IPropertyHandle> InputBiasScaleStructPropertyHandle)
```

AST · строки 383–408

```
385 Вызывает InputBiasScaleStructPropertyHandle->NotifyPreChange()
387 Объявляет — TSharedRef<class IPropertyHandle> BiasProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Bias").ToSharedRef();
388 Объявляет — TSharedRef<class IPropertyHandle> ScaleProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Scale").ToSharedRef();
389 Объявляет — TArray<void*> BiasDataArray;
390 Объявляет — TArray<void*> ScaleDataArray;
391 Вызывает BiasProperty->AccessRawData(BiasDataArray)
392 Вызывает ScaleProperty->AccessRawData(ScaleDataArray)
393 Вызывает check(BiasDataArray.Num() == ScaleDataArray.Num())
394 Цикл — for(int32 DataIndex = 0; DataIndex < BiasDataArray.Num(); ++DataIndex)
396   Объявляет — float* BiasPtr = (float*)BiasDataArray[DataIndex];
397   Объявляет — float* ScalePtr = (float*)ScaleDataArray[DataIndex];
398   Вызывает check(BiasPtr)
399   Вызывает check(ScalePtr)
401   Объявляет — const float MinValue = GetMinValue(*ScalePtr, *BiasPtr);
402   Объявляет — const float Difference = MaxValue - MinValue;
403   Записывает в *ScalePtr значение Difference != 0.0f ? 1.0f / Difference : 0.0f
404   Записывает в *BiasPtr значение -MinValue * *ScalePtr
407 Вызывает InputBiasScaleStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1067597"></a>

## GetMinValueInputScaleBias

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 410 · function

```
TOptional<float> GetMinValueInputScaleBias(TSharedRef<class IPropertyHandle> InputBiasScaleStructPropertyHandle)
```

AST · строки 410–422

```
412 Объявляет — TSharedRef<class IPropertyHandle> BiasProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Bias").ToSharedRef();
413 Объявляет — TSharedRef<class IPropertyHandle> ScaleProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Scale").ToSharedRef();
414 Объявляет — float Scale = 1.0f;
415 Объявляет — float Bias = 0.0f;
416 Если (ScaleProperty->GetValue(Scale) == FPropertyAccess::Success && BiasProperty->GetValue(Bias) == FPropertyAccess::Success)
418   Возвращает GetMinValue(Scale, Bias)
421 Возвращает TOptional<float>()
```

<a id="sym-1067598"></a>

## GetMaxValueInputScaleBias

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 424 · function

```
TOptional<float> GetMaxValueInputScaleBias(TSharedRef<class IPropertyHandle> InputBiasScaleStructPropertyHandle)
```

AST · строки 424–436

```
426 Объявляет — TSharedRef<class IPropertyHandle> BiasProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Bias").ToSharedRef();
427 Объявляет — TSharedRef<class IPropertyHandle> ScaleProperty = InputBiasScaleStructPropertyHandle->GetChildHandle("Scale").ToSharedRef();
428 Объявляет — float Scale = 1.0f;
429 Объявляет — float Bias = 0.0f;
430 Если (ScaleProperty->GetValue(Scale) == FPropertyAccess::Success && BiasProperty->GetValue(Bias) == FPropertyAccess::Success)
432   Возвращает GetMaxValue(Scale, Bias)
435 Возвращает TOptional<float>()
```

<a id="sym-1067599"></a>

## FInputScaleBiasCustomization::CustomizeHeader

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 439 · function

```
void FInputScaleBiasCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 439–442

```
440 Пустое тело функции.
```

<a id="sym-1067600"></a>

## FInputScaleBiasCustomization::CustomizeChildren

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 445 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FInputScaleBiasCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 445–498

```
447 Объявляет — TWeakPtr<IPropertyHandle> WeakStructPropertyHandle = StructPropertyHandle;
449 Операция — StructBuilder .AddProperty(StructPropertyHandle) .CustomWidget() .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ SNew(SNumericEntryBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("MinInputScaleBias", "Minimum input value")) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(2.0f) .Value_Lambda([WeakStructPropertyHandle]() { return GetMinValueInputScaleBias(WeakStructPropertyHandle.Pin().ToSharedRef()); }) .OnValueChanged_Lambda([WeakStructPropertyHandle](float InValue) { UpdateInputScaleBiasWithMinValue(InValue, WeakStructPropertyHandle.Pin().ToSharedRef()); }) ] +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 2.0f)) [ SNew(SNumericEntryBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("MaxInputScaleBias", "Maximum input value")) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(2.0f) .Value_Lambda([WeakStructPropertyHandle]() { return GetMaxValueInputScaleBias(WeakStructPropertyHandle.Pin().ToSharedRef()); }) .OnValueChanged_Lambda([WeakStructPropertyHandle](float InValue) { UpdateInputScaleBiasWithMaxValue(InValue, WeakStructPropertyHandle.Pin().ToSharedRef()); }) ] ]
```

<a id="sym-1067601"></a>

## FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600302

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 471 · function

```
FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600302()
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [WeakStructPropertyHandle]
472 Возвращает GetMinValueInputScaleBias(WeakStructPropertyHandle.Pin().ToSharedRef())
```

<a id="sym-1067602"></a>

## FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600402

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 475 · function

```
FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600402(float InValue)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [WeakStructPropertyHandle]
476 Вызывает UpdateInputScaleBiasWithMinValue(InValue, WeakStructPropertyHandle.Pin().ToSharedRef())
```

<a id="sym-1067603"></a>

## FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600502

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 489 · function

```
FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600502()
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [WeakStructPropertyHandle]
490 Возвращает GetMaxValueInputScaleBias(WeakStructPropertyHandle.Pin().ToSharedRef())
```

<a id="sym-1067604"></a>

## FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600602

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 493 · function

```
FInputScaleBiasCustomization::CustomizeChildren::__anon5df2c4600602(float InValue)
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [WeakStructPropertyHandle]
494 Вызывает UpdateInputScaleBiasWithMaxValue(InValue, WeakStructPropertyHandle.Pin().ToSharedRef())
```

<a id="sym-1067605"></a>

## FBoneReferenceCustomization::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 505 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<IPropertyTypeCustomization> FBoneReferenceCustomization::MakeInstance()
```

AST · строки 505–508

```
507 Возвращает MakeShareable(new FBoneReferenceCustomization())
```

<a id="sym-1067606"></a>

## FBoneReferenceCustomization::CustomizeHeader

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 510 · function

```
void FBoneReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 510–561

```
512 Записывает в StructProperty значение StructPropertyHandle
514 Записывает в BoneNameProperty значение FindStructMemberProperty(StructProperty, GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName))
515 Вызывает check(BoneNameProperty->IsValidHandle())
518 Объявляет — IPropertyUtilities* PropertyUtility = StructCustomizationUtils.GetPropertyUtilities().Get();
519 Записывает в SelectedObjects значение PropertyUtility->GetSelectedObjects()
521 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { // If we have a skeleton, show the picker widget, otherwise default to the text box. return GetSkeleton() != nullptr ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SNew(SBoneSelectionWidget) .bShowNone(true) .ToolTipText(StructPropertyHandle->GetToolTipText()) .OnBoneSelectionChanged(this, &FBoneReferenceCustomization::OnBoneSelectionChanged) .OnGetSelectedBone(this, &FBoneReferenceCustomization::GetSelectedBone) .OnGetReferenceSkeleton(this, &FBoneReferenceCustomization::GetReferenceSkeleton) ] + SWidgetSwitcher::Slot() [ SNew(SEditableTextBox) .Font(StructCustomizationUtils.GetRegularFont()) .ToolTipText(StructPropertyHandle->GetToolTipText()) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InTextCommit) { BoneNameProperty->SetValue(FName(InText.ToString())); }) .Text_Lambda([this]() { FName Name; BoneNameProperty->GetValue(Name); return FText::FromName(Name); }) ] ]
```

<a id="sym-1067607"></a>

## FBoneReferenceCustomization::CustomizeHeader::__anon5df2c4600702

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 531 · function

```
FBoneReferenceCustomization::CustomizeHeader::__anon5df2c4600702()
```

Лямбда AST · строки 531–534

```
530 Захват лямбды — [this]
533 Возвращает GetSkeleton() != nullptr ? 0 : 1
```

<a id="sym-1067608"></a>

## FBoneReferenceCustomization::CustomizeHeader::__anon5df2c4600802

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 550 · function

```
FBoneReferenceCustomization::CustomizeHeader::__anon5df2c4600802(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [this]
551 Вызывает BoneNameProperty->SetValue(FName(InText.ToString()))
```

<a id="sym-1067609"></a>

## FBoneReferenceCustomization::CustomizeHeader::__anon5df2c4600902

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 554 · function

```
FBoneReferenceCustomization::CustomizeHeader::__anon5df2c4600902()
```

Лямбда AST · строки 554–558

```
553 Захват лямбды — [this]
555 Объявляет — FName Name;
556 Вызывает BoneNameProperty->GetValue(Name)
557 Возвращает FText::FromName(Name)
```

<a id="sym-1067610"></a>

## FBoneReferenceCustomization::GetSkeleton

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 564 · function

```
USkeleton * FBoneReferenceCustomization::GetSkeleton() const
```

AST · строки 564–678

```
566 Объявляет — TArray<UObject*> Objects;
567 Вызывает StructProperty->GetOuterObjects(Objects)
570 Если (Objects.IsEmpty())
572   Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
574     Вызывает Objects.Add(SelectedObject.Get())
578 Объявляет — TArray<UPackage*> CandidatePackages;
579 Вызывает StructProperty->GetOuterPackages(CandidatePackages)
582 Перебор — for (const UPackage* Package : CandidatePackages)
584   Если (!Package)
586     Переходит к следующей итерации — continue;
588   Вызывает ForEachObjectWithPackage(Package, [&Objects](UObject* Object) { if (Object->Implements<UBoneReferenceSkeletonProvider>()) { Objects.Add(Object); return false; // stop scanning this package because the object with the skeleton provider has been found } return true; }, EGetObjectsFlags::None, RF_ClassDefaultObject | RF_Transient)
600 Объявляет — auto FindSkeletonForObject = [this](UObject* InObject) -> USkeleton* { for( ; InObject; InObject = InObject->GetOuter()) { if (const UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(InObject)) { return AnimGraphNode->GetAnimBlueprint()->TargetSkeleton; } if (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InObject)) { return SkeletalMesh->GetSkeleton(); } if (const ULODInfoUILayout* LODInfoUILayout = Cast<ULODInfoUILayout>(InObject)) { USkeletalMesh* SkeletalMesh = LODInfoUILayout->GetPersonaToolkit()->GetPreviewMesh(); if (ensure(SkeletalMesh)) { return SkeletalMesh->GetSkeleton(); } return nullptr; } if (const UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(InObject)) { if(AnimationAsset->IsAsset()) { return AnimationAsset->GetSkeleton(); } } if (UAnimInstance* AnimInstance = Cast<UAnimInstance>(InObject)) { if (AnimInstance->CurrentSkeleton) { return AnimInstance->CurrentSkeleton; } if (UAnimBlueprintGeneratedClass* AnimBPClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass())) { return AnimBPClass->TargetSkeleton; } } // editor animation curve bone links are responsible for linking joints to curve // this is editor object that only exists for editor if (const UEditorAnimCurveBoneLinks* AnimCurveObj = Cast<UEditorAnimCurveBoneLinks>(InObject)) { if(USkeleton* Skeleton = Cast<USkeleton>(AnimCurveObj->AnimCurveMetaData->GetOuter())) { return Skeleton; } if(USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(AnimCurveObj->AnimCurveMetaData->GetOuter())) { return SkeletalMesh->GetSkeleton(); } } if (IBoneReferenceSkeletonProvider* SkeletonProvider = Cast<IBoneReferenceSkeletonProvider>(InObject)) { bool bInvalidSkeletonIsError = false; return SkeletonProvider->GetSkeleton(bInvalidSkeletonIsError, StructProperty.Get()); } } return nullptr; };
669 Перебор — for (UObject* Object : Objects)
671   Если (USkeleton* Skeleton = FindSkeletonForObject(Object))
673     Возвращает Skeleton
677 Возвращает nullptr
```

<a id="sym-1067611"></a>

## FBoneReferenceCustomization::GetSkeleton::__anon5df2c4600a02

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 589 · function

```
FBoneReferenceCustomization::GetSkeleton::__anon5df2c4600a02(UObject* Object)
```

Лямбда AST · строки 589–596

```
588 Захват лямбды — [&Objects]
590 Если (Object->Implements<UBoneReferenceSkeletonProvider>())
592   Вызывает Objects.Add(Object)
593   Возвращает false
595 Возвращает true
```

<a id="sym-1067612"></a>

## FBoneReferenceCustomization::GetSkeleton::__anon5df2c4600b02

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 601 · function

```
USkeleton * FBoneReferenceCustomization::GetSkeleton::__anon5df2c4600b02(UObject* InObject)
```

Лямбда AST · строки 601–667

```
600 Захват лямбды — [this]
602 Цикл — for( ; InObject; InObject = InObject->GetOuter())
604   Если (const UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(InObject))
606     Возвращает AnimGraphNode->GetAnimBlueprint()->TargetSkeleton
609   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InObject))
611     Возвращает SkeletalMesh->GetSkeleton()
614   Если (const ULODInfoUILayout* LODInfoUILayout = Cast<ULODInfoUILayout>(InObject))
616     Объявляет — USkeletalMesh* SkeletalMesh = LODInfoUILayout->GetPersonaToolkit()->GetPreviewMesh();
617     Если (ensure(SkeletalMesh))
619       Возвращает SkeletalMesh->GetSkeleton()
622     Возвращает nullptr
625   Если (const UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(InObject))
627     Если (AnimationAsset->IsAsset())
629       Возвращает AnimationAsset->GetSkeleton()
633   Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(InObject))
635     Если (AnimInstance->CurrentSkeleton)
637       Возвращает AnimInstance->CurrentSkeleton
639     Если (UAnimBlueprintGeneratedClass* AnimBPClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
641       Возвращает AnimBPClass->TargetSkeleton
647   Если (const UEditorAnimCurveBoneLinks* AnimCurveObj = Cast<UEditorAnimCurveBoneLinks>(InObject))
649     Если (USkeleton* Skeleton = Cast<USkeleton>(AnimCurveObj->AnimCurveMetaData->GetOuter()))
651       Возвращает Skeleton
653     Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(AnimCurveObj->AnimCurveMetaData->GetOuter()))
655       Возвращает SkeletalMesh->GetSkeleton()
659   Если (IBoneReferenceSkeletonProvider* SkeletonProvider = Cast<IBoneReferenceSkeletonProvider>(InObject))
661     Объявляет — bool bInvalidSkeletonIsError = false;
662     Возвращает SkeletonProvider->GetSkeleton(bInvalidSkeletonIsError, StructProperty.Get())
666 Возвращает nullptr
```

<a id="sym-1067613"></a>

## FBoneReferenceCustomization::FindStructMemberProperty

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 680 · function

```
TSharedPtr<IPropertyHandle> FBoneReferenceCustomization::FindStructMemberProperty(TSharedPtr<IPropertyHandle> PropertyHandle,const FName & PropertyName)
```

AST · строки 680–694

```
682 Объявляет — uint32 NumChildren = 0;
683 Вызывает PropertyHandle->GetNumChildren(NumChildren)
684 Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
686   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIdx);
687   Если (ChildHandle->GetProperty()->GetFName() == PropertyName)
689     Возвращает ChildHandle
693 Возвращает TSharedPtr<IPropertyHandle>()
```

<a id="sym-1067614"></a>

## FBoneReferenceCustomization::OnBoneSelectionChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 696 · function

```
void FBoneReferenceCustomization::OnBoneSelectionChanged(FName Name)
```

Передаёт управление BoneNameProperty->SetValue с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает BoneNameProperty->SetValue(Name)
```

<a id="sym-1067615"></a>

## FBoneReferenceCustomization::GetSelectedBone

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 701 · function

```
FName FBoneReferenceCustomization::GetSelectedBone(bool & bMultipleValues) const
```

AST · строки 701–709

```
703 Объявляет — FString OutText;
705 Объявляет — const FPropertyAccess::Result Result = BoneNameProperty->GetValueAsFormattedString(OutText);
706 Записывает в bMultipleValues значение (Result == FPropertyAccess::MultipleValues)
708 Возвращает FName(*OutText)
```

<a id="sym-1067616"></a>

## FBoneReferenceCustomization::GetReferenceSkeleton

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 711 · function

```
const struct FReferenceSkeleton & FBoneReferenceCustomization::GetReferenceSkeleton() const
```

Границы Ctags · строки 711–717

```
713 Объявляет — static FReferenceSkeleton EmptySkeleton;
715 Объявляет — const USkeleton* Skeleton = GetSkeleton();
716 Возвращает Skeleton ? Skeleton->GetReferenceSkeleton() : EmptySkeleton
```

<a id="sym-1067617"></a>

## FBoneSocketTargetCustomization::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 722 · function

```
TSharedRef<IPropertyTypeCustomization> FBoneSocketTargetCustomization::MakeInstance()
```

AST · строки 722–725

```
724 Возвращает MakeShareable(new FBoneSocketTargetCustomization())
```

<a id="sym-1067618"></a>

## FBoneSocketTargetCustomization::CustomizeHeader

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 727 · function

```
void FBoneSocketTargetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 727–766

```
730 Записывает в StructProperty значение StructPropertyHandle
732 Вызывает ResolveChildProperties()
734 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { // If we have a skeleton, show the picker widget, otherwise default to a text label indicating that // none is available. return GetSkeleton() != nullptr ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SNew(SBoneSelectionWidget) .ToolTipText(StructPropertyHandle->GetToolTipText()) .bShowSocket(true) .bShowNone(true) .OnBoneSelectionChanged(this, &FBoneSocketTargetCustomization::OnBoneSelectionChanged) .OnGetSelectedBone(this, &FBoneSocketTargetCustomization::GetSelectedBone) .OnGetReferenceSkeleton(this, &FBoneReferenceCustomization::GetReferenceSkeleton) .OnGetSocketList(this, &FBoneSocketTargetCustomization::GetSocketList) ] + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Font(StructCustomizationUtils.GetRegularFont()) .Text(LOCTEXT("BoneSelectionNoSkeleton", "No Skeleton Available")) ] ]
```

<a id="sym-1067619"></a>

## FBoneSocketTargetCustomization::CustomizeHeader::__anon5df2c4600c02

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 743 · function

```
FBoneSocketTargetCustomization::CustomizeHeader::__anon5df2c4600c02()
```

Лямбда AST · строки 743–747

```
742 Захват лямбды — [this]
746 Возвращает GetSkeleton() != nullptr ? 0 : 1
```

<a id="sym-1067620"></a>

## FBoneSocketTargetCustomization::ResolveChildProperties

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 768 · function

```
void FBoneSocketTargetCustomization::ResolveChildProperties()
```

AST · строки 768–781

```
770 Объявляет — const TSharedPtr<IPropertyHandle> BoneReferenceProperty = FindStructMemberProperty(StructProperty, GET_MEMBER_NAME_CHECKED(FBoneSocketTarget, BoneReference));
771 Вызывает check(BoneReferenceProperty->IsValidHandle())
772 Записывает в BoneNameProperty значение FindStructMemberProperty(BoneReferenceProperty.ToSharedRef(), GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName))
774 Объявляет — const TSharedPtr<IPropertyHandle> SocketReferenceProperty = FindStructMemberProperty(StructProperty, GET_MEMBER_NAME_CHECKED(FBoneSocketTarget, SocketReference));
775 Вызывает check(SocketReferenceProperty->IsValidHandle())
776 Записывает в SocketNameProperty значение FindStructMemberProperty(SocketReferenceProperty.ToSharedRef(), GET_MEMBER_NAME_CHECKED(FSocketReference, SocketName))
778 Записывает в UseSocketProperty значение FindStructMemberProperty(StructProperty, GET_MEMBER_NAME_CHECKED(FBoneSocketTarget, bUseSocket))
780 Вызывает check(BoneNameProperty->IsValidHandle() && SocketNameProperty->IsValidHandle() && UseSocketProperty->IsValidHandle())
```

<a id="sym-1067621"></a>

## FBoneSocketTargetCustomization::GetNameProperty

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 784 · function

```
TSharedPtr<IPropertyHandle> FBoneSocketTargetCustomization::GetNameProperty() const
```

AST · строки 784–798

```
786 Объявляет — bool bUseSocket = false;
787 Если (UseSocketProperty->GetValue(bUseSocket) == FPropertyAccess::Success)
789   Если (bUseSocket)
791     Возвращает SocketNameProperty
794   Возвращает BoneNameProperty
797 Возвращает TSharedPtr<IPropertyHandle>()
```

<a id="sym-1067622"></a>

## FBoneSocketTargetCustomization::OnBoneSelectionChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 799 · function

```
void FBoneSocketTargetCustomization::OnBoneSelectionChanged(FName Name)
```

AST · строки 799–828

```
802 Объявляет — bool bUseSocket = false;
803 Если (GetReferenceSkeleton().FindBoneIndex(Name) == INDEX_NONE)
806   Объявляет — const TArray<class USkeletalMeshSocket*>& Sockets = GetSocketList();
807   Цикл — for (int32 Idx = 0; Idx < Sockets.Num(); ++Idx)
809     Если (Sockets[Idx]->SocketName == Name)
811       Записывает в bUseSocket значение true
812       Выходит из ближайшего цикла или switch — break;
817   Вызывает ensure(bUseSocket)
821 Вызывает UseSocketProperty->SetValue(bUseSocket)
823 Объявляет — const TSharedPtr<IPropertyHandle> NameProperty = GetNameProperty();
824 Если (ensureAlways(NameProperty.IsValid()))
826   Вызывает NameProperty->SetValue(Name)
```

<a id="sym-1067623"></a>

## FBoneSocketTargetCustomization::GetSelectedBone

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 830 · function

```
FName FBoneSocketTargetCustomization::GetSelectedBone(bool & bMultipleValues) const
```

AST · строки 830–848

```
832 Объявляет — FString OutText;
834 Объявляет — const TSharedPtr<IPropertyHandle> NameProperty = GetNameProperty();
835 Если (NameProperty.IsValid())
837   Объявляет — const FPropertyAccess::Result Result = NameProperty->GetValueAsFormattedString(OutText);
838   Записывает в bMultipleValues значение (Result == FPropertyAccess::MultipleValues)
840 Иначе
843   Записывает в bMultipleValues значение true
844   Возвращает NAME_None
847 Возвращает FName(*OutText)
```

<a id="sym-1067624"></a>

## FBoneSocketTargetCustomization::GetSocketList

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 850 · function

```
const TArray<USkeletalMeshSocket * > & FBoneSocketTargetCustomization::GetSocketList() const
```

Границы Ctags · строки 850–859

```
852 Объявляет — static TArray<USkeletalMeshSocket*> EmptySocketList;
854 Если (const USkeleton* Skeleton = GetSkeleton())
856   Возвращает Skeleton->Sockets
858 Возвращает EmptySocketList
```

<a id="sym-1067625"></a>

## FAnimGraphParentPlayerDetails::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 863 · function

```
TSharedRef<IDetailCustomization> FAnimGraphParentPlayerDetails::MakeInstance(TSharedRef<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 863–866

```
865 Возвращает MakeShareable(new FAnimGraphParentPlayerDetails(InBlueprintEditor))
```

<a id="sym-1067626"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 869 · function

```
void FAnimGraphParentPlayerDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 869–1017

```
871 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
872 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
873 Вызывает check(SelectedObjects.Num() == 1)
875 Записывает в EditorObject значение Cast<UEditorParentPlayerListObj>(SelectedObjects[0].Get())
876 Вызывает check(EditorObject)
878 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("AnimGraphOverrides");
879 Вызывает DetailBuilder.HideProperty("Overrides")
881 Операция — struct FObjectToEntryBuilder { private: TMap<UObject*, TSharedPtr<FPlayerTreeViewEntry>> ObjectToEntryMap; TArray<TSharedPtr<FPlayerTreeViewEntry>>& ListEntries; private: TSharedPtr<FPlayerTreeViewEntry> AddObject(UObject* Object) { TSharedPtr<FPlayerTreeViewEntry> Result = ObjectToEntryMap.FindRef(Object); if (!Result.IsValid() && (Object != nullptr)) { bool bTopLevel = false; TSharedPtr<FPlayerTreeViewEntry> ThisNode; if (UBlueprint* Blueprint = Cast<UBlueprint>(Object)) { ThisNode = MakeShareable(new FPlayerTreeViewEntry(Blueprint->GetName(), EPlayerTreeViewEntryType::Blueprint)); bTopLevel = true; } else if (UAnimGraphNode_StateMachine* StateMachineNode = Cast<UAnimGraphNode_StateMachine>(Object)) { // Don't create a node for these, the graph speaks for it } else if (UAnimGraphNode_AssetPlayerBase * AssetPlayerBase = Cast<UAnimGraphNode_AssetPlayerBase>(Object)) { FString Title = AssetPlayerBase->GetNodeTitle(ENodeTitleType::FullTitle).ToString(); ThisNode = MakeShareable(new FPlayerTreeViewEntry(Title, EPlayerTreeViewEntryType::Node)); } else if (UAnimGraphNode_Base* Node = Cast<UAnimGraphNode_Base>(Object)) { ThisNode = MakeShareable(new FPlayerTreeViewEntry(Node->GetName(), EPlayerTreeViewEntryType::Node)); } else if (UEdGraph* Graph = Cast<UEdGraph>(Object)) { ThisNode = MakeShareable(new FPlayerTreeViewEntry(Graph->GetName(), EPlayerTreeViewEntryType::Graph)); } if (ThisNode.IsValid()) { ObjectToEntryMap.Add(Object, ThisNode); } if (bTopLevel) { ListEntries.Add(ThisNode); Result = ThisNode; } else { TSharedPtr<FPlayerTreeViewEntry> Outer = AddObject(Object->GetOuter()); Result = Outer; if (ThisNode.IsValid()) { Result = ThisNode; check(Outer.IsValid()) Outer->Children.Add(Result); } } } return Result; } void SortInternal(TArray<TSharedPtr<FPlayerTreeViewEntry>>& ListToSort) { ListToSort.Sort([](TSharedPtr<FPlayerTreeViewEntry> A, TSharedPtr<FPlayerTreeViewEntry> B) { return A->EntryName < B->EntryName; }); for (TSharedPtr<FPlayerTreeViewEntry>& Entry : ListToSort) { SortInternal(Entry->Children); } } public: FObjectToEntryBuilder(TArray<TSharedPtr<FPlayerTreeViewEntry>>& InListEntries) : ListEntries(InListEntries) { } void AddNode(UAnimGraphNode_Base* Node, FAnimParentNodeAssetOverride& Override) { TSharedPtr<FPlayerTreeViewEntry> Result = AddObject(Node); if (Result.IsValid()) { Result->Override = &Override; } } void Sort() { SortInternal(ListEntries); } }
977 Объявляет — FObjectToEntryBuilder EntryBuilder(ListEntries);
980 Перебор — for (FAnimParentNodeAssetOverride& Override : EditorObject->Overrides)
982   Объявляет — UAnimGraphNode_Base* Node = EditorObject->GetVisualNodeFromGuid(Override.ParentNodeGuid);
983   Вызывает EntryBuilder.AddNode(Node, Override)
987 Вызывает EntryBuilder.Sort()
989 Объявляет — FDetailWidgetRow& Row = Category.AddCustomRow(FText::GetEmpty());
990 Объявляет — TSharedRef<STreeView<TSharedPtr<FPlayerTreeViewEntry>>> TreeView = SNew(STreeView<TSharedPtr<FPlayerTreeViewEntry>>) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &FAnimGraphParentPlayerDetails::OnGenerateRow) .OnGetChildren(this, &FAnimGraphParentPlayerDetails::OnGetChildren) .TreeItemsSource(&ListEntries) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(FName("Name")) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("ParentPlayer_NameCol", "Name")) +SHeaderRow::Column(FName("Asset")) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("ParentPlayer_AssetCol", "Asset")) );
1008 Перебор — for (TSharedPtr<FPlayerTreeViewEntry> Entry : ListEntries)
1010   Вызывает TreeView->SetItemExpansion(Entry, true)
1013 Операция — Row [ TreeView->AsShared() ]
```

<a id="sym-1067627"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::AddObject

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 888 · function

```
TSharedPtr<FPlayerTreeViewEntry> FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::AddObject(UObject * Object)
```

AST с фрагментами · строки 888–944

```
890 Объявляет — TSharedPtr<FPlayerTreeViewEntry> Result = ObjectToEntryMap.FindRef(Object);
891 Если (!Result.IsValid() && (Object != nullptr))
893   Объявляет — bool bTopLevel = false;
894   Объявляет — TSharedPtr<FPlayerTreeViewEntry> ThisNode;
896   Если (UBlueprint* Blueprint = Cast<UBlueprint>(Object))
898     Записывает в ThisNode значение MakeShareable(new FPlayerTreeViewEntry(Blueprint->GetName(), EPlayerTreeViewEntryType::Blueprint))
899     Записывает в bTopLevel значение true
901   Иначе
901     Если (UAnimGraphNode_StateMachine* StateMachineNode = Cast<UAnimGraphNode_StateMachine>(Object))
905     Иначе
905       Если (UAnimGraphNode_AssetPlayerBase * AssetPlayerBase = Cast<UAnimGraphNode_AssetPlayerBase>(Object))
907         Объявляет — FString Title = AssetPlayerBase->GetNodeTitle(ENodeTitleType::FullTitle).ToString();
908         Записывает в ThisNode значение MakeShareable(new FPlayerTreeViewEntry(Title, EPlayerTreeViewEntryType::Node))
910       Иначе
910         Если (UAnimGraphNode_Base* Node = Cast<UAnimGraphNode_Base>(Object))
912           Записывает в ThisNode значение MakeShareable(new FPlayerTreeViewEntry(Node->GetName(), EPlayerTreeViewEntryType::Node))
914         Иначе
914           Если (UEdGraph* Graph = Cast<UEdGraph>(Object))
916             Записывает в ThisNode значение MakeShareable(new FPlayerTreeViewEntry(Graph->GetName(), EPlayerTreeViewEntryType::Graph))
919   Если (ThisNode.IsValid())
921     Вызывает ObjectToEntryMap.Add(Object, ThisNode)
924   Если (bTopLevel)
926     Вызывает ListEntries.Add(ThisNode)
927     Записывает в Result значение ThisNode
929   Иначе
931     Объявляет — TSharedPtr<FPlayerTreeViewEntry> Outer = AddObject(Object->GetOuter());
932     Записывает в Result значение Outer
934     Если (ThisNode.IsValid())
936       Записывает в Result значение ThisNode
937       Вызывает check(Outer.IsValid()) Outer->Children.Add(Result)
943 Возвращает Result
```

<a id="sym-1067628"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::SortInternal

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 946 · function

```
void FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::SortInternal(TArray<TSharedPtr<FPlayerTreeViewEntry>> & ListToSort)
```

AST · строки 946–954

```
948 Вызывает ListToSort.Sort([](TSharedPtr<FPlayerTreeViewEntry> A, TSharedPtr<FPlayerTreeViewEntry> B) { return A->EntryName < B->EntryName; })
950 Перебор — for (TSharedPtr<FPlayerTreeViewEntry>& Entry : ListToSort)
952   Вызывает SortInternal(Entry->Children)
```

<a id="sym-1067629"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::SortInternal::__anon5df2c4600d02

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 948 · function

```
FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::SortInternal::__anon5df2c4600d02(TSharedPtr<FPlayerTreeViewEntry> A, TSharedPtr<FPlayerTreeViewEntry> B)
```

Лямбда AST · строки 948–948

```
948 Захват лямбды — []
948 Возвращает A->EntryName < B->EntryName
```

<a id="sym-1067630"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::FObjectToEntryBuilder

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 957 · function

```
FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::FObjectToEntryBuilder(TArray<TSharedPtr<FPlayerTreeViewEntry>> & InListEntries)
```

AST · строки 957–960

```
958 Инициализирует — : ListEntries(InListEntries)
959 Пустое тело функции.
```

<a id="sym-1067631"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::AddNode

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 962 · function

```
void FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::AddNode(UAnimGraphNode_Base * Node,FAnimParentNodeAssetOverride & Override)
```

AST · строки 962–969

```
964 Объявляет — TSharedPtr<FPlayerTreeViewEntry> Result = AddObject(Node);
965 Если (Result.IsValid())
967   Записывает в Result->Override значение &Override
```

<a id="sym-1067632"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::Sort

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 971 · function

```
void FAnimGraphParentPlayerDetails::CustomizeDetails::FObjectToEntryBuilder::Sort()
```

Передаёт управление SortInternal с аргументами ListEntries. Сам вызов записан как отдельная инструкция.

AST · строки 971–974

```
973 Вызывает SortInternal(ListEntries)
```

<a id="sym-1067633"></a>

## FAnimGraphParentPlayerDetails::OnGenerateRow

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1019 · function

```
TSharedRef<ITableRow> FAnimGraphParentPlayerDetails::OnGenerateRow(TSharedPtr<FPlayerTreeViewEntry> EntryPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1019–1022

```
1021 Возвращает SNew(SParentPlayerTreeRow, OwnerTable).Item(EntryPtr).OverrideObject(EditorObject).BlueprintEditor(BlueprintEditorPtr)
```

<a id="sym-1067634"></a>

## FAnimGraphParentPlayerDetails::OnGetChildren

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1024 · function

```
void FAnimGraphParentPlayerDetails::OnGetChildren(TSharedPtr<FPlayerTreeViewEntry> InParent,TArray<TSharedPtr<FPlayerTreeViewEntry>> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами InParent->Children. Сам вызов записан как отдельная инструкция.

AST · строки 1024–1027

```
1026 Вызывает OutChildren.Append(InParent->Children)
```

<a id="sym-1067635"></a>

## SParentPlayerTreeRow::Construct

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1029 · function

```
void SParentPlayerTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1029–1045

```
1031 Записывает в Item значение InArgs._Item
1032 Записывает в EditorObject значение InArgs._OverrideObject
1033 Записывает в BlueprintEditor значение InArgs._BlueprintEditor
1035 Если (Item->Override)
1037   Записывает в GraphNode значение EditorObject->GetVisualNodeFromGuid(Item->Override->ParentNodeGuid)
1039 Иначе
1041   Записывает в GraphNode значение NULL
1044 Вызывает SMultiColumnTableRow<TSharedPtr<FAnimGraphParentPlayerDetails>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1067636"></a>

## SParentPlayerTreeRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1047 · function

```
TSharedRef<SWidget> SParentPlayerTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1047–1116

```
1049 Объявляет — TSharedPtr<SHorizontalBox> HorizBox;
1050 Вызывает SAssignNew(HorizBox, SHorizontalBox)
1052 Если (ColumnName == "Name")
1054   Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ]
1061   Вызывает Item->GenerateNameWidget(HorizBox)
1063 Иначе
1063   Если (Item->Override)
1065     Операция — HorizBox->AddSlot() .Padding(2) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("FocusNodeButtonTip", "Open the graph that contains this node in read-only mode and focus on the node"), NULL, "Shared/Editors/Persona", "FocusNodeButton")) .OnClicked(FOnClicked::CreateSP(this, &SParentPlayerTreeRow::OnFocusNodeButtonClicked)) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericViewButton")) ] ]
1082     Если (GraphNode)
1084       Объявляет — TArray<const UClass*> AllowedClasses;
1085       Вызывает AllowedClasses.Add(UAnimationAsset::StaticClass())
1086       Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &SParentPlayerTreeRow::GetCurrentAssetPath) .OnShouldFilterAsset(this, &SParentPlayerTreeRow::OnShouldFilterAsset) .OnObjectChanged(this, &SParentPlayerTreeRow::OnAssetSelected) .AllowedClass(GraphNode->GetAnimationAssetClass()) ]
1097       Операция — HorizBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Visibility(this, &SParentPlayerTreeRow::GetResetToDefaultVisibility) .OnClicked(this, &SParentPlayerTreeRow::OnResetButtonClicked) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("ResetToParentButtonTip", "Undo the override, returning to the default asset for this node"), NULL, "Shared/Editors/Persona", "ResetToParentButton")) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ]
1115 Возвращает HorizBox.ToSharedRef()
```

<a id="sym-1067637"></a>

## SParentPlayerTreeRow::OnShouldFilterAsset

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1118 · function

```
bool SParentPlayerTreeRow::OnShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 1118–1122

```
1120 Объявляет — const USkeleton* CurrentSkeleton = CastChecked<UAnimBlueprint>(BlueprintEditor.Pin()->GetBlueprintObj())->TargetSkeleton;
1121 Возвращает CurrentSkeleton != nullptr && !CurrentSkeleton->IsCompatibleForEditor(AssetData)
```

<a id="sym-1067638"></a>

## SParentPlayerTreeRow::OnAssetSelected

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1124 · function

```
void SParentPlayerTreeRow::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 1124–1128

```
1126 Записывает в Item->Override->NewAsset значение Cast<UAnimationAsset>(AssetData.GetAsset())
1127 Вызывает EditorObject->ApplyOverrideToBlueprint(*Item->Override)
```

<a id="sym-1067639"></a>

## SParentPlayerTreeRow::OnFocusNodeButtonClicked

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1130 · function

```
FReply SParentPlayerTreeRow::OnFocusNodeButtonClicked()
```

AST · строки 1130–1148

```
1132 Объявляет — TSharedPtr<FBlueprintEditor> SharedBlueprintEditor = BlueprintEditor.Pin();
1133 Если (SharedBlueprintEditor.IsValid())
1135   Если (GraphNode)
1137     Объявляет — UEdGraph* EdGraph = GraphNode->GetGraph();
1138     Объявляет — TSharedPtr<SGraphEditor> GraphEditor = SharedBlueprintEditor->OpenGraphAndBringToFront(EdGraph);
1139     Если (GraphEditor.IsValid())
1141       Вызывает GraphEditor->JumpToNode(GraphNode, false)
1144   Возвращает FReply::Handled()
1147 Возвращает FReply::Unhandled()
```

<a id="sym-1067640"></a>

## SParentPlayerTreeRow::GetCurrentAssetToUse

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1150 · function

```
const UAnimationAsset * SParentPlayerTreeRow::GetCurrentAssetToUse() const
```

AST · строки 1150–1163

```
1152 Если (Item->Override->NewAsset)
1154   Возвращает Item->Override->NewAsset
1157 Если (GraphNode)
1159   Возвращает GraphNode->GetAnimationAsset()
1162 Возвращает nullptr
```

<a id="sym-1067641"></a>

## SParentPlayerTreeRow::GetResetToDefaultVisibility

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1165 · function

```
EVisibility SParentPlayerTreeRow::GetResetToDefaultVisibility() const
```

AST · строки 1165–1175

```
1167 Объявляет — FAnimParentNodeAssetOverride* HierarchyOverride = EditorObject->GetBlueprint()->GetAssetOverrideForNode(Item->Override->ParentNodeGuid, true);
1169 Если (HierarchyOverride)
1171   Возвращает Item->Override->NewAsset != HierarchyOverride->NewAsset ? EVisibility::Visible : EVisibility::Hidden
1174 Возвращает Item->Override->NewAsset != GraphNode->GetAnimationAsset() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1067642"></a>

## SParentPlayerTreeRow::OnResetButtonClicked

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1177 · function

```
FReply SParentPlayerTreeRow::OnResetButtonClicked()
```

AST · строки 1177–1186

```
1179 Объявляет — FAnimParentNodeAssetOverride* HierarchyOverride = EditorObject->GetBlueprint()->GetAssetOverrideForNode(Item->Override->ParentNodeGuid, true);
1181 Записывает в Item->Override->NewAsset значение HierarchyOverride ? ToRawPtr(HierarchyOverride->NewAsset) : GraphNode->GetAnimationAsset()
1184 Вызывает EditorObject->ApplyOverrideToBlueprint(*Item->Override)
1185 Возвращает FReply::Handled()
```

<a id="sym-1067643"></a>

## SParentPlayerTreeRow::GetCurrentAssetPath

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1188 · function

```
FString SParentPlayerTreeRow::GetCurrentAssetPath() const
```

AST · строки 1188–1192

```
1190 Объявляет — const UAnimationAsset* Asset = GetCurrentAssetToUse();
1191 Возвращает Asset ? Asset->GetPathName() : FString("")
```

<a id="sym-1067644"></a>

## FPlayerTreeViewEntry::operator ==

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1194 · function

```
FORCENOINLINE bool FPlayerTreeViewEntry::operator ==(const FPlayerTreeViewEntry & Other)
```

Результат определяет оператор == для левого операнда EntryName и правого операнда Other.EntryName.

AST · строки 1194–1197

```
1196 Возвращает EntryName == Other.EntryName
```

<a id="sym-1067645"></a>

## FPlayerTreeViewEntry::GenerateNameWidget

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1199 · function

```
void FPlayerTreeViewEntry::GenerateNameWidget(TSharedPtr<SHorizontalBox> Box)
```

AST · строки 1199–1235

```
1202 Объявляет — const FSlateBrush* EntryImageBrush = NULL;
1203 Выбор ветви — switch(EntryType)
1205   Ветка EPlayerTreeViewEntryType::Blueprint
1206     Записывает в EntryImageBrush значение FAppStyle::GetBrush("ClassIcon.Blueprint")
1207     Выходит из ближайшего цикла или switch — break;
1208   Ветка EPlayerTreeViewEntryType::Graph
1209     Записывает в EntryImageBrush значение FAppStyle::GetBrush("GraphEditor.EventGraph_16x")
1210     Выходит из ближайшего цикла или switch — break;
1211   Ветка EPlayerTreeViewEntryType::Node
1212     Записывает в EntryImageBrush значение FAppStyle::GetBrush("GraphEditor.Default_16x")
1213     Выходит из ближайшего цикла или switch — break;
1214   Ветка default
1215     Выходит из ближайшего цикла или switch — break;
1218 Операция — Box->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(EntryImageBrush) ]
1226 Операция — Box->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .Text(FText::FromString(EntryName)) ]
```

<a id="sym-1067646"></a>

## FAnimGraphNodeBindingExtension::GetOptionalPinData

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1237 · function

```
void FAnimGraphNodeBindingExtension::GetOptionalPinData(const IPropertyHandle & PropertyHandle,int32 & OutOptionalPinIndex,UAnimGraphNode_Base * & OutAnimGraphNode) const
```

AST · строки 1237–1267

```
1239 Записывает в OutOptionalPinIndex значение INDEX_NONE
1241 Объявляет — TArray<UObject*> Objects;
1242 Вызывает PropertyHandle.GetOuterObjects(Objects)
1244 Объявляет — FProperty* Property = PropertyHandle.GetProperty();
1245 Если (Property && Objects.Num())
1247   Записывает в OutAnimGraphNode значение Cast<UAnimGraphNode_Base>(Objects[0])
1248   Если (OutAnimGraphNode != nullptr)
1250     Записывает в OutOptionalPinIndex значение OutAnimGraphNode->ShowPinForProperties.IndexOfByPredicate([Property](const FOptionalPinFromProperty& InOptionalPin) { UStruct* OwnerStruct = Property->GetOwnerStruct(); if(OwnerStruct) { // Checking the owner struct here avoids placing binding widgets on inner structs that have properties // that share the same name as the anim node we are customizing if(OwnerStruct->IsChildOf(FAnimNode_Base::StaticStruct())) { return Property->GetFName() == InOptionalPin.PropertyName; } } return false; })
```

<a id="sym-1067647"></a>

## FAnimGraphNodeBindingExtension::GetOptionalPinData::__anon5df2c4600e02

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1251 · function

```
FAnimGraphNodeBindingExtension::GetOptionalPinData::__anon5df2c4600e02(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 1251–1264

```
1250 Захват лямбды — [Property]
1252 Объявляет — UStruct* OwnerStruct = Property->GetOwnerStruct();
1253 Если (OwnerStruct)
1257   Если (OwnerStruct->IsChildOf(FAnimNode_Base::StaticStruct()))
1259     Возвращает Property->GetFName() == InOptionalPin.PropertyName
1263 Возвращает false
```

<a id="sym-1067648"></a>

## FAnimGraphNodeBindingExtension::IsPropertyExtendable

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1269 · function

```
bool FAnimGraphNodeBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 1269–1294

```
1271 Объявляет — int32 OptionalPinIndex;
1272 Объявляет — UAnimGraphNode_Base* AnimGraphNode;
1273 Вызывает GetOptionalPinData(PropertyHandle, OptionalPinIndex, AnimGraphNode)
1275 Если (OptionalPinIndex != INDEX_NONE)
1277   Объявляет — const FOptionalPinFromProperty& OptionalPin = AnimGraphNode->ShowPinForProperties[OptionalPinIndex];
1280   Если (!OptionalPin.bCanToggleVisibility && OptionalPin.bShowPin)
1282     Возвращает false
1285   Если (!PropertyHandle.GetProperty())
1287     Возвращает false
1290   Возвращает OptionalPin.bCanToggleVisibility
1293 Возвращает false
```

<a id="sym-1067649"></a>

## FAnimGraphNodeBindingExtension::ExtendWidgetRow

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1296 · function

```
void FAnimGraphNodeBindingExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1296–1338

```
1298 Объявляет — int32 OptionalPinIndex;
1299 Объявляет — UAnimGraphNode_Base* AnimGraphNode;
1300 Вызывает GetOptionalPinData(*InPropertyHandle.Get(), OptionalPinIndex, AnimGraphNode)
1301 Вызывает check(OptionalPinIndex != INDEX_NONE)
1303 Объявляет — TArray<UObject*> OuterObjects;
1304 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
1306 Объявляет — TArray<UAnimGraphNode_Base*> AnimGraphNodes;
1307 Вызывает Algo::Transform(OuterObjects, AnimGraphNodes, [](UObject* InObject){ return Cast<UAnimGraphNode_Base>(InObject); })
1309 Объявляет — FProperty* AnimNodeProperty = InPropertyHandle->GetProperty();
1310 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = InPropertyHandle->GetParentHandle();
1311 Объявляет — FProperty* ParentProperty = ParentHandle.IsValid() ? ParentHandle->GetProperty() : nullptr;
1313 Объявляет — FName PropertyName;
1314 Если (FArrayProperty* ParentArrayProperty = CastField<FArrayProperty>(ParentProperty))
1316   Объявляет — int32 ArrayIndex = InPropertyHandle->GetIndexInArray();
1317   Вызывает check(ArrayIndex != INDEX_NONE)
1318   Записывает в PropertyName значение FName(ParentArrayProperty->GetFName(), InPropertyHandle->GetIndexInArray() + 1)
1319   Записывает в AnimNodeProperty значение ParentArrayProperty
1321 Иначе
1323   Записывает в PropertyName значение AnimNodeProperty->GetFName()
1326 Объявляет — const FName OptionalPinArrayEntryName(*FString::Printf(TEXT("ShowPinForProperties[%d].bShowPin"), OptionalPinIndex));
1327 Объявляет — TSharedRef<IPropertyHandle> ShowPinPropertyHandle = InDetailBuilder.GetProperty(OptionalPinArrayEntryName, UAnimGraphNode_Base::StaticClass());
1328 Вызывает ShowPinPropertyHandle->MarkHiddenByCustomization()
1330 Объявляет — TSharedPtr<SWidget> BindingWidget = UAnimationGraphSchema::MakeBindingWidgetForPin(AnimGraphNodes, PropertyName, false, true);
1331 Если (BindingWidget.IsValid())
1333   Операция — InWidgetRow.ExtensionContent() [ BindingWidget.ToSharedRef() ]
```

<a id="sym-1067650"></a>

## FAnimGraphNodeBindingExtension::ExtendWidgetRow::__anon5df2c4600f02

Source/Editor/Persona/Private/AnimGraphNodeDetails.cpp, строка 1307 · function

```
FAnimGraphNodeBindingExtension::ExtendWidgetRow::__anon5df2c4600f02(UObject* InObject)
```

Лямбда AST · строки 1307–1307

```
1307 Захват лямбды — []
1307 Возвращает Cast<UAnimGraphNode_Base>(InObject)
```

<a id="sym-1067651"></a>

## FAnimGraphNodeBindingExtension::IsPropertyExtendable

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 32 · prototype

```
bool FAnimGraphNodeBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067648)

Комментарий исходника

```
IDetailPropertyExtensionHandler interface
```

<a id="sym-1067652"></a>

## FAnimGraphNodeBindingExtension::ExtendWidgetRow

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 33 · prototype

```
void FAnimGraphNodeBindingExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067649)

<a id="sym-1067653"></a>

## FAnimGraphNodeBindingExtension::GetOptionalPinData

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 37 · prototype

```
void FAnimGraphNodeBindingExtension::GetOptionalPinData(const IPropertyHandle & PropertyHandle,int32 & OutOptionalPinIndex,UAnimGraphNode_Base * & OutAnimGraphNode) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067646)

Комментарий исходника

```
Helper function
```

<a id="sym-1067654"></a>

## FAnimGraphNodeDetails::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 46 · prototype

```
TSharedRef<IDetailCustomization> FAnimGraphNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067583)

<a id="sym-1067655"></a>

## FAnimGraphNodeDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 49 · prototype

```
void FAnimGraphNodeDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067584)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1067656"></a>

## FAnimGraphNodeDetails::CreatePropertyWidget

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 54 · prototype

```
TSharedRef<SWidget> FAnimGraphNodeDetails::CreatePropertyWidget(FProperty * TargetProperty,TSharedRef<IPropertyHandle> TargetPropertyHandle,UClass * NodeClass)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067587)

Комментарий исходника

```
Creates a widget for the supplied property
```

<a id="sym-1067657"></a>

## FAnimGraphNodeDetails::CreateAsPinWidget

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 57 · prototype

```
TSharedRef<SWidget> FAnimGraphNodeDetails::CreateAsPinWidget(TSharedRef<IPropertyHandle> InPropertyHandle)
```

Комментарий исходника

```
Creates the 'as pin' toggle widget for a property
```

<a id="sym-1067658"></a>

## FAnimGraphNodeDetails::GetVisibilityOfProperty

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 59 · prototype

```
EVisibility FAnimGraphNodeDetails::GetVisibilityOfProperty(TSharedRef<IPropertyHandle> Handle) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067589)

<a id="sym-1067659"></a>

## FAnimGraphNodeDetails::OnShouldFilterAnimAsset

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 62 · prototype

```
bool FAnimGraphNodeDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData,UClass * NodeToFilterFor) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067588)

Комментарий исходника

```
Delegate to handle filtering of asset pickers
```

<a id="sym-1067660"></a>

## FAnimGraphNodeDetails::OnBlendProfileChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 65 · prototype

```
void FAnimGraphNodeDetails::OnBlendProfileChanged(UBlendProfile * NewProfile,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067590)

Комментарий исходника

```
Called when a blend profile is selected
```

<a id="sym-1067661"></a>

## FAnimGraphNodeDetails::OnPinVisibilityChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 68 · prototype

```
void FAnimGraphNodeDetails::OnPinVisibilityChanged(bool bInIsVisible,int32 InOptionalPinIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067591)

Комментарий исходника

```
Called when pin visibility changes
```

<a id="sym-1067662"></a>

## FInputScaleBiasCustomization::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 89 · prototype

```
TSharedRef<IPropertyTypeCustomization> FInputScaleBiasCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067592)

<a id="sym-1067663"></a>

## FInputScaleBiasCustomization::CustomizeHeader

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 92 · prototype

```
void FInputScaleBiasCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067599)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1067664"></a>

## FInputScaleBiasCustomization::CustomizeChildren

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 93 · prototype

```
void FInputScaleBiasCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Реализация для этой записи пока не установлена.

<a id="sym-1067665"></a>

## FInputScaleBiasCustomization::GetMinValue

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 96 · prototype

```
FText FInputScaleBiasCustomization::GetMinValue(TSharedRef<class IPropertyHandle> StructPropertyHandle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1067666"></a>

## FInputScaleBiasCustomization::GetMaxValue

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 97 · prototype

```
FText FInputScaleBiasCustomization::GetMaxValue(TSharedRef<class IPropertyHandle> StructPropertyHandle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1067667"></a>

## FInputScaleBiasCustomization::OnMinValueCommitted

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 98 · prototype

```
void FInputScaleBiasCustomization::OnMinValueCommitted(const FText & NewText,ETextCommit::Type CommitInfo,TSharedRef<class IPropertyHandle> StructPropertyHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1067668"></a>

## FInputScaleBiasCustomization::OnMaxValueCommitted

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 99 · prototype

```
void FInputScaleBiasCustomization::OnMaxValueCommitted(const FText & NewText,ETextCommit::Type CommitInfo,TSharedRef<class IPropertyHandle> StructPropertyHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1067669"></a>

## FBoneReferenceCustomization::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 108 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBoneReferenceCustomization::MakeInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1067670"></a>

## FBoneReferenceCustomization::CustomizeHeader

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 111 · prototype

```
void FBoneReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067606)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1067671"></a>

## FBoneReferenceCustomization::CustomizeChildren

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 112 · function

```
void FBoneReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1067672"></a>

## FBoneReferenceCustomization::GetReferenceSkeleton

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 113 · prototype

```
const struct FReferenceSkeleton & FBoneReferenceCustomization::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067616)

<a id="sym-1067673"></a>

## FBoneReferenceCustomization::GetSkeleton

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 116 · prototype

```
USkeleton * FBoneReferenceCustomization::GetSkeleton() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067610)

<a id="sym-1067674"></a>

## FBoneReferenceCustomization::FindStructMemberProperty

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 118 · prototype

```
TSharedPtr<IPropertyHandle> FBoneReferenceCustomization::FindStructMemberProperty(TSharedPtr<IPropertyHandle> PropertyHandle,const FName & PropertyName)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067613)

<a id="sym-1067675"></a>

## FBoneReferenceCustomization::OnBoneSelectionChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 130 · prototype

```
void FBoneReferenceCustomization::OnBoneSelectionChanged(FName Name)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067614)

Комментарий исходника

```
Bone tree widget delegates
```

<a id="sym-1067676"></a>

## FBoneReferenceCustomization::GetSelectedBone

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 131 · prototype

```
FName FBoneReferenceCustomization::GetSelectedBone(bool & bMultipleValues) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067615)

<a id="sym-1067677"></a>

## FBoneSocketTargetCustomization::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 140 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBoneSocketTargetCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067617)

<a id="sym-1067678"></a>

## FBoneSocketTargetCustomization::CustomizeHeader

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 142 · prototype

```
void FBoneSocketTargetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067618)

<a id="sym-1067679"></a>

## FBoneSocketTargetCustomization::ResolveChildProperties

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 145 · prototype

```
void FBoneSocketTargetCustomization::ResolveChildProperties()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067620)

<a id="sym-1067680"></a>

## FBoneSocketTargetCustomization::OnBoneSelectionChanged

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 152 · prototype

```
void FBoneSocketTargetCustomization::OnBoneSelectionChanged(FName Name)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067622)

Комментарий исходника

```
Bone tree widget delegates
```

<a id="sym-1067681"></a>

## FBoneSocketTargetCustomization::GetSelectedBone

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 153 · prototype

```
FName FBoneSocketTargetCustomization::GetSelectedBone(bool & bMultipleValues) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067623)

<a id="sym-1067682"></a>

## FBoneSocketTargetCustomization::GetSocketList

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 154 · prototype

```
const TArray<class USkeletalMeshSocket * > & FBoneSocketTargetCustomization::GetSocketList() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067624)

<a id="sym-1067683"></a>

## FBoneSocketTargetCustomization::GetNameProperty

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 156 · prototype

```
TSharedPtr<IPropertyHandle> FBoneSocketTargetCustomization::GetNameProperty() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067621)

<a id="sym-1067684"></a>

## FPlayerTreeViewEntry::FPlayerTreeViewEntry

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 176 · function

```
FPlayerTreeViewEntry::FPlayerTreeViewEntry(FString Name,EPlayerTreeViewEntryType::Type InEntryType,FAnimParentNodeAssetOverride * InOverride=NULL)
```

AST · строки 176–180

```
177 Инициализирует — : EntryName(Name) , EntryType(InEntryType) , Override(InOverride)
180 Пустое тело функции.
```

<a id="sym-1067685"></a>

## FPlayerTreeViewEntry::operator ==

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 182 · prototype

```
FORCENOINLINE bool FPlayerTreeViewEntry::operator ==(const FPlayerTreeViewEntry & Other)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067644)

<a id="sym-1067686"></a>

## FPlayerTreeViewEntry::GenerateNameWidget

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 184 · prototype

```
void FPlayerTreeViewEntry::GenerateNameWidget(TSharedPtr<SHorizontalBox> Box)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067645)

<a id="sym-1067687"></a>

## FAnimGraphParentPlayerDetails::MakeInstance

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 202 · prototype

```
TSharedRef<IDetailCustomization> FAnimGraphParentPlayerDetails::MakeInstance(TSharedRef<class FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067625)

<a id="sym-1067688"></a>

## FAnimGraphParentPlayerDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 204 · prototype

```
void FAnimGraphParentPlayerDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067626)

<a id="sym-1067689"></a>

## FAnimGraphParentPlayerDetails::FAnimGraphParentPlayerDetails

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 208 · function

```
FAnimGraphParentPlayerDetails::FAnimGraphParentPlayerDetails(const TSharedRef<class FBlueprintEditor> & InBlueprintEditor)
```

AST · строки 208–209

```
208 Инициализирует — : BlueprintEditorPtr(InBlueprintEditor)
209 Пустое тело функции.
```

<a id="sym-1067690"></a>

## FAnimGraphParentPlayerDetails::OnGenerateRow

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 211 · prototype

```
TSharedRef<ITableRow> FAnimGraphParentPlayerDetails::OnGenerateRow(TSharedPtr<FPlayerTreeViewEntry> EventPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067633)

<a id="sym-1067691"></a>

## FAnimGraphParentPlayerDetails::OnGetChildren

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 212 · prototype

```
void FAnimGraphParentPlayerDetails::OnGetChildren(TSharedPtr<FPlayerTreeViewEntry> InParent,TArray<TSharedPtr<FPlayerTreeViewEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067634)

<a id="sym-1067692"></a>

## SParentPlayerTreeRow::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 227 · function

```
SParentPlayerTreeRow::SLATE_BEGIN_ARGS(SParentPlayerTreeRow)
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1067693"></a>

## SParentPlayerTreeRow::SLATE_ARGUMENT

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 228 · prototype

```
SParentPlayerTreeRow::SLATE_ARGUMENT(TSharedPtr<FPlayerTreeViewEntry>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1067694"></a>

## SParentPlayerTreeRow::SLATE_ARGUMENT

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 229 · prototype

```
SParentPlayerTreeRow::SLATE_ARGUMENT(UEditorParentPlayerListObj *,OverrideObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1067695"></a>

## SParentPlayerTreeRow::SLATE_ARGUMENT

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 230 · prototype

```
SParentPlayerTreeRow::SLATE_ARGUMENT(TWeakPtr<class FBlueprintEditor>,BlueprintEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1067696"></a>

## SParentPlayerTreeRow::SLATE_END_ARGS

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 231 · prototype

```
SParentPlayerTreeRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1067697"></a>

## SParentPlayerTreeRow::Construct

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 233 · prototype

```
void SParentPlayerTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067635)

<a id="sym-1067698"></a>

## SParentPlayerTreeRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 235 · prototype

```
TSharedRef<SWidget> SParentPlayerTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067636)

<a id="sym-1067699"></a>

## SParentPlayerTreeRow::OnShouldFilterAsset

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 240 · prototype

```
bool SParentPlayerTreeRow::OnShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067637)

Комментарий исходника

```
Should an asset be filtered, ensures we only approve assets with matching skeletons
```

<a id="sym-1067700"></a>

## SParentPlayerTreeRow::OnAssetSelected

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 243 · prototype

```
void SParentPlayerTreeRow::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067638)

Комментарий исходника

```
Sets the override asset when selected from the asset picker
```

<a id="sym-1067701"></a>

## SParentPlayerTreeRow::OnCloseMenu

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 245 · function

```
void SParentPlayerTreeRow::OnCloseMenu()
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1067702"></a>

## SParentPlayerTreeRow::OnFocusNodeButtonClicked

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 249 · prototype

```
FReply SParentPlayerTreeRow::OnFocusNodeButtonClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067639)

Комментарий исходника

```
Called when the user clicks the focus button, opens a graph panel if necessary in
read only mode and focusses on the node.
```

<a id="sym-1067703"></a>

## SParentPlayerTreeRow::GetCurrentAssetToUse

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 252 · prototype

```
const UAnimationAsset * SParentPlayerTreeRow::GetCurrentAssetToUse() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067640)

Комментарий исходника

```
Gets the current asset, either an override if one is selected or the original from the node.
```

<a id="sym-1067704"></a>

## SParentPlayerTreeRow::GetResetToDefaultVisibility

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 255 · prototype

```
EVisibility SParentPlayerTreeRow::GetResetToDefaultVisibility() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067641)

Комментарий исходника

```
Whether or not we should show the reset to default button next to the asset picker
```

<a id="sym-1067705"></a>

## SParentPlayerTreeRow::OnResetButtonClicked

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 258 · prototype

```
FReply SParentPlayerTreeRow::OnResetButtonClicked()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067642)

Комментарий исходника

```
Resets the selected asset override back to the original node's asset
```

<a id="sym-1067706"></a>

## SParentPlayerTreeRow::GetCurrentAssetPath

Source/Editor/Persona/Private/AnimGraphNodeDetails.h, строка 261 · prototype

```
FString SParentPlayerTreeRow::GetCurrentAssetPath() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067643)

Комментарий исходника

```
Gets the full path to the current asset
```

<a id="sym-1067707"></a>

## FAnimInstanceDetails::MakeInstance

Source/Editor/Persona/Private/AnimInstanceDetails.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FAnimInstanceDetails::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FAnimInstanceDetails())
```

<a id="sym-1067708"></a>

## FAnimInstanceDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimInstanceDetails.cpp, строка 23 · function

```
void FAnimInstanceDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–94

```
25 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
26 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
28 Объявляет — TArray<UClass*> ObjectClasses;
29 Объявляет — USkeleton* TargetSkeleton = NULL;
32 Перебор — for (TWeakObjectPtr<UObject> Object : Objects)
34   Если (UObject* ObjectPtr = Object.Get())
36     Вызывает ObjectClasses.AddUnique(Object->GetClass())
37     Если (UAnimInstance* AnimInst = Cast<UAnimInstance>(ObjectPtr))
39       Если (TargetSkeleton && TargetSkeleton != AnimInst->CurrentSkeleton)
41         Записывает в TargetSkeleton значение NULL
42         Выходит из ближайшего цикла или switch — break;
44       Иначе
46         Записывает в TargetSkeleton значение AnimInst->CurrentSkeleton
53 Объявляет — UClass* CommonBaseClass = UClass::FindCommonBase(ObjectClasses);
56 Если (TargetSkeleton)
58   Цикл — for (TFieldIterator<FProperty> It(CommonBaseClass, EFieldIteratorFlags::IncludeSuper); It; ++It)
60     Объявляет — FProperty* TargetProperty = *It;
62     Объявляет — TSharedRef<IPropertyHandle> TargetPropertyHandle = DetailBuilder.GetProperty(*TargetProperty->GetName(), CommonBaseClass);
63     Если ((*TargetPropertyHandle).GetProperty() )
65       Объявляет — IDetailCategoryBuilder& CurrentCategory = DetailBuilder.EditCategory(FObjectEditorUtils::GetCategoryFName(TargetProperty));
67       Объявляет — IDetailPropertyRow& PropertyRow = CurrentCategory.AddProperty(TargetPropertyHandle);
69       Объявляет — TSharedPtr<SWidget> NameWidget;
70       Объявляет — TSharedPtr<SWidget> ValueWidget;
71       Объявляет — FDetailWidgetRow Row;
72       Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
74       Объявляет — TSharedRef<SWidget> TempWidget = CreateFilteredObjectPropertyWidget(TargetProperty, TargetPropertyHandle, TargetSkeleton);
75       Записывает в ValueWidget значение (TempWidget == SNullWidget::NullWidget) ? ValueWidget : TempWidget
77       Объявляет — const bool bShowChildren = true;
78       Операция — PropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
```

<a id="sym-1067709"></a>

## FAnimInstanceDetails::CreateFilteredObjectPropertyWidget

Source/Editor/Persona/Private/AnimInstanceDetails.cpp, строка 96 · function

```
TSharedRef<SWidget> FAnimInstanceDetails::CreateFilteredObjectPropertyWidget(FProperty * TargetProperty,TSharedRef<IPropertyHandle> TargetPropertyHandle,const USkeleton * TargetSkeleton)
```

AST · строки 96–113

```
98 Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>( TargetProperty ))
100   Если (ObjectProperty->PropertyClass->IsChildOf(UAnimationAsset::StaticClass()))
102     Объявляет — bool bAllowClear = !(ObjectProperty->PropertyFlags & CPF_NoClear);
104     Возвращает SNew(SObjectPropertyEntryBox) .PropertyHandle(TargetPropertyHandle) .AllowedClass(ObjectProperty->PropertyClass) .AllowClear(bAllowClear) .OnShouldFilterAsset(this, &FAnimInstanceDetails::OnShouldFilterAnimAsset, TargetSkeleton)
112 Возвращает SNullWidget::NullWidget
```

<a id="sym-1067710"></a>

## FAnimInstanceDetails::OnShouldFilterAnimAsset

Source/Editor/Persona/Private/AnimInstanceDetails.cpp, строка 115 · function

```
bool FAnimInstanceDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData,const USkeleton * TargetSkeleton) const
```

AST · строки 115–118

```
117 Возвращает !(TargetSkeleton && TargetSkeleton->IsCompatibleForEditor(AssetData))
```

<a id="sym-1067711"></a>

## FAnimInstanceDetails::MakeInstance

Source/Editor/Persona/Private/AnimInstanceDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FAnimInstanceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067707)

<a id="sym-1067712"></a>

## FAnimInstanceDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimInstanceDetails.h, строка 22 · prototype

```
void FAnimInstanceDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067708)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1067713"></a>

## FAnimInstanceDetails::CreateFilteredObjectPropertyWidget

Source/Editor/Persona/Private/AnimInstanceDetails.h, строка 28 · prototype

```
TSharedRef<SWidget> FAnimInstanceDetails::CreateFilteredObjectPropertyWidget(FProperty * TargetProperty,TSharedRef<IPropertyHandle> TargetPropertyHandle,const USkeleton * TargetSkeleton)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067709)

Комментарий исходника

```
Creates a filtered object widget if the supplied property is an object property
```

<a id="sym-1067714"></a>

## FAnimInstanceDetails::OnShouldFilterAnimAsset

Source/Editor/Persona/Private/AnimInstanceDetails.h, строка 31 · prototype

```
bool FAnimInstanceDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData,const USkeleton * TargetSkeleton) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067710)

Комментарий исходника

```
Delegate to handle filtering of asset pickers
```

<a id="sym-1067715"></a>

## UE::AnimNotifyDetails::Private::SplitCategory

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 32 · function

```
TPair<FName,FName> UE::AnimNotifyDetails::Private::SplitCategory(const FName CategoryName)
```

AST · строки 32–49

```
34 Объявляет — const FString CategoryString = CategoryName.ToString();
35 Объявляет — const FStringView CategoryView = CategoryString;
37 Объявляет — int32 DelimiterLocation = 0;
38 Если (CategoryString.FindLastChar(CategoryDelimiter, DelimiterLocation))
40   Объявляет — const FStringView ParentCategoryView = CategoryView.Left(DelimiterLocation);
41   Объявляет — const FStringView LeafCategoryView = CategoryView.RightChop(DelimiterLocation + 1);
42   Объявляет — const FName ParentCategoryName = FName(ParentCategoryView.Len(), ParentCategoryView.GetData());
43   Объявляет — const FName LeafCategoryName = FName(LeafCategoryView.Len(), LeafCategoryView.GetData());
45   Возвращает MakeTuple(ParentCategoryName, LeafCategoryName)
48 Возвращает MakeTuple(NAME_None, CategoryName)
```

<a id="sym-1067716"></a>

## UE::AnimNotifyDetails::Private::StripAnimNotifyPrefix

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 57 · function

```
FName UE::AnimNotifyDetails::Private::StripAnimNotifyPrefix(const FName CategoryName)
```

AST · строки 57–85

```
59 Если (CategoryName.IsNone())
61   Возвращает CategoryName
64 Объявляет — const FString CategoryString = CategoryName.ToString();
65 Объявляет — const FStringView CategoryView = CategoryString;
67 Объявляет — int32 DelimiterLocation = 0;
68 Если (CategoryString.StartsWith(AnimNotifyCategory))
70   Объявляет — FStringView StrippedCategoryView = CategoryView.RightChop(AnimNotifyCategory.Len() + 1);
71   Если (!StrippedCategoryView.IsEmpty() && StrippedCategoryView[0] == CategoryDelimiter)
73     Записывает в StrippedCategoryView значение StrippedCategoryView.RightChop(1)
76   Если (StrippedCategoryView.IsEmpty())
78     Возвращает NAME_None
81   Возвращает FName(StrippedCategoryView.Len(), StrippedCategoryView.GetData())
84 Возвращает CategoryName
```

<a id="sym-1067717"></a>

## UE::AnimNotifyDetails::Private::FindOrAddSubgroup

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 91 · function

```
IDetailGroup & UE::AnimNotifyDetails::Private::FindOrAddSubgroup(IDetailCategoryBuilder & Category,const FName CategoryName,TMap<FName,IDetailGroup * > & SubgroupMap)
```

Границы Ctags · строки 91–120

```
94 Если (IDetailGroup** ExistingGroup = SubgroupMap.Find(CategoryName))
96   Вызывает check(*ExistingGroup)
97   Возвращает **ExistingGroup
100 Объявляет — const TPair<FName, FName> SplitCategoryName = SplitCategory(CategoryName);
101 Объявляет — const FName ParentCategoryName = SplitCategoryName.Key;
102 Объявляет — const FName LeafCategoryName = SplitCategoryName.Value;
103 Объявляет — const FText DisplayName = FObjectEditorUtils::GetCategoryText(LeafCategoryName);
105 Объявляет — IDetailGroup* Subgroup = nullptr;
107 Если (ParentCategoryName.IsNone())
109   Записывает в Subgroup значение &Category.AddGroup(LeafCategoryName, DisplayName)
111 Иначе
113   Объявляет — IDetailGroup& ParentGroup = FindOrAddSubgroup(Category, ParentCategoryName, SubgroupMap);
114   Записывает в Subgroup значение &ParentGroup.AddGroup(LeafCategoryName, DisplayName)
116 Вызывает check(Subgroup)
118 Вызывает SubgroupMap.Add(CategoryName, Subgroup)
119 Возвращает *Subgroup
```

<a id="sym-1067718"></a>

## UE::AnimNotifyDetails::Private::AddSubgroupForProperty

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 125 · function

```
void UE::AnimNotifyDetails::Private::AddSubgroupForProperty(IDetailCategoryBuilder & Category,const FProperty * Property,TMap<FName,IDetailGroup * > & SubgroupMap)
```

AST · строки 125–136

```
128 Если (Property)
130   Объявляет — const FName CategoryName = StripAnimNotifyPrefix(FObjectEditorUtils::GetCategoryFName(Property));
131   Если (!CategoryName.IsNone())
133     Вызывает FindOrAddSubgroup(Category, CategoryName, SubgroupMap)
```

<a id="sym-1067719"></a>

## UE::AnimNotifyDetails::Private::FindOrAddAdvancedCategory

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 142 · function

```
IDetailGroup & UE::AnimNotifyDetails::Private::FindOrAddAdvancedCategory(FName CategoryName,TMap<FName,IDetailGroup * > & SubgroupMap,TMap<FName,IDetailGroup * > & AdvancedSubgroupMap)
```

Границы Ctags · строки 142–167

```
145 Если (IDetailGroup** ExistingAdvancedGroup = AdvancedSubgroupMap.Find(CategoryName))
147   Вызывает check(*ExistingAdvancedGroup)
148   Возвращает **ExistingAdvancedGroup
150 Иначе
152   Объявляет — IDetailGroup** PropertyGroup = SubgroupMap.Find(CategoryName);
153   Вызывает check(PropertyGroup)
154   Вызывает check(*PropertyGroup)
156   Объявляет — static FText AdvancedCategoryText;
157   Если (AdvancedCategoryText.IsEmpty())
159     Записывает в AdvancedCategoryText значение FObjectEditorUtils::GetCategoryText(AdvancedCategoryName)
162   Объявляет — IDetailGroup& NewAdvancedGroup = (*PropertyGroup)->AddGroup(AdvancedCategoryName, AdvancedCategoryText);
164   Вызывает AdvancedSubgroupMap.Add(CategoryName, &NewAdvancedGroup)
165   Возвращает NewAdvancedGroup
```

<a id="sym-1067720"></a>

## FAnimNotifyDetails::MakeInstance

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 170 · function

```
TSharedRef<IDetailCustomization> FAnimNotifyDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAnimNotifyDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает MakeShareable( new FAnimNotifyDetails )
```

<a id="sym-1067721"></a>

## FAnimNotifyDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 175 · function

```
void FAnimNotifyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 175–436

```
177 Объявляет — const UClass* DetailObjectClass = nullptr;
178 Объявляет — const UClass* BaseClass = DetailBuilder.GetBaseClass();
179 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
180 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
182 Вызывает check(SelectedObjects.Num() > 0)
184 Объявляет — UObject* CommonOuter = nullptr;
185 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : SelectedObjects)
187   Если (const UEditorNotifyObject* EditorObject = Cast<UEditorNotifyObject>(WeakObject.Get()))
189     Вызывает UpdateSlotNames(EditorObject->AnimObject)
192     Если (CommonOuter == nullptr)
194       Записывает в CommonOuter значение EditorObject->AnimObject
196     Иначе
196       Если (EditorObject->AnimObject && CommonOuter != EditorObject->AnimObject)
198         Записывает в CommonOuter значение nullptr
204 Объявляет — TSharedRef<IPropertyHandle> EventHandle = DetailBuilder.GetProperty(TEXT("Event"));
205 Объявляет — IDetailCategoryBuilder& EventCategory = DetailBuilder.EditCategory(TEXT("Category"));
206 Вызывает EventCategory.AddProperty(EventHandle).OverrideResetToDefault(FResetToDefaultOverride::Hide())
209 Объявляет — UObject* NotifyObject = nullptr;
210 Объявляет — UObject* NotifyStateObject = nullptr;
211 Объявляет — FString NotifyClassName;
212 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandleToUse = nullptr;
213 Объявляет — TSharedRef<IPropertyHandle> NotifyPropHandle = DetailBuilder.GetProperty(TEXT("Event.Notify"));
214 Объявляет — TSharedRef<IPropertyHandle> NotifyStatePropHandle = DetailBuilder.GetProperty(TEXT("Event.NotifyStateClass"));
216 Объявляет — const FPropertyAccess::Result NotifyPropertyAccessResult = NotifyPropHandle->GetValue(NotifyObject);
217 Объявляет — const FPropertyAccess::Result NotifyStatePropertyAccessResult = NotifyStatePropHandle->GetValue(NotifyStateObject);
220 Вызывает DetailBuilder.HideProperty(TEXT("Event.NotifyName"))
222 Объявляет — IDetailCategoryBuilder& AnimNotifyCategory = DetailBuilder.EditCategory( UE::AnimNotifyDetails::Private::AnimNotifyCategoryName, FText::GetEmpty(), ECategoryPriority::TypeSpecific);
225 Объявляет — const bool bValidNotifyObjects = NotifyPropertyAccessResult != FPropertyAccess::Fail;
226 Объявляет — const bool bValidNotifyStateClasses = NotifyStatePropertyAccessResult != FPropertyAccess::Fail;
228 Объявляет — UObject* NotifyPtr = nullptr;
229 Вызывает DetailBuilder.HideProperty(TEXT("Event.Notify"))
230 Если (bValidNotifyStateClasses)
232   Вызывает DetailBuilder.HideProperty(TEXT("Event.NotifyStateClass"))
233   Вызывает DetailBuilder.HideProperty(TEXT("Event.EndLink"))
235   Объявляет — UClass* NotifyStateClass = nullptr;
236   Объявляет — UAnimNotifyState* NotifyState = nullptr;
239   Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : SelectedObjects)
241     Если (const UEditorNotifyObject* EditorObject = Cast<UEditorNotifyObject>(WeakObject.Get()))
243       Записывает в NotifyState значение EditorObject->Event.NotifyStateClass.Get()
244       Если (NotifyStateClass == nullptr)
246         Если (NotifyState)
248           Записывает в NotifyStateClass значение NotifyState->GetClass()
250         Иначе
252           Выходит из ближайшего цикла или switch — break;
255       Иначе
255         Если (NotifyState && NotifyState->GetClass() != NotifyStateClass)
257           Записывает в NotifyStateClass значение nullptr
258           Выходит из ближайшего цикла или switch — break;
263   Записывает в NotifyPtr значение NotifyState
264   Записывает в PropertyHandleToUse значение NotifyStatePropHandle
265   Записывает в DetailObjectClass значение NotifyStateClass
269 Если (bValidNotifyObjects && NotifyPtr == nullptr)
271   Объявляет — UClass* NotifyClass = nullptr;
272   Объявляет — UAnimNotify* Notify = nullptr;
275   Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : SelectedObjects)
277     Если (const UEditorNotifyObject* EditorObject = Cast<UEditorNotifyObject>(WeakObject.Get()))
279       Записывает в Notify значение EditorObject->Event.Notify.Get()
280       Если (NotifyClass == nullptr)
282         Если (Notify)
284           Записывает в NotifyClass значение Notify->GetClass()
286         Иначе
288           Выходит из ближайшего цикла или switch — break;
291       Иначе
291         Если (Notify && Notify->GetClass() != NotifyClass)
293           Записывает в NotifyClass значение nullptr
294           Выходит из ближайшего цикла или switch — break;
299   Записывает в NotifyPtr значение Notify
300   Записывает в PropertyHandleToUse значение NotifyPropHandle
301   Записывает в DetailObjectClass значение NotifyClass
307 Объявляет — UAnimMontage* CurrentMontage = Cast<UAnimMontage>(CommonOuter);
310 Если (CurrentMontage && CurrentMontage->SlotAnimTracks.Num() > 0)
312   Вызывает CustomizeLinkProperties(DetailBuilder, EventHandle, CurrentMontage)
314 Иначе
317   Вызывает HideLinkProperties(DetailBuilder, EventHandle)
320 Объявляет — TMap<FName, IDetailGroup*> SubgroupMap;
321 Объявляет — TMap<FName, IDetailGroup*> AdvancedSubgroupMap;
322 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles;
323 Объявляет — TArray<TSharedPtr<IPropertyHandle>> AdvancedPropertyHandles;
327 Если (PropertyHandleToUse->IsValidHandle())
329   Объявляет — uint32 NumChildren = 0;
330   Вызывает PropertyHandleToUse->GetNumChildren(NumChildren)
331   Если (NumChildren > 0)
333     Объявляет — TSharedPtr<IPropertyHandle> BaseHandle = PropertyHandleToUse->GetChildHandle(0);
334     Вызывает DetailBuilder.HideProperty(PropertyHandleToUse)
336     Вызывает BaseHandle->GetNumChildren(NumChildren)
337     Вызывает DetailBuilder.HideProperty(BaseHandle)
339     Цикл — for(uint32 ChildIdx = 0 ; ChildIdx < NumChildren ; ++ChildIdx)
341       Объявляет — TSharedPtr<IPropertyHandle> NotifyProperty = BaseHandle->GetChildHandle(ChildIdx);
342       Объявляет — FProperty* Prop = NotifyProperty->GetProperty();
344       Если (Prop && !Prop->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
346         Если (!CustomizeProperty(AnimNotifyCategory, NotifyPtr, NotifyProperty))
349           Вызывает UE::AnimNotifyDetails::Private::AddSubgroupForProperty(AnimNotifyCategory, Prop, SubgroupMap)
351           Если (Prop->HasAnyPropertyFlags(CPF_AdvancedDisplay))
353             Вызывает AdvancedPropertyHandles.Add(NotifyProperty)
355           Иначе
357             Вызывает PropertyHandles.Add(NotifyProperty)
365 Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : PropertyHandles)
367   Вызывает check(PropertyHandle)
368   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
369   Вызывает check(Property)
371   Объявляет — const FName PropertyGroupName = UE::AnimNotifyDetails::Private::StripAnimNotifyPrefix(FObjectEditorUtils::GetCategoryFName(Property));
374   Если (!PropertyGroupName.IsNone())
376     Объявляет — IDetailGroup** PropertyGroup = SubgroupMap.Find(PropertyGroupName);
377     Вызывает check(PropertyGroup)
378     Вызывает check(*PropertyGroup)
380     Вызывает (*PropertyGroup)->AddPropertyRow(PropertyHandle.ToSharedRef())
382   Иначе
384     Вызывает AnimNotifyCategory.AddProperty(PropertyHandle)
390 Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : AdvancedPropertyHandles)
392   Вызывает check(PropertyHandle)
393   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
394   Вызывает check(Property)
396   Объявляет — const FName PropertyGroupName = UE::AnimNotifyDetails::Private::StripAnimNotifyPrefix(FObjectEditorUtils::GetCategoryFName(Property));
399   Если (!PropertyGroupName.IsNone())
401     Объявляет — IDetailGroup& AdvancedCategory = UE::AnimNotifyDetails::Private::FindOrAddAdvancedCategory( PropertyGroupName, SubgroupMap, AdvancedSubgroupMap);
403     Вызывает AdvancedCategory.AddPropertyRow(PropertyHandle.ToSharedRef())
405   Иначе
409     Вызывает AnimNotifyCategory.AddProperty(PropertyHandle)
413 Операция — struct FPropVisPair { const TCHAR* NotifyName; TAttribute<EVisibility> Visibility; }
419 Записывает в TriggerFilterModeHandle значение DetailBuilder.GetProperty(TEXT("Event.NotifyFilterType"))
421 Объявляет — FPropVisPair TriggerSettingNames[] = { { TEXT("Event.NotifyTriggerChance"), Cast<UAnimNotifyState>(NotifyPtr) == nullptr ? EVisibility::Visible : EVisibility::Hidden } , { TEXT("Event.bTriggerOnDedicatedServer"), TAttribute<EVisibility>(EVisibility::Visible) } , { TEXT("Event.bTriggerOnFollower"), TAttribute<EVisibility>(EVisibility::Visible) } , { TEXT("Event.NotifyFilterType"), TAttribute<EVisibility>(EVisibility::Visible) } , { TEXT("Event.NotifyFilterLOD"), TAttribute<EVisibility>(this, &FAnimNotifyDetails::VisibilityForLODFilterMode) } };
428 Объявляет — IDetailCategoryBuilder& TriggerSettingCategory = DetailBuilder.EditCategory(TEXT("Trigger Settings"), FText::GetEmpty(), ECategoryPriority::TypeSpecific);
430 Перебор — for (FPropVisPair& NotifyPair : TriggerSettingNames)
432   Объявляет — TSharedRef<IPropertyHandle> NotifyPropertyHandle = DetailBuilder.GetProperty(NotifyPair.NotifyName);
433   Вызывает DetailBuilder.HideProperty(NotifyPropertyHandle)
434   Вызывает TriggerSettingCategory.AddProperty(NotifyPropertyHandle).Visibility(NotifyPair.Visibility)
```

<a id="sym-1067722"></a>

## FAnimNotifyDetails::VisibilityForLODFilterMode

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 438 · function

```
EVisibility FAnimNotifyDetails::VisibilityForLODFilterMode() const
```

AST · строки 438–448

```
440 Объявляет — uint8 FilterModeValue = 0;
441 Объявляет — FPropertyAccess::Result Ret = TriggerFilterModeHandle.Get()->GetValue(FilterModeValue);
442 Если (Ret == FPropertyAccess::Result::Success)
444   Возвращает (FilterModeValue == ENotifyFilterType::LOD) ? EVisibility::Visible : EVisibility::Hidden
447 Возвращает EVisibility::Hidden
```

<a id="sym-1067723"></a>

## FAnimNotifyDetails::AddBoneNameProperty

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 450 · function

```
void FAnimNotifyDetails::AddBoneNameProperty(IDetailCategoryBuilder & CategoryBuilder,UObject * Notify,TSharedPtr<IPropertyHandle> Property)
```

AST · строки 450–486

```
452 Объявляет — int32 PropIndex = NameProperties.Num();
454 Если (Notify && Property->IsValidHandle())
456   Вызывает NameProperties.Add(Property)
458   Если (const UAnimationAsset* AnimAsset = Cast<const UAnimationAsset>(Notify->GetOuter()))
460     Если (const USkeleton* Skeleton = AnimAsset->GetSkeleton())
462       Операция — CategoryBuilder.AddProperty(Property.ToSharedRef()) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) [ SNew(STextBlock) .Text(Property->GetPropertyDisplayName()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] .ValueContent() [ SNew(SAssetSearchBoxForBones, Skeleton, Property) .IncludeSocketsForSuggestions(true) .MustMatchPossibleSuggestions(false) .HintText(NSLOCTEXT("AnimNotifyDetails", "Hint Text", "Bone Name...")) .OnTextCommitted(this, &FAnimNotifyDetails::OnSearchBoxCommitted, PropIndex) ]
```

<a id="sym-1067724"></a>

## FAnimNotifyDetails::AddCurveNameProperty

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 488 · function

```
void FAnimNotifyDetails::AddCurveNameProperty(IDetailCategoryBuilder & CategoryBuilder,UObject * Notify,TSharedPtr<IPropertyHandle> Property)
```

AST · строки 488–524

```
490 Объявляет — int32 PropIndex = NameProperties.Num();
492 Если (Notify && Property->IsValidHandle())
494   Вызывает NameProperties.Add(Property)
496   Если (const UAnimationAsset* AnimAsset = Cast<const UAnimationAsset>(Notify->GetOuter()))
498     Если (const USkeleton* Skeleton = AnimAsset->GetSkeleton())
500       Операция — CategoryBuilder.AddProperty(Property.ToSharedRef()) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2, 1, 0, 1)) [ SNew(STextBlock) .Text(Property->GetPropertyDisplayName()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] .ValueContent() [ SNew(SAssetSearchBoxForCurves, Skeleton, Property) .IncludeSocketsForSuggestions(true) .MustMatchPossibleSuggestions(true) .HintText(NSLOCTEXT("AnimNotifyDetails", "Curve Name Hint Text", "Curve Name...")) .OnTextCommitted(this, &FAnimNotifyDetails::OnSearchBoxCommitted, PropIndex) ]
```

<a id="sym-1067725"></a>

## FAnimNotifyDetails::OnSearchBoxCommitted

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 526 · function

```
void FAnimNotifyDetails::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo,int32 PropertyIndex)
```

AST · строки 526–529

```
528 Вызывает NameProperties[PropertyIndex]->SetValue( InSearchText.ToString() )
```

<a id="sym-1067726"></a>

## FAnimNotifyDetails::ClearInstancedSelectionDropDown

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 531 · function

```
void FAnimNotifyDetails::ClearInstancedSelectionDropDown(IDetailCategoryBuilder & CategoryBuilder,TSharedRef<IPropertyHandle> PropHandle,bool bShowChildren)
```

AST · строки 531–546

```
533 Объявляет — IDetailPropertyRow& PropRow = CategoryBuilder.AddProperty(PropHandle);
535 Операция — PropRow .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .CustomWidget(bShowChildren) .NameContent() [ PropHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNullWidget::NullWidget ]
```

<a id="sym-1067727"></a>

## FAnimNotifyDetails::CustomizeLinkProperties

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 548 · function

```
void FAnimNotifyDetails::CustomizeLinkProperties(IDetailLayoutBuilder & Builder,TSharedRef<IPropertyHandle> NotifyProperty,UAnimSequenceBase * AnimSequenceBase)
```

AST · строки 548–604

```
550 Объявляет — uint32 NumChildProperties = 0;
551 Вызывает NotifyProperty->GetNumChildren(NumChildProperties)
553 Если (NumChildProperties > 0)
555   Объявляет — IDetailCategoryBuilder& LinkCategory = Builder.EditCategory(TEXT("AnimLink"));
556   Цикл — for(uint32 ChildIdx = 0 ; ChildIdx < NumChildProperties ; ++ChildIdx)
558     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = NotifyProperty->GetChildHandle(ChildIdx);
559     Объявляет — FString OuterFieldType = ChildHandle->GetProperty()->GetOwnerVariant().GetName();
561     Если (ChildHandle->GetProperty()->GetName() == GET_MEMBER_NAME_CHECKED(FAnimNotifyEvent, EndLink).ToString() || OuterFieldType == FString(TEXT("AnimLinkableElement")))
566       Если (ChildHandle->GetProperty()->GetName() == TEXT("SlotIndex"))
568         Объявляет — int32 SlotIdx = INDEX_NONE;
569         Вызывает ChildHandle->GetValue(SlotIdx)
571         Объявляет — TSharedPtr<FString> InitialItem = nullptr;
572         Если (SlotNameItems.IsValidIndex(SlotIdx))
574           Записывает в InitialItem значение SlotNameItems[SlotIdx]
576         Иначе
578           Записывает в InitialItem значение MakeShared<FString>(TEXT("Multiple Values"))
581         Операция — LinkCategory.AddProperty(ChildHandle) .CustomWidget() .NameContent() [ ChildHandle->CreatePropertyNameWidget(NSLOCTEXT("NotifyDetails", "SlotIndexName", "Slot")) ] .ValueContent() [ SNew(STextComboBox) .OptionsSource(&SlotNameItems) .OnSelectionChanged(this, &FAnimNotifyDetails::OnSlotSelected, ChildHandle) .OnComboBoxOpening(this, &FAnimNotifyDetails::UpdateSlotNames, AnimSequenceBase) .InitiallySelectedItem(InitialItem) .Font(Builder.GetDetailFont()) ]
597       Иначе
599         Вызывает LinkCategory.AddProperty(ChildHandle)
```

<a id="sym-1067728"></a>

## FAnimNotifyDetails::HideLinkProperties

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 606 · function

```
void FAnimNotifyDetails::HideLinkProperties(IDetailLayoutBuilder & Builder,TSharedRef<IPropertyHandle> NotifyProperty)
```

AST · строки 606–624

```
608 Объявляет — uint32 NumChildProperties = 0;
609 Вызывает NotifyProperty->GetNumChildren(NumChildProperties)
611 Если (NumChildProperties > 0)
613   Цикл — for(uint32 ChildIdx = 0 ; ChildIdx < NumChildProperties ; ++ChildIdx)
615     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = NotifyProperty->GetChildHandle(ChildIdx);
616     Объявляет — FString OuterFieldType = ChildHandle->GetProperty()->GetOwnerVariant().GetName();
617     Если (ChildHandle->GetProperty()->GetName() == GET_MEMBER_NAME_CHECKED(FAnimNotifyEvent, EndLink).ToString() || OuterFieldType == FString(TEXT("AnimLinkableElement")))
620       Вызывает Builder.HideProperty(ChildHandle)
```

<a id="sym-1067729"></a>

## FAnimNotifyDetails::CustomizeProperty

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 626 · function

```
bool FAnimNotifyDetails::CustomizeProperty(IDetailCategoryBuilder & CategoryBuilder,UObject * Notify,TSharedPtr<IPropertyHandle> Property)
```

AST · строки 626–712

```
628 Объявляет — TFunction<void(const TSharedPtr<IPropertyHandle>)> FixBoneNamePropertyRecurse;
629 Записывает в FixBoneNamePropertyRecurse значение [this, &FixBoneNamePropertyRecurse, &CategoryBuilder, &Notify](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { const bool bHasExpandMeta = InPropertyHandle->GetBoolMetaData(TEXT("AnimNotifyExpand")); bool bParentIsObjectPtr = false; TSharedPtr<IPropertyHandle> ParentProp = InPropertyHandle->GetParentHandle(); if (ParentProp.IsValid() && ParentProp->IsValidHandle()) { bParentIsObjectPtr = (CastField<FObjectPropertyBase>(ParentProp->GetProperty()) != nullptr); } // Recurse into Object Ptrs or properties with AnimNotifyExpand if (bParentIsObjectPtr || bHasExpandMeta) { IDetailLayoutBuilder& LayoutBuilder = CategoryBuilder.GetParentLayout(); LayoutBuilder.HideProperty(InPropertyHandle); uint32 NumChildren = 0; InPropertyHandle->GetNumChildren(NumChildren); for (uint32 i = 0; i < NumChildren; ++i) { TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(i); FixBoneNamePropertyRecurse(ChildHandle); } } else if (InPropertyHandle->GetBoolMetaData(TEXT("AnimNotifyBoneName"))) { // Convert this property to a bone name property AddBoneNameProperty(CategoryBuilder, Notify, InPropertyHandle); } else { CategoryBuilder.AddProperty(InPropertyHandle); } }
665 Если (Notify && Notify->GetClass() && Property->IsValidHandle())
667   Объявляет — FString ClassName = Notify->GetClass()->GetName();
668   Объявляет — FString PropertyName = Property->GetProperty()->GetName();
669   Объявляет — bool bIsBoneName = Property->GetBoolMetaData(TEXT("AnimNotifyBoneName"));
671   Если (ClassName.Find(TEXT("AnimNotify_PlayParticleEffect")) != INDEX_NONE && PropertyName == TEXT("SocketName"))
673     Вызывает AddBoneNameProperty(CategoryBuilder, Notify, Property)
674     Возвращает true
676   Иначе
676     Если (ClassName.Find(TEXT("AnimNotifyState_TimedParticleEffect")) != INDEX_NONE && PropertyName == TEXT("SocketName"))
678       Вызывает AddBoneNameProperty(CategoryBuilder, Notify, Property)
679       Возвращает true
681     Иначе
681       Если (ClassName.Find(TEXT("AnimNotify_PlaySound")) != INDEX_NONE && PropertyName == TEXT("AttachName"))
683         Вызывает AddBoneNameProperty(CategoryBuilder, Notify, Property)
684         Возвращает true
686       Иначе
686         Если (ClassName.Find(TEXT("_SoundLibrary")) != INDEX_NONE && PropertyName == TEXT("SoundContext"))
688           Вызывает CategoryBuilder.AddProperty(Property)
689           Вызывает FixBoneNamePropertyRecurse(Property)
690           Возвращает true
692         Иначе
692           Если (ClassName.Find(TEXT("AnimNotifyState_Trail")) != INDEX_NONE)
694             Если (PropertyName == TEXT("FirstSocketName") || PropertyName == TEXT("SecondSocketName"))
696               Вызывает AddBoneNameProperty(CategoryBuilder, Notify, Property)
697               Возвращает true
699             Иначе
699               Если (PropertyName == TEXT("WidthScaleCurve"))
701                 Вызывает AddCurveNameProperty(CategoryBuilder, Notify, Property)
702                 Возвращает true
705           Иначе
705             Если (bIsBoneName)
707               Вызывает AddBoneNameProperty(CategoryBuilder, Notify, Property)
708               Возвращает true
711 Возвращает false
```

<a id="sym-1067730"></a>

## FAnimNotifyDetails::CustomizeProperty::__anond01352210102

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 630 · function

```
FAnimNotifyDetails::CustomizeProperty::__anond01352210102(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 630–663

```
629 Захват лямбды — [this, &FixBoneNamePropertyRecurse, &CategoryBuilder, &Notify]
631 Объявляет — const bool bHasExpandMeta = InPropertyHandle->GetBoolMetaData(TEXT("AnimNotifyExpand"));
632 Объявляет — bool bParentIsObjectPtr = false;
634 Объявляет — TSharedPtr<IPropertyHandle> ParentProp = InPropertyHandle->GetParentHandle();
635 Если (ParentProp.IsValid() && ParentProp->IsValidHandle())
637   Записывает в bParentIsObjectPtr значение (CastField<FObjectPropertyBase>(ParentProp->GetProperty()) != nullptr)
641 Если (bParentIsObjectPtr || bHasExpandMeta)
643   Объявляет — IDetailLayoutBuilder& LayoutBuilder = CategoryBuilder.GetParentLayout();
644   Вызывает LayoutBuilder.HideProperty(InPropertyHandle)
646   Объявляет — uint32 NumChildren = 0;
647   Вызывает InPropertyHandle->GetNumChildren(NumChildren)
648   Цикл — for (uint32 i = 0; i < NumChildren; ++i)
650     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(i);
651     Вызывает FixBoneNamePropertyRecurse(ChildHandle)
654 Иначе
654   Если (InPropertyHandle->GetBoolMetaData(TEXT("AnimNotifyBoneName")))
657     Вызывает AddBoneNameProperty(CategoryBuilder, Notify, InPropertyHandle)
659   Иначе
661     Вызывает CategoryBuilder.AddProperty(InPropertyHandle)
```

<a id="sym-1067731"></a>

## FAnimNotifyDetails::UpdateSlotNames

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 714 · function

```
void FAnimNotifyDetails::UpdateSlotNames(UAnimSequenceBase * AnimObject)
```

AST · строки 714–726

```
716 Если (UAnimMontage* MontageObj = Cast<UAnimMontage>(AnimObject))
718   Перебор — for(FSlotAnimationTrack& Slot : MontageObj->SlotAnimTracks)
720     Если (!SlotNameItems.ContainsByPredicate([&Slot](TSharedPtr<FString>& Item){return Slot.SlotName.ToString() == *Item;}))
722       Вызывает SlotNameItems.Add(MakeShareable(new FString(*Slot.SlotName.ToString())))
```

<a id="sym-1067732"></a>

## FAnimNotifyDetails::UpdateSlotNames::__anond01352210202

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 720 · function

```
FAnimNotifyDetails::UpdateSlotNames::__anond01352210202(TSharedPtr<FString>& Item)
```

Лямбда AST · строки 720–720

```
720 Захват лямбды — [&Slot]
720 Возвращает Slot.SlotName.ToString() == *Item
```

<a id="sym-1067733"></a>

## FAnimNotifyDetails::OnSlotSelected

Source/Editor/Persona/Private/AnimNotifyDetails.cpp, строка 728 · function

```
void FAnimNotifyDetails::OnSlotSelected(TSharedPtr<FString> SlotName,ESelectInfo::Type SelectInfo,TSharedPtr<IPropertyHandle> Property)
```

AST · строки 728–738

```
730 Если (SelectInfo != ESelectInfo::Direct && Property->IsValidHandle())
732   Объявляет — int32 NewIndex = SlotNameItems.Find(SlotName);
733   Если (NewIndex != INDEX_NONE)
735     Вызывает Property->SetValue(NewIndex)
```

<a id="sym-1067734"></a>

## FAnimNotifyDetails::MakeInstance

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FAnimNotifyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067720)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1067735"></a>

## FAnimNotifyDetails::CustomizeDetails

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 22 · prototype

```
void FAnimNotifyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067721)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1067736"></a>

## FAnimNotifyDetails::CustomizeProperty

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 36 · prototype

```
bool FAnimNotifyDetails::CustomizeProperty(IDetailCategoryBuilder & CategoryBuilder,UObject * Notify,TSharedPtr<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067729)

Комментарий исходника

```
Customize a notify property that is inside an instanced property
@param CategoryBuilder The category to place the property into
@param Notify the UAnimNotify or UAnimNotifyState object for the property
@param Property Handle to the property to customize
```

<a id="sym-1067737"></a>

## FAnimNotifyDetails::AddBoneNameProperty

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 43 · prototype

```
void FAnimNotifyDetails::AddBoneNameProperty(IDetailCategoryBuilder & CategoryBuilder,UObject * Notify,TSharedPtr<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067723)

Комментарий исходника

```
Adds a Bone Name property to the details layout
@param CategoryBuilder The category to add the property to
@param Notify the UAnimNotify or UAnimNotifyState object for the property
@param Property Handle to the property to customize
```

<a id="sym-1067738"></a>

## FAnimNotifyDetails::AddCurveNameProperty

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 50 · prototype

```
void FAnimNotifyDetails::AddCurveNameProperty(IDetailCategoryBuilder & CategoryBuilder,UObject * Notify,TSharedPtr<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067724)

Комментарий исходника

```
Adds a Curve Name property to the details layout
@param CategoryBuilder The category to add the property to
@param Notify the UAnimNotify or UAnimNotifyState object for the property
@param Property Handle to the property to customize
```

<a id="sym-1067739"></a>

## FAnimNotifyDetails::OnSearchBoxCommitted

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 57 · prototype

```
void FAnimNotifyDetails::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo,int32 PropertyIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067725)

Комментарий исходника

```
Handles search box commit for name properties
@param InSearchText Text that was committed
@param CommitInfo Commit method
@param PropertyIndex Index of the name properties in internal array
```

<a id="sym-1067740"></a>

## FAnimNotifyDetails::GetSearchSuggestions

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 60 · prototype

```
TArray<FString> FAnimNotifyDetails::GetSearchSuggestions() const
```

Комментарий исходника

```
Get the search suggestions
```

<a id="sym-1067741"></a>

## FAnimNotifyDetails::ClearInstancedSelectionDropDown

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 67 · prototype

```
void FAnimNotifyDetails::ClearInstancedSelectionDropDown(IDetailCategoryBuilder & CategoryBuilder,TSharedRef<IPropertyHandle> PropHandle,bool bShowChildren=true)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067726)

Комментарий исходника

```
Removes the dropdown selection of instanced objects from the header for the property
@param CategoryBuilder The category builder for the property
@param PropHandle Handle to the property to modify
@param bShowChildren Whether or not to show the instanced object children
```

<a id="sym-1067742"></a>

## FAnimNotifyDetails::CustomizeLinkProperties

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 73 · prototype

```
void FAnimNotifyDetails::CustomizeLinkProperties(IDetailLayoutBuilder & Builder,TSharedRef<IPropertyHandle> NotifyProperty,UAnimSequenceBase * AnimSequenceBase)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067727)

Комментарий исходника

```
Move properties representing notify linking information into their own category
@param Builder Layout builder for this object
@param NotifyProperty The property that contains the linking properties
```

<a id="sym-1067743"></a>

## FAnimNotifyDetails::HideLinkProperties

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 79 · prototype

```
void FAnimNotifyDetails::HideLinkProperties(IDetailLayoutBuilder & Builder,TSharedRef<IPropertyHandle> NotifyProperty)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067728)

Комментарий исходника

```
Hide any properties relating to notify linking
@param Builder Layout builder for this object
@param NotifyProperty The notify property that contains the linking properties
```

<a id="sym-1067744"></a>

## FAnimNotifyDetails::UpdateSlotNames

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 84 · prototype

```
void FAnimNotifyDetails::UpdateSlotNames(UAnimSequenceBase * AnimObject)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067731)

Комментарий исходника

```
Updates the list of slot names used for combo box
@param AnimObject Object being edited, where we will search for slots
```

<a id="sym-1067745"></a>

## FAnimNotifyDetails::OnSlotSelected

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 89 · prototype

```
void FAnimNotifyDetails::OnSlotSelected(TSharedPtr<FString> SlotName,ESelectInfo::Type SelectInfo,TSharedPtr<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067733)

Комментарий исходника

```
Called when the user selects a slot
@param Index Index of the new slot
```

<a id="sym-1067746"></a>

## FAnimNotifyDetails::VisibilityForLODFilterMode

Source/Editor/Persona/Private/AnimNotifyDetails.h, строка 92 · prototype

```
EVisibility FAnimNotifyDetails::VisibilityForLODFilterMode() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067722)

Комментарий исходника

```
Return whether or not the LOD filter mode should be visible
```

<a id="sym-1067747"></a>

## FAnimNotifyNodeFactory::RegisterFactory

Source/Editor/Persona/Private/AnimNotifyNodeFactory.cpp, строка 10 · function

```
FDelegateHandle FAnimNotifyNodeFactory::RegisterFactory(FAnimNotifyNodeFactoryFunction InFactory)
```

AST · строки 10–16

```
12 Объявляет — FDelegateHandle NewHandle(FDelegateHandle::GenerateNewHandle);
13 Вызывает RegisteredFactories.Add(InFactory)
14 Вызывает RegisteredFactoryHandles.Add(NewHandle)
15 Возвращает NewHandle
```

<a id="sym-1067748"></a>

## FAnimNotifyNodeFactory::UnregisterFactory

Source/Editor/Persona/Private/AnimNotifyNodeFactory.cpp, строка 18 · function

```
void FAnimNotifyNodeFactory::UnregisterFactory(FDelegateHandle InHandle)
```

AST · строки 18–26

```
20 Объявляет — int32 Index;
21 Если (RegisteredFactoryHandles.Find(InHandle, Index))
23   Вызывает RegisteredFactoryHandles.RemoveAt(Index)
24   Вызывает RegisteredFactories.RemoveAt(Index)
```

<a id="sym-1067749"></a>

## FAnimSequenceCurveEditorCommands::RegisterCommands

Source/Editor/Persona/Private/AnimSequenceCurveEditorCommands.cpp, строка 10 · function

```
void FAnimSequenceCurveEditorCommands::RegisterCommands()
```

AST · строки 10–13

```
12 Вызывает UI_COMMAND(EditSelectedCurves, "Edit Selected Curves", "Edit the selected curves in the curve editor tab", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1067750"></a>

## FAnimSequenceCurveEditorCommands::FAnimSequenceCurveEditorCommands

Source/Editor/Persona/Private/AnimSequenceCurveEditorCommands.h, строка 21 · function

```
FAnimSequenceCurveEditorCommands::FAnimSequenceCurveEditorCommands()
```

AST · строки 21–30

```
22 Инициализирует — : TCommands<FAnimSequenceCurveEditorCommands> ( TEXT("AnimSequenceCurveEditor"), NSLOCTEXT("Contexts", "AnimSequenceCurveEditor", "Anim Sequence Curve Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
29 Пустое тело функции.
```

<a id="sym-1067751"></a>

## FAnimSequenceCurveEditorCommands::RegisterCommands

Source/Editor/Persona/Private/AnimSequenceCurveEditorCommands.h, строка 35 · prototype

```
void FAnimSequenceCurveEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067749)

<a id="sym-1067752"></a>

## FAnimSequenceTimelineCommands::RegisterCommands

Source/Editor/Persona/Private/AnimSequenceTimelineCommands.cpp, строка 10 · function

```
void FAnimSequenceTimelineCommands::RegisterCommands()
```

AST · строки 10–36

```
12 Вызывает UI_COMMAND(PasteDataIntoCurve, "Paste Clipboard Data Into Curve", "Paste curve data from the clipboard into the selected curve", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::V))
13 Вызывает UI_COMMAND(EditSelectedCurves, "Edit Selected Curves", "Edit the selected curves in the curve editor tab", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(AddNotifyTrack, "Add Notify Track", "Add a new notify track", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(InsertNotifyTrack, "Insert Notify Track", "Insert a new notify track above here", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(RemoveNotifyTrack, "Remove Notify Track", "Remove this notify track", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(AddCurve, "Add Curve...", "Add a new variable float curve", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(EditCurve, "Edit Curve", "Edit this curve in the curve editor tab", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ShowCurveKeys, "Show Curve Keys", "Show keys for all curves in the timeline", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает UI_COMMAND(UseTreeView, "Use Tree View", "Whether to use tree view for animation curves. This will treat period-seperated curves as seperate tree entries.", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(AddMetadata, "Add Metadata...", "Add a new constant (metadata) float curve", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ConvertCurveToMetaData, "Convert To Metadata", "Convert this curve to a constant (metadata) curve.\nThis is a destructive operation and will remove all keys from this curve.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(ConvertMetaDataToCurve, "Convert To Curve", "Convert this metadata curve to a full curve", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(RemoveCurve, "Remove Curve", "Remove this curve", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(RemoveAllCurves, "Remove All Curves", "Remove all the curves in this animation", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(CopySelectedCurveNames, "Copy Selected Curve Names", "Copy the name of the selected curves to the clipboard", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(DisplaySeconds, "Seconds", "Display the time in seconds", EUserInterfaceActionType::RadioButton, FInputChord())
28 Вызывает UI_COMMAND(DisplayFrames, "Frames", "Display the time in frames", EUserInterfaceActionType::RadioButton, FInputChord())
29 Вызывает UI_COMMAND(DisplayPercentage, "Percentage", "Display the percentage along with the time with the scrubber", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND(DisplaySecondaryFormat, "Secondary", "Display the time or frame count as a secondary format along with the scrubber", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(SnapToFrames, "Frames", "Snap to frame boundaries", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(SnapToNotifies, "Notifies", "Snap to notifies and notify states", EUserInterfaceActionType::ToggleButton, FInputChord())
33 Вызывает UI_COMMAND(SnapToMontageSections, "Montage Sections", "Snap to montage sections", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(SnapToCompositeSegments, "Composite Segments", "Snap to composite segments", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(AddComment, "Add Comment", "Add a comment to this curve", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1067753"></a>

## FAnimSequenceTimelineCommands::FAnimSequenceTimelineCommands

Source/Editor/Persona/Private/AnimSequenceTimelineCommands.h, строка 21 · function

```
FAnimSequenceTimelineCommands::FAnimSequenceTimelineCommands()
```

AST · строки 21–30

```
22 Инициализирует — : TCommands<FAnimSequenceTimelineCommands> ( TEXT("AnimSequenceCurveEditor"), NSLOCTEXT("Contexts", "AnimSequenceTimelineEditor", "Anim Sequence Timeline Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
29 Пустое тело функции.
```

<a id="sym-1067754"></a>

## FAnimSequenceTimelineCommands::RegisterCommands

Source/Editor/Persona/Private/AnimSequenceTimelineCommands.h, строка 80 · prototype

```
void FAnimSequenceTimelineCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067752)

<a id="sym-1067755"></a>

## __anon298b9ede0102

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 15 · function

```
__anon298b9ede0102(const FAnimModel& InModel, double InTime)
```

Лямбда AST · строки 15–24

```
14 Захват лямбды — []
17 Объявляет — FFrameRate FrameRate = InModel.GetFrameRate();
18 Если (FrameRate.IsValid())
20   Возвращает FrameRate.AsSeconds(FrameRate.AsFrameTime(InTime).RoundToFrame())
23 Возвращает InTime
```

<a id="sym-1067756"></a>

## FAnimModel::FAnimModel

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 32 · function

```
FAnimModel::FAnimModel(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 32–38

```
33 Инициализирует — : WeakPreviewScene(InPreviewScene) , WeakEditableSkeleton(InEditableSkeleton) , WeakCommandList(InCommandList) , bIsSelecting(false)
37 Пустое тело функции.
```

<a id="sym-1067757"></a>

## FAnimModel::Initialize

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 40 · function

```
void FAnimModel::Initialize()
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-1067758"></a>

## FAnimModel::GetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 45 · function

```
FAnimatedRange FAnimModel::GetViewRange() const
```

AST · строки 45–48

```
47 Возвращает ViewRange
```

<a id="sym-1067759"></a>

## FAnimModel::GetWorkingRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 50 · function

```
FAnimatedRange FAnimModel::GetWorkingRange() const
```

AST · строки 50–53

```
52 Возвращает WorkingRange
```

<a id="sym-1067760"></a>

## FAnimModel::GetFrameRate

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 55 · function

```
FFrameRate FAnimModel::GetFrameRate() const
```

AST · строки 55–58

```
57 Возвращает GetAnimSequenceBase()->GetSamplingFrameRate()
```

<a id="sym-1067761"></a>

## FAnimModel::GetTickResolution

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 60 · function

```
int32 FAnimModel::GetTickResolution() const
```

AST · строки 60–63

```
62 Возвращает FMath::RoundToInt32((double)GetDefault<UPersonaOptions>()->TimelineScrubSnapValue * GetFrameRate().AsDecimal())
```

<a id="sym-1067762"></a>

## FAnimModel::GetPlaybackRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 65 · function

```
TRange<FFrameNumber> FAnimModel::GetPlaybackRange() const
```

AST · строки 65–69

```
67 Объявляет — const int32 Resolution = GetTickResolution();
68 Возвращает TRange<FFrameNumber>(FFrameNumber(FMath::RoundToInt32(PlaybackRange.GetLowerBoundValue() * (double)Resolution)), FFrameNumber(FMath::RoundToInt32(PlaybackRange.GetUpperBoundValue() * (double)Resolution)))
```

<a id="sym-1067763"></a>

## FAnimModel::GetScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 71 · function

```
FFrameNumber FAnimModel::GetScrubPosition() const
```

AST · строки 71–83

```
73 Если (WeakPreviewScene.IsValid())
75   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = WeakPreviewScene.Pin()->GetPreviewMeshComponent();
76   Если (PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn())
78     Возвращает FFrameNumber(FMath::RoundToInt32(PreviewMeshComponent->PreviewInstance->GetCurrentTime() * (double)GetTickResolution()))
82 Возвращает FFrameNumber(0)
```

<a id="sym-1067764"></a>

## FAnimModel::GetScrubTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 85 · function

```
float FAnimModel::GetScrubTime() const
```

AST · строки 85–97

```
87 Если (WeakPreviewScene.IsValid())
89   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = WeakPreviewScene.Pin()->GetPreviewMeshComponent();
90   Если (PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn())
92     Возвращает PreviewMeshComponent->PreviewInstance->GetCurrentTime()
96 Возвращает 0.0f
```

<a id="sym-1067765"></a>

## FAnimModel::SetScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 99 · function

```
void FAnimModel::SetScrubPosition(FFrameTime NewScrubPostion) const
```

AST · строки 99–114

```
101 Если (WeakPreviewScene.IsValid())
103   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = WeakPreviewScene.Pin()->GetPreviewMeshComponent();
104   Если (PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn())
106     Если (PreviewMeshComponent->PreviewInstance->IsPlaying())
108       Вызывает PreviewMeshComponent->PreviewInstance->SetPlaying(false)
111     Вызывает PreviewMeshComponent->PreviewInstance->SetPosition(static_cast<float>(NewScrubPostion.AsDecimal() / static_cast<double>(GetTickResolution())))
```

<a id="sym-1067766"></a>

## FAnimModel::HandleViewRangeChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 116 · function

```
void FAnimModel::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

Передаёт управление SetViewRange с аргументами InRange. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает SetViewRange(InRange)
```

<a id="sym-1067767"></a>

## FAnimModel::SetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 121 · function

```
void FAnimModel::SetViewRange(TRange<double> InRange)
```

AST · строки 121–133

```
123 Записывает в ViewRange значение InRange
125 Если (WorkingRange.HasLowerBound() && WorkingRange.HasUpperBound())
127   Записывает в WorkingRange значение TRange<double>::Hull(WorkingRange, ViewRange)
129 Иначе
131   Записывает в WorkingRange значение ViewRange
```

<a id="sym-1067768"></a>

## FAnimModel::HandleWorkingRangeChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 135 · function

```
void FAnimModel::HandleWorkingRangeChanged(TRange<double> InRange)
```

Выполняет присваивание WorkingRange из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в WorkingRange значение InRange
```

<a id="sym-1067769"></a>

## FAnimModel::IsTrackSelected

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 140 · function

```
bool FAnimModel::IsTrackSelected(const TSharedRef<const FAnimTimelineTrack> & InTrack) const
```

AST · строки 140–143

```
142 Возвращает SelectedTracks.Find(InTrack) != nullptr
```

<a id="sym-1067770"></a>

## FAnimModel::ClearTrackSelection

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 145 · function

```
void FAnimModel::ClearTrackSelection()
```

Передаёт управление SelectedTracks.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает SelectedTracks.Empty()
```

<a id="sym-1067771"></a>

## FAnimModel::SetTrackSelected

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 150 · function

```
void FAnimModel::SetTrackSelected(const TSharedRef<FAnimTimelineTrack> & InTrack,bool bIsSelected)
```

AST · строки 150–160

```
152 Если (bIsSelected)
154   Вызывает SelectedTracks.Add(InTrack)
156 Иначе
158   Вызывает SelectedTracks.Remove(InTrack)
```

<a id="sym-1067772"></a>

## FAnimModel::AddReferencedObjects

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 162 · function

```
void FAnimModel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление EditorObjectTracker.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает EditorObjectTracker.AddReferencedObjects(Collector)
```

<a id="sym-1067773"></a>

## FAnimModel::SelectObjects

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 167 · function

```
void FAnimModel::SelectObjects(const TArray<UObject * > & Objects)
```

AST · строки 167–176

```
169 Если (!bIsSelecting)
171   Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
172   Вызывает OnSelectObjects.ExecuteIfBound(Objects)
174   Вызывает OnHandleObjectsSelectedDelegate.Broadcast(Objects)
```

<a id="sym-1067774"></a>

## FAnimModel::ShowInDetailsView

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 178 · function

```
UObject * FAnimModel::ShowInDetailsView(UClass * EdClass)
```

AST · строки 178–203

```
180 Объявляет — UObject* Obj = EditorObjectTracker.GetEditorObjectForClass(EdClass);
181 Если (Obj != nullptr)
183   Если (Obj->IsA(UEditorAnimBaseObj::StaticClass()))
185     Если (!bIsSelecting)
187       Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
189       Вызывает ClearTrackSelection()
191       Объявляет — UEditorAnimBaseObj *EdObj = Cast<UEditorAnimBaseObj>(Obj);
192       Вызывает InitDetailsViewEditorObject(EdObj)
194       Объявляет — TArray<UObject*> Objects;
195       Вызывает Objects.Add(EdObj)
196       Вызывает OnSelectObjects.ExecuteIfBound(Objects)
198       Вызывает OnHandleObjectsSelectedDelegate.Broadcast(Objects)
202 Возвращает Obj
```

<a id="sym-1067775"></a>

## FAnimModel::ClearDetailsView

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 205 · function

```
void FAnimModel::ClearDetailsView()
```

AST · строки 205–215

```
207 Если (!bIsSelecting)
209   Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
211   Объявляет — TArray<UObject*> Objects;
212   Вызывает OnSelectObjects.ExecuteIfBound(Objects)
213   Вызывает OnHandleObjectsSelectedDelegate.Broadcast(Objects)
```

<a id="sym-1067776"></a>

## FAnimModel::CalculateSequenceLengthOfEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 217 · function

```
float FAnimModel::CalculateSequenceLengthOfEditorObject() const
```

AST · строки 217–225

```
219 Если (UAnimSequenceBase* AnimSequenceBase = GetAnimSequenceBase())
221   Возвращает AnimSequenceBase->GetPlayLength()
224 Возвращает 0.0f
```

<a id="sym-1067777"></a>

## FAnimModel::RecalculateSequenceLength

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 227 · function

```
void FAnimModel::RecalculateSequenceLength()
```

AST · строки 227–233

```
229 Если (UAnimSequenceBase* AnimSequenceBase = GetAnimSequenceBase())
231   Вызывает AnimSequenceBase->ClampNotifiesAtEndOfSequence()
```

<a id="sym-1067778"></a>

## FAnimModel::SetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 235 · function

```
void FAnimModel::SetEditableTime(int32 TimeIndex,double Time,bool bIsDragging)
```

AST · строки 235–240

```
237 Записывает в EditableTimes[TimeIndex] значение FMath::Clamp(Time, 0.0, (double)CalculateSequenceLengthOfEditorObject())
239 Вызывает OnSetEditableTime(TimeIndex, EditableTimes[TimeIndex], bIsDragging)
```

<a id="sym-1067779"></a>

## FAnimModel::Snap

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 242 · function

```
bool FAnimModel::Snap(float & InOutTime,float InSnapMargin,TArrayView<const FName> InSkippedSnapTypes,FName & OutSnapType) const
```

AST · строки 242–248

```
244 Объявляет — double DoubleTime = InOutTime;
245 Объявляет — bool bResult = Snap(DoubleTime, (double)InSnapMargin, InSkippedSnapTypes, OutSnapType);
246 Записывает в InOutTime значение static_cast<float>(DoubleTime)
247 Возвращает bResult
```

<a id="sym-1067780"></a>

## FAnimModel::Snap

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 250 · function

```
bool FAnimModel::Snap(double & InOutTime,double InSnapMargin,TArrayView<const FName> InSkippedSnapTypes,FName & OutSnapType) const
```

AST · строки 250–312

```
252 Записывает в InSnapMargin значение FMath::Max(InSnapMargin, (double)KINDA_SMALL_NUMBER)
254 Объявляет — double ClosestDelta = DBL_MAX;
255 Объявляет — double ClosestSnapTime = DBL_MAX;
256 Объявляет — FName ClosestSnapType = NAME_None;
259 Перебор — for(const TPair<FName, FSnapType>& SnapTypePair : SnapTypes)
261   Если (SnapTypePair.Value.SnapFunction != nullptr)
263     Если (IsSnapChecked(SnapTypePair.Value.Type))
265       Если (!InSkippedSnapTypes.Contains(SnapTypePair.Value.Type))
267         Объявляет — double SnappedTime = SnapTypePair.Value.SnapFunction(*this, InOutTime);
268         Если (SnappedTime != InOutTime)
270           Объявляет — double Delta = FMath::Abs(SnappedTime - InOutTime);
271           Если (Delta < InSnapMargin && Delta < ClosestDelta)
273             Записывает в ClosestSnapType значение SnapTypePair.Value.Type
274             Записывает в ClosestDelta значение Delta
275             Записывает в ClosestSnapTime значение SnappedTime
284 Перебор — for(const FSnapTime& SnapTime : SnapTimes)
286   Объявляет — double Delta = FMath::Abs(SnapTime.Time - InOutTime);
287   Если (Delta < InSnapMargin && Delta < ClosestDelta)
289     Если (!InSkippedSnapTypes.Contains(SnapTime.Type))
291       Если (const FSnapType* SnapType = SnapTypes.Find(SnapTime.Type))
293         Если (IsSnapChecked(SnapTime.Type))
295           Записывает в ClosestSnapType значение SnapTime.Type
296           Записывает в ClosestDelta значение Delta
297           Записывает в ClosestSnapTime значение SnapTime.Time
304 Если (ClosestDelta != DBL_MAX)
306   Записывает в OutSnapType значение ClosestSnapType
307   Записывает в InOutTime значение ClosestSnapTime
308   Возвращает true
311 Возвращает false
```

<a id="sym-1067781"></a>

## FAnimModel::ToggleSnap

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 314 · function

```
void FAnimModel::ToggleSnap(FName InSnapName)
```

AST · строки 314–324

```
316 Если (IsSnapChecked(InSnapName))
318   Вызывает GetMutableDefault<UPersonaOptions>()->TimelineEnabledSnaps.Remove(InSnapName)
320 Иначе
322   Вызывает GetMutableDefault<UPersonaOptions>()->TimelineEnabledSnaps.AddUnique(InSnapName)
```

<a id="sym-1067782"></a>

## FAnimModel::IsSnapChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 326 · function

```
bool FAnimModel::IsSnapChecked(FName InSnapName) const
```

AST · строки 326–329

```
328 Возвращает GetDefault<UPersonaOptions>()->TimelineEnabledSnaps.Contains(InSnapName)
```

<a id="sym-1067783"></a>

## FAnimModel::IsSnapAvailable

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 331 · function

```
bool FAnimModel::IsSnapAvailable(FName InSnapName) const
```

AST · строки 331–334

```
333 Возвращает SnapTypes.Find(InSnapName) != nullptr
```

<a id="sym-1067784"></a>

## FAnimModel::BuildContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 336 · function

```
void FAnimModel::BuildContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 336–344

```
339 Объявляет — TSet<FName> ExistingMenuTypes;
340 Перебор — for(const TSharedRef<FAnimTimelineTrack>& SelectedItem : SelectedTracks)
342   Вызывает SelectedItem->AddToContextMenu(InMenuBuilder, ExistingMenuTypes)
```

<a id="sym-1067785"></a>

## FAnimModel::AddRootTrack

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 346 · function

```
void FAnimModel::AddRootTrack(TSharedRef<FAnimTimelineTrack> InTrack)
```

AST · строки 346–352

```
348 Если (GetMutableDefault<UPersonaOptions>()->GetAllowedAnimationEditorTracks().PassesFilter(InTrack->GetTypeName()))
350   Вызывает RootTracks.Add(InTrack)
```

<a id="sym-1067786"></a>

## FAnimModel::ClearRootTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 354 · function

```
void FAnimModel::ClearRootTracks()
```

Передаёт управление RootTracks.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает RootTracks.Empty()
```

<a id="sym-1067787"></a>

## FAnimModel::ForEachRootTrack

Source/Editor/Persona/Private/AnimTimeline/AnimModel.cpp, строка 359 · function

```
void FAnimModel::ForEachRootTrack(TFunctionRef<void (FAnimTimelineTrack &)> InFunction)
```

AST · строки 359–365

```
361 Перебор — for (TSharedRef<FAnimTimelineTrack>& Track : RootTracks)
363   Вызывает InFunction(Track.Get())
```

<a id="sym-1067788"></a>

## FAnimModel::FAnimModel

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 25 · prototype

```
FAnimModel::FAnimModel(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067756)

<a id="sym-1067789"></a>

## FAnimModel::~FAnimModel

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimModel::~FAnimModel()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1067790"></a>

## FAnimModel::Initialize

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 32 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAnimModel::Initialize()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067757)

Комментарий исходника

```
Bind commands and perform any one-time initialization
```

<a id="sym-1067791"></a>

## FAnimModel::GetRootTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 36 · function

```
const TArray<TSharedRef<FAnimTimelineTrack>> & FAnimModel::GetRootTracks() const
```

Границы Ctags · строки 36–39

```
38 Возвращает RootTracks
```

<a id="sym-1067792"></a>

## FAnimModel::GetAllRootTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 42 · function

```
const TArray<TSharedRef<FAnimTimelineTrack>> & FAnimModel::GetAllRootTracks() const
```

Границы Ctags · строки 42–45

```
44 Возвращает RootTracks
```

<a id="sym-1067793"></a>

## FAnimModel::GetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 48 · prototype

```
FAnimatedRange FAnimModel::GetViewRange() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067758)

Комментарий исходника

```
Get the current view range
```

<a id="sym-1067794"></a>

## FAnimModel::SetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 51 · prototype

```
void FAnimModel::SetViewRange(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067767)

Комментарий исходника

```
Set the current view range
```

<a id="sym-1067795"></a>

## FAnimModel::GetWorkingRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 54 · prototype

```
FAnimatedRange FAnimModel::GetWorkingRange() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067759)

Комментарий исходника

```
Get the working range of the model's data
```

<a id="sym-1067796"></a>

## FAnimModel::GetPlaybackRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 57 · prototype

```
TRange<FFrameNumber> FAnimModel::GetPlaybackRange() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067762)

Комментарий исходника

```
Get the playback range of the model's data
```

<a id="sym-1067797"></a>

## FAnimModel::GetScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 60 · prototype

```
FFrameNumber FAnimModel::GetScrubPosition() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067763)

Комментарий исходника

```
Get the current scrub position
```

<a id="sym-1067798"></a>

## FAnimModel::GetScrubTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 63 · prototype

```
float FAnimModel::GetScrubTime() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067764)

Комментарий исходника

```
Get the current scrub time
```

<a id="sym-1067799"></a>

## FAnimModel::SetScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 66 · prototype

```
void FAnimModel::SetScrubPosition(FFrameTime NewScrubPostion) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067765)

Комментарий исходника

```
Set the current scrub position
```

<a id="sym-1067800"></a>

## FAnimModel::HandleViewRangeChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 69 · prototype

```
void FAnimModel::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067766)

Комментарий исходника

```
Handle the view range being changed
```

<a id="sym-1067801"></a>

## FAnimModel::HandleWorkingRangeChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 72 · prototype

```
void FAnimModel::HandleWorkingRangeChanged(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067768)

Комментарий исходника

```
Handle the working range being changed
```

<a id="sym-1067802"></a>

## FAnimModel::DECLARE_EVENT

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 75 · function

```
FAnimModel::DECLARE_EVENT(FAnimModel,FOnTracksChanged)
```

Границы Ctags · строки 75–76

```
76 Возвращает OnTracksChangedDelegate
```

<a id="sym-1067803"></a>

## FAnimModel::DECLARE_EVENT_OneParam

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 79 · function

```
FAnimModel::DECLARE_EVENT_OneParam(FAnimModel,FOnHandleObjectsSelected,const TArray<UObject * > &)
```

Границы Ctags · строки 79–80

```
80 Возвращает OnHandleObjectsSelectedDelegate
```

<a id="sym-1067804"></a>

## FAnimModel::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 83 · prototype

```
void FAnimModel::RefreshTracks()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067805"></a>

## FAnimModel::UpdateRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 86 · prototype

```
void FAnimModel::UpdateRange()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067806"></a>

## FAnimModel::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 89 · prototype

```
UAnimSequenceBase * FAnimModel::GetAnimSequenceBase() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1067807"></a>

## FAnimModel::GetAsset

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 93 · function

```
AssetType * FAnimModel::GetAsset() const
```

AST · строки 93–96

```
95 Возвращает Cast<AssetType>(GetAnimSequenceBase())
```

<a id="sym-1067808"></a>

## FAnimModel::GetPreviewScene

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 99 · function

```
TSharedRef<IPersonaPreviewScene> FAnimModel::GetPreviewScene() const
```

AST · строки 99–99

```
99 Возвращает WeakPreviewScene.Pin().ToSharedRef()
```

<a id="sym-1067809"></a>

## FAnimModel::GetEditableSkeleton

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 102 · function

```
TSharedRef<IEditableSkeleton> FAnimModel::GetEditableSkeleton() const
```

AST · строки 102–102

```
102 Возвращает WeakEditableSkeleton.Pin().ToSharedRef()
```

<a id="sym-1067810"></a>

## FAnimModel::GetCommandList

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 105 · function

```
TSharedRef<FUICommandList> FAnimModel::GetCommandList() const
```

AST · строки 105–105

```
105 Возвращает WeakCommandList.Pin().ToSharedRef()
```

<a id="sym-1067811"></a>

## FAnimModel::IsTrackSelected

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 108 · prototype

```
bool FAnimModel::IsTrackSelected(const TSharedRef<const FAnimTimelineTrack> & InTrack) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067769)

Комментарий исходника

```
Get whether a track is selected
```

<a id="sym-1067812"></a>

## FAnimModel::ClearTrackSelection

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 111 · prototype

```
void FAnimModel::ClearTrackSelection()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067770)

Комментарий исходника

```
Clear all track selection
```

<a id="sym-1067813"></a>

## FAnimModel::SetTrackSelected

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 114 · prototype

```
void FAnimModel::SetTrackSelected(const TSharedRef<FAnimTimelineTrack> & InTrack,bool bIsSelected)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067771)

Комментарий исходника

```
Set whether a track is selected
```

<a id="sym-1067814"></a>

## FAnimModel::ShowInDetailsView

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 117 · prototype

```
UObject * FAnimModel::ShowInDetailsView(UClass * EdClass)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067774)

Комментарий исходника

```
Creates an editor object from the given type to be used in a details panel
```

<a id="sym-1067815"></a>

## FAnimModel::SelectObjects

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 120 · prototype

```
void FAnimModel::SelectObjects(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067773)

Комментарий исходника

```
'Selects' objects and shows them in the details view
```

<a id="sym-1067816"></a>

## FAnimModel::ClearDetailsView

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 123 · prototype

```
void FAnimModel::ClearDetailsView()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067775)

Комментарий исходника

```
Clears the detail view of whatever we displayed last
```

<a id="sym-1067817"></a>

## FAnimModel::AddReferencedObjects

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 126 · prototype

```
void FAnimModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067772)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1067818"></a>

## FAnimModel::GetReferencerName

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 127 · function

```
FString FAnimModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAnimModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает TEXT("FAnimModel")
```

<a id="sym-1067819"></a>

## FAnimModel::RecalculateSequenceLength

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 133 · prototype

```
void FAnimModel::RecalculateSequenceLength()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067777)

Комментарий исходника

```
Recalculate sequence length after modifying
```

<a id="sym-1067820"></a>

## FAnimModel::CalculateSequenceLengthOfEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 139 · prototype

```
float FAnimModel::CalculateSequenceLengthOfEditorObject() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067776)

Комментарий исходника

```
Calculates the sequence length of the object 
 @return		New sequence length
```

<a id="sym-1067821"></a>

## FAnimModel::InitDetailsViewEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 142 · function

```
void FAnimModel::InitDetailsViewEditorObject(UEditorAnimBaseObj * EdObj)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1067822"></a>

## FAnimModel::GetEditableTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 145 · function

```
const TArray<double> & FAnimModel::GetEditableTimes() const
```

Границы Ctags · строки 145–145

```
145 Возвращает EditableTimes
```

<a id="sym-1067823"></a>

## FAnimModel::SetEditableTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 146 · function

```
void FAnimModel::SetEditableTimes(const TArray<double> & InTimes)
```

Выполняет присваивание EditableTimes из InTimes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в EditableTimes значение InTimes
```

<a id="sym-1067824"></a>

## FAnimModel::SetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 149 · prototype

```
void FAnimModel::SetEditableTime(int32 TimeIndex,double Time,bool bIsDragging)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067778)

Комментарий исходника

```
Set an editable time
```

<a id="sym-1067825"></a>

## FAnimModel::OnSetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 152 · function

```
void FAnimModel::OnSetEditableTime(int32 TimeIndex,double Time,bool bIsDragging)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1067826"></a>

## FAnimModel::GetFrameRate

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 155 · prototype

```
FFrameRate FAnimModel::GetFrameRate() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067760)

Комментарий исходника

```
Get the framerate specified by the anim sequence
```

<a id="sym-1067827"></a>

## FAnimModel::GetTickResolution

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 158 · prototype

```
int32 FAnimModel::GetTickResolution() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067761)

Комментарий исходника

```
Get the tick resolution we are displaying at
```

<a id="sym-1067828"></a>

## FAnimModel::Snap

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 174 · prototype

```
bool FAnimModel::Snap(float & InOutTime,float InSnapMargin,TArrayView<const FName> InSkippedSnapTypes,FName & OutSnapType) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067779)

Комментарий исходника

```
Snaps a time to the currently set snap times
@param	InOutTime				The time to snap
@param	InSnapMargin			The margin (in seconds) to limit the snap to
@param	InSkippedSnapTypes		Array of snap types that should be ignored when checking for snap
@param	OutSnapType				The type of snap that was snapped to
@return true if a snap occurred
```

<a id="sym-1067829"></a>

## FAnimModel::Snap

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 175 · prototype

```
bool FAnimModel::Snap(double & InOutTime,double InSnapMargin,TArrayView<const FName> InSkippedSnapTypes,FName & OutSnapType) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067780)

<a id="sym-1067830"></a>

## FAnimModel::ToggleSnap

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 178 · prototype

```
void FAnimModel::ToggleSnap(FName InSnapName)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067781)

Комментарий исходника

```
Toggle the specified snap type
```

<a id="sym-1067831"></a>

## FAnimModel::IsSnapChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 181 · prototype

```
bool FAnimModel::IsSnapChecked(FName InSnapName) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067782)

Комментарий исходника

```
Check whether the specified snap is enabled
```

<a id="sym-1067832"></a>

## FAnimModel::IsSnapAvailable

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 184 · prototype

```
bool FAnimModel::IsSnapAvailable(FName InSnapName) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067783)

Комментарий исходника

```
Check whether the specified snap is available
```

<a id="sym-1067833"></a>

## FAnimModel::BuildContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 187 · prototype

```
void FAnimModel::BuildContextMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067784)

Комментарий исходника

```
Build a context menu for selected items
```

<a id="sym-1067834"></a>

## FAnimModel::ForEachRootTrack

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 190 · prototype

```
void FAnimModel::ForEachRootTrack(TFunctionRef<void (FAnimTimelineTrack &)> InFunction)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067787)

Комментарий исходника

```
Run a predicate for each root track
```

<a id="sym-1067835"></a>

## FAnimModel::AddRootTrack

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 194 · prototype

```
void FAnimModel::AddRootTrack(TSharedRef<FAnimTimelineTrack> InTrack)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067785)

Комментарий исходника

```
Adds a track to the root tracks collection
```

<a id="sym-1067836"></a>

## FAnimModel::ClearRootTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 197 · prototype

```
void FAnimModel::ClearRootTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067786)

Комментарий исходника

```
Clears all root tracks
```

<a id="sym-1067837"></a>

## FAnimModel::FSnapType::FSnapType

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 239 · function

```
FAnimModel::FSnapType::FSnapType(const FName & InType,const FText & InDisplayName,TFunction<double (const FAnimModel &,double)> InSnapFunction=nullptr)
```

AST · строки 239–243

```
240 Инициализирует — : Type(InType) , DisplayName(InDisplayName) , SnapFunction(InSnapFunction)
243 Пустое тело функции.
```

<a id="sym-1067838"></a>

## FAnimModel::FSnapTime::FSnapTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel.h, строка 264 · function

```
FAnimModel::FSnapTime::FSnapTime(const FName & InType,double InTime)
```

AST · строки 264–267

```
265 Инициализирует — : Type(InType) , Time(InTime)
267 Пустое тело функции.
```

<a id="sym-1067839"></a>

## FAnimModel_AnimComposite::FAnimModel_AnimComposite

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.cpp, строка 13 · function

```
FAnimModel_AnimComposite::FAnimModel_AnimComposite(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList,UAnimComposite * InAnimComposite)
```

AST · строки 13–18

```
14 Инициализирует — : FAnimModel_AnimSequenceBase(InPreviewScene, InEditableSkeleton, InCommandList, InAnimComposite) , AnimComposite(InAnimComposite)
17 Вызывает SnapTypes.Add(FAnimModel::FSnapType::CompositeSegment.Type, FAnimModel::FSnapType::CompositeSegment)
```

<a id="sym-1067840"></a>

## FAnimModel_AnimComposite::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.cpp, строка 20 · function

```
void FAnimModel_AnimComposite::RefreshTracks()
```

AST · строки 20–52

```
22 Вызывает ClearTrackSelection()
25 Вызывает ClearRootTracks()
28 Если (!CompositeRoot.IsValid())
30   Записывает в CompositeRoot значение MakeShared<FAnimTimelineTrack_CompositeRoot>(SharedThis(this))
33 Вызывает CompositeRoot->ClearChildren()
34 Вызывает AddRootTrack(CompositeRoot.ToSharedRef())
36 Объявляет — TSharedRef<FAnimTimelineTrack_CompositePanel> CompositePanel = MakeShared<FAnimTimelineTrack_CompositePanel>(SharedThis(this));
37 Вызывает CompositeRoot->AddChild(CompositePanel)
40 Вызывает RefreshNotifyTracks()
43 Вызывает RefreshCurveTracks()
46 Вызывает RefreshSnapTimes()
49 Вызывает OnTracksChangedDelegate.Broadcast()
51 Вызывает UpdateRange()
```

<a id="sym-1067841"></a>

## FAnimModel_AnimComposite::RefreshSnapTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.cpp, строка 54 · function

```
void FAnimModel_AnimComposite::RefreshSnapTimes()
```

AST · строки 54–63

```
56 Вызывает FAnimModel_AnimSequenceBase::RefreshSnapTimes()
58 Перебор — for(const FAnimSegment& Segment : AnimComposite->AnimationTrack.AnimSegments)
60   Вызывает SnapTimes.Add(FSnapTime(FSnapType::CompositeSegment.Type, (double)Segment.StartPos))
61   Вызывает SnapTimes.Add(FSnapTime(FSnapType::CompositeSegment.Type, (double)(Segment.StartPos + Segment.AnimEndTime)))
```

<a id="sym-1067842"></a>

## FAnimModel_AnimComposite::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.cpp, строка 65 · function

```
UAnimSequenceBase * FAnimModel_AnimComposite::GetAnimSequenceBase() const
```

AST · строки 65–68

```
67 Возвращает AnimComposite
```

<a id="sym-1067843"></a>

## FAnimModel_AnimComposite::RecalculateSequenceLength

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.cpp, строка 70 · function

```
void FAnimModel_AnimComposite::RecalculateSequenceLength()
```

AST · строки 70–97

```
73 Если (AnimComposite)
75   Вызывает AnimComposite->InvalidateRecursiveAsset()
77   Объявляет — float NewSequenceLength = CalculateSequenceLengthOfEditorObject();
78   Если (NewSequenceLength != AnimComposite->GetPlayLength())
80     Вызывает ClampToEndTime(NewSequenceLength)
82     Вызывает AnimComposite->SetCompositeLength(NewSequenceLength)
85     Вызывает UpdateRange()
87     Объявляет — UAnimPreviewInstance* PreviewInstance = (GetPreviewScene()->GetPreviewMeshComponent()) ? ToRawPtr(GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance) : nullptr;
88     Если (PreviewInstance)
91       Вызывает PreviewInstance->SetPosition(PreviewInstance->GetCurrentTime(), false)
96 Вызывает FAnimModel::RecalculateSequenceLength()
```

<a id="sym-1067844"></a>

## FAnimModel_AnimComposite::CalculateSequenceLengthOfEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.cpp, строка 99 · function

```
float FAnimModel_AnimComposite::CalculateSequenceLengthOfEditorObject() const
```

Возвращает результат AnimComposite->AnimationTrack.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает AnimComposite->AnimationTrack.GetLength()
```

<a id="sym-1067845"></a>

## FAnimModel_AnimComposite::FAnimModel_AnimComposite

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.h, строка 13 · prototype

```
FAnimModel_AnimComposite::FAnimModel_AnimComposite(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList,UAnimComposite * InAnimComposite)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067839)

<a id="sym-1067846"></a>

## FAnimModel_AnimComposite::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.h, строка 16 · prototype

```
void FAnimModel_AnimComposite::RefreshTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067840)

Комментарий исходника

```
FAnimModel interface
```

<a id="sym-1067847"></a>

## FAnimModel_AnimComposite::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.h, строка 17 · prototype

```
UAnimSequenceBase * FAnimModel_AnimComposite::GetAnimSequenceBase() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067842)

<a id="sym-1067848"></a>

## FAnimModel_AnimComposite::RecalculateSequenceLength

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.h, строка 18 · prototype

```
void FAnimModel_AnimComposite::RecalculateSequenceLength()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067843)

<a id="sym-1067849"></a>

## FAnimModel_AnimComposite::CalculateSequenceLengthOfEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.h, строка 19 · prototype

```
float FAnimModel_AnimComposite::CalculateSequenceLengthOfEditorObject() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067844)

<a id="sym-1067850"></a>

## FAnimModel_AnimComposite::RefreshSnapTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimComposite.h, строка 20 · prototype

```
void FAnimModel_AnimComposite::RefreshSnapTimes()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067841)

<a id="sym-1067851"></a>

## FAnimModel_AnimMontage::FAnimModel_AnimMontage

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 21 · function

```
FAnimModel_AnimMontage::FAnimModel_AnimMontage(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList,UAnimMontage * InAnimMontage)
```

AST · строки 21–34

```
22 Инициализирует — : FAnimModel_AnimSequenceBase(InPreviewScene, InEditableSkeleton, InCommandList, InAnimMontage) , AnimMontage(InAnimMontage) , bSectionTimingEnabled(false)
26 Вызывает SnapTypes.Add(FAnimModel::FSnapType::CompositeSegment.Type, FAnimModel::FSnapType::CompositeSegment)
27 Вызывает SnapTypes.Add(FAnimModel::FSnapType::MontageSection.Type, FAnimModel::FSnapType::MontageSection)
30 Перебор — for(bool& bElementNodeDisplayFlag : TimingElementNodeDisplayFlags)
32   Записывает в bElementNodeDisplayFlag значение true
```

<a id="sym-1067852"></a>

## FAnimModel_AnimMontage::Initialize

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 36 · function

```
void FAnimModel_AnimMontage::Initialize()
```

AST · строки 36–41

```
38 Вызывает FAnimModel_AnimSequenceBase::Initialize()
40 Вызывает GetEditableSkeleton()->RegisterOnSlotsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &FAnimModel_AnimMontage::RefreshTracks))
```

<a id="sym-1067853"></a>

## FAnimModel_AnimMontage::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 43 · function

```
void FAnimModel_AnimMontage::RefreshTracks()
```

AST · строки 43–86

```
45 Вызывает ClearTrackSelection()
48 Вызывает ClearRootTracks()
50 Объявляет — bool bIsChildAnimMontage = AnimMontage->HasParentAsset();
53 Если (!MontageRoot.IsValid())
55   Записывает в MontageRoot значение MakeShared<FAnimTimelineTrack_Montage>(SharedThis(this))
58 Вызывает MontageRoot->ClearChildren()
59 Вызывает AddRootTrack(MontageRoot.ToSharedRef())
62 Записывает в MontagePanel значение MakeShared<FAnimTimelineTrack_MontagePanel>(SharedThis(this))
63 Вызывает MontageRoot->SetMontagePanel(MontagePanel.ToSharedRef())
64 Вызывает MontageRoot->AddChild(MontagePanel.ToSharedRef())
67 Записывает в TimingPanel значение MakeShared<FAnimTimelineTrack_TimingPanel>(SharedThis(this))
68 Вызывает MontageRoot->AddChild(TimingPanel.ToSharedRef())
71 Вызывает RefreshNotifyTracks()
74 Вызывает RefreshCurveTracks()
77 Вызывает RefreshSnapTimes()
80 Вызывает RefreshSectionTimes()
83 Вызывает OnTracksChangedDelegate.Broadcast()
85 Вызывает UpdateRange()
```

<a id="sym-1067854"></a>

## FAnimModel_AnimMontage::RefreshSnapTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 88 · function

```
void FAnimModel_AnimMontage::RefreshSnapTimes()
```

AST · строки 88–105

```
90 Вызывает FAnimModel_AnimSequenceBase::RefreshSnapTimes()
92 Перебор — for(const FCompositeSection& Section : AnimMontage->CompositeSections)
94   Вызывает SnapTimes.Add(FSnapTime(FSnapType::MontageSection.Type, (double)Section.GetTime()))
97 Перебор — for(const FSlotAnimationTrack& Slot : AnimMontage->SlotAnimTracks)
99   Перебор — for(const FAnimSegment& Segment : Slot.AnimTrack.AnimSegments)
101     Вызывает SnapTimes.Add(FSnapTime(FSnapType::CompositeSegment.Type, (double)Segment.StartPos))
102     Вызывает SnapTimes.Add(FSnapTime(FSnapType::CompositeSegment.Type, (double)(Segment.StartPos + Segment.AnimEndTime)))
```

<a id="sym-1067855"></a>

## FAnimModel_AnimMontage::RefreshSectionTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 107 · function

```
void FAnimModel_AnimMontage::RefreshSectionTimes()
```

AST · строки 107–114

```
109 Вызывает EditableTimes.Empty()
110 Перебор — for(const FCompositeSection& Section : AnimMontage->CompositeSections)
112   Вызывает EditableTimes.Add((double)Section.GetTime())
```

<a id="sym-1067856"></a>

## FAnimModel_AnimMontage::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 116 · function

```
UAnimSequenceBase * FAnimModel_AnimMontage::GetAnimSequenceBase() const
```

AST · строки 116–119

```
118 Возвращает AnimMontage
```

<a id="sym-1067857"></a>

## FAnimModel_AnimMontage::CalculateSequenceLengthOfEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 121 · function

```
float FAnimModel_AnimMontage::CalculateSequenceLengthOfEditorObject() const
```

Возвращает результат AnimMontage->CalculateSequenceLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает AnimMontage->CalculateSequenceLength()
```

<a id="sym-1067858"></a>

## FAnimModel_AnimMontage::OnSetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 126 · function

```
void FAnimModel_AnimMontage::OnSetEditableTime(int32 TimeIndex,double Time,bool bIsDragging)
```

AST · строки 126–149

```
128 Если (!bIsDragging)
130   Если (AnimMontage && AnimMontage->CompositeSections.IsValidIndex(TimeIndex))
132     Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditSection", "Edit Section Start Time"));
133     Вызывает AnimMontage->Modify()
135     Объявляет — FCompositeSection& Section = AnimMontage->CompositeSections[TimeIndex];
136     Вызывает Section.SetTime(static_cast<float>(Time))
137     Вызывает Section.Link(AnimMontage, static_cast<float>(Time))
139     Вызывает SortSections()
140     Вызывает RefreshNotifyTriggerOffsets()
141     Вызывает OnMontageModified()
144     Вызывает OnTracksChangedDelegate.Broadcast()
148 Вызывает OnSectionTimeDragged.ExecuteIfBound(TimeIndex, static_cast<float>(Time), bIsDragging)
```

<a id="sym-1067859"></a>

## FAnimModel_AnimMontage::OnMontageModified

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 151 · function

```
void FAnimModel_AnimMontage::OnMontageModified()
```

AST · строки 151–155

```
153 Вызывает AnimMontage->PostEditChange()
154 Вызывает AnimMontage->MarkPackageDirty()
```

<a id="sym-1067860"></a>

## FAnimModel_AnimMontage::SortSections

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 157 · function

```
void FAnimModel_AnimMontage::SortSections()
```

AST · строки 157–176

```
159 Операция — struct FCompareSections { bool operator()( const FCompositeSection &A, const FCompositeSection &B ) const { return A.GetTime() < B.GetTime(); } }
166 Если (AnimMontage != nullptr)
168   Вызывает AnimMontage->CompositeSections.Sort(FCompareSections())
171 Вызывает EnsureStartingSection()
173 Вызывает RefreshSectionTimes()
175 Вызывает OnSectionsChanged.ExecuteIfBound()
```

<a id="sym-1067861"></a>

## FAnimModel_AnimMontage::SortSections::FCompareSections::operator ()

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 161 · function

```
bool FAnimModel_AnimMontage::SortSections::FCompareSections::operator ()(const FCompositeSection & A,const FCompositeSection & B) const
```

AST · строки 161–164

```
163 Возвращает A.GetTime() < B.GetTime()
```

<a id="sym-1067862"></a>

## FAnimModel_AnimMontage::EnsureStartingSection

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 178 · function

```
void FAnimModel_AnimMontage::EnsureStartingSection()
```

AST · строки 178–184

```
180 Если (UAnimMontageFactory::EnsureStartingSection(AnimMontage))
182   Вызывает OnMontageModified()
```

<a id="sym-1067863"></a>

## FAnimModel_AnimMontage::RefreshNotifyTriggerOffsets

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 186 · function

```
void FAnimModel_AnimMontage::RefreshNotifyTriggerOffsets()
```

AST · строки 186–207

```
188 Цикл — for(auto Iter = AnimMontage->Notifies.CreateIterator(); Iter; ++Iter)
190   Объявляет — FAnimNotifyEvent& Notify = (*Iter);
193   Объявляет — EAnimEventTriggerOffsets::Type PredictedOffset = AnimMontage->CalculateOffsetForNotify(Notify.GetTime());
194   Вызывает Notify.RefreshTriggerOffset(PredictedOffset)
197   Если (Notify.GetDuration() > 0.0f)
199     Записывает в PredictedOffset значение AnimMontage->CalculateOffsetForNotify(Notify.GetTime() + Notify.GetDuration())
200     Вызывает Notify.RefreshEndTriggerOffset(PredictedOffset)
202   Иначе
204     Записывает в Notify.EndTriggerTimeOffset значение 0.0f
```

<a id="sym-1067864"></a>

## FAnimModel_AnimMontage::ShowSectionInDetailsView

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 209 · function

```
void FAnimModel_AnimMontage::ShowSectionInDetailsView(int32 SectionIndex)
```

AST · строки 209–218

```
211 Объявляет — UEditorCompositeSection *Obj = Cast<UEditorCompositeSection>(ShowInDetailsView(UEditorCompositeSection::StaticClass()));
212 Если ( Obj != nullptr )
214   Вызывает Obj->InitFromAnim(AnimMontage, FOnAnimObjectChange::CreateSP(&MontagePanel->GetAnimMontagePanel().Get(), &SAnimMontagePanel::OnMontageChange))
215   Вызывает Obj->InitSection(SectionIndex)
217 Вызывает RestartPreviewFromSection(SectionIndex)
```

<a id="sym-1067865"></a>

## FAnimModel_AnimMontage::RecalculateSequenceLength

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 220 · function

```
void FAnimModel_AnimMontage::RecalculateSequenceLength()
```

AST · строки 220–249

```
223 Если (AnimMontage)
225   Вызывает AnimMontage->InvalidateRecursiveAsset()
227   Объявляет — const float CurrentCalculatedLength = CalculateSequenceLengthOfEditorObject();
228   Если (!FMath::IsNearlyEqual(CurrentCalculatedLength, AnimMontage->GetPlayLength(), UE_KINDA_SMALL_NUMBER))
230     Вызывает ClampToEndTime(CurrentCalculatedLength)
232     Вызывает RefreshSectionTimes()
234     Вызывает AnimMontage->SetCompositeLength(CurrentCalculatedLength)
237     Вызывает UpdateRange()
239     Объявляет — UAnimPreviewInstance* PreviewInstance = (GetPreviewScene()->GetPreviewMeshComponent()) ? ToRawPtr(GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance) : nullptr;
240     Если (PreviewInstance)
243       Вызывает PreviewInstance->SetPosition(PreviewInstance->GetCurrentTime(), false)
248 Вызывает FAnimModel_AnimSequenceBase::RecalculateSequenceLength()
```

<a id="sym-1067866"></a>

## FAnimModel_AnimMontage::ClampToEndTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 251 · function

```
bool FAnimModel_AnimMontage::ClampToEndTime(float NewEndTime)
```

AST · строки 251–281

```
253 Объявляет — float SequenceLength = AnimMontage->GetPlayLength();
255 Объявляет — bool bClampingNeeded = (SequenceLength > 0.f && NewEndTime < SequenceLength);
256 Если (bClampingNeeded)
258   Цикл — for(int32 i=0; i < AnimMontage->CompositeSections.Num(); i++)
260     Если (AnimMontage->CompositeSections[i].GetTime() > NewEndTime)
262       Объявляет — float CurrentTime = AnimMontage->CompositeSections[i].GetTime();
263       Вызывает AnimMontage->CompositeSections[i].SetTime(NewEndTime)
267   Цикл — for(int32 i=0; i < AnimMontage->Notifies.Num(); i++)
269     Объявляет — FAnimNotifyEvent& Notify = AnimMontage->Notifies[i];
270     Объявляет — float NotifyTime = Notify.GetTime();
272     Если (NotifyTime >= NewEndTime)
274       Вызывает Notify.SetTime(NewEndTime)
275       Записывает в Notify.TriggerTimeOffset значение GetTriggerTimeOffsetForType(AnimMontage->CalculateOffsetForNotify(Notify.GetTime()))
280 Возвращает bClampingNeeded
```

<a id="sym-1067867"></a>

## FAnimModel_AnimMontage::RestartPreviewFromSection

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 283 · function

```
void FAnimModel_AnimMontage::RestartPreviewFromSection(int32 FromSectionIdx)
```

AST · строки 283–292

```
285 Если (UDebugSkelMeshComponent* MeshComponent = GetPreviewScene()->GetPreviewMeshComponent())
287   Если (UAnimPreviewInstance* Preview = MeshComponent->PreviewInstance)
289     Вызывает Preview->MontagePreview_PreviewNormal(FromSectionIdx, Preview->IsPlaying())
```

<a id="sym-1067868"></a>

## FAnimModel_AnimMontage::IsTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 294 · function

```
bool FAnimModel_AnimMontage::IsTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType) const
```

Возвращает результат индексирования TimingElementNodeDisplayFlags значением ElementType. Проверка допустимости индекса внутри оператора [] зависит от типа TimingElementNodeDisplayFlags.

AST · строки 294–297

```
296 Возвращает TimingElementNodeDisplayFlags[ElementType]
```

<a id="sym-1067869"></a>

## FAnimModel_AnimMontage::ToggleTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 299 · function

```
void FAnimModel_AnimMontage::ToggleTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType)
```

AST · строки 299–302

```
301 Записывает в TimingElementNodeDisplayFlags[ElementType] значение !TimingElementNodeDisplayFlags[ElementType]
```

<a id="sym-1067870"></a>

## FAnimModel_AnimMontage::IsSectionTimingDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 304 · function

```
bool FAnimModel_AnimMontage::IsSectionTimingDisplayEnabled() const
```

AST · строки 304–307

```
306 Возвращает bSectionTimingEnabled
```

<a id="sym-1067871"></a>

## FAnimModel_AnimMontage::ToggleSectionTimingDisplay

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 309 · function

```
void FAnimModel_AnimMontage::ToggleSectionTimingDisplay()
```

AST · строки 309–312

```
311 Записывает в bSectionTimingEnabled значение !bSectionTimingEnabled
```

<a id="sym-1067872"></a>

## FAnimModel_AnimMontage::OnDataModelChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.cpp, строка 314 · function

```
void FAnimModel_AnimMontage::OnDataModelChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & PayLoad)
```

AST · строки 314–338

```
316 Вызывает NotifyCollector.Handle(NotifyType)
318 Выбор ветви — switch(NotifyType)
320   Ветка EAnimDataModelNotifyType::CurveAdded
321   Ветка EAnimDataModelNotifyType::CurveRemoved
323     Если (NotifyCollector.IsNotWithinBracket())
325       Вызывает RefreshTracks()
327     Выходит из ближайшего цикла или switch — break;
329   Ветка EAnimDataModelNotifyType::BracketClosed
331     Если (NotifyCollector.IsNotWithinBracket())
333       Вызывает RefreshTracks()
335     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1067873"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 14 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnSectionTimeDragged,int32,float,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSectionTimeDragged,int32,float,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1067874"></a>

## FAnimModel_AnimMontage::FAnimModel_AnimMontage

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 20 · prototype

```
FAnimModel_AnimMontage::FAnimModel_AnimMontage(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList,UAnimMontage * InAnimMontage)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067851)

<a id="sym-1067875"></a>

## FAnimModel_AnimMontage::Initialize

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 23 · prototype

```
void FAnimModel_AnimMontage::Initialize()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067852)

Комментарий исходника

```
FAnimModel interface
```

<a id="sym-1067876"></a>

## FAnimModel_AnimMontage::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 24 · prototype

```
void FAnimModel_AnimMontage::RefreshTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067853)

<a id="sym-1067877"></a>

## FAnimModel_AnimMontage::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 25 · prototype

```
UAnimSequenceBase * FAnimModel_AnimMontage::GetAnimSequenceBase() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067856)

<a id="sym-1067878"></a>

## FAnimModel_AnimMontage::CalculateSequenceLengthOfEditorObject

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 26 · prototype

```
float FAnimModel_AnimMontage::CalculateSequenceLengthOfEditorObject() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067857)

<a id="sym-1067879"></a>

## FAnimModel_AnimMontage::RecalculateSequenceLength

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 27 · prototype

```
void FAnimModel_AnimMontage::RecalculateSequenceLength()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067865)

<a id="sym-1067880"></a>

## FAnimModel_AnimMontage::OnSetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 28 · prototype

```
void FAnimModel_AnimMontage::OnSetEditableTime(int32 TimeIndex,double Time,bool bIsDragging)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067858)

<a id="sym-1067881"></a>

## FAnimModel_AnimMontage::ClampToEndTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 29 · prototype

```
bool FAnimModel_AnimMontage::ClampToEndTime(float NewEndTime)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067866)

<a id="sym-1067882"></a>

## FAnimModel_AnimMontage::RefreshSnapTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 30 · prototype

```
void FAnimModel_AnimMontage::RefreshSnapTimes()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067854)

<a id="sym-1067883"></a>

## FAnimModel_AnimMontage::RefreshSectionTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 33 · prototype

```
void FAnimModel_AnimMontage::RefreshSectionTimes()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067855)

Комментарий исходника

```
Refresh the UI representation of the sections
```

<a id="sym-1067884"></a>

## FAnimModel_AnimMontage::OnMontageModified

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 35 · prototype

```
void FAnimModel_AnimMontage::OnMontageModified()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067859)

<a id="sym-1067885"></a>

## FAnimModel_AnimMontage::SortSections

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 37 · prototype

```
void FAnimModel_AnimMontage::SortSections()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067860)

<a id="sym-1067886"></a>

## FAnimModel_AnimMontage::EnsureStartingSection

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 39 · prototype

```
void FAnimModel_AnimMontage::EnsureStartingSection()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067862)

<a id="sym-1067887"></a>

## FAnimModel_AnimMontage::RefreshNotifyTriggerOffsets

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 41 · prototype

```
void FAnimModel_AnimMontage::RefreshNotifyTriggerOffsets()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067863)

<a id="sym-1067888"></a>

## FAnimModel_AnimMontage::ShowSectionInDetailsView

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 43 · prototype

```
void FAnimModel_AnimMontage::ShowSectionInDetailsView(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067864)

<a id="sym-1067889"></a>

## FAnimModel_AnimMontage::RestartPreviewFromSection

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 45 · prototype

```
void FAnimModel_AnimMontage::RestartPreviewFromSection(int32 FromSectionIdx)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067867)

<a id="sym-1067890"></a>

## FAnimModel_AnimMontage::GetMontagePanel

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 54 · function

```
TSharedPtr<FAnimTimelineTrack_MontagePanel> FAnimModel_AnimMontage::GetMontagePanel() const
```

AST · строки 54–54

```
54 Возвращает MontagePanel
```

<a id="sym-1067891"></a>

## FAnimModel_AnimMontage::IsTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 57 · prototype

```
bool FAnimModel_AnimMontage::IsTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067868)

Комментарий исходника

```
Timing panel display options
```

<a id="sym-1067892"></a>

## FAnimModel_AnimMontage::ToggleTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 58 · prototype

```
void FAnimModel_AnimMontage::ToggleTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067869)

<a id="sym-1067893"></a>

## FAnimModel_AnimMontage::IsSectionTimingDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 61 · prototype

```
bool FAnimModel_AnimMontage::IsSectionTimingDisplayEnabled() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067870)

Комментарий исходника

```
Montage section track timing options
```

<a id="sym-1067894"></a>

## FAnimModel_AnimMontage::ToggleSectionTimingDisplay

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 62 · prototype

```
void FAnimModel_AnimMontage::ToggleSectionTimingDisplay()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067871)

<a id="sym-1067895"></a>

## FAnimModel_AnimMontage::OnDataModelChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimMontage.h, строка 65 · prototype

```
void FAnimModel_AnimMontage::OnDataModelChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & PayLoad)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067872)

<a id="sym-1067896"></a>

## FAnimModel_AnimSequenceBase::FAnimModel_AnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 33 · function

```
FAnimModel_AnimSequenceBase::FAnimModel_AnimSequenceBase(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList,UAnimSequenceBase * InAnimSequenceBase)
```

AST · строки 33–51

```
34 Инициализирует — : FAnimModel(InPreviewScene, InEditableSkeleton, InCommandList) , AnimSequenceBase(InAnimSequenceBase)
37 Вызывает SnapTypes.Add(FAnimModel::FSnapType::Frames.Type, FAnimModel::FSnapType::Frames)
38 Вызывает SnapTypes.Add(FAnimModel::FSnapType::Notifies.Type, FAnimModel::FSnapType::Notifies)
40 Вызывает UpdateRange()
43 Перебор — for(bool& bElementNodeDisplayFlag : NotifiesTimingElementNodeDisplayFlags)
45   Записывает в bElementNodeDisplayFlag значение false
48 Вызывает AnimSequenceBase->RegisterOnNotifyChanged(UAnimSequenceBase::FOnNotifyChanged::CreateRaw(this, &FAnimModel_AnimSequenceBase::RefreshSnapTimes))
50 Вызывает AnimSequenceBase->GetDataModel()->GetModifiedEvent().AddRaw(this, &FAnimModel_AnimSequenceBase::OnDataModelChanged)
```

<a id="sym-1067897"></a>

## FAnimModel_AnimSequenceBase::~FAnimModel_AnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 53 · function

```
FAnimModel_AnimSequenceBase::~FAnimModel_AnimSequenceBase()
```

AST · строки 53–57

```
55 Вызывает AnimSequenceBase->UnregisterOnNotifyChanged(this)
56 Вызывает AnimSequenceBase->GetDataModel()->GetModifiedEvent().RemoveAll(this)
```

<a id="sym-1067898"></a>

## FAnimModel_AnimSequenceBase::Initialize

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 59 · function

```
void FAnimModel_AnimSequenceBase::Initialize()
```

AST · строки 59–162

```
61 Объявляет — TSharedRef<FUICommandList> CommandList = WeakCommandList.Pin().ToSharedRef();
63 Объявляет — const FAnimSequenceTimelineCommands& Commands = FAnimSequenceTimelineCommands::Get();
65 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateLambda([this] { SelectedTracks.Array()[0]->RequestRename(); }), FCanExecuteAction::CreateLambda([this] { return (SelectedTracks.Num() > 0) && (SelectedTracks.Array()[0]->CanRename()); }) )
77 Вызывает CommandList->MapAction( Commands.EditSelectedCurves, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::EditSelectedCurves), FCanExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CanEditSelectedCurves))
82 Вызывает CommandList->MapAction( Commands.CopySelectedCurveNames, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CopySelectedCurveNamesToClipboard))
86 Вызывает CommandList->MapAction( Commands.DisplayFrames, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::SetDisplayFormat, EFrameNumberDisplayFormats::Frames), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsDisplayFormatChecked, EFrameNumberDisplayFormats::Frames))
92 Вызывает CommandList->MapAction( Commands.DisplaySeconds, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::SetDisplayFormat, EFrameNumberDisplayFormats::Seconds), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsDisplayFormatChecked, EFrameNumberDisplayFormats::Seconds))
98 Вызывает CommandList->MapAction( Commands.DisplayPercentage, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::ToggleDisplayPercentage), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsDisplayPercentageChecked))
104 Вызывает CommandList->MapAction( Commands.DisplaySecondaryFormat, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::ToggleDisplaySecondary), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsDisplaySecondaryChecked))
110 Вызывает CommandList->MapAction( Commands.SnapToFrames, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::ToggleSnap, FAnimModel::FSnapType::Frames.Type), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapChecked, FAnimModel::FSnapType::Frames.Type), FIsActionButtonVisible::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapAvailable, FAnimModel::FSnapType::Frames.Type))
117 Вызывает CommandList->MapAction( Commands.SnapToNotifies, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::ToggleSnap, FAnimModel::FSnapType::Notifies.Type), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapChecked, FAnimModel::FSnapType::Notifies.Type), FIsActionButtonVisible::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapAvailable, FAnimModel::FSnapType::Notifies.Type))
124 Вызывает CommandList->MapAction( Commands.SnapToCompositeSegments, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::ToggleSnap, FAnimModel::FSnapType::CompositeSegment.Type), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapChecked, FAnimModel::FSnapType::CompositeSegment.Type), FIsActionButtonVisible::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapAvailable, FAnimModel::FSnapType::CompositeSegment.Type))
131 Вызывает CommandList->MapAction( Commands.SnapToMontageSections, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::ToggleSnap, FAnimModel::FSnapType::MontageSection.Type), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapChecked, FAnimModel::FSnapType::MontageSection.Type), FIsActionButtonVisible::CreateSP(this, &FAnimModel_AnimSequenceBase::IsSnapAvailable, FAnimModel::FSnapType::MontageSection.Type))
138 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CopyToClipboard), FCanExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CanCopyToClipboard))
143 Вызывает CommandList->MapAction( Commands.PasteDataIntoCurve, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::PasteDataFromClipboardToSelectedCurve), FCanExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CanPasteDataFromClipboardToSelectedCurve))
148 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::PasteFromClipboard), FCanExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CanPasteFromClipboard))
153 Вызывает CommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CutToClipboard), FCanExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::CanCutToClipboard))
158 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::RemoveSelectedCurves), FCanExecuteAction::CreateSP(this, &FAnimModel_AnimSequenceBase::AreAnyCurvesSelected))
```

<a id="sym-1067899"></a>

## FAnimModel_AnimSequenceBase::Initialize::__anon126ecab60102

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 68 · function

```
FAnimModel_AnimSequenceBase::Initialize::__anon126ecab60102
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Вызывает SelectedTracks.Array()[0]->RequestRename()
```

<a id="sym-1067900"></a>

## FAnimModel_AnimSequenceBase::Initialize::__anon126ecab60202

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 72 · function

```
FAnimModel_AnimSequenceBase::Initialize::__anon126ecab60202
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Возвращает (SelectedTracks.Num() > 0) && (SelectedTracks.Array()[0]->CanRename())
```

<a id="sym-1067901"></a>

## FAnimModel_AnimSequenceBase::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 165 · function

```
void FAnimModel_AnimSequenceBase::RefreshTracks()
```

AST · строки 165–188

```
167 Вызывает ClearTrackSelection()
170 Вызывает ClearRootTracks()
173 Вызывает RefreshNotifyTracks()
176 Вызывает RefreshCurveTracks()
179 Вызывает RefreshAttributeTracks()
182 Вызывает RefreshSnapTimes()
185 Вызывает OnTracksChangedDelegate.Broadcast()
187 Вызывает UpdateRange()
```

<a id="sym-1067902"></a>

## FAnimModel_AnimSequenceBase::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 190 · function

```
UAnimSequenceBase * FAnimModel_AnimSequenceBase::GetAnimSequenceBase() const
```

AST · строки 190–193

```
192 Возвращает AnimSequenceBase
```

<a id="sym-1067903"></a>

## FAnimModel_AnimSequenceBase::RefreshNotifyTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 195 · function

```
void FAnimModel_AnimSequenceBase::RefreshNotifyTracks()
```

AST · строки 195–213

```
197 Если (!NotifyRoot.IsValid())
200   Записывает в NotifyRoot значение MakeShared<FAnimTimelineTrack_Notifies>(SharedThis(this))
203 Вызывает NotifyRoot->ClearChildren()
204 Вызывает AddRootTrack(NotifyRoot.ToSharedRef())
206 Если (!NotifyPanel.IsValid())
208   Записывает в NotifyPanel значение MakeShared<FAnimTimelineTrack_NotifiesPanel>(SharedThis(this))
209   Вызывает NotifyRoot->SetAnimNotifyPanel(NotifyPanel.ToSharedRef())
212 Вызывает NotifyRoot->AddChild(NotifyPanel.ToSharedRef())
```

<a id="sym-1067904"></a>

## FAnimModel_AnimSequenceBase::RefreshCurveTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 215 · function

```
void FAnimModel_AnimSequenceBase::RefreshCurveTracks()
```

AST · строки 215–300

```
217 Если (!CurveRoot.IsValid())
220   Записывает в CurveRoot значение MakeShared<FAnimTimelineTrack_Curves>(SharedThis(this))
223 Вызывает CurveRoot->ClearChildren()
224 Вызывает AddRootTrack(CurveRoot.ToSharedRef())
227 Объявляет — const FAnimationCurveData& AnimationModelCurveData = AnimSequenceBase->GetDataModel()->GetCurveData();
228 Объявляет — const UPersonaOptions* PersonaOptions = GetDefault<UPersonaOptions>();
229 Если (!PersonaOptions || !PersonaOptions->bUseTreeViewForAnimationCurves)
231   Перебор — for (const FFloatCurve& FloatCurve : AnimationModelCurveData.FloatCurves)
233     Вызывает CurveRoot->AddChild(MakeShared<FAnimTimelineTrack_FloatCurve>(&FloatCurve, SharedThis(this)))
236 Иначе
238   Вызывает FAnimTimelineTrack_CompoundCurve::AddGroupedCurveTracks(AnimationModelCurveData.FloatCurves, *CurveRoot, SharedThis(this), PersonaOptions->AnimationCurveGroupingDelimiters)
241 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimSequenceBase);
242 Если (AnimSequence)
244   Если (!AdditiveRoot.IsValid())
247     Записывает в AdditiveRoot значение MakeShared<FAnimTimelineTrack>(LOCTEXT("AdditiveLayerTrackList_Title", "Additive Layer Tracks"), LOCTEXT("AdditiveLayerTrackList_Tooltip", "Additive modifications to bone transforms"), SharedThis(this), true)
250   Вызывает AdditiveRoot->ClearChildren()
251   Вызывает AddRootTrack(AdditiveRoot.ToSharedRef())
254   Перебор — for(const FTransformCurve& TransformCurve : AnimationModelCurveData.TransformCurves)
256     Объявляет — TSharedRef<FAnimTimelineTrack_TransformCurve> TransformCurveTrack = MakeShared<FAnimTimelineTrack_TransformCurve>(&TransformCurve, SharedThis(this));
257     Вызывает TransformCurveTrack->SetExpanded(false)
258     Вызывает AdditiveRoot->AddChild(TransformCurveTrack)
260     Объявляет — FText TransformName = FText::FromName(TransformCurve.GetName());
261     Объявляет — FLinearColor TransformColor = TransformCurve.GetColor();
262     Объявляет — FLinearColor XColor = FLinearColor::Red;
263     Объявляет — FLinearColor YColor = FLinearColor::Green;
264     Объявляет — FLinearColor ZColor = FLinearColor::Blue;
265     Объявляет — FText XName = LOCTEXT("VectorXTrackName", "X");
266     Объявляет — FText YName = LOCTEXT("VectorYTrackName", "Y");
267     Объявляет — FText ZName = LOCTEXT("VectorZTrackName", "Z");
269     Объявляет — FText VectorFormat = LOCTEXT("TransformVectorFormat", "{0}.{1}");
270     Объявляет — FText TranslationName = LOCTEXT("TransformTranslationTrackName", "Translation");
271     Объявляет — TSharedRef<FAnimTimelineTrack_VectorCurve> TranslationCurveTrack = MakeShared<FAnimTimelineTrack_VectorCurve>(&TransformCurve.TranslationCurve, TransformCurve.GetName(), 0, ERawCurveTrackTypes::RCT_Transform, TranslationName, FText::Format(VectorFormat, TransformName, TranslationName), TransformColor, SharedThis(this));
272     Вызывает TranslationCurveTrack->SetExpanded(false)
273     Вызывает TransformCurveTrack->AddChild(TranslationCurveTrack)
275     Объявляет — FText ComponentFormat = LOCTEXT("TransformComponentFormat", "{0}.{1}.{2}");
276     Вызывает TranslationCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.TranslationCurve.FloatCurves[0], TransformCurve.GetName(), 0, ERawCurveTrackTypes::RCT_Transform, XName, FText::Format(ComponentFormat, TransformName, TranslationName, XName), XColor, XColor, SharedThis(this)))
277     Вызывает TranslationCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.TranslationCurve.FloatCurves[1], TransformCurve.GetName(), 1, ERawCurveTrackTypes::RCT_Transform, YName, FText::Format(ComponentFormat, TransformName, TranslationName, YName), YColor, YColor, SharedThis(this)))
278     Вызывает TranslationCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.TranslationCurve.FloatCurves[2], TransformCurve.GetName(), 2, ERawCurveTrackTypes::RCT_Transform, ZName, FText::Format(ComponentFormat, TransformName, TranslationName, ZName), ZColor, ZColor, SharedThis(this)))
280     Объявляет — FText RollName = LOCTEXT("RotationRollTrackName", "Roll");
281     Объявляет — FText PitchName = LOCTEXT("RotationPitchTrackName", "Pitch");
282     Объявляет — FText YawName = LOCTEXT("RotationYawTrackName", "Yaw");
283     Объявляет — FText RotationName = LOCTEXT("TransformRotationTrackName", "Rotation");
284     Объявляет — TSharedRef<FAnimTimelineTrack_VectorCurve> RotationCurveTrack = MakeShared<FAnimTimelineTrack_VectorCurve>(&TransformCurve.RotationCurve, TransformCurve.GetName(), 3, ERawCurveTrackTypes::RCT_Transform, RotationName, FText::Format(VectorFormat, TransformName, RotationName), TransformColor, SharedThis(this));
285     Вызывает RotationCurveTrack->SetExpanded(false)
286     Вызывает TransformCurveTrack->AddChild(RotationCurveTrack)
287     Вызывает RotationCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.RotationCurve.FloatCurves[0], TransformCurve.GetName(), 3, ERawCurveTrackTypes::RCT_Transform, RollName, FText::Format(ComponentFormat, TransformName, RotationName, RollName), XColor, XColor, SharedThis(this)))
288     Вызывает RotationCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.RotationCurve.FloatCurves[1], TransformCurve.GetName(), 4, ERawCurveTrackTypes::RCT_Transform, PitchName, FText::Format(ComponentFormat, TransformName, RotationName, PitchName), YColor, YColor, SharedThis(this)))
289     Вызывает RotationCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.RotationCurve.FloatCurves[2], TransformCurve.GetName(), 5, ERawCurveTrackTypes::RCT_Transform, YawName, FText::Format(ComponentFormat, TransformName, RotationName, YawName), ZColor, ZColor, SharedThis(this)))
291     Объявляет — FText ScaleName = LOCTEXT("TransformScaleTrackName", "Scale");
292     Объявляет — TSharedRef<FAnimTimelineTrack_VectorCurve> ScaleCurveTrack = MakeShared<FAnimTimelineTrack_VectorCurve>(&TransformCurve.ScaleCurve, TransformCurve.GetName(), 6, ERawCurveTrackTypes::RCT_Transform, ScaleName, FText::Format(VectorFormat, TransformName, ScaleName), TransformColor, SharedThis(this));
293     Вызывает ScaleCurveTrack->SetExpanded(false)
294     Вызывает TransformCurveTrack->AddChild(ScaleCurveTrack)
295     Вызывает ScaleCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.ScaleCurve.FloatCurves[0], TransformCurve.GetName(), 6, ERawCurveTrackTypes::RCT_Transform, XName, FText::Format(ComponentFormat, TransformName, ScaleName, XName), XColor, XColor, SharedThis(this)))
296     Вызывает ScaleCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.ScaleCurve.FloatCurves[1], TransformCurve.GetName(), 7, ERawCurveTrackTypes::RCT_Transform, YName, FText::Format(ComponentFormat, TransformName, ScaleName, YName), YColor, YColor, SharedThis(this)))
297     Вызывает ScaleCurveTrack->AddChild(MakeShared<FAnimTimelineTrack_Curve>(&TransformCurve.ScaleCurve.FloatCurves[2], TransformCurve.GetName(), 8, ERawCurveTrackTypes::RCT_Transform, ZName, FText::Format(ComponentFormat, TransformName, ScaleName, ZName), ZColor, ZColor, SharedThis(this)))
```

<a id="sym-1067905"></a>

## FAnimModel_AnimSequenceBase::RefreshAttributeTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 302 · function

```
void FAnimModel_AnimSequenceBase::RefreshAttributeTracks()
```

AST · строки 302–343

```
304 Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimSequenceBase))
306   Если (!AttributesRoot.IsValid())
309     Записывает в AttributesRoot значение MakeShared<FAnimTimelineTrack_Attributes>(SharedThis(this))
312   Вызывает AttributesRoot->ClearChildren()
313   Вызывает AddRootTrack(AttributesRoot.ToSharedRef())
315   Объявляет — TMap<FName, TSharedPtr<FAnimTimelineTrack_PerBoneAttributes>> BoneTracks;
319   Перебор — for (const FAnimatedBoneAttribute& BoneAttribute : AnimSequence->GetDataModel()->GetAttributes())
321     Объявляет — TSharedPtr<FAnimTimelineTrack_PerBoneAttributes> BoneTrack = nullptr;
323     Если (BoneTracks.Contains(BoneAttribute.Identifier.GetBoneName()))
325       Записывает в BoneTrack значение BoneTracks.FindChecked(BoneAttribute.Identifier.GetBoneName())
327     Иначе
329       Объявляет — TSharedRef<FAnimTimelineTrack_PerBoneAttributes> BoneTrackRef = MakeShared<FAnimTimelineTrack_PerBoneAttributes>(BoneAttribute.Identifier.GetBoneName(), SharedThis(this));
330       Вызывает AttributesRoot->AddChild(BoneTrackRef)
332       Вызывает BoneTracks.Add(BoneAttribute.Identifier.GetBoneName(), BoneTrackRef)
334       Записывает в BoneTrack значение BoneTrackRef
336       Вызывает BoneTrackRef->SetExpanded(false)
339     Объявляет — TSharedRef<FAnimTimelineTrack_Attribute> AttributeTrack = MakeShared<FAnimTimelineTrack_Attribute>(BoneAttribute, SharedThis(this));
340     Вызывает BoneTrack->AddChild(AttributeTrack)
```

<a id="sym-1067906"></a>

## FAnimModel_AnimSequenceBase::OnDataModelChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 345 · function

```
void FAnimModel_AnimSequenceBase::OnDataModelChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & PayLoad)
```

AST · строки 345–378

```
347 Вызывает NotifyCollector.Handle(NotifyType)
349 Выбор ветви — switch(NotifyType)
351   Ветка EAnimDataModelNotifyType::CurveAdded
352   Ветка EAnimDataModelNotifyType::CurveChanged
353   Ветка EAnimDataModelNotifyType::CurveRemoved
354   Ветка EAnimDataModelNotifyType::TrackAdded
355   Ветка EAnimDataModelNotifyType::TrackChanged
356   Ветка EAnimDataModelNotifyType::TrackRemoved
357   Ветка EAnimDataModelNotifyType::AttributeAdded
358   Ветка EAnimDataModelNotifyType::AttributeChanged
359   Ветка EAnimDataModelNotifyType::AttributeRemoved
360   Ветка EAnimDataModelNotifyType::SequenceLengthChanged
361   Ветка EAnimDataModelNotifyType::FrameRateChanged
363     Если (NotifyCollector.IsNotWithinBracket())
365       Вызывает RefreshTracks()
367     Выходит из ближайшего цикла или switch — break;
369   Ветка EAnimDataModelNotifyType::BracketClosed
371     Если (NotifyCollector.IsNotWithinBracket())
373       Вызывает RefreshTracks()
375     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1067907"></a>

## FAnimModel_AnimSequenceBase::EditSelectedCurves

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 380 · function

```
void FAnimModel_AnimSequenceBase::EditSelectedCurves()
```

AST · строки 380–411

```
382 Объявляет — TArray<IAnimationEditor::FCurveEditInfo> EditCurveInfo;
383 Перебор — for(TSharedRef<FAnimTimelineTrack>& SelectedTrack : SelectedTracks)
385   Если (SelectedTrack->IsA<FAnimTimelineTrack_Curve>())
387     Объявляет — TSharedRef<FAnimTimelineTrack_Curve> CurveTrack = StaticCastSharedRef<FAnimTimelineTrack_Curve>(SelectedTrack);
388     Объявляет — const TArray<const FRichCurve*>& Curves = CurveTrack->GetCurves();
389     Объявляет — int32 NumCurves = Curves.Num();
390     Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
392       Если (CurveTrack->CanEditCurve(CurveIndex))
394         Объявляет — FText FullName = CurveTrack->GetFullCurveName(CurveIndex);
395         Объявляет — FLinearColor Color = CurveTrack->GetCurveColor(CurveIndex);
396         Объявляет — FName Name;
397         Объявляет — ERawCurveTrackTypes Type;
398         Объявляет — int32 EditCurveIndex;
399         Вызывает CurveTrack->GetCurveEditInfo(CurveIndex, Name, Type, EditCurveIndex)
400         Объявляет — FSimpleDelegate OnCurveChanged = FSimpleDelegate::CreateSP(&CurveTrack.Get(), &FAnimTimelineTrack_Curve::HandleCurveChanged);
401         Вызывает EditCurveInfo.AddUnique(IAnimationEditor::FCurveEditInfo(FullName, Color, Name, Type, EditCurveIndex, OnCurveChanged))
407 Если (EditCurveInfo.Num() > 0)
409   Вызывает OnEditCurves.ExecuteIfBound(AnimSequenceBase, EditCurveInfo, nullptr)
```

<a id="sym-1067908"></a>

## FAnimModel_AnimSequenceBase::CanEditSelectedCurves

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 413 · function

```
bool FAnimModel_AnimSequenceBase::CanEditSelectedCurves() const
```

AST · строки 413–432

```
415 Перебор — for(const TSharedRef<FAnimTimelineTrack>& SelectedTrack : SelectedTracks)
417   Если (SelectedTrack->IsA<FAnimTimelineTrack_Curve>())
419     Объявляет — TSharedRef<FAnimTimelineTrack_Curve> CurveTrack = StaticCastSharedRef<FAnimTimelineTrack_Curve>(SelectedTrack);
420     Объявляет — const TArray<const FRichCurve*>& Curves = CurveTrack->GetCurves();
421     Цикл — for(int32 CurveIndex = 0; CurveIndex < Curves.Num(); ++CurveIndex)
423       Если (CurveTrack->CanEditCurve(CurveIndex))
425         Возвращает true
431 Возвращает false
```

<a id="sym-1067909"></a>

## FAnimModel_AnimSequenceBase::RemoveSelectedCurves

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 434 · function

```
void FAnimModel_AnimSequenceBase::RemoveSelectedCurves()
```

AST · строки 434–496

```
436 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
437 Вызывает Controller.OpenBracket(LOCTEXT("CurvePanel_RemoveCurves", "Remove Curves"))
439 Объявляет — bool bDeletedCurve = false;
441 Перебор — for(TSharedRef<FAnimTimelineTrack>& SelectedTrack : SelectedTracks)
443   Если (SelectedTrack->IsA<FAnimTimelineTrack_FloatCurve>())
445     Объявляет — TSharedRef<FAnimTimelineTrack_FloatCurve> FloatCurveTrack = StaticCastSharedRef<FAnimTimelineTrack_FloatCurve>(SelectedTrack);
446     Объявляет — FName CurveName = FloatCurveTrack->GetFName();
448     Объявляет — const FAnimationCurveIdentifier FloatCurveId(CurveName, ERawCurveTrackTypes::RCT_Float);
449     Если (AnimSequenceBase->GetDataModel()->FindCurve(FloatCurveId))
451       Вызывает Controller.RemoveCurve(FloatCurveId)
452       Записывает в bDeletedCurve значение true
455   Иначе
455     Если (SelectedTrack->IsA<FAnimTimelineTrack_TransformCurve>())
457       Объявляет — TSharedRef<FAnimTimelineTrack_TransformCurve> TransformCurveTrack = StaticCastSharedRef<FAnimTimelineTrack_TransformCurve>(SelectedTrack);
458       Объявляет — FName CurveName = TransformCurveTrack->GetFName();
460       Объявляет — const FAnimationCurveIdentifier TransformCurveId(CurveName, ERawCurveTrackTypes::RCT_Transform);
461       Если (AnimSequenceBase->GetDataModel()->FindTransformCurve(TransformCurveId))
463         Вызывает Controller.RemoveCurve(TransformCurveId)
464         Записывает в bDeletedCurve значение true
467     Иначе
467       Если (SelectedTrack->IsA<FAnimTimelineTrack_CompoundCurve>())
470         Объявляет — TSharedRef<FAnimTimelineTrack_CompoundCurve> CurveTrack = StaticCastSharedRef<FAnimTimelineTrack_CompoundCurve>(SelectedTrack);
473         Перебор — for (const FName TrackCurveName : CurveTrack->GetCurveNames())
475           Объявляет — const FAnimationCurveIdentifier CurveId(TrackCurveName, ERawCurveTrackTypes::RCT_Float);
476           Если (AnimSequenceBase->GetDataModel()->FindCurve(CurveId))
478             Вызывает Controller.RemoveCurve(CurveId)
479             Записывает в bDeletedCurve значение true
485 Вызывает Controller.CloseBracket()
487 Если (bDeletedCurve)
489   Вызывает AnimSequenceBase->PostEditChange()
491   Если (GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance != nullptr)
493     Вызывает GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->RefreshCurveBoneControllers()
```

<a id="sym-1067910"></a>

## FAnimModel_AnimSequenceBase::CopySelectedCurveNamesToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 499 · function

```
void FAnimModel_AnimSequenceBase::CopySelectedCurveNamesToClipboard()
```

AST · строки 499–520

```
501 Объявляет — TArray<FString> TrackNames;
502 Перебор — for(TSharedRef<FAnimTimelineTrack>& SelectedTrack : SelectedTracks)
504   Если (SelectedTrack->IsA<FAnimTimelineTrack_FloatCurve>())
506     Объявляет — TSharedRef<FAnimTimelineTrack_FloatCurve> FloatCurveTrack = StaticCastSharedRef<FAnimTimelineTrack_FloatCurve>(SelectedTrack);
507     Вызывает TrackNames.Add(FloatCurveTrack->GetFName().ToString())
509   Иначе
509     Если (SelectedTrack->IsA<FAnimTimelineTrack_TransformCurve>())
511       Объявляет — TSharedRef<FAnimTimelineTrack_TransformCurve> TransformCurveTrack = StaticCastSharedRef<FAnimTimelineTrack_TransformCurve>(SelectedTrack);
512       Вызывает TrackNames.Add(TransformCurveTrack->GetFName().ToString())
516 Если (!TrackNames.IsEmpty())
518   Вызывает FPlatformApplicationMisc::ClipboardCopy(*FString::Join(TrackNames, TEXT("\n")))
```

<a id="sym-1067911"></a>

## FAnimModel_AnimSequenceBase::SetDisplayFormat

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 523 · function

```
void FAnimModel_AnimSequenceBase::SetDisplayFormat(EFrameNumberDisplayFormats InFormat)
```

AST · строки 523–526

```
525 Записывает в GetMutableDefault<UPersonaOptions>()->TimelineDisplayFormat значение InFormat
```

<a id="sym-1067912"></a>

## FAnimModel_AnimSequenceBase::IsDisplayFormatChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 528 · function

```
bool FAnimModel_AnimSequenceBase::IsDisplayFormatChecked(EFrameNumberDisplayFormats InFormat) const
```

AST · строки 528–531

```
530 Возвращает GetDefault<UPersonaOptions>()->TimelineDisplayFormat == InFormat
```

<a id="sym-1067913"></a>

## FAnimModel_AnimSequenceBase::ToggleDisplayPercentage

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 533 · function

```
void FAnimModel_AnimSequenceBase::ToggleDisplayPercentage()
```

AST · строки 533–536

```
535 Записывает в GetMutableDefault<UPersonaOptions>()->bTimelineDisplayPercentage значение !GetDefault<UPersonaOptions>()->bTimelineDisplayPercentage
```

<a id="sym-1067914"></a>

## FAnimModel_AnimSequenceBase::IsDisplayPercentageChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 538 · function

```
bool FAnimModel_AnimSequenceBase::IsDisplayPercentageChecked() const
```

AST · строки 538–541

```
540 Возвращает GetDefault<UPersonaOptions>()->bTimelineDisplayPercentage
```

<a id="sym-1067915"></a>

## FAnimModel_AnimSequenceBase::ToggleDisplaySecondary

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 543 · function

```
void FAnimModel_AnimSequenceBase::ToggleDisplaySecondary()
```

AST · строки 543–546

```
545 Записывает в GetMutableDefault<UPersonaOptions>()->bTimelineDisplayFormatSecondary значение !GetDefault<UPersonaOptions>()->bTimelineDisplayFormatSecondary
```

<a id="sym-1067916"></a>

## FAnimModel_AnimSequenceBase::IsDisplaySecondaryChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 548 · function

```
bool FAnimModel_AnimSequenceBase::IsDisplaySecondaryChecked() const
```

AST · строки 548–551

```
550 Возвращает GetDefault<UPersonaOptions>()->bTimelineDisplayFormatSecondary
```

<a id="sym-1067917"></a>

## FAnimModel_AnimSequenceBase::AreAnyCurvesSelected

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 553 · function

```
bool FAnimModel_AnimSequenceBase::AreAnyCurvesSelected() const
```

AST · строки 553–567

```
555 Если (!SelectedTracks.IsEmpty())
557   Перебор — for (const TSharedRef<FAnimTimelineTrack>& SelectedTrack : SelectedTracks)
559     Если (SelectedTrack->IsA<FAnimTimelineTrack_Curve>())
561       Возвращает true
566 Возвращает false
```

<a id="sym-1067918"></a>

## FAnimModel_AnimSequenceBase::CopyToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 569 · function

```
void FAnimModel_AnimSequenceBase::CopyToClipboard() const
```

AST · строки 569–583

```
571 Если (!SelectedTracks.IsEmpty())
573   Если (UAnimTimelineClipboardContent * ClipboardContent = UAnimTimelineClipboardContent::Create())
575     Вызывает FAnimTimelineClipboardUtilities::CopySelectedTracksToClipboard(SelectedTracks, ClipboardContent)
576     Вызывает FAnimTimelineClipboardUtilities::CopyContentToClipboard(ClipboardContent)
578   Иначе
580     Вызывает UE_LOGF(LogAnimation, Warning, "Failed to get create valid clipboard object for Animation Timeline while attempting to copy data")
```

<a id="sym-1067919"></a>

## FAnimModel_AnimSequenceBase::CanCopyToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 585 · function

```
bool FAnimModel_AnimSequenceBase::CanCopyToClipboard()
```

AST · строки 585–603

```
587 Если (!SelectedTracks.IsEmpty())
589   Перебор — for (const TSharedRef<FAnimTimelineTrack> & Track : SelectedTracks)
591     Если (!Track->SupportsCopy())
593       Возвращает false
597 Иначе
599   Возвращает false
602 Возвращает true
```

<a id="sym-1067920"></a>

## FAnimModel_AnimSequenceBase::PasteDataFromClipboardToSelectedCurve

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 605 · function

```
void FAnimModel_AnimSequenceBase::PasteDataFromClipboardToSelectedCurve()
```

AST · строки 605–618

```
607 Если (const UAnimTimelineClipboardContent* ClipboardContent = FAnimTimelineClipboardUtilities::GetContentFromClipboard())
609   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AnimSequenceBase_PasteCurveData", "Paste Data To Selected Curve"));
612   Вызывает FAnimTimelineClipboardUtilities::OverwriteSelectedCurveDataFromClipboard(ClipboardContent, SelectedTracks, AnimSequenceBase)
614 Иначе
616   Вызывает UE_LOGF(LogAnimation, Warning, "Failed to get valid clipboard for Animation Timeline while attempting to paste data")
```

<a id="sym-1067921"></a>

## FAnimModel_AnimSequenceBase::CanPasteDataFromClipboardToSelectedCurve

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 620 · function

```
bool FAnimModel_AnimSequenceBase::CanPasteDataFromClipboardToSelectedCurve()
```

Возвращает результат FAnimTimelineClipboardUtilities::CanOverwriteSelectedCurveDataFromClipboard с аргументами SelectedTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает FAnimTimelineClipboardUtilities::CanOverwriteSelectedCurveDataFromClipboard(SelectedTracks)
```

<a id="sym-1067922"></a>

## FAnimModel_AnimSequenceBase::PasteFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 625 · function

```
void FAnimModel_AnimSequenceBase::PasteFromClipboard()
```

AST · строки 625–637

```
627 Если (const UAnimTimelineClipboardContent* ClipboardContent = FAnimTimelineClipboardUtilities::GetContentFromClipboard())
629   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AnimSequenceBase_PasteCurves", "Paste"));
631   Вызывает FAnimTimelineClipboardUtilities::OverwriteOrAddCurvesFromClipboardContent(ClipboardContent, AnimSequenceBase)
633 Иначе
635   Вызывает UE_LOGF(LogAnimation, Warning, "Failed to get valid clipboard for Animation Timeline while attempting to paste data")
```

<a id="sym-1067923"></a>

## FAnimModel_AnimSequenceBase::CanPasteFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 639 · function

```
bool FAnimModel_AnimSequenceBase::CanPasteFromClipboard()
```

AST · строки 639–643

```
641 Объявляет — const UAnimTimelineClipboardContent* ClipboardContent = FAnimTimelineClipboardUtilities::GetContentFromClipboard();
642 Возвращает ClipboardContent && !ClipboardContent->IsEmpty()
```

<a id="sym-1067924"></a>

## FAnimModel_AnimSequenceBase::CutToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 645 · function

```
void FAnimModel_AnimSequenceBase::CutToClipboard()
```

AST · строки 645–651

```
647 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AnimSequenceBase_CutCurveSelection", "Cut Selection"));
649 Вызывает CopyToClipboard()
650 Вызывает RemoveSelectedCurves()
```

<a id="sym-1067925"></a>

## FAnimModel_AnimSequenceBase::CanCutToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 653 · function

```
bool FAnimModel_AnimSequenceBase::CanCutToClipboard()
```

Возвращает результат CanCopyToClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает CanCopyToClipboard()
```

<a id="sym-1067926"></a>

## FAnimModel_AnimSequenceBase::UpdateRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 658 · function

```
void FAnimModel_AnimSequenceBase::UpdateRange()
```

AST · строки 658–670

```
660 Объявляет — FAnimatedRange OldPlaybackRange = PlaybackRange;
663 Записывает в PlaybackRange значение FAnimatedRange(0.0, (double)AnimSequenceBase->GetPlayLength())
665 Если (OldPlaybackRange != PlaybackRange)
668   Вызывает SetViewRange(PlaybackRange)
```

<a id="sym-1067927"></a>

## FAnimModel_AnimSequenceBase::IsNotifiesTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 672 · function

```
bool FAnimModel_AnimSequenceBase::IsNotifiesTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType) const
```

Возвращает результат индексирования NotifiesTimingElementNodeDisplayFlags значением ElementType. Проверка допустимости индекса внутри оператора [] зависит от типа NotifiesTimingElementNodeDisplayFlags.

AST · строки 672–675

```
674 Возвращает NotifiesTimingElementNodeDisplayFlags[ElementType]
```

<a id="sym-1067928"></a>

## FAnimModel_AnimSequenceBase::ToggleNotifiesTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 677 · function

```
void FAnimModel_AnimSequenceBase::ToggleNotifiesTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType)
```

AST · строки 677–680

```
679 Записывает в NotifiesTimingElementNodeDisplayFlags[ElementType] значение !NotifiesTimingElementNodeDisplayFlags[ElementType]
```

<a id="sym-1067929"></a>

## FAnimModel_AnimSequenceBase::ClampToEndTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 682 · function

```
bool FAnimModel_AnimSequenceBase::ClampToEndTime(float NewEndTime)
```

AST · строки 682–689

```
684 Объявляет — float SequenceLength = AnimSequenceBase->GetPlayLength();
688 Возвращает (SequenceLength > 0.f && NewEndTime < SequenceLength)
```

<a id="sym-1067930"></a>

## FAnimModel_AnimSequenceBase::RefreshSnapTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.cpp, строка 691 · function

```
void FAnimModel_AnimSequenceBase::RefreshSnapTimes()
```

AST · строки 691–702

```
693 Вызывает SnapTimes.Reset()
694 Перебор — for(const FAnimNotifyEvent& Notify : AnimSequenceBase->Notifies)
696   Вызывает SnapTimes.Emplace(FSnapType::Notifies.Type, (double)Notify.GetTime())
697   Если (Notify.NotifyStateClass != nullptr)
699     Вызывает SnapTimes.Emplace(FSnapType::Notifies.Type, (double)(Notify.GetTime() + Notify.GetDuration()))
```

<a id="sym-1067931"></a>

## FAnimModel_AnimSequenceBase::FAnimModel_AnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 24 · prototype

```
FAnimModel_AnimSequenceBase::FAnimModel_AnimSequenceBase(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList,UAnimSequenceBase * InAnimSequenceBase)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067896)

<a id="sym-1067932"></a>

## FAnimModel_AnimSequenceBase::~FAnimModel_AnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 26 · prototype

```
FAnimModel_AnimSequenceBase::~FAnimModel_AnimSequenceBase()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067897)

<a id="sym-1067933"></a>

## FAnimModel_AnimSequenceBase::RefreshTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 29 · prototype

```
void FAnimModel_AnimSequenceBase::RefreshTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067901)

Комментарий исходника

```
FAnimModel interface
```

<a id="sym-1067934"></a>

## FAnimModel_AnimSequenceBase::GetAnimSequenceBase

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 30 · prototype

```
UAnimSequenceBase * FAnimModel_AnimSequenceBase::GetAnimSequenceBase() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067902)

<a id="sym-1067935"></a>

## FAnimModel_AnimSequenceBase::Initialize

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 31 · prototype

```
void FAnimModel_AnimSequenceBase::Initialize()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067898)

<a id="sym-1067936"></a>

## FAnimModel_AnimSequenceBase::UpdateRange

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 32 · prototype

```
void FAnimModel_AnimSequenceBase::UpdateRange()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067926)

<a id="sym-1067937"></a>

## FAnimModel_AnimSequenceBase::GetNotifyRoot

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 34 · function

```
const TSharedPtr<FAnimTimelineTrack_Notifies> & FAnimModel_AnimSequenceBase::GetNotifyRoot() const
```

Границы Ctags · строки 34–34

```
34 Возвращает NotifyRoot
```

<a id="sym-1067938"></a>

## FAnimModel_AnimSequenceBase::IsNotifiesTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 40 · prototype

```
bool FAnimModel_AnimSequenceBase::IsNotifiesTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067927)

Комментарий исходника

```
Notify track timing options
```

<a id="sym-1067939"></a>

## FAnimModel_AnimSequenceBase::ToggleNotifiesTimingElementDisplayEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 41 · prototype

```
void FAnimModel_AnimSequenceBase::ToggleNotifiesTimingElementDisplayEnabled(ENotifyTimingElementType::Type ElementType)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067928)

<a id="sym-1067940"></a>

## FAnimModel_AnimSequenceBase::ClampToEndTime

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 47 · prototype

```
bool FAnimModel_AnimSequenceBase::ClampToEndTime(float NewEndTime)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067929)

Комментарий исходника

```
Clamps the sequence to the specified length 
@return		Whether clamping was/is necessary
```

<a id="sym-1067941"></a>

## FAnimModel_AnimSequenceBase::RefreshSnapTimes

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 50 · prototype

```
void FAnimModel_AnimSequenceBase::RefreshSnapTimes()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067930)

Комментарий исходника

```
Refresh any simple snap times
```

<a id="sym-1067942"></a>

## FAnimModel_AnimSequenceBase::RefreshNotifyTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 54 · prototype

```
void FAnimModel_AnimSequenceBase::RefreshNotifyTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067903)

Комментарий исходника

```
Refresh notify tracks
```

<a id="sym-1067943"></a>

## FAnimModel_AnimSequenceBase::RefreshCurveTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 57 · prototype

```
void FAnimModel_AnimSequenceBase::RefreshCurveTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067904)

Комментарий исходника

```
Refresh curve tracks
```

<a id="sym-1067944"></a>

## FAnimModel_AnimSequenceBase::RefreshAttributeTracks

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 60 · prototype

```
void FAnimModel_AnimSequenceBase::RefreshAttributeTracks()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067905)

Комментарий исходника

```
Refresh attribute tracks
```

<a id="sym-1067945"></a>

## FAnimModel_AnimSequenceBase::OnDataModelChanged

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 63 · prototype

```
void FAnimModel_AnimSequenceBase::OnDataModelChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & PayLoad)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067906)

Комментарий исходника

```
Callback for any change made to the IAnimationDataModel embedded in the AnimSequenceBase instance this represents
```

<a id="sym-1067946"></a>

## FAnimModel_AnimSequenceBase::EditSelectedCurves

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 67 · prototype

```
void FAnimModel_AnimSequenceBase::EditSelectedCurves()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067907)

Комментарий исходника

```
UI handlers
```

<a id="sym-1067947"></a>

## FAnimModel_AnimSequenceBase::CanEditSelectedCurves

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 68 · prototype

```
bool FAnimModel_AnimSequenceBase::CanEditSelectedCurves() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067908)

<a id="sym-1067948"></a>

## FAnimModel_AnimSequenceBase::RemoveSelectedCurves

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 69 · prototype

```
void FAnimModel_AnimSequenceBase::RemoveSelectedCurves()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067909)

<a id="sym-1067949"></a>

## FAnimModel_AnimSequenceBase::CopySelectedCurveNamesToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 70 · prototype

```
void FAnimModel_AnimSequenceBase::CopySelectedCurveNamesToClipboard()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067910)

<a id="sym-1067950"></a>

## FAnimModel_AnimSequenceBase::SetDisplayFormat

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 71 · prototype

```
void FAnimModel_AnimSequenceBase::SetDisplayFormat(EFrameNumberDisplayFormats InFormat)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067911)

<a id="sym-1067951"></a>

## FAnimModel_AnimSequenceBase::IsDisplayFormatChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 72 · prototype

```
bool FAnimModel_AnimSequenceBase::IsDisplayFormatChecked(EFrameNumberDisplayFormats InFormat) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067912)

<a id="sym-1067952"></a>

## FAnimModel_AnimSequenceBase::ToggleDisplayPercentage

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 73 · prototype

```
void FAnimModel_AnimSequenceBase::ToggleDisplayPercentage()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067913)

<a id="sym-1067953"></a>

## FAnimModel_AnimSequenceBase::IsDisplayPercentageChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 74 · prototype

```
bool FAnimModel_AnimSequenceBase::IsDisplayPercentageChecked() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067914)

<a id="sym-1067954"></a>

## FAnimModel_AnimSequenceBase::ToggleDisplaySecondary

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 75 · prototype

```
void FAnimModel_AnimSequenceBase::ToggleDisplaySecondary()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067915)

<a id="sym-1067955"></a>

## FAnimModel_AnimSequenceBase::IsDisplaySecondaryChecked

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 76 · prototype

```
bool FAnimModel_AnimSequenceBase::IsDisplaySecondaryChecked() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067916)

<a id="sym-1067956"></a>

## FAnimModel_AnimSequenceBase::AreAnyCurvesSelected

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 77 · prototype

```
bool FAnimModel_AnimSequenceBase::AreAnyCurvesSelected() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067917)

<a id="sym-1067957"></a>

## FAnimModel_AnimSequenceBase::CopyToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 80 · prototype

```
void FAnimModel_AnimSequenceBase::CopyToClipboard() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067918)

Комментарий исходника

```
Copy selected curves to clipboard
```

<a id="sym-1067958"></a>

## FAnimModel_AnimSequenceBase::CanCopyToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 81 · prototype

```
bool FAnimModel_AnimSequenceBase::CanCopyToClipboard()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067919)

<a id="sym-1067959"></a>

## FAnimModel_AnimSequenceBase::PasteDataFromClipboardToSelectedCurve

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 84 · prototype

```
void FAnimModel_AnimSequenceBase::PasteDataFromClipboardToSelectedCurve()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067920)

Комментарий исходника

```
Paste curve data into selected curve. Only modifies curves, does not add any new curves.
```

<a id="sym-1067960"></a>

## FAnimModel_AnimSequenceBase::CanPasteDataFromClipboardToSelectedCurve

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 85 · prototype

```
bool FAnimModel_AnimSequenceBase::CanPasteDataFromClipboardToSelectedCurve()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067921)

<a id="sym-1067961"></a>

## FAnimModel_AnimSequenceBase::PasteFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 88 · prototype

```
void FAnimModel_AnimSequenceBase::PasteFromClipboard()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067922)

Комментарий исходника

```
Paste curves from clipboard. Adds or overwrites curves (if identifiers collide)
```

<a id="sym-1067962"></a>

## FAnimModel_AnimSequenceBase::CanPasteFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 89 · prototype

```
bool FAnimModel_AnimSequenceBase::CanPasteFromClipboard()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067923)

<a id="sym-1067963"></a>

## FAnimModel_AnimSequenceBase::CutToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 92 · prototype

```
void FAnimModel_AnimSequenceBase::CutToClipboard()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067924)

Комментарий исходника

```
Cut selected curves to clipboard
```

<a id="sym-1067964"></a>

## FAnimModel_AnimSequenceBase::CanCutToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimModel_AnimSequenceBase.h, строка 93 · prototype

```
bool FAnimModel_AnimSequenceBase::CanCutToClipboard()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067925)

<a id="sym-1067965"></a>

## FAnimTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 45 · function

```
FAnimTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 45–51

```
47 Объявляет — const double ViewInputRange = InViewInput.Size<double>();
49 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
50 Записывает в PixelsPerInput значение ViewInputRange > 0 ? static_cast<float>( InWidgetSize.X / ViewInputRange ) : 0
```

<a id="sym-1067966"></a>

## FAnimTimeSliderController::FScrubRangeToScreen::LocalXToInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 54 · function

```
double FAnimTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 54–57

```
56 Возвращает PixelsPerInput > 0 ? (ScreenX/PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-1067967"></a>

## FAnimTimeSliderController::FScrubRangeToScreen::InputToLocalX

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 60 · function

```
float FAnimTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 60–63

```
62 Возвращает static_cast<float>((Input - ViewStart) * PixelsPerInput)
```

<a id="sym-1067968"></a>

## GetNextSpacing

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 72 · function

```
float GetNextSpacing(uint32 CurrentStep)
```

AST · строки 72–84

```
74 Если (CurrentStep & 0x01)
77   Возвращает FMath::Pow( 10.f, 0.5f*((float)(CurrentStep-1)) + 1.f )
79 Иначе
82   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(CurrentStep)) + 1.f )
```

<a id="sym-1067969"></a>

## FAnimTimeSliderController::FAnimTimeSliderController

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 86 · function

```
FAnimTimeSliderController::FAnimTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FAnimModel> InWeakModel,TWeakPtr<SAnimTimeline> InWeakTimeline,TSharedPtr<INumericTypeInterface<double>> InSecondaryNumericTypeInterface)
```

AST · строки 86–101

```
87 Инициализирует — : WeakModel(InWeakModel) , WeakTimeline(InWeakTimeline) , TimeSliderArgs( InArgs ) , DistanceDragged( 0.0f ) , MouseDragType( DRAG_NONE ) , bMouseDownInTimeSlider( false ) , bPanning( false ) , DraggedTimeIndex(INDEX_NONE) , SecondaryNumericTypeInterface(InSecondaryNumericTypeInterface)
97 Записывает в ScrubFillBrush значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.ScrubFill" ) )
98 Записывает в ScrubHandleUpBrush значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.VanillaScrubHandleUp" ) )
99 Записывает в ScrubHandleDownBrush значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.VanillaScrubHandleDown" ) )
100 Записывает в EditableTimeBrush значение FAppStyle::GetBrush( TEXT( "AnimTimeline.SectionMarker" ) )
```

<a id="sym-1067970"></a>

## FAnimTimeSliderController::ComputeFrameTimeFromMouse

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 103 · function

```
FFrameTime FAnimTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping) const
```

AST · строки 103–109

```
105 Объявляет — const FVector2D CursorPos = Geometry.AbsoluteToLocal( ScreenSpacePosition );
106 Объявляет — const double MouseValue = RangeToScreen.LocalXToInput( static_cast<float>(CursorPos.X) );
108 Возвращает MouseValue * GetTickResolution()
```

<a id="sym-1067971"></a>

## FAnimTimeSliderController::GetHitTestScrubberPixelRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 111 · function

```
FAnimTimeSliderController::FScrubPixelRange FAnimTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 111–115

```
113 Объявляет — constexpr float DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
114 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen, DragToleranceSlateUnits + MouseTolerance)
```

<a id="sym-1067972"></a>

## FAnimTimeSliderController::GetScrubberPixelRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 117 · function

```
FAnimTimeSliderController::FScrubPixelRange FAnimTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 117–120

```
119 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen)
```

<a id="sym-1067973"></a>

## FAnimTimeSliderController::GetScrubberPixelRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 122 · function

```
FAnimTimeSliderController::FScrubPixelRange FAnimTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels) const
```

AST · строки 122–154

```
124 Объявляет — const FFrameNumber Frame = ScrubTime.FloorToFrame();
126 Объявляет — float StartPixel = RangeToScreen.InputToLocalX( Frame / Resolution);
127 Объявляет — float EndPixel = RangeToScreen.InputToLocalX( (Frame+1) / Resolution);
130 Объявляет — const float RoundedStartPixel = static_cast<float>(FMath::RoundToInt(StartPixel));
131 Обновляет EndPixel операцией -= с (StartPixel - RoundedStartPixel)
133 Записывает в StartPixel значение RoundedStartPixel
134 Записывает в EndPixel значение FMath::Max(EndPixel, StartPixel + 1)
137 Объявляет — FScrubPixelRange Range;
139 Объявляет — float MinScrubSize = 14.f;
140 Записывает в Range.bClamped значение EndPixel - StartPixel < MinScrubSize
141 Записывает в Range.Range значение TRange<float>(StartPixel, EndPixel)
142 Если (Range.bClamped)
144   Записывает в Range.HandleRange значение TRange<float>( (StartPixel + EndPixel - MinScrubSize) * .5f, (StartPixel + EndPixel + MinScrubSize) * .5f)
148 Иначе
150   Записывает в Range.HandleRange значение Range.Range
153 Возвращает Range
```

<a id="sym-1067974"></a>

## FAnimTimeSliderController::DrawTicks

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 179 · function

```
void FAnimTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 179–272

```
181 Объявляет — TSharedPtr<SAnimTimeline> Timeline = WeakTimeline.Pin();
182 Если (!Timeline.IsValid())
184   Завершает вызов без значения
187 Если (!FMath::IsFinite(ViewRange.GetLowerBoundValue()) || !FMath::IsFinite(ViewRange.GetUpperBoundValue()))
189   Завершает вызов без значения
192 Объявляет — FFrameRate FrameResolution = GetTickResolution();
193 Объявляет — FPaintGeometry PaintGeometry = InArgs.AllottedGeometry.ToPaintGeometry();
194 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
196 Объявляет — double MajorGridStep = 0.0;
197 Объявляет — int32 MinorDivisions = 0;
198 Если (!Timeline->GetGridMetrics(static_cast<float>(InArgs.AllottedGeometry.Size.X), MajorGridStep, MinorDivisions))
200   Завершает вызов без значения
203 Если (InArgs.bOnlyDrawMajorTicks)
205   Записывает в MinorDivisions значение 0
208 Объявляет — TArray<FVector2D> LinePoints;
209 Вызывает LinePoints.SetNumUninitialized(2)
211 Объявляет — const bool bAntiAliasLines = false;
213 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
214 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
216 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
218   Объявляет — float MajorLinePx = RangeToScreen.InputToLocalX( CurrentMajorLine );
220   Записывает в LinePoints[0] значение FVector2D( MajorLinePx, InArgs.TickOffset )
221   Записывает в LinePoints[1] значение FVector2D( MajorLinePx, InArgs.TickOffset + InArgs.MajorTickHeight )
224   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
234   Если (!InArgs.bOnlyDrawMajorTicks)
236     Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString((CurrentMajorLine * FrameResolution).RoundToFrame().Value);
239     Объявляет — FVector2D TextOffset( MajorLinePx + 5.f, InArgs.bMirrorLabels ? 3.f : FMath::Abs( InArgs.AllottedGeometry.Size.Y - (InArgs.MajorTickHeight+3.f) ) );
240     Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer+1, InArgs.AllottedGeometry.ToPaintGeometry( InArgs.AllottedGeometry.Size, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor*0.65f )
251   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
254     Объявляет — const float MinorTickHeight = ( (MinorDivisions % 2 == 0) && (Step % (MinorDivisions/2)) == 0 ) ? 6.0f : 2.0f;
255     Объявляет — const float MinorLinePx = RangeToScreen.InputToLocalX( CurrentMajorLine + Step*MajorGridStep/MinorDivisions );
257     Записывает в LinePoints[0] значение FVector2D(MinorLinePx, InArgs.bMirrorLabels ? 0.0f : FMath::Abs( InArgs.AllottedGeometry.Size.Y - MinorTickHeight ) )
258     Записывает в LinePoints[1] значение FVector2D(MinorLinePx, LinePoints[0].Y + MinorTickHeight)
261     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
```

<a id="sym-1067975"></a>

## FAnimTimeSliderController::OnPaintTimeSlider

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 275 · function

```
int32 FAnimTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 275–417

```
277 Объявляет — const bool bEnabled = bParentEnabled;
278 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
280 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
281 Объявляет — const float LocalViewRangeMin = static_cast<float>(LocalViewRange.GetLowerBoundValue());
282 Объявляет — const float LocalViewRangeMax = static_cast<float>(LocalViewRange.GetUpperBoundValue());
283 Объявляет — const float LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
284 Объявляет — const TRange<FFrameNumber> LocalPlaybackRange = TimeSliderArgs.PlaybackRange.Get();
286 Если ( LocalSequenceLength > 0)
288   Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.Size );
291   Объявляет — constexpr float MajorTickHeight = 9.0f;
293   Объявляет — FDrawTickArgs Args;
295   Записывает в Args.AllottedGeometry значение AllottedGeometry
296   Записывает в Args.bMirrorLabels значение bMirrorLabels
297   Записывает в Args.bOnlyDrawMajorTicks значение false
298   Записывает в Args.TickColor значение FLinearColor::White
299   Записывает в Args.CullingRect значение MyCullingRect
300   Записывает в Args.DrawEffects значение DrawEffects
301   Записывает в Args.StartLayer значение LayerId
302   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs( static_cast<float>(AllottedGeometry.Size.Y) - MajorTickHeight )
303   Записывает в Args.MajorTickHeight значение MajorTickHeight
306   Вызывает DrawTicks( OutDrawElements, LocalViewRange, RangeToScreen, Args )
309   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.f );
315   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
317   Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
318   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
320   Записывает в LayerId значение DrawEditableTimes(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen)
323   Объявляет — const float HandleStart = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal()) - 7.0f;
324   Объявляет — const float HandleEnd = HandleStart + 13.0f;
326   Объявляет — const int32 ArrowLayer = LayerId + 2;
327   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry( FVector2f( HandleEnd - HandleStart, AllottedGeometry.Size.Y ), FSlateLayoutTransform(FVector2f( HandleStart, 0.f )) );
328   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
330   Записывает в ScrubColor.A значение ScrubColor.A * 0.75f
331   Обновляет ScrubColor.B операцией *= с 0.1f
332   Обновляет ScrubColor.G операцией *= с 0.2f
335   Объявляет — const FSlateBrush* Brush = (bMirrorLabels ? ScrubHandleUpBrush : ScrubHandleDownBrush);
337   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor )
348   Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString(TimeSliderArgs.ScrubPosition.Get().GetFrame().Value);
350   Если (GetDefault<UPersonaOptions>()->bTimelineDisplayFormatSecondary)
353     Объявляет — FString SecondaryString = SecondaryNumericTypeInterface->ToString(TimeSliderArgs.ScrubPosition.Get().GetFrame().Value);
354     Обновляет FrameString операцией += с TEXT(" (") + SecondaryString + TEXT(")")
357   Если (GetDefault<UPersonaOptions>()->bTimelineDisplayPercentage)
359     Объявляет — double Percentage = FMath::Clamp(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / FFrameTime(LocalPlaybackRange.Size<FFrameNumber>()).AsDecimal(), 0.0, 1.0);
360     Объявляет — FNumberFormattingOptions Options;
361     Записывает в Options.MaximumFractionalDigits значение 2
362     Обновляет FrameString операцией += с TEXT(" (") + FText::AsPercent(Percentage, &Options).ToString() + TEXT(")")
365   Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
367   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
368   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
371   Объявляет — constexpr float TextOffsetPx = 2.f;
372   Объявляет — const bool bDrawLeft = (static_cast<float>(AllottedGeometry.Size.X) - HandleEnd) < (TextSize.X + 14.f) - TextOffsetPx;
373   Объявляет — const float TextPosition = bDrawLeft ? HandleStart - static_cast<float>(TextSize.X) - TextOffsetPx : HandleEnd + TextOffsetPx;
375   Объявляет — FVector2D TextOffset( TextPosition, Args.bMirrorLabels ? TextSize.Y-6.f : Args.AllottedGeometry.Size.Y - (Args.MajorTickHeight+TextSize.Y) );
377   Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer+1, Args.AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, Args.DrawEffects, Args.TickColor )
388   Если (MouseDragType == DRAG_SETTING_RANGE)
390     Объявляет — FFrameRate Resolution = GetTickResolution();
391     Объявляет — FFrameTime MouseDownTime[2];
393     Объявляет — FScrubRangeToScreen MouseDownRange(TimeSliderArgs.ViewRange.Get(), MouseDownGeometry.Size);
394     Записывает в MouseDownTime[0] значение ComputeFrameTimeFromMouse(MouseDownGeometry, MouseDownPosition[0], MouseDownRange)
395     Записывает в MouseDownTime[1] значение ComputeFrameTimeFromMouse(MouseDownGeometry, MouseDownPosition[1], MouseDownRange)
397     Объявляет — float MouseStartPosX = RangeToScreen.InputToLocalX(MouseDownTime[0] / Resolution);
398     Объявляет — float MouseEndPosX = RangeToScreen.InputToLocalX(MouseDownTime[1] / Resolution);
400     Объявляет — float RangePosX = MouseStartPosX < MouseEndPosX ? MouseStartPosX : MouseEndPosX;
401     Объявляет — float RangeSizeX = FMath::Abs(MouseStartPosX - MouseEndPosX);
403     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry( FVector2f(RangeSizeX, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(RangePosX, 0.f)) ), bMirrorLabels ? ScrubHandleDownBrush : ScrubHandleUpBrush, DrawEffects, MouseStartPosX < MouseEndPosX ? FLinearColor(0.5f, 0.5f, 0.5f) : FLinearColor(0.25f, 0.3f, 0.3f) )
413   Возвращает ArrowLayer
416 Возвращает LayerId
```

<a id="sym-1067976"></a>

## FAnimTimeSliderController::DrawSelectionRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 420 · function

```
int32 FAnimTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 420–462

```
422 Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / GetTickResolution();
424 Если (!SelectionRange.IsEmpty() && SelectionRange.HasLowerBound() && SelectionRange.HasUpperBound())
426   Объявляет — const float SelectionRangeL = RangeToScreen.InputToLocalX(SelectionRange.GetLowerBoundValue()) - 1;
427   Объявляет — const float SelectionRangeR = RangeToScreen.InputToLocalX(SelectionRange.GetUpperBoundValue()) + 1;
428   Объявляет — const auto DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
430   Если (Args.SolidFillOpacity > 0.f)
432     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(SelectionRangeR - SelectionRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeL, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor.CopyWithNewOpacity(Args.SolidFillOpacity) )
442   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, DrawColor )
451   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, DrawColor )
461 Возвращает LayerId + 1
```

<a id="sym-1067977"></a>

## FAnimTimeSliderController::DrawPlaybackRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 465 · function

```
int32 FAnimTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 465–517

```
467 Если (!TimeSliderArgs.PlaybackRange.IsSet())
469   Возвращает LayerId
472 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
474 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
475 Объявляет — FFrameRate TickResolution = GetTickResolution();
476 Объявляет — const float PlaybackRangeL = RangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
477 Объявляет — const float PlaybackRangeR = RangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1;
479 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, FColor(32, 128, 32, OpacityBlend) // 120, 75, 50 (HSV) )
488 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, FColor(128, 32, 32, OpacityBlend) // 0, 75, 50 (HSV) )
498 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(PlaybackRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(0.f, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.f) )
507 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X - PlaybackRangeR, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeR, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.f) )
516 Возвращает LayerId + 1
```

<a id="sym-1067978"></a>

## FAnimTimeSliderController::DrawEditableTimes

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 519 · function

```
int32 FAnimTimeSliderController::DrawEditableTimes(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 519–539

```
521 Объявляет — const FLinearColor TimeColor = GetDefault<UPersonaOptions>()->SectionTimingNodeColor;
524 Перебор — for(double Time : WeakModel.Pin()->GetEditableTimes())
526   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(Time);
528   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(11.0f, 12.0f), FSlateLayoutTransform(FVector2f(LinePos - 6.0f, AllottedGeometry.Size.Y - 12.0f))), EditableTimeBrush, ESlateDrawEffect::None, TimeColor )
538 Возвращает LayerId + 1
```

<a id="sym-1067979"></a>

## FAnimTimeSliderController::ResetMouseDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 541 · function

```
void FAnimTimeSliderController::ResetMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 541–546

```
543 Записывает в DistanceDragged значение 0
544 Записывает в MouseDownPosition[0] значение MouseDownPosition[1] = InPointerEvent.GetScreenSpacePosition()
545 Записывает в MouseDownGeometry значение InGeometry
```

<a id="sym-1067980"></a>

## FAnimTimeSliderController::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 548 · function

```
FReply FAnimTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 548–557

```
550 Вызывает ResetMouseDown(MyGeometry, MouseEvent)
554 Записывает в bMouseDownInTimeSlider значение false
556 Возвращает FReply::Unhandled()
```

<a id="sym-1067981"></a>

## FAnimTimeSliderController::OnTimeSliderMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 559 · function

```
FReply FAnimTimeSliderController::OnTimeSliderMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 559–567

```
561 Вызывает ResetMouseDown(MyGeometry, MouseEvent)
564 Записывает в bMouseDownInTimeSlider значение true
566 Возвращает FReply::Unhandled()
```

<a id="sym-1067982"></a>

## FAnimTimeSliderController::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 569 · function

```
FReply FAnimTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 569–710

```
571 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && WidgetOwner.HasMouseCapture();
572 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && WidgetOwner.HasMouseCapture() && TimeSliderArgs.AllowZoom ;
576 Объявляет — const bool bWasMouseDownInTimeSlider = bMouseDownInTimeSlider;
577 Записывает в bMouseDownInTimeSlider значение false
579 Объявляет — FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
580 Объявляет — FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
582 Если ( bHandleRightMouseButton )
584   Если (!bPanning && DistanceDragged == 0.0f)
586     Возвращает WeakTimeline.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture()
589   Записывает в bPanning значение false
590   Записывает в DistanceDragged значение 0.f
592   Возвращает FReply::Handled().ReleaseMouseCapture()
594 Иначе
594   Если ( bHandleLeftMouseButton )
596     Выбор ветви — switch (MouseDragType)
598       Ветка DRAG_PLAYBACK_START
600         Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
602         Выходит из ближайшего цикла или switch — break;
604       Ветка DRAG_PLAYBACK_END
606         Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
608         Выходит из ближайшего цикла или switch — break;
610       Ветка DRAG_SELECTION_START
612         Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
614         Выходит из ближайшего цикла или switch — break;
616       Ветка DRAG_SELECTION_END
618         Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
620         Выходит из ближайшего цикла или switch — break;
622       Ветка DRAG_SETTING_RANGE
625         Объявляет — FFrameTime MouseDownStart = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen);
627         Объявляет — const bool bCanZoomIn = MouseTime > MouseDownStart;
628         Объявляет — const bool bCanZoomOut = ViewRangeStack.Num() > 0;
629         Если (bCanZoomIn || bCanZoomOut)
631           Объявляет — TRange<double> ViewRange = TimeSliderArgs.ViewRange.Get();
632           Если (!bCanZoomIn)
634             Записывает в ViewRange значение ViewRangeStack.Pop()
637           Если (bCanZoomIn)
640             Вызывает ViewRangeStack.Add(ViewRange)
642             Записывает в ViewRange значение TRange<double>(MouseDownStart.FrameNumber / GetTickResolution(), MouseTime.FrameNumber / GetTickResolution())
645           Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(ViewRange, EViewRangeInterpolation::Immediate)
646           Если ( !TimeSliderArgs.ViewRange.IsBound() )
649             Вызывает TimeSliderArgs.ViewRange.Set(ViewRange)
653         Выходит из ближайшего цикла или switch — break;
655       Ветка DRAG_TIME
657         Объявляет — double Time = (double)MouseTime.AsDecimal() / GetTickResolution().AsDecimal();
659         Если (!MouseEvent.IsControlDown())
661           Объявляет — const double SnapMargin = (ScrubConstants::SnapMarginInPixels / static_cast<double>(RangeToScreen.PixelsPerInput));
662           Объявляет — FName SnapTypeUnused;
663           Вызывает WeakModel.Pin()->Snap(Time, SnapMargin, { FName("MontageSection") }, SnapTypeUnused)
666         Вызывает SetEditableTime(DraggedTimeIndex, static_cast<float>(Time), false)
667         Записывает в DraggedTimeIndex значение INDEX_NONE
669         Выходит из ближайшего цикла или switch — break;
671       Ветка DRAG_SCRUBBING_TIME
673         Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
674         Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/false)
676         Выходит из ближайшего цикла или switch — break;
678       Ветка DRAG_NONE
682         Если (bWasMouseDownInTimeSlider)
684           Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
685           Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/false)
688         Выходит из ближайшего цикла или switch — break;
690       Ветка default
693         Вызывает checkNoEntry()
695         Выходит из ближайшего цикла или switch — break;
700     Записывает в MouseDragType значение DRAG_NONE
701     Записывает в DistanceDragged значение 0.f
703     Возвращает FReply::Handled().ReleaseMouseCapture()
707 Записывает в DistanceDragged значение 0.f
709 Возвращает FReply::Unhandled()
```

<a id="sym-1067983"></a>

## FAnimTimeSliderController::OnMouseButtonDoubleClick

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 712 · function

```
FReply FAnimTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает FReply::Unhandled()
```

<a id="sym-1067984"></a>

## FAnimTimeSliderController::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 717 · function

```
FReply FAnimTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 717–880

```
719 Объявляет — const bool bHandleLeftMouseButton = MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton );
720 Объявляет — const bool bHandleRightMouseButton = MouseEvent.IsMouseButtonDown( EKeys::RightMouseButton ) && TimeSliderArgs.AllowZoom;
722 Если (bHandleRightMouseButton)
724   Если (!bPanning)
726     Обновляет DistanceDragged операцией += с static_cast<float>(FMath::Abs( MouseEvent.GetCursorDelta().X ))
727     Если ( DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance() )
729       Записывает в bPanning значение true
732   Иначе
734     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
735     Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
736     Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
738     Объявляет — const FScrubRangeToScreen ScaleInfo( LocalViewRange, MyGeometry.Size );
739     Объявляет — const FVector2D ScreenDelta = MouseEvent.GetCursorDelta();
740     Объявляет — FVector2D InputDelta;
742     Записывает в InputDelta.X значение ScaleInfo.PixelsPerInput > 0.f ? ScreenDelta.X/ScaleInfo.PixelsPerInput : 0.f
744     Объявляет — double NewViewOutputMin = LocalViewRangeMin - InputDelta.X;
745     Объявляет — double NewViewOutputMax = LocalViewRangeMax - InputDelta.X;
747     Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
748     Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Immediate)
751   Если ( DistanceDragged != 0.f )
753     Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
756 Иначе
756   Если (bHandleLeftMouseButton)
758     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
759     Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, MyGeometry.Size);
760     Обновляет DistanceDragged операцией += с static_cast<float>(FMath::Abs( MouseEvent.GetCursorDelta().X ))
762     Если ( MouseDragType == DRAG_NONE )
764       Если ( DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance() )
766         Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(WeakModel.Pin()->GetAnimSequenceBase());
767         Объявляет — const bool bChildAnimMontage = AnimMontage && AnimMontage->HasParentAsset();
769         Объявляет — const FFrameTime MouseDownFree = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen, false);
771         Объявляет — const FFrameRate FrameResolution = GetTickResolution();
772         Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
773         Объявляет — const float MouseDownPixel = RangeToScreen.InputToLocalX(MouseDownFree / FrameResolution);
774         Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(MouseDownPixel);
775         Объявляет — const int32 HitTimeIndex = HitTestTimes(RangeToScreen, MouseDownPixel);
776         Объявляет — const bool bHitTime = !bChildAnimMontage && HitTimeIndex != INDEX_NONE;
778         Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
779         Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
782         Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, MouseDownPixel))
785           Записывает в MouseDragType значение DRAG_SELECTION_END
786           Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
788         Иначе
788           Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, MouseDownPixel))
791             Записывает в MouseDragType значение DRAG_SELECTION_START
792             Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
794           Иначе
794             Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, MouseDownPixel))
797               Записывает в MouseDragType значение DRAG_PLAYBACK_END
798               Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
800             Иначе
800               Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, MouseDownPixel))
803                 Записывает в MouseDragType значение DRAG_PLAYBACK_START
804                 Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
806               Иначе
806                 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Control))
808                   Записывает в MouseDragType значение DRAG_SETTING_RANGE
810                 Иначе
810                   Если (bHitTime)
812                     Записывает в MouseDragType значение DRAG_TIME
813                     Записывает в DraggedTimeIndex значение HitTimeIndex
815                   Иначе
817                     Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
818                     Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
822     Иначе
824       Объявляет — FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
827       Если (MouseDragType == DRAG_PLAYBACK_START)
829         Вызывает SetPlaybackRangeStart(MouseTime.FrameNumber)
832       Иначе
832         Если (MouseDragType == DRAG_PLAYBACK_END)
834           Вызывает SetPlaybackRangeEnd(MouseTime.FrameNumber-1)
836         Иначе
836           Если (MouseDragType == DRAG_SELECTION_START)
838             Вызывает SetSelectionRangeStart(MouseTime.FrameNumber)
841           Иначе
841             Если (MouseDragType == DRAG_SELECTION_END)
843               Вызывает SetSelectionRangeEnd(MouseTime.FrameNumber)
845             Иначе
845               Если (MouseDragType == DRAG_SCRUBBING_TIME)
848                 Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/true)
850               Иначе
850                 Если (MouseDragType == DRAG_SETTING_RANGE)
852                   Записывает в MouseDownPosition[1] значение MouseEvent.GetScreenSpacePosition()
854                 Иначе
854                   Если (MouseDragType == DRAG_TIME)
856                     Объявляет — double Time = (double)MouseTime.AsDecimal() / GetTickResolution().AsDecimal();
858                     Если (!MouseEvent.IsControlDown())
860                       Объявляет — const double SnapMargin = (ScrubConstants::SnapMarginInPixels / static_cast<double>(RangeToScreen.PixelsPerInput));
861                       Объявляет — FName SnapTypeUnused;
862                       Вызывает WeakModel.Pin()->Snap(Time, SnapMargin, { FName("MontageSection") }, SnapTypeUnused)
865                     Вызывает SetEditableTime(DraggedTimeIndex, static_cast<float>(Time), true)
870     Если ( MouseDragType != DRAG_NONE && DistanceDragged != 0.f )
872       Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
879 Возвращает FReply::Handled()
```

<a id="sym-1067985"></a>

## FAnimTimeSliderController::CommitScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 883 · function

```
void FAnimTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

AST · строки 883–892

```
886 Если ( !TimeSliderArgs.ScrubPosition.IsBound() )
888   Вызывает TimeSliderArgs.ScrubPosition.Set( NewValue )
891 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound( NewValue, bIsScrubbing, /*bEvaluate*/ true)
```

<a id="sym-1067986"></a>

## FAnimTimeSliderController::OnMouseWheel

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 894 · function

```
FReply FAnimTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 894–915

```
896 Объявляет — TOptional<TRange<float>> NewTargetRange;
898 Если ( TimeSliderArgs.AllowZoom && MouseEvent.IsControlDown() )
900   Объявляет — const float MouseFractionX = static_cast<float>(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X);
902   Объявляет — const float ZoomDelta = -0.2f * MouseEvent.GetWheelDelta();
903   Если (ZoomByDelta(ZoomDelta, MouseFractionX))
905     Возвращает FReply::Handled()
908 Иначе
908   Если (MouseEvent.IsShiftDown())
910     Вызывает PanByDelta(-MouseEvent.GetWheelDelta())
911     Возвращает FReply::Handled()
914 Возвращает FReply::Unhandled()
```

<a id="sym-1067987"></a>

## FAnimTimeSliderController::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 917 · function

```
FCursorReply FAnimTimeSliderController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 917–954

```
919 Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
921 Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(WeakModel.Pin()->GetAnimSequenceBase());
922 Объявляет — const bool bChildAnimMontage = AnimMontage && AnimMontage->HasParentAsset();
924 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
925 Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
926 Объявляет — const float HitTestPixel = static_cast<float>(MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition()).X);
927 Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(HitTestPixel);
928 Объявляет — const bool bHitTime = !bChildAnimMontage && (HitTestTimes(RangeToScreen, HitTestPixel) != INDEX_NONE);
930 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
931 Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
933 Если (MouseDragType == DRAG_SCRUBBING_TIME)
935   Возвращает FCursorReply::Unhandled()
939 Если (bHitTime || (MouseDragType == DRAG_PLAYBACK_END) || (MouseDragType == DRAG_PLAYBACK_START) || (MouseDragType == DRAG_SELECTION_START) || (MouseDragType == DRAG_SELECTION_END) || (MouseDragType == DRAG_TIME) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, HitTestPixel)) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd( RangeToScreen, PlaybackRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd( RangeToScreen, SelectionRange, HitTestPixel)))
950   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
953 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1067988"></a>

## FAnimTimeSliderController::OnPaintViewArea

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 956 · function

```
int32 FAnimTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 956–1047

```
958 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
960 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
961 Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.Size );
963 Если (Args.PlaybackRangeArgs.IsSet())
965   Объявляет — FPaintPlaybackRangeArgs PaintArgs = Args.PlaybackRangeArgs.GetValue();
966   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
967   Записывает в PaintArgs.SolidFillOpacity значение 0.2f
968   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
971 Если ( Args.bDisplayTickLines )
973   Объявляет — static FLinearColor TickColor(0.1f, 0.1f, 0.1f, 0.3f);
976   Объявляет — FDrawTickArgs DrawTickArgs;
978   Записывает в DrawTickArgs.AllottedGeometry значение AllottedGeometry
979   Записывает в DrawTickArgs.bMirrorLabels значение false
980   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
981   Записывает в DrawTickArgs.TickColor значение TickColor
982   Записывает в DrawTickArgs.CullingRect значение MyCullingRect
983   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
985   Записывает в DrawTickArgs.StartLayer значение LayerId-1
987   Записывает в DrawTickArgs.TickOffset значение 0.0f
988   Записывает в DrawTickArgs.MajorTickHeight значение static_cast<float>(AllottedGeometry.Size.Y)
991   Вызывает DrawTicks( OutDrawElements, LocalViewRange, RangeToScreen, DrawTickArgs )
994 Если ( Args.bDisplayScrubPosition )
997   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal());
999   Объявляет — TArray<FVector2D> LinePoints;
1001   Вызывает LinePoints.AddUninitialized(2)
1002   Записывает в LinePoints[0] значение FVector2D( 0.0f, 0.0f )
1003   Записывает в LinePoints[1] значение FVector2D( 0.0f, FMath::FloorToFloat( AllottedGeometry.Size.Y ) )
1006   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry( FVector2f(1.0f,1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f )) ), LinePoints, DrawEffects, FLinearColor(1.f, 1.f, 1.f, .5f), false )
1017 Объявляет — TSharedPtr<FAnimModel> AnimModel = WeakModel.Pin();
1018 Если (AnimModel.IsValid())
1020   Объявляет — const FLinearColor LineColor = GetDefault<UPersonaOptions>()->SectionTimingNodeColor;
1023   Перебор — for(double Time : AnimModel->GetEditableTimes())
1025     Объявляет — const float LinePos = RangeToScreen.InputToLocalX(Time);
1027     Объявляет — TArray<FVector2D> LinePoints;
1029     Вызывает LinePoints.AddUninitialized(2)
1030     Записывает в LinePoints[0] значение FVector2D( 0.0f, 0.0f )
1031     Записывает в LinePoints[1] значение FVector2D( 0.0f, FMath::FloorToFloat( AllottedGeometry.Size.Y ) )
1034     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry( FVector2f(1.0f,1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f )) ), LinePoints, DrawEffects, LineColor, false )
1046 Возвращает LayerId
```

<a id="sym-1067989"></a>

## FAnimTimeSliderController::GetFrameTimeFromMouse

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1049 · function

```
FFrameTime FAnimTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

AST · строки 1049–1053

```
1051 Объявляет — FScrubRangeToScreen ScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), Geometry.Size);
1052 Возвращает ComputeFrameTimeFromMouse(Geometry, ScreenSpacePosition, ScrubRangeToScreen)
```

<a id="sym-1067990"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1055 · function

```
TSharedRef<SWidget> FAnimTimeSliderController::OpenSetPlaybackRangeMenu(FFrameNumber FrameNumber)
```

AST · строки 1055–1102

```
1057 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1058 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
1060 Объявляет — FText CurrentTimeText;
1061 Записывает в CurrentTimeText значение FText::FromString(TimeSliderArgs.NumericTypeInterface->ToString(FrameNumber.Value))
1064 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1066 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
1067 Вызывает MenuBuilder.BeginSection("AnimSelectionRangeMenu", FText::Format(LOCTEXT("SelectionRangeTextFormat", "Selection Range ({0}):"), CurrentTimeText))
1069 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetSelectionStart", "Set Selection Start"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, FrameNumber]{ SetSelectionRangeStart(FrameNumber); }), FCanExecuteAction::CreateLambda([FrameNumber, SelectionRange]{ return SelectionRange.IsEmpty() || FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(SelectionRange); }) ) )
1079 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetSelectionEnd", "Set Selection End"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, FrameNumber]{ SetSelectionRangeEnd(FrameNumber); }), FCanExecuteAction::CreateLambda([FrameNumber, SelectionRange]{ return SelectionRange.IsEmpty() || FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange); }) ) )
1089 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearSelectionRange", "Clear Selection Range"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, FrameNumber]{ TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>::Empty()); }), FCanExecuteAction::CreateLambda([FrameNumber, SelectionRange]{ return !SelectionRange.IsEmpty(); }) ) )
1099 Вызывает MenuBuilder.EndSection()
1101 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1067991"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30102

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1074 · function

```
FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30102
```

Лямбда AST · строки 1074–1074

```
1074 Захват лямбды — [this, FrameNumber]
1074 Вызывает SetSelectionRangeStart(FrameNumber)
```

<a id="sym-1067992"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30202

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1075 · function

```
FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30202
```

Лямбда AST · строки 1075–1075

```
1075 Захват лямбды — [FrameNumber, SelectionRange]
1075 Возвращает SelectionRange.IsEmpty() || FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(SelectionRange)
```

<a id="sym-1067993"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30302

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1084 · function

```
FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30302
```

Лямбда AST · строки 1084–1084

```
1084 Захват лямбды — [this, FrameNumber]
1084 Вызывает SetSelectionRangeEnd(FrameNumber)
```

<a id="sym-1067994"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30402

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1085 · function

```
FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30402
```

Лямбда AST · строки 1085–1085

```
1085 Захват лямбды — [FrameNumber, SelectionRange]
1085 Возвращает SelectionRange.IsEmpty() || FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange)
```

<a id="sym-1067995"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30502

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1094 · function

```
FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30502
```

Лямбда AST · строки 1094–1094

```
1094 Захват лямбды — [this, FrameNumber]
1094 Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>::Empty())
```

<a id="sym-1067996"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30602

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1095 · function

```
FAnimTimeSliderController::OpenSetPlaybackRangeMenu::__anon8e13f2c30602
```

Лямбда AST · строки 1095–1095

```
1095 Захват лямбды — [FrameNumber, SelectionRange]
1095 Возвращает !SelectionRange.IsEmpty()
```

<a id="sym-1067997"></a>

## FAnimTimeSliderController::ClampViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1104 · function

```
void FAnimTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

AST · строки 1104–1125

```
1106 Объявляет — bool bNeedsClampSet = false;
1107 Объявляет — double NewClampRangeMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
1108 Если ( NewRangeMin < TimeSliderArgs.ClampRange.Get().GetLowerBoundValue() )
1110   Записывает в NewClampRangeMin значение NewRangeMin
1111   Записывает в bNeedsClampSet значение true
1114 Объявляет — double NewClampRangeMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
1115 Если ( NewRangeMax > TimeSliderArgs.ClampRange.Get().GetUpperBoundValue() )
1117   Записывает в NewClampRangeMax значение NewRangeMax
1118   Записывает в bNeedsClampSet значение true
1121 Если (bNeedsClampSet)
1123   Вызывает SetClampRange(NewClampRangeMin, NewClampRangeMax)
```

<a id="sym-1067998"></a>

## FAnimTimeSliderController::SetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1127 · function

```
void FAnimTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 1127–1154

```
1130 Объявляет — double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
1131 Объявляет — TRange<double> ExistingViewRange = TimeSliderArgs.ViewRange.Get();
1133 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
1135   Если (NewRangeMin > NewRangeMax - MinVisibleTimeRange)
1137     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
1140 Иначе
1140   Если (NewRangeMax < NewRangeMin + MinVisibleTimeRange)
1142     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
1146 Объявляет — const TRange<double> NewRange = TRange<double>(NewRangeMin, NewRangeMax);
1147 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound( NewRange, Interpolation )
1149 Если ( !TimeSliderArgs.ViewRange.IsBound() )
1152   Вызывает TimeSliderArgs.ViewRange.Set( NewRange )
```

<a id="sym-1067999"></a>

## FAnimTimeSliderController::SetClampRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1156 · function

```
void FAnimTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 1156–1167

```
1158 Объявляет — const TRange<double> NewRange(NewRangeMin, NewRangeMax);
1160 Вызывает TimeSliderArgs.OnClampRangeChanged.ExecuteIfBound(NewRange)
1162 Если ( !TimeSliderArgs.ClampRange.IsBound() )
1165   Вызывает TimeSliderArgs.ClampRange.Set(NewRange)
```

<a id="sym-1068000"></a>

## FAnimTimeSliderController::SetPlayRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1169 · function

```
void FAnimTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 1169–1182

```
1171 Вызывает check(RangeDuration >= 0)
1173 Объявляет — const TRange<FFrameNumber> NewRange(RangeStart, RangeStart + RangeDuration);
1175 Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
1177 Если ( !TimeSliderArgs.PlaybackRange.IsBound() )
1180   Вызывает TimeSliderArgs.PlaybackRange.Set(NewRange)
```

