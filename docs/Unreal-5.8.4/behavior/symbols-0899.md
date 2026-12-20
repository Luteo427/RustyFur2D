# Записи 898001–899000

[По модулям](README.md) · [Предыдущий том](symbols-0898.md) · [Следующий том](symbols-0900.md)

<a id="sym-898001"></a>

## SRCSignatureDetails::NotifyPreChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 100 · function

```
void SRCSignatureDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

AST · строки 100–111

```
102 Если (URCSignatureRegistry* SignatureRegistry = SignatureRegistryWeak.Get())
105   Если (!CurrentTransaction.IsValid())
107     Записывает в CurrentTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("EditSignature", "Edit Signature"))
109   Вызывает SignatureRegistry->Modify()
```

<a id="sym-898002"></a>

## SRCSignatureDetails::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.cpp, строка 113 · function

```
void SRCSignatureDetails::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 113–122

```
115 Перебор — for (TWeakPtr<FRCSignatureTreeItemBase> ViewedItemWeak : ViewedItems)
117   Если (TSharedPtr<FRCSignatureTreeItemBase> ViewedItem = ViewedItemWeak.Pin())
119     Вызывает ViewedItem->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-898003"></a>

## SRCSignatureDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 21 · function

```
SRCSignatureDetails::SLATE_BEGIN_ARGS(SRCSignatureDetails)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-898004"></a>

## SRCSignatureDetails::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 22 · prototype

```
SRCSignatureDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-898005"></a>

## SRCSignatureDetails::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 28 · prototype

```
void SRCSignatureDetails::Refresh()
```

[Разбор связанной реализации](symbols-0898.md#sym-897998)

<a id="sym-898006"></a>

## SRCSignatureDetails::GatherStructOnScopes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 31 · prototype

```
void SRCSignatureDetails::GatherStructOnScopes(TArray<TSharedPtr<FStructOnScope>> & OutStructOnScopes,TArray<TWeakPtr<FRCSignatureTreeItemBase>> & OutItems) const
```

[Разбор связанной реализации](symbols-0898.md#sym-897999)

<a id="sym-898007"></a>

## SRCSignatureDetails::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 33 · prototype

```
void SRCSignatureDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & InChangeEvent)
```

[Разбор связанной реализации](symbols-0898.md#sym-898000)

<a id="sym-898008"></a>

## SRCSignatureDetails::NotifyPreChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 36 · prototype

```
void SRCSignatureDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0899.md#sym-898001)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-898009"></a>

## SRCSignatureDetails::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Details/SRCSignatureDetails.h, строка 37 · prototype

```
void SRCSignatureDetails::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0899.md#sym-898002)

<a id="sym-898010"></a>

## IRCSignatureColumn::~IRCSignatureColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/IRCSignatureColumn.h, строка 15 · prototype

```
IRCSignatureColumn::~IRCSignatureColumn()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898011"></a>

## IRCSignatureColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/IRCSignatureColumn.h, строка 17 · prototype

```
FName IRCSignatureColumn::GetColumnId() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898012"></a>

## IRCSignatureColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/IRCSignatureColumn.h, строка 23 · function

```
bool IRCSignatureColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-898013"></a>

## IRCSignatureColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/IRCSignatureColumn.h, строка 28 · prototype

```
SHeaderRow::FColumn::FArguments IRCSignatureColumn::ConstructHeaderRowColumn()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898014"></a>

## IRCSignatureColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/IRCSignatureColumn.h, строка 30 · prototype

```
TSharedRef<SWidget> IRCSignatureColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898015"></a>

## FRCSignatureTreeActionItem::FRCSignatureTreeActionItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 14 · function

```
FRCSignatureTreeActionItem::FRCSignatureTreeActionItem(int32 InActionIndex,const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

AST · строки 14–20

```
15 Инициализирует — : FRCSignatureTreeItemBase(InSignatureTree) , ActionIndex(InActionIndex)
19 Вызывает AddTreeViewFlags(ERCSignatureTreeItemViewFlags::Hidden)
```

<a id="sym-898016"></a>

## FRCSignatureTreeActionItem::FindActionInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 22 · function

```
const FRCSignatureActionInstance * FRCSignatureTreeActionItem::FindActionInstance() const
```

AST · строки 22–37

```
24 Объявляет — TSharedPtr<FRCSignatureTreeFieldItem> FieldItem = GetParentFieldItem();
25 Если (!FieldItem.IsValid())
27   Возвращает nullptr
30 Объявляет — const FRCSignatureField* Field = FieldItem->FindField();
31 Если (!Field || !Field->Actions.IsValidIndex(ActionIndex))
33   Возвращает nullptr
36 Возвращает &Field->Actions[ActionIndex]
```

<a id="sym-898017"></a>

## FRCSignatureTreeActionItem::FindActionInstanceMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 39 · function

```
FRCSignatureActionInstance * FRCSignatureTreeActionItem::FindActionInstanceMutable()
```

AST · строки 39–48

```
41 Объявляет — FRCSignatureField* Field = FindParentFieldMutable();
42 Если (!Field || !Field->Actions.IsValidIndex(ActionIndex))
44   Возвращает nullptr
47 Возвращает &Field->Actions[ActionIndex]
```

<a id="sym-898018"></a>

## FRCSignatureTreeActionItem::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 50 · function

```
FRCSignatureActionIcon FRCSignatureTreeActionItem::GetIcon() const
```

AST · строки 50–60

```
52 Если (const FRCSignatureActionInstance* ActionInstance = FindActionInstance())
54   Если (const FRCSignatureAction* Action = ActionInstance->GetAction())
56     Возвращает Action->GetIcon()
59 Возвращает FRCSignatureActionIcon()
```

<a id="sym-898019"></a>

## FRCSignatureTreeActionItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 62 · function

```
void FRCSignatureTreeActionItem::BuildPathSegment(FStringBuilderBase & InStringBuilder) const
```

AST · строки 62–65

```
64 Операция — InStringBuilder << ActionIndex
```

<a id="sym-898020"></a>

## FRCSignatureTreeActionItem::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 67 · function

```
TOptional<bool> FRCSignatureTreeActionItem::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-898021"></a>

## FRCSignatureTreeActionItem::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 72 · function

```
int32 FRCSignatureTreeActionItem::RemoveFromRegistry()
```

AST · строки 72–88

```
74 Объявляет — URCSignatureRegistry* Registry;
76 Объявляет — FRCSignatureField* Field = FindParentFieldMutable(&Registry);
77 Если (!Field || !Field->Actions.IsValidIndex(ActionIndex))
79   Возвращает 0
82 Вызывает check(Registry)
84 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAction", "Remove Action"));
85 Вызывает Registry->Modify()
86 Вызывает Field->Actions.RemoveAt(ActionIndex)
87 Возвращает 1
```

<a id="sym-898022"></a>

## FRCSignatureTreeActionItem::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 90 · function

```
FText FRCSignatureTreeActionItem::GetDisplayNameText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–94

```
93 Возвращает FText::GetEmpty()
```

<a id="sym-898023"></a>

## FRCSignatureTreeActionItem::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 96 · function

```
FText FRCSignatureTreeActionItem::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–100

```
99 Возвращает FText::GetEmpty()
```

<a id="sym-898024"></a>

## FRCSignatureTreeActionItem::MakeSelectionStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 102 · function

```
TSharedPtr<FStructOnScope> FRCSignatureTreeActionItem::MakeSelectionStruct()
```

AST · строки 102–109

```
104 Если (FRCSignatureActionInstance* ActionInstance = FindActionInstanceMutable())
106   Возвращает ActionInstance->MakeStructOnScope()
108 Возвращает nullptr
```

<a id="sym-898025"></a>

## FRCSignatureTreeActionItem::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 111 · function

```
void FRCSignatureTreeActionItem::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 111–117

```
113 Если (FRCSignatureActionInstance* ActionInstance = FindActionInstanceMutable())
115   Вызывает ActionInstance->PostEditChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-898026"></a>

## FRCSignatureTreeActionItem::GetParentFieldItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 119 · function

```
TSharedPtr<FRCSignatureTreeFieldItem> FRCSignatureTreeActionItem::GetParentFieldItem() const
```

AST · строки 119–126

```
121 Если (TSharedPtr<FRCSignatureTreeItemBase> Parent = GetParent())
123   Возвращает Parent->MutableCast<FRCSignatureTreeFieldItem>()
125 Возвращает nullptr
```

<a id="sym-898027"></a>

## FRCSignatureTreeActionItem::FindParentFieldMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.cpp, строка 128 · function

```
FRCSignatureField * FRCSignatureTreeActionItem::FindParentFieldMutable(URCSignatureRegistry ** OutRegistry)
```

AST · строки 128–135

```
130 Если (TSharedPtr<FRCSignatureTreeFieldItem> ParentFieldItem = GetParentFieldItem())
132   Возвращает ParentFieldItem->FindFieldMutable(OutRegistry)
134 Возвращает nullptr
```

<a id="sym-898028"></a>

## FRCSignatureTreeActionItem::FRCSignatureTreeActionItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 19 · prototype

```
FRCSignatureTreeActionItem::FRCSignatureTreeActionItem(int32 InActionIndex,const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

[Разбор связанной реализации](symbols-0899.md#sym-898015)

<a id="sym-898029"></a>

## FRCSignatureTreeActionItem::FindActionInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 21 · prototype

```
const FRCSignatureActionInstance * FRCSignatureTreeActionItem::FindActionInstance() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898016)

<a id="sym-898030"></a>

## FRCSignatureTreeActionItem::FindActionInstanceMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 23 · prototype

```
FRCSignatureActionInstance * FRCSignatureTreeActionItem::FindActionInstanceMutable()
```

[Разбор связанной реализации](symbols-0899.md#sym-898017)

<a id="sym-898031"></a>

## FRCSignatureTreeActionItem::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 25 · prototype

```
FRCSignatureActionIcon FRCSignatureTreeActionItem::GetIcon() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898018)

<a id="sym-898032"></a>

## FRCSignatureTreeActionItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 29 · prototype

```
void FRCSignatureTreeActionItem::BuildPathSegment(FStringBuilderBase & InStringBuilder) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898019)

Комментарий исходника

```
~ Begin FRCSignatureTreeItemBase
```

<a id="sym-898033"></a>

## FRCSignatureTreeActionItem::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 30 · prototype

```
TOptional<bool> FRCSignatureTreeActionItem::IsEnabled() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898020)

<a id="sym-898034"></a>

## FRCSignatureTreeActionItem::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 31 · prototype

```
int32 FRCSignatureTreeActionItem::RemoveFromRegistry()
```

[Разбор связанной реализации](symbols-0899.md#sym-898021)

<a id="sym-898035"></a>

## FRCSignatureTreeActionItem::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 32 · prototype

```
FText FRCSignatureTreeActionItem::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898022)

<a id="sym-898036"></a>

## FRCSignatureTreeActionItem::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 33 · prototype

```
FText FRCSignatureTreeActionItem::GetDescription() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898023)

<a id="sym-898037"></a>

## FRCSignatureTreeActionItem::MakeSelectionStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 34 · prototype

```
TSharedPtr<FStructOnScope> FRCSignatureTreeActionItem::MakeSelectionStruct()
```

[Разбор связанной реализации](symbols-0899.md#sym-898024)

<a id="sym-898038"></a>

## FRCSignatureTreeActionItem::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 35 · prototype

```
void FRCSignatureTreeActionItem::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0899.md#sym-898025)

<a id="sym-898039"></a>

## FRCSignatureTreeActionItem::GetItemType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 36 · function

```
ERCSignatureTreeItemType FRCSignatureTreeActionItem::GetItemType() const
```

AST · строки 36–36

```
36 Возвращает StaticItemType
```

<a id="sym-898040"></a>

## FRCSignatureTreeActionItem::GetParentFieldItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 40 · prototype

```
TSharedPtr<FRCSignatureTreeFieldItem> FRCSignatureTreeActionItem::GetParentFieldItem() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898026)

<a id="sym-898041"></a>

## FRCSignatureTreeActionItem::FindParentFieldMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeActionItem.h, строка 42 · prototype

```
FRCSignatureField * FRCSignatureTreeActionItem::FindParentFieldMutable(URCSignatureRegistry ** OutRegistry=nullptr)
```

[Разбор связанной реализации](symbols-0899.md#sym-898027)

<a id="sym-898042"></a>

## FRCSignatureTreeFieldItem::FRCSignatureTreeFieldItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 12 · function

```
FRCSignatureTreeFieldItem::FRCSignatureTreeFieldItem(int32 InFieldIndex,const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

AST · строки 12–16

```
13 Инициализирует — : FRCSignatureTreeItemBase(InSignatureTree) , FieldIndex(InFieldIndex)
15 Пустое тело функции.
```

<a id="sym-898043"></a>

## FRCSignatureTreeFieldItem::FindField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 18 · function

```
const FRCSignatureField * FRCSignatureTreeFieldItem::FindField() const
```

AST · строки 18–33

```
20 Объявляет — TSharedPtr<FRCSignatureTreeSignatureItem> ParentSignatureItem = GetParentSignatureItem();
21 Если (!ParentSignatureItem.IsValid())
23   Возвращает nullptr
26 Объявляет — const FRCSignature* Signature = ParentSignatureItem->FindSignature();
27 Если (!Signature || !Signature->Fields.IsValidIndex(FieldIndex))
29   Возвращает nullptr
32 Возвращает &Signature->Fields[FieldIndex]
```

<a id="sym-898044"></a>

## FRCSignatureTreeFieldItem::FindFieldMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 35 · function

```
FRCSignatureField * FRCSignatureTreeFieldItem::FindFieldMutable(URCSignatureRegistry ** OutRegistry)
```

AST · строки 35–43

```
37 Объявляет — FRCSignature* Signature = FindParentSignature(OutRegistry);
38 Если (!Signature || !Signature->Fields.IsValidIndex(FieldIndex))
40   Возвращает nullptr
42 Возвращает &Signature->Fields[FieldIndex]
```

<a id="sym-898045"></a>

## FRCSignatureTreeFieldItem::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 45 · function

```
void FRCSignatureTreeFieldItem::AddAction(const UScriptStruct * InActionType)
```

AST · строки 45–59

```
47 Объявляет — URCSignatureRegistry* Registry;
49 Объявляет — FRCSignatureField* Field = FindFieldMutable(&Registry);
50 Если (!Field)
52   Завершает вызов без значения
55 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSignatureAction", "Add Signature Action"));
56 Вызывает check(Registry)
57 Вызывает Registry->Modify()
58 Вызывает Field->Actions.Emplace(InActionType, *Field)
```

<a id="sym-898046"></a>

## FRCSignatureTreeFieldItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 61 · function

```
void FRCSignatureTreeFieldItem::BuildPathSegment(FStringBuilderBase & InBuilder) const
```

AST · строки 61–64

```
63 Операция — InBuilder << FieldIndex
```

<a id="sym-898047"></a>

## FRCSignatureTreeFieldItem::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 66 · function

```
TOptional<bool> FRCSignatureTreeFieldItem::IsEnabled() const
```

AST · строки 66–73

```
68 Если (const FRCSignatureField* Field = FindField())
70   Возвращает Field->bEnabled
72 Возвращает TOptional<bool>()
```

<a id="sym-898048"></a>

## FRCSignatureTreeFieldItem::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 75 · function

```
void FRCSignatureTreeFieldItem::SetEnabled(bool bInEnabled)
```

AST · строки 75–93

```
77 Объявляет — URCSignatureRegistry* Registry;
79 Объявляет — FRCSignatureField* Field = FindFieldMutable(&Registry);
80 Если (!Field || Field->bEnabled == bInEnabled)
82   Завершает вызов без значения
85 Вызывает check(Registry)
87 Объявляет — FScopedTransaction Transaction(bInEnabled ? LOCTEXT("EnableField", "Enable Field") : LOCTEXT("DisableField", "Disable Field"));
91 Вызывает Registry->Modify()
92 Записывает в Field->bEnabled значение bInEnabled
```

<a id="sym-898049"></a>

## FRCSignatureTreeFieldItem::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 95 · function

```
FText FRCSignatureTreeFieldItem::GetDisplayNameText() const
```

AST · строки 95–102

```
97 Если (const FRCSignatureField* Field = FindField())
99   Возвращает FText::FromName(Field->FieldPath.GetFieldName())
101 Возвращает FText::GetEmpty()
```

<a id="sym-898050"></a>

## FRCSignatureTreeFieldItem::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 104 · function

```
FText FRCSignatureTreeFieldItem::GetDescription() const
```

AST · строки 104–117

```
106 Объявляет — const FRCSignatureField* Field = FindField();
107 Если (!Field)
109   Возвращает FText::GetEmpty()
112 Объявляет — FFormatNamedArguments Arguments;
113 Вызывает Arguments.Add(TEXT("ObjectPath"), FText::FromString(Field->ObjectRelativePath))
114 Вызывает Arguments.Add(TEXT("ClassPath"), FText::FromString(Field->SupportedClass.ToString()))
116 Возвращает FText::Format(LOCTEXT("DescriptionFormat", "{ObjectPath} ({ClassPath})"), MoveTemp(Arguments))
```

<a id="sym-898051"></a>

## FRCSignatureTreeFieldItem::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 119 · function

```
int32 FRCSignatureTreeFieldItem::RemoveFromRegistry()
```

AST · строки 119–147

```
121 Объявляет — URCSignatureRegistry* Registry;
123 Объявляет — FRCSignature* Signature = FindParentSignature(&Registry);
124 Если (!Signature || !Signature->Fields.IsValidIndex(FieldIndex))
126   Возвращает 0
129 Вызывает check(Registry)
131 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveField", "Remove Field"));
132 Вызывает Registry->Modify()
133 Вызывает Signature->Fields.RemoveAt(FieldIndex)
136 Вызывает ForEachSiblingFieldItem( [RemovedFieldIndex = FieldIndex](const TSharedPtr<FRCSignatureTreeFieldItem>& InSiblingItem) { if (InSiblingItem->FieldIndex > RemovedFieldIndex) { --InSiblingItem->FieldIndex; InSiblingItem->RebuildPath(); } })
146 Возвращает 1
```

<a id="sym-898052"></a>

## FRCSignatureTreeFieldItem::RemoveFromRegistry::__anon95a4392d0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 138 · function

```
FRCSignatureTreeFieldItem::RemoveFromRegistry::__anon95a4392d0102(const TSharedPtr<FRCSignatureTreeFieldItem>& InSiblingItem)
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [RemovedFieldIndex = FieldIndex]
139 Если (InSiblingItem->FieldIndex > RemovedFieldIndex)
141   Операция — --InSiblingItem->FieldIndex
142   Вызывает InSiblingItem->RebuildPath()
```

<a id="sym-898053"></a>

## FRCSignatureTreeFieldItem::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 149 · function

```
void FRCSignatureTreeFieldItem::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

AST · строки 149–164

```
151 Объявляет — const FRCSignatureField* Field = FindField();
152 Если (!Field)
154   Завершает вызов без значения
157 Объявляет — const TSharedPtr<SRCSignatureTree> SignatureTree = GetSignatureTree();
159 Вызывает OutChildren.Reserve(OutChildren.Num() + Field->Actions.Num())
160 Цикл — for (int32 ActionIndex = 0; ActionIndex < Field->Actions.Num(); ++ActionIndex)
162   Вызывает OutChildren.Add(MakeShared<FRCSignatureTreeActionItem>(ActionIndex, SignatureTree))
```

<a id="sym-898054"></a>

## FRCSignatureTreeFieldItem::GetParentSignatureItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 166 · function

```
TSharedPtr<FRCSignatureTreeSignatureItem> FRCSignatureTreeFieldItem::GetParentSignatureItem() const
```

AST · строки 166–173

```
168 Если (TSharedPtr<FRCSignatureTreeItemBase> Parent = GetParent())
170   Возвращает Parent->MutableCast<FRCSignatureTreeSignatureItem>()
172 Возвращает nullptr
```

<a id="sym-898055"></a>

## FRCSignatureTreeFieldItem::FindParentSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 175 · function

```
FRCSignature * FRCSignatureTreeFieldItem::FindParentSignature(URCSignatureRegistry ** OutRegistry)
```

AST · строки 175–196

```
177 Объявляет — TSharedPtr<FRCSignatureTreeSignatureItem> ParentSignatureItem = GetParentSignatureItem();
178 Если (!ParentSignatureItem.IsValid())
180   Возвращает nullptr
183 Объявляет — URCSignatureRegistry* Registry = ParentSignatureItem->GetRegistry();
185 Объявляет — FRCSignature* Signature = ParentSignatureItem->FindSignatureMutable(Registry);
186 Если (!Signature)
188   Возвращает nullptr
191 Если (OutRegistry)
193   Записывает в *OutRegistry значение Registry
195 Возвращает Signature
```

<a id="sym-898056"></a>

## FRCSignatureTreeFieldItem::ForEachSiblingFieldItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 198 · function

```
void FRCSignatureTreeFieldItem::ForEachSiblingFieldItem(TFunctionRef<void (const TSharedPtr<FRCSignatureTreeFieldItem> &)> InCallable)
```

AST · строки 198–213

```
200 Если (TSharedPtr<FRCSignatureTreeSignatureItem> ParentSignatureItem = GetParentSignatureItem())
202   Вызывает ParentSignatureItem->VisitChildren( [&InCallable](const TSharedPtr<FRCSignatureTreeItemBase>& InChildItem) { if (const TSharedPtr<FRCSignatureTreeFieldItem> FieldItem = InChildItem->MutableCast<FRCSignatureTreeFieldItem>()) { InCallable(FieldItem); } return true; // Continue iteration } , /*bRecursive*/ false)
```

<a id="sym-898057"></a>

## FRCSignatureTreeFieldItem::ForEachSiblingFieldItem::__anon95a4392d0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.cpp, строка 204 · function

```
FRCSignatureTreeFieldItem::ForEachSiblingFieldItem::__anon95a4392d0202(const TSharedPtr<FRCSignatureTreeItemBase>& InChildItem)
```

Лямбда AST · строки 204–210

```
203 Захват лямбды — [&InCallable]
205 Если (const TSharedPtr<FRCSignatureTreeFieldItem> FieldItem = InChildItem->MutableCast<FRCSignatureTreeFieldItem>())
207   Вызывает InCallable(FieldItem)
209 Возвращает true
```

<a id="sym-898058"></a>

## FRCSignatureTreeFieldItem::FRCSignatureTreeFieldItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 18 · prototype

```
FRCSignatureTreeFieldItem::FRCSignatureTreeFieldItem(int32 InFieldIndex,const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

[Разбор связанной реализации](symbols-0899.md#sym-898042)

<a id="sym-898059"></a>

## FRCSignatureTreeFieldItem::FindField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 20 · prototype

```
const FRCSignatureField * FRCSignatureTreeFieldItem::FindField() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898043)

<a id="sym-898060"></a>

## FRCSignatureTreeFieldItem::FindFieldMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 22 · prototype

```
FRCSignatureField * FRCSignatureTreeFieldItem::FindFieldMutable(URCSignatureRegistry ** OutRegistry)
```

[Разбор связанной реализации](symbols-0899.md#sym-898044)

<a id="sym-898061"></a>

## FRCSignatureTreeFieldItem::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 24 · prototype

```
void FRCSignatureTreeFieldItem::AddAction(const UScriptStruct * InActionType)
```

[Разбор связанной реализации](symbols-0899.md#sym-898045)

<a id="sym-898062"></a>

## FRCSignatureTreeFieldItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 28 · prototype

```
void FRCSignatureTreeFieldItem::BuildPathSegment(FStringBuilderBase & InStringBuilder) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898046)

Комментарий исходника

```
~ Begin FRCSignatureTreeItemBase
```

<a id="sym-898063"></a>

## FRCSignatureTreeFieldItem::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 29 · prototype

```
TOptional<bool> FRCSignatureTreeFieldItem::IsEnabled() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898047)

<a id="sym-898064"></a>

## FRCSignatureTreeFieldItem::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 30 · prototype

```
void FRCSignatureTreeFieldItem::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0899.md#sym-898048)

<a id="sym-898065"></a>

## FRCSignatureTreeFieldItem::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 31 · prototype

```
FText FRCSignatureTreeFieldItem::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898049)

<a id="sym-898066"></a>

## FRCSignatureTreeFieldItem::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 32 · prototype

```
FText FRCSignatureTreeFieldItem::GetDescription() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898050)

<a id="sym-898067"></a>

## FRCSignatureTreeFieldItem::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 33 · prototype

```
int32 FRCSignatureTreeFieldItem::RemoveFromRegistry()
```

[Разбор связанной реализации](symbols-0899.md#sym-898051)

<a id="sym-898068"></a>

## FRCSignatureTreeFieldItem::GetItemType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 34 · function

```
ERCSignatureTreeItemType FRCSignatureTreeFieldItem::GetItemType() const
```

AST · строки 34–34

```
34 Возвращает StaticItemType
```

<a id="sym-898069"></a>

## FRCSignatureTreeFieldItem::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 35 · prototype

```
void FRCSignatureTreeFieldItem::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898053)

<a id="sym-898070"></a>

## FRCSignatureTreeFieldItem::GetParentSignatureItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 39 · prototype

```
TSharedPtr<FRCSignatureTreeSignatureItem> FRCSignatureTreeFieldItem::GetParentSignatureItem() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898054)

<a id="sym-898071"></a>

## FRCSignatureTreeFieldItem::FindParentSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 41 · prototype

```
FRCSignature * FRCSignatureTreeFieldItem::FindParentSignature(URCSignatureRegistry ** OutRegistry)
```

[Разбор связанной реализации](symbols-0899.md#sym-898055)

<a id="sym-898072"></a>

## FRCSignatureTreeFieldItem::ForEachSiblingFieldItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeFieldItem.h, строка 44 · prototype

```
void FRCSignatureTreeFieldItem::ForEachSiblingFieldItem(TFunctionRef<void (const TSharedPtr<FRCSignatureTreeFieldItem> &)> InCallable)
```

[Разбор связанной реализации](symbols-0899.md#sym-898056)

Комментарий исходника

```
Iterates each field item sibling
```

<a id="sym-898073"></a>

## FRCSignatureTreeItemBase::FRCSignatureTreeItemBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 10 · function

```
FRCSignatureTreeItemBase::FRCSignatureTreeItemBase(const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

AST · строки 10–14

```
11 Инициализирует — : FRCLogicModeBase(InSignatureTree ? InSignatureTree->GetRemoteControlPanel() : nullptr) , SignatureTreeWeak(InSignatureTree)
13 Пустое тело функции.
```

<a id="sym-898074"></a>

## FRCSignatureTreeItemBase::AddTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 16 · function

```
void FRCSignatureTreeItemBase::AddTreeViewFlags(ERCSignatureTreeItemViewFlags InFlags)
```

Передаёт управление EnumAddFlags с аргументами TreeViewFlags, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает EnumAddFlags(TreeViewFlags, InFlags)
```

<a id="sym-898075"></a>

## FRCSignatureTreeItemBase::RemoveTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 21 · function

```
void FRCSignatureTreeItemBase::RemoveTreeViewFlags(ERCSignatureTreeItemViewFlags InFlags)
```

Передаёт управление EnumRemoveFlags с аргументами TreeViewFlags, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает EnumRemoveFlags(TreeViewFlags, InFlags)
```

<a id="sym-898076"></a>

## FRCSignatureTreeItemBase::HasAnyTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 26 · function

```
bool FRCSignatureTreeItemBase::HasAnyTreeViewFlags(ERCSignatureTreeItemViewFlags InFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами TreeViewFlags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает EnumHasAnyFlags(TreeViewFlags, InFlags)
```

<a id="sym-898077"></a>

## FRCSignatureTreeItemBase::SetSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 31 · function

```
void FRCSignatureTreeItemBase::SetSelected(bool bInSelected,bool bInIsMultiSelection)
```

AST · строки 31–37

```
33 Если (TSharedPtr<FRCSignatureTreeItemSelection> Selection = GetRootSelection())
35   Вызывает Selection->SetSelected(SharedThis(this), bInSelected, bInIsMultiSelection)
```

<a id="sym-898078"></a>

## FRCSignatureTreeItemBase::IsSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 39 · function

```
bool FRCSignatureTreeItemBase::IsSelected() const
```

AST · строки 39–46

```
41 Если (TSharedPtr<FRCSignatureTreeItemSelection> Selection = GetRootSelection())
43   Возвращает Selection->IsSelected(SharedThis(this))
45 Возвращает false
```

<a id="sym-898079"></a>

## FRCSignatureTreeItemBase::RebuildChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 48 · function

```
void FRCSignatureTreeItemBase::RebuildChildren()
```

AST · строки 48–73

```
51 Объявляет — TMap<FName, TSharedPtr<FRCSignatureTreeItemBase>> OldChildren;
52 Вызывает OldChildren.Reserve(Children.Num())
53 Перебор — for (const TSharedPtr<FRCSignatureTreeItemBase>& Child : Children)
55   Вызывает OldChildren.Add(Child->GetPathId(), Child)
58 Вызывает Children.Reset()
59 Вызывает GenerateChildren(Children)
61 Объявляет — TSharedRef<FRCSignatureTreeItemBase> This = SharedThis(this);
62 Перебор — for (const TSharedPtr<FRCSignatureTreeItemBase>& Child : Children)
64   Вызывает Child->Initialize(This)
65   Если (TSharedPtr<FRCSignatureTreeItemBase>* OldChild = OldChildren.Find(Child->GetPathId()))
67     Вызывает Child->RestoreFrom(*OldChild)
69   Вызывает Child->RebuildChildren()
72 Вызывает PostChildrenRebuild()
```

<a id="sym-898080"></a>

## FRCSignatureTreeItemBase::VisitChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 75 · function

```
void FRCSignatureTreeItemBase::VisitChildren(TFunctionRef<bool (const TSharedPtr<FRCSignatureTreeItemBase> &)> InCallable,bool bInRecursive)
```

AST · строки 75–89

```
77 Перебор — for (const TSharedPtr<FRCSignatureTreeItemBase>& Child : Children)
79   Если (!InCallable(Child))
81     Выходит из ближайшего цикла или switch — break;
84   Если (bInRecursive)
86     Вызывает Child->VisitChildren(InCallable, /*bRecursive*/true)
```

<a id="sym-898081"></a>

## FRCSignatureTreeItemBase::RebuildPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 91 · function

```
void FRCSignatureTreeItemBase::RebuildPath()
```

AST · строки 91–103

```
93 Записывает в Path значение BuildPath()
96 Вызывает VisitChildren( [](const TSharedPtr<FRCSignatureTreeItemBase>& InChild) { InChild->RebuildPath(); return true; // continue iteration } , /*bRecursive*/false)
```

<a id="sym-898082"></a>

## FRCSignatureTreeItemBase::RebuildPath::__anon3e0482e40102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 98 · function

```
FRCSignatureTreeItemBase::RebuildPath::__anon3e0482e40102(const TSharedPtr<FRCSignatureTreeItemBase>& InChild)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — []
99 Вызывает InChild->RebuildPath()
100 Возвращает true
```

<a id="sym-898083"></a>

## FRCSignatureTreeItemBase::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 105 · function

```
void FRCSignatureTreeItemBase::Initialize(const TSharedPtr<FRCSignatureTreeItemBase> & InParent)
```

AST · строки 105–110

```
107 Записывает в ParentWeak значение InParent
108 Записывает в SelectionWeak значение GetRootSelection()
109 Записывает в Path значение BuildPath()
```

<a id="sym-898084"></a>

## FRCSignatureTreeItemBase::RestoreFrom

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 112 · function

```
void FRCSignatureTreeItemBase::RestoreFrom(const TSharedPtr<FRCSignatureTreeItemBase> & InOldItem)
```

AST · строки 112–121

```
114 Если (InOldItem.IsValid())
118   Записывает в TreeViewFlags значение InOldItem->GetTreeViewFlags()
119   Записывает в Children значение InOldItem->GetChildren()
```

<a id="sym-898085"></a>

## FRCSignatureTreeItemBase::GetRootSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 123 · function

```
TSharedPtr<FRCSignatureTreeItemSelection> FRCSignatureTreeItemBase::GetRootSelection() const
```

AST · строки 123–151

```
125 Объявляет — TSharedPtr<FRCSignatureTreeItemSelection> Selection = SelectionWeak.Pin();
126 Если (Selection.IsValid())
128   Возвращает Selection
131 Объявляет — TSharedPtr<const FRCSignatureTreeItemBase> Parent = GetParent();
132 Если (!Parent.IsValid())
134   Возвращает nullptr
137 Цикл с условием — while (Parent->GetParent().IsValid())
139   Записывает в Parent значение Parent->GetParent()
142 Объявляет — TSharedPtr<const FRCSignatureTreeRootItem> RootItem = Parent->Cast<FRCSignatureTreeRootItem>();
143 Если (!RootItem.IsValid())
145   Возвращает nullptr
148 Записывает в Selection значение RootItem->GetSelection()
149 Записывает в SelectionWeak значение Selection
150 Возвращает Selection
```

<a id="sym-898086"></a>

## FRCSignatureTreeItemBase::BuildPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 153 · function

```
FName FRCSignatureTreeItemBase::BuildPath() const
```

AST · строки 153–185

```
156 Объявляет — TArray<const FRCSignatureTreeItemBase*, TInlineAllocator<3>> AncestorItems;
160 Объявляет — const FRCSignatureTreeItemBase* CurrentItem = this;
161 Цикл с условием — while (CurrentItem)
163   Вызывает AncestorItems.Add(CurrentItem)
164   Записывает в CurrentItem значение CurrentItem->GetParent().Get()
172 Объявляет — TStringBuilder<40> PathBuilder;
175 Перебор — for (const FRCSignatureTreeItemBase* Item : ReverseIterate(AncestorItems))
177   Если (PathBuilder.Len() > 0)
179     Операция — PathBuilder << TEXT(".")
181   Вызывает Item->BuildPathSegment(PathBuilder)
184 Возвращает PathBuilder.ToString()
```

<a id="sym-898087"></a>

## FRCSignatureTreeItemBase::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.cpp, строка 187 · function

```
int32 FRCSignatureTreeItemBase::RemoveModel()
```

Возвращает результат RemoveFromRegistry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает RemoveFromRegistry()
```

<a id="sym-898088"></a>

## FRCSignatureTreeItemBase::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 43 · function

```
TSharedRef<T> FRCSignatureTreeItemBase::Create(const TSharedPtr<FRCSignatureTreeItemBase> & InParent,ArgTypes &&...InArgs)
```

AST · строки 43–48

```
45 Объявляет — TSharedRef<T> Item = MakeShared<T>(Forward<ArgTypes>(InArgs)...);
46 Вызывает Item->Initialize(InParent)
47 Возвращает Item
```

<a id="sym-898089"></a>

## FRCSignatureTreeItemBase::FRCSignatureTreeItemBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 50 · prototype

```
FRCSignatureTreeItemBase::FRCSignatureTreeItemBase(const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

[Разбор связанной реализации](symbols-0899.md#sym-898073)

<a id="sym-898090"></a>

## FRCSignatureTreeItemBase::GetModelType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 52 · function

```
FName FRCSignatureTreeItemBase::GetModelType() const
```

AST · строки 52–55

```
54 Возвращает SignatureTreeItemName
```

<a id="sym-898091"></a>

## FRCSignatureTreeItemBase::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 57 · prototype

```
int32 FRCSignatureTreeItemBase::RemoveModel()
```

[Разбор связанной реализации](symbols-0899.md#sym-898087)

<a id="sym-898092"></a>

## FRCSignatureTreeItemBase::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 59 · function

```
TOptional<bool> FRCSignatureTreeItemBase::IsEnabled() const
```

AST · строки 59–62

```
61 Возвращает TOptional<bool>()
```

<a id="sym-898093"></a>

## FRCSignatureTreeItemBase::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 64 · function

```
void FRCSignatureTreeItemBase::SetEnabled(bool bInEnabled)
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-898094"></a>

## FRCSignatureTreeItemBase::GetPathId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 68 · function

```
FName FRCSignatureTreeItemBase::GetPathId() const
```

AST · строки 68–71

```
70 Возвращает Path
```

<a id="sym-898095"></a>

## FRCSignatureTreeItemBase::GetTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 73 · function

```
ERCSignatureTreeItemViewFlags FRCSignatureTreeItemBase::GetTreeViewFlags() const
```

AST · строки 73–76

```
75 Возвращает TreeViewFlags
```

<a id="sym-898096"></a>

## FRCSignatureTreeItemBase::AddTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 78 · prototype

```
void FRCSignatureTreeItemBase::AddTreeViewFlags(ERCSignatureTreeItemViewFlags InFlags)
```

[Разбор связанной реализации](symbols-0899.md#sym-898074)

<a id="sym-898097"></a>

## FRCSignatureTreeItemBase::RemoveTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 80 · prototype

```
void FRCSignatureTreeItemBase::RemoveTreeViewFlags(ERCSignatureTreeItemViewFlags InFlags)
```

[Разбор связанной реализации](symbols-0899.md#sym-898075)

<a id="sym-898098"></a>

## FRCSignatureTreeItemBase::HasAnyTreeViewFlags

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 82 · prototype

```
bool FRCSignatureTreeItemBase::HasAnyTreeViewFlags(ERCSignatureTreeItemViewFlags InFlags) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898076)

<a id="sym-898099"></a>

## FRCSignatureTreeItemBase::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 84 · function

```
FText FRCSignatureTreeItemBase::GetDisplayNameText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FText::GetEmpty()
```

<a id="sym-898100"></a>

## FRCSignatureTreeItemBase::SetRenaming

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 89 · function

```
void FRCSignatureTreeItemBase::SetRenaming(bool bInRenaming)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-898101"></a>

## FRCSignatureTreeItemBase::GetOnRenameStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 97 · function

```
TMulticastDelegateRegistration<void (bool)> * FRCSignatureTreeItemBase::GetOnRenameStateChanged() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 97–100

```
99 Возвращает nullptr
```

<a id="sym-898102"></a>

## FRCSignatureTreeItemBase::SetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 102 · function

```
void FRCSignatureTreeItemBase::SetDisplayNameText(const FText & InText)
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-898103"></a>

## FRCSignatureTreeItemBase::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 106 · function

```
FText FRCSignatureTreeItemBase::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FText::GetEmpty()
```

<a id="sym-898104"></a>

## FRCSignatureTreeItemBase::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 111 · function

```
int32 FRCSignatureTreeItemBase::RemoveFromRegistry()
```

AST · строки 111–114

```
113 Возвращает 0
```

<a id="sym-898105"></a>

## FRCSignatureTreeItemBase::SetSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 116 · prototype

```
void FRCSignatureTreeItemBase::SetSelected(bool bInSelected,bool bInIsMultiSelection)
```

[Разбор связанной реализации](symbols-0899.md#sym-898077)

<a id="sym-898106"></a>

## FRCSignatureTreeItemBase::IsSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 118 · prototype

```
bool FRCSignatureTreeItemBase::IsSelected() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898078)

<a id="sym-898107"></a>

## FRCSignatureTreeItemBase::MakeSelectionStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 121 · function

```
TSharedPtr<FStructOnScope> FRCSignatureTreeItemBase::MakeSelectionStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–124

```
123 Возвращает nullptr
```

<a id="sym-898108"></a>

## FRCSignatureTreeItemBase::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 127 · function

```
void FRCSignatureTreeItemBase::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-898109"></a>

## FRCSignatureTreeItemBase::GetItemType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 131 · function

```
ERCSignatureTreeItemType FRCSignatureTreeItemBase::GetItemType() const
```

AST · строки 131–134

```
133 Возвращает ERCSignatureTreeItemType::Undefined
```

<a id="sym-898110"></a>

## FRCSignatureTreeItemBase::MutableCast

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 137 · function

```
TSharedPtr<InItemType> FRCSignatureTreeItemBase::MutableCast()
```

AST · строки 137–144

```
139 Если (GetItemType() == InItemType::StaticItemType)
141   Возвращает StaticCastSharedRef<InItemType>(SharedThis(this))
143 Возвращает nullptr
```

<a id="sym-898111"></a>

## FRCSignatureTreeItemBase::Cast

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 147 · function

```
TSharedPtr<const InItemType> FRCSignatureTreeItemBase::Cast() const
```

AST · строки 147–154

```
149 Если (GetItemType() == InItemType::StaticItemType)
151   Возвращает StaticCastSharedRef<const InItemType>(SharedThis(this))
153 Возвращает nullptr
```

<a id="sym-898112"></a>

## FRCSignatureTreeItemBase::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 156 · function

```
TConstArrayView<TSharedPtr<FRCSignatureTreeItemBase>> FRCSignatureTreeItemBase::GetChildren() const
```

AST · строки 156–159

```
158 Возвращает Children
```

<a id="sym-898113"></a>

## FRCSignatureTreeItemBase::GetParent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 161 · function

```
TSharedPtr<FRCSignatureTreeItemBase> FRCSignatureTreeItemBase::GetParent() const
```

Возвращает результат ParentWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает ParentWeak.Pin()
```

<a id="sym-898114"></a>

## FRCSignatureTreeItemBase::GetSignatureTree

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 166 · function

```
TSharedPtr<SRCSignatureTree> FRCSignatureTreeItemBase::GetSignatureTree() const
```

Возвращает результат SignatureTreeWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает SignatureTreeWeak.Pin()
```

<a id="sym-898115"></a>

## FRCSignatureTreeItemBase::RebuildChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 171 · prototype

```
void FRCSignatureTreeItemBase::RebuildChildren()
```

[Разбор связанной реализации](symbols-0899.md#sym-898079)

<a id="sym-898116"></a>

## FRCSignatureTreeItemBase::VisitChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 173 · prototype

```
void FRCSignatureTreeItemBase::VisitChildren(TFunctionRef<bool (const TSharedPtr<FRCSignatureTreeItemBase> &)> InCallable,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0899.md#sym-898080)

<a id="sym-898117"></a>

## FRCSignatureTreeItemBase::RebuildPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 177 · prototype

```
void FRCSignatureTreeItemBase::RebuildPath()
```

[Разбор связанной реализации](symbols-0899.md#sym-898081)

Комментарий исходника

```
Called when needing to recalculate a new path to the item
```

<a id="sym-898118"></a>

## FRCSignatureTreeItemBase::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 179 · function

```
void FRCSignatureTreeItemBase::BuildPathSegment(FStringBuilderBase & InBuilder) const
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-898119"></a>

## FRCSignatureTreeItemBase::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 183 · function

```
void FRCSignatureTreeItemBase::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-898120"></a>

## FRCSignatureTreeItemBase::PostChildrenRebuild

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 187 · function

```
void FRCSignatureTreeItemBase::PostChildrenRebuild()
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-898121"></a>

## FRCSignatureTreeItemBase::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 192 · prototype

```
void FRCSignatureTreeItemBase::Initialize(const TSharedPtr<FRCSignatureTreeItemBase> & InParent)
```

[Разбор связанной реализации](symbols-0899.md#sym-898083)

<a id="sym-898122"></a>

## FRCSignatureTreeItemBase::RestoreFrom

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 194 · prototype

```
void FRCSignatureTreeItemBase::RestoreFrom(const TSharedPtr<FRCSignatureTreeItemBase> & InOldItem)
```

[Разбор связанной реализации](symbols-0899.md#sym-898084)

<a id="sym-898123"></a>

## FRCSignatureTreeItemBase::GetRootSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 196 · prototype

```
TSharedPtr<FRCSignatureTreeItemSelection> FRCSignatureTreeItemBase::GetRootSelection() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898085)

<a id="sym-898124"></a>

## FRCSignatureTreeItemBase::BuildPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeItemBase.h, строка 199 · prototype

```
FName FRCSignatureTreeItemBase::BuildPath() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898086)

Комментарий исходника

```
Builds the path from the root to the item. Each item will be its own segment delimited by a dot
```

<a id="sym-898125"></a>

## FRCSignatureTreeRootItem::FRCSignatureTreeRootItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.cpp, строка 10 · function

```
FRCSignatureTreeRootItem::FRCSignatureTreeRootItem(const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

AST · строки 10–15

```
11 Инициализирует — : FRCSignatureTreeItemBase(InSignatureTree) , Selection(MakeShared<FRCSignatureTreeItemSelection>())
14 Записывает в SelectionWeak значение Selection
```

<a id="sym-898126"></a>

## FRCSignatureTreeRootItem::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.cpp, строка 17 · function

```
void FRCSignatureTreeRootItem::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

AST · строки 17–38

```
19 Объявляет — TSharedPtr<SRCSignatureTree> SignatureTree = GetSignatureTree();
20 Если (!SignatureTree.IsValid())
22   Завершает вызов без значения
25 Объявляет — URCSignatureRegistry* SignatureRegistry = SignatureTree->GetSignatureRegistry();
26 Если (!SignatureRegistry)
28   Завершает вызов без значения
31 Объявляет — TConstArrayView<FRCSignature> Signatures = SignatureRegistry->GetSignatures();
32 Вызывает OutChildren.Reserve(OutChildren.Num() + Signatures.Num())
34 Перебор — for (const FRCSignature& Signature : Signatures)
36   Вызывает OutChildren.Add(MakeShared<FRCSignatureTreeSignatureItem>(Signature, SignatureTree))
```

<a id="sym-898127"></a>

## FRCSignatureTreeRootItem::PostChildrenRebuild

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.cpp, строка 40 · function

```
void FRCSignatureTreeRootItem::PostChildrenRebuild()
```

AST · строки 40–43

```
42 Вызывает Selection->RecacheSelectedItems(SharedThis(this))
```

<a id="sym-898128"></a>

## FRCSignatureTreeRootItem::FRCSignatureTreeRootItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 18 · prototype

```
FRCSignatureTreeRootItem::FRCSignatureTreeRootItem(const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

[Разбор связанной реализации](symbols-0899.md#sym-898125)

<a id="sym-898129"></a>

## FRCSignatureTreeRootItem::GetChildrenMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 20 · function

```
TArray<TSharedPtr<FRCSignatureTreeItemBase>> & FRCSignatureTreeRootItem::GetChildrenMutable()
```

Границы Ctags · строки 20–23

```
22 Возвращает Children
```

<a id="sym-898130"></a>

## FRCSignatureTreeRootItem::GetSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 25 · function

```
const TSharedRef<FRCSignatureTreeItemSelection> & FRCSignatureTreeRootItem::GetSelection() const
```

Границы Ctags · строки 25–28

```
27 Возвращает Selection
```

<a id="sym-898131"></a>

## FRCSignatureTreeRootItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 32 · function

```
void FRCSignatureTreeRootItem::BuildPathSegment(FStringBuilderBase & InBuilder) const
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-898132"></a>

## FRCSignatureTreeRootItem::GetItemType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 33 · function

```
ERCSignatureTreeItemType FRCSignatureTreeRootItem::GetItemType() const
```

AST · строки 33–33

```
33 Возвращает StaticItemType
```

<a id="sym-898133"></a>

## FRCSignatureTreeRootItem::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 34 · prototype

```
void FRCSignatureTreeRootItem::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898126)

<a id="sym-898134"></a>

## FRCSignatureTreeRootItem::PostChildrenRebuild

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeRootItem.h, строка 35 · prototype

```
void FRCSignatureTreeRootItem::PostChildrenRebuild()
```

[Разбор связанной реализации](symbols-0899.md#sym-898127)

<a id="sym-898135"></a>

## FRCSignatureTreeSignatureItem::FRCSignatureTreeSignatureItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 16 · function

```
FRCSignatureTreeSignatureItem::FRCSignatureTreeSignatureItem(const FRCSignature & InSignature,const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

AST · строки 16–24

```
17 Инициализирует — : FRCSignatureTreeItemBase(InSignatureTree) , SignatureId(InSignature.Id)
20 Если (URemoteControlPreset* Preset = GetPreset())
22   Записывает в RegistryWeak значение Preset->GetSignatureRegistry()
```

<a id="sym-898136"></a>

## FRCSignatureTreeSignatureItem::GetSignatureId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 26 · function

```
const FGuid & FRCSignatureTreeSignatureItem::GetSignatureId() const
```

Границы Ctags · строки 26–29

```
28 Возвращает SignatureId
```

<a id="sym-898137"></a>

## FRCSignatureTreeSignatureItem::GetRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 31 · function

```
URCSignatureRegistry * FRCSignatureTreeSignatureItem::GetRegistry() const
```

Возвращает результат RegistryWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает RegistryWeak.Get()
```

<a id="sym-898138"></a>

## FRCSignatureTreeSignatureItem::FindSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 36 · function

```
const FRCSignature * FRCSignatureTreeSignatureItem::FindSignature() const
```

AST · строки 36–43

```
38 Если (URCSignatureRegistry* SignatureRegistry = GetRegistry())
40   Возвращает SignatureRegistry->FindSignature(SignatureId)
42 Возвращает nullptr
```

<a id="sym-898139"></a>

## FRCSignatureTreeSignatureItem::FindSignatureMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 45 · function

```
FRCSignature * FRCSignatureTreeSignatureItem::FindSignatureMutable(URCSignatureRegistry * InRegistry)
```

AST · строки 45–52

```
47 Если (InRegistry)
49   Возвращает InRegistry->FindSignatureMutable(SignatureId)
51 Возвращает nullptr
```

<a id="sym-898140"></a>

## FRCSignatureTreeSignatureItem::AddField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 54 · function

```
bool FRCSignatureTreeSignatureItem::AddField(URCSignatureRegistry * InRegistry,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 54–78

```
56 Объявляет — FRCSignature* Signature = FindSignatureMutable(InRegistry);
57 Если (!Signature)
59   Возвращает false
62 Объявляет — TArray<FRCSignatureField, TInlineAllocator<1>> Fields;
64 Объявляет — TArray<UObject*> OuterObjects;
65 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
66 Вызывает Fields.Reserve(OuterObjects.Num())
68 Объявляет — const FRCFieldPathInfo PathInfo(InPropertyHandle->GeneratePathToProperty(), /*bSkipDuplicates*/true);
69 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
71 Перебор — for (UObject* OuterObject : OuterObjects)
73   Вызывает Fields.Emplace(FRCSignatureField::CreateField(PathInfo, OuterObject, Property))
77 Возвращает Signature->AddFields(Fields) > 0
```

<a id="sym-898141"></a>

## FRCSignatureTreeSignatureItem::ApplySignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 80 · function

```
void FRCSignatureTreeSignatureItem::ApplySignature(TConstArrayView<TWeakObjectPtr<UObject>> InObjects)
```

AST · строки 80–118

```
82 Если (InObjects.IsEmpty())
84   Завершает вызов без значения
87 Объявляет — URemoteControlPreset* Preset = GetPreset();
88 Если (!Preset)
90   Завершает вызов без значения
93 Объявляет — const FRCSignature* Signature = FindSignature();
94 Если (!Signature || !Signature->bEnabled)
96   Завершает вызов без значения
99 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplySignature", "Apply Signature"));
101 Объявляет — int32 AffectedCount = Signature->ApplySignature(Preset, InObjects);
103 Если (AffectedCount > 0)
105   Объявляет — const FText MessageFormat = LOCTEXT("SignatureAppliedMessage", "Signature applied to {0} property entities.");
107   Объявляет — FNotificationInfo NotificationInfo(FText::Format(MessageFormat, FText::AsNumber(AffectedCount)));
108   Записывает в NotificationInfo.ExpireDuration значение 3.f
109   Записывает в NotificationInfo.bFireAndForget значение true
111   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
113 Иначе
116   Вызывает Transaction.Cancel()
```

<a id="sym-898142"></a>

## FRCSignatureTreeSignatureItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 120 · function

```
void FRCSignatureTreeSignatureItem::BuildPathSegment(FStringBuilderBase & InBuilder) const
```

Передаёт управление SignatureId.AppendString с аргументами InBuilder, EGuidFormats::DigitsLower. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает SignatureId.AppendString(InBuilder, EGuidFormats::DigitsLower)
```

<a id="sym-898143"></a>

## FRCSignatureTreeSignatureItem::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 125 · function

```
TOptional<bool> FRCSignatureTreeSignatureItem::IsEnabled() const
```

AST · строки 125–132

```
127 Если (const FRCSignature* Signature = FindSignature())
129   Возвращает Signature->bEnabled
131 Возвращает TOptional<bool>()
```

<a id="sym-898144"></a>

## FRCSignatureTreeSignatureItem::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 134 · function

```
void FRCSignatureTreeSignatureItem::SetEnabled(bool bInEnabled)
```

AST · строки 134–150

```
136 Объявляет — URCSignatureRegistry* SignatureRegistry = GetRegistry();
138 Объявляет — FRCSignature* Signature = FindSignatureMutable(SignatureRegistry);
139 Если (!Signature || Signature->bEnabled == bInEnabled)
141   Завершает вызов без значения
144 Объявляет — FScopedTransaction Transaction(bInEnabled ? LOCTEXT("EnableSignature", "Enable Signature") : LOCTEXT("DisableSignature", "Disable Signature"));
148 Вызывает SignatureRegistry->Modify()
149 Записывает в Signature->bEnabled значение bInEnabled
```

<a id="sym-898145"></a>

## FRCSignatureTreeSignatureItem::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 152 · function

```
FText FRCSignatureTreeSignatureItem::GetDisplayNameText() const
```

AST · строки 152–159

```
154 Если (const FRCSignature* Signature = FindSignature())
156   Возвращает Signature->DisplayName
158 Возвращает FText::GetEmpty()
```

<a id="sym-898146"></a>

## FRCSignatureTreeSignatureItem::SetRenaming

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 161 · function

```
void FRCSignatureTreeSignatureItem::SetRenaming(bool bInRenaming)
```

AST · строки 161–168

```
163 Если (bRenaming != bInRenaming)
165   Записывает в bRenaming значение bInRenaming
166   Вызывает OnRenameStateChangedDelegate.Broadcast(bInRenaming)
```

<a id="sym-898147"></a>

## FRCSignatureTreeSignatureItem::GetOnRenameStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 170 · function

```
TMulticastDelegateRegistration<void (bool)> * FRCSignatureTreeSignatureItem::GetOnRenameStateChanged() const
```

Применяет унарный оператор & к OnRenameStateChangedDelegate и возвращает результат.

AST · строки 170–173

```
172 Возвращает &OnRenameStateChangedDelegate
```

<a id="sym-898148"></a>

## FRCSignatureTreeSignatureItem::SetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 175 · function

```
void FRCSignatureTreeSignatureItem::SetDisplayNameText(const FText & InText)
```

AST · строки 175–188

```
177 Объявляет — URCSignatureRegistry* SignatureRegistry = GetRegistry();
179 Объявляет — FRCSignature* Signature = FindSignatureMutable(SignatureRegistry);
180 Если (!Signature || Signature->DisplayName.EqualTo(InText))
182   Завершает вызов без значения
185 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSignatureName", "Set Signature Name"));
186 Вызывает SignatureRegistry->Modify()
187 Записывает в Signature->DisplayName значение InText
```

<a id="sym-898149"></a>

## FRCSignatureTreeSignatureItem::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 190 · function

```
FText FRCSignatureTreeSignatureItem::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FText::GetEmpty()
```

<a id="sym-898150"></a>

## FRCSignatureTreeSignatureItem::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 195 · function

```
int32 FRCSignatureTreeSignatureItem::RemoveFromRegistry()
```

AST · строки 195–207

```
197 Объявляет — URCSignatureRegistry* SignatureRegistry = GetRegistry();
198 Если (!SignatureRegistry)
200   Возвращает 0
204 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSignature", "Remove Signature"));
205 Вызывает SignatureRegistry->Modify()
206 Возвращает SignatureRegistry->RemoveSignature(SignatureId)
```

<a id="sym-898151"></a>

## FRCSignatureTreeSignatureItem::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.cpp, строка 209 · function

```
void FRCSignatureTreeSignatureItem::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

AST · строки 209–224

```
211 Объявляет — const FRCSignature* Signature = FindSignature();
212 Если (!Signature)
214   Завершает вызов без значения
217 Объявляет — const TSharedPtr<SRCSignatureTree> SignatureTree = GetSignatureTree();
219 Вызывает OutChildren.Reserve(OutChildren.Num() + Signature->Fields.Num())
220 Цикл — for (int32 FieldIndex = 0; FieldIndex < Signature->Fields.Num(); ++FieldIndex)
222   Вызывает OutChildren.Add(MakeShared<FRCSignatureTreeFieldItem>(FieldIndex, SignatureTree))
```

<a id="sym-898152"></a>

## FRCSignatureTreeSignatureItem::FRCSignatureTreeSignatureItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 21 · prototype

```
FRCSignatureTreeSignatureItem::FRCSignatureTreeSignatureItem(const FRCSignature & InSignature,const TSharedPtr<SRCSignatureTree> & InSignatureTree)
```

[Разбор связанной реализации](symbols-0899.md#sym-898135)

<a id="sym-898153"></a>

## FRCSignatureTreeSignatureItem::GetSignatureId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 23 · prototype

```
const FGuid & FRCSignatureTreeSignatureItem::GetSignatureId() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898136)

<a id="sym-898154"></a>

## FRCSignatureTreeSignatureItem::GetRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 25 · prototype

```
URCSignatureRegistry * FRCSignatureTreeSignatureItem::GetRegistry() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898137)

<a id="sym-898155"></a>

## FRCSignatureTreeSignatureItem::FindSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 27 · prototype

```
const FRCSignature * FRCSignatureTreeSignatureItem::FindSignature() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898138)

<a id="sym-898156"></a>

## FRCSignatureTreeSignatureItem::FindSignatureMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 29 · prototype

```
FRCSignature * FRCSignatureTreeSignatureItem::FindSignatureMutable(URCSignatureRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-0899.md#sym-898139)

<a id="sym-898157"></a>

## FRCSignatureTreeSignatureItem::AddField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 31 · prototype

```
bool FRCSignatureTreeSignatureItem::AddField(URCSignatureRegistry * InRegistry,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0899.md#sym-898140)

<a id="sym-898158"></a>

## FRCSignatureTreeSignatureItem::ApplySignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 34 · prototype

```
void FRCSignatureTreeSignatureItem::ApplySignature(TConstArrayView<TWeakObjectPtr<UObject>> InObjects)
```

[Разбор связанной реализации](symbols-0899.md#sym-898141)

Комментарий исходника

```
~ Begin IRCSignatureItem
```

<a id="sym-898159"></a>

## FRCSignatureTreeSignatureItem::BuildPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 39 · prototype

```
void FRCSignatureTreeSignatureItem::BuildPathSegment(FStringBuilderBase & InBuilder) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898142)

Комментарий исходника

```
~ Begin FRCSignatureTreeItem
```

<a id="sym-898160"></a>

## FRCSignatureTreeSignatureItem::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 40 · prototype

```
TOptional<bool> FRCSignatureTreeSignatureItem::IsEnabled() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898143)

<a id="sym-898161"></a>

## FRCSignatureTreeSignatureItem::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 41 · prototype

```
void FRCSignatureTreeSignatureItem::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0899.md#sym-898144)

<a id="sym-898162"></a>

## FRCSignatureTreeSignatureItem::GetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 42 · prototype

```
FText FRCSignatureTreeSignatureItem::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898145)

<a id="sym-898163"></a>

## FRCSignatureTreeSignatureItem::SetRenaming

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 43 · prototype

```
void FRCSignatureTreeSignatureItem::SetRenaming(bool bInRenaming)
```

[Разбор связанной реализации](symbols-0899.md#sym-898146)

<a id="sym-898164"></a>

## FRCSignatureTreeSignatureItem::GetOnRenameStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 44 · prototype

```
TMulticastDelegateRegistration<void (bool)> * FRCSignatureTreeSignatureItem::GetOnRenameStateChanged() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898147)

<a id="sym-898165"></a>

## FRCSignatureTreeSignatureItem::SetDisplayNameText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 45 · prototype

```
void FRCSignatureTreeSignatureItem::SetDisplayNameText(const FText & InText)
```

[Разбор связанной реализации](symbols-0899.md#sym-898148)

<a id="sym-898166"></a>

## FRCSignatureTreeSignatureItem::GetDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 46 · prototype

```
FText FRCSignatureTreeSignatureItem::GetDescription() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898149)

<a id="sym-898167"></a>

## FRCSignatureTreeSignatureItem::RemoveFromRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 47 · prototype

```
int32 FRCSignatureTreeSignatureItem::RemoveFromRegistry()
```

[Разбор связанной реализации](symbols-0899.md#sym-898150)

<a id="sym-898168"></a>

## FRCSignatureTreeSignatureItem::GetItemType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 48 · function

```
ERCSignatureTreeItemType FRCSignatureTreeSignatureItem::GetItemType() const
```

AST · строки 48–48

```
48 Возвращает StaticItemType
```

<a id="sym-898169"></a>

## FRCSignatureTreeSignatureItem::GenerateChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Items/RCSignatureTreeSignatureItem.h, строка 49 · prototype

```
void FRCSignatureTreeSignatureItem::GenerateChildren(TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898151)

<a id="sym-898170"></a>

## FRCSignatureLabelColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/RCSignatureLabelColumn.cpp, строка 8 · function

```
FName FRCSignatureLabelColumn::GetColumnId() const
```

Возвращает результат TEXT с аргументами "FRCSignatureLabelColumn". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает TEXT("FRCSignatureLabelColumn")
```

<a id="sym-898171"></a>

## FRCSignatureLabelColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/RCSignatureLabelColumn.cpp, строка 13 · function

```
SHeaderRow::FColumn::FArguments FRCSignatureLabelColumn::ConstructHeaderRowColumn()
```

AST · строки 13–19

```
15 Возвращает SHeaderRow::Column(GetColumnId()) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("DisplayName", "Label")) .ShouldGenerateWidget(true)
```

<a id="sym-898172"></a>

## FRCSignatureLabelColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/RCSignatureLabelColumn.cpp, строка 21 · function

```
TSharedRef<SWidget> FRCSignatureLabelColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

AST · строки 21–26

```
25 Возвращает SNew(SRCSignatureLabel, InItem.ToSharedRef(), InRow)
```

<a id="sym-898173"></a>

## FRCSignatureLabelColumn::GetColumnId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/RCSignatureLabelColumn.h, строка 10 · prototype

```
FName FRCSignatureLabelColumn::GetColumnId() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898170)

Комментарий исходника

```
~ Begin IRCSignatureColumn
```

<a id="sym-898174"></a>

## FRCSignatureLabelColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/RCSignatureLabelColumn.h, строка 11 · prototype

```
SHeaderRow::FColumn::FArguments FRCSignatureLabelColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0899.md#sym-898171)

<a id="sym-898175"></a>

## FRCSignatureLabelColumn::ConstructRowWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/RCSignatureLabelColumn.h, строка 12 · prototype

```
TSharedRef<SWidget> FRCSignatureLabelColumn::ConstructRowWidget(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<SRCSignatureTree> & InList,const TSharedRef<SRCSignatureRow> & InRow)
```

[Разбор связанной реализации](symbols-0899.md#sym-898172)

<a id="sym-898176"></a>

## SRCSignatureLabel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 14 · function

```
void SRCSignatureLabel::Construct(const FArguments & InArgs,const TSharedRef<FRCSignatureTreeItemBase> & InItem,const TSharedRef<SRCSignatureRow> & InRow)
```

AST · строки 14–54

```
18 Записывает в ItemWeak значение InItem
20 Записывает в SignatureTreeWeak значение InItem->GetSignatureTree()
22 Операция — ChildSlot [ SNew(SBox) .MinDesiredHeight(25) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, InRow) .IndentAmount(12) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SRCSignatureLabel::GetItemEnabledState) .OnCheckStateChanged(this, &SRCSignatureLabel::SetItemEnabledState) .ToolTipText(LOCTEXT("ItemEnableCheckBoxTooltip", "Determines whether the entry is enabled or not")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(6.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CreateTextBlock(InItem, InRow) ] ] ]
```

<a id="sym-898177"></a>

## SRCSignatureLabel::~SRCSignatureLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 56 · function

```
SRCSignatureLabel::~SRCSignatureLabel()
```

AST · строки 56–67

```
58 Если (TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin())
60   Если (TMulticastDelegateRegistration<void(bool)>* OnRenameStateChanged = Item->GetOnRenameStateChanged())
62     Вызывает OnRenameStateChanged->Remove(OnRenameStateChangedHandle)
63     Вызывает OnRenameStateChangedHandle.Reset()
65   Вызывает Item->SetRenaming(false)
```

<a id="sym-898178"></a>

## SRCSignatureLabel::CreateTextBlock

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 69 · function

```
TSharedRef<SWidget> SRCSignatureLabel::CreateTextBlock(const TSharedRef<FRCSignatureTreeItemBase> & InItem,const TSharedRef<SRCSignatureRow> & InRow)
```

AST · строки 69–89

```
72 Если (TMulticastDelegateRegistration<void(bool)>* OnRenameStateChanged = InItem->GetOnRenameStateChanged())
74   Записывает в OnRenameStateChangedHandle значение OnRenameStateChanged->AddSP(this, &SRCSignatureLabel::OnItemRenameStateChanged)
76   Возвращает SAssignNew(EditableTextBlock, SInlineEditableTextBlock) .Text(this, &SRCSignatureLabel::GetSignatureDisplayName) .OnTextCommitted(this, &SRCSignatureLabel::OnSignatureDisplayNameCommitted) .Justification(ETextJustify::Left) .IsSelected(InRow, &SRCSignatureRow::IsSelected) .OnEnterEditingMode(this, &SRCSignatureLabel::SetEditMode, /*bEditMode*/true) .OnExitEditingMode(this, &SRCSignatureLabel::SetEditMode, /*bEditMode*/false)
86 Возвращает SNew(STextBlock) .Text(this, &SRCSignatureLabel::GetSignatureDisplayName) .Justification(ETextJustify::Left)
```

<a id="sym-898179"></a>

## SRCSignatureLabel::OnItemRenameStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 91 · function

```
void SRCSignatureLabel::OnItemRenameStateChanged(bool bInRenaming)
```

AST · строки 91–107

```
94 Если (bEditMode == bInRenaming || !EditableTextBlock.IsValid())
96   Завершает вызов без значения
99 Если (bInRenaming)
101   Вызывает EditableTextBlock->EnterEditingMode()
103 Иначе
105   Вызывает EditableTextBlock->ExitEditingMode()
```

<a id="sym-898180"></a>

## SRCSignatureLabel::SetEditMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 109 · function

```
void SRCSignatureLabel::SetEditMode(bool bInEditMode)
```

AST · строки 109–117

```
111 Записывает в bEditMode значение bInEditMode
113 Если (TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin())
115   Вызывает Item->SetRenaming(bInEditMode)
```

<a id="sym-898181"></a>

## SRCSignatureLabel::GetItemEnabledState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 119 · function

```
ECheckBoxState SRCSignatureLabel::GetItemEnabledState() const
```

AST · строки 119–136

```
121 Если (!CachedCheckBoxState.IsSet())
123   Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
124   Объявляет — TOptional<bool> ItemEnabled = Item.IsValid() ? Item->IsEnabled() : TOptional<bool>();
126   Если (ItemEnabled.IsSet())
128     Записывает в CachedCheckBoxState значение *ItemEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
130   Иначе
132     Записывает в CachedCheckBoxState значение ECheckBoxState::Undetermined
135 Возвращает *CachedCheckBoxState
```

<a id="sym-898182"></a>

## SRCSignatureLabel::SetItemEnabledState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 138 · function

```
void SRCSignatureLabel::SetItemEnabledState(ECheckBoxState InState)
```

AST · строки 138–145

```
140 Если (TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin())
142   Вызывает Item->SetEnabled(InState == ECheckBoxState::Checked)
143   Вызывает CachedCheckBoxState.Reset()
```

<a id="sym-898183"></a>

## SRCSignatureLabel::GetSignatureDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 147 · function

```
FText SRCSignatureLabel::GetSignatureDisplayName() const
```

AST · строки 147–155

```
149 Если (!CachedDisplayName.IsSet())
151   Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
152   Записывает в CachedDisplayName значение Item.IsValid() ? Item->GetDisplayNameText() : FText::GetEmpty()
154 Возвращает *CachedDisplayName
```

<a id="sym-898184"></a>

## SRCSignatureLabel::OnSignatureDisplayNameCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.cpp, строка 157 · function

```
void SRCSignatureLabel::OnSignatureDisplayNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 157–172

```
159 Если (TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin())
161   Вызывает Item->SetDisplayNameText(InText)
162   Вызывает CachedDisplayName.Reset()
165 Если (InCommitType == ETextCommit::OnEnter)
167   Если (TSharedPtr<SRCSignatureTree> SignatureTree = SignatureTreeWeak.Pin())
169     Вызывает SignatureTree->ProcessRenameQueue()
```

<a id="sym-898185"></a>

## SRCSignatureLabel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 16 · function

```
SRCSignatureLabel::SLATE_BEGIN_ARGS(SRCSignatureLabel)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-898186"></a>

## SRCSignatureLabel::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 17 · prototype

```
SRCSignatureLabel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-898187"></a>

## SRCSignatureLabel::CreateTextBlock

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 26 · prototype

```
TSharedRef<SWidget> SRCSignatureLabel::CreateTextBlock(const TSharedRef<FRCSignatureTreeItemBase> & InItem,const TSharedRef<SRCSignatureRow> & InRow)
```

[Разбор связанной реализации](symbols-0899.md#sym-898178)

<a id="sym-898188"></a>

## SRCSignatureLabel::OnItemRenameStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 29 · prototype

```
void SRCSignatureLabel::OnItemRenameStateChanged(bool bInRenaming)
```

[Разбор связанной реализации](symbols-0899.md#sym-898179)

Комментарий исходника

```
Called when the Item rename state changes
```

<a id="sym-898189"></a>

## SRCSignatureLabel::SetEditMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 31 · prototype

```
void SRCSignatureLabel::SetEditMode(bool bInEditMode)
```

[Разбор связанной реализации](symbols-0899.md#sym-898180)

<a id="sym-898190"></a>

## SRCSignatureLabel::GetItemEnabledState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 33 · prototype

```
ECheckBoxState SRCSignatureLabel::GetItemEnabledState() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898181)

<a id="sym-898191"></a>

## SRCSignatureLabel::SetItemEnabledState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 35 · prototype

```
void SRCSignatureLabel::SetItemEnabledState(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0899.md#sym-898182)

<a id="sym-898192"></a>

## SRCSignatureLabel::GetSignatureDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 37 · prototype

```
FText SRCSignatureLabel::GetSignatureDisplayName() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898183)

<a id="sym-898193"></a>

## SRCSignatureLabel::OnSignatureDisplayNameCommitted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/Label/SRCSignatureLabel.h, строка 39 · prototype

```
void SRCSignatureLabel::OnSignatureDisplayNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0899.md#sym-898184)

<a id="sym-898194"></a>

## FRCSignatureTreeItemSelection::FSelectionScope::FSelectionScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 6 · function

```
FRCSignatureTreeItemSelection::FSelectionScope::FSelectionScope(FRCSignatureTreeItemSelection * InSelection)
```

Границы Ctags · строки 6–12

```
9 Вызывает check(Selection)
10 Записывает в OldValue значение Selection->bAllowNotifications
11 Записывает в Selection->bAllowNotifications значение false
```

<a id="sym-898195"></a>

## FRCSignatureTreeItemSelection::FSelectionScope::~FSelectionScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 14 · function

```
FRCSignatureTreeItemSelection::FSelectionScope::~FSelectionScope()
```

Границы Ctags · строки 14–18

```
16 Записывает в Selection->bAllowNotifications значение OldValue
17 Вызывает Selection->NotifySelectionChanged()
```

<a id="sym-898196"></a>

## FRCSignatureTreeItemSelection::CreateSelectionScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 20 · function

```
FRCSignatureTreeItemSelection::FSelectionScope FRCSignatureTreeItemSelection::CreateSelectionScope()
```

Возвращает результат FSelectionScope с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FSelectionScope(this)
```

<a id="sym-898197"></a>

## FRCSignatureTreeItemSelection::SetSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 25 · function

```
void FRCSignatureTreeItemSelection::SetSelected(const TSharedRef<FRCSignatureTreeItemBase> & InItem,bool bInSelected,bool bInMultiSelection)
```

AST · строки 25–44

```
27 Объявляет — FSelectionScope SelectionScope = CreateSelectionScope();
29 Если (bInSelected)
31   Если (!bInMultiSelection)
33     Вызывает ClearSelection()
36   Вызывает SelectedPaths.Add(InItem->GetPathId())
37   Вызывает CachedSelectedItems.AddUnique(InItem)
39 Иначе
41   Вызывает SelectedPaths.Remove(InItem->GetPathId())
42   Вызывает CachedSelectedItems.Remove(InItem)
```

<a id="sym-898198"></a>

## FRCSignatureTreeItemSelection::IsSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 46 · function

```
bool FRCSignatureTreeItemSelection::IsSelected(const TSharedPtr<const FRCSignatureTreeItemBase> & InItem) const
```

AST · строки 46–49

```
48 Возвращает InItem.IsValid() && SelectedPaths.Contains(InItem->GetPathId())
```

<a id="sym-898199"></a>

## FRCSignatureTreeItemSelection::ClearSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 51 · function

```
void FRCSignatureTreeItemSelection::ClearSelection()
```

AST · строки 51–57

```
53 Объявляет — FSelectionScope SelectionScope = CreateSelectionScope();
55 Вызывает CachedSelectedItems.Empty()
56 Вызывает SelectedPaths.Empty()
```

<a id="sym-898200"></a>

## FRCSignatureTreeItemSelection::NotifySelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 59 · function

```
void FRCSignatureTreeItemSelection::NotifySelectionChanged()
```

AST · строки 59–65

```
61 Если (bAllowNotifications)
63   Вызывает OnSelectionChangedDelegate.Broadcast()
```

<a id="sym-898201"></a>

## FRCSignatureTreeItemSelection::GetSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 67 · function

```
TArray<TSharedPtr<FRCSignatureTreeItemBase>> FRCSignatureTreeItemSelection::GetSelectedItems() const
```

AST · строки 67–81

```
69 Объявляет — TArray<TSharedPtr<FRCSignatureTreeItemBase>> SelectedItems;
70 Вызывает SelectedItems.Reserve(CachedSelectedItems.Num())
72 Перебор — for (const TWeakPtr<FRCSignatureTreeItemBase>& SelectedItemWeak : CachedSelectedItems)
74   Если (TSharedPtr<FRCSignatureTreeItemBase> SelectedItem = SelectedItemWeak.Pin())
76     Вызывает SelectedItems.Add(MoveTemp(SelectedItem))
80 Возвращает SelectedItems
```

<a id="sym-898202"></a>

## FRCSignatureTreeItemSelection::RecacheSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 83 · function

```
void FRCSignatureTreeItemSelection::RecacheSelectedItems(const TSharedRef<FRCSignatureTreeItemBase> & InRoot)
```

AST · строки 83–100

```
87 Вызывает CachedSelectedItems.Empty()
89 Объявляет — auto ProcessItem = [&SelectedItems = CachedSelectedItems, &SelectedPaths = SelectedPaths](const TSharedPtr<FRCSignatureTreeItemBase>& InItem)->bool { if (SelectedPaths.Contains(InItem->GetPathId())) { SelectedItems.Add(InItem); } return true; };
98 Вызывает ProcessItem(InRoot)
99 Вызывает InRoot->VisitChildren(ProcessItem, /*bRecursive*/true)
```

<a id="sym-898203"></a>

## FRCSignatureTreeItemSelection::RecacheSelectedItems::__anon8e010cbe0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.cpp, строка 90 · function

```
bool FRCSignatureTreeItemSelection::RecacheSelectedItems::__anon8e010cbe0102(const TSharedPtr<FRCSignatureTreeItemBase>& InItem)
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — [&SelectedItems = CachedSelectedItems, &SelectedPaths = SelectedPaths]
91 Если (SelectedPaths.Contains(InItem->GetPathId()))
93   Вызывает SelectedItems.Add(InItem)
95 Возвращает true
```

<a id="sym-898204"></a>

## FRCSignatureTreeItemSelection::FSelectionScope::FSelectionScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 17 · prototype

```
FRCSignatureTreeItemSelection::FSelectionScope::FSelectionScope(FRCSignatureTreeItemSelection * InSelection)
```

[Разбор связанной реализации](symbols-0899.md#sym-898194)

<a id="sym-898205"></a>

## FRCSignatureTreeItemSelection::FSelectionScope::~FSelectionScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 18 · prototype

```
FRCSignatureTreeItemSelection::FSelectionScope::~FSelectionScope()
```

[Разбор связанной реализации](symbols-0899.md#sym-898195)

<a id="sym-898206"></a>

## FRCSignatureTreeItemSelection::CreateSelectionScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 25 · prototype

```
FSelectionScope FRCSignatureTreeItemSelection::CreateSelectionScope()
```

[Разбор связанной реализации](symbols-0899.md#sym-898196)

<a id="sym-898207"></a>

## FRCSignatureTreeItemSelection::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 27 · function

```
TMulticastDelegateRegistration<void ()> & FRCSignatureTreeItemSelection::OnSelectionChanged() const
```

Границы Ctags · строки 27–30

```
29 Возвращает OnSelectionChangedDelegate
```

<a id="sym-898208"></a>

## FRCSignatureTreeItemSelection::SetSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 32 · prototype

```
void FRCSignatureTreeItemSelection::SetSelected(const TSharedRef<FRCSignatureTreeItemBase> & InItem,bool bInSelected,bool bInMultiSelection)
```

[Разбор связанной реализации](symbols-0899.md#sym-898197)

<a id="sym-898209"></a>

## FRCSignatureTreeItemSelection::IsSelected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 34 · prototype

```
bool FRCSignatureTreeItemSelection::IsSelected(const TSharedPtr<const FRCSignatureTreeItemBase> & InItem) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898198)

<a id="sym-898210"></a>

## FRCSignatureTreeItemSelection::ClearSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 36 · prototype

```
void FRCSignatureTreeItemSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-0899.md#sym-898199)

<a id="sym-898211"></a>

## FRCSignatureTreeItemSelection::NotifySelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 38 · prototype

```
void FRCSignatureTreeItemSelection::NotifySelectionChanged()
```

[Разбор связанной реализации](symbols-0899.md#sym-898200)

<a id="sym-898212"></a>

## FRCSignatureTreeItemSelection::GetSelectedItemsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 40 · function

```
TConstArrayView<TWeakPtr<FRCSignatureTreeItemBase>> FRCSignatureTreeItemSelection::GetSelectedItemsView() const
```

AST · строки 40–43

```
42 Возвращает CachedSelectedItems
```

<a id="sym-898213"></a>

## FRCSignatureTreeItemSelection::GetSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 45 · prototype

```
TArray<TSharedPtr<FRCSignatureTreeItemBase>> FRCSignatureTreeItemSelection::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898201)

<a id="sym-898214"></a>

## FRCSignatureTreeItemSelection::RecacheSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/RCSignatureTreeItemSelection.h, строка 51 · prototype

```
void FRCSignatureTreeItemSelection::RecacheSelectedItems(const TSharedRef<FRCSignatureTreeItemBase> & InRoot)
```

[Разбор связанной реализации](symbols-0899.md#sym-898202)

Комментарий исходника

```
Clears the current selection items (not paths!) and rebuilds a new selection list of all the items that match one of the selected paths.
@param InRoot the root item to iterate
```

<a id="sym-898215"></a>

## SRCSignaturePanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 22 · function

```
void SRCSignaturePanel::Construct(const FArguments & InArgs,const TSharedRef<SRemoteControlPanel> & InPanel)
```

AST · строки 22–106

```
24 Вызывает SRCLogicPanelBase::Construct(SRCLogicPanelBase::FArguments(), InPanel)
26 Объявляет — const FRCPanelStyle& RCPanelStyle = FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
29 Объявляет — TSharedRef<SRCMinorPanel> SignaturesTreePanel = SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("SignaturesLabel", "Signatures")) .EnableFooter(false) [ SAssignNew(SignatureTreeView, SRCSignatureTree, SharedThis(this), InPanel) .Columns( { MakeShared<FRCSignatureLabelColumn>(), MakeShared<FRCSignatureDescriptionColumn>(), MakeShared<FRCSignatureActionColumn>(InArgs._LiveMode), }) ];
43 Объявляет — TSharedRef<SRCMinorPanel> SignaturesDetailsPanel = SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("DetailsLabel", "Details")) .EnableFooter(false) [ SAssignNew(SignatureDetails, SRCSignatureDetails , GetSignatureRegistry() , SignatureTreeView->GetRootItem()->GetSelection()) ];
52 Объявляет — constexpr float ContentPaddingY = 2.f;
55 Объявляет — TSharedRef<SButton> AddSignatureButton = SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add Signature"))) .IsEnabled_Lambda([LiveMode = InArgs._LiveMode]() { return !LiveMode.Get(); }) .OnClicked(this, &SRCSignaturePanel::OnAddButtonClicked) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(&RCPanelStyle.FlatButtonStyle) .ContentPadding(FMargin(4.f, ContentPaddingY)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SBox) .WidthOverride(RCPanelStyle.IconSize.X) .HeightOverride(RCPanelStyle.IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ];
76 Вызывает SignaturesTreePanel->AddHeaderToolbarItem(EToolbar::Left, AddSignatureButton)
82 Объявляет — const float PanelStyleIconSize = RCPanelStyle.IconSize.Y;
83 Объявляет — const float ButtonStylePadding = RCPanelStyle.FlatButtonStyle.NormalPadding.Bottom + RCPanelStyle.FlatButtonStyle.NormalPadding.Top;
84 Объявляет — constexpr float ContentPadding = 2.f * ContentPaddingY;
86 Вызывает SignaturesDetailsPanel->AddHeaderToolbarItem(EToolbar::Left, SNew(SBox) .HeightOverride(PanelStyleIconSize + ButtonStylePadding + ContentPaddingY))
90 Операция — ChildSlot .Padding(RCPanelStyle.PanelPadding) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.6f) [ SignaturesTreePanel ] + SSplitter::Slot() .Value(0.4f) [ SignaturesDetailsPanel ] ]
```

<a id="sym-898216"></a>

## SRCSignaturePanel::Construct::__anon2be0f0bc0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 57 · function

```
SRCSignaturePanel::Construct::__anon2be0f0bc0102()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [LiveMode = InArgs._LiveMode]
57 Возвращает !LiveMode.Get()
```

<a id="sym-898217"></a>

## SRCSignaturePanel::GetSignatureRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 108 · function

```
URCSignatureRegistry * SRCSignaturePanel::GetSignatureRegistry() const
```

AST · строки 108–115

```
110 Если (URemoteControlPreset* Preset = GetPreset())
112   Возвращает Preset->GetSignatureRegistry()
114 Возвращает nullptr
```

<a id="sym-898218"></a>

## SRCSignaturePanel::AddToSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 117 · function

```
void SRCSignaturePanel::AddToSignature(const FRCExposesPropertyArgs & InPropertyArgs)
```

AST · строки 117–180

```
119 Если (!SignatureTreeView.IsValid())
121   Завершает вызов без значения
124 Объявляет — URCSignatureRegistry* Registry = GetSignatureRegistry();
125 Если (!Registry)
127   Завершает вызов без значения
130 Если (!InPropertyArgs.PropertyHandle.IsValid())
132   Завершает вызов без значения
135 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = InPropertyArgs.PropertyHandle.ToSharedRef();
137 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddToSignatureTransaction", "Add to Signature"));
138 Вызывает Registry->Modify()
140 Объявляет — bool bFieldsAdded = false;
142 Объявляет — TArray<TSharedPtr<FRCSignatureTreeItemBase>> SelectedItems = SignatureTreeView->GetSelectedItems();
143 Если (SelectedItems.IsEmpty())
145   Объявляет — TSharedRef<FRCSignatureTreeRootItem> RootItem = SignatureTreeView->GetRootItem();
147   Объявляет — FRCSignature& Signature = Registry->AddSignature();
150   Объявляет — TSharedRef<FRCSignatureTreeSignatureItem> SignatureItem = FRCSignatureTreeItemBase::Create<FRCSignatureTreeSignatureItem>(RootItem, Signature, SignatureTreeView);
151   Если (SignatureItem->AddField(Registry, PropertyHandle))
154     Вызывает SignatureItem->SetSelected(/*bSelected*/true, /*bMultiSelection*/false)
155     Записывает в bFieldsAdded значение true
158 Иначе
160   Перебор — for (const TSharedPtr<FRCSignatureTreeItemBase>& Item : SelectedItems)
162     Если (TSharedPtr<FRCSignatureTreeSignatureItem> SignatureItem = Item->MutableCast<FRCSignatureTreeSignatureItem>())
164       Если (SignatureItem->AddField(Registry, PropertyHandle))
166         Записывает в bFieldsAdded значение true
172 Если (bFieldsAdded)
174   Вызывает Refresh()
176 Иначе
178   Вызывает Transaction.Cancel()
```

<a id="sym-898219"></a>

## SRCSignaturePanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 182 · function

```
bool SRCSignaturePanel::IsListFocused() const
```

AST · строки 182–185

```
184 Возвращает SignatureTreeView.IsValid() && SignatureTreeView->IsListFocused()
```

<a id="sym-898220"></a>

## SRCSignaturePanel::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 187 · function

```
void SRCSignaturePanel::EnterRenameMode()
```

AST · строки 187–193

```
189 Если (SignatureTreeView.IsValid())
191   Возвращает SignatureTreeView->EnterRenameMode()
```

<a id="sym-898221"></a>

## SRCSignaturePanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 195 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCSignaturePanel::GetSelectedLogicItems() const
```

AST · строки 195–202

```
197 Если (SignatureTreeView.IsValid())
199   Возвращает SignatureTreeView->GetSelectedLogicItems()
201 Возвращает {}
```

<a id="sym-898222"></a>

## SRCSignaturePanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 204 · function

```
FReply SRCSignaturePanel::RequestDeleteSelectedItem()
```

AST · строки 204–208

```
206 Вызывает DeleteSelectedPanelItems()
207 Возвращает FReply::Handled()
```

<a id="sym-898223"></a>

## SRCSignaturePanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 210 · function

```
FReply SRCSignaturePanel::RequestDeleteAllItems()
```

AST · строки 210–226

```
212 Если (!SignatureTreeView.IsValid())
214   Возвращает FReply::Unhandled()
217 Объявляет — const EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo , FText::Format(LOCTEXT("DeleteAllWarning", "You are about to delete {0} signatures. Are you sure you want to proceed?"), SignatureTreeView->Num()));
220 Если (UserResponse == EAppReturnType::Yes)
222   Возвращает DeleteAllItems()
225 Возвращает FReply::Handled()
```

<a id="sym-898224"></a>

## SRCSignaturePanel::CanCopyItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 228 · function

```
bool SRCSignaturePanel::CanCopyItems() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–232

```
231 Возвращает false
```

<a id="sym-898225"></a>

## SRCSignaturePanel::CanDuplicateItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 234 · function

```
bool SRCSignaturePanel::CanDuplicateItems() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 234–238

```
237 Возвращает false
```

<a id="sym-898226"></a>

## SRCSignaturePanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 240 · function

```
void SRCSignaturePanel::DeleteSelectedPanelItems()
```

AST · строки 240–247

```
242 Если (SignatureTreeView.IsValid())
244   Вызывает SignatureTreeView->DeleteSelectedPanelItems()
245   Вызывает Refresh()
```

<a id="sym-898227"></a>

## SRCSignaturePanel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 249 · function

```
void SRCSignaturePanel::PostUndo(bool bInSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает Refresh()
```

<a id="sym-898228"></a>

## SRCSignaturePanel::PostRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 254 · function

```
void SRCSignaturePanel::PostRedo(bool bInSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает Refresh()
```

<a id="sym-898229"></a>

## SRCSignaturePanel::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 259 · function

```
void SRCSignaturePanel::Refresh()
```

AST · строки 259–270

```
261 Если (SignatureTreeView.IsValid())
263   Вызывает SignatureTreeView->Refresh()
266 Если (SignatureDetails.IsValid())
268   Вызывает SignatureDetails->Refresh()
```

<a id="sym-898230"></a>

## SRCSignaturePanel::OnAddButtonClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 272 · function

```
FReply SRCSignaturePanel::OnAddButtonClicked()
```

AST · строки 272–289

```
274 Объявляет — URCSignatureRegistry* SignatureRegistry = GetSignatureRegistry();
275 Если (!SignatureRegistry)
277   Возвращает FReply::Unhandled()
282 Объявляет — FScopedTransaction Transaction(LOCTEXT("NewSignature", "New Signature"));
283 Вызывает SignatureRegistry->Modify()
284 Вызывает SignatureRegistry->AddSignature()
287 Вызывает Refresh()
288 Возвращает FReply::Handled()
```

<a id="sym-898231"></a>

## SRCSignaturePanel::DeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.cpp, строка 291 · function

```
FReply SRCSignaturePanel::DeleteAllItems()
```

AST · строки 291–311

```
293 Объявляет — URCSignatureRegistry* SignatureRegistry = GetSignatureRegistry();
294 Если (!SignatureRegistry)
296   Возвращает FReply::Unhandled()
300 Если (SignatureRegistry->GetSignatures().IsEmpty())
302   Возвращает FReply::Handled()
305 Объявляет — FScopedTransaction Transaction(LOCTEXT("EmptySignatures", "Empty Signatures"));
306 Вызывает SignatureRegistry->Modify()
307 Вызывает SignatureRegistry->EmptySignatures()
309 Вызывает Refresh()
310 Возвращает FReply::Handled()
```

<a id="sym-898232"></a>

## SRCSignaturePanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 15 · function

```
SRCSignaturePanel::SLATE_BEGIN_ARGS(SRCSignaturePanel)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-898233"></a>

## SRCSignaturePanel::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 16 · prototype

```
SRCSignaturePanel::SLATE_ATTRIBUTE(bool,LiveMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-898234"></a>

## SRCSignaturePanel::GetSignatureRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 22 · prototype

```
URCSignatureRegistry * SRCSignaturePanel::GetSignatureRegistry() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898217)

Комментарий исходника

```
Gets the Signature Registry from the RC Preset
```

<a id="sym-898235"></a>

## SRCSignaturePanel::AddToSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 24 · prototype

```
void SRCSignaturePanel::AddToSignature(const FRCExposesPropertyArgs & InPropertyArgs)
```

[Разбор связанной реализации](symbols-0899.md#sym-898218)

<a id="sym-898236"></a>

## SRCSignaturePanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 27 · prototype

```
bool SRCSignaturePanel::IsListFocused() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898219)

Комментарий исходника

```
Whether this widget currently has focus
```

<a id="sym-898237"></a>

## SRCSignaturePanel::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 29 · prototype

```
void SRCSignaturePanel::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0899.md#sym-898220)

<a id="sym-898238"></a>

## SRCSignaturePanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 32 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCSignaturePanel::GetSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898221)

Комментарий исходника

```
~ Begin SRCLogicPanelBase
```

<a id="sym-898239"></a>

## SRCSignaturePanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 33 · prototype

```
FReply SRCSignaturePanel::RequestDeleteSelectedItem()
```

[Разбор связанной реализации](symbols-0899.md#sym-898222)

<a id="sym-898240"></a>

## SRCSignaturePanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 34 · prototype

```
FReply SRCSignaturePanel::RequestDeleteAllItems()
```

[Разбор связанной реализации](symbols-0899.md#sym-898223)

<a id="sym-898241"></a>

## SRCSignaturePanel::CanCopyItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 35 · prototype

```
bool SRCSignaturePanel::CanCopyItems() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898224)

<a id="sym-898242"></a>

## SRCSignaturePanel::CanDuplicateItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 36 · prototype

```
bool SRCSignaturePanel::CanDuplicateItems() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898225)

<a id="sym-898243"></a>

## SRCSignaturePanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 37 · prototype

```
void SRCSignaturePanel::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0899.md#sym-898226)

<a id="sym-898244"></a>

## SRCSignaturePanel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 42 · prototype

```
void SRCSignaturePanel::PostUndo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0899.md#sym-898227)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-898245"></a>

## SRCSignaturePanel::PostRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 43 · prototype

```
void SRCSignaturePanel::PostRedo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0899.md#sym-898228)

<a id="sym-898246"></a>

## SRCSignaturePanel::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 47 · prototype

```
void SRCSignaturePanel::Refresh()
```

[Разбор связанной реализации](symbols-0899.md#sym-898229)

<a id="sym-898247"></a>

## SRCSignaturePanel::OnAddButtonClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 49 · prototype

```
FReply SRCSignaturePanel::OnAddButtonClicked()
```

[Разбор связанной реализации](symbols-0899.md#sym-898230)

<a id="sym-898248"></a>

## SRCSignaturePanel::DeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignaturePanel.h, строка 51 · prototype

```
FReply SRCSignaturePanel::DeleteAllItems()
```

[Разбор связанной реализации](symbols-0899.md#sym-898231)

<a id="sym-898249"></a>

## SRCSignatureRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.cpp, строка 18 · function

```
void SRCSignatureRow::Construct(const FArguments & InArgs,const TSharedPtr<FRCSignatureTreeItemBase> & InItem,const TSharedRef<SRCSignatureTree> & InSignatureTree,const TSharedRef<STableViewBase> & InTableView)
```

AST · строки 18–31

```
23 Записывает в ItemWeak значение InItem
24 Записывает в SignatureTreeWeak значение InSignatureTree
26 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments() .ShowWires(true) .OnCanAcceptDrop(this, &SRCSignatureRow::OnRowCanAcceptDrop) .OnAcceptDrop(this, &SRCSignatureRow::OnRowAcceptDrop) , InTableView)
```

<a id="sym-898250"></a>

## SRCSignatureRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.cpp, строка 33 · function

```
TSharedRef<SWidget> SRCSignatureRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 33–50

```
35 Объявляет — TSharedPtr<SRCSignatureTree> SignatureTree = SignatureTreeWeak.Pin();
36 Объявляет — TSharedPtr<FRCSignatureTreeItemBase> Item = ItemWeak.Pin();
38 Если (!SignatureTree.IsValid() || !Item.IsValid())
40   Возвращает SNullWidget::NullWidget
43 Объявляет — const TSharedPtr<IRCSignatureColumn> Column = SignatureTree->FindColumn(InColumnName);
44 Если (ensureMsgf(Column.IsValid(), TEXT("Column %s was unexpectedly not found."), *InColumnName.ToString()))
46   Возвращает Column->ConstructRowWidget(Item.ToSharedRef(), SignatureTree.ToSharedRef(), SharedThis(this))
49 Возвращает SNullWidget::NullWidget
```

<a id="sym-898251"></a>

## SRCSignatureRow::OnRowCanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.cpp, строка 52 · function

```
TOptional<EItemDropZone> SRCSignatureRow::OnRowCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FRCSignatureTreeItemBase> InItem)
```

AST · строки 52–106

```
56 Если (!InItem.IsValid())
58   Возвращает TOptional<EItemDropZone>()
61 Если (FRCSignatureTreeSignatureItem* SignatureItem = InItem->MutableCast<FRCSignatureTreeSignatureItem>().Get())
64   Перебор — for (TSharedRef<IRCSignatureCustomization> Customization : FRemoteControlUIModule::Get().GetSignatureCustomizations())
66     Если (Customization->CanAcceptDrop(InDragDropEvent, SignatureItem))
68       Возвращает EItemDropZone::OntoItem
68       Операция — ;
73   Если (InDragDropEvent.GetOperationAs<FExposedEntityDragDrop>())
75     Возвращает EItemDropZone::OntoItem
79   Если (InDragDropEvent.GetOperationAs<FActorDragDropOp>())
81     Возвращает EItemDropZone::OntoItem
85   Если (InDragDropEvent.GetOperationAs<FFolderDragDropOp>())
87     Возвращает EItemDropZone::OntoItem
91   Если (TSharedPtr<FCompositeDragDropOp> CompositeDragDropOp = InDragDropEvent.GetOperationAs<FCompositeDragDropOp>())
93     Если (CompositeDragDropOp->GetSubOp<FActorDragDropOp>())
95       Возвращает EItemDropZone::OntoItem
98     Если (CompositeDragDropOp->GetSubOp<FFolderDragDropOp>())
100       Возвращает EItemDropZone::OntoItem
105 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-898252"></a>

## SRCSignatureRow::OnRowAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.cpp, строка 108 · function

```
FReply SRCSignatureRow::OnRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FRCSignatureTreeItemBase> InItem)
```

AST · строки 108–160

```
112 Если (!InItem.IsValid())
114   Возвращает FReply::Unhandled()
117 Если (FRCSignatureTreeSignatureItem* SignatureItem = InItem->MutableCast<FRCSignatureTreeSignatureItem>().Get())
120   Перебор — for (TSharedRef<IRCSignatureCustomization> Customization : FRemoteControlUIModule::Get().GetSignatureCustomizations())
122     Если (Customization->AcceptDrop(InDragDropEvent, SignatureItem).IsEventHandled())
124       Возвращает FReply::Handled()
129   Если (TSharedPtr<FActorDragDropOp> ActorDragDropOp = InDragDropEvent.GetOperationAs<FActorDragDropOp>())
131     Вызывает HandleActorDragDrop(SignatureItem, *ActorDragDropOp)
132     Возвращает FReply::Handled()
136   Если (TSharedPtr<FFolderDragDropOp> FolderDragDropOp = InDragDropEvent.GetOperationAs<FFolderDragDropOp>())
138     Вызывает HandleFolderDragDrop(SignatureItem, *FolderDragDropOp)
139     Возвращает FReply::Handled()
143   Если (TSharedPtr<FCompositeDragDropOp> CompositeDragDropOp = InDragDropEvent.GetOperationAs<FCompositeDragDropOp>())
145     Если (TSharedPtr<FActorDragDropOp> ActorDragDropOp = CompositeDragDropOp->GetSubOp<FActorDragDropOp>())
147       Вызывает HandleActorDragDrop(SignatureItem, *ActorDragDropOp)
148       Возвращает FReply::Handled()
151     Если (TSharedPtr<FFolderDragDropOp> FolderDragDropOp = CompositeDragDropOp->GetSubOp<FFolderDragDropOp>())
153       Вызывает HandleFolderDragDrop(SignatureItem, *FolderDragDropOp)
154       Возвращает FReply::Handled()
159 Возвращает FReply::Unhandled()
```

<a id="sym-898253"></a>

## SRCSignatureRow::HandleActorDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.cpp, строка 162 · function

```
void SRCSignatureRow::HandleActorDragDrop(IRCSignatureItem * InSignatureItem,const FActorDragDropOp & InActorDragDropOp)
```

AST · строки 162–166

```
164 Объявляет — TArray<TWeakObjectPtr<UObject>> DragDropObjects(InActorDragDropOp.Actors);
165 Вызывает InSignatureItem->ApplySignature(DragDropObjects)
```

<a id="sym-898254"></a>

## SRCSignatureRow::HandleFolderDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.cpp, строка 168 · function

```
void SRCSignatureRow::HandleFolderDragDrop(IRCSignatureItem * InSignatureItem,const FFolderDragDropOp & InFolderDragDropOp)
```

AST · строки 168–178

```
170 Если (UWorld* World = InFolderDragDropOp.World.Get())
172   Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
173   Вызывает FActorFolders::GetWeakActorsFromFolders(*World, InFolderDragDropOp.Folders, Actors)
175   Объявляет — TArray<TWeakObjectPtr<UObject>> DragDropObjects(MoveTemp(Actors));
176   Вызывает InSignatureItem->ApplySignature(DragDropObjects)
```

<a id="sym-898255"></a>

## SRCSignatureRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 17 · function

```
SRCSignatureRow::SLATE_BEGIN_ARGS(SRCSignatureRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-898256"></a>

## SRCSignatureRow::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 18 · prototype

```
SRCSignatureRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-898257"></a>

## SRCSignatureRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 26 · prototype

```
TSharedRef<SWidget> SRCSignatureRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0899.md#sym-898250)

Комментарий исходника

```
~ Begin SMultiColumnTableRow
```

<a id="sym-898258"></a>

## SRCSignatureRow::OnRowCanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 30 · prototype

```
TOptional<EItemDropZone> SRCSignatureRow::OnRowCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FRCSignatureTreeItemBase> InItem)
```

[Разбор связанной реализации](symbols-0899.md#sym-898251)

<a id="sym-898259"></a>

## SRCSignatureRow::OnRowAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 32 · prototype

```
FReply SRCSignatureRow::OnRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FRCSignatureTreeItemBase> InItem)
```

[Разбор связанной реализации](symbols-0899.md#sym-898252)

<a id="sym-898260"></a>

## SRCSignatureRow::HandleActorDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 34 · prototype

```
void SRCSignatureRow::HandleActorDragDrop(IRCSignatureItem * InSignatureItem,const FActorDragDropOp & InActorDragDropOp)
```

[Разбор связанной реализации](symbols-0899.md#sym-898253)

<a id="sym-898261"></a>

## SRCSignatureRow::HandleFolderDragDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureRow.h, строка 36 · prototype

```
void SRCSignatureRow::HandleFolderDragDrop(IRCSignatureItem * InSignatureItem,const FFolderDragDropOp & InFolderDragDropOp)
```

[Разбор связанной реализации](symbols-0899.md#sym-898254)

<a id="sym-898262"></a>

## SRCSignatureTree::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 22 · function

```
void SRCSignatureTree::Construct(const FArguments & InArgs,const TSharedRef<SRCSignaturePanel> & InSignaturePanel,const TSharedRef<SRemoteControlPanel> & InRCPanel)
```

AST · строки 22–54

```
24 Вызывает SRCLogicPanelListBase::Construct(SRCLogicPanelListBase::FArguments(), InSignaturePanel, InRCPanel)
25 Записывает в SignaturePanelWeak значение InSignaturePanel
27 Записывает в RootItem значение MakeShared<FRCSignatureTreeRootItem>(SharedThis(this))
28 Вызывает RootItem->GetSelection()->OnSelectionChanged().AddSP(this, &SRCSignatureTree::UpdateTreeViewSelection)
30 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.LogicControllersPanel");
32 Записывает в HeaderRow значение SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) .Visibility(EVisibility::Visible) .CanSelectGeneratedColumn(true)
37 Вызывает ConstructColumns(InArgs._Columns)
39 Операция — ChildSlot [ SAssignNew(SignatureTreeView, STreeView<TSharedPtr<FRCSignatureTreeItemBase>>) .TreeItemsSource(&RootItem->GetChildrenMutable()) .HeaderRow(HeaderRow) .OnGetChildren(this, &SRCSignatureTree::OnGetChildren) .OnGenerateRow(this, &SRCSignatureTree::OnGenerateRow) .OnExpansionChanged(this, &SRCSignatureTree::OnItemExpansionChanged) .OnSelectionChanged(this, &SRCSignatureTree::OnItemSelectionChanged) .OnContextMenuOpening(this, &SRCLogicPanelListBase::GetContextMenuWidget) .SelectionMode(ESelectionMode::Multi) .HighlightParentNodesForSelection(true) ]
53 Вызывает Refresh()
```

<a id="sym-898263"></a>

## SRCSignatureTree::GetRootItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 56 · function

```
TSharedRef<FRCSignatureTreeRootItem> SRCSignatureTree::GetRootItem() const
```

Возвращает результат RootItem.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает RootItem.ToSharedRef()
```

<a id="sym-898264"></a>

## SRCSignatureTree::GetSignatureRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 61 · function

```
URCSignatureRegistry * SRCSignatureTree::GetSignatureRegistry() const
```

AST · строки 61–74

```
63 Объявляет — TSharedPtr<SRCSignaturePanel> SignaturePanel = SignaturePanelWeak.Pin();
64 Если (!SignaturePanel.IsValid())
66   Возвращает nullptr
69 Если (URemoteControlPreset* Preset = SignaturePanel->GetPreset())
71   Возвращает Preset->GetSignatureRegistry()
73 Возвращает nullptr
```

<a id="sym-898265"></a>

## SRCSignatureTree::FindColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 76 · function

```
TSharedPtr<IRCSignatureColumn> SRCSignatureTree::FindColumn(FName InColumnName) const
```

AST · строки 76–83

```
78 Если (const TSharedRef<IRCSignatureColumn>* Column = Columns.Find(InColumnName))
80   Возвращает *Column
82 Возвращает nullptr
```

<a id="sym-898266"></a>

## SRCSignatureTree::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 85 · function

```
void SRCSignatureTree::Refresh()
```

AST · строки 85–99

```
87 Объявляет — TSharedRef<FRCSignatureTreeItemSelection> Selection = RootItem->GetSelection();
89 Вызывает RootItem->RebuildChildren()
90 Вызывает RootItem->VisitChildren([&TreeView = SignatureTreeView, &Selection](const TSharedPtr<FRCSignatureTreeItemBase>& InItem)->bool { TreeView->SetItemExpansion(InItem, InItem->HasAnyTreeViewFlags(ERCSignatureTreeItemViewFlags::Expanded)); TreeView->SetItemSelection(InItem, Selection->IsSelected(InItem)); return true; } , /*bRecursive*/true)
98 Вызывает SignatureTreeView->RequestTreeRefresh()
```

<a id="sym-898267"></a>

## SRCSignatureTree::Refresh::__anone0a3e91c0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 91 · function

```
bool SRCSignatureTree::Refresh::__anone0a3e91c0102(const TSharedPtr<FRCSignatureTreeItemBase>& InItem)
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [&TreeView = SignatureTreeView, &Selection]
92 Вызывает TreeView->SetItemExpansion(InItem, InItem->HasAnyTreeViewFlags(ERCSignatureTreeItemViewFlags::Expanded))
93 Вызывает TreeView->SetItemSelection(InItem, Selection->IsSelected(InItem))
94 Возвращает true
```

<a id="sym-898268"></a>

## SRCSignatureTree::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 101 · function

```
void SRCSignatureTree::EnterRenameMode()
```

AST · строки 101–118

```
103 Объявляет — TArray<TSharedPtr<FRCSignatureTreeItemBase>> SelectedItems = GetSelectedItems();
106 Вызывает SelectedItems.RemoveAll([](const TSharedPtr<FRCSignatureTreeItemBase>& InItem) { return !InItem->GetOnRenameStateChanged(); })
111 Вызывает RenameQueue.Reset()
112 Вызывает RenameQueue.Append(MoveTemp(SelectedItems))
115 Вызывает Algo::Reverse(RenameQueue)
117 Вызывает ProcessRenameQueue()
```

<a id="sym-898269"></a>

## SRCSignatureTree::EnterRenameMode::__anone0a3e91c0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 107 · function

```
SRCSignatureTree::EnterRenameMode::__anone0a3e91c0202(const TSharedPtr<FRCSignatureTreeItemBase>& InItem)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает !InItem->GetOnRenameStateChanged()
```

<a id="sym-898270"></a>

## SRCSignatureTree::ProcessRenameQueue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 120 · function

```
void SRCSignatureTree::ProcessRenameQueue()
```

AST · строки 120–150

```
122 Если (TSharedPtr<FRCSignatureTreeItemBase> CurrentItemRenaming = CurrentItemRenamingWeak.Pin())
124   Вызывает CurrentItemRenaming->SetRenaming(false)
127 Вызывает CurrentItemRenamingWeak.Reset()
129 Если (RenameQueue.IsEmpty())
131   Завершает вызов без значения
136 Объявляет — TSharedPtr<FRCSignatureTreeItemBase> ItemToRename;
137 Тело цикла — do
139   Записывает в ItemToRename значение RenameQueue.Pop().Pin()
137 Условие продолжения — (!RenameQueue.IsEmpty() && !ItemToRename.IsValid())
143 Если (!ItemToRename.IsValid())
145   Завершает вызов без значения
148 Записывает в CurrentItemRenamingWeak значение ItemToRename
149 Вызывает ItemToRename->SetRenaming(true)
```

<a id="sym-898271"></a>

## SRCSignatureTree::GetSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 152 · function

```
TArray<TSharedPtr<FRCSignatureTreeItemBase>> SRCSignatureTree::GetSelectedItems() const
```

AST · строки 152–155

```
154 Возвращает RootItem->GetSelection()->GetSelectedItems()
```

<a id="sym-898272"></a>

## SRCSignatureTree::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 157 · function

```
URemoteControlPreset * SRCSignatureTree::GetPreset()
```

AST · строки 157–164

```
159 Если (TSharedPtr<SRCSignaturePanel> SignaturePanel = SignaturePanelWeak.Pin())
161   Возвращает SignaturePanel->GetPreset()
163 Возвращает nullptr
```

<a id="sym-898273"></a>

## SRCSignatureTree::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 166 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCSignatureTree::GetSelectedLogicItems()
```

AST · строки 166–169

```
168 Возвращает TArray<TSharedPtr<FRCLogicModeBase>>(GetSelectedItems())
```

<a id="sym-898274"></a>

## SRCSignatureTree::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 171 · function

```
bool SRCSignatureTree::IsEmpty() const
```

AST · строки 171–174

```
173 Возвращает RootItem->GetChildren().IsEmpty()
```

<a id="sym-898275"></a>

## SRCSignatureTree::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 176 · function

```
bool SRCSignatureTree::IsListFocused() const
```

AST · строки 176–179

```
178 Возвращает SignatureTreeView->HasAnyUserFocus().IsSet() || ContextMenuWidgetCached.IsValid()
```

<a id="sym-898276"></a>

## SRCSignatureTree::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 181 · function

```
int32 SRCSignatureTree::Num() const
```

AST · строки 181–184

```
183 Возвращает RootItem->GetChildren().Num()
```

<a id="sym-898277"></a>

## SRCSignatureTree::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 186 · function

```
int32 SRCSignatureTree::NumSelectedLogicItems() const
```

Возвращает результат SignatureTreeView->GetNumItemsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает SignatureTreeView->GetNumItemsSelected()
```

<a id="sym-898278"></a>

## SRCSignatureTree::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 191 · function

```
void SRCSignatureTree::DeleteSelectedPanelItems()
```

AST · строки 191–206

```
193 Объявляет — const TArray<TSharedPtr<FRCSignatureTreeItemBase>> SelectedItems = RootItem->GetSelection()->GetSelectedItems();
194 Если (SelectedItems.IsEmpty())
196   Завершает вызов без значения
199 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSelectedItems", "Remove Selected Items"));
200 Если (!DeleteItemsFromLogicPanel<FRCSignatureTreeItemBase>(RootItem->GetChildrenMutable(), SelectedItems))
202   Вызывает Transaction.Cancel()
205 Вызывает RootItem->GetSelection()->ClearSelection()
```

<a id="sym-898279"></a>

## SRCSignatureTree::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 208 · function

```
void SRCSignatureTree::Reset()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Refresh()
```

<a id="sym-898280"></a>

## SRCSignatureTree::ConstructColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 213 · function

```
void SRCSignatureTree::ConstructColumns(TConstArrayView<TSharedRef<IRCSignatureColumn>> InColumns)
```

AST · строки 213–224

```
215 Вызывает HeaderRow->ClearColumns()
216 Вызывает Columns.Empty(InColumns.Num())
218 Перебор — for (const TSharedRef<IRCSignatureColumn>& Column : InColumns)
220   Вызывает Columns.Add(Column->GetColumnId(), Column)
221   Вызывает HeaderRow->AddColumn(Column->ConstructHeaderRowColumn())
222   Вызывает HeaderRow->SetShowGeneratedColumn(Column->GetColumnId(), Column->ShouldShowColumnByDefault())
```

<a id="sym-898281"></a>

## SRCSignatureTree::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 226 · function

```
TSharedRef<ITableRow> SRCSignatureTree::OnGenerateRow(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<STableViewBase> & InTableView)
```

AST · строки 226–230

```
228 Вызывает check(InItem.IsValid())
229 Возвращает SNew(SRCSignatureRow, InItem, SharedThis(this), InTableView)
```

<a id="sym-898282"></a>

## SRCSignatureTree::OnGetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 232 · function

```
void SRCSignatureTree::OnGetChildren(TSharedPtr<FRCSignatureTreeItemBase> InItem,TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

AST · строки 232–244

```
234 Если (InItem.IsValid())
236   Вызывает OutChildren.Append(InItem->GetChildren())
239   Вызывает OutChildren.RemoveAll([](const TSharedPtr<FRCSignatureTreeItemBase>& InItem) { return InItem->HasAnyTreeViewFlags(ERCSignatureTreeItemViewFlags::Hidden); })
```

<a id="sym-898283"></a>

## SRCSignatureTree::OnGetChildren::__anone0a3e91c0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 240 · function

```
SRCSignatureTree::OnGetChildren::__anone0a3e91c0302(const TSharedPtr<FRCSignatureTreeItemBase>& InItem)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — []
241 Возвращает InItem->HasAnyTreeViewFlags(ERCSignatureTreeItemViewFlags::Hidden)
```

<a id="sym-898284"></a>

## SRCSignatureTree::OnItemExpansionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 246 · function

```
void SRCSignatureTree::OnItemExpansionChanged(TSharedPtr<FRCSignatureTreeItemBase> InItem,bool bInIsExpanded)
```

AST · строки 246–259

```
248 Если (InItem.IsValid())
250   Если (bInIsExpanded)
252     Вызывает InItem->AddTreeViewFlags(ERCSignatureTreeItemViewFlags::Expanded)
254   Иначе
256     Вызывает InItem->RemoveTreeViewFlags(ERCSignatureTreeItemViewFlags::Expanded)
```

<a id="sym-898285"></a>

## SRCSignatureTree::UpdateTreeViewSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 261 · function

```
void SRCSignatureTree::UpdateTreeViewSelection()
```

AST · строки 261–272

```
264 Если (bSyncingSelection)
266   Завершает вызов без значения
269 Объявляет — TArray<TSharedPtr<FRCSignatureTreeItemBase>> Items = RootItem->GetSelection()->GetSelectedItems();
270 Вызывает SignatureTreeView->ClearSelection()
271 Вызывает SignatureTreeView->SetItemSelection(Items, true)
```

<a id="sym-898286"></a>

## SRCSignatureTree::OnItemSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.cpp, строка 274 · function

```
void SRCSignatureTree::OnItemSelectionChanged(TSharedPtr<FRCSignatureTreeItemBase> InItem,ESelectInfo::Type InSelectionType)
```

AST · строки 274–294

```
277 Если (bSyncingSelection || InSelectionType == ESelectInfo::Direct)
279   Завершает вызов без значения
282 Объявляет — TGuardValue<bool> SyncSelectionGuard(bSyncingSelection, true);
284 Объявляет — TSharedRef<FRCSignatureTreeItemSelection> Selection = RootItem->GetSelection();
286 Объявляет — FRCSignatureTreeItemSelection::FSelectionScope SelectionScope = Selection->CreateSelectionScope();
288 Вызывает Selection->ClearSelection()
290 Перебор — for (const TSharedPtr<FRCSignatureTreeItemBase>& SelectedItem : SignatureTreeView->GetSelectedItems())
292   Вызывает Selection->SetSelected(SelectedItem.ToSharedRef(), /*bSelected*/true, /*bMultiSelection*/true)
```

<a id="sym-898287"></a>

## SRCSignatureTree::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 18 · function

```
SRCSignatureTree::SLATE_BEGIN_ARGS(SRCSignatureTree)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-898288"></a>

## SRCSignatureTree::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 19 · prototype

```
SRCSignatureTree::SLATE_ARGUMENT(TArray<TSharedRef<IRCSignatureColumn>>,Columns)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-898289"></a>

## SRCSignatureTree::GetRootItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 24 · prototype

```
TSharedRef<FRCSignatureTreeRootItem> SRCSignatureTree::GetRootItem() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898263)

<a id="sym-898290"></a>

## SRCSignatureTree::GetSignatureRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 26 · prototype

```
URCSignatureRegistry * SRCSignatureTree::GetSignatureRegistry() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898264)

<a id="sym-898291"></a>

## SRCSignatureTree::FindColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 28 · prototype

```
TSharedPtr<IRCSignatureColumn> SRCSignatureTree::FindColumn(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898265)

<a id="sym-898292"></a>

## SRCSignatureTree::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 30 · prototype

```
void SRCSignatureTree::Refresh()
```

[Разбор связанной реализации](symbols-0899.md#sym-898266)

<a id="sym-898293"></a>

## SRCSignatureTree::EnterRenameMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 32 · prototype

```
void SRCSignatureTree::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0899.md#sym-898268)

<a id="sym-898294"></a>

## SRCSignatureTree::ProcessRenameQueue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 34 · prototype

```
void SRCSignatureTree::ProcessRenameQueue()
```

[Разбор связанной реализации](symbols-0899.md#sym-898270)

<a id="sym-898295"></a>

## SRCSignatureTree::GetSelectedItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 36 · prototype

```
TArray<TSharedPtr<FRCSignatureTreeItemBase>> SRCSignatureTree::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898271)

<a id="sym-898296"></a>

## SRCSignatureTree::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 39 · prototype

```
URemoteControlPreset * SRCSignatureTree::GetPreset()
```

[Разбор связанной реализации](symbols-0899.md#sym-898272)

Комментарий исходника

```
~ Begin SRCLogicPanelListBase
```

<a id="sym-898297"></a>

## SRCSignatureTree::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 40 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCSignatureTree::GetSelectedLogicItems()
```

[Разбор связанной реализации](symbols-0899.md#sym-898273)

<a id="sym-898298"></a>

## SRCSignatureTree::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 41 · prototype

```
bool SRCSignatureTree::IsEmpty() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898274)

<a id="sym-898299"></a>

## SRCSignatureTree::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 42 · prototype

```
bool SRCSignatureTree::IsListFocused() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898275)

<a id="sym-898300"></a>

## SRCSignatureTree::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 43 · prototype

```
int32 SRCSignatureTree::Num() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898276)

<a id="sym-898301"></a>

## SRCSignatureTree::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 44 · prototype

```
int32 SRCSignatureTree::NumSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898277)

<a id="sym-898302"></a>

## SRCSignatureTree::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 45 · prototype

```
void SRCSignatureTree::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0899.md#sym-898278)

<a id="sym-898303"></a>

## SRCSignatureTree::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 46 · function

```
void SRCSignatureTree::BroadcastOnItemRemoved()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-898304"></a>

## SRCSignatureTree::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 47 · prototype

```
void SRCSignatureTree::Reset()
```

[Разбор связанной реализации](symbols-0899.md#sym-898279)

<a id="sym-898305"></a>

## SRCSignatureTree::ConstructColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 51 · prototype

```
void SRCSignatureTree::ConstructColumns(TConstArrayView<TSharedRef<IRCSignatureColumn>> InColumns)
```

[Разбор связанной реализации](symbols-0899.md#sym-898280)

<a id="sym-898306"></a>

## SRCSignatureTree::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 53 · prototype

```
TSharedRef<ITableRow> SRCSignatureTree::OnGenerateRow(TSharedPtr<FRCSignatureTreeItemBase> InItem,const TSharedRef<STableViewBase> & InTableView)
```

[Разбор связанной реализации](symbols-0899.md#sym-898281)

<a id="sym-898307"></a>

## SRCSignatureTree::OnGetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 55 · prototype

```
void SRCSignatureTree::OnGetChildren(TSharedPtr<FRCSignatureTreeItemBase> InItem,TArray<TSharedPtr<FRCSignatureTreeItemBase>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898282)

<a id="sym-898308"></a>

## SRCSignatureTree::OnItemExpansionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 57 · prototype

```
void SRCSignatureTree::OnItemExpansionChanged(TSharedPtr<FRCSignatureTreeItemBase> InItem,bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0899.md#sym-898284)

<a id="sym-898309"></a>

## SRCSignatureTree::UpdateTreeViewSelection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 59 · prototype

```
void SRCSignatureTree::UpdateTreeViewSelection()
```

[Разбор связанной реализации](symbols-0899.md#sym-898285)

<a id="sym-898310"></a>

## SRCSignatureTree::OnItemSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Signature/SRCSignatureTree.h, строка 61 · prototype

```
void SRCSignatureTree::OnItemSelectionChanged(TSharedPtr<FRCSignatureTreeItemBase> InItem,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0899.md#sym-898286)

<a id="sym-898311"></a>

## IHasProtocolExtensibility::GetProtocolWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IHasProtocolExtensibility.h, строка 19 · prototype

```
TSharedRef<SWidget> IHasProtocolExtensibility::GetProtocolWidget(const FName ForColumnName,const FName InProtocolName=NAME_None)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898312"></a>

## IHasProtocolExtensibility::HasProtocolExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IHasProtocolExtensibility.h, строка 24 · prototype

```
const bool IHasProtocolExtensibility::HasProtocolExtension() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898313"></a>

## IHasProtocolExtensibility::GetProtocolBindingsNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IHasProtocolExtensibility.h, строка 29 · prototype

```
const bool IHasProtocolExtensibility::GetProtocolBindingsNum() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898314"></a>

## IHasProtocolExtensibility::OnProtocolTextChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IHasProtocolExtensibility.h, строка 34 · prototype

```
void IHasProtocolExtensibility::OnProtocolTextChanged(const FText & InText,const FName InProtocolName)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898315"></a>

## IHasProtocolExtensibility::SupportsProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IHasProtocolExtensibility.h, строка 39 · prototype

```
const bool IHasProtocolExtensibility::SupportsProtocol(const FName & InProtocolName) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898316"></a>

## FRCColumnSizeData::SetColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 38 · function

```
void FRCColumnSizeData::SetColumnWidth(float InWidth)
```

Передаёт управление OnWidthChanged.ExecuteIfBound с аргументами InWidth. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает OnWidthChanged.ExecuteIfBound(InWidth)
```

<a id="sym-898317"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 68 · prototype

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs()
```

[Разбор связанной реализации](symbols-0896.md#sym-895285)

<a id="sym-898318"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 69 · prototype

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(const FOnGenerateGlobalRowExtensionArgs & InExtensionArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895286)

<a id="sym-898319"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 70 · prototype

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(FOnGenerateGlobalRowExtensionArgs && InExtensionArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895287)

<a id="sym-898320"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 71 · prototype

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0896.md#sym-895288)

<a id="sym-898321"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 72 · prototype

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0896.md#sym-895289)

<a id="sym-898322"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 73 · prototype

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(UObject * InOwnerObject,const FString & InPropertyPath,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0896.md#sym-895290)

<a id="sym-898323"></a>

## FRCExposesPropertyArgs::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 77 · prototype

```
bool FRCExposesPropertyArgs::IsValid() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895292)

Комментарий исходника

```
whether extensions arguments valid
```

<a id="sym-898324"></a>

## FRCExposesPropertyArgs::GetType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 80 · prototype

```
EType FRCExposesPropertyArgs::GetType() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895291)

Комментарий исходника

```
Get Type of the Extension Arguments
```

<a id="sym-898325"></a>

## FRCExposesPropertyArgs::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 83 · prototype

```
FProperty * FRCExposesPropertyArgs::GetProperty() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895293)

Комментарий исходника

```
Get property on the exposed arguments type
```

<a id="sym-898326"></a>

## FRCExposesPropertyArgs::GetPropertyChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 86 · prototype

```
FProperty * FRCExposesPropertyArgs::GetPropertyChecked() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895294)

Комментарий исходника

```
Checked version of Get Property
```

<a id="sym-898327"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 88 · function

```
bool operator ==(const FRCExposesPropertyArgs & LHS,const FRCExposesPropertyArgs & RHS)
```

Результат определяет оператор == для левого операнда LHS.Id и правого операнда RHS.Id.

AST · строки 88–91

```
90 Возвращает LHS.Id == RHS.Id
```

<a id="sym-898328"></a>

## operator !=

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 93 · function

```
bool operator !=(const FRCExposesPropertyArgs & LHS,const FRCExposesPropertyArgs & RHS)
```

Результат определяет оператор != для левого операнда LHS.Id и правого операнда RHS.Id.

AST · строки 93–96

```
95 Возвращает LHS.Id != RHS.Id
```

<a id="sym-898329"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 98 · function

```
uint32 GetTypeHash(const FRCExposesPropertyArgs & InArgs)
```

Возвращает результат GetTypeHash с аргументами InArgs.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает GetTypeHash(InArgs.Id)
```

<a id="sym-898330"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 121 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SRCPanelTreeNode>,FOnGenerateRCWidget,const FGenerateWidgetArgs &)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SRCPanelTreeNode>,FOnGenerateRCWidget,const FGenerateWidgetArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-898331"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 123 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGenerateExtensions,TArray<TSharedRef<class SWidget>> &)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGenerateExtensions,TArray<TSharedRef<class SWidget>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-898332"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 128 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDisplayExposeIcon,const FRCExposesPropertyArgs &)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDisplayExposeIcon,const FRCExposesPropertyArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-898333"></a>

## DECLARE_DELEGATE_FourParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 133 · prototype

```
DECLARE_DELEGATE_FourParams(FOnCustomizeMetadataEntry,URemoteControlPreset *,const FGuid &,IDetailLayoutBuilder &,IDetailCategoryBuilder &)
```

Явное объявление · строки 133–133

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomizeMetadataEntry,URemoteControlPreset *,const FGuid &,IDetailLayoutBuilder &,IDetailCategoryBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-898334"></a>

## FRCControllerExtensionWidgetsInfo::FRCControllerExtensionWidgetsInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 138 · function

```
FRCControllerExtensionWidgetsInfo::FRCControllerExtensionWidgetsInfo(URCVirtualPropertyBase * InController)
```

AST · строки 138–141

```
139 Инициализирует — : Controller(InController)
140 Пустое тело функции.
```

<a id="sym-898335"></a>

## FRCControllerExtensionWidgetsInfo::AddColumnWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 144 · function

```
bool FRCControllerExtensionWidgetsInfo::AddColumnWidget(const FName & InColumnName,const TSharedRef<SWidget> & InWidget)
```

AST · строки 144–154

```
146 Если (CustomWidgetsMap.Contains(InColumnName))
148   Возвращает false
151 Вызывает CustomWidgetsMap.Add(InColumnName, InWidget)
153 Возвращает true
```

<a id="sym-898336"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 166 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGenerateControllerExtensionsWidgets,FRCControllerExtensionWidgetsInfo &)
```

Явное объявление · строки 166–166

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGenerateControllerExtensionsWidgets,FRCControllerExtensionWidgetsInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-898337"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 171 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddControllerExtensionColumn,TArray<FName> &)
```

Явное объявление · строки 171–171

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddControllerExtensionColumn,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-898338"></a>

## IRemoteControlUIModule::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 192 · function

```
IRemoteControlUIModule & IRemoteControlUIModule::Get()
```

Границы Ctags · строки 192–196

```
194 Объявляет — static const FName ModuleName = "RemoteControlUI";
195 Возвращает FModuleManager::LoadModuleChecked<IRemoteControlUIModule>(ModuleName)
```

<a id="sym-898339"></a>

## IRemoteControlUIModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 199 · prototype

```
IRemoteControlUIModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRemoteControlPresetOpened,URemoteControlPreset *)
```

Явное объявление · строки 199–199

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteControlPresetOpened,URemoteControlPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-898340"></a>

## IRemoteControlUIModule::OnRemoteControlPresetOpened

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 200 · prototype

```
FOnRemoteControlPresetOpened & IRemoteControlUIModule::OnRemoteControlPresetOpened()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898341"></a>

## IRemoteControlUIModule::OnGenerateControllerExtensionsWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 203 · prototype

```
FOnGenerateControllerExtensionsWidgets & IRemoteControlUIModule::OnGenerateControllerExtensionsWidgets()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898342"></a>

## IRemoteControlUIModule::OnAddControllerExtensionColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 206 · prototype

```
FOnAddControllerExtensionColumn & IRemoteControlUIModule::OnAddControllerExtensionColumn()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898343"></a>

## IRemoteControlUIModule::GetExtensionGenerators

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 212 · prototype

```
FOnGenerateExtensions & IRemoteControlUIModule::GetExtensionGenerators()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898344"></a>

## IRemoteControlUIModule::AddPropertyFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 221 · prototype

```
FDelegateHandle IRemoteControlUIModule::AddPropertyFilter(FOnDisplayExposeIcon OnDisplayExposeIcon)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898345"></a>

## IRemoteControlUIModule::RemovePropertyFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 226 · prototype

```
void IRemoteControlUIModule::RemovePropertyFilter(const FDelegateHandle & FilterDelegateHandle)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898346"></a>

## IRemoteControlUIModule::RegisterMetadataCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 233 · prototype

```
void IRemoteControlUIModule::RegisterMetadataCustomization(FName MetadataKey,FOnCustomizeMetadataEntry OnCustomizeCallback)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898347"></a>

## IRemoteControlUIModule::UnregisterMetadataCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 239 · prototype

```
void IRemoteControlUIModule::UnregisterMetadataCustomization(FName MetadataKey)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898348"></a>

## IRemoteControlUIModule::GetActivePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 244 · prototype

```
URemoteControlPreset * IRemoteControlUIModule::GetActivePreset() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898349"></a>

## IRemoteControlUIModule::GetRemoteControlAssetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 249 · prototype

```
uint32 IRemoteControlUIModule::GetRemoteControlAssetCategory() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898350"></a>

## IRemoteControlUIModule::RegisterSignatureCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 255 · prototype

```
void IRemoteControlUIModule::RegisterSignatureCustomization(const TSharedPtr<IRCSignatureCustomization> & InCustomization)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898351"></a>

## IRemoteControlUIModule::UnregisterSignatureCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 261 · prototype

```
void IRemoteControlUIModule::UnregisterSignatureCustomization(const TSharedPtr<IRCSignatureCustomization> & InCustomization)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898352"></a>

## IRemoteControlUIModule::RegisterExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 267 · prototype

```
void IRemoteControlUIModule::RegisterExposedEntitiesListSettingsForProtocol(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> & InSettings)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898353"></a>

## IRemoteControlUIModule::UnregisterExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 273 · prototype

```
void IRemoteControlUIModule::UnregisterExposedEntitiesListSettingsForProtocol(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> & InSettings)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898354"></a>

## IRemoteControlUIModule::RegisterExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 279 · prototype

```
void IRemoteControlUIModule::RegisterExposedEntitiesPanelExtender(const TSharedRef<IRCExposedEntitiesPanelExtender> & InExtender)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898355"></a>

## IRemoteControlUIModule::UnregisterExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 285 · prototype

```
void IRemoteControlUIModule::UnregisterExposedEntitiesPanelExtender(const TSharedRef<IRCExposedEntitiesPanelExtender> & InExtender)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898356"></a>

## IRemoteControlUIModule::RegisterExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 291 · prototype

```
void IRemoteControlUIModule::RegisterExposedEntitiesGroupWidgetFactory(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> & InFactory)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898357"></a>

## IRemoteControlUIModule::UnregisterExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 297 · prototype

```
void IRemoteControlUIModule::UnregisterExposedEntitiesGroupWidgetFactory(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> & InFactory)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898358"></a>

## IRemoteControlUIModule::RegisterExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 303 · prototype

```
void IRemoteControlUIModule::RegisterExposedEntityWidgetFactory(const TSharedRef<IRCPanelExposedEntityWidgetFactory> & InFactory)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898359"></a>

## IRemoteControlUIModule::UnregisterExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 309 · prototype

```
void IRemoteControlUIModule::UnregisterExposedEntityWidgetFactory(const TSharedRef<IRCPanelExposedEntityWidgetFactory> & InFactory)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898360"></a>

## IRemoteControlUIModule::RegisterWidgetFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 314 · prototype

```
void IRemoteControlUIModule::RegisterWidgetFactoryForType(UScriptStruct * RemoteControlEntityType,const FOnGenerateRCWidget & OnGenerateRCWidgetDelegate)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898361"></a>

## IRemoteControlUIModule::UnregisterWidgetFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 319 · prototype

```
void IRemoteControlUIModule::UnregisterWidgetFactoryForType(UScriptStruct * RemoteControlEntityType)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898362"></a>

## IRemoteControlUIModule::RegisterPropertyResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 324 · prototype

```
void IRemoteControlUIModule::RegisterPropertyResolver(FName InResolverId,const FRCPropertyResolver & InResolver)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898363"></a>

## IRemoteControlUIModule::UnregisterPropertyResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 329 · prototype

```
void IRemoteControlUIModule::UnregisterPropertyResolver(FName InResolverId)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898364"></a>

## IRemoteControlUIModule::HighlightPropertyInDetailsPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 337 · prototype

```
void IRemoteControlUIModule::HighlightPropertyInDetailsPanel(const FPropertyPath & Path) const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898365"></a>

## IRemoteControlUIModule::SelectObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 342 · prototype

```
void IRemoteControlUIModule::SelectObjects(const TArray<UObject * > & Objects) const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898366"></a>

## IRemoteControlUIModule::CreateCustomControllerWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/IRemoteControlUIModule.h, строка 347 · prototype

```
TSharedPtr<SWidget> IRemoteControlUIModule::CreateCustomControllerWidget(URCVirtualPropertyBase * InController,TSharedPtr<IPropertyHandle> InOriginalPropertyHandle) const
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898367"></a>

## FCustomTypeFilterData::FCustomTypeFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 22 · function

```
FCustomTypeFilterData::FCustomTypeFilterData(EEntityTypeCategories::Type InEntityTypeCategory,FFieldClass * InEntityType,FText InFilterDisplayName,const FName & InCustomTypeName=NAME_None)
```

AST · строки 22–31

```
23 Инициализирует — : Class(nullptr) , EntityType(InEntityType) , EntityTypeCategory(InEntityTypeCategory) , FilterDisplayName(InFilterDisplayName) , Color(FLinearColor::White) , CustomTypeName(InCustomTypeName) , AssetTypeActions(nullptr)
30 Пустое тело функции.
```

<a id="sym-898368"></a>

## FCustomTypeFilterData::FCustomTypeFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 33 · function

```
FCustomTypeFilterData::FCustomTypeFilterData(EEntityTypeCategories::Type InEntityTypeCategory,FFieldClass * InEntityType,FText InEntityTypeDisplayName,TSharedPtr<FFilterCategory> InCategory,const FName & InCustomTypeName=NAME_None)
```

AST · строки 33–43

```
34 Инициализирует — : Class(nullptr) , EntityType(InEntityType) , EntityTypeCategory(InEntityTypeCategory) , FilterDisplayName(InEntityTypeDisplayName) , Color(FLinearColor::White) , CustomTypeName(InCustomTypeName) , AssetTypeActions(nullptr)
42 Вызывает Categories.Add(InCategory)
```

<a id="sym-898369"></a>

## FCustomTypeFilterData::FCustomTypeFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 46 · function

```
FCustomTypeFilterData::FCustomTypeFilterData(TWeakPtr<IAssetTypeActions> InAssetTypeAction)
```

AST · строки 46–54

```
47 Инициализирует — : Class(nullptr) , EntityType(FObjectProperty::StaticClass()) , EntityTypeCategory(EEntityTypeCategories::Assets) , Color(FLinearColor::White) , CustomTypeName(NAME_None) , AssetTypeActions(InAssetTypeAction)
53 Пустое тело функции.
```

<a id="sym-898370"></a>

## FCustomTypeFilterData::FCustomTypeFilterData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 57 · function

```
FCustomTypeFilterData::FCustomTypeFilterData(UClass * InClass,TSharedPtr<FFilterCategory> InCategory,FLinearColor InColor)
```

AST · строки 57–66

```
58 Инициализирует — : Class(InClass) , EntityType(FObjectProperty::StaticClass()) , EntityTypeCategory(EEntityTypeCategories::Assets) , Color(InColor) , CustomTypeName(NAME_None) , AssetTypeActions(nullptr)
65 Вызывает Categories.Add(InCategory)
```

<a id="sym-898371"></a>

## FCustomTypeFilterData::AddCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 69 · prototype

```
void FCustomTypeFilterData::AddCategory(TSharedPtr<FFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-0897.md#sym-896834)

Комментарий исходника

```
Unlike normal filters, Type Filters are allowed to belong to multiple categories
```

<a id="sym-898372"></a>

## FCustomTypeFilterData::BuildBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 72 · prototype

```
void FCustomTypeFilterData::BuildBackendFilter(FRCFilter & OutFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896835)

Комментарий исходника

```
Add this filter to the input Backend Filter
```

<a id="sym-898373"></a>

## FCustomTypeFilterData::GetAssetTypeActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 75 · prototype

```
TSharedPtr<IAssetTypeActions> FCustomTypeFilterData::GetAssetTypeActions() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896836)

Комментарий исходника

```
Get the AssetTypeActions associated with this filter if they exist
```

<a id="sym-898374"></a>

## FCustomTypeFilterData::GetCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 78 · prototype

```
TArray<TSharedPtr<FFilterCategory>> FCustomTypeFilterData::GetCategories() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896837)

Комментарий исходника

```
Get the Catgories this filter belongs to
```

<a id="sym-898375"></a>

## FCustomTypeFilterData::GetClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 81 · prototype

```
UClass * FCustomTypeFilterData::GetClass() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896838)

Комментарий исходника

```
Get the UClass associated with this filter
```

<a id="sym-898376"></a>

## FCustomTypeFilterData::GetEntityType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 84 · prototype

```
FFieldClass * FCustomTypeFilterData::GetEntityType() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896839)

Комментарий исходника

```
Get the Property Type associated with this filter
```

<a id="sym-898377"></a>

## FCustomTypeFilterData::GetEntityTypeCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 87 · prototype

```
EEntityTypeCategories::Type FCustomTypeFilterData::GetEntityTypeCategory() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896840)

Комментарий исходника

```
Get the Entity Type Catgories this filter belongs to
```

<a id="sym-898378"></a>

## FCustomTypeFilterData::GetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 90 · prototype

```
FLinearColor FCustomTypeFilterData::GetColor() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896841)

Комментарий исходника

```
Get the color of this filter
```

<a id="sym-898379"></a>

## FCustomTypeFilterData::GetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 93 · prototype

```
FText FCustomTypeFilterData::GetName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896842)

Комментарий исходника

```
Get the logical name of this filter class
```

<a id="sym-898380"></a>

## FCustomTypeFilterData::GetFilterName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 96 · prototype

```
FString FCustomTypeFilterData::GetFilterName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896843)

Комментарий исходника

```
Get the display name of this filter class
```

<a id="sym-898381"></a>

## FCustomTypeFilterData::GetSlateIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 99 · prototype

```
FSlateIcon FCustomTypeFilterData::GetSlateIcon() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896844)

Комментарий исходника

```
Retrieves the appropriate icon for the filter.
```

<a id="sym-898382"></a>

## FCustomTypeFilterData::ResetBackendFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 102 · prototype

```
void FCustomTypeFilterData::ResetBackendFilter(FRCFilter & OutFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896845)

Комментарий исходника

```
Remove this filter from the input Backend Filter
```

<a id="sym-898383"></a>

## FCustomTypeFilterData::GetProperEntityDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 107 · prototype

```
FText FCustomTypeFilterData::GetProperEntityDisplayName() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896846)

Комментарий исходника

```
Returns proper name of the entity type to be displayed.
```

<a id="sym-898384"></a>

## FCustomTypeFilterData::GetProperEntityIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/CustomRCFilterData.h, строка 110 · prototype

```
FSlateIcon FCustomTypeFilterData::GetProperEntityIcon() const
```

[Разбор связанной реализации](symbols-0897.md#sym-896847)

Комментарий исходника

```
Returns proper icon of the entity type to be displayed.
```

<a id="sym-898385"></a>

## FRCFilter::AddTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 56 · prototype

```
void FRCFilter::AddTypeFilter(FFieldClass * InEntityTypeFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896848)

Комментарий исходника

```
Adds an entity type to the filters list.
```

<a id="sym-898386"></a>

## FRCFilter::AddTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 59 · prototype

```
void FRCFilter::AddTypeFilter(const FName InCustomTypeFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896849)

Комментарий исходника

```
Adds a custom type to the filters list.
```

<a id="sym-898387"></a>

## FRCFilter::AddTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 62 · prototype

```
void FRCFilter::AddTypeFilter(UClass * InAssetTypeFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896850)

Комментарий исходника

```
Adds an asset type to the filters list.
```

<a id="sym-898388"></a>

## FRCFilter::DoesPassFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 65 · prototype

```
bool FRCFilter::DoesPassFilters(FEntityFilterType InEntityItem)
```

[Разбор связанной реализации](symbols-0897.md#sym-896851)

Комментарий исходника

```
Returns true if the given item passes atleast one filter.
```

<a id="sym-898389"></a>

## FRCFilter::HasAnyActiveFilters

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 68 · prototype

```
bool FRCFilter::HasAnyActiveFilters()
```

[Разбор связанной реализации](symbols-0897.md#sym-896852)

Комментарий исходника

```
Returns true if atleast one of the type filters are populated.
```

<a id="sym-898390"></a>

## FRCFilter::RemoveTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 71 · prototype

```
void FRCFilter::RemoveTypeFilter(FFieldClass * InEntityTypeFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896853)

Комментарий исходника

```
Removes an entity type from the filters list.
```

<a id="sym-898391"></a>

## FRCFilter::RemoveTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 74 · prototype

```
void FRCFilter::RemoveTypeFilter(const FName & InCustomTypeFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896854)

Комментарий исходника

```
Removes a custom type from the filters list.
```

<a id="sym-898392"></a>

## FRCFilter::RemoveTypeFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Filters/RCFilter.h, строка 77 · prototype

```
void FRCFilter::RemoveTypeFilter(UClass * InAssetTypeFilter)
```

[Разбор связанной реализации](symbols-0897.md#sym-896855)

Комментарий исходника

```
Removes an asset type from the filters list.
```

<a id="sym-898393"></a>

## IRCExposedEntitiesPanelExtender::MakeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCExposedEntitiesPanelExtender.h, строка 22 · prototype

```
TSharedRef<SWidget> IRCExposedEntitiesPanelExtender::MakeWidget(URemoteControlPreset * Preset,const FArgs & Args)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898394"></a>

## FRCPanelExposedEntitiesGroupWidgetFactoryArgs::FRCPanelExposedEntitiesGroupWidgetFactoryArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesGroupWidgetFactory.h, строка 17 · function

```
FRCPanelExposedEntitiesGroupWidgetFactoryArgs::FRCPanelExposedEntitiesGroupWidgetFactoryArgs(const TWeakObjectPtr<URemoteControlPreset> InWeakPreset,const TArray<TSharedRef<FRemoteControlProperty>> InChildProperties)
```

AST · строки 17–22

```
20 Инициализирует — : WeakPreset(InWeakPreset) , ChildProperties(InChildProperties)
22 Пустое тело функции.
```

<a id="sym-898395"></a>

## IRCPanelExposedEntitiesGroupWidgetFactory::MakeWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesGroupWidgetFactory.h, строка 36 · prototype

```
TSharedRef<SWidget> IRCPanelExposedEntitiesGroupWidgetFactory::MakeWidget(const FRCPanelExposedEntitiesGroupWidgetFactoryArgs & Args)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898396"></a>

## IRCPanelExposedEntitiesGroupWidgetFactory::GetColumnName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesGroupWidgetFactory.h, строка 39 · prototype

```
FName IRCPanelExposedEntitiesGroupWidgetFactory::GetColumnName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898397"></a>

## IRCPanelExposedEntitiesGroupWidgetFactory::GetProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesGroupWidgetFactory.h, строка 42 · function

```
FName IRCPanelExposedEntitiesGroupWidgetFactory::GetProtocolName() const
```

AST · строки 42–42

```
42 Возвращает NAME_None
```

<a id="sym-898398"></a>

## IRCPanelExposedEntitiesListSettingsForProtocol::GetProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesListSettingsForProtocol.h, строка 15 · prototype

```
FName IRCPanelExposedEntitiesListSettingsForProtocol::GetProtocolName() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898399"></a>

## IRCPanelExposedEntitiesListSettingsForProtocol::GetListSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesListSettingsForProtocol.h, строка 18 · prototype

```
FRCPanelExposedEntitiesListSettingsData IRCPanelExposedEntitiesListSettingsForProtocol::GetListSettings(URemoteControlPreset * Preset) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898400"></a>

## IRCPanelExposedEntitiesListSettingsForProtocol::OnSettingsChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntitiesListSettingsForProtocol.h, строка 26 · prototype

```
void IRCPanelExposedEntitiesListSettingsForProtocol::OnSettingsChanged(URemoteControlPreset * Preset,const FRCPanelExposedEntitiesListSettingsData & ListSettings)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898401"></a>

## FRCPanelExposedPropertyWidgetArgs::FRCPanelExposedPropertyWidgetArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntityWidgetFactory.h, строка 17 · function

```
FRCPanelExposedPropertyWidgetArgs::FRCPanelExposedPropertyWidgetArgs(const TWeakObjectPtr<URemoteControlPreset> InWeakPreset,const TSharedRef<FRemoteControlProperty> InProperty)
```

AST · строки 17–22

```
20 Инициализирует — : WeakPreset(InWeakPreset) , Property(InProperty)
22 Пустое тело функции.
```

<a id="sym-898402"></a>

## IRCPanelExposedEntityWidgetFactory::MakePropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntityWidgetFactory.h, строка 36 · prototype

```
TSharedRef<SWidget> IRCPanelExposedEntityWidgetFactory::MakePropertyWidget(const FRCPanelExposedPropertyWidgetArgs & Args)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898403"></a>

## IRCPanelExposedEntityWidgetFactory::GetColumnName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntityWidgetFactory.h, строка 39 · prototype

```
FName IRCPanelExposedEntityWidgetFactory::GetColumnName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898404"></a>

## IRCPanelExposedEntityWidgetFactory::GetProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/IRCPanelExposedEntityWidgetFactory.h, строка 42 · function

```
FName IRCPanelExposedEntityWidgetFactory::GetProtocolName() const
```

AST · строки 42–42

```
42 Возвращает NAME_None
```

<a id="sym-898405"></a>

## IRCSignatureCustomization::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Signature/IRCSignatureCustomization.h, строка 13 · prototype

```
bool IRCSignatureCustomization::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,IRCSignatureItem * InSignatureItem) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898406"></a>

## IRCSignatureCustomization::AcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Signature/IRCSignatureCustomization.h, строка 15 · prototype

```
FReply IRCSignatureCustomization::AcceptDrop(const FDragDropEvent & InDragDropEvent,IRCSignatureItem * InSignatureItem) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898407"></a>

## IRCSignatureItem::ApplySignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Public/UI/Signature/IRCSignatureItem.h, строка 14 · prototype

```
void IRCSignatureItem::ApplySignature(TConstArrayView<TWeakObjectPtr<UObject>> InObjects)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-898408"></a>

## UE::WebRemoteControl::MakeHttpRequestHandler

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 10 · function

```
FHttpRequestHandler UE::WebRemoteControl::MakeHttpRequestHandler(FRCPreprocessorHandler Handler)
```

AST · строки 10–25

```
12 Возвращает FHttpRequestHandler::CreateLambda([WrappedHandler = MoveTemp(Handler)](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) { FPreprocessorResult Result = WrappedHandler(Request); if (Result.Result == EPreprocessorResult::RequestPassthrough) { return false; // Request not handled. } else { OnComplete(MoveTemp(Result.OptionalResponse)); return true; // Request handled. } })
```

<a id="sym-898409"></a>

## UE::WebRemoteControl::MakeHttpRequestHandler::__anon085bfc900102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 13 · function

```
UE::WebRemoteControl::MakeHttpRequestHandler::__anon085bfc900102(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 13–24

```
12 Захват лямбды — [WrappedHandler = MoveTemp(Handler)]
14 Объявляет — FPreprocessorResult Result = WrappedHandler(Request);
15 Если (Result.Result == EPreprocessorResult::RequestPassthrough)
17   Возвращает false
19 Иначе
21   Вызывает OnComplete(MoveTemp(Result.OptionalResponse))
22   Возвращает true
```

<a id="sym-898410"></a>

## UE::WebRemoteControl::SaveRemoteControlConfig

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 34 · function

```
void UE::WebRemoteControl::SaveRemoteControlConfig()
```

AST · строки 34–80

```
36 Объявляет — FString ConfigFilename = FPaths::ConvertRelativePathToFull(URemoteControlSettings::StaticClass()->GetConfigName());
38 Если (!FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*ConfigFilename))
40   Вызывает GetMutableDefault<URemoteControlSettings>()->SaveConfig()
42 Иначе
44   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*ConfigFilename))
46     Если (ISourceControlModule::Get().IsEnabled())
48       Если (SettingsHelpers::IsSourceControlled(ConfigFilename))
50         Объявляет — FText DisplayMessage = LOCTEXT("SaveConfigCheckoutMessage", "The configuration file for these settings is currently not checked out. Would you like to check it out from revision control?");
51         Если (FMessageDialog::Open(EAppMsgType::YesNo, DisplayMessage) == EAppReturnType::Yes)
53           Объявляет — constexpr bool bForceSourceControlUpdate = true;
54           Объявляет — constexpr bool bShowErrorInNotification = true;
55           Вызывает SettingsHelpers::CheckOutOrAddFile(ConfigFilename, bForceSourceControlUpdate, bShowErrorInNotification)
56           Вызывает GetMutableDefault<URemoteControlSettings>()->SaveConfig()
57           Завершает вызов без значения
62     Объявляет — FText DisplayMessage = LOCTEXT("MakeConfigWritable", "The configuration file for these settings is currently read only. Would you like to make it writable?");
63     Если (FMessageDialog::Open(EAppMsgType::YesNo, DisplayMessage) == EAppReturnType::Yes)
65       Если (FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ConfigFilename, false))
67         Вызывает GetMutableDefault<URemoteControlSettings>()->SaveConfig()
69       Иначе
71         Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("FailedToMakeWritable", "Could not make {0} writable."), FText::FromString(ConfigFilename));
71         Операция — ;
73         Объявляет — FNotificationInfo MakeWritableNotification(MoveTemp(ErrorMessage));
74         Записывает в MakeWritableNotification.ExpireDuration значение 3.0f
75         Вызывает FSlateNotificationManager::Get().AddNotification(MakeWritableNotification)
```

<a id="sym-898411"></a>

## UE::WebRemoteControl::AddIPToAllowlist

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 83 · function

```
void UE::WebRemoteControl::AddIPToAllowlist(FString IPAddress)
```

AST · строки 83–95

```
85 Если (TSharedPtr<SNotificationItem> Notification = NoPassphrasePrompt.Pin())
87   Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Pending)
89   Вызывает GetMutableDefault<URemoteControlSettings>()->AllowClient(IPAddress)
90   Вызывает SaveRemoteControlConfig()
92   Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
93   Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-898412"></a>

## UE::WebRemoteControl::CreatePassphrase

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 98 · function

```
void UE::WebRemoteControl::CreatePassphrase()
```

AST · строки 98–206

```
100 Если (TSharedPtr<SNotificationItem> Notification = NoPassphrasePrompt.Pin())
102   Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Pending)
104   Объявляет — TSharedPtr<SEditableTextBox> PassphraseIdentifierTextbox;
105   Объявляет — TSharedPtr<SEditableTextBox> PassphraseTextbox;
107   Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("RemoteControlCreatePassphrase", "Create Passphrase")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) .FocusWhenFirstShown(true);
114   Объявляет — auto OnPassphraseEntered = [Window, Notification](const FText& PassphraseIdentifier, const FText& PassphraseText) { FRCPassphrase PassphraseStruct; PassphraseStruct.Identifier = PassphraseIdentifier.ToString(); PassphraseStruct.Passphrase = FMD5::HashAnsiString(*PassphraseText.ToString()); GetMutableDefault<URemoteControlSettings>()->Passphrases.Add(MoveTemp(PassphraseStruct)); SaveRemoteControlConfig(); Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Success); Notification->ExpireAndFadeout(); if (Window) { Window->RequestDestroyWindow(); } };
131   Вызывает Window->SetContent( SNew(SBorder) .Padding(4.f) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 5.f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("CreatePassphraseDescription", "Create a passphrase for the client to use.")) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(PassphraseIdentifierTextbox, SEditableTextBox) .HintText(LOCTEXT("PassphraseIdentifier", "Passphrase Identifier (Optional)")) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(PassphraseTextbox, SEditableTextBox) .HintText(LOCTEXT("Passphrase", "Passphrase")) .OnTextCommitted_Lambda([PassphraseIdentifierTextbox, OnPassphraseEntered](const FText& InText, ETextCommit::Type CommitType) { if (PassphraseIdentifierTextbox && !InText.IsEmpty() && CommitType == ETextCommit::OnEnter) { OnPassphraseEntered(PassphraseIdentifierTextbox->GetText(), InText); } }) ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda([PassphraseTextbox, PassphraseIdentifierTextbox, OnPassphraseEntered]() { if (PassphraseIdentifierTextbox && PassphraseTextbox && !PassphraseTextbox->GetText().IsEmpty()) { OnPassphraseEntered(PassphraseIdentifierTextbox->GetText(), PassphraseTextbox->GetText()); } return FReply::Handled(); }) ] ] )
184   Вызывает Window->GetOnWindowClosedEvent().AddLambda([Notification](const TSharedRef<SWindow>&) { if (Notification->GetCompletionState() == SNotificationItem::ECompletionState::CS_Pending) { Notification->SetText(NoActionTakenText); Notification->SetSubText(FText::GetEmpty()); Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Fail); Notification->ExpireAndFadeout(); } })
195   Вызывает Window->GetOnWindowActivatedEvent().AddLambda([PassphraseTextbox]() { if (PassphraseTextbox) { constexpr uint32 UserIndex = 0; FSlateApplication::Get().SetUserFocus(UserIndex, PassphraseTextbox, EFocusCause::SetDirectly); } })
204   Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
```

<a id="sym-898413"></a>

## UE::WebRemoteControl::CreatePassphrase::__anon085bfc900202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 115 · function

```
UE::WebRemoteControl::CreatePassphrase::__anon085bfc900202(const FText& PassphraseIdentifier, const FText& PassphraseText)
```

Лямбда AST · строки 115–129

```
114 Захват лямбды — [Window, Notification]
116 Объявляет — FRCPassphrase PassphraseStruct;
117 Записывает в PassphraseStruct.Identifier значение PassphraseIdentifier.ToString()
118 Записывает в PassphraseStruct.Passphrase значение FMD5::HashAnsiString(*PassphraseText.ToString())
119 Вызывает GetMutableDefault<URemoteControlSettings>()->Passphrases.Add(MoveTemp(PassphraseStruct))
120 Вызывает SaveRemoteControlConfig()
122 Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
123 Вызывает Notification->ExpireAndFadeout()
125 Если (Window)
127   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-898414"></a>

## UE::WebRemoteControl::CreatePassphrase::__anon085bfc900302

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 157 · function

```
UE::WebRemoteControl::CreatePassphrase::__anon085bfc900302(const FText& InText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — [PassphraseIdentifierTextbox, OnPassphraseEntered]
158 Если (PassphraseIdentifierTextbox && !InText.IsEmpty() && CommitType == ETextCommit::OnEnter)
160   Вызывает OnPassphraseEntered(PassphraseIdentifierTextbox->GetText(), InText)
```

<a id="sym-898415"></a>

## UE::WebRemoteControl::CreatePassphrase::__anon085bfc900402

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 172 · function

```
UE::WebRemoteControl::CreatePassphrase::__anon085bfc900402()
```

Лямбда AST · строки 172–179

```
171 Захват лямбды — [PassphraseTextbox, PassphraseIdentifierTextbox, OnPassphraseEntered]
173 Если (PassphraseIdentifierTextbox && PassphraseTextbox && !PassphraseTextbox->GetText().IsEmpty())
175   Вызывает OnPassphraseEntered(PassphraseIdentifierTextbox->GetText(), PassphraseTextbox->GetText())
178 Возвращает FReply::Handled()
```

<a id="sym-898416"></a>

## UE::WebRemoteControl::CreatePassphrase::__anon085bfc900502

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 185 · function

```
UE::WebRemoteControl::CreatePassphrase::__anon085bfc900502(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 185–193

```
184 Захват лямбды — [Notification]
186 Если (Notification->GetCompletionState() == SNotificationItem::ECompletionState::CS_Pending)
188   Вызывает Notification->SetText(NoActionTakenText)
189   Вызывает Notification->SetSubText(FText::GetEmpty())
190   Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Fail)
191   Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-898417"></a>

## UE::WebRemoteControl::CreatePassphrase::__anon085bfc900602

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 196 · function

```
UE::WebRemoteControl::CreatePassphrase::__anon085bfc900602()
```

Лямбда AST · строки 196–202

```
195 Захват лямбды — [PassphraseTextbox]
197 Если (PassphraseTextbox)
199   Объявляет — constexpr uint32 UserIndex = 0;
200   Вызывает FSlateApplication::Get().SetUserFocus(UserIndex, PassphraseTextbox, EFocusCause::SetDirectly)
```

<a id="sym-898418"></a>

## UE::WebRemoteControl::DisableRemotePassphrases

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 209 · function

```
void UE::WebRemoteControl::DisableRemotePassphrases()
```

AST · строки 209–231

```
211 Если (TSharedPtr<SNotificationItem> Notification = NoPassphrasePrompt.Pin())
213   Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Pending)
215   Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("DisableRemotePassphrases", "Are you sure you want to disable passphrase requirement for remote clients? This will allow anyone on your network to access the remote control servers and could open you up to vulnerabilities.")) == EAppReturnType::Yes)
217     Записывает в GetMutableDefault<URemoteControlSettings>()->bEnforcePassphraseForRemoteClients значение false
218     Вызывает SaveRemoteControlConfig()
220     Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
221     Вызывает Notification->ExpireAndFadeout()
223   Иначе
225     Вызывает Notification->SetText(NoActionTakenText)
226     Вызывает Notification->SetSubText(FText::GetEmpty())
227     Вызывает Notification->SetCompletionState(SNotificationItem::ECompletionState::CS_Fail)
228     Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-898419"></a>

## UE::WebRemoteControl::RemotePassphraseEnforcementPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 235 · function

```
FPreprocessorResult UE::WebRemoteControl::RemotePassphraseEnforcementPreprocessor(const FHttpServerRequest & Request)
```

AST с фрагментами · строки 235–348

```
237 Если (GetDefault<URemoteControlSettings>()->bRestrictServerAccess)
239   Если (Request.PeerAddress)
241     Объявляет — constexpr bool bAppendPort = false;
242     Объявляет — FString PeerAddress = Request.PeerAddress->ToString(bAppendPort);
244     Если (!GetDefault<URemoteControlSettings>()->bEnforcePassphraseForRemoteClients)
246       Возвращает FPreprocessorResult::Passthrough()
249     Объявляет — auto IsLocal = [](const FString& Address) { return Address.Contains(TEXT("127.0.0.1")) || Address.Contains(TEXT("localhost")); };
254     Объявляет — bool bContainsForwardedAddress = false;
255     Если (IsLocal(PeerAddress))
257       Если (const TArray<FString>* ForwardedIP = Request.Headers.Find(WebRemoteControlInternalUtils::ForwardedIPHeader))
259         Если (ForwardedIP->Num())
261           Записывает в PeerAddress значение ForwardedIP->Last()
263           Если (GetDefault<URemoteControlSettings>()->IsClientAllowed(PeerAddress) || IsLocal(PeerAddress))
265             Возвращает FPreprocessorResult::Passthrough()
267           Иначе
270             Записывает в bContainsForwardedAddress значение true
273         Иначе
275           Возвращает FPreprocessorResult::Passthrough()
278       Иначе
280         Возвращает FPreprocessorResult::Passthrough()
285     Если (!bContainsForwardedAddress && GetDefault<URemoteControlSettings>()->IsClientAllowed(PeerAddress))
287       Возвращает FPreprocessorResult::Passthrough()
290     Если (GetDefault<URemoteControlSettings>()->Passphrases.Num())
292       Объявляет — const TArray<FString>* PassphraseHeader = Request.Headers.Find(WebRemoteControlInternalUtils::PassphraseHeader);
293       Если (!PassphraseHeader || PassphraseHeader->Num() == 0)
295         Возвращает FPreprocessorResult::Deny(TEXT("Remote passphrase enforcement is enabled but no passphrase was specified!"))
298       Если (!WebRemoteControlInternalUtils::CheckPassphrase(PassphraseHeader->Last()))
300         Возвращает FPreprocessorResult::Deny(WebRemoteControlInternalUtils::InvalidPassphraseError)
302       Иначе
304         Возвращает FPreprocessorResult::Passthrough()
307     Иначе
315       Ветка препроцессора — #if WITH_EDITOR
316         Если (GEditor)
318           Если (!NoPassphrasePrompt.IsValid() || NoPassphrasePrompt.Pin()->GetCompletionState() == SNotificationItem::CS_None)
320             Объявляет — FNotificationInfo Info(LOCTEXT("NoPassphraseNotificationHeader", "Remote control request denied!"));
321             Записывает в Info.SubText значение FText::Format(LOCTEXT("NoPassphraseNotificationSubtext", "A remote control request was made by an external client ({0}) without a passphrase."), FText::FromString(PeerAddress))
322             Записывает в Info.bFireAndForget значение false
323             Записывает в Info.FadeInDuration значение 0.5f
324             Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("AllowListIP", "AllowList IP"), LOCTEXT("AllowListTooltip", "Add this IP to the list of allowed IPs that can make remote control requests without a passphrase."), FSimpleDelegate::CreateStatic(&AddIPToAllowlist, PeerAddress)))
325             Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("CreatePassphrase", "Create Passphrase"), LOCTEXT("CreatePassPhraseTooltip", "Create a passphrase for this client to use."), FSimpleDelegate::CreateStatic(&CreatePassphrase)))
326             Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("DisableRemotePassphrase", "Disable Passphrases"), LOCTEXT("DisableRemotePassphrasesTooltip", "Disable the requirement for remote control requests coming from external clients to have a passphrase.\nWarning: This should only be done as a last resort since all clients on the network will be able to access your servers."), FSimpleDelegate::CreateStatic(&DisableRemotePassphrases)))
327             Записывает в Info.WidthOverride значение 450.f
328             Записывает в NoPassphrasePrompt значение FSlateNotificationManager::Get().AddNotification(MoveTemp(Info))
329             Вызывает NoPassphrasePrompt.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
330             Возвращает FPreprocessorResult::Deny(TEXT("A passphrase for remote control is required. See editor for resolving this."))
332           Иначе
334             Возвращает FPreprocessorResult::Deny(TEXT("A passphrase for remote control is required. See editor for resolving this."))
337         Фрагмент с неоднозначным синтаксисом — else
341       Возвращает FPreprocessorResult::Deny(TEXT("A passphrase for remote control is required but we can't create one in -game or packaged."))
347 Возвращает FPreprocessorResult::Passthrough()
```

<a id="sym-898420"></a>

## UE::WebRemoteControl::RemotePassphraseEnforcementPreprocessor::__anon085bfc900702

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 250 · function

```
UE::WebRemoteControl::RemotePassphraseEnforcementPreprocessor::__anon085bfc900702(const FString& Address)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — []
251 Возвращает Address.Contains(TEXT("127.0.0.1")) || Address.Contains(TEXT("localhost"))
```

<a id="sym-898421"></a>

## UE::WebRemoteControl::PassphrasePreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 351 · function

```
FPreprocessorResult UE::WebRemoteControl::PassphrasePreprocessor(const FHttpServerRequest & Request)
```

AST · строки 351–369

```
353 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
355 Объявляет — TArray<FString> ValueArray = {};
356 Если (Request.Headers.Find(WebRemoteControlInternalUtils::PassphraseHeader))
358   Записывает в ValueArray значение Request.Headers[WebRemoteControlInternalUtils::PassphraseHeader]
361 Объявляет — const FString Passphrase = !ValueArray.IsEmpty() ? ValueArray.Last() : "";
363 Если (!WebRemoteControlInternalUtils::CheckPassphrase(Passphrase))
365   Возвращает FPreprocessorResult::Deny(WebRemoteControlInternalUtils::InvalidPassphraseError)
368 Возвращает FPreprocessorResult::Passthrough()
```

<a id="sym-898422"></a>

## UE::WebRemoteControl::IPValidationPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 375 · function

```
FPreprocessorResult UE::WebRemoteControl::IPValidationPreprocessor(const FHttpServerRequest & Request)
```

AST · строки 375–430

```
377 Если (GetDefault<URemoteControlSettings>()->bRestrictServerAccess)
379   Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
381   Объявляет — FString OriginHeader;
382   Если (const TArray<FString>* OriginHeaders = Request.Headers.Find(WebRemoteControlInternalUtils::OriginHeader))
384     Если (OriginHeaders->Num())
386       Записывает в OriginHeader значение (*OriginHeaders)[0]
390   Вызывает OriginHeader.RemoveSpacesInline()
391   Вызывает OriginHeader.TrimStartAndEndInline()
393   Объявляет — auto SimplifyAddress = [] (FString Address) { Address.RemoveFromStart(TEXT("https://www.")); Address.RemoveFromStart(TEXT("http://www.")); Address.RemoveFromStart(TEXT("https://")); Address.RemoveFromStart(TEXT("http://")); Address.RemoveFromEnd(TEXT("/")); return Address; };
403   Объявляет — const FString SimplifiedOrigin = SimplifyAddress(OriginHeader);
404   Объявляет — const FWildcardString SimplifiedAllowedOrigin = SimplifyAddress(GetDefault<URemoteControlSettings>()->AllowedOrigin);
405   Если (!SimplifiedOrigin.IsEmpty() && GetDefault<URemoteControlSettings>()->AllowedOrigin != TEXT("*"))
407     Если (!SimplifiedAllowedOrigin.IsMatch(SimplifiedOrigin))
409       Возвращает FPreprocessorResult::Deny(FString::Printf(TEXT("Client origin %s does not respect the allowed origin set in Remote Control Settings."), *OriginHeader))
413   Если (Request.PeerAddress)
415     Объявляет — constexpr bool bAppendPort = false;
416     Объявляет — FString ClientIP = Request.PeerAddress->ToString(bAppendPort);
419     Если (ClientIP != TEXT("localhost") && ClientIP != TEXT("127.0.0.1"))
421       Если (!GetDefault<URemoteControlSettings>()->IsClientAllowed(ClientIP))
423         Возвращает FPreprocessorResult::Deny(FString::Printf(TEXT("Client IP %s does not respect the allowed IP set in Remote Control Settings."), *ClientIP))
429 Возвращает FPreprocessorResult::Passthrough()
```

<a id="sym-898423"></a>

## UE::WebRemoteControl::IPValidationPreprocessor::__anon085bfc900802

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.cpp, строка 394 · function

```
UE::WebRemoteControl::IPValidationPreprocessor::__anon085bfc900802(FString Address)
```

Лямбда AST · строки 394–401

```
393 Захват лямбды — []
395 Вызывает Address.RemoveFromStart(TEXT("https://www."))
396 Вызывает Address.RemoveFromStart(TEXT("http://www."))
397 Вызывает Address.RemoveFromStart(TEXT("https://"))
398 Вызывает Address.RemoveFromStart(TEXT("http://"))
399 Вызывает Address.RemoveFromEnd(TEXT("/"))
400 Возвращает Address
```

<a id="sym-898424"></a>

## UE::WebRemoteControl::FPreprocessorResult::Passthrough

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 52 · function

```
FPreprocessorResult UE::WebRemoteControl::FPreprocessorResult::Passthrough()
```

Возвращает результат FPreprocessorResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FPreprocessorResult()
```

<a id="sym-898425"></a>

## UE::WebRemoteControl::FPreprocessorResult::Deny

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 58 · function

```
FPreprocessorResult UE::WebRemoteControl::FPreprocessorResult::Deny(const FString & ErrorMessage)
```

AST · строки 58–68

```
60 Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *ErrorMessage)
61 Вызывает IRemoteControlModule::BroadcastError(ErrorMessage)
63 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
64 Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(ErrorMessage, Response->Body)
65 Записывает в Response->Code значение EHttpServerResponseCodes::Denied
67 Возвращает FPreprocessorResult{ EPreprocessorResult::RequestHandled, MoveTemp(Response) }
```

<a id="sym-898426"></a>

## UE::WebRemoteControl::FPreprocessorResult::FPreprocessorResult

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 76 · prototype

```
UE::WebRemoteControl::FPreprocessorResult::FPreprocessorResult()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898427"></a>

## UE::WebRemoteControl::FPreprocessorResult::FPreprocessorResult

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 77 · function

```
UE::WebRemoteControl::FPreprocessorResult::FPreprocessorResult(EPreprocessorResult InResult,TUniquePtr<FHttpServerResponse> InOptionalResponse)
```

AST · строки 77–79

```
78 Инициализирует — : Result(InResult), OptionalResponse(MoveTemp(InOptionalResponse))
79 Пустое тело функции.
```

<a id="sym-898428"></a>

## UE::WebRemoteControl::MakeHttpRequestHandler

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 85 · prototype

```
FHttpRequestHandler UE::WebRemoteControl::MakeHttpRequestHandler(FRCPreprocessorHandler Handler)
```

[Разбор связанной реализации](symbols-0899.md#sym-898408)

Комментарий исходника

```
Utility function to wrap a preprocessor handler to a http request handler than the HttpRouter can take.
```

<a id="sym-898429"></a>

## UE::WebRemoteControl::SaveRemoteControlConfig

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 89 · prototype

```
void UE::WebRemoteControl::SaveRemoteControlConfig()
```

[Разбор связанной реализации](symbols-0899.md#sym-898410)

Комментарий исходника

```
Attempt saving the remote control config, checkouting it if needed.
```

<a id="sym-898430"></a>

## UE::WebRemoteControl::AddIPToAllowlist

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 92 · prototype

```
void UE::WebRemoteControl::AddIPToAllowlist(FString IPAddress)
```

[Разбор связанной реализации](symbols-0899.md#sym-898411)

Комментарий исходника

```
Add IP to the list of IPs that should be let through by RC.
```

<a id="sym-898431"></a>

## UE::WebRemoteControl::CreatePassphrase

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 95 · prototype

```
void UE::WebRemoteControl::CreatePassphrase()
```

[Разбор связанной реализации](symbols-0899.md#sym-898412)

Комментарий исходника

```
Prompts the user to create a passphrase.
```

<a id="sym-898432"></a>

## UE::WebRemoteControl::DisableRemotePassphrases

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 98 · prototype

```
void UE::WebRemoteControl::DisableRemotePassphrases()
```

[Разбор связанной реализации](symbols-0899.md#sym-898418)

Комментарий исходника

```
Disables remote passphrase enforcement by modifying a RC project setting.
```

<a id="sym-898433"></a>

## UE::WebRemoteControl::RemotePassphraseEnforcementPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 102 · prototype

```
FPreprocessorResult UE::WebRemoteControl::RemotePassphraseEnforcementPreprocessor(const FHttpServerRequest & Request)
```

[Разбор связанной реализации](symbols-0899.md#sym-898419)

Комментарий исходника

```
Notifies the editor if a client tries to access the RC server without a passphrase.
```

<a id="sym-898434"></a>

## UE::WebRemoteControl::PassphrasePreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 105 · prototype

```
FPreprocessorResult UE::WebRemoteControl::PassphrasePreprocessor(const FHttpServerRequest & Request)
```

[Разбор связанной реализации](symbols-0899.md#sym-898421)

Комментарий исходника

```
Checks whether a request has a valid passphrase when passphrases are enabled for this editor.
```

<a id="sym-898435"></a>

## UE::WebRemoteControl::IPValidationPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlDefaultPreprocessors.h, строка 111 · prototype

```
FPreprocessorResult UE::WebRemoteControl::IPValidationPreprocessor(const FHttpServerRequest & Request)
```

[Разбор связанной реализации](symbols-0899.md#sym-898422)

Комментарий исходника

```
Checks whether an IP is in a valid range for making remote control requests. 
Also checks for a valid origin to block malicious requests from web browsers.
Can be controlled using the Allowed Origin and AllowedIP remote control settings.
```

<a id="sym-898436"></a>

## RemoteControlModels::SanitizeMetadata

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 31 · function

```
TMap<FName,FString> RemoteControlModels::SanitizeMetadata(const TMap<FName,FString> & InMetadata)
```

AST · строки 31–46

```
33 Объявляет — TMap<FName, FString> OutMetadata;
34 Вызывает OutMetadata.Reserve(InMetadata.Num())
35 Объявляет — auto IsValid = [] (const TTuple<FName, FString>& InTuple) { return InTuple.Key == Name_UIMin || InTuple.Key == Name_UIMax || InTuple.Key == Name_ClampMin || InTuple.Key == Name_ClampMax || InTuple.Key == Name_ToolTip; };
44 Вызывает Algo::TransformIf(InMetadata, OutMetadata, IsValid, [](const TTuple<FName, FString>& InTuple) { return InTuple; })
45 Возвращает OutMetadata
```

<a id="sym-898437"></a>

## RemoteControlModels::SanitizeMetadata::__anon309dcc7a0102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 36 · function

```
RemoteControlModels::SanitizeMetadata::__anon309dcc7a0102(const TTuple<FName, FString>& InTuple)
```

Лямбда AST · строки 36–42

```
35 Захват лямбды — []
37 Возвращает InTuple.Key == Name_UIMin || InTuple.Key == Name_UIMax || InTuple.Key == Name_ClampMin || InTuple.Key == Name_ClampMax || InTuple.Key == Name_ToolTip
```

<a id="sym-898438"></a>

## RemoteControlModels::SanitizeMetadata::__anon309dcc7a0202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 44 · function

```
RemoteControlModels::SanitizeMetadata::__anon309dcc7a0202(const TTuple<FName, FString>& InTuple)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает InTuple
```

<a id="sym-898439"></a>

## RemoteControlModels::SanitizeAssetMetadata

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 48 · function

```
TMap<FName,FString> RemoteControlModels::SanitizeAssetMetadata(const FAssetDataTagMap & InAssetMetadata)
```

AST · строки 48–61

```
50 Объявляет — TMap<FName, FString> OutMetadata;
51 Вызывает OutMetadata.Reserve(InAssetMetadata.Num())
52 Объявляет — auto IsValid = [] (const TTuple<FName, FString>& InTuple) { return InTuple.Key != NAME_FiBData && InTuple.Key != NAME_ClassFlags && InTuple.Key != NAME_AssetImportData; };
59 Вызывает Algo::TransformIf(InAssetMetadata, OutMetadata, IsValid, [](const TTuple<FName, FString>& InTuple) { return InTuple; })
60 Возвращает OutMetadata
```

<a id="sym-898440"></a>

## RemoteControlModels::SanitizeAssetMetadata::__anon309dcc7a0302

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 53 · function

```
RemoteControlModels::SanitizeAssetMetadata::__anon309dcc7a0302(const TTuple<FName, FString>& InTuple)
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — []
54 Возвращает InTuple.Key != NAME_FiBData && InTuple.Key != NAME_ClassFlags && InTuple.Key != NAME_AssetImportData
```

<a id="sym-898441"></a>

## RemoteControlModels::SanitizeAssetMetadata::__anon309dcc7a0402

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 59 · function

```
RemoteControlModels::SanitizeAssetMetadata::__anon309dcc7a0402(const TTuple<FName, FString>& InTuple)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает InTuple
```

<a id="sym-898442"></a>

## FRCObjectDescription::FRCObjectDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 72 · prototype

```
FRCObjectDescription::FRCObjectDescription()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898443"></a>

## FRCObjectDescription::FRCObjectDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 74 · function

```
FRCObjectDescription::FRCObjectDescription(UObject * InObject)
```

AST с фрагментами · строки 74–92

```
76 Вызывает checkSlow(InObject)
78 Ветка препроцессора — #if WITH_EDITOR
79   Если (AActor* Actor = Cast<AActor>(InObject))
81     Записывает в Name значение Actor->GetActorLabel()
83   Фрагмент с неоднозначным синтаксисом — else
87 Записывает в Name значение InObject->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) ? InObject->GetClass()->GetName() : InObject->GetName()
90 Записывает в Class значение InObject->GetClass()->GetName()
91 Записывает в Path значение InObject->GetPathName()
```

<a id="sym-898444"></a>

## FRCPropertyDescription::FRCPropertyDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 112 · prototype

```
FRCPropertyDescription::FRCPropertyDescription()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898445"></a>

## FRCPropertyDescription::FRCPropertyDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 114 · function

```
FRCPropertyDescription::FRCPropertyDescription(const FProperty * Property)
```

AST · строки 114–203

```
116 Вызывает checkSlow(Property)
118 Записывает в Name значение Property->GetName()
120 Ветка препроцессора — #if WITH_EDITORONLY_DATA
121   Записывает в DisplayName значение Property->GetDisplayNameText()
122   Ветка препроцессора — #else
123     Записывает в DisplayName значение FText::FromString(Name)
126 Объявляет — const FProperty* ValueProperty = Property;
128 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
130   Записывает в ContainerType значение Property->GetCPPType()
131   Записывает в ValueProperty значение ArrayProperty->Inner
133 Иначе
133   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
135     Записывает в ContainerType значение Property->GetCPPType()
136     Записывает в ValueProperty значение SetProperty->ElementProp
138   Иначе
138     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
140       Записывает в ContainerType значение Property->GetCPPType()
141       Записывает в KeyType значение MapProperty->KeyProp->GetCPPType()
142       Записывает в ValueProperty значение MapProperty->ValueProp
144     Иначе
144       Если (Property->ArrayDim > 1)
146         Записывает в ContainerType значение TEXT("CArray")
150 Записывает в Type значение ValueProperty->GetCPPType()
152 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ValueProperty))
154   Если (UClass* Class = ObjectProperty->PropertyClass)
156     Записывает в Type значение FString::Printf(TEXT("%s%s"), Class->GetPrefixCPP(), *Class->GetName())
157     Записывает в TypePath значение *Class->GetPathName()
161 Ветка препроцессора — #if WITH_EDITOR
162   Записывает в Metadata значение Property->GetMetaDataMap() ? RemoteControlModels::SanitizeMetadata(*Property->GetMetaDataMap()) : TMap<FName, FString>()
163   Записывает в Description значение Property->GetMetaData("ToolTip")
167 Объявляет — UEnum* Enum = nullptr;
169 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(ValueProperty))
171   Записывает в Enum значение EnumProperty->GetEnum()
174 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(ValueProperty))
176   Записывает в Enum значение ByteProperty->Enum
179 Если (Enum)
181   Объявляет — const int32 EnumCount = Enum->NumEnums() - 1;
182   Объявляет — TStringBuilder<256> Builder;
183   Цикл — for (int32 Index = 0; Index < EnumCount; ++Index)
185     Объявляет — FString Text = Enum->GetDisplayNameTextByIndex(Index).ToString();
186     Если (Text.IsEmpty())
188       Записывает в Text значение Enum->GetNameStringByIndex(Index)
191     Если (Index > 0)
193       Вызывает Builder.Append(TEXT(", "))
195     Вызывает Builder.Append(Text)
198   Если (Builder.Len() > 0)
200     Записывает в Metadata.FindOrAdd(RemoteControlModels::Name_EnumValues) значение Builder.ToString()
```

<a id="sym-898446"></a>

## FRCFunctionDescription::FRCFunctionDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 243 · prototype

```
FRCFunctionDescription::FRCFunctionDescription()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898447"></a>

## FRCFunctionDescription::FRCFunctionDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 245 · function

```
FRCFunctionDescription::FRCFunctionDescription(const UFunction * Function)
```

AST · строки 245–259

```
246 Инициализирует — : Name(Function->GetName())
248 Вызывает checkSlow(Function)
249 Ветка препроцессора — #if WITH_EDITOR
250   Записывает в Description значение Function->GetMetaData("ToolTip")
252 Цикл — for (TFieldIterator<FProperty> It(Function); It; ++It)
254   Если (It && It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm))
256     Вызывает Arguments.Emplace(*It)
```

<a id="sym-898448"></a>

## FRCExposedPropertyDescription::FRCExposedPropertyDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 279 · prototype

```
FRCExposedPropertyDescription::FRCExposedPropertyDescription()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898449"></a>

## FRCExposedPropertyDescription::FRCExposedPropertyDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 281 · function

```
FRCExposedPropertyDescription::FRCExposedPropertyDescription(const FRemoteControlProperty & RCProperty)
```

AST · строки 281–288

```
282 Инициализирует — : DisplayName(RCProperty.GetLabel())
284 Записывает в UnderlyingProperty значение RCProperty.GetProperty()
285 Записывает в Metadata значение RCProperty.GetMetadata()
286 Записывает в ID значение RCProperty.GetId().ToString()
287 Вызывает OwnerObjects.Append(RCProperty.GetBoundObjects())
```

<a id="sym-898450"></a>

## FRCExposedFunctionDescription::FRCExposedFunctionDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 316 · prototype

```
FRCExposedFunctionDescription::FRCExposedFunctionDescription()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898451"></a>

## FRCExposedFunctionDescription::FRCExposedFunctionDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 318 · function

```
FRCExposedFunctionDescription::FRCExposedFunctionDescription(const FRemoteControlFunction & Function)
```

AST · строки 318–324

```
319 Инициализирует — : DisplayName(Function.GetLabel()) , ID(Function.GetId().ToString()) , UnderlyingFunction(Function.GetFunction())
323 Вызывает OwnerObjects.Append(Function.GetBoundObjects())
```

<a id="sym-898452"></a>

## FRCExposedActorDescription::FRCExposedActorDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 348 · prototype

```
FRCExposedActorDescription::FRCExposedActorDescription()
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898453"></a>

## FRCExposedActorDescription::FRCExposedActorDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 350 · function

```
FRCExposedActorDescription::FRCExposedActorDescription(const FRemoteControlActor & InExposedActor)
```

AST · строки 350–359

```
351 Инициализирует — : DisplayName(InExposedActor.GetLabel())
353 Если (AActor* Actor = Cast<AActor>(InExposedActor.Path.ResolveObject()))
355   Записывает в UnderlyingActor значение FRCObjectDescription{ Actor }
358 Записывает в ID значение InExposedActor.GetId().ToString()
```

<a id="sym-898454"></a>

## FRCControllerDescription::FRCControllerDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 379 · prototype

```
FRCControllerDescription::FRCControllerDescription()
```

Явное объявление · строки 379–379

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898455"></a>

## FRCControllerDescription::FRCControllerDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 381 · function

```
FRCControllerDescription::FRCControllerDescription(const URCVirtualPropertyBase * InController)
```

AST · строки 381–394

```
383 Если (!InController || !InController->GetProperty())
385   Завершает вызов без значения
388 Записывает в DisplayName значение InController->DisplayName
389 Записывает в Description значение InController->Description
390 Записывает в ID значение InController->Id.ToString()
391 Записывает в Path значение InController->GetPathName()
392 Записывает в Type значение InController->GetProperty()->GetCPPType()
393 Записывает в Metadata значение InController->Metadata
```

<a id="sym-898456"></a>

## FRCControllerModifiedDescription::FRCControllerModifiedDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 426 · prototype

```
FRCControllerModifiedDescription::FRCControllerModifiedDescription()
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898457"></a>

## FRCControllerModifiedDescription::FRCControllerModifiedDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 428 · function

```
FRCControllerModifiedDescription::FRCControllerModifiedDescription(const URemoteControlPreset * InPreset,const TArray<FGuid> & InModifiedControllers)
```

AST · строки 428–440

```
430 Если (!InPreset)
432   Завершает вызов без значения
435 Перебор — for (const FGuid& ControllerId : InModifiedControllers)
437   Вызывает AddModifiedController(InPreset, ControllerId)
```

<a id="sym-898458"></a>

## FRCControllerModifiedDescription::AddModifiedController

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 451 · function

```
void FRCControllerModifiedDescription::AddModifiedController(const URemoteControlPreset * InPreset,const FGuid & InControllerId)
```

AST · строки 451–463

```
453 Если (!InPreset)
455   Завершает вызов без значения
458 Если (URCVirtualPropertyBase* Controller = InPreset->GetController(InControllerId))
460   Вызывает Controllers.Emplace(Controller)
461   Вызывает ChangedValues.Emplace(Controller->GetDisplayValueAsString())
```

<a id="sym-898459"></a>

## FRCPresetLayoutGroupDescription::FRCPresetLayoutGroupDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 471 · prototype

```
FRCPresetLayoutGroupDescription::FRCPresetLayoutGroupDescription()
```

Явное объявление · строки 471–471

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898460"></a>

## FRCPresetLayoutGroupDescription::FRCPresetLayoutGroupDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 473 · function

```
FRCPresetLayoutGroupDescription::FRCPresetLayoutGroupDescription(const URemoteControlPreset * Preset,const FRemoteControlPresetGroup & Group)
```

AST · строки 473–481

```
474 Инициализирует — : Name(Group.Name)
476 Вызывает checkSlow(Preset)
477 Перебор — for (const FGuid& EntityId : Group.GetFields())
479   Вызывает AddExposedField(Preset, EntityId)
```

<a id="sym-898461"></a>

## FRCPresetLayoutGroupDescription::FRCPresetLayoutGroupDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 483 · function

```
FRCPresetLayoutGroupDescription::FRCPresetLayoutGroupDescription(const URemoteControlPreset * Preset,const FRemoteControlPresetGroup & Group,const TArray<FGuid> & EntityIds)
```

AST · строки 483–491

```
484 Инициализирует — : Name(Group.Name)
486 Вызывает checkSlow(Preset)
487 Перебор — for (const FGuid& Id : EntityIds)
489   Вызывает AddExposedField(Preset, Id)
```

<a id="sym-898462"></a>

## FRCPresetLayoutGroupDescription::AddExposedField

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 508 · function

```
void FRCPresetLayoutGroupDescription::AddExposedField(const URemoteControlPreset * Preset,const FGuid & EntityId)
```

AST · строки 508–531

```
510 Если (TSharedPtr<const FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(EntityId).Pin())
512   Если (FProperty* Property = RCProperty->GetProperty())
514     Вызывает ExposedProperties.Emplace(*RCProperty)
517 Иначе
517   Если (TSharedPtr<const FRemoteControlFunction> RCFunction = Preset->GetExposedEntity<FRemoteControlFunction>(EntityId).Pin())
519     Если (RCFunction->GetFunction())
521       Вызывает ExposedFunctions.Emplace(*RCFunction)
524   Иначе
524     Если (TSharedPtr<const FRemoteControlActor> RCActor = Preset->GetExposedEntity<FRemoteControlActor>(EntityId).Pin())
526       Если (RCActor->GetActor())
528         Вызывает ExposedActors.Emplace(*RCActor)
```

<a id="sym-898463"></a>

## FRCPresetModifiedEntitiesDescription::FRCPresetModifiedEntitiesDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 544 · prototype

```
FRCPresetModifiedEntitiesDescription::FRCPresetModifiedEntitiesDescription()
```

Явное объявление · строки 544–544

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898464"></a>

## FRCPresetModifiedEntitiesDescription::FRCPresetModifiedEntitiesDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 546 · function

```
FRCPresetModifiedEntitiesDescription::FRCPresetModifiedEntitiesDescription(const URemoteControlPreset * Preset,const TArray<FGuid> & EntityIds)
```

AST · строки 546–553

```
548 Вызывает checkSlow(Preset)
549 Перебор — for (const FGuid& Id : EntityIds)
551   Вызывает AddModifiedEntity(Preset, Id)
```

<a id="sym-898465"></a>

## FRCPresetModifiedEntitiesDescription::AddModifiedEntity

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 570 · function

```
void FRCPresetModifiedEntitiesDescription::AddModifiedEntity(const URemoteControlPreset * Preset,const FGuid & EntityId)
```

AST · строки 570–593

```
572 Если (TSharedPtr<const FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(EntityId).Pin())
574   Если (FProperty* Property = RCProperty->GetProperty())
576     Вызывает ModifiedRCProperties.Emplace(*RCProperty)
579 Иначе
579   Если (TSharedPtr<const FRemoteControlFunction> RCFunction = Preset->GetExposedEntity<FRemoteControlFunction>(EntityId).Pin())
581     Если (RCFunction->GetFunction())
583       Вызывает ModifiedRCFunctions.Emplace(*RCFunction)
586   Иначе
586     Если (TSharedPtr<const FRemoteControlActor> RCActor = Preset->GetExposedEntity<FRemoteControlActor>(EntityId).Pin())
588       Если (RCActor->GetActor())
590         Вызывает ModifiedRCActors.Emplace(*RCActor)
```

<a id="sym-898466"></a>

## FRCPresetDescription::FRCPresetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 601 · prototype

```
FRCPresetDescription::FRCPresetDescription()
```

Явное объявление · строки 601–601

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898467"></a>

## FRCPresetDescription::FRCPresetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 603 · function

```
FRCPresetDescription::FRCPresetDescription(const URemoteControlPreset * Preset)
```

AST с фрагментами · строки 603–613

```
605 Обновляет checkSlow(Preset) операцией Name = с Preset->GetPresetName().ToString()
608 Записывает в Path значение Preset->GetPathName()
609 Записывает в ID значение Preset->GetPresetId().ToString()
611 Вызывает Algo::Transform(Preset->Layout.GetGroups(), Groups, [Preset](const FRemoteControlPresetGroup& Group) { return FRCPresetLayoutGroupDescription{ Preset, Group }; })
612 Вызывает Algo::Transform(Preset->GetControllers(), Controllers, [Preset](const URCVirtualPropertyBase* Controller){ return FRCControllerDescription{ Controller };})
```

<a id="sym-898468"></a>

## FRCPresetDescription::FRCPresetDescription::__anon309dcc7a0502

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 611 · function

```
FRCPresetDescription::FRCPresetDescription::__anon309dcc7a0502(const FRemoteControlPresetGroup& Group)
```

Лямбда AST · строки 611–611

```
611 Захват лямбды — [Preset]
611 Возвращает FRCPresetLayoutGroupDescription{ Preset, Group }
```

<a id="sym-898469"></a>

## FRCPresetDescription::FRCPresetDescription::__anon309dcc7a0602

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 612 · function

```
FRCPresetDescription::FRCPresetDescription::__anon309dcc7a0602(const URCVirtualPropertyBase* Controller)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — [Preset]
612 Возвращает FRCControllerDescription{ Controller }
```

<a id="sym-898470"></a>

## FRCShortPresetDescription::FRCShortPresetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 651 · prototype

```
FRCShortPresetDescription::FRCShortPresetDescription()
```

Явное объявление · строки 651–651

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898471"></a>

## FRCShortPresetDescription::FRCShortPresetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 653 · function

```
FRCShortPresetDescription::FRCShortPresetDescription(const FAssetData & PresetAsset)
```

AST · строки 653–669

```
655 Записывает в Name значение PresetAsset.AssetName
656 Объявляет — FGuid PresetId = PresetAsset.GetTagValueRef<FGuid>(FName("PresetId"));
658 Если (!PresetId.IsValid())
661   Если (URemoteControlPreset* Preset = Cast<URemoteControlPreset>(PresetAsset.GetAsset()))
663     Записывает в PresetId значение Preset->GetPresetId()
667 Записывает в ID значение PresetId.ToString()
668 Записывает в Path значение *PresetAsset.GetObjectPathString()
```

<a id="sym-898472"></a>

## FRCShortPresetDescription::FRCShortPresetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 671 · function

```
FRCShortPresetDescription::FRCShortPresetDescription(const URemoteControlPreset * InPreset)
```

AST · строки 671–679

```
673 Если (InPreset)
675   Записывает в Name значение InPreset->GetPresetName()
676   Записывает в ID значение InPreset->GetPresetId().ToString()
677   Записывает в Path значение *InPreset->GetPathName()
```

<a id="sym-898473"></a>

## FRCShortPresetDescription::FRCShortPresetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 681 · function

```
FRCShortPresetDescription::FRCShortPresetDescription(const TWeakObjectPtr<URemoteControlPreset> InPreset)
```

AST · строки 681–689

```
683 Если (InPreset.IsValid())
685   Записывает в Name значение InPreset->GetPresetName()
686   Записывает в ID значение InPreset->GetPresetId().ToString()
687   Записывает в Path значение *InPreset->GetPathName()
```

<a id="sym-898474"></a>

## FRCAssetDescription::FRCAssetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 715 · prototype

```
FRCAssetDescription::FRCAssetDescription()
```

Явное объявление · строки 715–715

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898475"></a>

## FRCAssetDescription::FRCAssetDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 716 · function

```
FRCAssetDescription::FRCAssetDescription(const FAssetData & InAsset)
```

AST · строки 716–722

```
717 Инициализирует — : Name(InAsset.AssetName) , Class(*InAsset.AssetClassPath.ToString()) , Path(*InAsset.GetObjectPathString())
721 Записывает в Metadata значение RemoteControlModels::SanitizeAssetMetadata(InAsset.TagsAndValues.CopyMap())
```

<a id="sym-898476"></a>

## FRCPresetFieldRenamed::FRCPresetFieldRenamed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 742 · prototype

```
FRCPresetFieldRenamed::FRCPresetFieldRenamed()
```

Явное объявление · строки 742–742

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898477"></a>

## FRCPresetFieldRenamed::FRCPresetFieldRenamed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 744 · function

```
FRCPresetFieldRenamed::FRCPresetFieldRenamed(const TTuple<FName,FName> & RenamedField)
```

AST · строки 744–748

```
745 Инициализирует — : OldFieldLabel(RenamedField.Key) , NewFieldLabel(RenamedField.Value)
747 Пустое тело функции.
```

<a id="sym-898478"></a>

## FRCAssetFilter::FRCAssetFilter

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 762 · prototype

```
FRCAssetFilter::FRCAssetFilter()
```

Явное объявление · строки 762–762

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898479"></a>

## FRCAssetFilter::ToARFilter

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 764 · function

```
FARFilter FRCAssetFilter::ToARFilter() const
```

AST · строки 764–793

```
766 Объявляет — auto ToAssetPath = [](FName InClassName) { return FTopLevelAssetPath(InClassName.ToString()); };
768 Объявляет — FARFilter Filter;
769 Записывает в Filter.PackageNames значение PackageNames
771 Вызывает Filter.ClassPaths.Reserve(ClassNames.Num())
772 Вызывает Algo::Transform(ClassNames, Filter.ClassPaths, ToAssetPath)
774 Вызывает Algo::Transform(RecursiveClassesExclusionSet, Filter.RecursiveClassPathsExclusionSet, ToAssetPath)
775 Записывает в Filter.bRecursiveClasses значение RecursiveClasses
776 Записывает в Filter.PackagePaths значение PackagePaths
779 Если (Filter.PackageNames.Num() == 0 && Filter.ClassPaths.Num() == 0 && Filter.PackagePaths.Num() == 0)
783   Записывает в Filter.PackagePaths значение { FName("/Game") }
784   Записывает в Filter.bRecursivePaths значение true
786 Иначе
788   Записывает в Filter.PackagePaths значение PackagePaths
789   Записывает в Filter.bRecursivePaths значение RecursivePaths
792 Возвращает Filter
```

<a id="sym-898480"></a>

## FRCAssetFilter::ToARFilter::__anon309dcc7a0702

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 766 · function

```
FRCAssetFilter::ToARFilter::__anon309dcc7a0702(FName InClassName)
```

Лямбда AST · строки 766–766

```
766 Захват лямбды — []
766 Возвращает FTopLevelAssetPath(InClassName.ToString())
```

<a id="sym-898481"></a>

## FRCActorDescription::FRCActorDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 836 · prototype

```
FRCActorDescription::FRCActorDescription()
```

Явное объявление · строки 836–836

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898482"></a>

## FRCActorDescription::FRCActorDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 838 · function

```
FRCActorDescription::FRCActorDescription(const AActor * InActor)
```

AST · строки 838–842

```
839 Инициализирует — : Name(InActor->GetActorNameOrLabel()) , Path(InActor->GetPathName())
841 Пустое тело функции.
```

<a id="sym-898483"></a>

## FRCActorDescription::operator ==

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlModels.h, строка 844 · function

```
bool FRCActorDescription::operator ==(const FRCActorDescription & Other) const
```

AST · строки 844–847

```
846 Возвращает Path == Other.Path && Name == Other.Name
```

<a id="sym-898484"></a>

## UWebRCStructRegistry::GenerateStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 10 · function

```
UScriptStruct * UWebRCStructRegistry::GenerateStruct(FName StructureName,const FWebRCGenerateStructArgs & Args)
```

AST · строки 10–18

```
12 Если (UScriptStruct* CachedStruct = CachedStructs.FindRef(StructureName))
14   Возвращает CachedStruct
17 Возвращает CachedStructs.Add(StructureName, GenerateStructInternal(StructureName, Args))
```

<a id="sym-898485"></a>

## UWebRCStructRegistry::GenerateStructInternal

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 20 · function

```
UScriptStruct * UWebRCStructRegistry::GenerateStructInternal(FName StructureName,const FWebRCGenerateStructArgs & Args)
```

AST · строки 20–62

```
22 Объявляет — UScriptStruct* NewStruct = NewObject<UScriptStruct>(GetTransientPackage(), *StructureName.ToString(), RF_NoFlags);
24 Перебор — for (FName ParamName : Args.StringProperties)
26   Вызывает NewStruct->AddCppProperty(new FStrProperty(NewStruct, *ParamName.ToString()))
29 Перебор — for (const TPair<FName, UScriptStruct*>& Pair : Args.ArrayProperties)
31   Объявляет — FArrayProperty* NewArrayProperty = new FArrayProperty(NewStruct, Pair.Key);
33   Объявляет — FName InnerPathPropName(Pair.Key.ToString() + TEXT("_Inner"));
34   Объявляет — FStructProperty* NewInnerProp = new FStructProperty(NewArrayProperty, InnerPathPropName);
35   Записывает в NewInnerProp->Struct значение Pair.Value
36   Записывает в NewArrayProperty->Inner значение NewInnerProp
38   Вызывает NewStruct->AddCppProperty(NewArrayProperty)
41 Перебор — for (const TPair<FName, FProperty*>& Pair : Args.GenericProperties)
43   Вызывает check(Pair.Value)
44   Объявляет — FProperty* DuplicatedField = CastField<FProperty>(FField::Duplicate(Pair.Value, NewStruct, Pair.Key));
45   Вызывает NewStruct->AddCppProperty(DuplicatedField)
48 Перебор — for (const TPair<FName, UScriptStruct*>& Pair : Args.StructProperties)
50   Вызывает check(Pair.Value)
51   Объявляет — FStructProperty* StructProperty = new FStructProperty(NewStruct, Pair.Key);
52   Записывает в StructProperty->Struct значение Pair.Value
53   Вызывает NewStruct->AddCppProperty(StructProperty)
57 Вызывает NewStruct->Bind()
58 Вызывает NewStruct->PrepareCppStructOps()
59 Вызывает NewStruct->StaticLink(/*bRelinkExistingProperties*/true)
61 Возвращает NewStruct
```

<a id="sym-898486"></a>

## UE::WebRCReflectionUtils::GenerateStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 64 · function

```
UScriptStruct * UE::WebRCReflectionUtils::GenerateStruct(FName StructureName,const FWebRCGenerateStructArgs & Args)
```

Границы Ctags · строки 64–70

```
66 Вызывает check(IsInGameThread())
68 Объявляет — UWebRCStructRegistry* StructRegistry = GEngine->GetEngineSubsystem<UWebRCStructRegistry>();
69 Возвращает StructRegistry->GenerateStruct(StructureName, Args)
```

<a id="sym-898487"></a>

## UE::WebRCReflectionUtils::SetStringPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 72 · function

```
void UE::WebRCReflectionUtils::SetStringPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const FString & Value)
```

Границы Ctags · строки 72–77

```
74 Объявляет — FProperty* Prop = TargetStruct.GetStruct()->FindPropertyByName(PropertyName);
75 Вызывает check(Prop)
76 Записывает в *Prop->ContainerPtrToValuePtr<FString>((void*)TargetStruct.GetStructMemory()) значение Value
```

<a id="sym-898488"></a>

## UE::WebRCReflectionUtils::CopyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 79 · function

```
void UE::WebRCReflectionUtils::CopyPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const FRCObjectReference & SourceObject)
```

Границы Ctags · строки 79–117

```
81 Объявляет — FProperty* TargetValueProp = TargetStruct.GetStruct()->FindPropertyByName(PropertyName);
82 Объявляет — const FProperty* SourceValueProp = SourceObject.Property.Get();
84 Если (TargetValueProp && SourceValueProp && TargetValueProp->GetClass() == SourceValueProp->GetClass() && TargetValueProp->GetSize() == SourceValueProp->GetSize())
86   Объявляет — void* DestPtr = TargetValueProp->ContainerPtrToValuePtr<void>((void*)TargetStruct.GetStructMemory());
87   Если (!DestPtr)
89     Вызывает checkNoEntry()
90     Завершает вызов без значения
93   Если (SourceValueProp->HasGetter() && SourceObject.Object.IsValid())
95     Вызывает SourceObject.Property->PerformOperationWithGetter(SourceObject.Object.Get(), nullptr, [TargetValueProp, DestPtr](const void* InValuePtr) { if (InValuePtr) { TargetValueProp->CopyCompleteValue(DestPtr, InValuePtr); return; } checkNoEntry(); })
105     Завершает вызов без значения
108   Объявляет — const void* SrcPtr = SourceObject.Property->ContainerPtrToValuePtr<void>(SourceObject.ContainerAdress);
109   Если (SrcPtr)
111     Вызывает TargetValueProp->CopyCompleteValue(DestPtr, SrcPtr)
112     Завершает вызов без значения
116 Вызывает checkNoEntry()
```

<a id="sym-898489"></a>

## UE::WebRCReflectionUtils::CopyPropertyValue::__anonf5168ccd0102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 97 · function

```
UE::WebRCReflectionUtils::CopyPropertyValue::__anonf5168ccd0102(const void* InValuePtr)
```

Лямбда AST · строки 97–104

```
96 Захват лямбды — [TargetValueProp, DestPtr]
98 Если (InValuePtr)
100   Вызывает TargetValueProp->CopyCompleteValue(DestPtr, InValuePtr)
101   Завершает вызов без значения
103 Вызывает checkNoEntry()
```

<a id="sym-898490"></a>

## UE::WebRCReflectionUtils::SetStructArrayPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 119 · function

```
void UE::WebRCReflectionUtils::SetStructArrayPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const TArray<FStructOnScope> & ArrayElements)
```

Границы Ctags · строки 119–130

```
121 Объявляет — FArrayProperty* ArrayProp = CastFieldChecked<FArrayProperty>(TargetStruct.GetStruct()->FindPropertyByName(PropertyName));
122 Объявляет — FScriptArrayHelper_InContainer Helper{ ArrayProp, TargetStruct.GetStructMemory() };
123 Цикл — for (int32 Index = 0; Index < ArrayElements.Num(); Index++)
125   Объявляет — const FStructOnScope& ArrayElement = ArrayElements[Index];
126   Вызывает Helper.AddValue()
127   Объявляет — void* NewPosPtr = Helper.GetRawPtr(Index);
128   Вызывает ((UScriptStruct*)ArrayElement.GetStruct())->CopyScriptStruct(NewPosPtr, ArrayElement.GetStructMemory())
```

<a id="sym-898491"></a>

## UE::WebRCReflectionUtils::SetStructPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.cpp, строка 132 · function

```
void UE::WebRCReflectionUtils::SetStructPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const UScriptStruct * Struct,void * StructData)
```

Границы Ctags · строки 132–140

```
134 Объявляет — FProperty* DestProp = TargetStruct.GetStruct()->FindPropertyByName(PropertyName);
135 Вызывает check(DestProp)
136 Объявляет — void* DestPtr = DestProp->ContainerPtrToValuePtr<void>((void*)TargetStruct.GetStructMemory());
137 Вызывает check(DestPtr)
138 Вызывает check(StructData)
139 Вызывает Struct->CopyScriptStruct(DestPtr, StructData)
```

<a id="sym-898492"></a>

## UWebRCStructRegistry::GenerateStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 42 · prototype

```
UScriptStruct * UWebRCStructRegistry::GenerateStruct(FName StructureName,const FWebRCGenerateStructArgs & Args)
```

[Разбор связанной реализации](symbols-0899.md#sym-898484)

Комментарий исходника

```
Generates a struct based on provided arguments.
@param StructureName The name of the structure to generate.
@param Args the properties that should populate the structure.
@return The generated structure.
```

<a id="sym-898493"></a>

## UWebRCStructRegistry::GenerateStructInternal

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 46 · prototype

```
UScriptStruct * UWebRCStructRegistry::GenerateStructInternal(FName StructureName,const FWebRCGenerateStructArgs & Args)
```

[Разбор связанной реализации](symbols-0899.md#sym-898485)

Комментарий исходника

```
Creates a new struct based on provided arguments.
```

<a id="sym-898494"></a>

## UE::WebRCReflectionUtils::GenerateStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 64 · prototype

```
UScriptStruct * UE::WebRCReflectionUtils::GenerateStruct(FName StructureName,const FWebRCGenerateStructArgs & Args)
```

[Разбор связанной реализации](symbols-0899.md#sym-898486)

Комментарий исходника

```
Generates a struct based on provided arguments.
@param StructureName The name of the structure to generate.
@param Args the properties that should populate the structure.
@return The generated structure.
```

<a id="sym-898495"></a>

## UE::WebRCReflectionUtils::SetStringPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 72 · prototype

```
void UE::WebRCReflectionUtils::SetStringPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const FString & Value)
```

[Разбор связанной реализации](symbols-0899.md#sym-898487)

Комментарий исходника

```
Set a string property value in a provided struct on scope.
@param PropertyName the name of the property to set.
@param TargetStruct the structure that contains the property to modify.
@param Value the new property value.
```

<a id="sym-898496"></a>

## UE::WebRCReflectionUtils::CopyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 80 · prototype

```
void UE::WebRCReflectionUtils::CopyPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const FRCObjectReference & SourceObject)
```

[Разбор связанной реализации](symbols-0899.md#sym-898488)

Комментарий исходника

```
Copy a property value from an object to a struct on scope.
@param PropertyName the name of the property to copy.
@param TargetStruct the structure that contains the property to overwrite.
@param SourceObject the object to copy the property from.
```

<a id="sym-898497"></a>

## UE::WebRCReflectionUtils::SetStructArrayPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 88 · prototype

```
void UE::WebRCReflectionUtils::SetStructArrayPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const TArray<FStructOnScope> & ArrayElements)
```

[Разбор связанной реализации](symbols-0899.md#sym-898490)

Комментарий исходника

```
Sets an array of structures in a struct on scope.
@param PropertyName the name of the property to set.
@param TargetStruct the structure that contains the property to modify.
@param ArrayElements the array that should be copied into the target structure.
```

<a id="sym-898498"></a>

## UE::WebRCReflectionUtils::SetStructPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlReflectionUtils.h, строка 97 · prototype

```
void UE::WebRCReflectionUtils::SetStructPropertyValue(FName PropertyName,const FStructOnScope & TargetStruct,const UScriptStruct * Struct,void * StructData)
```

[Разбор связанной реализации](symbols-0899.md#sym-898491)

Комментарий исходника

```
Sets a struct property in the target struct.
@param PropertyName the name of the property to set.
@param TargetStruct the structure that contains the property to modify.
@param Struct the type of the structure to set.
@param StructData the data that should be copied into the target structure.
```

<a id="sym-898499"></a>

## FRCRequestWrapper::FRCRequestWrapper

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 16 · function

```
FRCRequestWrapper::FRCRequestWrapper()
```

AST · строки 16–20

```
17 Инициализирует — : RequestId(-1)
19 Вызывает AddStructParameter(BodyLabel())
```

<a id="sym-898500"></a>

## FRCRequestWrapper::BodyLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 25 · function

```
FString FRCRequestWrapper::BodyLabel()
```

Возвращает результат TEXT с аргументами "Body". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("Body")
```

<a id="sym-898501"></a>

## FRemoteControlObjectEventHookRequest::FRemoteControlObjectEventHookRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 68 · function

```
FRemoteControlObjectEventHookRequest::FRemoteControlObjectEventHookRequest()
```

AST · строки 68–70

```
69 Инициализирует — : EventType(ERemoteControlEvent::EventCount)
70 Пустое тело функции.
```

<a id="sym-898502"></a>

## FRCCallRequest::FRCCallRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 100 · function

```
FRCCallRequest::FRCCallRequest()
```

AST · строки 100–103

```
102 Вызывает AddStructParameter(ParametersLabel())
```

<a id="sym-898503"></a>

## FRCCallRequest::ParametersLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 108 · function

```
FString FRCCallRequest::ParametersLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает TEXT("Parameters")
```

<a id="sym-898504"></a>

## FRCObjectRequest::FRCObjectRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 137 · function

```
FRCObjectRequest::FRCObjectRequest()
```

AST · строки 137–140

```
139 Вызывает AddStructParameter(PropertyValueLabel())
```

<a id="sym-898505"></a>

## FRCObjectRequest::PropertyValueLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 145 · function

```
FString FRCObjectRequest::PropertyValueLabel()
```

Возвращает результат TEXT с аргументами "PropertyValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает TEXT("PropertyValue")
```

<a id="sym-898506"></a>

## FRCObjectRequest::GetAccessValue

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 150 · function

```
ERCAccess FRCObjectRequest::GetAccessValue() const
```

AST · строки 150–171

```
152 Объявляет — ERCAccess RCAccess = Access;
153 Если (RCAccess == ERCAccess::NO_ACCESS)
155   Записывает в RCAccess значение ERCAccess::READ_ACCESS
157   Если (StructParameters.FindChecked(TEXT("PropertyValue")).BlockStart > 0)
159     Если (GenerateTransaction)
161       Записывает в RCAccess значение ERCAccess::WRITE_TRANSACTION_ACCESS
163     Иначе
165       Записывает в RCAccess значение ERCAccess::WRITE_ACCESS
170 Возвращает RCAccess
```

<a id="sym-898507"></a>

## FRCPresetSetPropertyRequest::FRCPresetSetPropertyRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 220 · function

```
FRCPresetSetPropertyRequest::FRCPresetSetPropertyRequest()
```

AST · строки 220–223

```
222 Вызывает AddStructParameter(PropertyValueLabel())
```

<a id="sym-898508"></a>

## FRCPresetSetPropertyRequest::PropertyValueLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 228 · function

```
FString FRCPresetSetPropertyRequest::PropertyValueLabel()
```

Возвращает результат TEXT с аргументами "PropertyValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает TEXT("PropertyValue")
```

<a id="sym-898509"></a>

## FRCPresetCallRequest::FRCPresetCallRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 255 · function

```
FRCPresetCallRequest::FRCPresetCallRequest()
```

AST · строки 255–258

```
257 Вызывает AddStructParameter(ParametersLabel())
```

<a id="sym-898510"></a>

## FRCPresetCallRequest::ParametersLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 263 · function

```
FString FRCPresetCallRequest::ParametersLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает TEXT("Parameters")
```

<a id="sym-898511"></a>

## FDescribeObjectRequest::FDescribeObjectRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 319 · function

```
FDescribeObjectRequest::FDescribeObjectRequest()
```

AST · строки 319–321

```
320 Пустое тело функции.
```

<a id="sym-898512"></a>

## FSearchAssetRequest::FSearchAssetRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 338 · function

```
FSearchAssetRequest::FSearchAssetRequest()
```

AST · строки 338–341

```
339 Инициализирует — : Limit(100)
340 Пустое тело функции.
```

<a id="sym-898513"></a>

## FSearchActorRequest::FSearchActorRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 370 · function

```
FSearchActorRequest::FSearchActorRequest()
```

AST · строки 370–373

```
371 Инициализирует — : Limit(100)
372 Пустое тело функции.
```

<a id="sym-898514"></a>

## FSearchObjectRequest::FSearchObjectRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 402 · function

```
FSearchObjectRequest::FSearchObjectRequest()
```

AST · строки 402–405

```
403 Инициализирует — : Limit(100)
404 Пустое тело функции.
```

<a id="sym-898515"></a>

## FSetPresetMetadataRequest::FSetPresetMetadataRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 441 · prototype

```
FSetPresetMetadataRequest::FSetPresetMetadataRequest()
```

Явное объявление · строки 441–441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898516"></a>

## FSetEntityMetadataRequest::FSetEntityMetadataRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 458 · prototype

```
FSetEntityMetadataRequest::FSetEntityMetadataRequest()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898517"></a>

## FGetObjectThumbnailRequest::FGetObjectThumbnailRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 490 · prototype

```
FGetObjectThumbnailRequest::FGetObjectThumbnailRequest()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898518"></a>

## FRCWebSocketRequest::FRCWebSocketRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 507 · function

```
FRCWebSocketRequest::FRCWebSocketRequest()
```

AST · строки 507–510

```
509 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898519"></a>

## FRCWebSocketRequest::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 515 · function

```
FString FRCWebSocketRequest::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает TEXT("Parameters")
```

<a id="sym-898520"></a>

## FRCWebSocketPresetRegisterBody::FRCWebSocketPresetRegisterBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 559 · function

```
FRCWebSocketPresetRegisterBody::FRCWebSocketPresetRegisterBody()
```

AST · строки 559–562

```
561 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898521"></a>

## FRCWebSocketPresetRegisterBody::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 567 · function

```
FString FRCWebSocketPresetRegisterBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает TEXT("Parameters")
```

<a id="sym-898522"></a>

## FRCWebSocketTransientPresetAutoDestroyBody::FRCWebSocketTransientPresetAutoDestroyBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 588 · function

```
FRCWebSocketTransientPresetAutoDestroyBody::FRCWebSocketTransientPresetAutoDestroyBody()
```

AST · строки 588–591

```
590 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898523"></a>

## FRCWebSocketTransientPresetAutoDestroyBody::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 596 · function

```
FString FRCWebSocketTransientPresetAutoDestroyBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–596

```
596 Возвращает TEXT("Parameters")
```

<a id="sym-898524"></a>

## FRCWebSocketActorRegisterBody::FRCWebSocketActorRegisterBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 613 · function

```
FRCWebSocketActorRegisterBody::FRCWebSocketActorRegisterBody()
```

AST · строки 613–616

```
615 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898525"></a>

## FRCWebSocketActorRegisterBody::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 621 · function

```
FString FRCWebSocketActorRegisterBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает TEXT("Parameters")
```

<a id="sym-898526"></a>

## FRCWebSocketPresetSetPropertyBody::FRCWebSocketPresetSetPropertyBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 638 · function

```
FRCWebSocketPresetSetPropertyBody::FRCWebSocketPresetSetPropertyBody()
```

AST · строки 638–641

```
640 Вызывает AddStructParameter(PropertyValueLabel())
```

<a id="sym-898527"></a>

## FRCWebSocketPresetSetPropertyBody::PropertyValueLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 646 · function

```
FString FRCWebSocketPresetSetPropertyBody::PropertyValueLabel()
```

Возвращает результат TEXT с аргументами "PropertyValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает TEXT("PropertyValue")
```

<a id="sym-898528"></a>

## FRCWebSocketCallBody::FRCWebSocketCallBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 704 · function

```
FRCWebSocketCallBody::FRCWebSocketCallBody()
```

AST · строки 704–707

```
705 Инициализирует — : FRCCallRequest()
706 Пустое тело функции.
```

<a id="sym-898529"></a>

## FRCWebSocketTransactionStartBody::FRCWebSocketTransactionStartBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 741 · function

```
FRCWebSocketTransactionStartBody::FRCWebSocketTransactionStartBody()
```

AST · строки 741–744

```
743 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898530"></a>

## FRCWebSocketTransactionStartBody::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 749 · function

```
FString FRCWebSocketTransactionStartBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–749

```
749 Возвращает TEXT("Parameters")
```

<a id="sym-898531"></a>

## FRCWebSocketTransactionEndBody::FRCWebSocketTransactionEndBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 773 · function

```
FRCWebSocketTransactionEndBody::FRCWebSocketTransactionEndBody()
```

AST · строки 773–776

```
775 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898532"></a>

## FRCWebSocketTransactionEndBody::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 781 · function

```
FString FRCWebSocketTransactionEndBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает TEXT("Parameters")
```

<a id="sym-898533"></a>

## FRCWebSocketCompressionChangeBody::FRCWebSocketCompressionChangeBody

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 798 · function

```
FRCWebSocketCompressionChangeBody::FRCWebSocketCompressionChangeBody()
```

AST · строки 798–801

```
800 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-898534"></a>

## FRCWebSocketCompressionChangeBody::ParametersFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 806 · function

```
FString FRCWebSocketCompressionChangeBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает TEXT("Parameters")
```

<a id="sym-898535"></a>

## FRCPresetSetControllerRequest::FRCPresetSetControllerRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 823 · function

```
FRCPresetSetControllerRequest::FRCPresetSetControllerRequest()
```

AST · строки 823–826

```
825 Вызывает AddStructParameter(PropertyValueLabel())
```

<a id="sym-898536"></a>

## FRCPresetSetControllerRequest::PropertyValueLabel

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRequest.h, строка 831 · function

```
FString FRCPresetSetControllerRequest::PropertyValueLabel()
```

Возвращает результат TEXT с аргументами "PropertyValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–831

```
831 Возвращает TEXT("PropertyValue")
```

<a id="sym-898537"></a>

## FAPIInfoResponse::FAPIInfoResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 20 · prototype

```
FAPIInfoResponse::FAPIInfoResponse()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898538"></a>

## FAPIInfoResponse::FAPIInfoResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 22 · function

```
FAPIInfoResponse::FAPIInfoResponse(const TArray<FRemoteControlRoute> & InRoutes,bool bInPackaged,URemoteControlPreset * InActivePreset)
```

AST · строки 22–27

```
23 Инициализирует — : IsPackaged(bInPackaged) , ActivePreset(InActivePreset)
26 Вызывает HttpRoutes.Append(InRoutes)
```

<a id="sym-898539"></a>

## FListPresetsResponse::FListPresetsResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 50 · prototype

```
FListPresetsResponse::FListPresetsResponse()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898540"></a>

## FListPresetsResponse::FListPresetsResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 52 · function

```
FListPresetsResponse::FListPresetsResponse(const TArray<FAssetData> & InPresets,const TArray<TWeakObjectPtr<URemoteControlPreset>> InEmbeddedPresets)
```

AST · строки 52–56

```
54 Вызывает Presets.Append(InPresets)
55 Вызывает Presets.Append(InEmbeddedPresets)
```

<a id="sym-898541"></a>

## FGetPresetResponse::FGetPresetResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 70 · prototype

```
FGetPresetResponse::FGetPresetResponse()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898542"></a>

## FGetPresetResponse::FGetPresetResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 72 · function

```
FGetPresetResponse::FGetPresetResponse(const URemoteControlPreset * InPreset)
```

AST · строки 72–74

```
73 Инициализирует — : Preset(InPreset)
74 Пустое тело функции.
```

<a id="sym-898543"></a>

## FCheckPassphraseResponse::FCheckPassphraseResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 85 · prototype

```
FCheckPassphraseResponse::FCheckPassphraseResponse()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898544"></a>

## FCheckPassphraseResponse::FCheckPassphraseResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 87 · function

```
FCheckPassphraseResponse::FCheckPassphraseResponse(bool bInKeyCorrect)
```

AST · строки 87–89

```
88 Инициализирует — : keyCorrect(bInKeyCorrect)
89 Пустое тело функции.
```

<a id="sym-898545"></a>

## FDescribeObjectResponse::FDescribeObjectResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 100 · prototype

```
FDescribeObjectResponse::FDescribeObjectResponse()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898546"></a>

## FDescribeObjectResponse::FDescribeObjectResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 102 · function

```
FDescribeObjectResponse::FDescribeObjectResponse(UObject * Object)
```

AST · строки 102–121

```
103 Инициализирует — : Name(Object->GetName()) , Class(Object->GetClass())
106 Цикл — for (TFieldIterator<FProperty> It(Object->GetClass()); It; ++It)
108   Если (!It->HasAnyPropertyFlags(CPF_NativeAccessSpecifierProtected | CPF_NativeAccessSpecifierPrivate | CPF_DisableEditOnInstance))
110     Вызывает Properties.Emplace(*It)
114 Цикл — for (TFieldIterator<UFunction> It(Object->GetClass()); It; ++It)
116   Если (It->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_Public))
118     Вызывает Functions.Emplace(*It)
```

<a id="sym-898547"></a>

## FSearchAssetResponse::FSearchAssetResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 142 · prototype

```
FSearchAssetResponse::FSearchAssetResponse()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898548"></a>

## FSearchAssetResponse::FSearchAssetResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 144 · function

```
FSearchAssetResponse::FSearchAssetResponse(const TArray<FAssetData> & InAssets)
```

Передаёт управление Assets.Append с аргументами InAssets. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Assets.Append(InAssets)
```

<a id="sym-898549"></a>

## FSearchActorResponse::FSearchActorResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 159 · prototype

```
FSearchActorResponse::FSearchActorResponse()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898550"></a>

## FSearchActorResponse::FSearchActorResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 161 · function

```
FSearchActorResponse::FSearchActorResponse(const TArray<AActor * > & InActors)
```

Передаёт управление Actors.Append с аргументами InActors. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает Actors.Append(InActors)
```

<a id="sym-898551"></a>

## FGetMetadataFieldResponse::FGetMetadataFieldResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 175 · prototype

```
FGetMetadataFieldResponse::FGetMetadataFieldResponse()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898552"></a>

## FGetMetadataFieldResponse::FGetMetadataFieldResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 177 · function

```
FGetMetadataFieldResponse::FGetMetadataFieldResponse(FString InValue)
```

AST · строки 177–179

```
178 Инициализирует — : Value(MoveTemp(InValue))
179 Пустое тело функции.
```

<a id="sym-898553"></a>

## FGetMetadataResponse::FGetMetadataResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 192 · prototype

```
FGetMetadataResponse::FGetMetadataResponse()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898554"></a>

## FGetMetadataResponse::FGetMetadataResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 194 · function

```
FGetMetadataResponse::FGetMetadataResponse(TMap<FString,FString> InMetadata)
```

AST · строки 194–196

```
195 Инициализирует — : Metadata(MoveTemp(InMetadata))
196 Пустое тело функции.
```

<a id="sym-898555"></a>

## FSetEntityLabelResponse::FSetEntityLabelResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 207 · prototype

```
FSetEntityLabelResponse::FSetEntityLabelResponse()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898556"></a>

## FSetEntityLabelResponse::FSetEntityLabelResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 209 · function

```
FSetEntityLabelResponse::FSetEntityLabelResponse(FString && InString)
```

AST · строки 209–212

```
210 Инициализирует — : AssignedLabel(MoveTemp(InString))
211 Пустое тело функции.
```

<a id="sym-898557"></a>

## FRCPresetFieldsRenamedEvent::FRCPresetFieldsRenamedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 224 · prototype

```
FRCPresetFieldsRenamedEvent::FRCPresetFieldsRenamedEvent()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898558"></a>

## FRCPresetFieldsRenamedEvent::FRCPresetFieldsRenamedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 226 · function

```
FRCPresetFieldsRenamedEvent::FRCPresetFieldsRenamedEvent(FName InPresetName,FGuid InPresetId,TArray<TTuple<FName,FName>> InRenamedFields)
```

AST · строки 226–232

```
227 Инициализирует — : Type(TEXT("PresetFieldsRenamed")) , PresetName(InPresetName) , PresetId(InPresetId.ToString()) , RenamedFields(MoveTemp(InRenamedFields))
231 Пустое тело функции.
```

<a id="sym-898559"></a>

## FRCPresetMetadataModified::FRCPresetMetadataModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 252 · prototype

```
FRCPresetMetadataModified::FRCPresetMetadataModified()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898560"></a>

## FRCPresetMetadataModified::FRCPresetMetadataModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 254 · function

```
FRCPresetMetadataModified::FRCPresetMetadataModified(URemoteControlPreset * InPreset)
```

AST · строки 254–263

```
255 Инициализирует — : Type(TEXT("PresetMetadataModified"))
257 Если (InPreset)
259   Записывает в PresetName значение InPreset->GetPresetName()
260   Записывает в PresetId значение InPreset->GetPresetId().ToString()
261   Записывает в Metadata значение InPreset->Metadata
```

<a id="sym-898561"></a>

## FRCPresetLayoutModified::FRCPresetLayoutModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 284 · prototype

```
FRCPresetLayoutModified::FRCPresetLayoutModified()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898562"></a>

## FRCPresetLayoutModified::FRCPresetLayoutModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 286 · function

```
FRCPresetLayoutModified::FRCPresetLayoutModified(URemoteControlPreset * InPreset)
```

AST · строки 286–290

```
287 Инициализирует — : Type(TEXT("PresetLayoutModified")) , Preset(InPreset)
289 Пустое тело функции.
```

<a id="sym-898563"></a>

## FRCPresetFieldsRemovedEvent::FRCPresetFieldsRemovedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 304 · prototype

```
FRCPresetFieldsRemovedEvent::FRCPresetFieldsRemovedEvent()
```

Явное объявление · строки 304–304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898564"></a>

## FRCPresetFieldsRemovedEvent::FRCPresetFieldsRemovedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 306 · function

```
FRCPresetFieldsRemovedEvent::FRCPresetFieldsRemovedEvent(FName InPresetName,FGuid InPresetId,TArray<FName> InRemovedFields,const TArray<FGuid> & InRemovedFieldIDs)
```

AST · строки 306–313

```
307 Инициализирует — : Type(TEXT("PresetFieldsRemoved")) , PresetName(InPresetName) , PresetId(InPresetId.ToString()) , RemovedFields(MoveTemp(InRemovedFields))
312 Вызывает Algo::Transform(InRemovedFieldIDs, RemovedFieldIds, [](const FGuid& Id){ return Id.ToString(); })
```

<a id="sym-898565"></a>

## FRCPresetFieldsRemovedEvent::FRCPresetFieldsRemovedEvent::__anon840223250102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 312 · function

```
FRCPresetFieldsRemovedEvent::FRCPresetFieldsRemovedEvent::__anon840223250102(const FGuid& Id)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает Id.ToString()
```

<a id="sym-898566"></a>

## FRCPresetFieldsAddedEvent::FRCPresetFieldsAddedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 336 · prototype

```
FRCPresetFieldsAddedEvent::FRCPresetFieldsAddedEvent()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898567"></a>

## FRCPresetFieldsAddedEvent::FRCPresetFieldsAddedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 338 · function

```
FRCPresetFieldsAddedEvent::FRCPresetFieldsAddedEvent(FName InPresetName,FGuid InPresetId,FRCPresetDescription InPresetAddition)
```

AST · строки 338–344

```
339 Инициализирует — : Type(TEXT("PresetFieldsAdded")) , PresetName(InPresetName) , PresetId(InPresetId.ToString()) , Description(MoveTemp(InPresetAddition))
343 Пустое тело функции.
```

<a id="sym-898568"></a>

## FRCPresetEntitiesModifiedEvent::FRCPresetEntitiesModifiedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 367 · prototype

```
FRCPresetEntitiesModifiedEvent::FRCPresetEntitiesModifiedEvent()
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898569"></a>

## FRCPresetEntitiesModifiedEvent::FRCPresetEntitiesModifiedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 369 · function

```
FRCPresetEntitiesModifiedEvent::FRCPresetEntitiesModifiedEvent(URemoteControlPreset * InPreset,const TArray<FGuid> & InModifiedEntities)
```

AST · строки 369–376

```
370 Инициализирует — : Type(TEXT("PresetEntitiesModified"))
372 Вызывает checkSlow(InPreset)
373 Записывает в PresetName значение InPreset->GetPresetName()
374 Записывает в PresetId значение InPreset->GetPresetId().ToString()
375 Записывает в ModifiedEntities значение FRCPresetModifiedEntitiesDescription{InPreset, InModifiedEntities}
```

<a id="sym-898570"></a>

## FRCPresetControllersRenamedEvent::FRCPresetControllersRenamedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 408 · prototype

```
FRCPresetControllersRenamedEvent::FRCPresetControllersRenamedEvent()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898571"></a>

## FRCPresetControllersRenamedEvent::FRCPresetControllersRenamedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 410 · function

```
FRCPresetControllersRenamedEvent::FRCPresetControllersRenamedEvent(FName InPresetName,FGuid InPresetId,TArray<TTuple<FName,FName>> InRenamedControllers)
```

AST · строки 410–416

```
411 Инициализирует — : Type(TEXT("PresetControllersRenamed")) , PresetName(InPresetName) , PresetId(InPresetId.ToString()) , RenamedControllers(InRenamedControllers)
415 Пустое тело функции.
```

<a id="sym-898572"></a>

## FRCPresetControllersRemovedEvent::FRCPresetControllersRemovedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 436 · prototype

```
FRCPresetControllersRemovedEvent::FRCPresetControllersRemovedEvent()
```

Явное объявление · строки 436–436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898573"></a>

## FRCPresetControllersRemovedEvent::FRCPresetControllersRemovedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 438 · function

```
FRCPresetControllersRemovedEvent::FRCPresetControllersRemovedEvent(FName InPresetName,FGuid InPresetId,TArray<FName> InRemoveControllers,const TArray<FGuid> & InRemovedControllerIds)
```

AST · строки 438–445

```
439 Инициализирует — : Type(TEXT("PresetControllersRemoved")) , PresetName(InPresetName) , PresetId(InPresetId.ToString()) , RemovedControllers(MoveTemp(InRemoveControllers))
444 Вызывает Algo::Transform(InRemovedControllerIds, RemovedControllerIds, [](const FGuid& Id){ return Id.ToString();})
```

<a id="sym-898574"></a>

## FRCPresetControllersRemovedEvent::FRCPresetControllersRemovedEvent::__anon840223250202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 444 · function

```
FRCPresetControllersRemovedEvent::FRCPresetControllersRemovedEvent::__anon840223250202(const FGuid& Id)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — []
444 Возвращает Id.ToString()
```

<a id="sym-898575"></a>

## FRCPresetControllersAddedEvent::FRCPresetControllersAddedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 468 · prototype

```
FRCPresetControllersAddedEvent::FRCPresetControllersAddedEvent()
```

Явное объявление · строки 468–468

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898576"></a>

## FRCPresetControllersAddedEvent::FRCPresetControllersAddedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 470 · function

```
FRCPresetControllersAddedEvent::FRCPresetControllersAddedEvent(FName InPresetName,FGuid InPresetId,FRCPresetDescription InPresetDescription)
```

AST · строки 470–476

```
471 Инициализирует — : Type(TEXT("PresetControllersAdded")) , PresetName(InPresetName) , PresetId(InPresetId.ToString()) , Description(MoveTemp(InPresetDescription))
475 Пустое тело функции.
```

<a id="sym-898577"></a>

## FRCPresetControllersModifiedEvent::FRCPresetControllersModifiedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 497 · prototype

```
FRCPresetControllersModifiedEvent::FRCPresetControllersModifiedEvent()
```

Явное объявление · строки 497–497

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898578"></a>

## FRCPresetControllersModifiedEvent::FRCPresetControllersModifiedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 499 · function

```
FRCPresetControllersModifiedEvent::FRCPresetControllersModifiedEvent(const URemoteControlPreset * InPreset,const TArray<FGuid> & InModifiedControllers)
```

AST · строки 499–507

```
500 Инициализирует — : Type(TEXT("PresetControllersModified"))
502 Вызывает checkSlow(InPreset)
503 Записывает в PresetName значение InPreset->GetPresetName()
504 Записывает в PresetId значение InPreset->GetPresetId().ToString()
505 Записывает в ModifiedControllers значение FRCControllerModifiedDescription(InPreset, InModifiedControllers)
```

<a id="sym-898579"></a>

## FRCActorsChangedEvent::FRCActorsChangedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 563 · function

```
FRCActorsChangedEvent::FRCActorsChangedEvent()
```

AST · строки 563–566

```
564 Инициализирует — : Type(TEXT("ActorsChanged"))
565 Пустое тело функции.
```

<a id="sym-898580"></a>

## FRCTransactionEndedEvent::FRCTransactionEndedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 589 · function

```
FRCTransactionEndedEvent::FRCTransactionEndedEvent()
```

AST · строки 589–592

```
590 Инициализирует — : Type(TEXT("TransactionEnded"))
591 Пустое тело функции.
```

<a id="sym-898581"></a>

## FRCCompressionChangedEvent::FRCCompressionChangedEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlResponse.h, строка 622 · function

```
FRCCompressionChangedEvent::FRCCompressionChangedEvent()
```

AST · строки 622–625

```
623 Инициализирует — : Type(TEXT("CompressionChanged"))
624 Пустое тело функции.
```

<a id="sym-898582"></a>

## FRemoteControlRoute::FRemoteControlRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRoute.h, строка 15 · function

```
FRemoteControlRoute::FRemoteControlRoute(FString InRouteDescription,FHttpPath InPath,EHttpServerRequestVerbs InVerb,FHttpRequestHandler InHandler)
```

AST · строки 15–21

```
16 Инициализирует — : RouteDescription(MoveTemp(InRouteDescription)) , Path(MoveTemp(InPath)) , Verb(InVerb) , Handler(MoveTemp(InHandler))
20 Пустое тело функции.
```

<a id="sym-898583"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRoute.h, строка 31 · function

```
uint32 GetTypeHash(const FRemoteControlRoute & Route)
```

AST · строки 31–31

```
31 Возвращает HashCombine(GetTypeHash(Route.Path), GetTypeHash(Route.Verb))
```

<a id="sym-898584"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRoute.h, строка 32 · function

```
bool operator ==(const FRemoteControlRoute & LHS,const FRemoteControlRoute & RHS)
```

AST · строки 32–32

```
32 Возвращает LHS.Path == RHS.Path && LHS.Verb == RHS.Verb
```

<a id="sym-898585"></a>

## FRemoteControlRouteDescription::FRemoteControlRouteDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRoute.h, строка 55 · prototype

```
FRemoteControlRouteDescription::FRemoteControlRouteDescription()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898586"></a>

## FRemoteControlRouteDescription::FRemoteControlRouteDescription

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlRoute.h, строка 57 · function

```
FRemoteControlRouteDescription::FRemoteControlRouteDescription(const FRemoteControlRoute & Route)
```

AST · строки 57–61

```
58 Инициализирует — : Path(Route.Path.GetPath()) , Verb((ERemoteControlHttpVerbs)Route.Verb) , Description(Route.RouteDescription)
61 Пустое тело функции.
```

<a id="sym-898587"></a>

## RemoteControlWebSocketServer::ParseWebsocketMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 31 · function

```
TOptional<FRemoteControlWebSocketMessage> RemoteControlWebSocketServer::ParseWebsocketMessage(TArrayView<uint8> InPayload)
```

AST · строки 31–79

```
33 Объявляет — FRCWebSocketRequest Request;
34 Объявляет — bool bSuccess = WebRemoteControlInternalUtils::DeserializeRequestPayload(InPayload, nullptr, Request);
36 Объявляет — FString ErrorText;
37 Если (Request.MessageName.IsEmpty())
39   Записывает в ErrorText значение TEXT("Missing MessageName field.")
42 Объявляет — FBlockDelimiters PayloadDelimiters = Request.GetParameterDelimiters(FRCWebSocketRequest::ParametersFieldLabel());
43 Если (PayloadDelimiters.BlockStart == PayloadDelimiters.BlockEnd)
45   Записывает в ErrorText значение FString::Printf(TEXT("Missing %s field."), *FRCWebSocketRequest::ParametersFieldLabel())
48 Объявляет — TOptional<FRemoteControlWebSocketMessage> ParsedMessage;
49 Если (!bSuccess)
51   Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FString::Format(TEXT("Encountered error while deserializing websocket message. \r\n{0}"), { *ErrorText }))
53 Иначе
55   Объявляет — FRemoteControlWebSocketMessage Message;
56   Записывает в Message.MessageId значение Request.Id
57   Если (PayloadDelimiters.BlockStart != PayloadDelimiters.BlockEnd)
59     Записывает в Message.RequestPayload значение MakeArrayView(InPayload).Slice(PayloadDelimiters.BlockStart, PayloadDelimiters.BlockEnd - PayloadDelimiters.BlockStart)
61   Если (!Request.Passphrase.IsEmpty())
63     Записывает в Message.Header.FindOrAdd(WebRemoteControlInternalUtils::PassphraseHeader) значение { Request.Passphrase }
65   Если (!Request.ForwardedFor.IsEmpty())
67     Записывает в Message.Header.FindOrAdd(WebRemoteControlInternalUtils::ForwardedIPHeader) значение { Request.ForwardedFor }
69   Записывает в Message.MessageName значение MoveTemp(Request.MessageName)
70   Записывает в ParsedMessage значение MoveTemp(Message)
73 Если (!ErrorText.IsEmpty())
75   Вызывает IRemoteControlModule::BroadcastError(ErrorText)
78 Возвращает ParsedMessage
```

<a id="sym-898588"></a>

## FWebsocketMessageRouter::Dispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 82 · function

```
void FWebsocketMessageRouter::Dispatch(const FRemoteControlWebSocketMessage & Message)
```

AST · строки 82–88

```
84 Если (FWebSocketMessageDelegate* Callback = DispatchTable.Find(Message.MessageName))
86   Вызывает Callback->ExecuteIfBound(Message)
```

<a id="sym-898589"></a>

## FWebsocketMessageRouter::AddPreDispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 90 · function

```
void FWebsocketMessageRouter::AddPreDispatch(TFunction<bool (const FRemoteControlWebSocketMessage & Message)> WebsocketPreprocessor)
```

Передаёт управление DispatchPreProcessor.Add с аргументами WebsocketPreprocessor. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает DispatchPreProcessor.Add(WebsocketPreprocessor)
```

<a id="sym-898590"></a>

## FWebsocketMessageRouter::AttemptDispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 95 · function

```
void FWebsocketMessageRouter::AttemptDispatch(const struct FRemoteControlWebSocketMessage & Message)
```

AST · строки 95–103

```
97 Если (!PreDispatch(Message))
99   Завершает вызов без значения
102 Вызывает Dispatch(Message)
```

<a id="sym-898591"></a>

## FWebsocketMessageRouter::PreDispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 105 · function

```
bool FWebsocketMessageRouter::PreDispatch(const FRemoteControlWebSocketMessage & Message) const
```

AST · строки 105–115

```
107 Перебор — for (TFunction<bool(const FRemoteControlWebSocketMessage&)> PreprocessFunction : DispatchPreProcessor)
109   Если (!PreprocessFunction(Message))
111     Возвращает false
114 Возвращает true
```

<a id="sym-898592"></a>

## FWebsocketMessageRouter::BindRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 117 · function

```
void FWebsocketMessageRouter::BindRoute(const FString & MessageName,FWebSocketMessageDelegate OnMessageReceived)
```

AST · строки 117–120

```
119 Вызывает DispatchTable.Add(MessageName, MoveTemp(OnMessageReceived))
```

<a id="sym-898593"></a>

## FWebsocketMessageRouter::UnbindRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 122 · function

```
void FWebsocketMessageRouter::UnbindRoute(const FString & MessageName)
```

Передаёт управление DispatchTable.Remove с аргументами MessageName. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает DispatchTable.Remove(MessageName)
```

<a id="sym-898594"></a>

## FRCWebSocketServer::Start

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 127 · function

```
bool FRCWebSocketServer::Start(uint32 Port,TSharedPtr<FWebsocketMessageRouter> InRouter)
```

AST · строки 127–148

```
129 Объявляет — FWebSocketClientConnectedCallBack CallBack;
130 Вызывает CallBack.BindRaw(this, &FRCWebSocketServer::OnWebSocketClientConnected)
132 Записывает в Server значение FModuleManager::Get().LoadModuleChecked<IWebSocketNetworkingModule>(TEXT("WebSocketNetworking")).CreateServer()
134 Если (!Server || !Server->Init(Port, CallBack, GetDefault<URemoteControlSettings>()->RemoteControlWebsocketServerBindAddress))
136   Вызывает Server.Reset()
137   Возвращает false
140 Объявляет — FWebSocketFilterConnectionCallback FilterCallback;
141 Вызывает FilterCallback.BindRaw(this, &FRCWebSocketServer::FilterConnection)
142 Вызывает Server->SetFilterConnectionCallback(MoveTemp(FilterCallback))
144 Записывает в Router значение MoveTemp(InRouter)
145 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FRCWebSocketServer::Tick))
147 Возвращает true
```

<a id="sym-898595"></a>

## FRCWebSocketServer::IsPortAvailable

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 150 · function

```
bool FRCWebSocketServer::IsPortAvailable(uint32 Port) const
```

AST · строки 150–168

```
152 Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM))
154   Объявляет — TSharedRef<FInternetAddr> Addr = SocketSubsystem->CreateInternetAddr();
155   Вызывает Addr->SetAnyAddress()
156   Вызывает Addr->SetPort(Port)
158   Если (FUniqueSocket Socket = SocketSubsystem->CreateUniqueSocket(NAME_Stream, TEXT("TemporarySocket")))
160     Если (Socket->Bind(*Addr))
162       Возвращает true
167 Возвращает false
```

<a id="sym-898596"></a>

## FRCWebSocketServer::Stop

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 170 · function

```
void FRCWebSocketServer::Stop()
```

AST · строки 170–179

```
172 Если (TickerHandle.IsValid())
174   Вызывает FTSTicker::RemoveTicker(TickerHandle)
175   Вызывает TickerHandle.Reset()
177 Вызывает Router.Reset()
178 Вызывает Server.Reset()
```

<a id="sym-898597"></a>

## FRCWebSocketServer::~FRCWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 181 · function

```
FRCWebSocketServer::~FRCWebSocketServer()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает Stop()
```

<a id="sym-898598"></a>

## FRCWebSocketServer::Broadcast

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 186 · function

```
void FRCWebSocketServer::Broadcast(const TArray<uint8> & InUTF8Payload)
```

AST · строки 186–192

```
188 Перебор — for (FWebSocketConnection& Connection : Connections)
190   Вызывает SendOnConnection(Connection, InUTF8Payload)
```

<a id="sym-898599"></a>

## FRCWebSocketServer::Send

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 194 · function

```
void FRCWebSocketServer::Send(const FGuid & InTargetClientId,const TArray<uint8> & InUTF8Payload)
```

AST · строки 194–201

```
196 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCWebSocketServer::Send)
197 Если (FWebSocketConnection* Connection = GetClientById(InTargetClientId))
199   Вызывает SendOnConnection(*Connection, InUTF8Payload)
```

<a id="sym-898600"></a>

## FRCWebSocketServer::IsRunning

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 203 · function

```
bool FRCWebSocketServer::IsRunning() const
```

AST · строки 203–206

```
205 Возвращает !!Server
```

<a id="sym-898601"></a>

## FRCWebSocketServer::SetClientCompressionMode

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 208 · function

```
void FRCWebSocketServer::SetClientCompressionMode(const FGuid & ClientId,ERCWebSocketCompressionMode Mode)
```

AST · строки 208–220

```
210 Перебор — for (FWebSocketConnection& Connection : Connections)
212   Если (ClientId != Connection.Id)
214     Переходит к следующей итерации — continue;
217   Записывает в Connection.CompressionMode значение Mode
218   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-898602"></a>

## FRCWebSocketServer::Tick

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 222 · function

```
bool FRCWebSocketServer::Tick(float DeltaTime)
```

AST · строки 222–226

```
224 Вызывает Server->Tick()
225 Возвращает true
```

<a id="sym-898603"></a>

## FRCWebSocketServer::OnWebSocketClientConnected

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 228 · function

```
void FRCWebSocketServer::OnWebSocketClientConnected(INetworkingWebSocket * Socket)
```

AST · строки 228–245

```
230 Если (ensureMsgf(Socket, TEXT("Socket was null while creating a new websocket connection.")))
232   Объявляет — FWebSocketConnection Connection = FWebSocketConnection{ Socket };
234   Объявляет — FWebSocketPacketReceivedCallBack ReceiveCallBack;
235   Вызывает ReceiveCallBack.BindRaw(this, &FRCWebSocketServer::ReceivedRawPacket, Connection.Id, Connection.PeerAddress)
236   Вызывает Socket->SetReceiveCallBack(ReceiveCallBack)
238   Объявляет — FWebSocketInfoCallBack CloseCallback;
239   Вызывает CloseCallback.BindRaw(this, &FRCWebSocketServer::OnSocketClose, Socket)
240   Вызывает Socket->SetSocketClosedCallBack(CloseCallback)
242   Вызывает OnConnectionOpened().Broadcast(Connection.Id)
243   Вызывает Connections.Add(MoveTemp(Connection))
```

<a id="sym-898604"></a>

## FRCWebSocketServer::ReceivedRawPacket

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 247 · function

```
void FRCWebSocketServer::ReceivedRawPacket(void * Data,int32 Size,FGuid ClientId,TSharedPtr<FInternetAddr> PeerAddress)
```

AST · строки 247–322

```
249 Если (!Router)
251   Завершает вызов без значения
254 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRCWebSocketServer::ReceivedRawPacket)
256 Объявляет — TArray<uint8> Payload;
258 Если (FWebSocketConnection* Connection = GetClientById(ClientId))
260   Выбор ветви — switch (Connection->CompressionMode)
262     Ветка ERCWebSocketCompressionMode::ZLIB
264       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DecompressWebSocketData)
267       Объявляет — const TArrayView<uint8> CompressedData = MakeArrayView(static_cast<uint8*>(Data), Size);
268       Объявляет — FMemoryReaderView Archive(CompressedData);
270       Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
272         Вызывает Archive.SetByteSwapping(true)
275       Объявляет — int64 HeaderSize;
276       Объявляет — int32 UncompressedSize;
277       Операция — Archive << UncompressedSize
278       Записывает в HeaderSize значение Archive.Tell()
280       Если (UncompressedSize <= 0)
283         Завершает вызов без значения
286       Если (UncompressedSize > CVarWebSocketMaxUncompressedMessageSize.GetValueOnGameThread())
288         Завершает вызов без значения
291       Объявляет — TArray<uint8> UncompressedData;
292       Вызывает UncompressedData.SetNumUninitialized(UncompressedSize)
294       Объявляет — const bool bUncompressOk = FCompression::UncompressMemory( NAME_Zlib, UncompressedData.GetData(), UncompressedSize, CompressedData.GetData() + HeaderSize, CompressedData.Num() - HeaderSize );
300       Если (!bUncompressOk)
302         Завершает вызов без значения
305       Вызывает WebRemoteControlUtils::ConvertToTCHAR(UncompressedData, Payload)
307       Выходит из ближайшего цикла или switch — break;
309     Ветка default
310       Вызывает WebRemoteControlUtils::ConvertToTCHAR(MakeArrayView(static_cast<uint8*>(Data), Size), Payload)
311       Выходит из ближайшего цикла или switch — break;
315 Если (TOptional<FRemoteControlWebSocketMessage> Message = RemoteControlWebSocketServer::ParseWebsocketMessage(Payload))
317   Записывает в Message->ClientId значение ClientId
318   Записывает в Message->PeerAddress значение PeerAddress
320   Вызывает Router->AttemptDispatch(*Message)
```

<a id="sym-898605"></a>

## FRCWebSocketServer::OnSocketClose

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 324 · function

```
void FRCWebSocketServer::OnSocketClose(INetworkingWebSocket * Socket)
```

AST · строки 324–332

```
326 Объявляет — int32 Index = Connections.IndexOfByPredicate([Socket](const FWebSocketConnection& Connection) { return Connection.Socket == Socket; });
327 Если (Index != INDEX_NONE)
329   Вызывает OnConnectionClosed().Broadcast(Connections[Index].Id)
330   Вызывает Connections.RemoveAtSwap(Index)
```

<a id="sym-898606"></a>

## FRCWebSocketServer::OnSocketClose::__anon34ac528f0102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 326 · function

```
FRCWebSocketServer::OnSocketClose::__anon34ac528f0102(const FWebSocketConnection& Connection)
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [Socket]
326 Возвращает Connection.Socket == Socket
```

<a id="sym-898607"></a>

## FRCWebSocketServer::GetClientById

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 334 · function

```
FRCWebSocketServer::FWebSocketConnection * FRCWebSocketServer::GetClientById(const FGuid & Id)
```

AST · строки 334–337

```
336 Возвращает Connections.FindByPredicate([&Id](const FWebSocketConnection& InConnection) { return InConnection.Id == Id; })
```

<a id="sym-898608"></a>

## FRCWebSocketServer::GetClientById::__anon34ac528f0202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 336 · function

```
FRCWebSocketServer::GetClientById::__anon34ac528f0202(const FWebSocketConnection& InConnection)
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [&Id]
336 Возвращает InConnection.Id == Id
```

<a id="sym-898609"></a>

## FRCWebSocketServer::SendOnConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 339 · function

```
void FRCWebSocketServer::SendOnConnection(FWebSocketConnection & Connection,const TArray<uint8> & InUTF8Payload)
```

AST · строки 339–374

```
341 Если (!Connection.Socket)
343   Завершает вызов без значения
346 Выбор ветви — switch (Connection.CompressionMode)
348   Ветка ERCWebSocketCompressionMode::ZLIB
350     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompressWebSocketData)
352     Объявляет — int32 CompressedSize = InUTF8Payload.Num();
354     Объявляет — TArray<uint8> CompressedPayload;
355     Вызывает CompressedPayload.SetNumUninitialized(CompressedSize)
357     Объявляет — const bool bCompressOk = FCompression::CompressMemory( NAME_Zlib, CompressedPayload.GetData(), CompressedSize, InUTF8Payload.GetData(), InUTF8Payload.Num() );
363     Если (bCompressOk && CompressedSize < InUTF8Payload.Num())
365       Вызывает Connection.Socket->Send(CompressedPayload.GetData(), CompressedSize, /*PrependSize=*/false)
366       Завершает вызов без значения
369     Выходит из ближайшего цикла или switch — break;
373 Вызывает Connection.Socket->Send(InUTF8Payload.GetData(), InUTF8Payload.Num(), /*PrependSize=*/false)
```

<a id="sym-898610"></a>

## FRCWebSocketServer::FilterConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 376 · function

```
EWebsocketConnectionFilterResult FRCWebSocketServer::FilterConnection(FString OriginHeader,FString ClientIP) const
```

AST · строки 376–416

```
378 Объявляет — const URemoteControlSettings* Settings = GetDefault<URemoteControlSettings>();
379 Если (Settings->bRestrictServerAccess)
381   Вызывает OriginHeader.RemoveSpacesInline()
382   Вызывает OriginHeader.TrimStartAndEndInline()
384   Объявляет — auto SimplifyAddress = [](FString Address) { Address.RemoveFromStart(TEXT("https://www.")); Address.RemoveFromStart(TEXT("http://www.")); Address.RemoveFromStart(TEXT("https://")); Address.RemoveFromStart(TEXT("http://")); Address.RemoveFromEnd(TEXT("/")); return Address; };
394   Объявляет — const FString SimplifiedOrigin = SimplifyAddress(OriginHeader);
395   Объявляет — const FWildcardString SimplifiedAllowedOrigin = SimplifyAddress(GetDefault<URemoteControlSettings>()->AllowedOrigin);
397   Если (!SimplifiedOrigin.IsEmpty() && GetDefault<URemoteControlSettings>()->AllowedOrigin != TEXT("*"))
399     Если (!SimplifiedAllowedOrigin.IsMatch(SimplifiedOrigin))
401       Возвращает EWebsocketConnectionFilterResult::ConnectionRefused
405     Если (ClientIP != TEXT("localhost") && ClientIP != TEXT("127.0.0.1"))
407       Если (!Settings->IsClientAllowed(ClientIP))
409         Возвращает EWebsocketConnectionFilterResult::ConnectionRefused
415 Возвращает EWebsocketConnectionFilterResult::ConnectionAccepted
```

<a id="sym-898611"></a>

## FRCWebSocketServer::FilterConnection::__anon34ac528f0302

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.cpp, строка 385 · function

```
FRCWebSocketServer::FilterConnection::__anon34ac528f0302(FString Address)
```

Лямбда AST · строки 385–392

```
384 Захват лямбды — []
386 Вызывает Address.RemoveFromStart(TEXT("https://www."))
387 Вызывает Address.RemoveFromStart(TEXT("http://www."))
388 Вызывает Address.RemoveFromStart(TEXT("https://"))
389 Вызывает Address.RemoveFromStart(TEXT("http://"))
390 Вызывает Address.RemoveFromEnd(TEXT("/"))
391 Возвращает Address
```

<a id="sym-898612"></a>

## FWebsocketMessageRouter::BindRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 27 · prototype

```
void FWebsocketMessageRouter::BindRoute(const FString & MessageName,FWebSocketMessageDelegate OnMessageReceived)
```

[Разбор связанной реализации](symbols-0899.md#sym-898592)

Комментарий исходника

```
Add a handler to the Router's dispatch table.
@param MessageName the name of the message to handle.
@param FWebSocketMessageDelegate the handler to called upon receiving a message with the right name.
```

<a id="sym-898613"></a>

## FWebsocketMessageRouter::UnbindRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 33 · prototype

```
void FWebsocketMessageRouter::UnbindRoute(const FString & MessageName)
```

[Разбор связанной реализации](symbols-0899.md#sym-898593)

Комментарий исходника

```
Remove a route from the dispatch table.
@param MessageName the name of the message handler to remove.
```

<a id="sym-898614"></a>

## FWebsocketMessageRouter::AddPreDispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 40 · prototype

```
void FWebsocketMessageRouter::AddPreDispatch(TFunction<bool (const struct FRemoteControlWebSocketMessage & Message)> WebsocketPreprocessor)
```

[Разбор связанной реализации](symbols-0899.md#sym-898589)

Комментарий исходника

```
Adds a Preprocessor called before the Dispatch of the Route
@param WebsocketPreprocessor The Preprocessor Function to register 
@note: If the predispatch returns false, the actual request will not be executed.
```

<a id="sym-898615"></a>

## FWebsocketMessageRouter::AttemptDispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 45 · prototype

```
void FWebsocketMessageRouter::AttemptDispatch(const struct FRemoteControlWebSocketMessage & Message)
```

[Разбор связанной реализации](symbols-0899.md#sym-898590)

Комментарий исходника

```
Attempt to dispatch a WebSocket message if its PreDispatch passes.
```

<a id="sym-898616"></a>

## FWebsocketMessageRouter::PreDispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 57 · prototype

```
bool FWebsocketMessageRouter::PreDispatch(const struct FRemoteControlWebSocketMessage & Message) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898591)

Комментарий исходника

```
Check if the Message to be dispatched can be executed
@param MessageName the name of the message to dispatch, used to find its handler
@param TCHARMessage the payload to dispatch.
@return true if can be dispatched, false if not
```

<a id="sym-898617"></a>

## FWebsocketMessageRouter::Dispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 64 · prototype

```
void FWebsocketMessageRouter::Dispatch(const struct FRemoteControlWebSocketMessage & Message)
```

[Разбор связанной реализации](symbols-0899.md#sym-898588)

Комментарий исходника

```
Invoke the handler bound to a message name.
@param MessageName the name of the message to dispatch, used to find its handler.
@param TCHARMessage the payload to dispatch.
```

<a id="sym-898618"></a>

## FRCWebSocketServer::FRCWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 80 · prototype

```
FRCWebSocketServer::FRCWebSocketServer()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-898619"></a>

## FRCWebSocketServer::~FRCWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 81 · prototype

```
FRCWebSocketServer::~FRCWebSocketServer()
```

[Разбор связанной реализации](symbols-0899.md#sym-898597)

<a id="sym-898620"></a>

## FRCWebSocketServer::Start

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 89 · prototype

```
bool FRCWebSocketServer::Start(uint32 Port,TSharedPtr<FWebsocketMessageRouter> InRouter)
```

[Разбор связанной реализации](symbols-0899.md#sym-898594)

Комментарий исходника

```
Start listening for WebSocket messages.
@param Port the port to listen on.
@param InRouter the router used to dispatch received messages.
@return whether the server was successfully started.
```

<a id="sym-898621"></a>

## FRCWebSocketServer::Stop

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 94 · prototype

```
void FRCWebSocketServer::Stop()
```

[Разбор связанной реализации](symbols-0899.md#sym-898596)

Комментарий исходника

```
Stop listening for WebSocket messages.
```

<a id="sym-898622"></a>

## FRCWebSocketServer::Broadcast

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 100 · prototype

```
void FRCWebSocketServer::Broadcast(const TArray<uint8> & InUTF8Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898598)

Комментарий исходника

```
Send a message to all clients currently connected to the server.
@param InUTF8Payload the payload to broadcast to connected clients.
```

<a id="sym-898623"></a>

## FRCWebSocketServer::Send

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 107 · prototype

```
void FRCWebSocketServer::Send(const FGuid & InTargetClientId,const TArray<uint8> & InUTF8Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898599)

Комментарий исходника

```
Send a message to a client.
@param InTargetClientId the target client's id.
@param InUTF8Payload the payload to send.
```

<a id="sym-898624"></a>

## FRCWebSocketServer::IsRunning

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 110 · prototype

```
bool FRCWebSocketServer::IsRunning() const
```

[Разбор связанной реализации](symbols-0899.md#sym-898600)

Комментарий исходника

```
Returns whether the server is currently listening for messages.
```

<a id="sym-898625"></a>

## FRCWebSocketServer::OnConnectionOpened

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 113 · function

```
FOnWebSocketConnectionOpened & FRCWebSocketServer::OnConnectionOpened()
```

Границы Ctags · строки 113–113

```
113 Возвращает OnConnectionOpenedDelegate
```

<a id="sym-898626"></a>

## FRCWebSocketServer::OnConnectionClosed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 116 · function

```
FOnWebSocketConnectionClosed & FRCWebSocketServer::OnConnectionClosed()
```

Границы Ctags · строки 116–116

```
116 Возвращает OnConnectionClosedDelegate
```

<a id="sym-898627"></a>

## FRCWebSocketServer::SetClientCompressionMode

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 119 · prototype

```
void FRCWebSocketServer::SetClientCompressionMode(const FGuid & ClientId,ERCWebSocketCompressionMode Mode)
```

[Разбор связанной реализации](symbols-0899.md#sym-898601)

Комментарий исходника

```
Set the compression mode for a client by its GUID.
```

<a id="sym-898628"></a>

## FRCWebSocketServer::Tick

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 124 · prototype

```
bool FRCWebSocketServer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0899.md#sym-898602)

<a id="sym-898629"></a>

## FRCWebSocketServer::OnWebSocketClientConnected

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 127 · prototype

```
void FRCWebSocketServer::OnWebSocketClientConnected(INetworkingWebSocket * Socket)
```

[Разбор связанной реализации](symbols-0899.md#sym-898603)

Комментарий исходника

```
Handles a new client connecting.
```

<a id="sym-898630"></a>

## FRCWebSocketServer::ReceivedRawPacket

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 130 · prototype

```
void FRCWebSocketServer::ReceivedRawPacket(void * Data,int32 Size,FGuid ClientId,TSharedPtr<FInternetAddr> PeerAddress)
```

[Разбор связанной реализации](symbols-0899.md#sym-898604)

Комментарий исходника

```
Handles sending the received packet to the message router.
```

<a id="sym-898631"></a>

## FRCWebSocketServer::OnSocketClose

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 132 · prototype

```
void FRCWebSocketServer::OnSocketClose(INetworkingWebSocket * Socket)
```

[Разбор связанной реализации](symbols-0899.md#sym-898605)

<a id="sym-898632"></a>

## FRCWebSocketServer::GetClientById

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 135 · prototype

```
FWebSocketConnection * FRCWebSocketServer::GetClientById(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0899.md#sym-898607)

Комментарий исходника

```
Given a client ID, find the corresponding client, or null if it's not connected to this server.
```

<a id="sym-898633"></a>

## FRCWebSocketServer::SendOnConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 138 · prototype

```
void FRCWebSocketServer::SendOnConnection(FWebSocketConnection & Connection,const TArray<uint8> & InUTF8Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898609)

Комментарий исходника

```
Send a message on a specific connection
```

<a id="sym-898634"></a>

## FRCWebSocketServer::FilterConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 141 · prototype

```
EWebsocketConnectionFilterResult FRCWebSocketServer::FilterConnection(FString OriginHeader,FString ClientIP) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898610)

Комментарий исходника

```
Handle rejecting the websocket connection if it doesn't respect the user's CORS policy.
```

<a id="sym-898635"></a>

## FRCWebSocketServer::IsPortAvailable

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 144 · prototype

```
bool FRCWebSocketServer::IsPortAvailable(uint32 Port) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898595)

Комментарий исходника

```
Returns whether the port is available.
```

<a id="sym-898636"></a>

## FRCWebSocketServer::FWebSocketConnection::FWebSocketConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 152 · function

```
FRCWebSocketServer::FWebSocketConnection::FWebSocketConnection(INetworkingWebSocket * InSocket)
```

AST · строки 152–161

```
153 Инициализирует — : Socket(InSocket) , Id(FGuid::NewGuid())
156 Объявляет — constexpr bool bAppendPort = false;
157 Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM))
159   Записывает в PeerAddress значение SocketSubsystem->GetAddressFromString(InSocket->RemoteEndPoint(bAppendPort))
```

<a id="sym-898637"></a>

## FRCWebSocketServer::FWebSocketConnection::FWebSocketConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 163 · function

```
FRCWebSocketServer::FWebSocketConnection::FWebSocketConnection(FWebSocketConnection && WebSocketConnection)
```

AST · строки 163–169

```
164 Инициализирует — : Id(WebSocketConnection.Id)
166 Записывает в Socket значение WebSocketConnection.Socket
167 Записывает в PeerAddress значение WebSocketConnection.PeerAddress
168 Записывает в WebSocketConnection.Socket значение nullptr
```

<a id="sym-898638"></a>

## FRCWebSocketServer::FWebSocketConnection::~FWebSocketConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 171 · function

```
FRCWebSocketServer::FWebSocketConnection::~FWebSocketConnection()
```

AST · строки 171–178

```
173 Если (Socket)
175   Операция — delete Socket
176   Записывает в Socket значение nullptr
```

<a id="sym-898639"></a>

## FRCWebSocketServer::FWebSocketConnection::FWebSocketConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 180 · prototype

```
FRCWebSocketServer::FWebSocketConnection::FWebSocketConnection(const FWebSocketConnection &)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-898640"></a>

## FRCWebSocketServer::FWebSocketConnection::operator =

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 181 · prototype

```
FWebSocketConnection & FRCWebSocketServer::FWebSocketConnection::operator =(const FWebSocketConnection &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-898641"></a>

## FRCWebSocketServer::FWebSocketConnection::operator =

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/RemoteControlWebSocketServer.h, строка 182 · prototype

```
FWebSocketConnection & FRCWebSocketServer::FWebSocketConnection::operator =(FWebSocketConnection &&)
```

Явное объявление · строки 182–182

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-898642"></a>

## __anone637e8700111::GetPropertyValuePtr

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 12 · function

```
void * __anone637e8700111::GetPropertyValuePtr(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 12–43

```
14 Вызывает check(Property)
16 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer))
18   Если (ArrayProperty->Inner != Property)
20     Возвращает nullptr
23   Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, Data);
24   Объявляет — int32 Index = ArrayHelper.AddValue();
26   Возвращает ArrayHelper.GetRawPtr(Index)
28 Иначе
28   Если (Outer && (Outer->IsA<FMapProperty>() || Outer->IsA<FSetProperty>()))
30     Если (Property->IsA<FEnumProperty>())
32       Вызывает ensureAlwaysMsgf(false, TEXT("Set or Map property containing enums is not supported by Remote Control."))
33       Возвращает nullptr
37 Если (ArrayIndex >= Property->ArrayDim)
39   Возвращает nullptr
42 Возвращает Property->ContainerPtrToValuePtr<void>(Data, ArrayIndex)
```

<a id="sym-898643"></a>

## __anone637e8700111::GetEnum

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 45 · function

```
UEnum * __anone637e8700111::GetEnum(FProperty * Property)
```

AST · строки 45–59

```
47 Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
49   Возвращает ByteProperty->Enum
51 Иначе
51   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
53     Возвращает EnumProperty->GetEnum()
55   Иначе
57     Возвращает nullptr
```

<a id="sym-898644"></a>

## __anone637e8700111::GetEnumIndexByDisplayName

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 61 · function

```
int32 __anone637e8700111::GetEnumIndexByDisplayName(const FString & DisplayName,UEnum * Enum)
```

AST · строки 61–80

```
63 Объявляет — int32 EnumIndex = INDEX_NONE;
65 Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; Index++)
67   Если (DisplayName == Enum->GetDisplayNameTextByIndex(Index).ToString())
69     Записывает в EnumIndex значение Index
70     Выходит из ближайшего цикла или switch — break;
74 Если (EnumIndex == INDEX_NONE)
76   Записывает в EnumIndex значение Enum->GetIndexByNameString(DisplayName)
79 Возвращает EnumIndex
```

<a id="sym-898645"></a>

## __anone637e8700111::SetEnumValueByIndex

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 82 · function

```
bool __anone637e8700111::SetEnumValueByIndex(void * ValuePtr,FProperty * Property,UEnum * Enum,const int32 Index)
```

AST · строки 82–98

```
84 Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
86   Вызывает ByteProperty->SetPropertyValue(ValuePtr, (uint8)Enum->GetValueByIndex(Index))
88 Иначе
88   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
90     Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(ValuePtr, Enum->GetValueByIndex(Index))
92   Иначе
94     Вызывает checkNoEntry()
97 Возвращает true
```

<a id="sym-898646"></a>

## __anone637e8700111::ReadEnum

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 100 · function

```
bool __anone637e8700111::ReadEnum(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const FString & StringValue)
```

AST · строки 100–117

```
102 Объявляет — UEnum* Enum = GetEnum(Property);
104 Если (ensure(Enum))
106   Объявляет — const int32 EnumIndex = GetEnumIndexByDisplayName(StringValue, Enum);
108   Если (EnumIndex != INDEX_NONE)
110     Если (void* Ptr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex))
112       Возвращает SetEnumValueByIndex(Ptr, Property, Enum, EnumIndex)
116 Возвращает false
```

<a id="sym-898647"></a>

## __anone637e8700111::HandleObjectProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 120 · function

```
bool __anone637e8700111::HandleObjectProperty(PropertyType * ObjectProperty,FProperty * Outer,void * Data,int32 ArrayIndex,const FString & StringValue)
```

AST с фрагментами · строки 120–137

```
122 Объявляет — constexpr UObject* ObjectOuter = nullptr;
123 Объявляет — constexpr TCHAR* Filename = nullptr;
124 Объявляет — UObject* LoadedObject = StaticLoadObject(ObjectProperty->PropertyClass, ObjectOuter, *StringValue, Filename, LOAD_NoWarn);
125 Если (LoadedObject == nullptr)
127   Вызывает UE_LOGF(LogRemoteControl, Warning, "Deserialization error: Could not load object %ls for property %ls.", *StringValue, *ObjectProperty->GetName())
130 Если (void* Ptr = GetPropertyValuePtr(ObjectProperty, Outer, Data, ArrayIndex))
132   Вызывает ObjectProperty->SetPropertyValue(Ptr, typename PropertyType::TCppType(LoadedObject))
133   Возвращает true
136 Возвращает false
```

<a id="sym-898648"></a>

## FRCJsonStructDeserializerBackend::ReadProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.cpp, строка 140 · function

```
bool FRCJsonStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 140–208

```
143 Объявляет — TOptional<bool> HandledResult;
145 Если (GetLastNotation() == EJsonNotation::String)
147   Объявляет — const FString& StringValue = GetReader()->GetValueAsString();
149   Если (Property->IsA<FByteProperty>() || Property->IsA<FEnumProperty>())
151     Записывает в HandledResult значение ReadEnum(Property, Outer, Data, ArrayIndex, StringValue)
152     Если (HandledResult.GetValue() == false)
154       Вызывает UE_LOGF(LogRemoteControl, Error, "Deserialization error: %ls does not contain value %ls", *Property->GetName(), *StringValue)
157   Иначе
157     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
159       Если (IsInGameThread())
161         Записывает в HandledResult значение HandleObjectProperty(ObjectProperty, Outer, Data, ArrayIndex, StringValue)
163       Иначе
165         Вызывает UE_LOGF(LogRemoteControl, Verbose, "ObjectProperty: Deserializing RemoteControl payload from another thread. Can't preload object %ls in property %ls.", *StringValue, *Property->GetName())
168     Иначе
168       Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
170         Если (IsInGameThread())
172           Записывает в HandledResult значение HandleObjectProperty(WeakObjectProperty, Outer, Data, ArrayIndex, StringValue)
174         Иначе
176           Вызывает UE_LOGF(LogRemoteControl, Verbose, "WeakObjectProperty: Deserializing RemoteControl payload from another thread. Can't preload object %ls in property %ls.", *StringValue, *Property->GetName())
180 Иначе
180   Если (GetLastNotation() == EJsonNotation::Number)
182     Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
184       Если (void* Ptr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex))
186         Объявляет — const double& DoubleValue = GetReader()->GetValueAsNumber();
187         Если (DoubleValue > std::numeric_limits<float>::max())
189           Вызывает FloatProperty->SetPropertyValue(Ptr, std::numeric_limits<float>::max())
190           Записывает в HandledResult значение true
193       Иначе
195         Записывает в HandledResult значение false
200 Если (HandledResult.IsSet() == false)
202   Возвращает FJsonStructDeserializerBackend::ReadProperty(Property, Outer, Data, ArrayIndex)
204 Иначе
206   Возвращает HandledResult.GetValue()
```

<a id="sym-898649"></a>

## FRCJsonStructDeserializerBackend::FRCJsonStructDeserializerBackend

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.h, строка 20 · function

```
FRCJsonStructDeserializerBackend::FRCJsonStructDeserializerBackend(FArchive & InArchive)
```

AST · строки 20–22

```
21 Инициализирует — : FJsonStructDeserializerBackend(InArchive)
22 Пустое тело функции.
```

<a id="sym-898650"></a>

## FRCJsonStructDeserializerBackend::ReadProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructDeserializerBackend.h, строка 26 · prototype

```
bool FRCJsonStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0899.md#sym-898648)

Комментарий исходника

```
IStructDeserializerBackend interface
```

<a id="sym-898651"></a>

## FRCJsonStructSerializerBackend::WriteProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructSerializerBackend.cpp, строка 7 · function

```
void FRCJsonStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex)
```

AST · строки 7–46

```
9 Если (State.FieldType == FByteProperty::StaticClass())
11   Объявляет — FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(State.ValueProperty);
13   Если (ByteProperty->IsEnum())
15     Объявляет — const uint8 PropertyValue = ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
16     Объявляет — const FText DisplayName = ByteProperty->Enum->GetDisplayNameTextByValue(PropertyValue);
17     Вызывает WritePropertyValue(State, DisplayName.ToString())
18     Завершает вызов без значения
21 Иначе
21   Если (State.FieldType == FEnumProperty::StaticClass())
23     Объявляет — FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(State.ValueProperty);
24     Объявляет — const void* PropertyValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(State.ValueData, ArrayIndex);
25     Объявляет — const int64 Value = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(PropertyValuePtr);
26     Объявляет — const FText DisplayName = EnumProperty->GetEnum()->GetDisplayNameTextByValue(Value);
27     Вызывает WritePropertyValue(State, DisplayName.ToString())
28     Завершает вызов без значения
30   Иначе
30     Если (State.FieldType == FFloatProperty::StaticClass())
32       Объявляет — FFloatProperty* FloatProperty = CastFieldChecked<FFloatProperty>(State.ValueProperty);
33       Объявляет — const float Value = FloatProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
34       Если (Value >= std::numeric_limits<float>::max())
36         Вызывает WritePropertyValue(State, std::numeric_limits<float>::max())
38       Иначе
40         Вызывает WritePropertyValue(State, Value)
42       Завершает вызов без значения
45 Вызывает FJsonStructSerializerBackend::WriteProperty(State, ArrayIndex)
```

<a id="sym-898652"></a>

## FRCJsonStructSerializerBackend::FRCJsonStructSerializerBackend

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructSerializerBackend.h, строка 25 · function

```
FRCJsonStructSerializerBackend::FRCJsonStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags=DefaultSerializerFlags)
```

AST · строки 25–27

```
26 Инициализирует — : FJsonStructSerializerBackend(InArchive, InFlags)
27 Пустое тело функции.
```

<a id="sym-898653"></a>

## FRCJsonStructSerializerBackend::WriteProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/Serialization/RCJsonStructSerializerBackend.h, строка 30 · prototype

```
void FRCJsonStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

[Разбор связанной реализации](symbols-0899.md#sym-898651)

Комментарий исходника

```
IStructSerializerBackend interface
```

<a id="sym-898654"></a>

## WebRemoteControlStructUtils::CreatePropertyValueContainer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 84 · function

```
UScriptStruct * WebRemoteControlStructUtils::CreatePropertyValueContainer(FProperty * InValueSrcProperty)
```

AST · строки 84–96

```
86 Вызывает check(InValueSrcProperty)
88 Объявляет — static FGuid PropertyValueGuid = FGuid::NewGuid();
90 Объявляет — FWebRCGenerateStructArgs Args;
91 Вызывает Args.GenericProperties.Emplace(Prop_PropertyValue, InValueSrcProperty)
92 Вызывает Args.StringProperties.Add(Prop_ObjectPath)
94 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}_{2}_{3}"), { *Struct_PropertyValue.ToString(), *InValueSrcProperty->GetClass()->GetName(), *InValueSrcProperty->GetName(), PropertyValueGuid.ToString() });
95 Возвращает UE::WebRCReflectionUtils::GenerateStruct(*StructName, Args)
```

<a id="sym-898655"></a>

## WebRemoteControlStructUtils::CreateActorPropertyValueContainer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 98 · function

```
UScriptStruct * WebRemoteControlStructUtils::CreateActorPropertyValueContainer(FProperty * InValueSrcProperty)
```

AST · строки 98–109

```
100 Вызывает check(InValueSrcProperty)
102 Объявляет — static FGuid ActorPropertyValueGuid = FGuid::NewGuid();
104 Объявляет — FWebRCGenerateStructArgs Args;
105 Вызывает Args.GenericProperties.Emplace(Prop_PropertyValue, InValueSrcProperty)
107 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}_{2}_{4}"), { *Struct_PropertyValue.ToString(), *InValueSrcProperty->GetClass()->GetName(), *InValueSrcProperty->GetName(), ActorPropertyValueGuid.ToString() });
108 Возвращает UE::WebRCReflectionUtils::GenerateStruct(*StructName, Args)
```

<a id="sym-898656"></a>

## WebRemoteControlStructUtils::CreatePropertyValueOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 111 · function

```
FStructOnScope WebRemoteControlStructUtils::CreatePropertyValueOnScope(const TSharedPtr<FRemoteControlProperty> & RCProperty,const FRCObjectReference & ObjectReference)
```

AST · строки 111–122

```
113 Вызывает check(ObjectReference.IsValid())
115 Объявляет — UScriptStruct* Struct = CreatePropertyValueContainer(ObjectReference.Property.Get());
116 Объявляет — FStructOnScope StructOnScope{ Struct };
118 Вызывает UE::WebRCReflectionUtils::SetStringPropertyValue(Prop_ObjectPath, StructOnScope, ObjectReference.Object->GetPathName())
119 Вызывает UE::WebRCReflectionUtils::CopyPropertyValue(Prop_PropertyValue, StructOnScope, ObjectReference)
121 Возвращает StructOnScope
```

<a id="sym-898657"></a>

## WebRemoteControlStructUtils::CreateGetPropertyResponseStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 124 · function

```
UScriptStruct * WebRemoteControlStructUtils::CreateGetPropertyResponseStruct(UScriptStruct * CustomContainer)
```

AST · строки 124–134

```
126 Вызывает check(CustomContainer)
128 Объявляет — FWebRCGenerateStructArgs Args;
129 Вызывает Args.ArrayProperties.Emplace(Prop_PropertyValues, CustomContainer)
130 Вызывает Args.StructProperties.Emplace(Prop_ExposedPropertyDescription, FRCExposedPropertyDescription::StaticStruct())
132 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}"), { *Struct_GetPropertyResponse.ToString(), *CustomContainer->GetFName().ToString()});
133 Возвращает UE::WebRCReflectionUtils::GenerateStruct(*StructName, Args)
```

<a id="sym-898658"></a>

## WebRemoteControlStructUtils::CreateGetPropertyOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 136 · function

```
FStructOnScope WebRemoteControlStructUtils::CreateGetPropertyOnScope(const TSharedPtr<FRemoteControlProperty> & RCProperty,const FRCObjectReference & ObjectReference,FStructOnScope && PropertyValueOnScope)
```

AST · строки 136–151

```
138 Вызывает check(ObjectReference.IsValid() && RCProperty)
140 Объявляет — UScriptStruct* TopLevelStruct = CreateGetPropertyResponseStruct((UScriptStruct*)PropertyValueOnScope.GetStruct());
141 Объявляет — FStructOnScope TopLevelOnScope{ TopLevelStruct };
143 Объявляет — FRCExposedPropertyDescription PropertyDescription{ *RCProperty };
144 Вызывает UE::WebRCReflectionUtils::SetStructPropertyValue(Prop_ExposedPropertyDescription, TopLevelOnScope, FRCExposedPropertyDescription::StaticStruct(), &PropertyDescription)
146 Объявляет — TArray<FStructOnScope> PropertyValueArray {};
147 Вызывает PropertyValueArray.Add(MoveTemp(PropertyValueOnScope))
148 Вызывает UE::WebRCReflectionUtils::SetStructArrayPropertyValue(Prop_PropertyValues, TopLevelOnScope, PropertyValueArray)
150 Возвращает TopLevelOnScope
```

<a id="sym-898659"></a>

## WebRemoteControlStructUtils::CreateActorPropertyOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 153 · function

```
FStructOnScope WebRemoteControlStructUtils::CreateActorPropertyOnScope(const FRCObjectReference & ObjectReference)
```

AST · строки 153–163

```
155 Вызывает check(ObjectReference.IsValid())
157 Объявляет — UScriptStruct* Struct = CreateActorPropertyValueContainer(ObjectReference.Property.Get());
159 Объявляет — FStructOnScope StructOnScope{ Struct };
160 Вызывает UE::WebRCReflectionUtils::CopyPropertyValue(Prop_PropertyValue, StructOnScope, ObjectReference)
162 Возвращает StructOnScope
```

<a id="sym-898660"></a>

## WebRemoteControl::GetRCEntity

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 169 · function

```
TSharedPtr<EntityType> WebRemoteControl::GetRCEntity(URemoteControlPreset * Preset,FString PropertyLabelOrId)
```

AST · строки 169–186

```
171 Если (!Preset)
173   Возвращает nullptr
176 Объявляет — FGuid Id;
177 Если (FGuid::ParseExact(PropertyLabelOrId, EGuidFormats::Digits, Id))
179   Если (TSharedPtr<EntityType> Entity = Preset->GetExposedEntity<EntityType>(Id).Pin())
181     Возвращает Entity
185 Возвращает Preset->GetExposedEntity<EntityType>(Preset->GetExposedEntityId(*PropertyLabelOrId)).Pin()
```

<a id="sym-898661"></a>

## WebRemoteControl::GetController

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 188 · function

```
URCVirtualPropertyBase * WebRemoteControl::GetController(URemoteControlPreset * Preset,FString PropertyLabelOrId)
```

AST · строки 188–206

```
190 Если (!Preset)
192   Возвращает nullptr
195 Объявляет — FGuid Id;
196 Если (FGuid::ParseExact(PropertyLabelOrId, EGuidFormats::Digits, Id))
198   Если (URCVirtualPropertyBase* Controller = Preset->GetController(Id))
200     Возвращает Controller
205 Возвращает nullptr
```

<a id="sym-898662"></a>

## WebRemoteControl::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 208 · function

```
URemoteControlPreset * WebRemoteControl::GetPreset(FString PresetNameOrId)
```

AST · строки 208–220

```
210 Объявляет — FGuid Id;
211 Если (FGuid::ParseExact(PresetNameOrId, EGuidFormats::Digits, Id))
213   Если (URemoteControlPreset* ResolvedPreset = IRemoteControlModule::Get().ResolvePreset(Id))
215     Возвращает ResolvedPreset
219 Возвращает IRemoteControlModule::Get().ResolvePreset(*PresetNameOrId)
```

<a id="sym-898663"></a>

## WebRemoteControl::IsWebControlEnabledInEditor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 222 · function

```
bool WebRemoteControl::IsWebControlEnabledInEditor()
```

AST · строки 222–232

```
224 Объявляет — bool bIsEditor = false;
226 Ветка препроцессора — #if WITH_EDITOR
227   Записывает в bIsEditor значение GIsEditor
231 Возвращает bIsEditor || FParse::Param(FCommandLine::Get(), TEXT("RCWebControlEnable"))
```

<a id="sym-898664"></a>

## WebRemoteControl::DoNativeClassBlueprintFilter

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 234 · function

```
void WebRemoteControl::DoNativeClassBlueprintFilter(const FSearchAssetRequest & SearchAssetRequest,TArray<FAssetData> & OutFilteredAssets)
```

AST · строки 234–270

```
236 Если (SearchAssetRequest.Filter.EnableBlueprintNativeClassFiltering && SearchAssetRequest.Filter.NativeParentClasses.Num() > 0)
238   Объявляет — TSet<UClass*> NativeClasses;
239   Вызывает NativeClasses.Reserve(SearchAssetRequest.Filter.NativeParentClasses.Num())
240   Перебор — for (FName NativeClassName : SearchAssetRequest.Filter.NativeParentClasses)
242     Если (UClass* Class = FindObject<UClass>(FTopLevelAssetPath{ NativeClassName.ToString()}))
244       Вызывает NativeClasses.Add(Class)
248   Цикл — for (auto It = OutFilteredAssets.CreateIterator(); It; ++It)
250     Объявляет — const FAssetData& AssetData = *It;
251     Объявляет — const FString NativeParentClassPath = AssetData.GetTagValueRef<FString>(FBlueprintTags::NativeParentClassPath);
252     Объявляет — const FSoftClassPath ClassPath(NativeParentClassPath);
253     Объявляет — UClass* NativeParentClass = ClassPath.ResolveClass();
254     Если (NativeParentClass)
256       Перебор — for (UClass* ClassFilter : NativeClasses)
258         Если (!NativeParentClass->IsChildOf(ClassFilter))
260           Вызывает It.RemoveCurrent()
264     Иначе
266       Вызывает It.RemoveCurrent()
```

<a id="sym-898665"></a>

## WebRemoteControl::ResolveObjectPropertyForRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 276 · function

```
bool WebRemoteControl::ResolveObjectPropertyForRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete,TUniquePtr<FHttpServerResponse> & InResponse,FRCObjectReference & OutObjectRef,FRCObjectRequest & OutDeserializedRequest)
```

AST · строки 276–299

```
279 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
281   Возвращает false
284 Если (!RemotePayloadSerializer::DeserializeObjectRef(Request, OutObjectRef, OutDeserializedRequest, OnComplete))
286   Возвращает false
290 Если (!OutObjectRef.IsValid())
292   Записывает в InResponse->Code значение EHttpServerResponseCodes::NotFound
293   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to find the object."), InResponse->Body)
294   Вызывает OnComplete(MoveTemp(InResponse))
295   Возвращает false
298 Возвращает true
```

<a id="sym-898666"></a>

## WebRemoteControl::MakePropertyMemoryReaderForArrayAddRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 304 · function

```
FMemoryReader WebRemoteControl::MakePropertyMemoryReaderForArrayAddRequest(FRCObjectRequest & InDeserializedRequest)
```

AST · строки 304–312

```
306 Объявляет — const FBlockDelimiters& PropertyValueDelimiters = InDeserializedRequest.GetStructParameters().FindChecked(FRCObjectRequest::PropertyValueLabel());
307 Объявляет — FMemoryReader Reader(InDeserializedRequest.TCHARBody);
308 Вызывает Reader.Seek(PropertyValueDelimiters.BlockStart)
309 Вызывает Reader.SetLimitSize(PropertyValueDelimiters.BlockEnd)
311 Возвращает MoveTemp(Reader)
```

<a id="sym-898667"></a>

## WebRemoteControl::GetIndexQueryParamForRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 317 · function

```
bool WebRemoteControl::GetIndexQueryParamForRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete,TUniquePtr<FHttpServerResponse> & InResponse,int32 & OutIndex)
```

AST · строки 317–329

```
319 Объявляет — const FString* IndexParam = Request.QueryParams.Find(TEXT("index"));
320 Если (!IndexParam)
321   Записывает в InResponse->Code значение EHttpServerResponseCodes::BadRequest
322   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("No 'index' query parameter was provided."), InResponse->Body)
323   Вызывает OnComplete(MoveTemp(InResponse))
324   Возвращает false
327 Записывает в OutIndex значение FCString::Atoi(**IndexParam)
328 Возвращает true
```

<a id="sym-898668"></a>

## FWebRemoteControlModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 332 · function

```
void FWebRemoteControlModule::StartupModule()
```

AST · строки 332–373

```
334 Если (FParse::Param(FCommandLine::Get(), TEXT("RCWebControlDisable")) || !FApp::CanEverRender())
336   Завершает вызов без значения
340 Если (!WebRemoteControl::IsWebControlEnabledInEditor() || GIsBuildMachine)
342   Вызывает UE_LOGF(LogRemoteControl, Display, "Web remote control is disabled by default when running outside the editor. Use the -RCWebControlEnable flag when launching in order to use it.")
343   Завершает вызов без значения
346 Ветка препроцессора — #if WITH_EDITOR
347   Вызывает RegisterSettings()
350 Записывает в WebSocketRouter значение MakeShared<FWebsocketMessageRouter>()
352 Записывает в HttpServerPort значение GetDefault<URemoteControlSettings>()->RemoteControlHttpServerPort
353 Записывает в WebSocketServerPort значение GetDefault<URemoteControlSettings>()->RemoteControlWebSocketServerPort
354 Записывает в WebsocketServerBindAddress значение GetDefault<URemoteControlSettings>()->RemoteControlWebsocketServerBindAddress
356 Записывает в WebSocketHandler значение MakeUnique<FWebSocketMessageHandler>(&WebSocketServer, ActingClientId)
358 Вызывает RegisterConsoleCommands()
359 Вызывает RegisterRoutes()
361 Если (GetDefault<URemoteControlSettings>()->bAutoStartWebServer || CVarWebControlStartOnBoot.GetValueOnAnyThread() > 0)
363   Вызывает StartHttpServer()
366 Если (GetDefault<URemoteControlSettings>()->bAutoStartWebSocketServer || CVarWebControlStartOnBoot.GetValueOnAnyThread() > 0)
368   Вызывает StartWebSocketServer()
371 Вызывает RegisterDefaultPreprocessors()
372 Вызывает RegisterExternalPreprocesors()
```

<a id="sym-898669"></a>

## FWebRemoteControlModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 375 · function

```
void FWebRemoteControlModule::ShutdownModule()
```

AST · строки 375–400

```
377 Если (FParse::Param(FCommandLine::Get(), TEXT("RCWebControlDisable")) || !FApp::CanEverRender())
379   Завершает вызов без значения
383 Если (!WebRemoteControl::IsWebControlEnabledInEditor())
385   Завершает вызов без значения
388 Вызывает EditorRoutes.UnregisterRoutes(this)
389 Если (WebSocketHandler)
391   Вызывает WebSocketHandler->UnregisterRoutes(this)
393 Вызывает StopHttpServer()
394 Вызывает StopWebSocketServer()
395 Вызывает UnregisterConsoleCommands()
397 Ветка препроцессора — #if WITH_EDITOR
398   Вызывает UnregisterSettings()
```

<a id="sym-898670"></a>

## FWebRemoteControlModule::RegisterRequestPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 402 · function

```
FDelegateHandle FWebRemoteControlModule::RegisterRequestPreprocessor(FHttpRequestHandler RequestPreprocessor)
```

AST · строки 402–417

```
404 Объявляет — FDelegateHandle WebRCHandle{FDelegateHandle::GenerateNewHandle};
406 Вызывает PreprocessorsToRegister.Add(WebRCHandle, RequestPreprocessor)
408 Объявляет — FDelegateHandle HttpRouterHandle;
409 Если (HttpRouter)
411   Записывает в HttpRouterHandle значение HttpRouter->RegisterRequestPreprocessor(MoveTemp(RequestPreprocessor))
414 Вызывает PreprocessorsHandleMappings.Add(WebRCHandle, HttpRouterHandle)
416 Возвращает WebRCHandle
```

<a id="sym-898671"></a>

## FWebRemoteControlModule::UnregisterRequestPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 419 · function

```
void FWebRemoteControlModule::UnregisterRequestPreprocessor(const FDelegateHandle & RequestPreprocessorHandle)
```

AST · строки 419–431

```
421 Вызывает PreprocessorsToRegister.Remove(RequestPreprocessorHandle)
422 Если (FDelegateHandle* HttpRouterHandle = PreprocessorsHandleMappings.Find(RequestPreprocessorHandle))
424   Если (HttpRouterHandle->IsValid())
426     Вызывает HttpRouter->UnregisterRequestPreprocessor(*HttpRouterHandle)
429   Вызывает PreprocessorsHandleMappings.Remove(RequestPreprocessorHandle)
```

<a id="sym-898672"></a>

## FWebRemoteControlModule::RegisterRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 433 · function

```
void FWebRemoteControlModule::RegisterRoute(const FRemoteControlRoute & Route)
```

AST · строки 433–442

```
435 Вызывает RegisteredHttpRoutes.Add(Route)
438 Если (HttpRouter)
440   Вызывает StartRoute(Route)
```

<a id="sym-898673"></a>

## FWebRemoteControlModule::UnregisterRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 444 · function

```
void FWebRemoteControlModule::UnregisterRoute(const FRemoteControlRoute & Route)
```

AST · строки 444–456

```
446 Вызывает RegisteredHttpRoutes.Remove(Route)
447 Объявляет — const uint32 RouteHash = GetTypeHash(Route);
448 Если (FHttpRouteHandle* Handle = ActiveRouteHandles.Find(RouteHash))
450   Если (HttpRouter)
452     Вызывает HttpRouter->UnbindRoute(*Handle)
454   Вызывает ActiveRouteHandles.Remove(RouteHash)
```

<a id="sym-898674"></a>

## FWebRemoteControlModule::RegisterWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 458 · function

```
void FWebRemoteControlModule::RegisterWebsocketRoute(const FRemoteControlWebsocketRoute & Route)
```

AST · строки 458–466

```
460 Вызывает RegisteredWebSocketRoutes.Add(Route)
462 Если (WebSocketRouter)
464   Вызывает WebSocketRouter->BindRoute(Route.MessageName, Route.Delegate)
```

<a id="sym-898675"></a>

## FWebRemoteControlModule::UnregisterWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 468 · function

```
void FWebRemoteControlModule::UnregisterWebsocketRoute(const FRemoteControlWebsocketRoute & Route)
```

AST · строки 468–476

```
470 Вызывает RegisteredWebSocketRoutes.Remove(Route)
472 Если (WebSocketRouter)
474   Вызывает WebSocketRouter->UnbindRoute(Route.MessageName)
```

<a id="sym-898676"></a>

## FWebRemoteControlModule::SendWebsocketMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 478 · function

```
void FWebRemoteControlModule::SendWebsocketMessage(const FGuid & InTargetClientId,const TArray<uint8> & InUTF8Payload)
```

Передаёт управление WebSocketServer.Send с аргументами InTargetClientId, InUTF8Payload. Сам вызов записан как отдельная инструкция.

AST · строки 478–481

```
480 Вызывает WebSocketServer.Send(InTargetClientId, InUTF8Payload)
```

<a id="sym-898677"></a>

## FWebRemoteControlModule::StartHttpServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 483 · function

```
void FWebRemoteControlModule::StartHttpServer()
```

AST · строки 483–504

```
485 Если (!HttpRouter)
487   Записывает в HttpRouter значение FHttpServerModule::Get().GetHttpRouter(HttpServerPort, /* bFailOnBindFailure = */ true)
488   Если (!HttpRouter)
490     Вызывает UE_LOGF(LogRemoteControl, Error, "Web Remote Call server couldn't be started on port %d", HttpServerPort)
491     Завершает вызов без значения
494   Перебор — for (FRemoteControlRoute& Route : RegisteredHttpRoutes)
496     Вызывает StartRoute(Route)
499   Вызывает FHttpServerModule::Get().StartAllListeners()
501   Записывает в bIsHttpServerRunning значение true
502   Вызывает OnHttpServerStartedDelegate.Broadcast(HttpServerPort)
```

<a id="sym-898678"></a>

## FWebRemoteControlModule::StopHttpServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 506 · function

```
void FWebRemoteControlModule::StopHttpServer()
```

AST · строки 506–532

```
508 Если (FHttpServerModule::IsAvailable())
510   Вызывает FHttpServerModule::Get().StopAllListeners()
513 Если (HttpRouter)
515   Перебор — for (const TPair<uint32, FHttpRouteHandle>& Tuple : ActiveRouteHandles)
517     Если (Tuple.Key)
519       Вызывает HttpRouter->UnbindRoute(Tuple.Value)
523   Вызывает ActiveRouteHandles.Reset()
526 Вызывает UnregisterAllPreprocessors()
528 Вызывает HttpRouter.Reset()
529 Записывает в bIsHttpServerRunning значение false
531 Вызывает OnHttpServerStoppedDelegate.Broadcast()
```

<a id="sym-898679"></a>

## FWebRemoteControlModule::StartWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 534 · function

```
void FWebRemoteControlModule::StartWebSocketServer()
```

AST · строки 534–559

```
536 Если (!WebSocketServer.IsRunning())
538   Если (!WebSocketServer.Start(WebSocketServerPort, WebSocketRouter))
540     Вызывает UE_LOGF(LogRemoteControl, Error, "Web Remote Call WebSocket server couldn't be started on port %d", WebSocketServerPort)
541     Ветка препроцессора — #if WITH_EDITOR
542       Объявляет — FNotificationInfo Info{FText::Format(LOCTEXT("FailedStartRemoteControlServer", "Web Remote Call WebSocket server couldn't be started on port {0}"), WebSocketServerPort)};
543       Записывает в Info.bFireAndForget значение true
544       Записывает в Info.ExpireDuration значение 3.0f
545       Вызывает FSlateNotificationManager::Get().AddNotification(MoveTemp(Info))
548     Завершает вызов без значения
551   Вызывает UE_LOGF(LogRemoteControl, Log, "Web Remote Control WebSocket server started on port %d", WebSocketServerPort)
552   Вызывает OnWebSocketServerStartedDelegate.Broadcast(WebSocketServerPort)
554   Перебор — for (FRemoteControlWebsocketRoute& Route : RegisteredWebSocketRoutes)
556     Вызывает WebSocketRouter->BindRoute(Route.MessageName, Route.Delegate)
```

<a id="sym-898680"></a>

## FWebRemoteControlModule::StopWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 561 · function

```
void FWebRemoteControlModule::StopWebSocketServer()
```

AST · строки 561–565

```
563 Вызывает WebSocketServer.Stop()
564 Вызывает OnWebSocketServerStoppedDelegate.Broadcast()
```

<a id="sym-898681"></a>

## FWebRemoteControlModule::SetExternalRemoteWebSocketLoggerConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 567 · function

```
void FWebRemoteControlModule::SetExternalRemoteWebSocketLoggerConnection(TSharedPtr<INetworkingWebSocket> WebSocketLoggerConnection)
```

AST · строки 567–575

```
569 Вызывает ExternalLogger.Reset()
571 Если (WebSocketLoggerConnection.IsValid())
573   Записывает в ExternalLogger значение MakeUnique<FWebRemoteControlExternalLogger>(WebSocketLoggerConnection)
```

<a id="sym-898682"></a>

## FWebRemoteControlModule::StartRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 577 · function

```
void FWebRemoteControlModule::StartRoute(const FRemoteControlRoute & Route)
```

AST · строки 577–581

```
580 Вызывает ActiveRouteHandles.Add(GetTypeHash(Route), HttpRouter->BindRoute(Route.Path, Route.Verb, Route.Handler))
```

<a id="sym-898683"></a>

## FWebRemoteControlModule::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 583 · function

```
void FWebRemoteControlModule::RegisterRoutes()
```

AST · строки 583–847

```
586 Вызывает RegisterRoute({ TEXT("Get information about different routes available on this API."), FHttpPath(TEXT("/remote/info")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleInfoRoute) })
593 Вызывает RegisterRoute({ TEXT("Allows cross-origin http requests to the API."), FHttpPath(TEXT("/remote")), EHttpServerRequestVerbs::VERB_OPTIONS, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleOptionsRoute) })
601 Вызывает RegisterRoute({ TEXT("Allows batching multiple calls into one request."), FHttpPath(TEXT("/remote/batch")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleBatchRequest) })
608 Вызывает RegisterRoute({ TEXT("Call a function on a remote object."), FHttpPath(TEXT("/remote/object/call")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleObjectCallRoute) })
615 Вызывает RegisterRoute({ TEXT("Read or write a property on a remote object."), FHttpPath(TEXT("/remote/object/property")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleObjectPropertyRoute) })
622 Вызывает RegisterRoute({ TEXT("Append a new item to an array property on a remote object."), FHttpPath(TEXT("/remote/object/property/append")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleObjectPropertyAppendRoute) })
629 Вызывает RegisterRoute({ TEXT("Insert a new item into an array property on a remote object."), FHttpPath(TEXT("/remote/object/property/insert")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleObjectPropertyInsertRoute) })
636 Вызывает RegisterRoute({ TEXT("Remove an item from an array property on a remote object."), FHttpPath(TEXT("/remote/object/property/remove")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleObjectPropertyRemoveRoute) })
643 Вызывает RegisterRoute({ TEXT("Describe an object."), FHttpPath(TEXT("/remote/object/describe")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleDescribeObjectRoute) })
651 Вызывает RegisterRoute({ TEXT("Check whether or no the given Passphrase is correct"), FHttpPath(TEXT("/remote/passphrase/")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePassphraseRoute) })
659 Вызывает RegisterRoute({ TEXT("Get a remote control preset's content."), FHttpPath(TEXT("/remote/preset/:preset")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleGetPresetRoute) })
666 Вызывает RegisterRoute({ TEXT("Get a list of available remote control presets."), FHttpPath(TEXT("/remote/presets")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleGetPresetsRoute) })
673 Вызывает RegisterRoute({ TEXT("Call a function on a preset."), FHttpPath(TEXT("/remote/preset/:preset/function/:functionname")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetCallFunctionRoute) })
680 Вызывает RegisterRoute({ TEXT("Set a property on a preset."), FHttpPath(TEXT("/remote/preset/:preset/property/:propertyname")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetSetPropertyRoute) })
687 Вызывает RegisterRoute({ TEXT("Get a property on a preset."), FHttpPath(TEXT("/remote/preset/:preset/property/:propertyname")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetGetPropertyRoute) })
694 Вызывает RegisterRoute({ TEXT("Expose a property on a preset."), FHttpPath(TEXT("/remote/preset/:preset/expose/property")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetExposePropertyRoute) })
701 Вызывает RegisterRoute({ TEXT("Unexpose a property on a preset."), FHttpPath(TEXT("/remote/preset/:preset/unexpose/property/:property")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetUnexposePropertyRoute) })
708 Вызывает RegisterRoute({ TEXT("Get an exposed actor's properties."), FHttpPath(TEXT("/remote/preset/:preset/actor/:actor")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetGetExposedActorPropertiesRoute) })
715 Вызывает RegisterRoute({ TEXT("Get an exposed actor's property."), FHttpPath(TEXT("/remote/preset/:preset/actor/:actor/property/:propertyname")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetGetExposedActorPropertyRoute) })
722 Вызывает RegisterRoute({ TEXT("Set an exposed actor's property."), FHttpPath(TEXT("/remote/preset/:preset/actor/:actor/property/:propertyname")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetSetExposedActorPropertyRoute) })
729 Вызывает RegisterRoute({ TEXT("Get a preset"), FHttpPath(TEXT("/remote/preset/:preset")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleGetPresetRoute) })
737 Вызывает RegisterRoute({ TEXT("Search for assets"), FHttpPath(TEXT("/remote/search/assets")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleSearchAssetRoute) })
745 Вызывает RegisterRoute({ TEXT("Get a preset's metadata"), FHttpPath(TEXT("/remote/preset/:preset/metadata")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleGetMetadataRoute) })
752 Вызывает RegisterRoute({ TEXT("Get/Set/Delete a preset metadata field"), FHttpPath(TEXT("/remote/preset/:preset/metadata/:metadatafield")), EHttpServerRequestVerbs::VERB_GET | EHttpServerRequestVerbs::VERB_PUT | EHttpServerRequestVerbs::VERB_DELETE, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleMetadataFieldOperationsRoute) })
759 Вызывает RegisterRoute({ TEXT("Get/Set/Delete an exposed property's metadata field"), FHttpPath(TEXT("/remote/preset/:preset/property/:label/metadata/:key")), EHttpServerRequestVerbs::VERB_GET | EHttpServerRequestVerbs::VERB_PUT | EHttpServerRequestVerbs::VERB_DELETE, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleEntityMetadataOperationsRoute) })
766 Вызывает RegisterRoute({ TEXT("Get/Set/Delete an exposed function's metadata field"), FHttpPath(TEXT("/remote/preset/:preset/function/:label/metadata/:key")), EHttpServerRequestVerbs::VERB_GET | EHttpServerRequestVerbs::VERB_PUT | EHttpServerRequestVerbs::VERB_DELETE, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleEntityMetadataOperationsRoute) })
773 Вызывает RegisterRoute({ TEXT("Get/Set/Delete an exposed property's metadata field"), FHttpPath(TEXT("/remote/preset/:preset/actor/:label/metadata/:key")), EHttpServerRequestVerbs::VERB_GET | EHttpServerRequestVerbs::VERB_PUT | EHttpServerRequestVerbs::VERB_DELETE, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleEntityMetadataOperationsRoute) })
780 Вызывает RegisterRoute({ TEXT("Set an exposed property's label"), FHttpPath(TEXT("/remote/preset/:preset/property/:label/label")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleEntitySetLabelRoute) })
787 Вызывает RegisterRoute({ TEXT("Set an exposed function's label"), FHttpPath(TEXT("/remote/preset/:preset/function/:label/label")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleEntitySetLabelRoute) })
794 Вызывает RegisterRoute({ TEXT("Set an exposed actor's label"), FHttpPath(TEXT("/remote/preset/:preset/actor/:label/label")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleEntitySetLabelRoute) })
801 Вызывает RegisterRoute({ TEXT("Create a temporary preset which won't be visible in the editor or saved as an asset"), FHttpPath(TEXT("/remote/preset/transient")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleCreateTransientPresetRoute) })
808 Вызывает RegisterRoute({ TEXT("Delete a transient preset"), FHttpPath(TEXT("/remote/preset/transient/:preset")), EHttpServerRequestVerbs::VERB_DELETE, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandleDeleteTransientPresetRoute) })
816 Вызывает RegisterRoute({ TEXT("Set a controller value on a preset."), FHttpPath(TEXT("/remote/preset/:preset/controller/:controller")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetSetControllerRoute) })
823 Вызывает RegisterRoute({ TEXT("Get a controller value from a preset."), FHttpPath(TEXT("/remote/preset/:preset/controller/:controller")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlModule::HandlePresetGetControllerRoute) })
832 Вызывает RegisterWebsocketRoute({ TEXT("Route a message that targets a http route."), TEXT("http"), FWebSocketMessageDelegate::CreateRaw(this, &FWebRemoteControlModule::HandleWebSocketHttpMessage) })
838 Вызывает RegisterWebsocketRoute({ TEXT("Batch multiple WebSocket messages into one request"), TEXT("batch"), FWebSocketMessageDelegate::CreateRaw(this, &FWebRemoteControlModule::HandleWebSocketBatchMessage) })
844 Вызывает WebSocketHandler->RegisterRoutes(this)
846 Вызывает EditorRoutes.RegisterRoutes(this)
```

<a id="sym-898684"></a>

## FWebRemoteControlModule::RegisterConsoleCommands

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 849 · function

```
void FWebRemoteControlModule::RegisterConsoleCommands()
```

AST · строки 849–874

```
851 Вызывает ConsoleCommands.Add(MakeUnique<FAutoConsoleCommand>( TEXT("WebControl.StartServer"), TEXT("Start the http remote control web server"), FConsoleCommandDelegate::CreateRaw(this, &FWebRemoteControlModule::StartHttpServer) ))
857 Вызывает ConsoleCommands.Add(MakeUnique<FAutoConsoleCommand>( TEXT("WebControl.StopServer"), TEXT("Stop the http remote control web server"), FConsoleCommandDelegate::CreateRaw(this, &FWebRemoteControlModule::StopHttpServer) ))
863 Вызывает ConsoleCommands.Add(MakeUnique<FAutoConsoleCommand>( TEXT("WebControl.StartWebSocketServer"), TEXT("Start the WebSocket remote control web server"), FConsoleCommandDelegate::CreateRaw(this, &FWebRemoteControlModule::StartWebSocketServer) ))
869 Вызывает ConsoleCommands.Add(MakeUnique<FAutoConsoleCommand>( TEXT("WebControl.StopWebSocketServer"), TEXT("Stop the WebSocket remote control web server"), FConsoleCommandDelegate::CreateRaw(this, &FWebRemoteControlModule::StopWebSocketServer) ))
```

<a id="sym-898685"></a>

## FWebRemoteControlModule::UnregisterConsoleCommands

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 876 · function

```
void FWebRemoteControlModule::UnregisterConsoleCommands()
```

AST · строки 876–882

```
878 Перебор — for (TUniquePtr<FAutoConsoleCommand>& Command : ConsoleCommands)
880   Вызывает Command.Reset()
```

<a id="sym-898686"></a>

## FWebRemoteControlModule::HandleInfoRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 884 · function

```
bool FWebRemoteControlModule::HandleInfoRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 884–904

```
886 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes::Ok);
889 Объявляет — bool bInPackaged = false;
890 Объявляет — URemoteControlPreset* ActivePreset = nullptr;
892 Ветка препроцессора — #if !WITH_EDITOR
893   Записывает в bInPackaged значение true
894   Ветка препроцессора — #else
896     Объявляет — IRemoteControlUIModule& RemoteControlUIModule = FModuleManager::Get().LoadModuleChecked<IRemoteControlUIModule>(TEXT("RemoteControlUI"));
897     Записывает в ActivePreset значение RemoteControlUIModule.GetActivePreset()
900 Объявляет — FAPIInfoResponse RCResponse{RegisteredHttpRoutes.Array(), bInPackaged, ActivePreset};
901 Вызывает WebRemoteControlUtils::SerializeMessage(MoveTemp(RCResponse), Response->Body)
902 Вызывает OnComplete(MoveTemp(Response))
903 Возвращает true
```

<a id="sym-898687"></a>

## FWebRemoteControlModule::HandleBatchRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 906 · function

```
bool FWebRemoteControlModule::HandleBatchRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 906–952

```
908 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
910 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
912   Возвращает true
915 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
917 Объявляет — FRCBatchRequest BatchRequest;
918 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, BatchRequest))
920   Возвращает true
923 Объявляет — FMemoryWriter Writer(Response->Body);
924 Объявляет — TSharedPtr<TJsonWriter<ANSICHAR>> JsonWriter = TJsonWriter<ANSICHAR>::Create(&Writer);
926 Вызывает JsonWriter->WriteObjectStart()
927 Вызывает JsonWriter->WriteIdentifierPrefix("Responses")
928 Вызывает JsonWriter->WriteArrayStart()
931 Объявляет — const TArray<FString>* const PassphraseHeader = Request.Headers.Find(WebRemoteControlInternalUtils::PassphraseHeader);
932 Если (PassphraseHeader && !PassphraseHeader->IsEmpty())
934   Записывает в BatchRequest.Passphrase значение PassphraseHeader->Last()
938 Перебор — for (FRCRequestWrapper& Wrapper : BatchRequest.Requests)
940   Записывает в Wrapper.Passphrase значение BatchRequest.Passphrase
942   Вызывает JsonWriter->WriteRawJSONValue(TEXT(""))
943   Вызывает InvokeWrappedRequest(Wrapper, Writer, &Request)
946 Вызывает JsonWriter->WriteArrayEnd()
947 Вызывает JsonWriter->WriteObjectEnd()
949 Вызывает OnComplete(MoveTemp(Response))
951 Возвращает true
```

<a id="sym-898688"></a>

## FWebRemoteControlModule::HandleOptionsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 954 · function

```
bool FWebRemoteControlModule::HandleOptionsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 954–958

```
956 Вызывает OnComplete(WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes::Ok))
957 Возвращает true
```

<a id="sym-898689"></a>

## FWebRemoteControlModule::HandleObjectCallRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 960 · function

```
bool FWebRemoteControlModule::HandleObjectCallRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 960–1001

```
962 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
964 Объявляет — FString ErrorText;
965 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
967   Возвращает true
970 Объявляет — FRCCall Call;
971 Если (!RemotePayloadSerializer::DeserializeCall(Request, Call, OnComplete))
973   Возвращает true
977 Если (!Call.IsValid())
979   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("The object or function was not found."), Response->Body)
980   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
981   Вызывает OnComplete(MoveTemp(Response))
982   Возвращает true
985 Вызывает IRemoteControlModule::Get().InvokeCall(Call)
987 Объявляет — TArray<uint8> WorkingBuffer;
988 Вызывает WorkingBuffer.Empty()
989 Если (!RemotePayloadSerializer::SerializeCall(Call, WorkingBuffer, true))
991   Записывает в Response->Code значение EHttpServerResponseCodes::ServerError
993 Иначе
995   Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Response->Body)
996   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
999 Вызывает OnComplete(MoveTemp(Response))
1000 Возвращает true
```

<a id="sym-898690"></a>

## FWebRemoteControlModule::HandleObjectPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1003 · function

```
bool FWebRemoteControlModule::HandleObjectPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1003–1062

```
1005 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1007 Объявляет — FRCObjectReference ObjectRef;
1008 Объявляет — FRCObjectRequest DeserializedRequest;
1009 Если (!WebRemoteControl::ResolveObjectPropertyForRequest(Request, OnComplete, Response, ObjectRef, DeserializedRequest))
1011   Возвращает true
1014 Выбор ветви — switch (ObjectRef.Access)
1016   Ветка ERCAccess::READ_ACCESS
1018     Объявляет — TArray<uint8> WorkingBuffer;
1019     Объявляет — FMemoryWriter Writer(WorkingBuffer);
1020     Объявляет — FRCJsonStructSerializerBackend SerializerBackend(Writer);
1021     Если (IRemoteControlModule::Get().GetObjectProperties(ObjectRef, SerializerBackend))
1023       Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1024       Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Response->Body)
1027     Выходит из ближайшего цикла или switch — break;
1028   Ветка ERCAccess::WRITE_ACCESS
1029   Ветка ERCAccess::WRITE_TRANSACTION_ACCESS
1030   Ветка ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
1032     Объявляет — const FBlockDelimiters& PropertyValueDelimiters = DeserializedRequest.GetStructParameters().FindChecked(FRCObjectRequest::PropertyValueLabel());
1033     Если (DeserializedRequest.ResetToDefault)
1035       Объявляет — constexpr bool bAllowIntercept = true;
1036       Если (IRemoteControlModule::Get().ResetObjectProperties(ObjectRef, bAllowIntercept))
1038         Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1041     Иначе
1041       Если (PropertyValueDelimiters.BlockStart > 0)
1043         Объявляет — FMemoryReader Reader(DeserializedRequest.TCHARBody);
1044         Вызывает Reader.Seek(PropertyValueDelimiters.BlockStart)
1045         Вызывает Reader.SetLimitSize(PropertyValueDelimiters.BlockEnd)
1046         Объявляет — FRCJsonStructDeserializerBackend DeserializerBackend(Reader);
1048         Если (IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Json, DeserializedRequest.TCHARBody, DeserializedRequest.Operation))
1050           Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1054     Выходит из ближайшего цикла или switch — break;
1055   Ветка default
1057     Выходит из ближайшего цикла или switch — break;
1060 Вызывает OnComplete(MoveTemp(Response))
1061 Возвращает true
```

<a id="sym-898691"></a>

## FWebRemoteControlModule::HandleObjectPropertyAppendRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1064 · function

```
bool FWebRemoteControlModule::HandleObjectPropertyAppendRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1064–1085

```
1066 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1068 Объявляет — FRCObjectReference ObjectRef;
1069 Объявляет — FRCObjectRequest DeserializedRequest;
1070 Если (!WebRemoteControl::ResolveObjectPropertyForRequest(Request,OnComplete, Response, ObjectRef, DeserializedRequest))
1072   Возвращает true
1075 Объявляет — FMemoryReader Reader = WebRemoteControl::MakePropertyMemoryReaderForArrayAddRequest(DeserializedRequest);
1076 Объявляет — FRCJsonStructDeserializerBackend DeserializerBackend(Reader);
1078 Если (IRemoteControlModule::Get().AppendToObjectArrayProperty(ObjectRef, DeserializerBackend, ERCPayloadType::Json, DeserializedRequest.TCHARBody))
1080   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1083 Вызывает OnComplete(MoveTemp(Response))
1084 Возвращает true
```

<a id="sym-898692"></a>

## FWebRemoteControlModule::HandleObjectPropertyInsertRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1087 · function

```
bool FWebRemoteControlModule::HandleObjectPropertyInsertRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1087–1114

```
1089 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1091 Объявляет — FRCObjectReference ObjectRef;
1092 Объявляет — FRCObjectRequest DeserializedRequest;
1093 Если (!WebRemoteControl::ResolveObjectPropertyForRequest(Request, OnComplete, Response, ObjectRef, DeserializedRequest))
1095   Возвращает true
1098 Объявляет — FMemoryReader Reader = WebRemoteControl::MakePropertyMemoryReaderForArrayAddRequest(DeserializedRequest);
1099 Объявляет — FRCJsonStructDeserializerBackend DeserializerBackend(Reader);
1101 Объявляет — int32 Index;
1102 Если (!WebRemoteControl::GetIndexQueryParamForRequest(Request, OnComplete, Response, Index))
1104   Возвращает true
1107 Если (IRemoteControlModule::Get().InsertToObjectArrayProperty(Index, ObjectRef, DeserializerBackend, ERCPayloadType::Json, DeserializedRequest.TCHARBody))
1109   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1112 Вызывает OnComplete(MoveTemp(Response))
1113 Возвращает true
```

<a id="sym-898693"></a>

## FWebRemoteControlModule::HandleObjectPropertyRemoveRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1116 · function

```
bool FWebRemoteControlModule::HandleObjectPropertyRemoveRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1116–1140

```
1118 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1120 Объявляет — FRCObjectReference ObjectRef;
1121 Объявляет — FRCObjectRequest DeserializedRequest;
1122 Если (!WebRemoteControl::ResolveObjectPropertyForRequest(Request, OnComplete, Response, ObjectRef, DeserializedRequest))
1124   Возвращает true
1127 Объявляет — int32 Index;
1128 Если (!WebRemoteControl::GetIndexQueryParamForRequest(Request, OnComplete, Response, Index))
1130   Возвращает true
1133 Если (IRemoteControlModule::Get().RemoveFromObjectArrayProperty(Index, ObjectRef))
1135   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1138 Вызывает OnComplete(MoveTemp(Response))
1139 Возвращает true
```

<a id="sym-898694"></a>

## FWebRemoteControlModule::HandlePresetCallFunctionRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1142 · function

```
bool FWebRemoteControlModule::HandlePresetCallFunctionRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1142–1289

```
1144 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1146 Объявляет — FResolvePresetFieldArgs Args;
1147 Записывает в Args.PresetName значение Request.PathParams.FindChecked(TEXT("preset"))
1148 Записывает в Args.FieldLabel значение Request.PathParams.FindChecked(TEXT("functionname"))
1150 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*Args.PresetName);
1151 Если (Preset == nullptr)
1153   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1154   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
1155   Вызывает OnComplete(MoveTemp(Response))
1156   Возвращает true
1159 Объявляет — TSharedPtr<FRemoteControlFunction> RCFunction = WebRemoteControl::GetRCEntity<FRemoteControlFunction>(Preset, *Args.FieldLabel);
1161 Если (!RCFunction || !RCFunction->GetFunction() || !RCFunction->FunctionArguments || !RCFunction->FunctionArguments->IsValid())
1163   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1164   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset field."), Response->Body)
1165   Вызывает OnComplete(MoveTemp(Response))
1166   Возвращает true
1169 Объявляет — FRCPresetCallRequest CallRequest;
1170 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, CallRequest))
1172   Возвращает true
1175 Объявляет — FBlockDelimiters Delimiters = CallRequest.GetParameterDelimiters(FRCPresetCallRequest::ParametersLabel());
1176 Объявляет — const int64 DelimitersSize = Delimiters.GetBlockSize();
1178 Объявляет — TArray<uint8> OutputBuffer;
1179 Объявляет — FMemoryWriter Writer{ OutputBuffer };
1180 Объявляет — TSharedPtr<TJsonWriter<UCS2CHAR>> JsonWriter = TJsonWriter<UCS2CHAR>::Create(&Writer);
1181 Объявляет — FRCJsonStructSerializerBackend WriterBackend{ Writer };
1183 Вызывает JsonWriter->WriteObjectStart()
1184 Вызывает JsonWriter->WriteIdentifierPrefix("ReturnedValues")
1185 Вызывает JsonWriter->WriteArrayStart()
1187 Объявляет — bool bSuccess = false;
1189 Если (Delimiters.BlockStart != Delimiters.BlockEnd && CallRequest.TCHARBody.IsValidIndex(Delimiters.BlockStart) && CallRequest.TCHARBody.IsValidIndex(DelimitersSize) )
1200   Объявляет — TArray<uint8> FunctionPayload;
1201   Вызывает FunctionPayload.SetNumUninitialized(DelimitersSize)
1202   Объявляет — const uint8* DataStart = &CallRequest.TCHARBody[Delimiters.BlockStart];
1203   Вызывает FMemory::Memcpy(FunctionPayload.GetData(), DataStart, DelimitersSize)
1205   Объявляет — FMemoryReader Reader{ FunctionPayload };
1206   Объявляет — FRCJsonStructDeserializerBackend ReaderBackend{ Reader };
1209   Объявляет — FStructOnScope FunctionArgs{ RCFunction->GetFunction() };
1210   Цикл — for (TFieldIterator<FProperty> It(RCFunction->GetFunction()); It; ++It)
1212     Если (It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm))
1214       Вызывает It->CopyCompleteValue_InContainer(FunctionArgs.GetStructMemory(), RCFunction->FunctionArguments->GetStructMemory())
1219   Если (FStructDeserializer::Deserialize((void*)FunctionArgs.GetStructMemory(), *const_cast<UStruct*>(FunctionArgs.GetStruct()), ReaderBackend, FStructDeserializerPolicies()))
1221     Записывает в bSuccess значение true
1222     Перебор — for (UObject* Object : RCFunction->GetBoundObjects())
1224       Объявляет — FRCCallReference CallRef;
1225       Записывает в CallRef.Object значение Object
1226       Записывает в CallRef.Function значение RCFunction->GetFunction()
1228       Объявляет — FRCCall Call;
1229       Записывает в Call.CallRef значение MoveTemp(CallRef)
1230       Записывает в Call.TransactionMode значение CallRequest.GenerateTransaction ? ERCTransactionMode::AUTOMATIC : ERCTransactionMode::NONE
1231       Записывает в Call.ParamStruct значение FStructOnScope(FunctionArgs.GetStruct(), FunctionArgs.GetStructMemory())
1233       Объявляет — FString ErrorText;
1234       Если (!WebRemoteControlInternalUtils::ValidateFunctionCall(Call, &ErrorText))
1236         Объявляет — const FString FormattedMsg = FString::Printf(TEXT("Web Remote Call deserialization error: %s"), *ErrorText);
1237         Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FormattedMsg)
1238         Вызывает IRemoteControlModule::BroadcastError(FormattedMsg)
1239         Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(ErrorText, Response->Body)
1240         Вызывает OnComplete(MoveTemp(Response))
1241         Возвращает true
1245       Обновляет bSuccess операцией &= с IRemoteControlModule::Get().InvokeCall(Call, ERCPayloadType::Json, FunctionPayload)
1247       Если (bSuccess)
1249         Объявляет — FStructOnScope ReturnedStruct{ FunctionArgs.GetStruct() };
1250         Объявляет — TSet<FProperty*> OutProperties;
1253         Цикл — for (TFieldIterator<FProperty> It(RCFunction->GetFunction()); It; ++It)
1255           Если (It->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm))
1257             Вызывает OutProperties.Add(*It)
1259             Вызывает It->CopyCompleteValue_InContainer(ReturnedStruct.GetStructMemory(), FunctionArgs.GetStructMemory())
1262             Вызывает It->ClearValue_InContainer(FunctionArgs.GetStructMemory())
1266         Объявляет — FStructSerializerPolicies Policies;
1267         Записывает в Policies.PropertyFilter значение [&OutProperties](const FProperty* CurrentProp, const FProperty* ParentProp) { return OutProperties.Contains(CurrentProp); }
1268         Вызывает FStructSerializer::Serialize((void*)ReturnedStruct.GetStructMemory(), *const_cast<UStruct*>(ReturnedStruct.GetStruct()), WriterBackend, Policies)
1274 Вызывает JsonWriter->WriteArrayEnd()
1275 Вызывает JsonWriter->WriteObjectEnd()
1277 Если (bSuccess)
1279   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1280   Вызывает WebRemoteControlUtils::ConvertToUTF8(OutputBuffer, Response->Body)
1282 Иначе
1284   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to call function %s."), *Args.FieldLabel), Response->Body)
1287 Вызывает OnComplete(MoveTemp(Response))
1288 Возвращает true
```

<a id="sym-898695"></a>

## FWebRemoteControlModule::HandlePresetCallFunctionRoute::__anoncc137aaf0102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1267 · function

```
FWebRemoteControlModule::HandlePresetCallFunctionRoute::__anoncc137aaf0102(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 1267–1267

```
1267 Захват лямбды — [&OutProperties]
1267 Возвращает OutProperties.Contains(CurrentProp)
```

<a id="sym-898696"></a>

## FWebRemoteControlModule::HandlePresetSetPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1291 · function

```
bool FWebRemoteControlModule::HandlePresetSetPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1291–1375

```
1293 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1295 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
1297   Возвращает true
1300 Объявляет — FRCPresetSetPropertyRequest SetPropertyRequest;
1301 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetPropertyRequest))
1303   Возвращает true
1306 Объявляет — FResolvePresetFieldArgs Args;
1307 Записывает в Args.PresetName значение Request.PathParams.FindChecked(TEXT("preset"))
1308 Записывает в Args.FieldLabel значение Request.PathParams.FindChecked(TEXT("propertyname"))
1310 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*Args.PresetName);
1311 Если (Preset == nullptr)
1313   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1314   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
1315   Вызывает OnComplete(MoveTemp(Response))
1316   Возвращает true
1319 Объявляет — const TSharedPtr<FRemoteControlProperty> RemoteControlProperty = WebRemoteControl::GetRCEntity<FRemoteControlProperty>(Preset, Args.FieldLabel);
1321 Если (!RemoteControlProperty.IsValid())
1324   Если (URCVirtualPropertyBase* Controller = WebRemoteControl::GetController(Preset, *Args.FieldLabel))
1326     Объявляет — TArray<uint8> NewPayload;
1327     Объявляет — const FName PropertyValueKey = WebRemoteControlStructUtils::Prop_PropertyValue;
1328     Объявляет — const FName PropertyNameInternal = Controller->GetPropertyName();
1331     Объявляет — FRCObjectReference ObjectRef;
1332     Записывает в ObjectRef.Property значение Controller->GetProperty()
1333     Записывает в ObjectRef.Access значение ERCAccess::WRITE_ACCESS
1335     Вызывает RemotePayloadSerializer::ReplaceFirstOccurence(SetPropertyRequest.TCHARBody, PropertyValueKey.ToString(), PropertyNameInternal.ToString(), NewPayload)
1336     Объявляет — FMemoryReader Reader(NewPayload);
1337     Объявляет — FJsonStructDeserializerBackend Backend(Reader);
1339     Если (IRemoteControlModule::Get().SetPresetController(*Args.PresetName, Controller, Backend, NewPayload, true))
1341       Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1343     Иначе
1345       Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to set controller %s."), *Args.FieldLabel), Response->Body)
1348     Вызывает OnComplete(MoveTemp(Response))
1350     Возвращает true
1353   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1354   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset field."), Response->Body)
1355   Вызывает OnComplete(MoveTemp(Response))
1356   Возвращает true
1359 Объявляет — FString Error;
1360 Объявляет — const bool bSuccess = WebRemoteControlInternalUtils::ModifyPropertyUsingPayload( *RemoteControlProperty.Get(), SetPropertyRequest, SetPropertyRequest.TCHARBody, ActingClientId, *WebSocketHandler, SetPropertyRequest.GenerateTransaction ? ERCAccess::WRITE_TRANSACTION_ACCESS : ERCAccess::WRITE_ACCESS, &Error);
1364 Если (bSuccess)
1366   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1368 Иначе
1370   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to modify property %s.\n%s"), *Args.FieldLabel, *Error), Response->Body)
1373 Вызывает OnComplete(MoveTemp(Response))
1374 Возвращает true
```

<a id="sym-898697"></a>

## FWebRemoteControlModule::HandlePresetGetPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1377 · function

```
bool FWebRemoteControlModule::HandlePresetGetPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1377–1472

```
1379 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1381 Объявляет — FResolvePresetFieldArgs Args;
1382 Записывает в Args.PresetName значение Request.PathParams.FindChecked(TEXT("preset"))
1383 Записывает в Args.FieldLabel значение Request.PathParams.FindChecked(TEXT("propertyname"))
1385 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*Args.PresetName);
1386 Если (Preset == nullptr)
1388   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1389   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
1390   Вызывает OnComplete(MoveTemp(Response))
1391   Возвращает true
1394 Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = WebRemoteControl::GetRCEntity<FRemoteControlProperty>(Preset, Args.FieldLabel);
1395 Если (!RemoteControlProperty)
1398   Если (URCVirtualPropertyBase* Controller = WebRemoteControl::GetController(Preset, *Args.FieldLabel))
1401     Объявляет — FWebRCGenerateStructArgs StructArgs;
1402     Объявляет — FName PropertyValueKey = WebRemoteControlStructUtils::Prop_PropertyValue;
1403     Вызывает StructArgs.GenericProperties.Emplace(PropertyValueKey, Controller->GetProperty())
1405     Объявляет — FString& StructName = ControllersSerializerStructNameCache.FindOrAdd(Controller->PropertyName);
1406     Если (StructName.IsEmpty())
1408       Записывает в StructName значение FString::Format(TEXT("{0}_{1}"), { *PropertyValueKey.ToString(), Controller->Id.ToString() })
1409       Вызывает ControllersSerializerStructNameCache.Add(Controller->PropertyName, StructName)
1412     Объявляет — FStructOnScope Result(UE::WebRCReflectionUtils::GenerateStruct(*StructName, StructArgs));
1415     Объявляет — const FProperty* TargetValueProp = Result.GetStruct()->FindPropertyByName(PropertyValueKey);
1416     Объявляет — uint8* DestPtr = TargetValueProp->ContainerPtrToValuePtr<uint8>((void*)Result.GetStructMemory());
1418     Вызывает Controller->CopyCompleteValue(TargetValueProp, DestPtr)
1421     Объявляет — TArray<uint8> JsonBuffer;
1422     Объявляет — FMemoryWriter Writer(JsonBuffer);
1423     Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(Result, Writer)
1426     Вызывает WebRemoteControlUtils::ConvertToUTF8(JsonBuffer, Response->Body)
1427     Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1429     Вызывает OnComplete(MoveTemp(Response))
1431     Возвращает true
1434   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1435   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the exposed entity."), Response->Body)
1436   Вызывает OnComplete(MoveTemp(Response))
1437   Возвращает true
1440 Если (!RemoteControlProperty->IsBound())
1442   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1443   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Exposed entity was found but not bound to any object."), Response->Body)
1444   Вызывает OnComplete(MoveTemp(Response))
1445   Возвращает true
1448 Объявляет — TArray<uint8> WorkingBuffer;
1449 Объявляет — FMemoryWriter Writer(WorkingBuffer);
1451 Объявляет — FRCObjectReference ObjectRef;
1452 Объявляет — FString Error;
1454 Объявляет — bool bSuccess = IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::READ_ACCESS, RemoteControlProperty->GetBoundObjects()[0], RemoteControlProperty->FieldPathInfo.ToString(), ObjectRef, &Error);
1456 Если (bSuccess)
1458   Объявляет — FStructOnScope PropertyValueOnScope = WebRemoteControlStructUtils::CreatePropertyValueOnScope(RemoteControlProperty, ObjectRef);
1459   Объявляет — FStructOnScope FinalStruct = WebRemoteControlStructUtils::CreateGetPropertyOnScope(RemoteControlProperty, ObjectRef, MoveTemp(PropertyValueOnScope));
1460   Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(FinalStruct, Writer)
1462   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1463   Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Response->Body)
1465 Иначе
1467   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to read property %s.\n%s"), *Args.FieldLabel, *Error), Response->Body)
1470 Вызывает OnComplete(MoveTemp(Response))
1471 Возвращает true
```

<a id="sym-898698"></a>

## FWebRemoteControlModule::HandlePresetExposePropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1474 · function

```
bool FWebRemoteControlModule::HandlePresetExposePropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1474–1548

```
1476 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1478 Объявляет — const FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1480 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
1481 Если (Preset == nullptr)
1483   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1484   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(*FString::Printf(TEXT("Unable to resolve the preset '%s'."), *PresetName), Response->Body)
1485   Вызывает OnComplete(MoveTemp(Response))
1486   Возвращает true
1489 Объявляет — FRCPresetExposePropertyRequest ExposePropertyRequest;
1490 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, ExposePropertyRequest))
1492   Возвращает true
1495 Объявляет — FRCObjectReference ObjectRef;
1496 Объявляет — const bool bFoundProperty = IRemoteControlModule::Get().ResolveObject(ERCAccess::WRITE_ACCESS, ExposePropertyRequest.ObjectPath, ExposePropertyRequest.PropertyName, ObjectRef);
1498 Если (!bFoundProperty)
1500   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1501   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(*FString::Printf(TEXT("Unable to resolve the property '%s' on object '%s'."), *ExposePropertyRequest.PropertyName, *ExposePropertyRequest.ObjectPath), Response->Body)
1503   Вызывает OnComplete(MoveTemp(Response))
1504   Возвращает true
1507 Объявляет — FRemoteControlPresetExposeArgs ExposeArgs;
1508 Записывает в ExposeArgs.Label значение ExposePropertyRequest.Label
1509 Записывает в ExposeArgs.bEnableEditCondition значение ExposePropertyRequest.EnableEditCondition
1511 Если (ExposePropertyRequest.GroupName.Len() > 0)
1513   Объявляет — const FRemoteControlPresetGroup* Group = Preset->Layout.GetGroupByName(FName(ExposePropertyRequest.GroupName));
1514   Если (Group == nullptr)
1516     Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1517     Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(*FString::Printf(TEXT("Unable to resolve the property group '%s' on preset '%s'."), *ExposePropertyRequest.GroupName, *PresetName), Response->Body)
1519     Вызывает OnComplete(MoveTemp(Response))
1520     Возвращает true
1523   Записывает в ExposeArgs.GroupId значение Group->Id
1526 Объявляет — TSharedPtr<FRemoteControlProperty> ExposedProperty = Preset->ExposeProperty(ObjectRef.Object.Get(), ObjectRef.PropertyPathInfo, ExposeArgs).Pin();
1528 Если (ExposedProperty.IsValid())
1530   Объявляет — TArray<uint8> WorkingBuffer;
1531   Объявляет — FMemoryWriter Writer(WorkingBuffer);
1533   Объявляет — FStructOnScope PropertyValueOnScope = WebRemoteControlStructUtils::CreatePropertyValueOnScope(ExposedProperty, ObjectRef);
1534   Объявляет — FStructOnScope FinalStruct = WebRemoteControlStructUtils::CreateGetPropertyOnScope(ExposedProperty, ObjectRef, MoveTemp(PropertyValueOnScope));
1535   Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(FinalStruct, Writer)
1537   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1538   Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Response->Body)
1540 Иначе
1542   Записывает в Response->Code значение EHttpServerResponseCodes::ServerError
1543   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Failed to expose the property."), Response->Body)
1546 Вызывает OnComplete(MoveTemp(Response))
1547 Возвращает true
```

<a id="sym-898699"></a>

## FWebRemoteControlModule::HandlePresetUnexposePropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1551 · function

```
bool FWebRemoteControlModule::HandlePresetUnexposePropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1551–1582

```
1553 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1555 Объявляет — const FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1557 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
1558 Если (Preset == nullptr)
1560   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1561   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(*FString::Printf(TEXT("Unable to resolve the preset '%s'."), *PresetName), Response->Body)
1562   Вызывает OnComplete(MoveTemp(Response))
1563   Возвращает true
1566 Объявляет — const FString PropertyLabelString = Request.PathParams.FindChecked(TEXT("property"));
1567 Объявляет — const FName PropertyLabel = FName(PropertyLabelString);
1568 Если (!Preset->GetExposedEntityId(PropertyLabel).IsValid())
1570   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1571   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(*FString::Printf(TEXT("Exposeed property '%s' not found on preset '%s'."), *PropertyLabelString, *PresetName), Response->Body)
1573   Вызывает OnComplete(MoveTemp(Response))
1574   Возвращает true
1577 Вызывает Preset->Unexpose(PropertyLabel)
1579 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1580 Вызывает OnComplete(MoveTemp(Response))
1581 Возвращает true
```

<a id="sym-898700"></a>

## FWebRemoteControlModule::HandlePresetGetExposedActorPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1584 · function

```
bool FWebRemoteControlModule::HandlePresetGetExposedActorPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1584–1631

```
1586 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1588 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1589 Объявляет — FString ActorRCLabel = Request.PathParams.FindChecked(TEXT("actor"));
1590 Объявляет — FString PropertyName = Request.PathParams.FindChecked(TEXT("propertyname"));
1591 Объявляет — FRCFieldPathInfo FieldPath{PropertyName};
1593 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
1595 Если (Preset == nullptr)
1597   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1598   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
1599   Вызывает OnComplete(MoveTemp(Response))
1600   Возвращает true
1603 Если (TSharedPtr<FRemoteControlActor> RCActor = WebRemoteControl::GetRCEntity<FRemoteControlActor>(Preset, ActorRCLabel))
1605   Если (AActor* Actor = RCActor->GetActor())
1607     Объявляет — TArray<uint8> WorkingBuffer;
1608     Объявляет — FMemoryWriter Writer(WorkingBuffer);
1610     Объявляет — FRCObjectReference ObjectRef;
1611     Объявляет — FString Error;
1613     Если (IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::READ_ACCESS, Actor, FieldPath, ObjectRef, &Error))
1615       Объявляет — FStructOnScope ActorPropertyOnScope = WebRemoteControlStructUtils::CreateActorPropertyOnScope(ObjectRef);
1616       Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(ActorPropertyOnScope, Writer)
1618       Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1619       Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Response->Body)
1621     Иначе
1623       Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1624       Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to read property %s on actor %s.\n%s"), *PropertyName, *ActorRCLabel, *Error), Response->Body)
1629 Вызывает OnComplete(MoveTemp(Response))
1630 Возвращает true
```

<a id="sym-898701"></a>

## FWebRemoteControlModule::HandlePresetGetExposedActorPropertiesRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1633 · function

```
bool FWebRemoteControlModule::HandlePresetGetExposedActorPropertiesRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1633–1684

```
1635 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1637 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1638 Объявляет — FString ActorRCLabel = Request.PathParams.FindChecked(TEXT("actor"));
1640 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
1642 Если (Preset == nullptr)
1644   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1645   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
1646   Вызывает OnComplete(MoveTemp(Response))
1647   Возвращает true
1650 Если (TSharedPtr<FRemoteControlActor> RCActor = WebRemoteControl::GetRCEntity<FRemoteControlActor>(Preset, ActorRCLabel))
1652   Если (AActor* Actor = RCActor->GetActor())
1654     Объявляет — TArray<uint8> WorkingBuffer;
1655     Объявляет — FMemoryWriter Writer(WorkingBuffer);
1656     Объявляет — FRCJsonStructSerializerBackend Backend{Writer};
1658     Объявляет — FRCObjectReference Ref{ ERCAccess::READ_ACCESS, Actor};
1659     Если (IRemoteControlModule::Get().GetObjectProperties(Ref, Backend))
1661       Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Response->Body)
1662       Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1664     Иначе
1666       Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1667       Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to serialize exposed actor " + ActorRCLabel), Response->Body)
1670   Иначе
1672     Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1673     Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve object path " + RCActor->Path.ToString()), Response->Body)
1676 Иначе
1678   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1679   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the exposed actor " + ActorRCLabel), Response->Body)
1682 Вызывает OnComplete(MoveTemp(Response))
1683 Возвращает true
```

<a id="sym-898702"></a>

## FWebRemoteControlModule::HandlePresetSetExposedActorPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1686 · function

```
bool FWebRemoteControlModule::HandlePresetSetExposedActorPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1686–1770

```
1688 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1690 Объявляет — FRCPresetSetPropertyRequest SetPropertyRequest;
1691 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetPropertyRequest))
1693   Возвращает true
1696 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1697 Объявляет — FString ActorRCLabel = Request.PathParams.FindChecked(TEXT("actor"));
1698 Объявляет — FString PropertyName = Request.PathParams.FindChecked(TEXT("propertyname"));
1699 Объявляет — FRCFieldPathInfo FieldPath{ PropertyName };
1701 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
1702 Если (Preset == nullptr)
1704   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1705   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
1706   Вызывает OnComplete(MoveTemp(Response))
1707   Возвращает true
1710 Объявляет — bool bSuccess = true;
1711 Объявляет — FString Error;
1713 Если (TSharedPtr<FRemoteControlActor> RCActor = WebRemoteControl::GetRCEntity<FRemoteControlActor>(Preset, ActorRCLabel))
1715   Если (AActor* Actor = RCActor->GetActor())
1717     Объявляет — FRCObjectReference ObjectRef;
1718     Объявляет — ERCAccess Access = SetPropertyRequest.GenerateTransaction ? ERCAccess::WRITE_TRANSACTION_ACCESS : ERCAccess::WRITE_ACCESS;
1719     Обновляет bSuccess операцией &= с IRemoteControlModule::Get().ResolveObjectProperty(Access, Actor, FieldPath, ObjectRef, &Error)
1721     Если (bSuccess && ObjectRef.Property.IsValid())
1723       Объявляет — FName ResolvedPropertyName = ObjectRef.Property->GetFName();
1726       Объявляет — TArray<uint8> NewPayload;
1727       Вызывает RemotePayloadSerializer::ReplaceFirstOccurence(SetPropertyRequest.TCHARBody, TEXT("PropertyValue"), ResolvedPropertyName.ToString(), NewPayload)
1730       Объявляет — FMemoryReader NewPayloadReader(NewPayload);
1731       Объявляет — FRCJsonStructDeserializerBackend Backend(NewPayloadReader);
1734       Если (SetPropertyRequest.ResetToDefault)
1736         Объявляет — constexpr bool bAllowIntercept = true;
1737         Обновляет bSuccess операцией &= с IRemoteControlModule::Get().ResetObjectProperties(ObjectRef, bAllowIntercept)
1739       Иначе
1741         Вызывает NewPayloadReader.Seek(0)
1743         Обновляет bSuccess операцией &= с IRemoteControlModule::Get().SetObjectProperties(ObjectRef, Backend, ERCPayloadType::Json, NewPayload, SetPropertyRequest.Operation)
1747   Иначе
1749     Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1750     Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve object path " + RCActor->Path.ToString()), Response->Body)
1753 Иначе
1755   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1756   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the exposed actor " + ActorRCLabel), Response->Body)
1759 Если (bSuccess)
1761   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1763 Иначе
1765   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to modify property %s on actor %s.\n%s"), *PropertyName, *ActorRCLabel, *Error), Response->Body)
1768 Вызывает OnComplete(MoveTemp(Response))
1769 Возвращает true
```

<a id="sym-898703"></a>

## FWebRemoteControlModule::HandleGetPresetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1772 · function

```
bool FWebRemoteControlModule::HandleGetPresetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1772–1791

```
1774 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1776 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1778 Если (URemoteControlPreset* Preset = WebRemoteControl::GetPreset(PresetName))
1780   Вызывает WebRemoteControlUtils::SerializeMessage(FGetPresetResponse{ Preset }, Response->Body)
1781   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1783 Иначе
1785   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Preset %s could not be found."), *PresetName), Response->Body)
1786   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1789 Вызывает OnComplete(MoveTemp(Response))
1790 Возвращает true
```

<a id="sym-898704"></a>

## FWebRemoteControlModule::HandleGetPresetsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1793 · function

```
bool FWebRemoteControlModule::HandleGetPresetsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1793–1807

```
1795 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes::Ok);
1797 Объявляет — TArray<FAssetData> PresetAssets;
1798 Вызывает IRemoteControlModule::Get().GetPresetAssets(PresetAssets, false)
1800 Объявляет — TArray<TWeakObjectPtr<URemoteControlPreset>> EmbeddedPresets;
1801 Вызывает IRemoteControlModule::Get().GetEmbeddedPresets(EmbeddedPresets)
1803 Вызывает WebRemoteControlUtils::SerializeMessage(FListPresetsResponse{ PresetAssets, EmbeddedPresets }, Response->Body)
1805 Вызывает OnComplete(MoveTemp(Response))
1806 Возвращает true
```

<a id="sym-898705"></a>

## FWebRemoteControlModule::HandleDescribeObjectRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1809 · function

```
bool FWebRemoteControlModule::HandleDescribeObjectRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1809–1834

```
1811 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1813 Объявляет — FDescribeObjectRequest DescribeRequest;
1814 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, DescribeRequest))
1816   Возвращает true
1819 Объявляет — FRCObjectReference Ref;
1820 Объявляет — FString ErrorText;
1821 Если (IRemoteControlModule::Get().ResolveObject(ERCAccess::READ_ACCESS, DescribeRequest.ObjectPath, TEXT(""), Ref, &ErrorText) && Ref.Object.IsValid())
1823   Вызывает WebRemoteControlUtils::SerializeMessage(FDescribeObjectResponse{ Ref.Object.Get() }, Response->Body)
1824   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1826 Иначе
1828   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(*ErrorText, Response->Body)
1829   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1832 Вызывает OnComplete(MoveTemp(Response))
1833 Возвращает true
```

<a id="sym-898706"></a>

## FWebRemoteControlModule::HandlePassphraseRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1836 · function

```
bool FWebRemoteControlModule::HandlePassphraseRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1836–1861

```
1838 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1840 Объявляет — FString Passphrase = "";
1841 Объявляет — const TArray<FString>* PassphraseHeader = Request.Headers.Find(WebRemoteControlInternalUtils::PassphraseHeader);
1843 Если (PassphraseHeader)
1845   Записывает в Passphrase значение PassphraseHeader->Last()
1848 Если (bool bIsCorrect = WebRemoteControlInternalUtils::CheckPassphrase(Passphrase))
1850   Вызывает WebRemoteControlUtils::SerializeMessage(FCheckPassphraseResponse{ bIsCorrect}, Response->Body)
1851   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1853 Иначе
1855   Вызывает WebRemoteControlUtils::SerializeMessage(FCheckPassphraseResponse{ bIsCorrect}, Response->Body)
1856   Записывает в Response->Code значение EHttpServerResponseCodes::Denied
1859 Вызывает OnComplete(MoveTemp(Response))
1860 Возвращает true
```

<a id="sym-898707"></a>

## FWebRemoteControlModule::HandleSearchActorRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1864 · function

```
bool FWebRemoteControlModule::HandleSearchActorRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1864–1870

```
1866 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes::NotSupported);
1867 Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Route not implemented."), Response->Body)
1868 Вызывает OnComplete(MoveTemp(Response))
1869 Возвращает true
```

<a id="sym-898708"></a>

## FWebRemoteControlModule::HandleSearchAssetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1872 · function

```
bool FWebRemoteControlModule::HandleSearchAssetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1872–1923

```
1874 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1875 Объявляет — FSearchAssetRequest SearchAssetRequest;
1876 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SearchAssetRequest))
1878   Возвращает true
1881 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1882 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1884 Объявляет — FARFilter Filter = SearchAssetRequest.Filter.ToARFilter();
1886 Объявляет — TArray<FAssetData> Assets;
1887 Вызывает AssetRegistryModule.Get().GetAssets(Filter, Assets)
1890 Вызывает WebRemoteControl::DoNativeClassBlueprintFilter(SearchAssetRequest, Assets)
1892 Объявляет — TArrayView<FAssetData> AssetsView{Assets};
1893 Объявляет — int32 ArrayEnd = FMath::Min(SearchAssetRequest.Limit, Assets.Num());
1895 Объявляет — TArray<FAssetData> FilteredAssets;
1896 Вызывает FilteredAssets.Reserve(SearchAssetRequest.Limit)
1898 Перебор — for (const FAssetData& AssetData : Assets)
1900   Если (!SearchAssetRequest.Query.IsEmpty())
1902     Если (AssetData.AssetName.ToString().Contains(*SearchAssetRequest.Query))
1904       Вызывает FilteredAssets.Add(AssetData)
1907   Иначе
1909     Вызывает FilteredAssets.Add(AssetData)
1912   Если (FilteredAssets.Num() >= SearchAssetRequest.Limit)
1914     Выходит из ближайшего цикла или switch — break;
1918 Вызывает WebRemoteControlUtils::SerializeMessage(FSearchAssetResponse{ MoveTemp(FilteredAssets) }, Response->Body)
1919 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1921 Вызывает OnComplete(MoveTemp(Response))
1922 Возвращает true
```

<a id="sym-898709"></a>

## FWebRemoteControlModule::HandleGetMetadataRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1925 · function

```
bool FWebRemoteControlModule::HandleGetMetadataRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1925–1944

```
1927 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1929 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1931 Если (URemoteControlPreset* Preset = WebRemoteControl::GetPreset(PresetName))
1933   Вызывает WebRemoteControlUtils::SerializeMessage(FGetMetadataResponse{Preset->Metadata}, Response->Body)
1934   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1936 Иначе
1938   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Preset %s could not be found."), *PresetName), Response->Body)
1939   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1942 Вызывает OnComplete(MoveTemp(Response))
1943 Возвращает true
```

<a id="sym-898710"></a>

## FWebRemoteControlModule::HandleMetadataFieldOperationsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 1946 · function

```
bool FWebRemoteControlModule::HandleMetadataFieldOperationsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1946–2000

```
1948 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
1950 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
1951 Объявляет — FString MetadataField = Request.PathParams.FindChecked(TEXT("metadatafield"));
1953 Если (URemoteControlPreset* Preset = WebRemoteControl::GetPreset(PresetName))
1955   Если (Request.Verb == EHttpServerRequestVerbs::VERB_GET)
1957     Если (FString* MetadataValue = Preset->Metadata.Find(MetadataField))
1959       Вызывает WebRemoteControlUtils::SerializeMessage(FGetMetadataFieldResponse{ *MetadataValue }, Response->Body)
1961     Иначе
1963       Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Metadata field %s could not be found."), *MetadataField), Response->Body)
1964       Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1967   Иначе
1967     Если (Request.Verb == EHttpServerRequestVerbs::VERB_PUT)
1969       Объявляет — FSetPresetMetadataRequest SetMetadataRequest;
1970       Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetMetadataRequest))
1972         Возвращает true
1974       Ветка препроцессора — #if WITH_EDITOR
1975         Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyPresetMetadata", "Modify preset metadata"));
1977       Вызывает Preset->Modify()
1978       Объявляет — FString& MetadataValue = Preset->Metadata.FindOrAdd(MoveTemp(MetadataField));
1979       Записывает в MetadataValue значение MoveTemp(SetMetadataRequest.Value)
1981     Иначе
1981       Если (Request.Verb == EHttpServerRequestVerbs::VERB_DELETE)
1983         Ветка препроцессора — #if WITH_EDITOR
1984           Объявляет — FScopedTransaction Transaction(LOCTEXT("DeletePresetMetadata", "Delete preset metadata entry"));
1986         Вызывает Preset->Modify()
1987         Вызывает Preset->Metadata.Remove(MoveTemp(MetadataField))
1990   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
1992 Иначе
1994   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Preset %s could not be found."), *PresetName), Response->Body)
1995   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
1998 Вызывает OnComplete(MoveTemp(Response))
1999 Возвращает true
```

<a id="sym-898711"></a>

## FWebRemoteControlModule::HandleSearchObjectRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2002 · function

```
bool FWebRemoteControlModule::HandleSearchObjectRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2002–2008

```
2004 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes::NotSupported);
2005 Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Route not implemented."), Response->Body)
2006 Вызывает OnComplete(MoveTemp(Response))
2007 Возвращает true
```

<a id="sym-898712"></a>

## FWebRemoteControlModule::HandleEntityMetadataOperationsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2010 · function

```
bool FWebRemoteControlModule::HandleEntityMetadataOperationsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2010–2131

```
2012 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
2014 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
2015 Объявляет — FString Label = Request.PathParams.FindChecked(TEXT("label"));
2016 Объявляет — FString Key = Request.PathParams.FindChecked(TEXT("key"));
2018 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
2019 Если (Preset == nullptr)
2021   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2022   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
2023   Вызывает OnComplete(MoveTemp(Response))
2024   Возвращает true
2027 Объявляет — TSharedPtr<FRemoteControlEntity> Entity = WebRemoteControl::GetRCEntity<FRemoteControlEntity>(Preset, Label);
2029 Если (!Entity.IsValid())
2032   Если (URCVirtualPropertyBase* Controller = WebRemoteControl::GetController(Preset, Label))
2034     Если (Request.Verb == EHttpServerRequestVerbs::VERB_GET)
2036       Объявляет — FString MetadataValue = Controller->GetMetadataValue(*Key);
2037       Если (!MetadataValue.IsEmpty())
2039         Вызывает WebRemoteControlUtils::SerializeMessage(FGetMetadataFieldResponse{ *MetadataValue }, Response->Body)
2041       Иначе
2043         Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Metadata entry %s could not be found."), *Key), Response->Body)
2044         Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2047     Иначе
2047       Если (Request.Verb == EHttpServerRequestVerbs::VERB_PUT)
2049         Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
2051           Возвращает true
2054         Объявляет — FSetEntityMetadataRequest SetMetadataRequest;
2055         Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetMetadataRequest))
2057           Возвращает true
2060         Ветка препроцессора — #if WITH_EDITOR
2061           Объявляет — FScopedTransaction Transaction( LOCTEXT("ModifyEntityMetadata", "Modify exposed entity metadata entry"));
2062           Вызывает Preset->Modify()
2064         Вызывает Controller->SetMetadataValue(*Key, SetMetadataRequest.Value)
2066       Иначе
2066         Если (Request.Verb == EHttpServerRequestVerbs::VERB_DELETE)
2068           Ветка препроцессора — #if WITH_EDITOR
2069             Объявляет — FScopedTransaction Transaction( LOCTEXT("DeleteEntityMetadata", "Delete exposed entity metadata entry"));
2070             Вызывает Preset->Modify()
2072           Вызывает Controller->RemoveMetadataValue(*Key)
2075     Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2077     Вызывает OnComplete(MoveTemp(Response))
2078     Возвращает true
2081   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2082   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset entity."), Response->Body)
2083   Вызывает OnComplete(MoveTemp(Response))
2084   Возвращает true
2087 Если (Request.Verb == EHttpServerRequestVerbs::VERB_GET)
2089   Если (const FString* MetadataValue = Entity->GetMetadata().Find(*Key))
2091     Вызывает WebRemoteControlUtils::SerializeMessage(FGetMetadataFieldResponse{ *MetadataValue }, Response->Body)
2093   Иначе
2095     Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Metadata entry %s could not be found."), *Key), Response->Body)
2096     Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2099 Иначе
2099   Если (Request.Verb == EHttpServerRequestVerbs::VERB_PUT)
2101     Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
2103       Возвращает true
2106     Объявляет — FSetEntityMetadataRequest SetMetadataRequest;
2107     Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetMetadataRequest))
2109       Возвращает true
2112     Ветка препроцессора — #if WITH_EDITOR
2113       Объявляет — FScopedTransaction Transaction( LOCTEXT("ModifyEntityMetadata", "Modify exposed entity metadata entry"));
2114       Вызывает Preset->Modify()
2116     Вызывает Entity->SetMetadataValue(*Key, SetMetadataRequest.Value)
2118   Иначе
2118     Если (Request.Verb == EHttpServerRequestVerbs::VERB_DELETE)
2120       Ветка препроцессора — #if WITH_EDITOR
2121         Объявляет — FScopedTransaction Transaction( LOCTEXT("DeleteEntityMetadata", "Delete exposed entity metadata entry"));
2122         Вызывает Preset->Modify()
2124       Вызывает Entity->RemoveMetadataEntry(*Key)
2127 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2129 Вызывает OnComplete(MoveTemp(Response))
2130 Возвращает true
```

<a id="sym-898713"></a>

## FWebRemoteControlModule::HandleEntitySetLabelRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2133 · function

```
bool FWebRemoteControlModule::HandleEntitySetLabelRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2133–2182

```
2135 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
2137 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
2138 Объявляет — FString Label = Request.PathParams.FindChecked(TEXT("label"));
2140 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
2142   Возвращает true
2145 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*PresetName);
2146 Если (Preset == nullptr)
2148   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2149   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
2150   Вызывает OnComplete(MoveTemp(Response))
2151   Возвращает true
2154 Объявляет — TSharedPtr<FRemoteControlEntity> Entity = WebRemoteControl::GetRCEntity<FRemoteControlEntity>(Preset, Label);
2156 Если (!Entity.IsValid())
2158   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2159   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset entity."), Response->Body)
2160   Вызывает OnComplete(MoveTemp(Response))
2161   Возвращает true
2164 Объявляет — FSetEntityLabelRequest SetEntityLabelRequest;
2165 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetEntityLabelRequest))
2167   Возвращает true
2170 Ветка препроцессора — #if WITH_EDITOR
2171   Объявляет — FScopedTransaction Transaction( LOCTEXT("SetEntityLabel", "Modify exposed entity's label"));
2172   Вызывает Preset->Modify()
2175 Объявляет — FName AssignedLabel = Entity->Rename(*SetEntityLabelRequest.NewLabel);
2177 Вызывает WebRemoteControlUtils::SerializeMessage(FSetEntityLabelResponse{ AssignedLabel.ToString() }, Response->Body)
2178 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2180 Вызывает OnComplete(MoveTemp(Response))
2181 Возвращает true
```

<a id="sym-898714"></a>

## FWebRemoteControlModule::HandleCreateTransientPresetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2184 · function

```
bool FWebRemoteControlModule::HandleCreateTransientPresetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2184–2202

```
2186 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
2188 Объявляет — const URemoteControlPreset* Preset = IRemoteControlModule::Get().CreateTransientPreset();
2189 Если (!Preset)
2191   Записывает в Response->Code значение EHttpServerResponseCodes::ServerError
2192   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to create a transient preset."), Response->Body)
2193   Вызывает OnComplete(MoveTemp(Response))
2194   Возвращает true
2197 Вызывает WebRemoteControlUtils::SerializeMessage(FGetPresetResponse{ Preset }, Response->Body)
2198 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2200 Вызывает OnComplete(MoveTemp(Response))
2201 Возвращает true
```

<a id="sym-898715"></a>

## FWebRemoteControlModule::HandleDeleteTransientPresetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2204 · function

```
bool FWebRemoteControlModule::HandleDeleteTransientPresetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2204–2223

```
2206 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
2208 Объявляет — FString PresetName = Request.PathParams.FindChecked(TEXT("preset"));
2210 Объявляет — const bool bSuccess = IRemoteControlModule::Get().DestroyTransientPreset(FName(*PresetName));
2211 Если (!bSuccess)
2213   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2214   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("No transient preset with that name exists."), Response->Body)
2215   Вызывает OnComplete(MoveTemp(Response))
2216   Возвращает true
2219 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2221 Вызывает OnComplete(MoveTemp(Response))
2222 Возвращает true
```

<a id="sym-898716"></a>

## FWebRemoteControlModule::HandlePresetSetControllerRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2226 · function

```
bool FWebRemoteControlModule::HandlePresetSetControllerRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2226–2294

```
2229 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
2232 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
2234   Возвращает true
2238 Объявляет — FRCPresetSetControllerRequest SetControllerRequest;
2239 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, SetControllerRequest))
2241   Возвращает true
2245 Объявляет — FResolvePresetControllerArgs Args;
2246 Записывает в Args.PresetName значение Request.PathParams.FindChecked(TEXT("preset"))
2247 Записывает в Args.ControllerName значение Request.PathParams.FindChecked(TEXT("controller"))
2250 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*Args.PresetName);
2251 Если (Preset == nullptr)
2253   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2254   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
2255   Вызывает OnComplete(MoveTemp(Response))
2256   Возвращает true
2260 Объявляет — URCVirtualPropertyBase* Controller = Preset->GetControllerByDisplayName(*Args.ControllerName);
2261 Если (!Controller)
2263   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2264   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the controller input."), Response->Body)
2265   Вызывает OnComplete(MoveTemp(Response))
2266   Возвращает true
2270 Объявляет — TArray<uint8> NewPayload;
2271 Объявляет — const FName PropertyValueKey = WebRemoteControlStructUtils::Prop_PropertyValue;
2272 Объявляет — const FName PropertyNameInternal = Controller->GetPropertyName();
2274 Вызывает RemotePayloadSerializer::ReplaceFirstOccurence(SetControllerRequest.TCHARBody, PropertyValueKey.ToString(), PropertyNameInternal.ToString(), NewPayload)
2275 Объявляет — FMemoryReader Reader(NewPayload);
2276 Объявляет — FJsonStructDeserializerBackend Backend(Reader);
2279 Объявляет — const bool bSuccess = IRemoteControlModule::Get().SetPresetController(*Args.PresetName, Controller, Backend, NewPayload, true /*support interception*/);
2282 Если (bSuccess)
2284   Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2286 Иначе
2288   Записывает в Response->Code значение EHttpServerResponseCodes::ServerError
2289   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Error while trying to set controller %s."), *Args.ControllerName), Response->Body)
2292 Вызывает OnComplete(MoveTemp(Response))
2293 Возвращает true
```

<a id="sym-898717"></a>

## FWebRemoteControlModule::HandlePresetGetControllerRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2296 · function

```
bool FWebRemoteControlModule::HandlePresetGetControllerRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 2296–2360

```
2299 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
2302 Объявляет — FResolvePresetControllerArgs Args;
2303 Записывает в Args.PresetName значение Request.PathParams.FindChecked(TEXT("preset"))
2304 Записывает в Args.ControllerName значение Request.PathParams.FindChecked(TEXT("controller"))
2307 Объявляет — URemoteControlPreset* Preset = WebRemoteControl::GetPreset(*Args.PresetName);
2308 Если (Preset == nullptr)
2310   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2311   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the preset."), Response->Body)
2312   Вызывает OnComplete(MoveTemp(Response))
2314   Возвращает true
2318 Объявляет — URCVirtualPropertyBase* Controller = Preset->GetControllerByDisplayName(*Args.ControllerName);
2319 Если (!Controller)
2321   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
2322   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("Unable to resolve the controller input."), Response->Body)
2323   Вызывает OnComplete(MoveTemp(Response))
2325   Возвращает true
2329 Объявляет — FWebRCGenerateStructArgs StructArgs;
2330 Объявляет — const FName PropertyValueKey = WebRemoteControlStructUtils::Prop_PropertyValue;
2331 Вызывает StructArgs.GenericProperties.Emplace(PropertyValueKey, Controller->GetProperty())
2333 Объявляет — FString& StructName = ControllersSerializerStructNameCache.FindOrAdd(Controller->PropertyName);
2334 Если (StructName.IsEmpty())
2336   Записывает в StructName значение FString::Format(TEXT("{0}_{1}"), { *PropertyValueKey.ToString(), Controller->Id.ToString() })
2337   Вызывает ControllersSerializerStructNameCache.Add(Controller->PropertyName, StructName)
2340 Объявляет — FStructOnScope Result(UE::WebRCReflectionUtils::GenerateStruct(*StructName, StructArgs));
2343 Объявляет — const FProperty* TargetValueProp = Result.GetStruct()->FindPropertyByName(PropertyValueKey);
2344 Объявляет — uint8* DestPtr = TargetValueProp->ContainerPtrToValuePtr<uint8>((void*)Result.GetStructMemory());
2346 Вызывает Controller->CopyCompleteValue(TargetValueProp, DestPtr)
2349 Объявляет — TArray<uint8> JsonBuffer;
2350 Объявляет — FMemoryWriter Writer(JsonBuffer);
2351 Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(Result, Writer)
2354 Вызывает WebRemoteControlUtils::ConvertToUTF8(JsonBuffer, Response->Body)
2355 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
2357 Вызывает OnComplete(MoveTemp(Response))
2359 Возвращает true
```

<a id="sym-898718"></a>

## FWebRemoteControlModule::HandleWebSocketHttpMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2362 · function

```
void FWebRemoteControlModule::HandleWebSocketHttpMessage(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 2362–2397

```
2365 Объявляет — TGuardValue<FGuid> ScopeGuard(ActingClientId, WebSocketMessage.ClientId);
2366 Объявляет — TArray<uint8> UTF8Response;
2369 Если (HttpRouter == nullptr)
2371   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(TEXT("HTTP server not started."), UTF8Response)
2372   Вызывает WebSocketServer.Send(WebSocketMessage.ClientId, MoveTemp(UTF8Response))
2373   Завершает вызов без значения
2376 Объявляет — FRCRequestWrapper Wrapper;
2377 Если (!WebRemoteControlInternalUtils::DeserializeWrappedRequestPayload(WebSocketMessage.RequestPayload, nullptr, Wrapper))
2379   Завершает вызов без значения
2382 Если (WebSocketMessage.Header.Find(WebRemoteControlInternalUtils::PassphraseHeader))
2384   Записывает в Wrapper.Passphrase значение WebSocketMessage.Header[WebRemoteControlInternalUtils::PassphraseHeader][0]
2388 Вызывает LogRequestExternally(Wrapper.RequestId, TEXT("UE Received"))
2390 Объявляет — FMemoryWriter Writer(UTF8Response);
2391 Вызывает InvokeWrappedRequest(Wrapper, Writer)
2393 Вызывает LogRequestExternally(Wrapper.RequestId, TEXT("UE Processed"))
2395 Вызывает WebSocketServer.Send(WebSocketMessage.ClientId, MoveTemp(UTF8Response))
2396 Вызывает LogRequestExternally(Wrapper.RequestId, TEXT("UE Sent"))
```

<a id="sym-898719"></a>

## FWebRemoteControlModule::HandleWebSocketBatchMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2399 · function

```
void FWebRemoteControlModule::HandleWebSocketBatchMessage(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 2399–2429

```
2401 Если (!WebSocketRouter)
2403   Завершает вызов без значения
2406 Объявляет — FRCWebSocketBatchRequest Body;
2407 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
2409   Завершает вызов без значения
2412 Перебор — for (FRCWebSocketRequest& Request : Body.Requests)
2414   Объявляет — FRemoteControlWebSocketMessage Message;
2416   Объявляет — const FBlockDelimiters PayloadDelimiters = Request.GetParameterDelimiters(FRCWebSocketRequest::ParametersFieldLabel());
2417   Если (PayloadDelimiters.BlockStart != PayloadDelimiters.BlockEnd)
2419     Записывает в Message.RequestPayload значение MakeArrayView(WebSocketMessage.RequestPayload).Slice(PayloadDelimiters.BlockStart, PayloadDelimiters.BlockEnd - PayloadDelimiters.BlockStart)
2422   Записывает в Message.ClientId значение WebSocketMessage.ClientId
2423   Записывает в Message.Header значение WebSocketMessage.Header
2424   Записывает в Message.MessageId значение Request.Id
2425   Записывает в Message.MessageName значение Request.MessageName
2427   Вызывает WebSocketRouter->AttemptDispatch(Message)
```

<a id="sym-898720"></a>

## FWebRemoteControlModule::InvokeWrappedRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2431 · function

```
void FWebRemoteControlModule::InvokeWrappedRequest(const FRCRequestWrapper & Wrapper,FMemoryWriter & OutUTF8PayloadWriter,const FHttpServerRequest * TemplateRequest)
```

AST · строки 2431–2445

```
2433 Объявляет — TSharedRef<FHttpServerRequest> UnwrappedRequest = RemotePayloadSerializer::UnwrapHttpRequest(Wrapper, TemplateRequest);
2435 Объявляет — auto ResponseLambda = [this, &OutUTF8PayloadWriter, &Wrapper](TUniquePtr<FHttpServerResponse> Response) { RemotePayloadSerializer::SerializeWrappedCallResponse(Wrapper.RequestId, MoveTemp(Response), OutUTF8PayloadWriter); };
2439 Если (!HttpRouter->Query(UnwrappedRequest, ResponseLambda))
2441   Объявляет — TUniquePtr<FHttpServerResponse> InnerRouteResponse = WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes::NotFound);
2442   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Route %s could not be found."), *Wrapper.URL), InnerRouteResponse->Body)
2443   Вызывает ResponseLambda(MoveTemp(InnerRouteResponse))
```

<a id="sym-898721"></a>

## FWebRemoteControlModule::InvokeWrappedRequest::__anoncc137aaf0202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2435 · function

```
FWebRemoteControlModule::InvokeWrappedRequest::__anoncc137aaf0202(TUniquePtr<FHttpServerResponse> Response)
```

Лямбда AST · строки 2435–2437

```
2435 Захват лямбды — [this, &OutUTF8PayloadWriter, &Wrapper]
2436 Вызывает RemotePayloadSerializer::SerializeWrappedCallResponse(Wrapper.RequestId, MoveTemp(Response), OutUTF8PayloadWriter)
```

<a id="sym-898722"></a>

## FWebRemoteControlModule::RegisterDefaultPreprocessors

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2447 · function

```
void FWebRemoteControlModule::RegisterDefaultPreprocessors()
```

AST · строки 2447–2503

```
2449 Объявляет — using namespace UE::WebRemoteControl;
2451 Объявляет — auto MakeWebsocketPreDispatch = [this](FRCPreprocessorHandler PreprocessorHandler) { return [this, PreprocessorHandler](const FRemoteControlWebSocketMessage& Message) -> bool { FHttpServerRequest Request; Request.Headers = Message.Header; Request.PeerAddress = Message.PeerAddress; FPreprocessorResult Result = PreprocessorHandler(Request); if (Result.Result == EPreprocessorResult::RequestPassthrough) { return true; } else { TArray<uint8> Response; const TArray<FString>* InPassphrase = Message.Header.Find(WebRemoteControlInternalUtils::PassphraseHeader); const FString Passphrase = InPassphrase ? InPassphrase->Last() : FString(""); FRCRequestWrapper Wrapper; Wrapper.RequestId = Message.MessageId; Wrapper.Passphrase = Passphrase; Wrapper.Verb = "401"; // Not ideal, we're re-converting to tchar, this should be removed once the WebRC pipeline is cleaned up. WebRemoteControlUtils::ConvertToTCHAR(Result.OptionalResponse->Body, Wrapper.TCHARBody); WebRemoteControlUtils::SerializeMessage(Wrapper, Response); WebSocketServer.Send(Message.ClientId, MoveTemp(Response)); return false; } }; };
2487 Объявляет — auto RegisterInternalPreprocessor = [this, MakeWebsocketPreDispatch](FRCPreprocessorHandler PreprocessorHandler) { if (HttpRouter) { AllRegisteredPreprocessorHandlers.Add(HttpRouter->RegisterRequestPreprocessor(MakeHttpRequestHandler(PreprocessorHandler))); } if (WebSocketRouter) { WebSocketRouter->AddPreDispatch(MakeWebsocketPreDispatch(PreprocessorHandler)); } };
2500 Вызывает RegisterInternalPreprocessor(&RemotePassphraseEnforcementPreprocessor)
2501 Вызывает RegisterInternalPreprocessor(&PassphrasePreprocessor)
2502 Вызывает RegisterInternalPreprocessor(&IPValidationPreprocessor)
```

<a id="sym-898723"></a>

## FWebRemoteControlModule::RegisterDefaultPreprocessors::__anoncc137aaf0302

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2452 · function

```
FWebRemoteControlModule::RegisterDefaultPreprocessors::__anoncc137aaf0302(FRCPreprocessorHandler PreprocessorHandler)
```

Лямбда AST · строки 2452–2485

```
2451 Захват лямбды — [this]
2453 Возвращает [this, PreprocessorHandler](const FRemoteControlWebSocketMessage& Message) -> bool { FHttpServerRequest Request; Request.Headers = Message.Header; Request.PeerAddress = Message.PeerAddress; FPreprocessorResult Result = PreprocessorHandler(Request); if (Result.Result == EPreprocessorResult::RequestPassthrough) { return true; } else { TArray<uint8> Response; const TArray<FString>* InPassphrase = Message.Header.Find(WebRemoteControlInternalUtils::PassphraseHeader); const FString Passphrase = InPassphrase ? InPassphrase->Last() : FString(""); FRCRequestWrapper Wrapper; Wrapper.RequestId = Message.MessageId; Wrapper.Passphrase = Passphrase; Wrapper.Verb = "401"; // Not ideal, we're re-converting to tchar, this should be removed once the WebRC pipeline is cleaned up. WebRemoteControlUtils::ConvertToTCHAR(Result.OptionalResponse->Body, Wrapper.TCHARBody); WebRemoteControlUtils::SerializeMessage(Wrapper, Response); WebSocketServer.Send(Message.ClientId, MoveTemp(Response)); return false; } }
```

<a id="sym-898724"></a>

## FWebRemoteControlModule::RegisterDefaultPreprocessors::__anoncc137aaf0302::__anoncc137aaf0402

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2454 · function

```
bool FWebRemoteControlModule::RegisterDefaultPreprocessors::__anoncc137aaf0302::__anoncc137aaf0402(const FRemoteControlWebSocketMessage& Message)
```

Лямбда AST · строки 2454–2484

```
2453 Захват лямбды — [this, PreprocessorHandler]
2455 Объявляет — FHttpServerRequest Request;
2456 Записывает в Request.Headers значение Message.Header
2457 Записывает в Request.PeerAddress значение Message.PeerAddress
2459 Объявляет — FPreprocessorResult Result = PreprocessorHandler(Request);
2460 Если (Result.Result == EPreprocessorResult::RequestPassthrough)
2462   Возвращает true
2464 Иначе
2466   Объявляет — TArray<uint8> Response;
2468   Объявляет — const TArray<FString>* InPassphrase = Message.Header.Find(WebRemoteControlInternalUtils::PassphraseHeader);
2469   Объявляет — const FString Passphrase = InPassphrase ? InPassphrase->Last() : FString("");
2471   Объявляет — FRCRequestWrapper Wrapper;
2472   Записывает в Wrapper.RequestId значение Message.MessageId
2473   Записывает в Wrapper.Passphrase значение Passphrase
2474   Записывает в Wrapper.Verb значение "401"
2477   Вызывает WebRemoteControlUtils::ConvertToTCHAR(Result.OptionalResponse->Body, Wrapper.TCHARBody)
2478   Вызывает WebRemoteControlUtils::SerializeMessage(Wrapper, Response)
2480   Вызывает WebSocketServer.Send(Message.ClientId, MoveTemp(Response))
2482   Возвращает false
```

<a id="sym-898725"></a>

## FWebRemoteControlModule::RegisterDefaultPreprocessors::__anoncc137aaf0502

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2488 · function

```
FWebRemoteControlModule::RegisterDefaultPreprocessors::__anoncc137aaf0502(FRCPreprocessorHandler PreprocessorHandler)
```

Лямбда AST · строки 2488–2498

```
2487 Захват лямбды — [this, MakeWebsocketPreDispatch]
2489 Если (HttpRouter)
2491   Вызывает AllRegisteredPreprocessorHandlers.Add(HttpRouter->RegisterRequestPreprocessor(MakeHttpRequestHandler(PreprocessorHandler)))
2494 Если (WebSocketRouter)
2496   Вызывает WebSocketRouter->AddPreDispatch(MakeWebsocketPreDispatch(PreprocessorHandler))
```

<a id="sym-898726"></a>

## FWebRemoteControlModule::UnregisterAllPreprocessors

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2505 · function

```
void FWebRemoteControlModule::UnregisterAllPreprocessors()
```

AST · строки 2505–2514

```
2507 Если (HttpRouter)
2509   Перебор — for (const FDelegateHandle& Handle : AllRegisteredPreprocessorHandlers)
2511     Вызывает HttpRouter->UnregisterRequestPreprocessor(Handle)
```

<a id="sym-898727"></a>

## FWebRemoteControlModule::RegisterExternalPreprocesors

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2516 · function

```
void FWebRemoteControlModule::RegisterExternalPreprocesors()
```

AST · строки 2516–2535

```
2518 Если (HttpRouter)
2520   Перебор — for (const TPair<FDelegateHandle, FHttpRequestHandler>& Handler : PreprocessorsToRegister)
2523     Объявляет — FDelegateHandle& Handle = PreprocessorsHandleMappings.FindChecked(Handler.Key);
2524     Если (Handle.IsValid())
2526       Вызывает HttpRouter->UnregisterRequestPreprocessor(Handle)
2527       Вызывает AllRegisteredPreprocessorHandlers.RemoveAtSwap(AllRegisteredPreprocessorHandlers.IndexOfByKey(Handle))
2531     Записывает в Handle значение HttpRouter->RegisterRequestPreprocessor(Handler.Value)
2532     Вызывает AllRegisteredPreprocessorHandlers.Add(Handle)
```

<a id="sym-898728"></a>

## FWebRemoteControlModule::RegisterSettings

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2538 · function

```
void FWebRemoteControlModule::RegisterSettings()
```

AST · строки 2538–2541

```
2540 Вызывает GetMutableDefault<URemoteControlSettings>()->OnSettingChanged().AddRaw(this, &FWebRemoteControlModule::OnSettingsModified)
```

<a id="sym-898729"></a>

## FWebRemoteControlModule::UnregisterSettings

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2543 · function

```
void FWebRemoteControlModule::UnregisterSettings()
```

AST · строки 2543–2549

```
2545 Если (UObjectInitialized())
2547   Вызывает GetMutableDefault<URemoteControlSettings>()->OnSettingChanged().RemoveAll(this)
```

<a id="sym-898730"></a>

## FWebRemoteControlModule::OnSettingsModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2551 · function

```
void FWebRemoteControlModule::OnSettingsModified(UObject * Settings,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2551–2592

```
2553 Объявляет — const URemoteControlSettings* RCSettings = CastChecked<URemoteControlSettings>(Settings);
2554 Объявляет — const bool bIsWebServerStarted = HttpRouter.IsValid();
2555 Объявляет — const bool bIsWebSocketServerStarted = WebSocketServer.IsRunning();
2556 Объявляет — const bool bRestartHttpServer = RCSettings->RemoteControlHttpServerPort != HttpServerPort;
2557 Объявляет — const bool bRestartWebSocketServer = RCSettings->RemoteControlWebSocketServerPort != WebSocketServerPort || RCSettings->RemoteControlWebsocketServerBindAddress != WebsocketServerBindAddress;
2559 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
2562   Если ((bIsWebServerStarted && bRestartHttpServer) || (!bIsWebServerStarted && RCSettings->bAutoStartWebServer))
2565     Записывает в HttpServerPort значение RCSettings->RemoteControlHttpServerPort
2566     Вызывает StopHttpServer()
2567     Вызывает StartHttpServer()
2570   Если ((bIsWebSocketServerStarted && bRestartWebSocketServer) || (!bIsWebSocketServerStarted && RCSettings->bAutoStartWebSocketServer))
2573     Записывает в WebSocketServerPort значение RCSettings->RemoteControlWebSocketServerPort
2574     Записывает в WebsocketServerBindAddress значение RCSettings->RemoteControlWebsocketServerBindAddress
2575     Вызывает StopWebSocketServer()
2576     Вызывает StartWebSocketServer()
2581 Если (bIsWebSocketServerStarted && bIsWebServerStarted)
2583   Объявляет — const bool bIsOpen = RCSettings->bEnforcePassphraseForRemoteClients;
2585   Объявляет — TArray<uint8> Response;
2586   Объявляет — const FCheckPassphraseResponse BoolResponse = FCheckPassphraseResponse(!bIsOpen);
2588   Вызывает WebRemoteControlUtils::SerializeMessage(BoolResponse, Response)
2590   Вызывает WebSocketServer.Broadcast(Response)
```

<a id="sym-898731"></a>

## FWebRemoteControlModule::LogRequestExternally

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2596 · function

```
void FWebRemoteControlModule::LogRequestExternally(int32 RequestId,const TCHAR * Stage)
```

AST · строки 2596–2602

```
2598 Если (ExternalLogger.IsValid())
2600   Вызывает ExternalLogger->Log(RequestId, Stage)
```

<a id="sym-898732"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.cpp, строка 2606 · prototype

```
IMPLEMENT_MODULE(FWebRemoteControlModule,WebRemoteControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-898733"></a>

## FWebRemoteControlModule::Get

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 35 · function

```
FWebRemoteControlModule & FWebRemoteControlModule::Get()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static const FName ModuleName = "WebRemoteControl";
38 Возвращает FModuleManager::LoadModuleChecked<FWebRemoteControlModule>(ModuleName)
```

<a id="sym-898734"></a>

## FWebRemoteControlModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 42 · prototype

```
void FWebRemoteControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0899.md#sym-898668)

Комментарий исходника

```
~ Begin IWebRemoteControlModule Interface
```

<a id="sym-898735"></a>

## FWebRemoteControlModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 43 · prototype

```
void FWebRemoteControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0899.md#sym-898669)

<a id="sym-898736"></a>

## FWebRemoteControlModule::RegisterRequestPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 44 · prototype

```
FDelegateHandle FWebRemoteControlModule::RegisterRequestPreprocessor(FHttpRequestHandler RequestPreprocessor)
```

[Разбор связанной реализации](symbols-0899.md#sym-898670)

<a id="sym-898737"></a>

## FWebRemoteControlModule::UnregisterRequestPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 45 · prototype

```
void FWebRemoteControlModule::UnregisterRequestPreprocessor(const FDelegateHandle & RequestPreprocessorHandle)
```

[Разбор связанной реализации](symbols-0899.md#sym-898671)

<a id="sym-898738"></a>

## FWebRemoteControlModule::OnHttpServerStarted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 46 · function

```
FOnWebServerStarted & FWebRemoteControlModule::OnHttpServerStarted()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnHttpServerStartedDelegate
```

<a id="sym-898739"></a>

## FWebRemoteControlModule::OnHttpServerStopped

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 47 · function

```
FSimpleMulticastDelegate & FWebRemoteControlModule::OnHttpServerStopped()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnHttpServerStoppedDelegate
```

<a id="sym-898740"></a>

## FWebRemoteControlModule::IsHttpServerRunning

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 48 · function

```
bool FWebRemoteControlModule::IsHttpServerRunning()
```

AST · строки 48–48

```
48 Возвращает bIsHttpServerRunning
```

<a id="sym-898741"></a>

## FWebRemoteControlModule::OnWebSocketServerStarted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 49 · function

```
FOnWebServerStarted & FWebRemoteControlModule::OnWebSocketServerStarted()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnWebSocketServerStartedDelegate
```

<a id="sym-898742"></a>

## FWebRemoteControlModule::OnWebSocketServerStopped

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 50 · function

```
FSimpleMulticastDelegate & FWebRemoteControlModule::OnWebSocketServerStopped()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnWebSocketServerStoppedDelegate
```

<a id="sym-898743"></a>

## FWebRemoteControlModule::IsWebSocketServerRunning

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 51 · function

```
bool FWebRemoteControlModule::IsWebSocketServerRunning()
```

Возвращает результат WebSocketServer.IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает WebSocketServer.IsRunning()
```

<a id="sym-898744"></a>

## FWebRemoteControlModule::OnWebSocketConnectionOpened

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 52 · function

```
FOnWebSocketConnectionClosed & FWebRemoteControlModule::OnWebSocketConnectionOpened()
```

Возвращает результат WebSocketServer.OnConnectionOpened без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–52

```
52 Возвращает WebSocketServer.OnConnectionOpened()
```

<a id="sym-898745"></a>

## FWebRemoteControlModule::OnWebSocketConnectionClosed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 53 · function

```
FOnWebSocketConnectionClosed & FWebRemoteControlModule::OnWebSocketConnectionClosed()
```

Возвращает результат WebSocketServer.OnConnectionClosed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–53

```
53 Возвращает WebSocketServer.OnConnectionClosed()
```

<a id="sym-898746"></a>

## FWebRemoteControlModule::RegisterWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 54 · prototype

```
void FWebRemoteControlModule::RegisterWebsocketRoute(const FRemoteControlWebsocketRoute & Route)
```

[Разбор связанной реализации](symbols-0899.md#sym-898674)

<a id="sym-898747"></a>

## FWebRemoteControlModule::UnregisterWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 55 · prototype

```
void FWebRemoteControlModule::UnregisterWebsocketRoute(const FRemoteControlWebsocketRoute & Route)
```

[Разбор связанной реализации](symbols-0899.md#sym-898675)

<a id="sym-898748"></a>

## FWebRemoteControlModule::SendWebsocketMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 56 · prototype

```
void FWebRemoteControlModule::SendWebsocketMessage(const FGuid & InTargetClientId,const TArray<uint8> & InUTF8Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898676)

<a id="sym-898749"></a>

## FWebRemoteControlModule::SetExternalRemoteWebSocketLoggerConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 57 · prototype

```
void FWebRemoteControlModule::SetExternalRemoteWebSocketLoggerConnection(TSharedPtr<class INetworkingWebSocket> WebSocketLoggerConnection)
```

[Разбор связанной реализации](symbols-0899.md#sym-898681)

<a id="sym-898750"></a>

## FWebRemoteControlModule::RegisterRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 64 · prototype

```
void FWebRemoteControlModule::RegisterRoute(const FRemoteControlRoute & Route)
```

[Разбор связанной реализации](symbols-0899.md#sym-898672)

Комментарий исходника

```
Register a route to the API.
@param Route The route to register.
```

<a id="sym-898751"></a>

## FWebRemoteControlModule::UnregisterRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 70 · prototype

```
void FWebRemoteControlModule::UnregisterRoute(const FRemoteControlRoute & Route)
```

[Разбор связанной реализации](symbols-0899.md#sym-898673)

Комментарий исходника

```
Unregister a route to the API.
@param Route The route to unregister.
```

<a id="sym-898752"></a>

## FWebRemoteControlModule::StartHttpServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 75 · prototype

```
void FWebRemoteControlModule::StartHttpServer()
```

[Разбор связанной реализации](symbols-0899.md#sym-898677)

Комментарий исходника

```
Start the web control server
```

<a id="sym-898753"></a>

## FWebRemoteControlModule::StopHttpServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 80 · prototype

```
void FWebRemoteControlModule::StopHttpServer()
```

[Разбор связанной реализации](symbols-0899.md#sym-898678)

Комментарий исходника

```
Stop the web control server.
```

<a id="sym-898754"></a>

## FWebRemoteControlModule::StartWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 85 · prototype

```
void FWebRemoteControlModule::StartWebSocketServer()
```

[Разбор связанной реализации](symbols-0899.md#sym-898679)

Комментарий исходника

```
Start the web control websocket server.
```

<a id="sym-898755"></a>

## FWebRemoteControlModule::StopWebSocketServer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 90 · prototype

```
void FWebRemoteControlModule::StopWebSocketServer()
```

[Разбор связанной реализации](symbols-0899.md#sym-898680)

Комментарий исходника

```
Stop the web control websocket server.
```

<a id="sym-898756"></a>

## FWebRemoteControlModule::StartRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 94 · prototype

```
void FWebRemoteControlModule::StartRoute(const FRemoteControlRoute & Route)
```

[Разбор связанной реализации](symbols-0899.md#sym-898682)

Комментарий исходника

```
Bind the route in the http router and add it to the list of active routes.
```

<a id="sym-898757"></a>

## FWebRemoteControlModule::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 97 · prototype

```
void FWebRemoteControlModule::RegisterRoutes()
```

[Разбор связанной реализации](symbols-0899.md#sym-898683)

Комментарий исходника

```
Register HTTP and Websocket routes.
```

<a id="sym-898758"></a>

## FWebRemoteControlModule::RegisterConsoleCommands

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 100 · prototype

```
void FWebRemoteControlModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0899.md#sym-898684)

Комментарий исходника

```
Register console commands.
```

<a id="sym-898759"></a>

## FWebRemoteControlModule::UnregisterConsoleCommands

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 103 · prototype

```
void FWebRemoteControlModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0899.md#sym-898685)

Комментарий исходника

```
Unregister console commands.
```

<a id="sym-898760"></a>

## FWebRemoteControlModule::HandleInfoRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 106 · prototype

```
bool FWebRemoteControlModule::HandleInfoRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898686)

Комментарий исходника

```
~ Route handlers
```

<a id="sym-898761"></a>

## FWebRemoteControlModule::HandleBatchRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 107 · prototype

```
bool FWebRemoteControlModule::HandleBatchRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898687)

<a id="sym-898762"></a>

## FWebRemoteControlModule::HandleOptionsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 108 · prototype

```
bool FWebRemoteControlModule::HandleOptionsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898688)

<a id="sym-898763"></a>

## FWebRemoteControlModule::HandleObjectCallRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 109 · prototype

```
bool FWebRemoteControlModule::HandleObjectCallRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898689)

<a id="sym-898764"></a>

## FWebRemoteControlModule::HandleObjectPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 110 · prototype

```
bool FWebRemoteControlModule::HandleObjectPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898690)

<a id="sym-898765"></a>

## FWebRemoteControlModule::HandleObjectPropertyAppendRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 111 · prototype

```
bool FWebRemoteControlModule::HandleObjectPropertyAppendRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898691)

<a id="sym-898766"></a>

## FWebRemoteControlModule::HandleObjectPropertyInsertRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 112 · prototype

```
bool FWebRemoteControlModule::HandleObjectPropertyInsertRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898692)

<a id="sym-898767"></a>

## FWebRemoteControlModule::HandleObjectPropertyRemoveRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 113 · prototype

```
bool FWebRemoteControlModule::HandleObjectPropertyRemoveRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898693)

<a id="sym-898768"></a>

## FWebRemoteControlModule::HandlePresetCallFunctionRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 114 · prototype

```
bool FWebRemoteControlModule::HandlePresetCallFunctionRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898694)

<a id="sym-898769"></a>

## FWebRemoteControlModule::HandlePresetSetPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 115 · prototype

```
bool FWebRemoteControlModule::HandlePresetSetPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898696)

<a id="sym-898770"></a>

## FWebRemoteControlModule::HandlePresetGetPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 116 · prototype

```
bool FWebRemoteControlModule::HandlePresetGetPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898697)

<a id="sym-898771"></a>

## FWebRemoteControlModule::HandlePresetExposePropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 117 · prototype

```
bool FWebRemoteControlModule::HandlePresetExposePropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898698)

<a id="sym-898772"></a>

## FWebRemoteControlModule::HandlePresetUnexposePropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 118 · prototype

```
bool FWebRemoteControlModule::HandlePresetUnexposePropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898699)

<a id="sym-898773"></a>

## FWebRemoteControlModule::HandlePresetGetExposedActorPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 119 · prototype

```
bool FWebRemoteControlModule::HandlePresetGetExposedActorPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898700)

<a id="sym-898774"></a>

## FWebRemoteControlModule::HandlePresetGetExposedActorPropertiesRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 120 · prototype

```
bool FWebRemoteControlModule::HandlePresetGetExposedActorPropertiesRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898701)

<a id="sym-898775"></a>

## FWebRemoteControlModule::HandlePresetSetExposedActorPropertyRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 121 · prototype

```
bool FWebRemoteControlModule::HandlePresetSetExposedActorPropertyRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898702)

<a id="sym-898776"></a>

## FWebRemoteControlModule::HandleGetPresetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 122 · prototype

```
bool FWebRemoteControlModule::HandleGetPresetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898703)

<a id="sym-898777"></a>

## FWebRemoteControlModule::HandleGetPresetsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 123 · prototype

```
bool FWebRemoteControlModule::HandleGetPresetsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898704)

<a id="sym-898778"></a>

## FWebRemoteControlModule::HandleDescribeObjectRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 124 · prototype

```
bool FWebRemoteControlModule::HandleDescribeObjectRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898705)

<a id="sym-898779"></a>

## FWebRemoteControlModule::HandleSearchActorRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 125 · prototype

```
bool FWebRemoteControlModule::HandleSearchActorRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898707)

<a id="sym-898780"></a>

## FWebRemoteControlModule::HandleSearchAssetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 126 · prototype

```
bool FWebRemoteControlModule::HandleSearchAssetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898708)

<a id="sym-898781"></a>

## FWebRemoteControlModule::HandleGetMetadataRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 127 · prototype

```
bool FWebRemoteControlModule::HandleGetMetadataRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898709)

<a id="sym-898782"></a>

## FWebRemoteControlModule::HandleMetadataFieldOperationsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 128 · prototype

```
bool FWebRemoteControlModule::HandleMetadataFieldOperationsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898710)

<a id="sym-898783"></a>

## FWebRemoteControlModule::HandleSearchObjectRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 129 · prototype

```
bool FWebRemoteControlModule::HandleSearchObjectRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898711)

<a id="sym-898784"></a>

## FWebRemoteControlModule::HandleEntityMetadataOperationsRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 130 · prototype

```
bool FWebRemoteControlModule::HandleEntityMetadataOperationsRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898712)

<a id="sym-898785"></a>

## FWebRemoteControlModule::HandleEntitySetLabelRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 131 · prototype

```
bool FWebRemoteControlModule::HandleEntitySetLabelRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898713)

<a id="sym-898786"></a>

## FWebRemoteControlModule::HandlePassphraseRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 132 · prototype

```
bool FWebRemoteControlModule::HandlePassphraseRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898706)

<a id="sym-898787"></a>

## FWebRemoteControlModule::HandleCreateTransientPresetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 133 · prototype

```
bool FWebRemoteControlModule::HandleCreateTransientPresetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898714)

<a id="sym-898788"></a>

## FWebRemoteControlModule::HandleDeleteTransientPresetRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 134 · prototype

```
bool FWebRemoteControlModule::HandleDeleteTransientPresetRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898715)

<a id="sym-898789"></a>

## FWebRemoteControlModule::HandlePresetSetControllerRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 135 · prototype

```
bool FWebRemoteControlModule::HandlePresetSetControllerRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898716)

<a id="sym-898790"></a>

## FWebRemoteControlModule::HandlePresetGetControllerRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 136 · prototype

```
bool FWebRemoteControlModule::HandlePresetGetControllerRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898717)

<a id="sym-898791"></a>

## FWebRemoteControlModule::HandleWebSocketHttpMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 139 · prototype

```
void FWebRemoteControlModule::HandleWebSocketHttpMessage(const struct FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898718)

Комментарий исходника

```
~ Websocket route handlers
```

<a id="sym-898792"></a>

## FWebRemoteControlModule::HandleWebSocketBatchMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 140 · prototype

```
void FWebRemoteControlModule::HandleWebSocketBatchMessage(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898719)

<a id="sym-898793"></a>

## FWebRemoteControlModule::InvokeWrappedRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 142 · prototype

```
void FWebRemoteControlModule::InvokeWrappedRequest(const struct FRCRequestWrapper & Wrapper,FMemoryWriter & OutUTF8PayloadWriter,const FHttpServerRequest * TemplateRequest=nullptr)
```

[Разбор связанной реализации](symbols-0899.md#sym-898720)

<a id="sym-898794"></a>

## FWebRemoteControlModule::RegisterDefaultPreprocessors

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 145 · prototype

```
void FWebRemoteControlModule::RegisterDefaultPreprocessors()
```

[Разбор связанной реализации](symbols-0899.md#sym-898722)

Комментарий исходника

```
Register the default request preprocessors used by Web RC in the HttpRouter.
```

<a id="sym-898795"></a>

## FWebRemoteControlModule::UnregisterAllPreprocessors

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 146 · prototype

```
void FWebRemoteControlModule::UnregisterAllPreprocessors()
```

[Разбор связанной реализации](symbols-0899.md#sym-898726)

<a id="sym-898796"></a>

## FWebRemoteControlModule::RegisterExternalPreprocesors

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 149 · prototype

```
void FWebRemoteControlModule::RegisterExternalPreprocesors()
```

[Разбор связанной реализации](symbols-0899.md#sym-898727)

Комментарий исходника

```
Register the external request preprocessors that were added using RegisterRequestPreprocessor in the HttpRouter.
```

<a id="sym-898797"></a>

## FWebRemoteControlModule::RegisterSettings

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 153 · prototype

```
void FWebRemoteControlModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0899.md#sym-898728)

Комментарий исходника

```
~ Settings
```

<a id="sym-898798"></a>

## FWebRemoteControlModule::UnregisterSettings

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 154 · prototype

```
void FWebRemoteControlModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0899.md#sym-898729)

<a id="sym-898799"></a>

## FWebRemoteControlModule::OnSettingsModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 155 · prototype

```
void FWebRemoteControlModule::OnSettingsModified(UObject * Settings,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0899.md#sym-898730)

<a id="sym-898800"></a>

## FWebRemoteControlModule::LogRequestExternally

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControl.h, строка 158 · prototype

```
void FWebRemoteControlModule::LogRequestExternally(int32 RequestId,const TCHAR * Stage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898731)

<a id="sym-898801"></a>

## FWebRemoteControlEditorRoutes::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 37 · function

```
void FWebRemoteControlEditorRoutes::RegisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

AST · строки 37–60

```
39 Если (IConsoleManager::Get().FindConsoleVariable(TEXT("WebControl.EnableExperimentalRoutes"))->GetBool())
41   Объявляет — static const FName ModuleName = "WebRemoteControl";
43   Вызывает WebRemoteControl->RegisterRoute(Routes.Emplace_GetRef( TEXT("Create a connection until an event is triggered."), FHttpPath(TEXT("/remote/object/event")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlEditorRoutes::HandleObjectEventRoute) ))
50   Вызывает EventDispatchers.AddDefaulted((int32)ERemoteControlEvent::EventCount)
54 Вызывает WebRemoteControl->RegisterRoute(Routes.Emplace_GetRef( TEXT("Get an object's thumbnail"), FHttpPath(TEXT("/remote/object/thumbnail")), EHttpServerRequestVerbs::VERB_PUT, FHttpRequestHandler::CreateRaw(this, &FWebRemoteControlEditorRoutes::HandleGetThumbnailRoute) ))
```

<a id="sym-898802"></a>

## FWebRemoteControlEditorRoutes::UnregisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 62 · function

```
void FWebRemoteControlEditorRoutes::UnregisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

AST · строки 62–68

```
64 Перебор — for (const FRemoteControlRoute& Route : Routes)
66   Вызывает WebRemoteControl->UnregisterRoute(Route)
```

<a id="sym-898803"></a>

## FWebRemoteControlEditorRoutes::HandleObjectEventRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 70 · function

```
bool FWebRemoteControlEditorRoutes::HandleObjectEventRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 70–86

```
72 Если (!WebRemoteControlInternalUtils::ValidateContentType(Request, TEXT("application/json"), OnComplete))
74   Возвращает true
77 Объявляет — FRemoteControlObjectEventHookRequest EventRequest;
78 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, EventRequest))
80   Возвращает true
84 Вызывает AddPendingEvent(MoveTemp(EventRequest), WebRemoteControlInternalUtils::CreateHttpResponse(), OnComplete)
85 Возвращает true
```

<a id="sym-898804"></a>

## FWebRemoteControlEditorRoutes::HandleGetThumbnailRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 88 · function

```
bool FWebRemoteControlEditorRoutes::HandleGetThumbnailRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 88–184

```
90 Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
91 Объявляет — FGetObjectThumbnailRequest GetThumbnailRequest;
92 Если (!WebRemoteControlInternalUtils::DeserializeRequest(Request, &OnComplete, GetThumbnailRequest))
94   Возвращает true
97 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
98 Объявляет — FARFilter Filter;
99 Вызывает Filter.SoftObjectPaths.Add(GetThumbnailRequest.ObjectPath)
101 Объявляет — TArray<FAssetData> Assets;
102 Вызывает AssetRegistryModule.Get().GetAssets(Filter, Assets)
104 Если (!Assets.Num())
107   Объявляет — int32 Index = INDEX_NONE;
108   Объявляет — FStringView ModifiedName = FStringView(GetThumbnailRequest.ObjectPath);
111   Если (GetThumbnailRequest.ObjectPath.FindLastChar(TEXT('.'), Index))
113     Вызывает ModifiedName.LeftInline(Index)
116   Если (GetThumbnailRequest.ObjectPath.FindLastChar(TEXT('/'), Index))
119     Объявляет — FStringView LastSegment = ModifiedName.RightChop(Index + 1);
120     Объявляет — TStringBuilder<64> Builder;
121     Вызывает Builder.Append(ModifiedName)
122     Вызывает Builder.Append(TEXT("."))
123     Вызывает Builder.Append(LastSegment)
125     Объявляет — FARFilter FallbackFilter;
126     Вызывает FallbackFilter.SoftObjectPaths.Add(FSoftObjectPath(Builder.ToView()))
127     Вызывает AssetRegistryModule.Get().GetAssets(FallbackFilter, Assets)
131 Если (Assets.Num())
133   Объявляет — const FAssetData& AssetData = Assets[0];
134   Объявляет — FName ObjectFullName = FName(*AssetData.GetFullName());
135   Объявляет — FThumbnailMap ThumbnailMap;
137   Если (ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ ObjectFullName }, ThumbnailMap))
139     Если (FObjectThumbnail* Thumbnail = ThumbnailMap.Find(ObjectFullName))
141       Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
142       Объявляет — EImageFormat Format = ImageWrapperModule.DetectImageFormat((void*)Thumbnail->AccessCompressedImageData().GetData(), Thumbnail->AccessCompressedImageData().Num());
144       Если (Format == EImageFormat::PNG || Format == EImageFormat::JPEG)
147         Вызывает WebRemoteControlInternalUtils::AddContentTypeHeaders(Response.Get(), Format == EImageFormat::PNG ? TEXT("image/png") : TEXT("image/jpeg"))
148         Объявляет — TSharedPtr<IImageWrapper> Wrapper = ImageWrapperModule.CreateImageWrapper(Format);
150         Вызывает Wrapper->SetRaw(Thumbnail->GetUncompressedImageData().GetData(), Thumbnail->GetUncompressedImageData().Num(), Thumbnail->GetImageWidth(), Thumbnail->GetImageHeight(), ERGBFormat::BGRA, 8)
151         Если (Wrapper)
153           Записывает в Response->Body значение Wrapper->GetCompressed()
154           Записывает в Response->Code значение EHttpServerResponseCodes::Ok
160   Если (!Response->Body.Num())
162     Если (const FSlateBrush* ThumbnailBrush = FClassIconFinder::FindThumbnailForClass(AssetData.GetClass()))
164       Объявляет — const FString ResourceName = ThumbnailBrush->GetResourceName().ToString().ToLower();
165       Объявляет — const FString MimeType = FGenericPlatformHttp::GetMimeType(ResourceName);
167       Если (MimeType.StartsWith(TEXT("image/")) && FFileHelper::LoadFileToArray(Response->Body, *ResourceName))
169         Вызывает WebRemoteControlInternalUtils::AddContentTypeHeaders(Response.Get(), MimeType)
170         Записывает в Response->Code значение EHttpServerResponseCodes::Ok
176 Если (!Response->Body.Num())
178   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(FString::Printf(TEXT("Could not load thumbnail for object %s"), *GetThumbnailRequest.ObjectPath), Response->Body)
179   Записывает в Response->Code значение EHttpServerResponseCodes::NotFound
182 Вызывает OnComplete(MoveTemp(Response))
183 Возвращает true
```

<a id="sym-898805"></a>

## FWebRemoteControlEditorRoutes::AddPendingEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 186 · function

```
void FWebRemoteControlEditorRoutes::AddPendingEvent(FRemoteControlObjectEventHookRequest InRequest,TUniquePtr<FHttpServerResponse> InResponse,FHttpResultCallback OnComplete)
```

AST · строки 186–205

```
188 Объявляет — FRCObjectReference ObjectRef;
189 Объявляет — FString ErrorText;
190 Если (IRemoteControlModule::Get().ResolveObject(ERCAccess::READ_ACCESS, InRequest.ObjectPath, InRequest.PropertyName, ObjectRef, &ErrorText))
192   Объявляет — FRemoteEventDispatcher& EventDispatcher = EventDispatchers[(int32)InRequest.EventType];
193   Если (!EventDispatcher.IsValid())
195     Вызывает EventDispatcher.Initialize(InRequest.EventType)
197   Вызывает EventDispatcher.PendingEvents.Emplace(MoveTemp(ObjectRef), MoveTemp(InResponse), MoveTemp(OnComplete))
199 Иначе
201   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(ErrorText, InResponse->Body)
202   Записывает в InResponse->Code значение EHttpServerResponseCodes::BadRequest
203   Вызывает OnComplete(MoveTemp(InResponse))
```

<a id="sym-898806"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 207 · function

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize(ERemoteControlEvent Type)
```

Границы Ctags · строки 207–236

```
209 Вызывает Reset()
210 Записывает в DispatcherType значение Type
211 Выбор ветви — switch (DispatcherType)
213   Ветка ERemoteControlEvent::PreObjectPropertyChanged
214     Записывает в DelegateHandle значение FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddLambda([this](UObject* InObject, const FEditPropertyChain& PropChain) { if (PropChain.GetActiveNode() && PropChain.GetActiveNode()->GetValue()) { Dispatch(InObject, PropChain.GetActiveNode()->GetValue()); } })
222     Выходит из ближайшего цикла или switch — break;
223   Ветка ERemoteControlEvent::ObjectPropertyChanged
224     Записывает в DelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddLambda([this](UObject* InObject, const FPropertyChangedEvent& PropEvent) { if (PropEvent.MemberProperty) { Dispatch(InObject, PropEvent.MemberProperty); } })
232     Выходит из ближайшего цикла или switch — break;
233   Ветка default
234     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-898807"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize::__anona14ed9f80102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 215 · function

```
FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize::__anona14ed9f80102(UObject* InObject, const FEditPropertyChain& PropChain)
```

Лямбда AST · строки 215–221

```
214 Захват лямбды — [this]
216 Если (PropChain.GetActiveNode() && PropChain.GetActiveNode()->GetValue())
218   Вызывает Dispatch(InObject, PropChain.GetActiveNode()->GetValue())
```

<a id="sym-898808"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize::__anona14ed9f80202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 225 · function

```
FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize::__anona14ed9f80202(UObject* InObject, const FPropertyChangedEvent& PropEvent)
```

Лямбда AST · строки 225–231

```
224 Захват лямбды — [this]
226 Если (PropEvent.MemberProperty)
228   Вызывает Dispatch(InObject, PropEvent.MemberProperty)
```

<a id="sym-898809"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Reset

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 238 · function

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Reset()
```

Границы Ctags · строки 238–256

```
240 Если (DelegateHandle.IsValid())
242   Выбор ветви — switch (DispatcherType)
244     Ветка ERemoteControlEvent::PreObjectPropertyChanged
245       Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Remove(DelegateHandle)
246       Выходит из ближайшего цикла или switch — break;
247     Ветка ERemoteControlEvent::ObjectPropertyChanged
248       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(DelegateHandle)
249       Выходит из ближайшего цикла или switch — break;
250     Ветка default
251       Вызывает UE_LOGF(LogRemoteControl, Fatal, "Unsupported remote event hook.")
252       Выходит из ближайшего цикла или switch — break;
254   Вызывает DelegateHandle.Reset()
```

<a id="sym-898810"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Dispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 258 · function

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Dispatch(UObject * InObject,FProperty * InProperty)
```

Границы Ctags · строки 258–272

```
260 Цикл — for (auto It = PendingEvents.CreateIterator(); It; ++It)
262   Если (It->ObjectRef.Object == InObject && It->ObjectRef.Property == InProperty)
264     Вызывает SendResponse(*It)
265     Вызывает It.RemoveCurrent()
268 Если (PendingEvents.Num() == 0)
270   Вызывает Reset()
```

<a id="sym-898811"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::SendResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.cpp, строка 274 · function

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::SendResponse(FRemoteEventHook & EventHook)
```

Границы Ctags · строки 274–291

```
276 Объявляет — TArray<uint8> WorkingBuffer;
277 Объявляет — FMemoryWriter Writer(WorkingBuffer);
278 Объявляет — FJsonStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
280 Если (IRemoteControlModule::Get().GetObjectProperties(EventHook.ObjectRef, SerializerBackend))
282   Записывает в EventHook.Response->Code значение EHttpServerResponseCodes::Ok
283   Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, EventHook.Response->Body)
285 Иначе
287   Записывает в EventHook.Response->Code значение EHttpServerResponseCodes::NoContent
290 Вызывает EventHook.CompleteCallback(MoveTemp(EventHook.Response))
```

<a id="sym-898812"></a>

## FWebRemoteControlEditorRoutes::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 25 · prototype

```
void FWebRemoteControlEditorRoutes::RegisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

[Разбор связанной реализации](symbols-0899.md#sym-898801)

Комментарий исходника

```
Register the editor routes to the web remote control module.
```

<a id="sym-898813"></a>

## FWebRemoteControlEditorRoutes::UnregisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 28 · prototype

```
void FWebRemoteControlEditorRoutes::UnregisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

[Разбор связанной реализации](symbols-0899.md#sym-898802)

Комментарий исходника

```
Unregister the editor routes from the module
```

<a id="sym-898814"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventHook::FRemoteEventHook

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 34 · function

```
FWebRemoteControlEditorRoutes::FRemoteEventHook::FRemoteEventHook(FRCObjectReference InObjectRef,TUniquePtr<FHttpServerResponse> InResponse,FHttpResultCallback InCompleteCallback)
```

AST · строки 34–38

```
35 Инициализирует — : ObjectRef(MoveTemp(InObjectRef)) , Response(MoveTemp(InResponse)) , CompleteCallback(MoveTemp(InCompleteCallback))
38 Пустое тело функции.
```

<a id="sym-898815"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::FRemoteEventDispatcher

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 48 · function

```
FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::FRemoteEventDispatcher()
```

AST · строки 48–50

```
49 Инициализирует — : DispatcherType(ERemoteControlEvent::EventCount)
50 Пустое тело функции.
```

<a id="sym-898816"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::~FRemoteEventDispatcher

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 52 · function

```
FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::~FRemoteEventDispatcher()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Reset()
```

<a id="sym-898817"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::IsValid

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 57 · function

```
bool FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::IsValid() const
```

Возвращает результат DelegateHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает DelegateHandle.IsValid()
```

<a id="sym-898818"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 62 · prototype

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Initialize(ERemoteControlEvent Type)
```

[Разбор связанной реализации](symbols-0899.md#sym-898806)

<a id="sym-898819"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Reset

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 64 · prototype

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Reset()
```

[Разбор связанной реализации](symbols-0899.md#sym-898809)

<a id="sym-898820"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Dispatch

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 66 · prototype

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::Dispatch(UObject * InObject,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0899.md#sym-898810)

<a id="sym-898821"></a>

## FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::SendResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 68 · prototype

```
void FWebRemoteControlEditorRoutes::FRemoteEventDispatcher::SendResponse(FRemoteEventHook & EventHook)
```

[Разбор связанной реализации](symbols-0899.md#sym-898811)

<a id="sym-898822"></a>

## FWebRemoteControlEditorRoutes::AddPendingEvent

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 76 · prototype

```
void FWebRemoteControlEditorRoutes::AddPendingEvent(FRemoteControlObjectEventHookRequest InRequest,TUniquePtr<FHttpServerResponse> InResponse,FHttpResultCallback OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898805)

Комментарий исходника

```
Create an event dispatcher that waits until a desired event occurs before returning an http response.
```

<a id="sym-898823"></a>

## FWebRemoteControlEditorRoutes::HandleObjectEventRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 79 · prototype

```
bool FWebRemoteControlEditorRoutes::HandleObjectEventRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898803)

Комментарий исходника

```
Route handlers
```

<a id="sym-898824"></a>

## FWebRemoteControlEditorRoutes::HandleGetThumbnailRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 80 · prototype

```
bool FWebRemoteControlEditorRoutes::HandleGetThumbnailRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0899.md#sym-898804)

<a id="sym-898825"></a>

## FWebRemoteControlEditorRoutes::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 92 · function

```
void FWebRemoteControlEditorRoutes::RegisterRoutes(FWebRemoteControlModule *)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-898826"></a>

## FWebRemoteControlEditorRoutes::UnregisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlEditorRoutes.h, строка 93 · function

```
void FWebRemoteControlEditorRoutes::UnregisterRoutes(FWebRemoteControlModule *)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-898827"></a>

## FWebRemoteControlExternalLogger::FWebRemoteControlExternalLogger

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.cpp, строка 9 · function

```
FWebRemoteControlExternalLogger::FWebRemoteControlExternalLogger(TSharedPtr<INetworkingWebSocket> WebSocketConnectionIn)
```

AST · строки 9–21

```
9 Инициализирует — : WebSocketConnection(WebSocketConnectionIn)
12 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FWebRemoteControlExternalLogger::OnTick))
14 Объявляет — FWebSocketInfoCallBack ConnectedCallback;
15 Вызывает ConnectedCallback.BindRaw(this, &FWebRemoteControlExternalLogger::OnConnected)
16 Вызывает WebSocketConnection->SetConnectedCallBack(ConnectedCallback)
18 Объявляет — FWebSocketInfoCallBack ClosedCallback;
19 Вызывает ClosedCallback.BindRaw(this, &FWebRemoteControlExternalLogger::OnClosed)
20 Вызывает WebSocketConnection->SetSocketClosedCallBack(ClosedCallback)
```

<a id="sym-898828"></a>

## FWebRemoteControlExternalLogger::~FWebRemoteControlExternalLogger

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.cpp, строка 23 · function

```
FWebRemoteControlExternalLogger::~FWebRemoteControlExternalLogger()
```

AST · строки 23–27

```
25 Вызывает FTSTicker::RemoveTicker(TickerHandle)
26 Вызывает TickerHandle.Reset()
```

<a id="sym-898829"></a>

## FWebRemoteControlExternalLogger::Log

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.cpp, строка 29 · function

```
void FWebRemoteControlExternalLogger::Log(int32 RequestId,const TCHAR * Stage)
```

AST · строки 29–39

```
31 Если (IsConnected)
33   Объявляет — const FString Json = FString::Printf(TEXT("{\"RequestId\":%d,\"Frame\":%d,\"UETime\":%f,\"Stage\":\"%s\"}"), RequestId, GFrameNumber, FPlatformTime::Seconds(), Stage);
35   Объявляет — TArray<uint8> Buffer;
36   Вызывает WebRemoteControlUtils::ConvertToUTF8(Json, Buffer)
37   Вызывает WebSocketConnection->Send(Buffer.GetData(), Buffer.Num(), false)
```

<a id="sym-898830"></a>

## FWebRemoteControlExternalLogger::OnTick

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.cpp, строка 41 · function

```
bool FWebRemoteControlExternalLogger::OnTick(float DeltaSeconds)
```

AST · строки 41–45

```
43 Вызывает WebSocketConnection->Tick()
44 Возвращает true
```

<a id="sym-898831"></a>

## FWebRemoteControlExternalLogger::OnConnected

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.cpp, строка 47 · function

```
void FWebRemoteControlExternalLogger::OnConnected()
```

Выполняет присваивание IsConnected из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в IsConnected значение true
```

<a id="sym-898832"></a>

## FWebRemoteControlExternalLogger::OnClosed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.cpp, строка 52 · function

```
void FWebRemoteControlExternalLogger::OnClosed()
```

Выполняет присваивание IsConnected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в IsConnected значение false
```

<a id="sym-898833"></a>

## FWebRemoteControlExternalLogger::FWebRemoteControlExternalLogger

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.h, строка 12 · prototype

```
FWebRemoteControlExternalLogger::FWebRemoteControlExternalLogger(TSharedPtr<class INetworkingWebSocket> WebSocketConnection)
```

[Разбор связанной реализации](symbols-0899.md#sym-898827)

<a id="sym-898834"></a>

## FWebRemoteControlExternalLogger::~FWebRemoteControlExternalLogger

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.h, строка 13 · prototype

```
FWebRemoteControlExternalLogger::~FWebRemoteControlExternalLogger()
```

[Разбор связанной реализации](symbols-0899.md#sym-898828)

<a id="sym-898835"></a>

## FWebRemoteControlExternalLogger::Log

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.h, строка 15 · prototype

```
void FWebRemoteControlExternalLogger::Log(int32 RequestId,const TCHAR * Stage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898829)

<a id="sym-898836"></a>

## FWebRemoteControlExternalLogger::OnTick

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.h, строка 18 · prototype

```
bool FWebRemoteControlExternalLogger::OnTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0899.md#sym-898830)

<a id="sym-898837"></a>

## FWebRemoteControlExternalLogger::OnConnected

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.h, строка 19 · prototype

```
void FWebRemoteControlExternalLogger::OnConnected()
```

[Разбор связанной реализации](symbols-0899.md#sym-898831)

<a id="sym-898838"></a>

## FWebRemoteControlExternalLogger::OnClosed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlExternalLogger.h, строка 20 · prototype

```
void FWebRemoteControlExternalLogger::OnClosed()
```

[Разбор связанной реализации](symbols-0899.md#sym-898832)

<a id="sym-898839"></a>

## RemotePayloadSerializer::ReplaceFirstOccurence

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 27 · function

```
void RemotePayloadSerializer::ReplaceFirstOccurence(TConstArrayView<uint8> InPayload,const FString & From,const FString & To,TArray<uint8> & OutModifiedPayload)
```

AST · строки 27–40

```
29 Если (TCHAR* PropValuePtr = FCString::Stristr((TCHAR*)InPayload.GetData(), *From))
31   Вызывает OutModifiedPayload.Reserve(InPayload.Num() + (To.Len() - (From.Len()) * sizeof(TCHAR)))
33   Объявляет — int32 StartIndex = UE_PTRDIFF_TO_INT32(PropValuePtr - (TCHAR*)InPayload.GetData()) * sizeof(TCHAR);
34   Объявляет — int32 EndIndex = StartIndex + From.Len() * sizeof(TCHAR);
35   Объявляет — TConstArrayView<uint8> RestOfPayload = InPayload.Slice(EndIndex, InPayload.Num() - EndIndex);
36   Вызывает OutModifiedPayload.Append(InPayload.GetData(), StartIndex)
37   Вызывает OutModifiedPayload.Append((uint8*)*To, To.Len() * sizeof(TCHAR))
38   Вызывает OutModifiedPayload.Append(RestOfPayload.GetData(), RestOfPayload.Num())
```

<a id="sym-898840"></a>

## RemotePayloadSerializer::ParseHttpVerb

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 42 · function

```
EHttpServerRequestVerbs RemotePayloadSerializer::ParseHttpVerb(FName InVerb)
```

AST · строки 42–72

```
44 Если (InVerb == NAME_Get)
46   Возвращает EHttpServerRequestVerbs::VERB_GET
48 Иначе
48   Если (InVerb == NAME_Post)
50     Возвращает EHttpServerRequestVerbs::VERB_POST
52   Иначе
52     Если (InVerb == NAME_Put)
54       Возвращает EHttpServerRequestVerbs::VERB_PUT
56     Иначе
56       Если (InVerb == NAME_Patch)
58         Возвращает EHttpServerRequestVerbs::VERB_PATCH
60       Иначе
60         Если (InVerb == NAME_Delete)
62           Возвращает EHttpServerRequestVerbs::VERB_DELETE
64         Иначе
64           Если (InVerb == NAME_Options)
66             Возвращает EHttpServerRequestVerbs::VERB_OPTIONS
68           Иначе
70             Возвращает EHttpServerRequestVerbs::VERB_NONE
```

<a id="sym-898841"></a>

## RemotePayloadSerializer::UnwrapHttpRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 74 · function

```
TSharedRef<FHttpServerRequest> RemotePayloadSerializer::UnwrapHttpRequest(const FRCRequestWrapper & Wrapper,const FHttpServerRequest * TemplateRequest)
```

AST · строки 74–125

```
76 Объявляет — TSharedRef<FHttpServerRequest> WrappedHttpRequest = MakeShared<FHttpServerRequest>();
77 Если (TemplateRequest)
79   Записывает в WrappedHttpRequest->HttpVersion значение TemplateRequest->HttpVersion
80   Записывает в WrappedHttpRequest->Headers значение TemplateRequest->Headers
82 Иначе
85   Записывает в WrappedHttpRequest->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
86   Вызывает WrappedHttpRequest->Headers.Add(TEXT("Content-Type"), { TEXT("application/json") })
89 Вызывает WebRemoteControlInternalUtils::AddWrappedRequestHeader(*WrappedHttpRequest)
90 Записывает в WrappedHttpRequest->Verb значение ParseHttpVerb(Wrapper.Verb)
91 Записывает в WrappedHttpRequest->Body значение Wrapper.TCHARBody
92 Вызывает WrappedHttpRequest->Headers.Add(WebRemoteControlInternalUtils::PassphraseHeader, { Wrapper.Passphrase })
95 Объявляет — int32 QueryParamsIndex = 0;
96 Если (Wrapper.URL.FindChar(TCHAR('?'), QueryParamsIndex))
98   Объявляет — FString PathWithoutParams = Wrapper.URL;
100   Объявляет — FString QueryParamsStr = PathWithoutParams.Mid(QueryParamsIndex + 1);
101   Вызывает PathWithoutParams.MidInline(0, QueryParamsIndex, EAllowShrinking::No)
104   Объявляет — TArray<FString> QueryParamPairs;
105   Вызывает QueryParamsStr.ParseIntoArray(QueryParamPairs, TEXT("&"), true)
106   Перебор — for (const FString& QueryParamPair : QueryParamPairs)
108     Объявляет — int32 Equalsindex = 0;
109     Если (QueryParamPair.FindChar(TCHAR('='), Equalsindex))
111       Объявляет — FString QueryParamKey = FPlatformHttp::UrlDecode(QueryParamPair.Mid(0, Equalsindex));
112       Объявляет — FString QueryParamValue = FPlatformHttp::UrlDecode(QueryParamPair.Mid(Equalsindex + 1));
113       Вызывает WrappedHttpRequest->QueryParams.Emplace(MoveTemp(QueryParamKey), MoveTemp(QueryParamValue))
117   Записывает в WrappedHttpRequest->RelativePath значение PathWithoutParams
119 Иначе
121   Записывает в WrappedHttpRequest->RelativePath значение Wrapper.URL
124 Возвращает WrappedHttpRequest
```

<a id="sym-898842"></a>

## RemotePayloadSerializer::SerializeWrappedCallResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 127 · function

```
void RemotePayloadSerializer::SerializeWrappedCallResponse(int32 RequestId,TUniquePtr<FHttpServerResponse> Response,FMemoryWriter & Writer)
```

AST · строки 127–159

```
129 Объявляет — FRCJsonStructSerializerBackend Backend(Writer, FRCJsonStructSerializerBackend::DefaultSerializerFlags);
130 Объявляет — const TSharedPtr<TJsonWriter<ANSICHAR>> JsonWriter = TJsonWriter<ANSICHAR>::Create(&Writer);
131 Объявляет — const TArray<FString>* ContentTypeHeaders = Response->Headers.Find(TEXT("Content-Type"));
132 Объявляет — const bool bIsBinaryData = ContentTypeHeaders && ContentTypeHeaders->ContainsByPredicate([](const FString& InHeader) { return InHeader.StartsWith(TEXT("image/"));});
134 Вызывает JsonWriter->WriteObjectStart()
135 Вызывает JsonWriter->WriteValue(TEXT("RequestId"), RequestId)
136 Вызывает JsonWriter->WriteValue(TEXT("ResponseCode"), static_cast<int32>(Response->Code))
137 Вызывает JsonWriter->WriteIdentifierPrefix(TEXT("ResponseBody"))
139 Если (Response->Body.Num())
141   Если (!bIsBinaryData)
143     Вызывает Writer.Serialize((void*)Response->Body.GetData(), Response->Body.Num())
145   Иначе
147     Объявляет — FString Base64String = FString::Printf(TEXT("\"%s\""), *FBase64::Encode(Response->Body));
148     Объявляет — TArray<uint8> WorkingBuffer;
149     Вызывает WebRemoteControlUtils::ConvertToUTF8(Base64String, WorkingBuffer)
150     Вызывает Writer.Serialize((void*)WorkingBuffer.GetData(), WorkingBuffer.Num())
153 Иначе
155   Вызывает JsonWriter->WriteNull()
158 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-898843"></a>

## RemotePayloadSerializer::SerializeWrappedCallResponse::__anona35c0f5d0102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 132 · function

```
RemotePayloadSerializer::SerializeWrappedCallResponse::__anona35c0f5d0102(const FString& InHeader)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — []
132 Возвращает InHeader.StartsWith(TEXT("image/"))
```

<a id="sym-898844"></a>

## RemotePayloadSerializer::DeserializeCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 161 · function

```
bool RemotePayloadSerializer::DeserializeCall(const FHttpServerRequest & InRequest,FRCCall & OutCall,const FHttpResultCallback & InCompleteCallback)
```

AST · строки 161–215

```
164 Объявляет — FRCCallRequest CallRequest;
165 Если (!WebRemoteControlInternalUtils::DeserializeRequest(InRequest, &InCompleteCallback, CallRequest))
167   Возвращает false
170 Объявляет — FString ErrorText;
171 Объявляет — bool bSuccess = true;
172 Если (IRemoteControlModule::Get().ResolveCall(CallRequest.ObjectPath, CallRequest.FunctionName, OutCall.CallRef, &ErrorText))
175   Записывает в OutCall.TransactionMode значение CallRequest.GenerateTransaction ? ERCTransactionMode::AUTOMATIC : ERCTransactionMode::NONE
176   Записывает в OutCall.ParamStruct значение FStructOnScope(OutCall.CallRef.Function.Get())
179   Объявляет — const FBlockDelimiters& ParametersDelimiters = CallRequest.GetStructParameters().FindChecked(FRCCallRequest::ParametersLabel());
180   Если (ParametersDelimiters.GetBlockSize() > 0 && CallRequest.TCHARBody.IsValidIndex(ParametersDelimiters.BlockStart) && CallRequest.TCHARBody.IsValidIndex(ParametersDelimiters.BlockEnd - 1))
184     Объявляет — FMemoryReader Reader(CallRequest.TCHARBody);
185     Вызывает Reader.Seek(ParametersDelimiters.BlockStart)
186     Вызывает Reader.SetLimitSize(ParametersDelimiters.BlockEnd)
188     Объявляет — FRCJsonStructDeserializerBackend Backend(Reader);
189     Если (!FStructDeserializer::Deserialize((void*)OutCall.ParamStruct.GetStructMemory(), *const_cast<UStruct*>(OutCall.ParamStruct.GetStruct()), Backend, FStructDeserializerPolicies()))
191       Записывает в ErrorText значение TEXT("Parameters object improperly formatted.")
192       Записывает в bSuccess значение false
196 Иначе
198   Записывает в bSuccess значение false
201 Записывает в bSuccess значение bSuccess && WebRemoteControlInternalUtils::ValidateFunctionCall(OutCall, &ErrorText)
203 Если (!bSuccess)
205   Объявляет — const FString FormattedMsg = FString::Printf(TEXT("Web Remote Call deserialization error: %s"), *ErrorText);
206   Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FormattedMsg)
207   Вызывает IRemoteControlModule::BroadcastError(FormattedMsg)
209   Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
210   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(ErrorText, Response->Body)
211   Вызывает InCompleteCallback(MoveTemp(Response))
214 Возвращает bSuccess
```

<a id="sym-898845"></a>

## RemotePayloadSerializer::SerializeCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 217 · function

```
bool RemotePayloadSerializer::SerializeCall(const FRCCall & InCall,TArray<uint8> & OutPayload,bool bOnlyReturn)
```

AST · строки 217–253

```
219 Объявляет — FMemoryWriter Writer(OutPayload);
220 Объявляет — TSharedPtr<TJsonWriter<PayloadCharType>> JsonWriter;
222 Если (!bOnlyReturn)
225   Записывает в JsonWriter значение TJsonWriter<PayloadCharType>::Create(&Writer)
227   Вызывает JsonWriter->WriteObjectStart()
228   Вызывает JsonWriter->WriteValue(TEXT("ObjectPath"), InCall.CallRef.Object->GetPathName())
229   Вызывает JsonWriter->WriteValue(TEXT("FunctionName"), InCall.CallRef.Function->GetFName().ToString())
230   Вызывает JsonWriter->WriteIdentifierPrefix(TEXT("Parameters"))
234 Объявляет — FRCJsonStructSerializerBackend Backend(Writer, FRCJsonStructSerializerBackend::DefaultSerializerFlags);
235 Объявляет — FStructSerializerPolicies Policies;
237 Если (bOnlyReturn)
239   Записывает в Policies.PropertyFilter значение [](const FProperty* CurrentProp, const FProperty* ParentProperty) -> bool { return CurrentProp->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm) || ParentProperty != nullptr; }
245 Вызывает FStructSerializer::Serialize((void*)InCall.ParamStruct.GetStructMemory(), *const_cast<UStruct*>(InCall.ParamStruct.GetStruct()), Backend, Policies)
247 Если (!bOnlyReturn)
249   Вызывает JsonWriter->WriteObjectEnd()
252 Возвращает true
```

<a id="sym-898846"></a>

## RemotePayloadSerializer::SerializeCall::__anona35c0f5d0202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 240 · function

```
bool RemotePayloadSerializer::SerializeCall::__anona35c0f5d0202(const FProperty* CurrentProp, const FProperty* ParentProperty)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — []
241 Возвращает CurrentProp->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm) || ParentProperty != nullptr
```

<a id="sym-898847"></a>

## RemotePayloadSerializer::DeserializeObjectRef

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 255 · function

```
bool RemotePayloadSerializer::DeserializeObjectRef(const FHttpServerRequest & InRequest,FRCObjectReference & OutObjectRef,FRCObjectRequest & OutDeserializedRequest,const FHttpResultCallback & InCompleteCallback)
```

AST · строки 255–281

```
257 Если (!WebRemoteControlInternalUtils::DeserializeRequest(InRequest, &InCompleteCallback, OutDeserializedRequest))
259   Возвращает false
262 Объявляет — FString ErrorText;
266 Вызывает IRemoteControlModule::Get().ResolveObject(OutDeserializedRequest.GetAccessValue(), OutDeserializedRequest.ObjectPath, OutDeserializedRequest.PropertyName, OutObjectRef, &ErrorText)
268 Если (!ErrorText.IsEmpty())
270   Объявляет — const FString FormattedMsg = FString::Printf(TEXT("Web Remote Object Access error: %s"), *ErrorText);
271   Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FormattedMsg)
272   Вызывает IRemoteControlModule::BroadcastError(FormattedMsg)
274   Объявляет — TUniquePtr<FHttpServerResponse> Response = WebRemoteControlInternalUtils::CreateHttpResponse();
275   Вызывает WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(ErrorText, Response->Body)
276   Вызывает InCompleteCallback(MoveTemp(Response))
277   Возвращает false
280 Возвращает true
```

<a id="sym-898848"></a>

## WebRemoteControlInternalUtils::CreateHttpResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 284 · function

```
TUniquePtr<FHttpServerResponse> WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes InResponseCode)
```

AST · строки 284–291

```
286 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
287 Вызывает AddCORSHeaders(Response.Get())
288 Вызывает AddContentTypeHeaders(Response.Get(), TEXT("application/json"))
289 Записывает в Response->Code значение InResponseCode
290 Возвращает Response
```

<a id="sym-898849"></a>

## WebRemoteControlInternalUtils::CreatedInvalidPassphraseResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 293 · function

```
TUniquePtr<FHttpServerResponse> WebRemoteControlInternalUtils::CreatedInvalidPassphraseResponse()
```

AST · строки 293–298

```
295 Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse(EHttpServerResponseCodes::Denied);
296 Вызывает CreateUTF8ErrorMessage(InvalidPassphraseError, Response->Body)
297 Возвращает Response
```

<a id="sym-898850"></a>

## WebRemoteControlInternalUtils::CreateUTF8ErrorMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 300 · function

```
void WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(const FString & InMessage,TArray<uint8> & OutUTF8Message)
```

AST · строки 300–303

```
302 Вызывает WebRemoteControlUtils::ConvertToUTF8(FString::Printf(TEXT("{ \"errorMessage\": \"%s\" }"), *InMessage), OutUTF8Message)
```

<a id="sym-898851"></a>

## WebRemoteControlInternalUtils::GetStructParametersDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 305 · function

```
bool WebRemoteControlInternalUtils::GetStructParametersDelimiters(TConstArrayView<uint8> InTCHARPayload,TMap<FString,FBlockDelimiters> & InOutStructParameters,FString * OutErrorText)
```

AST · строки 305–367

```
307 Операция — typedef WIDECHAR PayloadCharType;
308 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
309 Объявляет — TSharedRef<TJsonReader<PayloadCharType>> JsonReader = TJsonReader<PayloadCharType>::Create(&Reader);
311 Объявляет — EJsonNotation Notation;
313 Объявляет — FString ErrorText;
315 Вызывает JsonReader->ReadNext(Notation)
316 Если (Notation != EJsonNotation::ObjectStart)
318   Записывает в ErrorText значение TEXT("Expected json object.")
322 Цикл с условием — while (JsonReader->ReadNext(Notation) && ErrorText.IsEmpty())
324   Выбор ветви — switch (Notation)
327     Ветка EJsonNotation::ObjectStart
328     Ветка EJsonNotation::ArrayStart
329       Если (FBlockDelimiters* Delimiters = InOutStructParameters.Find(JsonReader->GetIdentifier()))
331         Записывает в Delimiters->BlockStart значение Reader.Tell() - sizeof(PayloadCharType)
333         Объявляет — auto Skip = [&JsonReader, &Notation]() { return Notation == EJsonNotation::ObjectStart ? JsonReader->SkipObject() : JsonReader->SkipArray(); };
334         Если (Skip())
336           Записывает в Delimiters->BlockEnd значение Reader.Tell()
338         Иначе
340           Записывает в ErrorText значение FString::Printf(TEXT("%s object improperly formatted."), *JsonReader->GetIdentifier())
343       Выходит из ближайшего цикла или switch — break;
344     Ветка EJsonNotation::Error
345       Записывает в ErrorText значение JsonReader->GetErrorMessage()
346       Выходит из ближайшего цикла или switch — break;
347     Ветка default
349       Выходит из ближайшего цикла или switch — break;
353 Если (!ErrorText.IsEmpty())
355   Объявляет — const FString FormattedMsg = FString::Printf(TEXT("Web Remote Control deserialization error: %s"), *ErrorText);
356   Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FormattedMsg)
357   Вызывает IRemoteControlModule::BroadcastError(FormattedMsg)
359   Если (OutErrorText)
361     Записывает в *OutErrorText значение MoveTemp(ErrorText)
363   Возвращает false
366 Возвращает true
```

<a id="sym-898852"></a>

## WebRemoteControlInternalUtils::GetStructParametersDelimiters::__anona35c0f5d0302

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 333 · function

```
WebRemoteControlInternalUtils::GetStructParametersDelimiters::__anona35c0f5d0302()
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [&JsonReader, &Notation]
333 Возвращает Notation == EJsonNotation::ObjectStart ? JsonReader->SkipObject() : JsonReader->SkipArray()
```

<a id="sym-898853"></a>

## WebRemoteControlInternalUtils::GetBatchRequestStructDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 369 · function

```
bool WebRemoteControlInternalUtils::GetBatchRequestStructDelimiters(TConstArrayView<uint8> InTCHARPayload,TMap<int32,FBlockDelimiters> & OutStructParameters,FString * OutErrorText)
```

AST · строки 369–439

```
371 Операция — typedef WIDECHAR PayloadCharType;
372 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
373 Объявляет — TSharedRef<TJsonReader<PayloadCharType>> JsonReader = TJsonReader<PayloadCharType>::Create(&Reader);
375 Объявляет — EJsonNotation Notation;
377 Объявляет — FString ErrorText;
379 Вызывает JsonReader->ReadNext(Notation)
380 Если (Notation != EJsonNotation::ObjectStart)
382   Записывает в ErrorText значение TEXT("Expected json object.")
385 Объявляет — bool bHasEncounteredError = false;
386 Объявляет — int32 LastEncounteredRequestId = -1;
389 Цикл с условием — while (!bHasEncounteredError && JsonReader->ReadNext(Notation))
391   Выбор ветви — switch (Notation)
394     Ветка EJsonNotation::Number
395       Если (JsonReader->GetIdentifier() == TEXT("RequestId"))
397         Записывает в LastEncounteredRequestId значение JsonReader->GetValueAsNumber()
399       Выходит из ближайшего цикла или switch — break;
400     Ветка EJsonNotation::ObjectStart
401       Если (JsonReader->GetIdentifier() == TEXT("Body"))
403         Объявляет — FBlockDelimiters& Delimiters = OutStructParameters.Add(LastEncounteredRequestId, FBlockDelimiters{});
404         Записывает в Delimiters.BlockStart значение Reader.Tell() - sizeof(PayloadCharType)
405         Если (JsonReader->SkipObject())
407           Записывает в Delimiters.BlockEnd значение Reader.Tell()
409         Иначе
411           Записывает в ErrorText значение FString::Printf(TEXT("%s object improperly formatted."), *JsonReader->GetIdentifier())
414       Выходит из ближайшего цикла или switch — break;
415     Ветка EJsonNotation::Error
416       Записывает в bHasEncounteredError значение true
417       Записывает в ErrorText значение JsonReader->GetErrorMessage()
418       Выходит из ближайшего цикла или switch — break;
419     Ветка default
421       Выходит из ближайшего цикла или switch — break;
425 Если (!ErrorText.IsEmpty())
427   Объявляет — const FString FormattedMsg = FString::Printf(TEXT("Web Remote Control deserialization error: %s"), *ErrorText);
428   Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FormattedMsg)
429   Вызывает IRemoteControlModule::BroadcastError(FormattedMsg)
431   Если (OutErrorText)
433     Записывает в *OutErrorText значение MoveTemp(ErrorText)
435   Возвращает false
438 Возвращает true
```

<a id="sym-898854"></a>

## WebRemoteControlInternalUtils::GetBatchWebSocketRequestStructDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 441 · function

```
bool WebRemoteControlInternalUtils::GetBatchWebSocketRequestStructDelimiters(TConstArrayView<uint8> InTCHARPayload,TArray<FBlockDelimiters> & OutStructParameters,FString * OutErrorText)
```

AST · строки 441–522

```
443 Операция — typedef WIDECHAR PayloadCharType;
444 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
445 Объявляет — TSharedRef<TJsonReader<PayloadCharType>> JsonReader = TJsonReader<PayloadCharType>::Create(&Reader);
447 Объявляет — EJsonNotation Notation;
449 Объявляет — FString ErrorText;
451 Вызывает JsonReader->ReadNext(Notation)
452 Если (Notation != EJsonNotation::ObjectStart)
454   Записывает в ErrorText значение TEXT("Expected json object.")
457 Объявляет — bool bHasEncounteredError = false;
458 Объявляет — bool bIsInRequestsArray = false;
459 Объявляет — bool bIsDoneRequestsArray = false;
460 Объявляет — const TCHAR* const RequestsIdentifier = TEXT("Requests");
463 Цикл с условием — while (!bHasEncounteredError && JsonReader->ReadNext(Notation) && !bIsDoneRequestsArray)
465   Выбор ветви — switch (Notation)
467     Ветка EJsonNotation::ArrayStart
468       Если (JsonReader->GetIdentifier() == RequestsIdentifier)
470         Записывает в bIsInRequestsArray значение true
472       Выходит из ближайшего цикла или switch — break;
474     Ветка EJsonNotation::ArrayEnd
475       Если (JsonReader->GetIdentifier() == RequestsIdentifier)
477         Записывает в bIsDoneRequestsArray значение true
479       Выходит из ближайшего цикла или switch — break;
481     Ветка EJsonNotation::ObjectStart
482       Если (bIsInRequestsArray && JsonReader->GetIdentifier() == TEXT("Parameters"))
484         Объявляет — FBlockDelimiters& Delimiters = OutStructParameters.Emplace_GetRef();
485         Записывает в Delimiters.BlockStart значение Reader.Tell() - sizeof(PayloadCharType)
486         Если (JsonReader->SkipObject())
488           Записывает в Delimiters.BlockEnd значение Reader.Tell()
490         Иначе
492           Записывает в ErrorText значение FString::Printf(TEXT("%s object improperly formatted."), *JsonReader->GetIdentifier())
495       Выходит из ближайшего цикла или switch — break;
497     Ветка EJsonNotation::Error
498       Записывает в bHasEncounteredError значение true
499       Записывает в ErrorText значение JsonReader->GetErrorMessage()
500       Выходит из ближайшего цикла или switch — break;
502     Ветка default
504       Выходит из ближайшего цикла или switch — break;
508 Если (!ErrorText.IsEmpty())
510   Объявляет — const FString FormattedMsg = FString::Printf(TEXT("Web Remote Control deserialization error: %s"), *ErrorText);
511   Вызывает UE_LOGF(LogRemoteControl, Error, "%ls", *FormattedMsg)
512   Вызывает IRemoteControlModule::BroadcastError(FormattedMsg)
514   Если (OutErrorText)
516     Записывает в *OutErrorText значение MoveTemp(ErrorText)
518   Возвращает false
521 Возвращает true
```

<a id="sym-898855"></a>

## WebRemoteControlInternalUtils::ValidateContentType

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 524 · function

```
bool WebRemoteControlInternalUtils::ValidateContentType(const FHttpServerRequest & InRequest,FString InContentType,const FHttpResultCallback & InCompleteCallback)
```

AST · строки 524–535

```
526 Объявляет — FString ErrorText;
527 Если (!IsRequestContentType(InRequest, MoveTemp(InContentType), &ErrorText))
529   Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
530   Вызывает CreateUTF8ErrorMessage(ErrorText, Response->Body)
531   Вызывает InCompleteCallback(MoveTemp(Response))
532   Возвращает false
534 Возвращает true
```

<a id="sym-898856"></a>

## WebRemoteControlInternalUtils::ValidateFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 537 · function

```
bool WebRemoteControlInternalUtils::ValidateFunctionCall(const FRCCall & InRCCall,FString * OutErrorText)
```

AST · строки 537–622

```
539 Объявляет — using namespace UE::RemoteControl;
541 Если (!InRCCall.IsValid())
543   Возвращает false
546 Объявляет — const URemoteControlSettings* const Settings = GetDefault<URemoteControlSettings>();
547 Вызывает check(Settings)
549 Если (!Settings->bAllowAnyRemoteFunctionCall)
551   Объявляет — const FRCRemoteFunctionCallParams RCCallParameters = MakeRemoteFunctionCallParams(InRCCall.CallRef.Object.Get(), InRCCall.CallRef.Function.Get());
553   Объявляет — const bool bIsAllowed = IsRemoteFunctionCallAllowed(RCCallParameters, Settings->AllowedRemoteFunctionCalls) || IsRemoteFunctionCallAllowed(RCCallParameters, Settings->CustomAllowedRemoteFunctionCalls);
556   Если (!bIsAllowed)
558     Если (OutErrorText)
560       Записывает в *OutErrorText значение FString::Printf(TEXT("Executing function '%s %s' is not allowed by remote control settings. (see 'Custom Allowed Remote Function Calls' or 'Allow Any Remote Function Call')") , *GetNameSafe(RCCallParameters.ObjectClass) , *RCCallParameters.FunctionName)
564     Возвращает false
568 Объявляет — UFunction* ExecuteControlCommandMethod = UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, ExecuteConsoleCommand));
570 Если (InRCCall.CallRef.Function == ExecuteControlCommandMethod)
572   Если (!Settings->bAllowConsoleCommandRemoteExecution)
574     Если (OutErrorText)
576       Записывает в *OutErrorText значение TEXT("Executing console commands remotely is not enabled in the remote control settings.")
579     Возвращает false
583   Если (!Settings->bEnableRemotePythonExecution)
585     Если (const FProperty* Property = InRCCall.CallRef.Function->FindPropertyByName("Command"))
587       Объявляет — FString FullCommand;
588       Вызывает Property->GetValue_InContainer(InRCCall.ParamStruct.GetStructMemory(), &FullCommand)
590       Объявляет — TArray<FString> SplitCommands;
591       Вызывает FullCommand.ParseIntoArray(SplitCommands, TEXT("|"))
593       Перебор — for (FString& Command : SplitCommands)
595         Вызывает Command.TrimStartAndEndInline()
598         Объявляет — const TCHAR* Cmd = *Command;
599         Если (FParse::Command(&Cmd, TEXT("py")) || FParse::Command(&Cmd, TEXT("python")))
601           Если (OutErrorText)
603             Записывает в *OutErrorText значение TEXT("Executing Python remotely is not enabled in the remote control settings.")
605           Возвращает false
609     Иначе
611       Если (OutErrorText)
613         Записывает в *OutErrorText значение TEXT("Could not find the Command parameter on ExecuteConsoleCommand")
616       Возвращает false
621 Возвращает true
```

<a id="sym-898857"></a>

## WebRemoteControlInternalUtils::AddContentTypeHeaders

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 624 · function

```
void WebRemoteControlInternalUtils::AddContentTypeHeaders(FHttpServerResponse * InOutResponse,FString InContentType)
```

AST · строки 624–627

```
626 Вызывает InOutResponse->Headers.Add(TEXT("content-type"), { MoveTemp(InContentType) })
```

<a id="sym-898858"></a>

## WebRemoteControlInternalUtils::AddWrappedRequestHeader

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 629 · function

```
void WebRemoteControlInternalUtils::AddWrappedRequestHeader(FHttpServerRequest & Request)
```

Передаёт управление Request.Headers.Add с аргументами WrappedRequestHeader, {}. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает Request.Headers.Add(WrappedRequestHeader, {})
```

<a id="sym-898859"></a>

## WebRemoteControlInternalUtils::IsWrappedRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 634 · function

```
bool WebRemoteControlInternalUtils::IsWrappedRequest(const FHttpServerRequest & Request)
```

Возвращает результат Request.Headers.Contains с аргументами WrappedRequestHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает Request.Headers.Contains(WrappedRequestHeader)
```

<a id="sym-898860"></a>

## WebRemoteControlInternalUtils::AddCORSHeaders

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 639 · function

```
void WebRemoteControlInternalUtils::AddCORSHeaders(FHttpServerResponse * InOutResponse)
```

AST · строки 639–654

```
641 Вызывает check(InOutResponse != nullptr)
642 Если (GetDefault<URemoteControlSettings>()->bRestrictServerAccess)
644   Вызывает InOutResponse->Headers.Add(TEXT("Access-Control-Allow-Origin"), { GetDefault<URemoteControlSettings>()->AllowedOrigin })
646 Иначе
648   Вызывает InOutResponse->Headers.Add(TEXT("Access-Control-Allow-Origin"), { TEXT("*") })
651 Вызывает InOutResponse->Headers.Add(TEXT("Access-Control-Allow-Methods"), { TEXT("PUT, POST, GET, OPTIONS") })
652 Вызывает InOutResponse->Headers.Add(TEXT("Access-Control-Allow-Headers"), { TEXT("Origin, X-Requested-With, Content-Type, Accept") })
653 Вызывает InOutResponse->Headers.Add(TEXT("Access-Control-Max-Age"), { TEXT("600") })
```

<a id="sym-898861"></a>

## WebRemoteControlInternalUtils::IsRequestContentType

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 656 · function

```
bool WebRemoteControlInternalUtils::IsRequestContentType(const FHttpServerRequest & InRequest,const FString & InContentType,FString * OutErrorText)
```

AST · строки 656–675

```
658 Если (const TArray<FString>* ContentTypeHeaders = InRequest.Headers.Find(TEXT("Content-Type")))
660   Если (ContentTypeHeaders->Num() > 0)
662     Возвращает (*ContentTypeHeaders)[0].StartsWith(InContentType)
666 Объявляет — const FString ErrorText = FString::Printf(TEXT("Request content type must be %s"), *InContentType);
667 Вызывает IRemoteControlModule::Get().BroadcastError(ErrorText)
669 Если (OutErrorText)
671   Записывает в *OutErrorText значение ErrorText
674 Возвращает false
```

<a id="sym-898862"></a>

## WebRemoteControlInternalUtils::CheckPassphrase

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.cpp, строка 677 · function

```
bool WebRemoteControlInternalUtils::CheckPassphrase(const FString & HashedPassphrase)
```

AST · строки 677–703

```
679 Объявляет — bool bOutResult = !(GetDefault<URemoteControlSettings>()->bEnforcePassphraseForRemoteClients) || !(GetDefault<URemoteControlSettings>()->bRestrictServerAccess);
681 Если (bOutResult)
683   Возвращает true
686 Объявляет — TArray<FString> HashedPassphrases = GetDefault<URemoteControlSettings>()->GetHashedPassphrases();
687 Если (HashedPassphrases.IsEmpty())
689   Возвращает true
692 Перебор — for (const FString& InPassphrase : HashedPassphrases)
694   Записывает в bOutResult значение bOutResult || InPassphrase == HashedPassphrase
696   Если (bOutResult)
698     Выходит из ближайшего цикла или switch — break;
702 Возвращает bOutResult
```

<a id="sym-898863"></a>

## RemotePayloadSerializer::ReplaceFirstOccurence

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 24 · prototype

```
void RemotePayloadSerializer::ReplaceFirstOccurence(TConstArrayView<uint8> InPayload,const FString & From,const FString & To,TArray<uint8> & OutModifiedPayload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898839)

Комментарий исходника

```
Replaces the first occurrence of a string in a TCHAR binary payload.
```

<a id="sym-898864"></a>

## RemotePayloadSerializer::ParseHttpVerb

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 29 · prototype

```
EHttpServerRequestVerbs RemotePayloadSerializer::ParseHttpVerb(FName InVerb)
```

[Разбор связанной реализации](symbols-0899.md#sym-898840)

Комментарий исходника

```
Converts a string verb to the enum representation.
```

<a id="sym-898865"></a>

## RemotePayloadSerializer::UnwrapHttpRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 34 · prototype

```
TSharedRef<FHttpServerRequest> RemotePayloadSerializer::UnwrapHttpRequest(const FRCRequestWrapper & Wrapper,const FHttpServerRequest * TemplateRequest=nullptr)
```

[Разбор связанной реализации](symbols-0899.md#sym-898841)

Комментарий исходника

```
Unwrap a request wrapper, while copying headers and http version from a template request if available.
```

<a id="sym-898866"></a>

## RemotePayloadSerializer::SerializeWrappedCallResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 39 · prototype

```
void RemotePayloadSerializer::SerializeWrappedCallResponse(int32 RequestId,TUniquePtr<FHttpServerResponse> Response,FMemoryWriter & Writer)
```

[Разбор связанной реализации](symbols-0899.md#sym-898842)

Комментарий исходника

```
@note This will serialize in ANSI directly.
```

<a id="sym-898867"></a>

## RemotePayloadSerializer::DeserializeCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 41 · prototype

```
bool RemotePayloadSerializer::DeserializeCall(const FHttpServerRequest & InRequest,FRCCall & OutCall,const FHttpResultCallback & InCompleteCallback)
```

[Разбор связанной реализации](symbols-0899.md#sym-898844)

<a id="sym-898868"></a>

## RemotePayloadSerializer::SerializeCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 43 · prototype

```
bool RemotePayloadSerializer::SerializeCall(const FRCCall & InCall,TArray<uint8> & OutPayload,bool bOnlyReturn=false)
```

[Разбор связанной реализации](symbols-0899.md#sym-898845)

<a id="sym-898869"></a>

## RemotePayloadSerializer::DeserializeObjectRef

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 45 · prototype

```
bool RemotePayloadSerializer::DeserializeObjectRef(const FHttpServerRequest & InRequest,FRCObjectReference & OutObjectRef,FRCObjectRequest & OutDeserializedRequest,const FHttpResultCallback & InCompleteCallback)
```

[Разбор связанной реализации](symbols-0899.md#sym-898847)

<a id="sym-898870"></a>

## WebRemoteControlInternalUtils::CreateHttpResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 62 · prototype

```
TUniquePtr<FHttpServerResponse> WebRemoteControlInternalUtils::CreateHttpResponse(EHttpServerResponseCodes InResponseCode=EHttpServerResponseCodes::BadRequest)
```

[Разбор связанной реализации](symbols-0899.md#sym-898848)

Комментарий исходника

```
Construct a default http response with CORS headers.
@param InResponseCode The response's code. (Defaults to a bad request)
@return The constructed server response.
```

<a id="sym-898871"></a>

## WebRemoteControlInternalUtils::CreatedInvalidPassphraseResponse

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 67 · prototype

```
TUniquePtr<FHttpServerResponse> WebRemoteControlInternalUtils::CreatedInvalidPassphraseResponse()
```

[Разбор связанной реализации](symbols-0899.md#sym-898849)

Комментарий исходника

```
Create a http response for a request denied because of an invalid passphrase.
```

<a id="sym-898872"></a>

## WebRemoteControlInternalUtils::CreateUTF8ErrorMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 78 · prototype

```
void WebRemoteControlInternalUtils::CreateUTF8ErrorMessage(const FString & InMessage,TArray<uint8> & OutUTF8Message)
```

[Разбор связанной реализации](symbols-0899.md#sym-898850)

Комментарий исходника

```
Create a json structure containing an error message.
@param InMessage The desired error message.
@param OutUTF8Message The error message wrapped in a json struct, in UTF-8 format.
Example output:
{
  errorMessage: "Request content type must be application/json" 
}
```

<a id="sym-898873"></a>

## WebRemoteControlInternalUtils::GetStructParametersDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 87 · prototype

```
bool WebRemoteControlInternalUtils::GetStructParametersDelimiters(TConstArrayView<uint8> InTCHARPayload,TMap<FString,FBlockDelimiters> & InOutStructParameters,FString * OutErrorText=nullptr)
```

[Разбор связанной реализации](symbols-0899.md#sym-898851)

Комментарий исходника

```
Deserialize a json structure to find the start and end of every struct parameter in the request.
@param InTCHARPayload The json payload to deserialize.
@param InOutStructParameters A map of struct parameter names to the start and end of the struct in the payload.
@param OutErrorText If set, the string pointer will be populated with an error message on error.
@return Whether the deserialization was successful.
```

<a id="sym-898874"></a>

## WebRemoteControlInternalUtils::DeserializeRequestPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 99 · function

```
bool WebRemoteControlInternalUtils::DeserializeRequestPayload(TConstArrayView<uint8> InTCHARPayload,const FHttpResultCallback * InCompleteCallback,RequestType & OutDeserializedRequest)
```

AST · строки 99–126

```
101 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
102 Объявляет — FJsonStructDeserializerBackend DeserializerBackend(Reader);
103 Если (!FStructDeserializer::Deserialize(&OutDeserializedRequest, *RequestType::StaticStruct(), DeserializerBackend, FStructDeserializerPolicies()))
105   Если (InCompleteCallback)
107     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
108     Вызывает CreateUTF8ErrorMessage(TEXT("Unable to deserialize request."), Response->Body)
109     Вызывает (*InCompleteCallback)(MoveTemp(Response))
111   Возвращает false
114 Если (!GetStructParametersDelimiters(InTCHARPayload, OutDeserializedRequest.GetStructParameters(), nullptr))
116   Если (InCompleteCallback)
118     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
119     Вызывает CreateUTF8ErrorMessage(TEXT("Unable to deserialize request."), Response->Body)
120     Вызывает (*InCompleteCallback)(MoveTemp(Response))
122   Возвращает false
125 Возвращает true
```

<a id="sym-898875"></a>

## WebRemoteControlInternalUtils::DeserializeWrappedRequestPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 135 · function

```
bool WebRemoteControlInternalUtils::DeserializeWrappedRequestPayload(TConstArrayView<uint8> InTCHARPayload,const FHttpResultCallback * InCompleteCallback,FRCRequestWrapper & Wrapper)
```

AST · строки 135–149

```
137 Если (!DeserializeRequestPayload(InTCHARPayload, InCompleteCallback, Wrapper))
139   Возвращает false
142 Объявляет — FBlockDelimiters& BodyDelimiters = Wrapper.GetParameterDelimiters(FRCRequestWrapper::BodyLabel());
143 Если (BodyDelimiters.BlockStart != BodyDelimiters.BlockEnd)
145   Записывает в Wrapper.TCHARBody значение InTCHARPayload.Slice(BodyDelimiters.BlockStart, BodyDelimiters.BlockEnd - BodyDelimiters.BlockStart)
148 Возвращает true
```

<a id="sym-898876"></a>

## WebRemoteControlInternalUtils::GetBatchRequestStructDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 158 · prototype

```
bool WebRemoteControlInternalUtils::GetBatchRequestStructDelimiters(TConstArrayView<uint8> InTCHARPayload,TMap<int32,FBlockDelimiters> & OutStructParameters,FString * OutErrorText=nullptr)
```

[Разбор связанной реализации](symbols-0899.md#sym-898853)

Комментарий исходника

```
Get the struct delimiters for all the batched requests.
@param InTCHARPayload The json payload to deserialize.
@param OutStructParameters A mapping of Request Id to their respective struct delimiters.
@param OutErrorText If set, the string pointer will be populated with an error message on error.
@return Whether the delimiters were able to be found.
```

<a id="sym-898877"></a>

## WebRemoteControlInternalUtils::GetBatchWebSocketRequestStructDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 167 · prototype

```
bool WebRemoteControlInternalUtils::GetBatchWebSocketRequestStructDelimiters(TConstArrayView<uint8> InTCHARPayload,TArray<FBlockDelimiters> & OutStructParameters,FString * OutErrorText=nullptr)
```

[Разбор связанной реализации](symbols-0899.md#sym-898854)

Комментарий исходника

```
Get the struct delimiters for all the batched WebSocket requests.
@param InTCHARPayload The json payload to deserialize.
@param OutStructParameters Delimiters for each request.
@param OutErrorText If set, the string pointer will be populated with an error message on error.
@return Whether the delimiters were able to be found.
```

<a id="sym-898878"></a>

## WebRemoteControlInternalUtils::DeserializeRequestPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 180 · function

```
bool WebRemoteControlInternalUtils::DeserializeRequestPayload(TConstArrayView<uint8> InTCHARPayload,const FHttpResultCallback * InCompleteCallback,FRCBatchRequest & OutDeserializedRequest)
```

AST · строки 180–218

```
182 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
183 Объявляет — FJsonStructDeserializerBackend DeserializerBackend(Reader);
185 Если (!FStructDeserializer::Deserialize(&OutDeserializedRequest, *FRCBatchRequest::StaticStruct(), DeserializerBackend, FStructDeserializerPolicies()))
187   Если (InCompleteCallback)
189     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
190     Вызывает CreateUTF8ErrorMessage(TEXT("Unable to deserialize request."), Response->Body)
191     Вызывает (*InCompleteCallback)(MoveTemp(Response))
193   Возвращает false
196 Объявляет — TMap<int32, FBlockDelimiters> Delimiters;
197 Если (!GetBatchRequestStructDelimiters(InTCHARPayload, Delimiters, nullptr))
199   Если (InCompleteCallback)
201     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
202     Вызывает CreateUTF8ErrorMessage(TEXT("Unable to get struct delimiters for batch request."), Response->Body)
203     Вызывает (*InCompleteCallback)(MoveTemp(Response))
205   Возвращает false
208 Перебор — for (FRCRequestWrapper& Wrapper : OutDeserializedRequest.Requests)
210   Если (FBlockDelimiters* BodyDelimiters = Delimiters.Find(Wrapper.RequestId))
212     Записывает в Wrapper.GetParameterDelimiters(FRCRequestWrapper::BodyLabel()) значение MoveTemp(*BodyDelimiters)
213     Записывает в Wrapper.TCHARBody значение InTCHARPayload.Slice(BodyDelimiters->BlockStart, BodyDelimiters->BlockEnd - BodyDelimiters->BlockStart)
217 Возвращает true
```

<a id="sym-898879"></a>

## WebRemoteControlInternalUtils::DeserializeRequestPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 231 · function

```
bool WebRemoteControlInternalUtils::DeserializeRequestPayload(TConstArrayView<uint8> InTCHARPayload,const FHttpResultCallback * InCompleteCallback,FRCWebSocketBatchRequest & OutDeserializedRequest)
```

AST · строки 231–279

```
233 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
234 Объявляет — FJsonStructDeserializerBackend DeserializerBackend(Reader);
236 Если (!FStructDeserializer::Deserialize(&OutDeserializedRequest, *FRCWebSocketBatchRequest::StaticStruct(), DeserializerBackend, FStructDeserializerPolicies()))
238   Если (InCompleteCallback)
240     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
241     Вызывает CreateUTF8ErrorMessage(TEXT("Unable to deserialize request."), Response->Body)
242     Вызывает (*InCompleteCallback)(MoveTemp(Response))
244   Возвращает false
247 Объявляет — TArray<FBlockDelimiters> Delimiters;
248 Если (!GetBatchWebSocketRequestStructDelimiters(InTCHARPayload, Delimiters, nullptr))
250   Если (InCompleteCallback)
252     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
253     Вызывает CreateUTF8ErrorMessage(TEXT("Unable to get struct delimiters for batch request."), Response->Body)
254     Вызывает (*InCompleteCallback)(MoveTemp(Response))
256   Возвращает false
259 Если (Delimiters.Num() != OutDeserializedRequest.Requests.Num())
261   Если (InCompleteCallback)
263     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateHttpResponse();
264     Вызывает CreateUTF8ErrorMessage(TEXT("Batch request delimiters did not match number of requests."), Response->Body)
265     Вызывает (*InCompleteCallback)(MoveTemp(Response))
267   Возвращает false
270 Цикл — for (int32 RequestIndex = 0; RequestIndex < OutDeserializedRequest.Requests.Num(); ++RequestIndex)
272   Объявляет — FRCWebSocketRequest& Request = OutDeserializedRequest.Requests[RequestIndex];
273   Объявляет — FBlockDelimiters& ParametersDelimeters = Delimiters[RequestIndex];
274   Записывает в Request.GetParameterDelimiters(FRCWebSocketRequest::ParametersFieldLabel()) значение MoveTemp(ParametersDelimeters)
275   Записывает в Request.TCHARBody значение InTCHARPayload.Slice(ParametersDelimeters.BlockStart, ParametersDelimeters.BlockEnd - ParametersDelimeters.BlockStart)
278 Возвращает true
```

<a id="sym-898880"></a>

## WebRemoteControlInternalUtils::AddWrappedRequestHeader

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 284 · prototype

```
void WebRemoteControlInternalUtils::AddWrappedRequestHeader(FHttpServerRequest & Request)
```

[Разбор связанной реализации](symbols-0899.md#sym-898858)

Комментарий исходника

```
Adds a header indicating that the request is a wrapped request that originated from the engine itself.
```

<a id="sym-898881"></a>

## WebRemoteControlInternalUtils::IsWrappedRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 289 · prototype

```
bool WebRemoteControlInternalUtils::IsWrappedRequest(const FHttpServerRequest & Request)
```

[Разбор связанной реализации](symbols-0899.md#sym-898859)

Комментарий исходника

```
Get whether the request is a wrapped request.
```

<a id="sym-898882"></a>

## WebRemoteControlInternalUtils::DeserializeRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 301 · function

```
bool WebRemoteControlInternalUtils::DeserializeRequest(const FHttpServerRequest & InRequest,const FHttpResultCallback * InCompleteCallback,RequestType & OutDeserializedRequest)
```

AST · строки 301–317

```
303 Операция — static_assert(TIsDerivedFrom<RequestType, FRCRequest>::IsDerived, "Argument OutDeserializedRequest must derive from FRCRequest");
305 Если (IsWrappedRequest(InRequest))
308   Записывает в OutDeserializedRequest.TCHARBody значение InRequest.Body
311 Если (!OutDeserializedRequest.TCHARBody.Num())
313   Вызывает WebRemoteControlUtils::ConvertToTCHAR(InRequest.Body, OutDeserializedRequest.TCHARBody)
316 Возвращает DeserializeRequestPayload(OutDeserializedRequest.TCHARBody, InCompleteCallback, OutDeserializedRequest)
```

<a id="sym-898883"></a>

## WebRemoteControlInternalUtils::ValidateContentType

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 328 · prototype

```
bool WebRemoteControlInternalUtils::ValidateContentType(const FHttpServerRequest & InRequest,FString InContentType,const FHttpResultCallback & InCompleteCallback)
```

[Разбор связанной реализации](symbols-0899.md#sym-898855)

Комментарий исходника

```
Validate a content-type.
@param InRequest The incoming http request.
@param InContentType The callback to call error.
@param InCompleteCallback The callback to call error.
@return Whether the content type was valid or not.

@note InCompleteCallback will be called with an appropriate http response if the content type is not valid.
```

<a id="sym-898884"></a>

## WebRemoteControlInternalUtils::ValidateFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 335 · prototype

```
bool WebRemoteControlInternalUtils::ValidateFunctionCall(const FRCCall & InRCCall,FString * OutErrorText)
```

[Разбор связанной реализации](symbols-0899.md#sym-898856)

Комментарий исходника

```
Check if a function call is valid since some objects//functions are disabled remotely for security reasons.
@param InRCCall The RC call to validate.
@param OutErrorText Optional error text.
```

<a id="sym-898885"></a>

## WebRemoteControlInternalUtils::AddContentTypeHeaders

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 342 · prototype

```
void WebRemoteControlInternalUtils::AddContentTypeHeaders(FHttpServerResponse * InOutResponse,FString InContentType)
```

[Разбор связанной реализации](symbols-0899.md#sym-898857)

Комментарий исходника

```
Add the desired content type to the http response headers.
@param InResponse The response to add the content type to.
@param InContentType The content type header to add.
```

<a id="sym-898886"></a>

## WebRemoteControlInternalUtils::AddCORSHeaders

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 348 · prototype

```
void WebRemoteControlInternalUtils::AddCORSHeaders(FHttpServerResponse * InOutResponse)
```

[Разбор связанной реализации](symbols-0899.md#sym-898860)

Комментарий исходника

```
Add CORS headers to a http response.
@param InOutResponse The http response to add the CORS headers to.
```

<a id="sym-898887"></a>

## WebRemoteControlInternalUtils::IsRequestContentType

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 357 · prototype

```
bool WebRemoteControlInternalUtils::IsRequestContentType(const FHttpServerRequest & InRequest,const FString & InContentType,FString * OutErrorText)
```

[Разбор связанной реализации](symbols-0899.md#sym-898861)

Комментарий исходника

```
Validate a request's content type.
@param InRequest The request to validate the content type on.
@param InContentType The target content type.
@param OutErrorText If set, the string pointer will be populated with an error message on error.
@return Whether or not the content type matches the target content type.
```

<a id="sym-898888"></a>

## WebRemoteControlInternalUtils::SerializeStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 365 · function

```
void WebRemoteControlInternalUtils::SerializeStructOnScope(const FStructOnScope & Struct,FMemoryWriter & Writer)
```

AST · строки 365–370

```
367 Операция — static_assert(TIsDerivedFrom<SerializerBackendType, IStructSerializerBackend>::IsDerived, "SerializerBackendType must inherit from IStructSerializerBackend.");
368 Объявляет — SerializerBackendType SerializerBackend(Writer);
369 Вызывает FStructSerializer::Serialize(Struct.GetStructMemory(), *(UScriptStruct*)Struct.GetStruct(), SerializerBackend, FStructSerializerPolicies())
```

<a id="sym-898889"></a>

## WebRemoteControlInternalUtils::ModifyPropertyUsingPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 382 · function

```
bool WebRemoteControlInternalUtils::ModifyPropertyUsingPayload(FRemoteControlProperty & Property,const RequestType & Request,const TArrayView<uint8> & Payload,const FGuid & ClientId,FWebSocketMessageHandler & WebSocketHandler,ERCAccess Access,FString * OutError=nullptr)
```

AST · строки 382–463

```
384 Объявляет — FRCObjectReference ObjectRef;
387 Объявляет — TArray<uint8> NewPayload;
388 Объявляет — FString FieldName = Property.FieldName.ToString();
389 Если (Property.GetProperty()->IsA<FArrayProperty>() || Property.GetProperty()->IsA<FMapProperty>() || Property.GetProperty()->IsA<FSetProperty>())
393   Записывает в FieldName значение Property.FieldPathInfo.Segments.Last().Name.ToString()
395 Вызывает RemotePayloadSerializer::ReplaceFirstOccurence(Payload, TEXT("PropertyValue"), FieldName, NewPayload)
398 Объявляет — FMemoryReader NewPayloadReader(NewPayload);
399 Объявляет — FRCJsonStructDeserializerBackend Backend(NewPayloadReader);
401 Записывает в ObjectRef.Property значение Property.GetProperty()
402 Записывает в ObjectRef.Access значение Access
404 Объявляет — bool bSuccess = true;
406 Вызывает Property.EnableEditCondition()
408 Перебор — for (UObject* Object : Property.GetBoundObjects())
410   Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, Property.FieldPathInfo.ToString(), ObjectRef, OutError)
414   Если (ClientId.IsValid())
417     Если (ObjectRef.IsValid() && !RemoteControlPropertyUtilities::FindSetterFunction(ObjectRef.Property.Get(), ObjectRef.Object->GetClass()))
419       Вызывает WebSocketHandler.NotifyPropertyChangedRemotely(ClientId, Property.GetOwner()->GetPresetId(), Property.GetId())
423   Ветка препроцессора — #if WITH_EDITOR
424     Объявляет — FEditPropertyChain PropertyChain;
426     Если (Access == ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS && ObjectRef.Object.IsValid())
429       Вызывает ObjectRef.PropertyPathInfo.ToEditPropertyChain(PropertyChain)
430       Вызывает ObjectRef.Object->PreEditChange(PropertyChain)
434   Если (Request.ResetToDefault)
437     Объявляет — constexpr bool bAllowIntercept = true;
438     Обновляет bSuccess операцией &= с IRemoteControlModule::Get().ResetObjectProperties(ObjectRef, bAllowIntercept)
440   Иначе
442     Вызывает NewPayloadReader.Seek(0)
444     Обновляет bSuccess операцией &= с IRemoteControlModule::Get().SetObjectProperties(ObjectRef, Backend, ERCPayloadType::Json, NewPayload, Request.Operation)
447   Ветка препроцессора — #if WITH_EDITOR
448     Если (Access == ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS && ObjectRef.Object.IsValid())
451       Вызывает SnapshotTransactionBuffer(ObjectRef.Object.Get())
453       Объявляет — FPropertyChangedEvent PropertyEvent = ObjectRef.PropertyPathInfo.ToPropertyChangedEvent();
454       Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::Interactive
456       Объявляет — FPropertyChangedChainEvent PropertyChainEvent(PropertyChain, PropertyEvent);
457       Вызывает ObjectRef.Object->PostEditChangeChainProperty(PropertyChainEvent)
462 Возвращает bSuccess
```

<a id="sym-898890"></a>

## WebRemoteControlInternalUtils::CheckPassphrase

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlInternalUtils.h, строка 466 · prototype

```
bool WebRemoteControlInternalUtils::CheckPassphrase(const FString & HashedPassphrase)
```

[Разбор связанной реализации](symbols-0899.md#sym-898862)

Комментарий исходника

```
Checking ApiKey using Md5.
```

<a id="sym-898891"></a>

## WebRemoteControlUtils::ConvertToTCHAR

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlUtils.cpp, строка 7 · function

```
void WebRemoteControlUtils::ConvertToTCHAR(TConstArrayView<uint8> InUTF8Payload,TArray<uint8> & OutTCHARPayload)
```

AST · строки 7–12

```
9 Объявляет — int32 StartIndex = OutTCHARPayload.Num();
10 Вызывает OutTCHARPayload.AddUninitialized(FUTF8ToTCHAR_Convert::ConvertedLength((ANSICHAR*)InUTF8Payload.GetData(), InUTF8Payload.Num() / sizeof(ANSICHAR)) * sizeof(TCHAR))
11 Вызывает FUTF8ToTCHAR_Convert::Convert((TCHAR*)(OutTCHARPayload.GetData() + StartIndex), (OutTCHARPayload.Num() - StartIndex) / sizeof(TCHAR), (ANSICHAR*)InUTF8Payload.GetData(), InUTF8Payload.Num() / sizeof(ANSICHAR))
```

<a id="sym-898892"></a>

## WebRemoteControlUtils::ConvertToUTF8

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlUtils.cpp, строка 14 · function

```
void WebRemoteControlUtils::ConvertToUTF8(TConstArrayView<uint8> InTCHARPayload,TArray<uint8> & OutUTF8Payload)
```

AST · строки 14–19

```
16 Объявляет — int32 StartIndex = OutUTF8Payload.Num();
17 Вызывает OutUTF8Payload.AddUninitialized(FPlatformString::ConvertedLength<UTF8CHAR>((TCHAR*)InTCHARPayload.GetData(), InTCHARPayload.Num() / sizeof(TCHAR)) * sizeof(ANSICHAR))
18 Вызывает FPlatformString::Convert((UTF8CHAR*)(OutUTF8Payload.GetData() + StartIndex), (OutUTF8Payload.Num() - StartIndex) / sizeof(ANSICHAR), (TCHAR*)InTCHARPayload.GetData(), InTCHARPayload.Num() / sizeof(TCHAR))
```

<a id="sym-898893"></a>

## WebRemoteControlUtils::ConvertToUTF8

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlUtils.cpp, строка 21 · function

```
void WebRemoteControlUtils::ConvertToUTF8(const FString & InString,TArray<uint8> & OutUTF8Payload)
```

AST · строки 21–26

```
23 Объявляет — int32 StartIndex = OutUTF8Payload.Num();
24 Вызывает OutUTF8Payload.AddUninitialized(FPlatformString::ConvertedLength<UTF8CHAR>(*InString, InString.Len()) * sizeof(ANSICHAR))
25 Вызывает FPlatformString::Convert((UTF8CHAR*)(OutUTF8Payload.GetData() + StartIndex), (OutUTF8Payload.Num() - StartIndex) / sizeof(ANSICHAR), *InString, InString.Len())
```

<a id="sym-898894"></a>

## WebRemoteControlUtils::CreateJsonSerializerBackend

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlUtils.cpp, строка 28 · function

```
TSharedRef<IStructSerializerBackend> WebRemoteControlUtils::CreateJsonSerializerBackend(FMemoryWriter & Writer)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FRCJsonStructSerializerBackend>(Writer)
```

<a id="sym-898895"></a>

## WebRemoteControlUtils::CreateJsonDeserializerBackend

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebRemoteControlUtils.cpp, строка 33 · function

```
TSharedRef<IStructDeserializerBackend> WebRemoteControlUtils::CreateJsonDeserializerBackend(FMemoryReaderView & Reader)
```

AST · строки 33–36

```
35 Возвращает MakeShared<FRCJsonStructDeserializerBackend>(Reader)
```

<a id="sym-898896"></a>

## WebSocketMessageHandlerStructUtils::CreatePropertyValueContainer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 71 · function

```
UScriptStruct * WebSocketMessageHandlerStructUtils::CreatePropertyValueContainer(FProperty * InValueProperty)
```

AST · строки 71–91

```
73 Вызывает check(InValueProperty)
75 Объявляет — static FGuid PropertyValueGuid = FGuid::NewGuid();
77 Объявляет — FWebRCGenerateStructArgs Args;
79 Записывает в Args.StringProperties значение { Prop_PropertyLabel, Prop_Id, Prop_ObjectPath }
86 Вызывает Args.GenericProperties.Emplace(Prop_PropertyValue, InValueProperty)
88 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}_{2}_{3}"), { *Struct_PropertyValue.ToString(), *InValueProperty->GetClass()->GetName(), *InValueProperty->GetName(), PropertyValueGuid.ToString() });
90 Возвращает GenerateStruct(*StructName, Args)
```

<a id="sym-898897"></a>

## WebSocketMessageHandlerStructUtils::CreatePresetFieldsChangedStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 93 · function

```
UScriptStruct * WebSocketMessageHandlerStructUtils::CreatePresetFieldsChangedStruct(UScriptStruct * PropertyValueStruct)
```

AST · строки 93–108

```
95 Объявляет — FWebRCGenerateStructArgs Args;
96 Записывает в Args.StringProperties значение { Prop_PresetId, Prop_PresetName, Prop_Type, Prop_SequenceNumber }
104 Вызывает Args.ArrayProperties.Emplace(Prop_ChangedFields, PropertyValueStruct)
105 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}"), { *Struct_PresetFieldsChanged.ToString(), *PropertyValueStruct->GetName() });
107 Возвращает GenerateStruct(*StructName, Args)
```

<a id="sym-898898"></a>

## WebSocketMessageHandlerStructUtils::CreateActorPropertyValueContainer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 110 · function

```
UScriptStruct * WebSocketMessageHandlerStructUtils::CreateActorPropertyValueContainer(FProperty * InValueProperty)
```

AST · строки 110–125

```
112 Объявляет — static FGuid ActorPropertyValueGuid = FGuid::NewGuid();
114 Объявляет — FWebRCGenerateStructArgs Args;
115 Записывает в Args.StringProperties значение { Prop_PropertyName }
120 Вызывает Args.GenericProperties.Emplace(Prop_PropertyValue, InValueProperty)
122 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}_{2}_{3}"), { *Struct_PropertyValue.ToString(), *InValueProperty->GetClass()->GetName(), *InValueProperty->GetName(), ActorPropertyValueGuid.ToString() });
124 Возвращает GenerateStruct(*StructName, Args)
```

<a id="sym-898899"></a>

## WebSocketMessageHandlerStructUtils::CreateModifiedActorStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 127 · function

```
UScriptStruct * WebSocketMessageHandlerStructUtils::CreateModifiedActorStruct(UScriptStruct * ModifiedPropertiesStruct)
```

AST · строки 127–141

```
129 Объявляет — FWebRCGenerateStructArgs Args;
130 Записывает в Args.StringProperties значение { Prop_Id, Prop_DisplayName, Prop_Path }
137 Вызывает Args.ArrayProperties.Emplace(Prop_ModifiedProperties, ModifiedPropertiesStruct)
139 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}"), { *Struct_ModifiedActor.ToString(), *ModifiedPropertiesStruct->GetName() });
140 Возвращает GenerateStruct(*StructName, Args)
```

<a id="sym-898900"></a>

## WebSocketMessageHandlerStructUtils::CreateModifiedActorsStruct

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 143 · function

```
UScriptStruct * WebSocketMessageHandlerStructUtils::CreateModifiedActorsStruct(UScriptStruct * ModifiedActorStruct)
```

AST · строки 143–157

```
145 Объявляет — FWebRCGenerateStructArgs Args;
146 Записывает в Args.StringProperties значение { Prop_Type, Prop_PresetName, Prop_PresetId }
153 Вызывает Args.ArrayProperties.Emplace(Prop_ModifiedActors, ModifiedActorStruct)
155 Объявляет — const FString StructName = FString::Format(TEXT("{0}_{1}"), { *Struct_ModifiedActors.ToString(), *ModifiedActorStruct->GetName() });
156 Возвращает GenerateStruct(*StructName, Args)
```

<a id="sym-898901"></a>

## WebSocketMessageHandlerStructUtils::CreatePropertyValueOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 159 · function

```
FStructOnScope WebSocketMessageHandlerStructUtils::CreatePropertyValueOnScope(const TSharedPtr<FRemoteControlProperty> & RCProperty,const FRCObjectReference & ObjectReference)
```

AST · строки 159–170

```
161 Объявляет — UScriptStruct* Struct = CreatePropertyValueContainer(ObjectReference.Property.Get());
162 Объявляет — FStructOnScope StructOnScope{ Struct };
164 Вызывает SetStringPropertyValue(Prop_PropertyLabel, StructOnScope, RCProperty->GetLabel().ToString())
165 Вызывает SetStringPropertyValue(Prop_Id, StructOnScope, RCProperty->GetId().ToString())
166 Вызывает SetStringPropertyValue(Prop_ObjectPath, StructOnScope, ObjectReference.Object->GetPathName())
167 Вызывает CopyPropertyValue(Prop_PropertyValue, StructOnScope, ObjectReference)
169 Возвращает StructOnScope
```

<a id="sym-898902"></a>

## WebSocketMessageHandlerStructUtils::CreatePresetControllerChangedStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 172 · function

```
FStructOnScope WebSocketMessageHandlerStructUtils::CreatePresetControllerChangedStructOnScope(const URemoteControlPreset * Preset,const TArray<FStructOnScope * > & PropertyValuesOnScope,int64 SequenceNumber)
```

AST · строки 172–186

```
174 Объявляет — UScriptStruct* PropertyValueStruct = (UScriptStruct*)PropertyValuesOnScope[0]->GetStruct();
175 Вызывает check(PropertyValueStruct)
177 Объявляет — UScriptStruct* TopLevelStruct = CreatePresetFieldsChangedStruct(PropertyValueStruct);
179 Объявляет — FStructOnScope FieldsChangedOnScope{ TopLevelStruct };
180 Вызывает SetStringPropertyValue(Prop_Type, FieldsChangedOnScope, TEXT("PresetFieldsChanged"))
181 Вызывает SetStringPropertyValue(Prop_PresetName, FieldsChangedOnScope, *Preset->GetPresetName().ToString())
182 Вызывает SetStringPropertyValue(Prop_PresetId, FieldsChangedOnScope, *Preset->GetPresetId().ToString())
183 Вызывает SetStringPropertyValue(Prop_SequenceNumber, FieldsChangedOnScope, FString::Printf(TEXT("%lld"), SequenceNumber))
185 Возвращает FieldsChangedOnScope
```

<a id="sym-898903"></a>

## WebSocketMessageHandlerStructUtils::CreatePresetFieldsChangedStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 188 · function

```
FStructOnScope WebSocketMessageHandlerStructUtils::CreatePresetFieldsChangedStructOnScope(const URemoteControlPreset * Preset,const TArray<FStructOnScope> & PropertyValuesOnScope,int64 SequenceNumber)
```

AST · строки 188–203

```
190 Объявляет — UScriptStruct* PropertyValueStruct = (UScriptStruct*)PropertyValuesOnScope[0].GetStruct();
191 Вызывает check(PropertyValueStruct)
193 Объявляет — UScriptStruct* TopLevelStruct = CreatePresetFieldsChangedStruct(PropertyValueStruct);
195 Объявляет — FStructOnScope FieldsChangedOnScope{ TopLevelStruct };
196 Вызывает SetStringPropertyValue(Prop_Type, FieldsChangedOnScope, TEXT("PresetFieldsChanged"))
197 Вызывает SetStringPropertyValue(Prop_PresetName, FieldsChangedOnScope, *Preset->GetPresetName().ToString())
198 Вызывает SetStringPropertyValue(Prop_PresetId, FieldsChangedOnScope, *Preset->GetPresetId().ToString())
199 Вызывает SetStringPropertyValue(Prop_SequenceNumber, FieldsChangedOnScope, FString::Printf(TEXT("%lld"), SequenceNumber))
200 Вызывает SetStructArrayPropertyValue(Prop_ChangedFields, FieldsChangedOnScope, PropertyValuesOnScope)
202 Возвращает FieldsChangedOnScope
```

<a id="sym-898904"></a>

## WebSocketMessageHandlerStructUtils::CreateActorPropertyValueOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 205 · function

```
FStructOnScope WebSocketMessageHandlerStructUtils::CreateActorPropertyValueOnScope(const URemoteControlPreset * Preset,const FRCObjectReference & ObjectReference)
```

AST · строки 205–214

```
207 Объявляет — UScriptStruct* Struct = CreateActorPropertyValueContainer(ObjectReference.Property.Get());
208 Объявляет — FStructOnScope StructOnScope{ Struct };
210 Вызывает SetStringPropertyValue(Prop_PropertyName, StructOnScope, *ObjectReference.Property->GetName())
211 Вызывает CopyPropertyValue(Prop_PropertyValue, StructOnScope, ObjectReference)
213 Возвращает StructOnScope
```

<a id="sym-898905"></a>

## WebSocketMessageHandlerStructUtils::CreateModifiedActorStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 216 · function

```
FStructOnScope WebSocketMessageHandlerStructUtils::CreateModifiedActorStructOnScope(const URemoteControlPreset * Preset,const FRemoteControlActor & RCActor,const TArray<FStructOnScope> & ModifiedPropertiesOnScope)
```

AST · строки 216–231

```
218 Вызывает check(ModifiedPropertiesOnScope.Num() > 0)
219 Объявляет — UScriptStruct* ModifiedPropertiesStruct = (UScriptStruct*)ModifiedPropertiesOnScope[0].GetStruct();
220 Вызывает check(ModifiedPropertiesStruct)
222 Объявляет — UScriptStruct* TopLevelStruct = CreateModifiedActorStruct(ModifiedPropertiesStruct);
223 Объявляет — FStructOnScope FieldsChangedOnScope{ TopLevelStruct };
225 Вызывает SetStringPropertyValue(Prop_Id, FieldsChangedOnScope, *RCActor.GetId().ToString())
226 Вызывает SetStringPropertyValue(Prop_DisplayName, FieldsChangedOnScope, *RCActor.GetLabel().ToString())
227 Вызывает SetStringPropertyValue(Prop_Path, FieldsChangedOnScope, *RCActor.Path.ToString())
228 Вызывает SetStructArrayPropertyValue(Prop_ModifiedProperties, FieldsChangedOnScope, ModifiedPropertiesOnScope)
230 Возвращает FieldsChangedOnScope
```

<a id="sym-898906"></a>

## WebSocketMessageHandlerStructUtils::CreateModifiedActorsStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 233 · function

```
FStructOnScope WebSocketMessageHandlerStructUtils::CreateModifiedActorsStructOnScope(const URemoteControlPreset * Preset,const TArray<FStructOnScope> & ModifiedActorsOnScope)
```

AST · строки 233–248

```
235 Вызывает check(ModifiedActorsOnScope.Num() > 0)
236 Объявляет — UScriptStruct* ModifiedActorStruct = (UScriptStruct*)ModifiedActorsOnScope[0].GetStruct();
237 Вызывает check(ModifiedActorStruct)
239 Объявляет — UScriptStruct* TopLevelStruct = CreateModifiedActorsStruct(ModifiedActorStruct);
240 Объявляет — FStructOnScope FieldsChangedOnScope{ TopLevelStruct };
242 Вызывает SetStringPropertyValue(Prop_Type, FieldsChangedOnScope, TEXT("PresetActorModified"))
243 Вызывает SetStringPropertyValue(Prop_PresetName, FieldsChangedOnScope, *Preset->GetPresetName().ToString())
244 Вызывает SetStringPropertyValue(Prop_PresetId, FieldsChangedOnScope, *Preset->GetPresetId().ToString())
245 Вызывает SetStructArrayPropertyValue(Prop_ModifiedActors, FieldsChangedOnScope, ModifiedActorsOnScope)
247 Возвращает FieldsChangedOnScope
```

<a id="sym-898907"></a>

## WebSocketMessageHandlerMiscUtils::GetPresetPropertyClassPointer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 253 · function

```
void * WebSocketMessageHandlerMiscUtils::GetPresetPropertyClassPointer(URemoteControlPreset * Preset,const FGuid & PropertyId)
```

AST · строки 253–273

```
255 Объявляет — FRCObjectReference ObjectRef;
256 Если (TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin())
258   Если (RCProperty->IsBound())
260     Если (const FProperty* Property = RCProperty->GetProperty())
262       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
264         Возвращает StructProperty->Struct
267       Возвращает Property->GetClass()
272 Возвращает nullptr
```

<a id="sym-898908"></a>

## WebSocketMessageHandlerMiscUtils::GetPresetControllerClassPointer

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 275 · function

```
void * WebSocketMessageHandlerMiscUtils::GetPresetControllerClassPointer(URemoteControlPreset * Preset,const FGuid & ControllerId)
```

AST · строки 275–291

```
277 Если (const URCVirtualPropertyBase* Controller = Preset->GetController(ControllerId))
279   Если (const FProperty* Property = Controller->GetProperty())
281     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
283       Возвращает StructProperty->Struct
286     Возвращает Property->GetClass()
290 Возвращает nullptr
```

<a id="sym-898909"></a>

## FWebSocketMessageHandler::FWebSocketMessageHandler

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 294 · function

```
FWebSocketMessageHandler::FWebSocketMessageHandler(FRCWebSocketServer * InServer,const FGuid & InActingClientId)
```

AST · строки 294–299

```
295 Инициализирует — : Server(InServer) , ActingClientId(InActingClientId)
298 Вызывает check(Server)
```

<a id="sym-898910"></a>

## FWebSocketMessageHandler::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 301 · function

```
void FWebSocketMessageHandler::RegisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

AST · строки 301–381

```
303 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FWebSocketMessageHandler::OnEndFrame)
305 Ветка препроцессора — #if WITH_EDITOR
306   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FWebSocketMessageHandler::OnObjectPropertyChanged)
307   Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FWebSocketMessageHandler::OnObjectTransacted)
309   Вызывает Server->OnConnectionClosed().AddRaw(this, &FWebSocketMessageHandler::OnConnectionClosedCallback)
312 Если (GEngine)
314   Вызывает RegisterEngineEvents()
316 Иначе
318   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FWebSocketMessageHandler::RegisterEngineEvents)
322 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Subscribe to events emitted by a Remote Control Preset"), TEXT("preset.register"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketPresetRegister) ))
328 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Unsubscribe to events emitted by a Remote Control Preset"), TEXT("preset.unregister"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketPresetUnregister) ))
334 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Register a transient preset to be automatically destroyed when the calling client disconnects from WebSocket. If multiple clients call this, it will be destroyed once all the clients disconnect."), TEXT("preset.transient.autodestroy"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketTransientPresetAutoDestroy) ))
340 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Subscribe to events emitted when actors of a particular type are added to/deleted from/renamed in the editor world"), TEXT("actors.register"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketActorRegister) ))
346 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Unsubscribe to events emitted when actors of a particular type are added to/deleted from/renamed in the editor world"), TEXT("actors.unregister"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketActorUnregister) ))
352 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Modify the value of of a property exposed on a preset"), TEXT("preset.property.modify"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketPresetModifyProperty) ))
358 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Call a function on an object"), TEXT("object.call"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketFunctionCall) ))
364 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Begin a manual editor transaction. Be sure to send transaction.end when finished."), TEXT("transaction.begin"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketBeginEditorTransaction) ))
370 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("End a manual editor transaction"), TEXT("transaction.end"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketEndEditorTransaction) ))
376 Вызывает RegisterRoute(WebRemoteControl, MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Change the compression method this client will use to communicate with Unreal Engine"), TEXT("compression.change"), FWebSocketMessageDelegate::CreateRaw(this, &FWebSocketMessageHandler::HandleWebSocketCompressionChange) ))
```

<a id="sym-898911"></a>

## FWebSocketMessageHandler::UnregisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 383 · function

```
void FWebSocketMessageHandler::UnregisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

AST · строки 383–413

```
385 Вызывает Server->OnConnectionClosed().RemoveAll(this)
386 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
388 Ветка препроцессора — #if WITH_EDITOR
389   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
390   Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
392   Если (GEngine)
394     Вызывает GEngine->OnLevelActorAdded().Remove(OnActorAddedHandle)
395     Вызывает GEngine->OnLevelActorDeleted().Remove(OnActorDeletedHandle)
396     Вызывает GEngine->OnLevelActorListChanged().Remove(OnActorListChangedHandle)
397     Вызывает GEngine->OnLevelActorListChanged().Remove(OnWorldDestroyedHandle)
400   Если (GEditor)
402     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
404       Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
409 Перебор — for (const TUniquePtr<FRemoteControlWebsocketRoute>& Route : Routes)
411   Вызывает WebRemoteControl->UnregisterWebsocketRoute(*Route)
```

<a id="sym-898912"></a>

## FWebSocketMessageHandler::RegisterRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 415 · function

```
void FWebSocketMessageHandler::RegisterRoute(FWebRemoteControlModule * WebRemoteControl,TUniquePtr<FRemoteControlWebsocketRoute> Route)
```

AST · строки 415–421

```
417 Вызывает checkSlow(WebRemoteControl)
419 Вызывает WebRemoteControl->RegisterWebsocketRoute(*Route)
420 Вызывает Routes.Emplace(MoveTemp(Route))
```

<a id="sym-898913"></a>

## FWebSocketMessageHandler::RegisterEngineEvents

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 423 · function

```
void FWebSocketMessageHandler::RegisterEngineEvents()
```

AST · строки 423–442

```
425 Ветка препроцессора — #if WITH_EDITOR
426   Если (GEditor)
428     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
430       Вызывает TransBuffer->OnTransactionStateChanged().AddRaw(this, &FWebSocketMessageHandler::HandleTransactionStateChanged)
434   Если (GEngine)
436     Записывает в OnActorAddedHandle значение GEngine->OnLevelActorAdded().AddRaw(this, &FWebSocketMessageHandler::OnActorAdded)
437     Записывает в OnActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddRaw(this, &FWebSocketMessageHandler::OnActorDeleted)
438     Записывает в OnActorListChangedHandle значение GEngine->OnLevelActorListChanged().AddRaw(this, &FWebSocketMessageHandler::OnActorListChanged)
439     Записывает в OnWorldDestroyedHandle значение GEngine->OnWorldDestroyed().AddRaw(this, &FWebSocketMessageHandler::OnWorldDestroyed)
```

<a id="sym-898914"></a>

## FWebSocketMessageHandler::NotifyPropertyChangedRemotely

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 444 · function

```
void FWebSocketMessageHandler::NotifyPropertyChangedRemotely(const FGuid & OriginClientId,const FGuid & PresetId,const FGuid & ExposedPropertyId)
```

AST · строки 444–475

```
446 Если (TArray<FGuid>* SubscribedClients = PresetNotificationMap.Find(PresetId))
448   Если (SubscribedClients->Contains(OriginClientId))
450     Объявляет — bool bIgnoreIncomingNotification = false;
452     Если (FRCClientConfig* Config = ClientConfigMap.Find(OriginClientId))
454       Записывает в bIgnoreIncomingNotification значение Config->bIgnoreRemoteChanges
457     Если (!bIgnoreIncomingNotification)
459       Вызывает PerFrameModifiedProperties.FindOrAdd(PresetId).FindOrAdd(OriginClientId).Add(ExposedPropertyId)
461     Иначе
463       Перебор — for (TPair<FGuid, TSet<FGuid>>& Entry : PerFrameModifiedProperties.FindOrAdd(PresetId))
465         Если (Entry.Key != OriginClientId)
467           Вызывает Entry.Value.Add(ExposedPropertyId)
472     Вызывает PropertiesManuallyNotifiedThisFrame.Add(ExposedPropertyId)
```

<a id="sym-898915"></a>

## FWebSocketMessageHandler::HandleWebSocketPresetRegister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 477 · function

```
void FWebSocketMessageHandler::HandleWebSocketPresetRegister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 477–530

```
479 Объявляет — FRCWebSocketPresetRegisterBody Body;
480 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
482   Завершает вызов без значения
485 Объявляет — URemoteControlPreset* Preset = nullptr;
487 Объявляет — FGuid PresetId;
489 Если (FGuid::ParseExact(Body.PresetName, EGuidFormats::Digits, PresetId))
492   Записывает в Preset значение IRemoteControlModule::Get().ResolvePreset(PresetId)
494 Иначе
496   Записывает в Preset значение IRemoteControlModule::Get().ResolvePreset(*Body.PresetName)
500 Если (Preset == nullptr)
502   Завершает вызов без значения
505 Записывает в ClientConfigMap.FindOrAdd(WebSocketMessage.ClientId).bIgnoreRemoteChanges значение Body.IgnoreRemoteChanges
507 Объявляет — TArray<FGuid>* ClientIds = PresetNotificationMap.Find(Preset->GetPresetId());
510 Если (!ClientIds)
512   Записывает в ClientIds значение &PresetNotificationMap.Add(Preset->GetPresetId())
515   Вызывает Preset->OnExposedPropertiesModified().AddRaw(this, &FWebSocketMessageHandler::OnPresetExposedPropertiesModified)
516   Вызывает Preset->OnEntityExposed().AddRaw(this, &FWebSocketMessageHandler::OnPropertyExposed)
517   Вызывает Preset->OnEntityUnexposed().AddRaw(this, &FWebSocketMessageHandler::OnPropertyUnexposed)
518   Вызывает Preset->OnFieldRenamed().AddRaw(this, &FWebSocketMessageHandler::OnFieldRenamed)
519   Вызывает Preset->OnMetadataModified().AddRaw(this, &FWebSocketMessageHandler::OnMetadataModified)
520   Вызывает Preset->OnActorPropertyModified().AddRaw(this, &FWebSocketMessageHandler::OnActorPropertyChanged)
521   Вызывает Preset->OnEntitiesUpdated().AddRaw(this, &FWebSocketMessageHandler::OnEntitiesModified)
522   Вызывает Preset->OnPresetLayoutModified().AddRaw(this, &FWebSocketMessageHandler::OnLayoutModified)
523   Вызывает Preset->OnControllerAdded().AddRaw(this, &FWebSocketMessageHandler::OnControllerAdded)
524   Вызывает Preset->OnControllerRemoved().AddRaw(this, &FWebSocketMessageHandler::OnControllerRemoved)
525   Вызывает Preset->OnControllerRenamed().AddRaw(this, &FWebSocketMessageHandler::OnControllerRenamed)
526   Вызывает Preset->OnControllerModified().AddRaw(this, &FWebSocketMessageHandler::OnControllerModified)
529 Вызывает ClientIds->AddUnique(WebSocketMessage.ClientId)
```

<a id="sym-898916"></a>

## FWebSocketMessageHandler::HandleWebSocketPresetUnregister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 533 · function

```
void FWebSocketMessageHandler::HandleWebSocketPresetUnregister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 533–561

```
535 Объявляет — FRCWebSocketPresetRegisterBody Body;
536 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
538   Завершает вызов без значения
541 Объявляет — URemoteControlPreset* Preset = nullptr;
543 Объявляет — FGuid PresetId;
545 Если (FGuid::ParseExact(Body.PresetName, EGuidFormats::Digits, PresetId))
547   Записывает в Preset значение IRemoteControlModule::Get().ResolvePreset(PresetId)
549 Иначе
551   Записывает в Preset значение IRemoteControlModule::Get().ResolvePreset(*Body.PresetName)
554 Если (Preset)
556   Если (TArray<FGuid>* RegisteredClients = PresetNotificationMap.Find(Preset->GetPresetId()))
558     Вызывает RegisteredClients->Remove(WebSocketMessage.ClientId)
```

<a id="sym-898917"></a>

## FWebSocketMessageHandler::HandleWebSocketTransientPresetAutoDestroy

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 563 · function

```
void FWebSocketMessageHandler::HandleWebSocketTransientPresetAutoDestroy(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 563–594

```
565 Объявляет — FRCWebSocketTransientPresetAutoDestroyBody Body;
566 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
568   Завершает вызов без значения
571 Объявляет — URemoteControlPreset* Preset = nullptr;
572 Объявляет — IRemoteControlModule& RemoteControl = IRemoteControlModule::Get();
574 Объявляет — bool bIsTransient;
575 Объявляет — FGuid PresetId;
577 Если (FGuid::ParseExact(Body.PresetName, EGuidFormats::Digits, PresetId))
579   Записывает в Preset значение RemoteControl.ResolvePreset(PresetId)
580   Записывает в bIsTransient значение RemoteControl.IsPresetTransient(PresetId)
582 Иначе
584   Записывает в Preset значение RemoteControl.ResolvePreset(*Body.PresetName)
585   Записывает в bIsTransient значение RemoteControl.IsPresetTransient(*Body.PresetName)
588 Если (!bIsTransient || !Preset)
590   Завершает вызов без значения
593 Вызывает TransientPresetAutoDestroyClients.FindOrAdd(Preset->GetPresetId()).Add(WebSocketMessage.ClientId)
```

<a id="sym-898918"></a>

## FWebSocketMessageHandler::HandleWebSocketActorRegister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 596 · function

```
void FWebSocketMessageHandler::HandleWebSocketActorRegister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 596–648

```
598 Объявляет — FRCWebSocketActorRegisterBody Body;
599 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
601   Завершает вызов без значения
604 Объявляет — const TSubclassOf<AActor> ActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, *Body.ClassName.ToString());
605 Если (!ActorClass)
607   Завершает вызов без значения
610 Объявляет — FWatchedClassData* WatchedClassData = ActorNotificationMap.Find(ActorClass);
611 Объявляет — FString ClassPath = ActorClass->GetPathName();
614 Если (!WatchedClassData)
616   Записывает в WatchedClassData значение &ActorNotificationMap.Add(ActorClass)
617   Записывает в WatchedClassData->CachedPath значение ClassPath
621 Вызывает WatchedClassData->Clients.AddUnique(WebSocketMessage.ClientId)
624 Объявляет — FRCActorsChangedEvent Event;
625 Объявляет — FRCActorsChangedData& ChangeData = Event.Changes.Add(ClassPath);
627 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
629   Объявляет — UWorld* World = WorldContext.World();
633   Если (!World || (WorldContext.WorldType != EWorldType::Editor && WorldContext.WorldType != EWorldType::Game))
635     Переходит к следующей итерации — continue;
638   Перебор — for (AActor* Actor : TActorRange<AActor>(World, ActorClass))
640     Вызывает ChangeData.AddedActors.Add(FRCActorDescription(Actor))
641     Вызывает StartWatchingActor(Actor, ActorClass)
645 Объявляет — TArray<uint8> Payload;
646 Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
647 Вызывает Server->Send(WebSocketMessage.ClientId, Payload)
```

<a id="sym-898919"></a>

## FWebSocketMessageHandler::HandleWebSocketActorUnregister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 650 · function

```
void FWebSocketMessageHandler::HandleWebSocketActorUnregister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 650–665

```
652 Объявляет — FRCWebSocketActorRegisterBody Body;
653 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
655   Завершает вызов без значения
658 Объявляет — TSubclassOf<AActor> ActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, *Body.ClassName.ToString());
659 Если (!ActorClass)
661   Завершает вызов без значения
664 Вызывает UnregisterClientForActorClass(WebSocketMessage.ClientId, ActorClass)
```

<a id="sym-898920"></a>

## FWebSocketMessageHandler::HandleWebSocketPresetModifyProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 667 · function

```
void FWebSocketMessageHandler::HandleWebSocketPresetModifyProperty(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 667–721

```
669 Объявляет — FRCWebSocketPresetSetPropertyBody Body;
670 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
672   Завершает вызов без значения
675 Объявляет — ERCAccess Access;
676 Выбор ветви — switch (Body.TransactionMode)
678   Ветка ERCTransactionMode::NONE
679     Записывает в Access значение ERCAccess::WRITE_ACCESS
680     Выходит из ближайшего цикла или switch — break;
682   Ветка ERCTransactionMode::AUTOMATIC
683     Записывает в Access значение ERCAccess::WRITE_TRANSACTION_ACCESS
684     Выходит из ближайшего цикла или switch — break;
686   Ветка ERCTransactionMode::MANUAL
687     Записывает в Access значение ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
689   Ветка препроцессора — #if WITH_EDITOR
691     Если (GEditor && !ContributeToTransaction(WebSocketMessage.ClientId, Body.TransactionId))
693       Завершает вызов без значения
697   Выходит из ближайшего цикла или switch — break;
699   Ветка default
700     Вызывает UE_LOGF(LogRemoteControl, Warning, "Unknown transaction mode %d", int(Body.TransactionMode))
701     Завершает вызов без значения
704 Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Body.PresetName);
705 Если (Preset == nullptr)
707   Завершает вызов без значения
710 Объявляет — const FGuid PropertyId = Preset->GetExposedEntityId(Body.PropertyLabel);
711 Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin();
713 Если (!RemoteControlProperty.IsValid())
715   Завершает вызов без значения
718 Вызывает UpdateSequenceNumber(WebSocketMessage.ClientId, Body.SequenceNumber)
720 Вызывает WebRemoteControlInternalUtils::ModifyPropertyUsingPayload(*RemoteControlProperty.Get(), Body, WebSocketMessage.RequestPayload, WebSocketMessage.ClientId, *this, Access)
```

<a id="sym-898921"></a>

## FWebSocketMessageHandler::HandleWebSocketFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 723 · function

```
void FWebSocketMessageHandler::HandleWebSocketFunctionCall(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 723–796

```
725 Объявляет — FRCWebSocketCallBody Body;
726 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
728   Завершает вызов без значения
731 Если (Body.GenerateTransaction)
733   Записывает в Body.TransactionMode значение ERCTransactionMode::AUTOMATIC
736 Объявляет — FRCCall Call;
737 Если (IRemoteControlModule::Get().ResolveCall(Body.ObjectPath, Body.FunctionName, Call.CallRef, nullptr))
740   Записывает в Call.TransactionMode значение Body.GenerateTransaction ? ERCTransactionMode::AUTOMATIC : Body.TransactionMode
741   Записывает в Call.ParamStruct значение FStructOnScope(Call.CallRef.Function.Get())
744   Объявляет — const FBlockDelimiters& ParametersDelimiters = Body.GetStructParameters().FindChecked(FRCCallRequest::ParametersLabel());
745   Если (ParametersDelimiters.GetBlockSize() > 0 && WebSocketMessage.RequestPayload.IsValidIndex(ParametersDelimiters.BlockStart) && WebSocketMessage.RequestPayload.IsValidIndex(ParametersDelimiters.BlockEnd - 1))
750     Объявляет — const int64 DelimitersSize = ParametersDelimiters.GetBlockSize();
752     Объявляет — TArray<uint8> ParamPayload;
753     Вызывает ParamPayload.SetNumUninitialized(DelimitersSize)
755     Объявляет — const uint8* DataStart = &WebSocketMessage.RequestPayload[ParametersDelimiters.BlockStart];
756     Вызывает FMemory::Memcpy(ParamPayload.GetData(), DataStart, DelimitersSize)
759     Объявляет — FMemoryReader Reader(ParamPayload);
760     Объявляет — FRCJsonStructDeserializerBackend Backend(Reader);
762     Если (!FStructDeserializer::Deserialize((void*)Call.ParamStruct.GetStructMemory(), *const_cast<UStruct*>(Call.ParamStruct.GetStruct()), Backend, FStructDeserializerPolicies()))
765       Завершает вызов без значения
770 Объявляет — FString ValidateFunctionError;
771 Если (!WebRemoteControlInternalUtils::ValidateFunctionCall(Call, &ValidateFunctionError))
773   Вызывает UE_LOGF(LogRemoteControl, Warning, "WebSocket Function call failed. Error: %ls", *ValidateFunctionError)
774   Завершает вызов без значения
777 Если (!Call.IsValid())
779   Завершает вызов без значения
782 Ветка препроцессора — #if WITH_EDITOR
783   Если (Body.TransactionMode == ERCTransactionMode::MANUAL)
786     Если (GEditor && !ContributeToTransaction(WebSocketMessage.ClientId, Body.TransactionId))
788       Завершает вызов без значения
793 Вызывает UpdateSequenceNumber(WebSocketMessage.ClientId, Body.SequenceNumber)
795 Вызывает IRemoteControlModule::Get().InvokeCall(Call)
```

<a id="sym-898922"></a>

## FWebSocketMessageHandler::HandleWebSocketBeginEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 798 · function

```
void FWebSocketMessageHandler::HandleWebSocketBeginEditorTransaction(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 798–834

```
800 Ветка препроцессора — #if WITH_EDITOR
801   Если (!GEditor)
803     Завершает вызов без значения
806   Объявляет — FRCWebSocketTransactionStartBody Body;
807   Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
809     Завершает вызов без значения
812   Объявляет — const FText Description = FText::Format(LOCTEXT("RemoteControlTransaction", "Remote Control - {0}"), FText::FromString(Body.Description));
813   Объявляет — const FGuid TransactionGuid = IRemoteControlModule::Get().BeginManualEditorTransaction(Description, 0);
815   Если (TransactionGuid.IsValid())
817     Вызывает ClientsByTransactionGuid.FindOrAdd(TransactionGuid)
818     Вызывает TransactionIdsByClientId.FindOrAdd(WebSocketMessage.ClientId).Add({ TransactionGuid, Body.TransactionId })
820     Вызывает ContributeToTransaction(WebSocketMessage.ClientId, Body.TransactionId)
822   Иначе
825     Объявляет — FRCTransactionEndedEvent Event;
826     Записывает в Event.TransactionId значение Body.TransactionId
827     Записывает в Event.SequenceNumber значение GetSequenceNumber(WebSocketMessage.ClientId)
829     Объявляет — TArray<uint8> Payload;
830     Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
831     Вызывает Server->Send(WebSocketMessage.ClientId, Payload)
```

<a id="sym-898923"></a>

## FWebSocketMessageHandler::HandleWebSocketEndEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 836 · function

```
void FWebSocketMessageHandler::HandleWebSocketEndEditorTransaction(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 836–852

```
838 Ветка препроцессора — #if WITH_EDITOR
839   Если (!GEditor)
841     Завершает вызов без значения
844   Объявляет — FRCWebSocketTransactionEndBody Body;
845   Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
847     Завершает вызов без значения
850   Вызывает EndClientTransaction(WebSocketMessage.ClientId, Body.TransactionId)
```

<a id="sym-898924"></a>

## FWebSocketMessageHandler::HandleWebSocketCompressionChange

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 854 · function

```
void FWebSocketMessageHandler::HandleWebSocketCompressionChange(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 854–872

```
856 Объявляет — FRCWebSocketCompressionChangeBody Body;
857 Если (!WebRemoteControlInternalUtils::DeserializeRequestPayload(WebSocketMessage.RequestPayload, nullptr, Body))
859   Завершает вызов без значения
863 Объявляет — FRCCompressionChangedEvent Event;
864 Записывает в Event.Mode значение Body.Mode
866 Объявляет — TArray<uint8> Payload;
867 Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
868 Вызывает Server->Send(WebSocketMessage.ClientId, Payload)
871 Вызывает Server->SetClientCompressionMode(WebSocketMessage.ClientId, Body.Mode)
```

<a id="sym-898925"></a>

## FWebSocketMessageHandler::ProcessChangedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 874 · function

```
void FWebSocketMessageHandler::ProcessChangedControllers()
```

AST · строки 874–919

```
877 Перебор — for (TTuple<FGuid, TMap<FGuid, TSet<FGuid>>>& Entry : PerFrameModifiedControllers)
879   Если (!ShouldProcessEventForPreset(Entry.Key) || !Entry.Value.Num())
881     Переходит к следующей итерации — continue;
884   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
885   Если (!Preset)
887     Переходит к следующей итерации — continue;
890   Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Broadcasting controllers changed event.", *Preset->GetName())
893   Перебор — for (const TPair<FGuid, TSet<FGuid>>& ClientToModifications : Entry.Value)
895     Объявляет — TMap<void*, TSet<FGuid>> ControllersIdByType;
896     Перебор — for (const FGuid& Id : ClientToModifications.Value)
898       Объявляет — void* ClassPtr = WebSocketMessageHandlerMiscUtils::GetPresetControllerClassPointer(Preset, Id);
899       Вызывает ControllersIdByType.FindOrAdd(ClassPtr).Emplace(Id)
903     Перебор — for (const TPair<void*, TSet<FGuid>>& ClassToEventsPair : ControllersIdByType)
905       Объявляет — const uint64 ClientSequenceNumber = GetSequenceNumber(ClientToModifications.Key);
907       Объявляет — TArray<uint8> WorkingBuffer;
908       Если (ClientToModifications.Value.Num() && WriteControllerChangeEventPayload(Preset, ClassToEventsPair.Value, ClientSequenceNumber, WorkingBuffer))
910         Объявляет — TArray<uint8> Payload;
911         Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Payload)
912         Вызывает Server->Send(ClientToModifications.Key, Payload)
918 Вызывает PerFrameModifiedControllers.Empty()
```

<a id="sym-898926"></a>

## FWebSocketMessageHandler::ProcessAddedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 921 · function

```
void FWebSocketMessageHandler::ProcessAddedControllers()
```

AST · строки 921–950

```
923 Перебор — for (const TPair<FGuid, TArray<FGuid>>& Entry : PerFrameAddedControllers)
925   Если (Entry.Value.Num() <= 0 || !ShouldProcessEventForPreset(Entry.Key))
927     Переходит к следующей итерации — continue;
930   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
931   Если (!Preset)
933     Переходит к следующей итерации — continue;
936   Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Broadcasting controllers added event.", *Preset->GetName())
938   Объявляет — FRCPresetDescription AddedControllerDescription;
939   Записывает в AddedControllerDescription.Name значение Preset->GetName()
940   Записывает в AddedControllerDescription.Path значение Preset->GetPathName()
941   Записывает в AddedControllerDescription.ID значение Preset->GetPresetId().ToString()
942   Вызывает Algo::Transform(Entry.Value, AddedControllerDescription.Controllers, [Preset](const FGuid& ControllerId){ return Preset->GetController(ControllerId); })
944   Объявляет — TArray<uint8> Payload;
945   Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetControllersAddedEvent { Preset->GetPresetName(), Preset->GetPresetId(), AddedControllerDescription }, Payload)
946   Вызывает BroadcastToPresetListeners(Entry.Key, Payload)
949 Вызывает PerFrameAddedControllers.Empty()
```

<a id="sym-898927"></a>

## FWebSocketMessageHandler::ProcessAddedControllers::__anon9f8de92e0102

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 942 · function

```
FWebSocketMessageHandler::ProcessAddedControllers::__anon9f8de92e0102(const FGuid& ControllerId)
```

Лямбда AST · строки 942–942

```
942 Захват лямбды — [Preset]
942 Возвращает Preset->GetController(ControllerId)
```

<a id="sym-898928"></a>

## FWebSocketMessageHandler::ProcessRemovedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 952 · function

```
void FWebSocketMessageHandler::ProcessRemovedControllers()
```

AST · строки 952–977

```
954 Перебор — for (const TPair<FGuid, TTuple<TArray<FGuid>, TArray<FName>>>& Entry : PerFrameRemovedControllers)
956   Если (Entry.Value.Key.Num() <= 0 || !ShouldProcessEventForPreset(Entry.Key))
958     Переходит к следующей итерации — continue;
961   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
962   Если (Preset == nullptr)
964     Переходит к следующей итерации — continue;
967   Вызывает ensure(Entry.Value.Key.Num() == Entry.Value.Value.Num())
969   Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Broadcasting controllers removed event.", *Preset->GetName())
971   Объявляет — TArray<uint8> Payload;
972   Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetControllersRemovedEvent{ Preset->GetPresetName(), Preset->GetPresetId(), Entry.Value.Value, Entry.Value.Key }, Payload)
973   Вызывает BroadcastToPresetListeners(Entry.Key, Payload)
976 Вызывает PerFrameRemovedControllers.Empty()
```

<a id="sym-898929"></a>

## FWebSocketMessageHandler::ProcessRenamedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 980 · function

```
void FWebSocketMessageHandler::ProcessRenamedControllers()
```

AST · строки 980–1003

```
982 Перебор — for (const TPair<FGuid, TArray<TTuple<FName, FName>>>& Entry : PerFrameRenamedControllers)
984   Если (Entry.Value.Num() <= 0 || !ShouldProcessEventForPreset(Entry.Key))
986     Переходит к следующей итерации — continue;
989   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
990   Если (Preset == nullptr)
992     Переходит к следующей итерации — continue;
995   Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Broadcasting controllers renamed event.", *Preset->GetName())
997   Объявляет — TArray<uint8> Payload;
998   Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetControllersRenamedEvent{Preset->GetPresetName(), Preset->GetPresetId(), Entry.Value}, Payload)
999   Вызывает BroadcastToPresetListeners(Entry.Key, Payload)
1002 Вызывает PerFrameRenamedControllers.Empty()
```

<a id="sym-898930"></a>

## FWebSocketMessageHandler::ProcessChangedProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1005 · function

```
void FWebSocketMessageHandler::ProcessChangedProperties()
```

AST · строки 1005–1058

```
1008 Перебор — for (const TPair<FGuid, TMap<FGuid, TSet<FGuid>>>& Entry : PerFrameModifiedProperties)
1010   Если (!ShouldProcessEventForPreset(Entry.Key) || !Entry.Value.Num())
1012     Переходит к следующей итерации — continue;
1015   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
1016   Если (!Preset)
1018     Переходит к следующей итерации — continue;
1021   Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "(%ls) Broadcasting properties changed event.", *Preset->GetName())
1024   Перебор — for (const TPair<FGuid, TSet<FGuid>>& ClientToEventsPair : Entry.Value)
1027     Объявляет — TMap<void*, TSet<FGuid>> PropertyIdsByType;
1028     Перебор — for (const FGuid& Id : ClientToEventsPair.Value)
1030       Объявляет — void* ClassPointer = WebSocketMessageHandlerMiscUtils::GetPresetPropertyClassPointer(Preset, Id);
1031       Вызывает PropertyIdsByType.FindOrAdd(ClassPointer).Emplace(Id)
1035     Перебор — for (const TPair<void*, TSet<FGuid>>& ClassToEventsPair : PropertyIdsByType)
1037       Объявляет — const int64 SequenceNumber = GetSequenceNumber(ClientToEventsPair.Key);
1040       Если (ClassToEventsPair.Key == FBoolProperty::StaticClass())
1042         Вызывает SendBoolProperties(Preset, ClientToEventsPair.Key, ClassToEventsPair.Value, SequenceNumber)
1043         Переходит к следующей итерации — continue;
1046       Объявляет — TArray<uint8> WorkingBuffer;
1047       Если (ClientToEventsPair.Value.Num() && WritePropertyChangeEventPayload(Preset, { ClassToEventsPair.Value }, SequenceNumber, WorkingBuffer))
1049         Объявляет — TArray<uint8> Payload;
1050         Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Payload)
1051         Вызывает Server->Send(ClientToEventsPair.Key, Payload)
1057 Вызывает PerFrameModifiedProperties.Empty()
```

<a id="sym-898931"></a>

## FWebSocketMessageHandler::ProcessChangedActorProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1060 · function

```
void FWebSocketMessageHandler::ProcessChangedActorProperties()
```

AST · строки 1060–1092

```
1063 Перебор — for (const TPair<FGuid, TMap<FGuid, TMap<FRemoteControlActor, TArray<FRCObjectReference>>>>& Entry : PerFrameActorPropertyChanged)
1065   Если (!ShouldProcessEventForPreset(Entry.Key) || !Entry.Value.Num())
1067     Переходит к следующей итерации — continue;
1070   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
1071   Если (!Preset)
1073     Переходит к следующей итерации — continue;
1077   Перебор — for (const TPair<FGuid, TMap<FRemoteControlActor, TArray<FRCObjectReference>>>& ClientToModifications : Entry.Value)
1079     Объявляет — TArray<uint8> WorkingBuffer;
1080     Объявляет — FMemoryWriter Writer(WorkingBuffer);
1082     Если (ClientToModifications.Value.Num() && WriteActorPropertyChangePayload(Preset, ClientToModifications.Value, Writer))
1084       Объявляет — TArray<uint8> Payload;
1085       Вызывает WebRemoteControlUtils::ConvertToUTF8(WorkingBuffer, Payload)
1086       Вызывает Server->Send(ClientToModifications.Key, Payload)
1091 Вызывает PerFrameActorPropertyChanged.Empty()
```

<a id="sym-898932"></a>

## FWebSocketMessageHandler::OnPropertyExposed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1094 · function

```
void FWebSocketMessageHandler::OnPropertyExposed(URemoteControlPreset * Owner,const FGuid & EntityId)
```

AST · строки 1094–1122

```
1096 Если (Owner == nullptr)
1098   Завершает вызов без значения
1101 Если (PresetNotificationMap.Num() <= 0)
1103   Завершает вызов без значения
1107 Объявляет — TTuple<TArray<FGuid>, TArray<FName>>& Entries = CacheUndoRedoAddedRemovedProperties.FindOrAdd(Owner->GetPresetId());
1108 Вызывает Entries.Key.AddUnique(EntityId)
1110 Если (const TSharedPtr<FRemoteControlEntity> Entity = Owner->GetExposedEntity(EntityId).Pin())
1112   Вызывает Entries.Value.AddUnique(Entity->GetLabel())
1114 Иначе
1117   Вызывает Entries.Value.AddUnique(FName(EntityId.ToString()))
1121 Вызывает PerFrameAddedProperties.FindOrAdd(Owner->GetPresetId()).AddUnique(EntityId)
```

<a id="sym-898933"></a>

## FWebSocketMessageHandler::OnPresetExposedPropertiesModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1124 · function

```
void FWebSocketMessageHandler::OnPresetExposedPropertiesModified(URemoteControlPreset * Owner,const TSet<FGuid> & ModifiedPropertyIds)
```

AST · строки 1124–1164

```
1126 Если (Owner == nullptr)
1128   Завершает вызов без значения
1131 Если (PresetNotificationMap.Num() <= 0)
1133   Завершает вызов без значения
1137 Объявляет — TMap<FGuid, TSet<FGuid>>& EventsForClient = PerFrameModifiedProperties.FindOrAdd(Owner->GetPresetId());
1139 Если (TArray<FGuid>* SubscribedClients = PresetNotificationMap.Find(Owner->GetPresetId()))
1141   Перебор — for (const FGuid& ModifiedPropertyId : ModifiedPropertyIds)
1146     Если (!PropertiesManuallyNotifiedThisFrame.Contains(ModifiedPropertyId))
1148       Перебор — for (const FGuid& Client : *SubscribedClients)
1150         Если (Client != ActingClientId || !ClientConfigMap.FindChecked(Client).bIgnoreRemoteChanges)
1152           Вызывает EventsForClient.FindOrAdd(Client).Append(ModifiedPropertyIds)
1156     Иначе
1160       Вызывает PropertiesManuallyNotifiedThisFrame.Remove(ModifiedPropertyId)
```

<a id="sym-898934"></a>

## FWebSocketMessageHandler::OnPropertyUnexposed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1166 · function

```
void FWebSocketMessageHandler::OnPropertyUnexposed(URemoteControlPreset * Owner,const FGuid & EntityId)
```

AST · строки 1166–1210

```
1168 Если (Owner == nullptr)
1170   Завершает вызов без значения
1173 Если (PresetNotificationMap.Num() <= 0)
1175   Завершает вызов без значения
1178 Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = Owner->GetExposedEntity(EntityId).Pin();
1179 Объявляет — TPair<TArray<FGuid>, TArray<FName>>& Entries = PerFrameRemovedProperties.FindOrAdd(Owner->GetPresetId());
1182 Вызывает Entries.Key.AddUnique(EntityId)
1183 Объявляет — bool bLabelSet = false;
1185 Если (Entity.IsValid())
1187   Вызывает Entries.Value.AddUnique(Entity->GetLabel())
1188   Записывает в bLabelSet значение true
1190 Иначе
1194   Если (TPair<TArray<FGuid>, TArray<FName>>* CachedProperties = CacheUndoRedoAddedRemovedProperties.Find(Owner->GetPresetId()))
1196     Объявляет — const int32 Index = CachedProperties->Key.IndexOfByKey(EntityId);
1197     Если (Index != INDEX_NONE && CachedProperties->Value.IsValidIndex(Index))
1199       Вызывает Entries.Value.AddUnique(CachedProperties->Value[Index])
1200       Записывает в bLabelSet значение true
1206 Если (!bLabelSet)
1208   Вызывает Entries.Value.AddUnique(FName(EntityId.ToString()))
```

<a id="sym-898935"></a>

## FWebSocketMessageHandler::OnFieldRenamed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1212 · function

```
void FWebSocketMessageHandler::OnFieldRenamed(URemoteControlPreset * Owner,FName OldFieldLabel,FName NewFieldLabel)
```

AST · строки 1212–1236

```
1214 Если (Owner == nullptr)
1216   Завершает вызов без значения
1219 Если (PresetNotificationMap.Num() <= 0)
1221   Завершает вызов без значения
1225 Если (TPair<TArray<FGuid>, TArray<FName>>* CachedProperties = CacheUndoRedoAddedRemovedProperties.Find(Owner->GetPresetId()))
1227   Объявляет — const int32 Index = CachedProperties->Value.IndexOfByKey(OldFieldLabel);
1228   Если (Index != INDEX_NONE)
1230     Записывает в CachedProperties->Value[Index] значение NewFieldLabel
1235 Вызывает PerFrameRenamedFields.FindOrAdd(Owner->GetPresetId()).AddUnique(TTuple<FName, FName>(OldFieldLabel, NewFieldLabel))
```

<a id="sym-898936"></a>

## FWebSocketMessageHandler::OnMetadataModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1238 · function

```
void FWebSocketMessageHandler::OnMetadataModified(URemoteControlPreset * Owner)
```

AST · строки 1238–1253

```
1241 Если (Owner == nullptr)
1243   Завершает вызов без значения
1246 Если (PresetNotificationMap.Num() <= 0)
1248   Завершает вызов без значения
1252 Вызывает PerFrameModifiedMetadata.Add(Owner->GetPresetId())
```

<a id="sym-898937"></a>

## FWebSocketMessageHandler::OnActorPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1255 · function

```
void FWebSocketMessageHandler::OnActorPropertyChanged(URemoteControlPreset * Owner,FRemoteControlActor & Actor,UObject * ModifiedObject,FProperty * ModifiedProperty)
```

AST · строки 1255–1297

```
1257 Если (Owner == nullptr)
1259   Завершает вызов без значения
1262 Если (PresetNotificationMap.Num() <= 0)
1264   Завершает вызов без значения
1267 Объявляет — FRCFieldPathInfo FieldPath { ModifiedProperty->GetName() };
1268 Если (!FieldPath.Resolve(ModifiedObject))
1270   Завершает вызов без значения
1273 Объявляет — FRCObjectReference Ref;
1274 Записывает в Ref.Object значение ModifiedObject
1275 Записывает в Ref.Property значение ModifiedProperty
1276 Записывает в Ref.ContainerAdress значение FieldPath.GetResolvedData().ContainerAddress
1277 Записывает в Ref.ContainerType значение FieldPath.GetResolvedData().Struct
1278 Записывает в Ref.PropertyPathInfo значение MoveTemp(FieldPath)
1279 Записывает в Ref.Access значение ERCAccess::READ_ACCESS
1283 Объявляет — TMap<FGuid, TMap<FRemoteControlActor, TArray<FRCObjectReference>>>& EventsForClient = PerFrameActorPropertyChanged.FindOrAdd(Owner->GetPresetId());
1286 Если (TArray<FGuid>* SubscribedClients = PresetNotificationMap.Find(Owner->GetPresetId()))
1288   Перебор — for (const FGuid& Client : *SubscribedClients)
1290     Если (Client != ActingClientId)
1292       Объявляет — TMap<FRemoteControlActor, TArray<FRCObjectReference>>& ModifiedPropertiesPerActor = EventsForClient.FindOrAdd(Client);
1293       Вызывает ModifiedPropertiesPerActor.FindOrAdd(Actor).AddUnique(Ref)
```

<a id="sym-898938"></a>

## FWebSocketMessageHandler::OnEntitiesModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1299 · function

```
void FWebSocketMessageHandler::OnEntitiesModified(URemoteControlPreset * Owner,const TSet<FGuid> & ModifiedEntities)
```

AST · строки 1299–1310

```
1302 Если (!Owner || ModifiedEntities.Num() == 0)
1304   Завершает вызов без значения
1307 Объявляет — TArray<uint8> Payload;
1308 Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetEntitiesModifiedEvent{Owner, ModifiedEntities.Array()}, Payload)
1309 Вызывает BroadcastToPresetListeners(Owner->GetPresetId(), Payload)
```

<a id="sym-898939"></a>

## FWebSocketMessageHandler::OnLayoutModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1312 · function

```
void FWebSocketMessageHandler::OnLayoutModified(URemoteControlPreset * Owner)
```

AST · строки 1312–1326

```
1314 Если (Owner == nullptr)
1316   Завершает вызов без значения
1319 Если (PresetNotificationMap.Num() <= 0)
1321   Завершает вызов без значения
1325 Вызывает PerFrameModifiedPresetLayouts.Add(Owner->GetPresetId())
```

<a id="sym-898940"></a>

## FWebSocketMessageHandler::OnConnectionClosedCallback

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1328 · function

```
void FWebSocketMessageHandler::OnConnectionClosedCallback(FGuid ClientId)
```

AST · строки 1328–1386

```
1331 Цикл — for (auto Iter = PresetNotificationMap.CreateIterator(); Iter; ++Iter)
1333   Вызывает Iter.Value().Remove(ClientId)
1337 Объявляет — TArray<TWeakObjectPtr<UClass>> WatchedClasses;
1338 Вызывает ActorNotificationMap.GenerateKeyArray(WatchedClasses)
1340 Перебор — for (const TWeakObjectPtr<UClass>& WatchedClass : WatchedClasses)
1342   Вызывает UnregisterClientForActorClass(ClientId, WatchedClass.Get())
1345 Объявляет — IRemoteControlModule& RemoteControl = IRemoteControlModule::Get();
1348 Цикл — for (auto Iter = TransientPresetAutoDestroyClients.CreateIterator(); Iter; ++Iter)
1350   Объявляет — const FGuid& PresetId = Iter.Key();
1351   Объявляет — TArray<FGuid>& ClientList = Iter.Value();
1353   Вызывает ClientList.Remove(ClientId)
1354   Если (ClientList.IsEmpty())
1356     Вызывает RemoteControl.DestroyTransientPreset(PresetId)
1357     Вызывает PresetNotificationMap.Remove(PresetId)
1358     Вызывает Iter.RemoveCurrent()
1364 Объявляет — TSet<FGuid> TransactionGuidsToEnd;
1365 Цикл — for (auto Iter = ClientsByTransactionGuid.CreateIterator(); Iter; ++Iter)
1367   Объявляет — TMap<FGuid, FDateTime>& Clients = Iter.Value();
1368   Если (Clients.Remove(ClientId))
1372     Вызывает TransactionGuidsToEnd.Add(Iter.Key())
1376 Перебор — for (const FGuid& TransactionGuid : TransactionGuidsToEnd)
1378   Вызывает IRemoteControlModule::Get().EndManualEditorTransaction(TransactionGuid)
1381 Вызывает TransactionIdsByClientId.Remove(ClientId)
1384 Вызывает ClientConfigMap.Remove(ClientId)
1385 Вызывает ClientSequenceNumbers.Remove(ClientId)
```

<a id="sym-898941"></a>

## FWebSocketMessageHandler::OnEndFrame

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1388 · function

```
void FWebSocketMessageHandler::OnEndFrame()
```

AST · строки 1388–1418

```
1390 Операция — PropertyNotificationFrameCounter++
1392 Если (PropertyNotificationFrameCounter >= CVarWebRemoteControlFramesBetweenPropertyNotifications.GetValueOnGameThread())
1394   Ветка препроцессора — #if WITH_EDITOR
1395     Вызывает TimeOutTransactions()
1399   Если (PresetNotificationMap.Num() <= 0 && ActorNotificationMap.Num() <= 0)
1401     Завершает вызов без значения
1404   Записывает в PropertyNotificationFrameCounter значение 0
1405   Вызывает ProcessChangedProperties()
1406   Вызывает ProcessChangedActorProperties()
1407   Вызывает ProcessRemovedProperties()
1408   Вызывает ProcessAddedProperties()
1409   Вызывает ProcessRenamedFields()
1410   Вызывает ProcessModifiedMetadata()
1411   Вызывает ProcessModifiedPresetLayouts()
1412   Вызывает ProcessActorChanges()
1413   Вызывает ProcessAddedControllers()
1414   Вызывает ProcessChangedControllers()
1415   Вызывает ProcessRenamedControllers()
1416   Вызывает ProcessRemovedControllers()
```

<a id="sym-898942"></a>

## FWebSocketMessageHandler::OnControllerAdded

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1420 · function

```
void FWebSocketMessageHandler::OnControllerAdded(URemoteControlPreset * Owner,FName NewControllerName,const FGuid & EntityId)
```

AST · строки 1420–1433

```
1422 Если (Owner == nullptr)
1424   Завершает вызов без значения
1427 Если (PresetNotificationMap.Num() <= 0)
1429   Завершает вызов без значения
1432 Вызывает PerFrameAddedControllers.FindOrAdd(Owner->GetPresetId()).AddUnique(EntityId)
```

<a id="sym-898943"></a>

## FWebSocketMessageHandler::OnControllerRemoved

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1435 · function

```
void FWebSocketMessageHandler::OnControllerRemoved(URemoteControlPreset * Owner,const FGuid & EntityId)
```

AST · строки 1435–1454

```
1437 Если (Owner == nullptr)
1439   Завершает вызов без значения
1442 Если (PresetNotificationMap.Num() <= 0)
1444   Завершает вызов без значения
1447 Объявляет — const URCVirtualPropertyBase* Controller = Owner->GetController(EntityId);
1448 Вызывает check(Controller)
1451 Объявляет — TTuple<TArray<FGuid>, TArray<FName>>& Entries = PerFrameRemovedControllers.FindOrAdd(Owner->GetPresetId());
1452 Вызывает Entries.Key.AddUnique(EntityId)
1453 Вызывает Entries.Value.AddUnique(Controller->DisplayName)
```

<a id="sym-898944"></a>

## FWebSocketMessageHandler::OnControllerRenamed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1456 · function

```
void FWebSocketMessageHandler::OnControllerRenamed(URemoteControlPreset * Owner,FName OldControllerLabel,FName NewControllerLabel)
```

AST · строки 1456–1469

```
1458 Если (Owner == nullptr)
1460   Завершает вызов без значения
1463 Если (PresetNotificationMap.Num() <= 0)
1465   Завершает вызов без значения
1468 Вызывает PerFrameRenamedControllers.FindOrAdd(Owner->GetPresetId()).AddUnique(TTuple<FName, FName>(OldControllerLabel, NewControllerLabel))
```

<a id="sym-898945"></a>

## FWebSocketMessageHandler::OnControllerModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1471 · function

```
void FWebSocketMessageHandler::OnControllerModified(URemoteControlPreset * Owner,const TSet<FGuid> & ModifiedControllerIds)
```

AST · строки 1471–1482

```
1474 Если (!Owner || ModifiedControllerIds.Num() == 0)
1476   Завершает вызов без значения
1479 Объявляет — TArray<uint8> Payload;
1480 Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetControllersModifiedEvent{Owner, ModifiedControllerIds.Array()}, Payload)
1481 Вызывает BroadcastToPresetListeners(Owner->GetPresetId(), Payload)
```

<a id="sym-898946"></a>

## FWebSocketMessageHandler::TimeOutTransactions

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1485 · function

```
void FWebSocketMessageHandler::TimeOutTransactions()
```

AST · строки 1485–1507

```
1487 Объявляет — TArray<TPair<FGuid, int32>> TransactionsToEnd;
1488 Объявляет — const FDateTime TimeoutCutoff = FDateTime::Now() - FTimespan::FromSeconds(CVarWebRemoteControlManualTransactionTimeout.GetValueOnGameThread());
1490 Перебор — for (const TPair<FGuid, TMap<FGuid, FDateTime>>& TransactionClientsPair : ClientsByTransactionGuid)
1492   Перебор — for (const TPair<FGuid, FDateTime>& ClientTimePair : TransactionClientsPair.Value)
1494     Если (ClientTimePair.Value < TimeoutCutoff)
1497       Вызывает TransactionsToEnd.Add({ ClientTimePair.Key, GetClientTransactionId(ClientTimePair.Key, TransactionClientsPair.Key) })
1503 Перебор — for (const auto& TransactionIterator : TransactionsToEnd)
1505   Вызывает EndClientTransaction(TransactionIterator.Key, TransactionIterator.Value)
```

<a id="sym-898947"></a>

## FWebSocketMessageHandler::ProcessAddedProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1510 · function

```
void FWebSocketMessageHandler::ProcessAddedProperties()
```

AST · строки 1510–1551

```
1512 Перебор — for (const TPair<FGuid, TArray<FGuid>>& Entry : PerFrameAddedProperties)
1514   Если (Entry.Value.Num() <= 0 || !ShouldProcessEventForPreset(Entry.Key))
1516     Переходит к следующей итерации — continue;
1519   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
1520   Если (Preset == nullptr)
1522     Переходит к следующей итерации — continue;
1525   Объявляет — FRCPresetDescription AddedPropertiesDescription;
1526   Записывает в AddedPropertiesDescription.Name значение Preset->GetName()
1527   Записывает в AddedPropertiesDescription.Path значение Preset->GetPathName()
1528   Записывает в AddedPropertiesDescription.ID значение Preset->GetPresetId().ToString()
1530   Объявляет — TMap<FRemoteControlPresetGroup*, TArray<FGuid>> GroupedNewFields;
1532   Перебор — for (const FGuid& Id : Entry.Value)
1534     Если (FRemoteControlPresetGroup* Group = Preset->Layout.FindGroupFromField(Id))
1536       Вызывает GroupedNewFields.FindOrAdd(Group).Add(Id)
1540   Перебор — for (const TTuple<FRemoteControlPresetGroup*, TArray<FGuid>>& Tuple : GroupedNewFields)
1542     Вызывает AddedPropertiesDescription.Groups.Emplace(Preset, *Tuple.Key, Tuple.Value)
1545   Объявляет — TArray<uint8> Payload;
1546   Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetFieldsAddedEvent{ Preset->GetPresetName(), Preset->GetPresetId(), AddedPropertiesDescription }, Payload)
1547   Вызывает BroadcastToPresetListeners(Entry.Key, Payload)
1550 Вызывает PerFrameAddedProperties.Empty()
```

<a id="sym-898948"></a>

## FWebSocketMessageHandler::ProcessRemovedProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1553 · function

```
void FWebSocketMessageHandler::ProcessRemovedProperties()
```

AST · строки 1553–1576

```
1555 Перебор — for (const TPair<FGuid, TTuple<TArray<FGuid>, TArray<FName>>>& Entry : PerFrameRemovedProperties)
1557   Если (Entry.Value.Key.Num() <= 0 || !ShouldProcessEventForPreset(Entry.Key))
1559     Переходит к следующей итерации — continue;
1562   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
1563   Если (Preset == nullptr)
1565     Переходит к следующей итерации — continue;
1568   Вызывает ensure(Entry.Value.Key.Num() == Entry.Value.Value.Num())
1570   Объявляет — TArray<uint8> Payload;
1571   Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetFieldsRemovedEvent{ Preset->GetPresetName(), Preset->GetPresetId(), Entry.Value.Value, Entry.Value.Key }, Payload)
1572   Вызывает BroadcastToPresetListeners(Entry.Key, Payload)
1575 Вызывает PerFrameRemovedProperties.Empty()
```

<a id="sym-898949"></a>

## FWebSocketMessageHandler::ProcessRenamedFields

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1578 · function

```
void FWebSocketMessageHandler::ProcessRenamedFields()
```

AST · строки 1578–1599

```
1580 Перебор — for (const TPair<FGuid, TArray<TTuple<FName, FName>>>& Entry : PerFrameRenamedFields)
1582   Если (Entry.Value.Num() <= 0 || !ShouldProcessEventForPreset(Entry.Key))
1584     Переходит к следующей итерации — continue;
1587   Объявляет — URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry.Key);
1588   Если (Preset == nullptr)
1590     Переходит к следующей итерации — continue;
1593   Объявляет — TArray<uint8> Payload;
1594   Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetFieldsRenamedEvent{Preset->GetPresetName(), Preset->GetPresetId(), Entry.Value}, Payload)
1595   Вызывает BroadcastToPresetListeners(Entry.Key, Payload)
1598 Вызывает PerFrameRenamedFields.Empty()
```

<a id="sym-898950"></a>

## FWebSocketMessageHandler::ProcessModifiedMetadata

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1601 · function

```
void FWebSocketMessageHandler::ProcessModifiedMetadata()
```

AST · строки 1601–1617

```
1603 Перебор — for (const FGuid& Entry : PerFrameModifiedMetadata)
1605   Если (ShouldProcessEventForPreset(Entry))
1607     Если (URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry))
1609       Объявляет — TArray<uint8> Payload;
1610       Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetMetadataModified{ Preset }, Payload)
1611       Вызывает BroadcastToPresetListeners(Entry, Payload)
1616 Вызывает PerFrameModifiedMetadata.Empty()
```

<a id="sym-898951"></a>

## FWebSocketMessageHandler::ProcessModifiedPresetLayouts

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1619 · function

```
void FWebSocketMessageHandler::ProcessModifiedPresetLayouts()
```

AST · строки 1619–1635

```
1621 Перебор — for (const FGuid& Entry : PerFrameModifiedPresetLayouts)
1623   Если (ShouldProcessEventForPreset(Entry))
1625     Если (URemoteControlPreset* Preset = IRemoteControlModule::Get().ResolvePreset(Entry))
1627       Объявляет — TArray<uint8> Payload;
1628       Вызывает WebRemoteControlUtils::SerializeMessage(FRCPresetLayoutModified{ Preset }, Payload)
1629       Вызывает BroadcastToPresetListeners(Entry, Payload)
1634 Вызывает PerFrameModifiedPresetLayouts.Empty()
```

<a id="sym-898952"></a>

## FWebSocketMessageHandler::ProcessActorChanges

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1637 · function

```
void FWebSocketMessageHandler::ProcessActorChanges()
```

AST · строки 1637–1719

```
1640 Объявляет — TArray<UClass*, TInlineAllocator<8>> ChangedClasses;
1641 Объявляет — TArray<const FDeletedActorsData*> DeletedClasses;
1643 Перебор — for (const TPair<TWeakObjectPtr<UClass>, TArray<TWeakObjectPtr<AActor>>>& AddedPair : PerFrameActorsAdded)
1645   Если (AddedPair.Key.IsValid())
1647     Вызывает ChangedClasses.AddUnique(AddedPair.Key.Get())
1651 Перебор — for (const TPair<TWeakObjectPtr<UClass>, TArray<TWeakObjectPtr<AActor>>>& RenamedPair : PerFrameActorsRenamed)
1653   Если (RenamedPair.Key.IsValid())
1655     Вызывает ChangedClasses.AddUnique(RenamedPair.Key.Get())
1659 Перебор — for (const TPair<TWeakObjectPtr<UClass>, FDeletedActorsData>& DeletedPair : PerFrameActorsDeleted)
1661   Если (DeletedPair.Key.IsValid())
1663     Вызывает ChangedClasses.AddUnique(DeletedPair.Key.Get())
1665   Иначе
1668     Вызывает DeletedClasses.Add(&DeletedPair.Value)
1672 Если (ChangedClasses.Num() == 0 && DeletedClasses.Num() == 0)
1674   Завершает вызов без значения
1678 Объявляет — TMap<FString, FRCActorsChangedData> ChangesByClassPath;
1681 Объявляет — TMap<FGuid, TArray<FString>> ClientsToNotify;
1684 Перебор — for (UClass* ActorClass : ChangedClasses)
1686   Вызывает GatherActorChangesForClass(ActorClass, ChangesByClassPath, ClientsToNotify)
1690 Перебор — for (const FDeletedActorsData* DeletedActorsData : DeletedClasses)
1692   Вызывает GatherActorChangesForDeletedClass(DeletedActorsData, ChangesByClassPath, ClientsToNotify)
1696 Перебор — for (const TPair<FGuid, TArray<FString>>& ClientData : ClientsToNotify)
1698   Объявляет — FRCActorsChangedEvent Event;
1700   Перебор — for (const FString& ActorClassPath : ClientData.Value)
1702     Объявляет — const FRCActorsChangedData* ChangeData = ChangesByClassPath.Find(ActorClassPath);
1703     Если (!ensureMsgf(ChangeData != nullptr, TEXT("Found no change data for an actor class that supposedly has changes")))
1705       Переходит к следующей итерации — continue;
1708     Вызывает Event.Changes.Add(ActorClassPath, *ChangeData)
1711   Объявляет — TArray<uint8> Payload;
1712   Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
1713   Вызывает Server->Send(ClientData.Key, Payload)
1716 Вызывает PerFrameActorsAdded.Empty()
1717 Вызывает PerFrameActorsRenamed.Empty()
1718 Вызывает PerFrameActorsDeleted.Empty()
```

<a id="sym-898953"></a>

## FWebSocketMessageHandler::GatherActorChangesForClass

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1721 · function

```
void FWebSocketMessageHandler::GatherActorChangesForClass(UClass * ActorClass,TMap<FString,FRCActorsChangedData> & OutChangesByClassPath,TMap<FGuid,TArray<FString>> & OutClientsToNotify)
```

AST · строки 1721–1771

```
1724 Объявляет — const FWatchedClassData* WatchedData = ActorNotificationMap.Find(ActorClass);
1726 Если (WatchedData == nullptr)
1730   Завершает вызов без значения
1734 Объявляет — const FString ActorClassPath = ActorClass->GetPathName();
1735 Перебор — for (const FGuid& ClientId : WatchedData->Clients)
1737   Вызывает OutClientsToNotify.FindOrAdd(ClientId).AddUnique(ActorClassPath)
1740 Объявляет — FRCActorsChangedData& ChangeData = OutChangesByClassPath.Add(ActorClassPath);
1743 Если (const TArray<TWeakObjectPtr<AActor>>* AddedActors = PerFrameActorsAdded.Find(ActorClass))
1745   Перебор — for (const TWeakObjectPtr<AActor>& Actor : *AddedActors)
1747     Если (Actor.IsValid())
1749       Вызывает ChangeData.AddedActors.Add(FRCActorDescription(Actor.Get()))
1755 Если (const TArray<TWeakObjectPtr<AActor>>* RenamedActors = PerFrameActorsRenamed.Find(ActorClass))
1757   Перебор — for (const TWeakObjectPtr<AActor>& Actor : *RenamedActors)
1759     Если (Actor.IsValid())
1761       Вызывает ChangeData.RenamedActors.Add(FRCActorDescription(Actor.Get()))
1767 Если (const FDeletedActorsData* DeletedActorsData = PerFrameActorsDeleted.Find(ActorClass))
1769   Записывает в ChangeData.DeletedActors значение DeletedActorsData->Actors
```

<a id="sym-898954"></a>

## FWebSocketMessageHandler::GatherActorChangesForDeletedClass

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1773 · function

```
void FWebSocketMessageHandler::GatherActorChangesForDeletedClass(const FWebSocketMessageHandler::FDeletedActorsData * DeletedActorsData,TMap<FString,FRCActorsChangedData> & OutChangesByClassPath,TMap<FGuid,TArray<FString>> & OutClientsToNotify)
```

AST · строки 1773–1805

```
1776 Объявляет — const FString& ActorClassPath = DeletedActorsData->ClassPath;
1778 Объявляет — FRCActorsChangedData& ChangeData = OutChangesByClassPath.Add(ActorClassPath);
1779 Записывает в ChangeData.DeletedActors значение DeletedActorsData->Actors
1783 Объявляет — const TArray<FGuid>* WatchingClients = nullptr;
1785 Цикл — for (auto It = ActorNotificationMap.CreateConstIterator(); It; ++It)
1787   Если (It->Value.CachedPath == ActorClassPath)
1789     Записывает в WatchingClients значение &It->Value.Clients
1790     Выходит из ближайшего цикла или switch — break;
1794 Если (!WatchingClients)
1798   Завершает вызов без значения
1801 Перебор — for (const FGuid& ClientId : *WatchingClients)
1803   Вызывает OutClientsToNotify.FindOrAdd(ClientId).AddUnique(ActorClassPath)
```

<a id="sym-898955"></a>

## FWebSocketMessageHandler::BroadcastToPresetListeners

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1807 · function

```
void FWebSocketMessageHandler::BroadcastToPresetListeners(const FGuid & TargetPresetId,const TArray<uint8> & Payload)
```

AST · строки 1807–1814

```
1809 Объявляет — const TArray<FGuid>& Listeners = PresetNotificationMap.FindChecked(TargetPresetId);
1810 Перебор — for (const FGuid& Listener : Listeners)
1812   Вызывает Server->Send(Listener, Payload)
```

<a id="sym-898956"></a>

## FWebSocketMessageHandler::ShouldProcessEventForPreset

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1816 · function

```
bool FWebSocketMessageHandler::ShouldProcessEventForPreset(const FGuid & PresetId) const
```

AST · строки 1816–1819

```
1818 Возвращает PresetNotificationMap.Contains(PresetId) && PresetNotificationMap[PresetId].Num() > 0
```

<a id="sym-898957"></a>

## FWebSocketMessageHandler::WriteControllerChangeEventPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1821 · function

```
bool FWebSocketMessageHandler::WriteControllerChangeEventPayload(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds,int64 InSequenceNumber,TArray<uint8> & OutBuffer)
```

AST · строки 1821–1848

```
1823 Объявляет — bool bHasController = false;
1825 Объявляет — TArray<FStructOnScope*> ControllerValueOnScope;
1826 Перебор — for (const FGuid& ControllerId : InModifiedControllerIds)
1828   Если (URCVirtualPropertySelfContainer* Controller = Cast<URCVirtualPropertySelfContainer>(InPreset->GetController(ControllerId)))
1830     Записывает в bHasController значение true
1832     Если (FStructOnScope* ControllerStructOnScope = Controller->CreateStructOnScope().Get())
1834       Вызывает ControllerValueOnScope.Add(ControllerStructOnScope)
1839 Если (ControllerValueOnScope.Num())
1841   Объявляет — FStructOnScope ValueStructOnScope = WebSocketMessageHandlerStructUtils::CreatePresetControllerChangedStructOnScope(InPreset, ControllerValueOnScope, InSequenceNumber);
1843   Объявляет — FMemoryWriter Writer(OutBuffer);
1844   Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(ValueStructOnScope, Writer)
1847 Возвращает bHasController
```

<a id="sym-898958"></a>

## FWebSocketMessageHandler::WritePropertyChangeEventPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1850 · function

```
bool FWebSocketMessageHandler::WritePropertyChangeEventPayload(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedPropertyIds,int64 InSequenceNumber,TArray<uint8> & OutBuffer)
```

AST · строки 1850–1880

```
1852 Объявляет — bool bHasProperty = false;
1854 Объявляет — TArray<FStructOnScope> PropValuesOnScope;
1855 Перебор — for (const FGuid& RCPropertyId : InModifiedPropertyIds)
1857   Объявляет — FRCObjectReference ObjectRef;
1858   Если (TSharedPtr<FRemoteControlProperty> RCProperty = InPreset->GetExposedEntity<FRemoteControlProperty>(RCPropertyId).Pin())
1860     Если (RCProperty->IsBound())
1862       Если (IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::READ_ACCESS, RCProperty->GetBoundObjects()[0], RCProperty->FieldPathInfo.ToString(), ObjectRef))
1864         Записывает в bHasProperty значение true
1865         Вызывает PropValuesOnScope.Add(WebSocketMessageHandlerStructUtils::CreatePropertyValueOnScope(RCProperty, ObjectRef))
1871 Если (PropValuesOnScope.Num())
1873   Объявляет — FStructOnScope FieldsChangedEventOnScope = WebSocketMessageHandlerStructUtils::CreatePresetFieldsChangedStructOnScope(InPreset, PropValuesOnScope, InSequenceNumber);
1875   Объявляет — FMemoryWriter Writer(OutBuffer);
1876   Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(FieldsChangedEventOnScope, Writer)
1879 Возвращает bHasProperty
```

<a id="sym-898959"></a>

## FWebSocketMessageHandler::SendBoolProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1882 · function

```
void FWebSocketMessageHandler::SendBoolProperties(URemoteControlPreset * InPreset,const FGuid & InTargetClientId,const TSet<FGuid> & InModifiedPropertyIds,int64 InSequenceNumber)
```

AST · строки 1882–1907

```
1885 Если (!InModifiedPropertyIds.IsEmpty())
1887   Если (TSharedPtr<FRemoteControlProperty> RCProperty = InPreset->GetExposedEntity<FRemoteControlProperty>(InModifiedPropertyIds.Array()[0]).Pin())
1889     Если (const FProperty* Property = RCProperty->GetProperty())
1891       Если (Property->IsA<FBoolProperty>())
1893         Перебор — for (FGuid ModifiedPropertyId : InModifiedPropertyIds)
1895           Объявляет — TArray<uint8> BoolsWorkingBuffer;
1896           Если (WritePropertyChangeEventPayload(InPreset, { ModifiedPropertyId }, InSequenceNumber, BoolsWorkingBuffer))
1898             Объявляет — TArray<uint8> Payload;
1899             Вызывает WebRemoteControlUtils::ConvertToUTF8(BoolsWorkingBuffer, Payload)
1900             Вызывает Server->Send(InTargetClientId, Payload)
```

<a id="sym-898960"></a>

## FWebSocketMessageHandler::WriteActorPropertyChangePayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1910 · function

```
bool FWebSocketMessageHandler::WriteActorPropertyChangePayload(URemoteControlPreset * InPreset,const TMap<FRemoteControlActor,TArray<FRCObjectReference>> & InModifications,FMemoryWriter & InWriter)
```

AST · строки 1910–1947

```
1912 Объявляет — bool bHasProperty = false;
1914 Объявляет — TArray<FStructOnScope> ModifiedActorsOnScope;
1916 Перебор — for (const TPair<FRemoteControlActor, TArray<FRCObjectReference>>& Pair : InModifications)
1918   Если (AActor* ModifiedActor = Cast<AActor>(Pair.Key.Path.ResolveObject()))
1920     Объявляет — TArray<FStructOnScope> PropertyValuesOnScope;
1922     Перебор — for (const FRCObjectReference& Ref : Pair.Value)
1924       Объявляет — const FProperty* Property = Ref.Property.Get();
1926       Если (Property && Ref.IsValid())
1928         Записывает в bHasProperty значение true
1929         Вызывает PropertyValuesOnScope.Add(WebSocketMessageHandlerStructUtils::CreateActorPropertyValueOnScope(InPreset, Ref))
1933     Если (PropertyValuesOnScope.Num())
1935       Вызывает ModifiedActorsOnScope.Add(WebSocketMessageHandlerStructUtils::CreateModifiedActorStructOnScope(InPreset, Pair.Key, PropertyValuesOnScope))
1940 Если (ensure(ModifiedActorsOnScope.Num()))
1942   Объявляет — FStructOnScope ActorsModifedOnScope = WebSocketMessageHandlerStructUtils::CreateModifiedActorsStructOnScope(InPreset, ModifiedActorsOnScope);
1943   Вызывает WebRemoteControlInternalUtils::SerializeStructOnScope(ActorsModifedOnScope, InWriter)
1946 Возвращает bHasProperty
```

<a id="sym-898961"></a>

## FWebSocketMessageHandler::OnActorAdded

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 1949 · function

```
void FWebSocketMessageHandler::OnActorAdded(AActor * Actor)
```

AST · строки 1949–2034

```
1952 Если (!Actor || !IsValid(Actor))
1954   Завершает вызов без значения
1957 Ветка препроцессора — #if WITH_EDITOR
1960   Объявляет — bool bFoundWorld = false;
1962   Если (UWorld* ActorWorld = Actor->GetWorld())
1964     Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
1966       Объявляет — UWorld* ContextWorld = WorldContext.World();
1968       Если (ContextWorld != ActorWorld)
1970         Переходит к следующей итерации — continue;
1973       Если (WorldContext.WorldType != EWorldType::Editor)
1975         Завершает вызов без значения
1978       Записывает в bFoundWorld значение true
1979       Выходит из ближайшего цикла или switch — break;
1983   Если (!bFoundWorld)
1985     Завершает вызов без значения
1991 Объявляет — TArray<TWeakObjectPtr<UClass>, TInlineAllocator<8>> WatchedClasses;
1993 Объявляет — const FString ActorPath = Actor->GetPathName();
1995 Перебор — for (const TPair<TWeakObjectPtr<UClass>, FWatchedClassData>& WatchedClassPair : ActorNotificationMap)
1997   Объявляет — UClass* WatchedClass = WatchedClassPair.Key.Get();
1999   Если (WatchedClass == nullptr)
2002     Переходит к следующей итерации — continue;
2006   Если (Actor->IsA(WatchedClass))
2008     Объявляет — TArray<TWeakObjectPtr<AActor>>& AddedActors = PerFrameActorsAdded.FindOrAdd(WatchedClass);
2009     Вызывает AddedActors.AddUnique(Actor)
2010     Вызывает WatchedClasses.AddUnique(WatchedClass)
2013     Объявляет — FDeletedActorsData* DeletedActorsData = PerFrameActorsDeleted.Find(WatchedClass);
2014     Если (DeletedActorsData)
2016       Объявляет — const int32 DeletedIndex = DeletedActorsData->Actors.IndexOfByPredicate([&ActorPath](const FRCActorDescription& Description) { return Description.Path == ActorPath; });
2020       Если (DeletedIndex != INDEX_NONE)
2022         Вызывает DeletedActorsData->Actors.RemoveAt(DeletedIndex)
2028 Если (WatchedClasses.Num() > 0)
2031   Объявляет — FWatchedActorData& ActorData = WatchedActors.Add(Actor, FWatchedActorData(Actor));
2032   Записывает в ActorData.WatchedClasses значение WatchedClasses
```

<a id="sym-898962"></a>

## FWebSocketMessageHandler::OnActorAdded::__anon9f8de92e0202

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2016 · function

```
FWebSocketMessageHandler::OnActorAdded::__anon9f8de92e0202(const FRCActorDescription& Description)
```

Лямбда AST · строки 2016–2018

```
2016 Захват лямбды — [&ActorPath]
2017 Возвращает Description.Path == ActorPath
```

<a id="sym-898963"></a>

## FWebSocketMessageHandler::OnActorDeleted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2036 · function

```
void FWebSocketMessageHandler::OnActorDeleted(AActor * Actor)
```

AST · строки 2036–2077

```
2038 Объявляет — FWatchedActorData* ActorData = WatchedActors.Find(Actor);
2039 Если (!ActorData)
2041   Завершает вызов без значения
2044 Перебор — for (TWeakObjectPtr<UClass> WatchedClass : ActorData->WatchedClasses)
2046   Объявляет — UClass* WatchedClassPtr = WatchedClass.Get();
2047   Если (!WatchedClassPtr)
2049     Переходит к следующей итерации — continue;
2052   Объявляет — FDeletedActorsData* DeletedActors = PerFrameActorsDeleted.Find(WatchedClassPtr);
2053   Если (!DeletedActors)
2056     Записывает в DeletedActors значение &PerFrameActorsDeleted.Add(WatchedClassPtr)
2057     Записывает в DeletedActors->ClassPath значение WatchedClassPtr->GetPathName()
2059   Вызывает DeletedActors->Actors.AddUnique(ActorData->Description)
2062   Объявляет — TArray<TWeakObjectPtr<AActor>>* AddedActors = PerFrameActorsAdded.Find(WatchedClassPtr);
2063   Если (AddedActors)
2065     Объявляет — const int32 AddedIndex = AddedActors->IndexOfByPredicate([&Actor](TWeakObjectPtr<AActor> AddedActor) { return AddedActor.GetEvenIfUnreachable() == Actor; });
2069     Если (AddedIndex != INDEX_NONE)
2071       Вызывает AddedActors->RemoveAt(AddedIndex)
2076 Вызывает WatchedActors.Remove(Actor)
```

<a id="sym-898964"></a>

## FWebSocketMessageHandler::OnActorDeleted::__anon9f8de92e0302

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2065 · function

```
FWebSocketMessageHandler::OnActorDeleted::__anon9f8de92e0302(TWeakObjectPtr<AActor> AddedActor)
```

Лямбда AST · строки 2065–2067

```
2065 Захват лямбды — [&Actor]
2066 Возвращает AddedActor.GetEvenIfUnreachable() == Actor
```

<a id="sym-898965"></a>

## FWebSocketMessageHandler::OnActorListChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2079 · function

```
void FWebSocketMessageHandler::OnActorListChanged()
```

AST · строки 2079–2133

```
2084 Объявляет — TSet<AActor*> RemainingActors;
2085 Вызывает WatchedActors.GetKeys(RemainingActors)
2087 Объявляет — TArray<AActor*> NewActors;
2090 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
2092   Объявляет — UWorld* World = WorldContext.World();
2096   Если (!World || WorldContext.WorldType != EWorldType::Editor)
2098     Переходит к следующей итерации — continue;
2101   Перебор — for (AActor* Actor : TActorRange<AActor>(World))
2103     Если (!WatchedActors.Contains(Actor))
2105       Вызывает NewActors.Add(Actor)
2108     Вызывает RemainingActors.Remove(Actor)
2113 Перебор — for (AActor* Actor : RemainingActors)
2115   Вызывает OnActorDeleted(Actor)
2119 Цикл — for (auto It = WatchedActors.CreateIterator(); It; ++It)
2121   Объявляет — TWeakObjectPtr<AActor> Actor = It.Key();
2122   Если (!Actor.IsValid())
2124     Вызывает It.RemoveCurrent()
2129 Перебор — for (AActor* Actor : NewActors)
2131   Вызывает OnActorAdded(Actor)
```

<a id="sym-898966"></a>

## FWebSocketMessageHandler::OnWorldDestroyed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2135 · function

```
void FWebSocketMessageHandler::OnWorldDestroyed(UWorld * World)
```

AST · строки 2135–2142

```
2138 Перебор — for (AActor* Actor : TActorRange<AActor>(World))
2140   Вызывает OnActorDeleted(Actor)
```

<a id="sym-898967"></a>

## FWebSocketMessageHandler::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2144 · function

```
void FWebSocketMessageHandler::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

AST · строки 2144–2168

```
2147 Объявляет — const FName LabelProperty(TEXT("ActorLabel"));
2148 Если (Event.GetPropertyName() != LabelProperty)
2150   Завершает вызов без значения
2154 Объявляет — AActor* Actor = Cast<AActor>(Object);
2155 Если (!Actor)
2157   Завершает вызов без значения
2161 Объявляет — FWatchedActorData* ActorData = WatchedActors.Find(Actor);
2162 Если (!ActorData)
2164   Завершает вызов без значения
2167 Вызывает UpdateWatchedActorName(Actor, *ActorData)
```

<a id="sym-898968"></a>

## FWebSocketMessageHandler::OnObjectTransacted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2170 · function

```
void FWebSocketMessageHandler::OnObjectTransacted(UObject * Object,const class FTransactionObjectEvent & TransactionEvent)
```

AST · строки 2170–2220

```
2173 Если (TransactionEvent.GetEventType() != ETransactionObjectEventType::UndoRedo)
2175   Завершает вызов без значения
2179 Объявляет — AActor* Actor = Cast<AActor>(Object);
2180 Если (!Actor)
2182   Завершает вызов без значения
2186 Если (TransactionEvent.HasPendingKillChange())
2188   Если (!IsValid(Actor))
2191     Вызывает OnActorDeleted(Actor)
2193   Иначе
2196     Вызывает OnActorAdded(Actor)
2200   Завершает вызов без значения
2204 Объявляет — FWatchedActorData* ActorData = WatchedActors.Find(Actor);
2205 Если (!ActorData)
2207   Завершает вызов без значения
2211 Объявляет — const FName LabelProperty(TEXT("ActorLabel"));
2212 Перебор — for (FName Property : TransactionEvent.GetChangedProperties())
2214   Если (Property == LabelProperty)
2216     Вызывает UpdateWatchedActorName(Actor, *ActorData)
2217     Завершает вызов без значения
```

<a id="sym-898969"></a>

## FWebSocketMessageHandler::HandleTransactionStateChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2223 · function

```
void FWebSocketMessageHandler::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

AST · строки 2223–2229

```
2225 Если (InTransactionState == ETransactionStateEventType::TransactionCanceled || InTransactionState == ETransactionStateEventType::TransactionFinalized)
2227   Вызывает HandleTransactionEnded(InTransactionContext.TransactionId)
```

<a id="sym-898970"></a>

## FWebSocketMessageHandler::HandleTransactionEnded

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2231 · function

```
void FWebSocketMessageHandler::HandleTransactionEnded(const FGuid & TransactionGuid)
```

AST · строки 2231–2258

```
2233 Если (const TMap<FGuid, FDateTime>* TransactionClients = ClientsByTransactionGuid.Find(TransactionGuid))
2235   Объявляет — FRCTransactionEndedEvent Event;
2238   Перебор — for (const TPair<FGuid, FDateTime>& ClientTimePair : *TransactionClients)
2240     Объявляет — const FGuid& ClientId = ClientTimePair.Key;
2242     Записывает в Event.TransactionId значение GetClientTransactionId(ClientId, TransactionGuid)
2243     Записывает в Event.SequenceNumber значение GetSequenceNumber(ClientId)
2245     Объявляет — TArray<uint8> Payload;
2246     Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
2247     Вызывает Server->Send(ClientId, Payload)
2251   Вызывает ClientsByTransactionGuid.Remove(TransactionGuid)
2253   Перебор — for (TPair<FGuid, TMap<FGuid, int32>>& ClientIdsPair : TransactionIdsByClientId)
2255     Вызывает ClientIdsPair.Value.Remove(TransactionGuid)
```

<a id="sym-898971"></a>

## FWebSocketMessageHandler::StartWatchingActor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2261 · function

```
void FWebSocketMessageHandler::StartWatchingActor(AActor * Actor,UClass * WatchedClass)
```

AST · строки 2261–2271

```
2263 Объявляет — FWatchedActorData* ActorData = WatchedActors.Find(Actor);
2265 Если (!ActorData)
2267   Записывает в ActorData значение &WatchedActors.Add(Actor, FWatchedActorData(Actor))
2270 Вызывает ActorData->WatchedClasses.Add(WatchedClass)
```

<a id="sym-898972"></a>

## FWebSocketMessageHandler::StopWatchingActor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2273 · function

```
void FWebSocketMessageHandler::StopWatchingActor(AActor * Actor,UClass * WatchedClass)
```

AST · строки 2273–2286

```
2275 Объявляет — FWatchedActorData* ActorData = WatchedActors.Find(Actor);
2276 Если (ActorData)
2278   Объявляет — bool bAnyRemoved = ActorData->WatchedClasses.Remove(WatchedClass) > 0;
2280   Если (bAnyRemoved && ActorData->WatchedClasses.IsEmpty())
2283     Вызывает WatchedActors.Remove(Actor)
```

<a id="sym-898973"></a>

## FWebSocketMessageHandler::UpdateWatchedActorName

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2288 · function

```
void FWebSocketMessageHandler::UpdateWatchedActorName(AActor * Actor,FWebSocketMessageHandler::FWatchedActorData & ActorData)
```

AST · строки 2288–2309

```
2291 Записывает в ActorData.Description.Name значение Actor->GetActorNameOrLabel()
2294 Перебор — for (TWeakObjectPtr<UClass> ActorClass : ActorData.WatchedClasses)
2296   Если (TArray<TWeakObjectPtr<AActor>>* AddedActors = PerFrameActorsAdded.Find(ActorClass))
2300     Если (AddedActors->Contains(Actor))
2302       Переходит к следующей итерации — continue;
2306   Объявляет — TArray<TWeakObjectPtr<AActor>>& RenamedActors = PerFrameActorsRenamed.FindOrAdd(ActorClass);
2307   Вызывает RenamedActors.AddUnique(Actor)
```

<a id="sym-898974"></a>

## FWebSocketMessageHandler::UnregisterClientForActorClass

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2311 · function

```
void FWebSocketMessageHandler::UnregisterClientForActorClass(const FGuid & ClientId,TSubclassOf<AActor> ActorClass)
```

AST · строки 2311–2335

```
2314 Объявляет — bool bIsClassNoLongerWatched = false;
2315 Если (FWatchedClassData* WatchedClassData = ActorNotificationMap.Find(ActorClass))
2317   Вызывает WatchedClassData->Clients.Remove(ClientId)
2318   Если (WatchedClassData->Clients.IsEmpty())
2320     Вызывает ActorNotificationMap.Remove(ActorClass)
2321     Записывает в bIsClassNoLongerWatched значение true
2326 Если (bIsClassNoLongerWatched)
2328   Объявляет — TArray<AActor*> WatchedActorPointers;
2329   Вызывает WatchedActors.GetKeys(WatchedActorPointers)
2330   Перебор — for (AActor* Actor : WatchedActorPointers)
2332     Вызывает StopWatchingActor(Actor, ActorClass)
```

<a id="sym-898975"></a>

## FWebSocketMessageHandler::UpdateSequenceNumber

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2337 · function

```
void FWebSocketMessageHandler::UpdateSequenceNumber(const FGuid & ClientId,int64 NewSequenceNumber)
```

AST · строки 2337–2345

```
2340 Объявляет — int64& StoredSequenceNumber = ClientSequenceNumbers.FindOrAdd(ClientId, DefaultSequenceNumber);
2341 Если (StoredSequenceNumber < NewSequenceNumber)
2343   Записывает в StoredSequenceNumber значение NewSequenceNumber
```

<a id="sym-898976"></a>

## FWebSocketMessageHandler::GetSequenceNumber

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2347 · function

```
int64 FWebSocketMessageHandler::GetSequenceNumber(const FGuid & ClientId) const
```

AST · строки 2347–2351

```
2349 Объявляет — const int64* ClientSequenceNumber = ClientSequenceNumbers.Find(ClientId);
2350 Возвращает ClientSequenceNumber ? *ClientSequenceNumber : DefaultSequenceNumber
```

<a id="sym-898977"></a>

## FWebSocketMessageHandler::ContributeToTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2355 · function

```
bool FWebSocketMessageHandler::ContributeToTransaction(const FGuid & ClientId,int32 TransactionId)
```

AST · строки 2355–2373

```
2357 Если (!GEditor)
2359   Возвращает false
2362 Объявляет — const FGuid InternalId = GetTransactionGuid(ClientId, TransactionId);
2363 Если (ClientId.IsValid())
2365   Если (TMap<FGuid, FDateTime>* TransactionClients = ClientsByTransactionGuid.Find(InternalId))
2367     Вызывает TransactionClients->Add(ClientId, FDateTime::Now())
2368     Возвращает true
2372 Возвращает false
```

<a id="sym-898978"></a>

## FWebSocketMessageHandler::EndClientTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2375 · function

```
void FWebSocketMessageHandler::EndClientTransaction(const FGuid & ClientId,int32 TransactionId)
```

AST · строки 2375–2410

```
2377 Если (!GEditor)
2379   Завершает вызов без значения
2382 Если (TMap<FGuid, int32>* TransactionIds = TransactionIdsByClientId.Find(ClientId))
2384   Объявляет — const FGuid TransactionGuid = GetTransactionGuid(ClientId, TransactionId);
2386   Если (!TransactionGuid.IsValid())
2388     Завершает вызов без значения
2392   Если (TMap<FGuid, FDateTime>* TransactionClients = ClientsByTransactionGuid.Find(TransactionGuid))
2394     Объявляет — const int32 Result = IRemoteControlModule::Get().EndManualEditorTransaction(TransactionGuid);
2396     Если (Result != INDEX_NONE && Result <= 1)
2399       Вызывает HandleTransactionEnded(TransactionGuid)
2400       Завершает вызов без значения
2404     Вызывает TransactionClients->Remove(ClientId)
2408   Вызывает TransactionIds->Remove(TransactionGuid)
```

<a id="sym-898979"></a>

## FWebSocketMessageHandler::GetTransactionGuid

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2412 · function

```
FGuid FWebSocketMessageHandler::GetTransactionGuid(const FGuid & ClientId,int32 TransactionId) const
```

AST · строки 2412–2431

```
2414 Если (!GEditor)
2416   Возвращает FGuid()
2419 Если (const TMap<FGuid, int32>* TransactionIdPairs = TransactionIdsByClientId.Find(ClientId))
2421   Перебор — for (const TPair<FGuid, int32>& Pair : *TransactionIdPairs)
2423     Если (TransactionId == Pair.Value)
2425       Возвращает Pair.Key
2430 Возвращает FGuid()
```

<a id="sym-898980"></a>

## FWebSocketMessageHandler::GetClientTransactionId

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.cpp, строка 2433 · function

```
int32 FWebSocketMessageHandler::GetClientTransactionId(const FGuid & ClientId,const FGuid & TransactionGuid) const
```

AST · строки 2433–2449

```
2435 Если (!GEditor)
2437   Возвращает InvalidTransactionId
2440 Если (const TMap<FGuid, int32>* TransactionIds = TransactionIdsByClientId.Find(ClientId))
2442   Если (const int32* ClientTransactionId = TransactionIds->Find(TransactionGuid))
2444     Возвращает *ClientTransactionId
2448 Возвращает InvalidTransactionId
```

<a id="sym-898981"></a>

## FWebSocketMessageHandler::FWebSocketMessageHandler

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 30 · prototype

```
FWebSocketMessageHandler::FWebSocketMessageHandler(FRCWebSocketServer * InServer,const FGuid & InActingClientId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898909)

<a id="sym-898982"></a>

## FWebSocketMessageHandler::RegisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 33 · prototype

```
void FWebSocketMessageHandler::RegisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

[Разбор связанной реализации](symbols-0899.md#sym-898910)

Комментарий исходника

```
Register the custom websocket routes with the module.
```

<a id="sym-898983"></a>

## FWebSocketMessageHandler::UnregisterRoutes

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 36 · prototype

```
void FWebSocketMessageHandler::UnregisterRoutes(FWebRemoteControlModule * WebRemoteControl)
```

[Разбор связанной реализации](symbols-0899.md#sym-898911)

Комментарий исходника

```
Unregister the custom websocket routes from the module
```

<a id="sym-898984"></a>

## FWebSocketMessageHandler::NotifyPropertyChangedRemotely

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 39 · prototype

```
void FWebSocketMessageHandler::NotifyPropertyChangedRemotely(const FGuid & OriginClientId,const FGuid & PresetId,const FGuid & ExposedPropertyId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898914)

Комментарий исходника

```
Notify that a property was modified by a web client.
```

<a id="sym-898985"></a>

## FWebSocketMessageHandler::FWatchedActorData::FWatchedActorData

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 46 · function

```
FWebSocketMessageHandler::FWatchedActorData::FWatchedActorData(AActor * InActor)
```

AST · строки 46–49

```
47 Инициализирует — : Description(InActor)
48 Пустое тело функции.
```

<a id="sym-898986"></a>

## FWebSocketMessageHandler::RegisterRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 84 · prototype

```
void FWebSocketMessageHandler::RegisterRoute(FWebRemoteControlModule * WebRemoteControl,TUniquePtr<FRemoteControlWebsocketRoute> Route)
```

[Разбор связанной реализации](symbols-0899.md#sym-898912)

Комментарий исходника

```
Register a WebSocket route
```

<a id="sym-898987"></a>

## FWebSocketMessageHandler::RegisterEngineEvents

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 87 · prototype

```
void FWebSocketMessageHandler::RegisterEngineEvents()
```

[Разбор связанной реализации](symbols-0899.md#sym-898913)

Комментарий исходника

```
Registers events that require the engine to be initialized first.
```

<a id="sym-898988"></a>

## FWebSocketMessageHandler::HandleWebSocketPresetRegister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 90 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketPresetRegister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898915)

Комментарий исходника

```
Handles registration to callbacks to a given preset
```

<a id="sym-898989"></a>

## FWebSocketMessageHandler::HandleWebSocketPresetUnregister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 93 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketPresetUnregister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898916)

Комментарий исходника

```
Handles unregistration to callbacks to a given preset
```

<a id="sym-898990"></a>

## FWebSocketMessageHandler::HandleWebSocketTransientPresetAutoDestroy

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 96 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketTransientPresetAutoDestroy(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898917)

Комментарий исходника

```
Handles unregistration to callbacks to a given preset
```

<a id="sym-898991"></a>

## FWebSocketMessageHandler::HandleWebSocketActorRegister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 99 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketActorRegister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898918)

Комментарий исходника

```
Handles registration to callbacks for creation/destruction/rename of a given actor type
```

<a id="sym-898992"></a>

## FWebSocketMessageHandler::HandleWebSocketActorUnregister

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 102 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketActorUnregister(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898919)

Комментарий исходника

```
Handles registration to callbacks for creation/destruction/rename of a given actor type
```

<a id="sym-898993"></a>

## FWebSocketMessageHandler::HandleWebSocketPresetModifyProperty

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 105 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketPresetModifyProperty(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898920)

Комментарий исходника

```
Handles property modification for a given preset
```

<a id="sym-898994"></a>

## FWebSocketMessageHandler::HandleWebSocketFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 108 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketFunctionCall(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898921)

Комментарий исходника

```
Handles calling a Blueprint function
```

<a id="sym-898995"></a>

## FWebSocketMessageHandler::HandleWebSocketBeginEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 111 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketBeginEditorTransaction(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898922)

Комментарий исходника

```
Handles beginning a manual editor transaction.
```

<a id="sym-898996"></a>

## FWebSocketMessageHandler::HandleWebSocketEndEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 114 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketEndEditorTransaction(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898923)

Комментарий исходника

```
Handles ending a manual editor transaction.
```

<a id="sym-898997"></a>

## FWebSocketMessageHandler::HandleWebSocketCompressionChange

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 117 · prototype

```
void FWebSocketMessageHandler::HandleWebSocketCompressionChange(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0899.md#sym-898924)

Комментарий исходника

```
Handles changing the compression mode of WebSocket data
```

<a id="sym-898998"></a>

## FWebSocketMessageHandler::OnPresetExposedPropertiesModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 120 · prototype

```
void FWebSocketMessageHandler::OnPresetExposedPropertiesModified(URemoteControlPreset * Owner,const TSet<FGuid> & ModifiedPropertyIds)
```

[Разбор связанной реализации](symbols-0899.md#sym-898933)

Комментарий исходника

```
Preset callbacks
```

<a id="sym-898999"></a>

## FWebSocketMessageHandler::OnPropertyExposed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 121 · prototype

```
void FWebSocketMessageHandler::OnPropertyExposed(URemoteControlPreset * Owner,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898932)

<a id="sym-899000"></a>

## FWebSocketMessageHandler::OnPropertyUnexposed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 122 · prototype

```
void FWebSocketMessageHandler::OnPropertyUnexposed(URemoteControlPreset * Owner,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898934)

