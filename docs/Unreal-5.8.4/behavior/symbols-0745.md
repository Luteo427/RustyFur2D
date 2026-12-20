# Записи 744001–745000

[По модулям](README.md) · [Предыдущий том](symbols-0744.md) · [Следующий том](symbols-0746.md)

<a id="sym-744001"></a>

## SRigVMGraphPinVariableName::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 16 · function

```
SRigVMGraphPinVariableName::SLATE_BEGIN_ARGS(SRigVMGraphPinVariableName)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-744002"></a>

## SRigVMGraphPinVariableName::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 17 · prototype

```
SRigVMGraphPinVariableName::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-744003"></a>

## SRigVMGraphPinVariableName::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 23 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinVariableName::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741643)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-744004"></a>

## SRigVMGraphPinVariableName::GetVariableNameText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 26 · prototype

```
UE_API FText SRigVMGraphPinVariableName::GetVariableNameText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741644)

<a id="sym-744005"></a>

## SRigVMGraphPinVariableName::SetVariableNameText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 27 · prototype

```
UE_API void SRigVMGraphPinVariableName::SetVariableNameText(const FText & NewTypeInValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741645)

<a id="sym-744006"></a>

## SRigVMGraphPinVariableName::MakeVariableNameItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SRigVMGraphPinVariableName::MakeVariableNameItemWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741646)

<a id="sym-744007"></a>

## SRigVMGraphPinVariableName::OnVariableNameChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 30 · prototype

```
UE_API void SRigVMGraphPinVariableName::OnVariableNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741647)

<a id="sym-744008"></a>

## SRigVMGraphPinVariableName::OnVariableNameComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 31 · prototype

```
UE_API void SRigVMGraphPinVariableName::OnVariableNameComboBox()
```

[Разбор связанной реализации](symbols-0742.md#sym-741648)

<a id="sym-744009"></a>

## SRigVMGraphPinVariableName::GetVariableNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMGraphPinVariableName.h, строка 32 · prototype

```
UE_API TArray<TSharedPtr<FString>> & SRigVMGraphPinVariableName::GetVariableNames()
```

[Разбор связанной реализации](symbols-0742.md#sym-741649)

<a id="sym-744010"></a>

## SRigVMLogWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 16 · function

```
SRigVMLogWidget::SLATE_BEGIN_ARGS(SRigVMLogWidget)
```

AST · строки 16–24

```
17 Инициализирует — : _LogName(TEXT("RigVMLog")) , _LogLabel(NSLOCTEXT("SRigVMLogWidget", "RigVMLog", "RigVM Log")) , _ShowFilters(true) , _AllowClear(true) , _DiscardDuplicates(false) , _ScrollToBottom(true)
23 Пустое тело функции.
```

<a id="sym-744011"></a>

## SRigVMLogWidget::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 25 · prototype

```
SRigVMLogWidget::SLATE_ATTRIBUTE(FOptionalSize,HeightOverride)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-744012"></a>

## SRigVMLogWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 29 · prototype

```
SRigVMLogWidget::SLATE_ARGUMENT(bool,AllowClear)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744013"></a>

## SRigVMLogWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 30 · prototype

```
SRigVMLogWidget::SLATE_ARGUMENT(bool,DiscardDuplicates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744014"></a>

## SRigVMLogWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 31 · prototype

```
SRigVMLogWidget::SLATE_ARGUMENT(bool,ScrollToBottom)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744015"></a>

## SRigVMLogWidget::SRigVMLogWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 34 · prototype

```
SLATE_END_ARGS () SRigVMLogWidget::SRigVMLogWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-744016"></a>

## SRigVMLogWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 37 · prototype

```
void SRigVMLogWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741653)

<a id="sym-744017"></a>

## SRigVMLogWidget::BindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 39 · prototype

```
void SRigVMLogWidget::BindLog(const FName & InLogName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741654)

<a id="sym-744018"></a>

## SRigVMLogWidget::UnbindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 40 · prototype

```
void SRigVMLogWidget::UnbindLog(const FName & InLogName)
```

[Разбор связанной реализации](symbols-0742.md#sym-741655)

<a id="sym-744019"></a>

## SRigVMLogWidget::BindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 41 · prototype

```
void SRigVMLogWidget::BindLog(TSharedPtr<IMessageLogListing> InListing)
```

[Разбор связанной реализации](symbols-0742.md#sym-741656)

<a id="sym-744020"></a>

## SRigVMLogWidget::UnbindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 42 · prototype

```
void SRigVMLogWidget::UnbindLog(TSharedPtr<IMessageLogListing> InListing)
```

[Разбор связанной реализации](symbols-0742.md#sym-741657)

<a id="sym-744021"></a>

## SRigVMLogWidget::BindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 43 · prototype

```
void SRigVMLogWidget::BindLog(const FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

[Разбор связанной реализации](symbols-0742.md#sym-741658)

<a id="sym-744022"></a>

## SRigVMLogWidget::UnbindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 44 · prototype

```
void SRigVMLogWidget::UnbindLog(const FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

[Разбор связанной реализации](symbols-0742.md#sym-741659)

<a id="sym-744023"></a>

## SRigVMLogWidget::GetListing

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 46 · function

```
TSharedRef<FMessageLogListingModel> SRigVMLogWidget::GetListing() const
```

Возвращает результат ListingModel.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ListingModel.ToSharedRef()
```

<a id="sym-744024"></a>

## SRigVMLogWidget::GetListing

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 51 · function

```
TSharedRef<FMessageLogListingModel> SRigVMLogWidget::GetListing()
```

Возвращает результат ListingModel.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает ListingModel.ToSharedRef()
```

<a id="sym-744025"></a>

## SRigVMLogWidget::OnBoundListingChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 58 · prototype

```
void SRigVMLogWidget::OnBoundListingChanged(TWeakPtr<IMessageLogListing> InWeakListing)
```

[Разбор связанной реализации](symbols-0742.md#sym-741660)

<a id="sym-744026"></a>

## SRigVMLogWidget::FBoundListingInfo::FBoundListingInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 66 · function

```
SRigVMLogWidget::FBoundListingInfo::FBoundListingInfo()
```

AST · строки 66–69

```
67 Инициализирует — : NumMessages(0)
68 Пустое тело функции.
```

<a id="sym-744027"></a>

## SRigVMLogWidget::FBoundListingInfo::FBoundListingInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMLogWidget.h, строка 71 · prototype

```
SRigVMLogWidget::FBoundListingInfo::FBoundListingInfo(const IMessageLogListing & InListing)
```

[Разбор связанной реализации](symbols-0742.md#sym-741661)

<a id="sym-744028"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<FString>,FRigVMNodeLayoutWidget_OnGetUncategorizedPins)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FString>,FRigVMNodeLayoutWidget_OnGetUncategorizedPins). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-744029"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<FRigVMPinCategory>,FRigVMNodeLayoutWidget_OnGetCategories)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FRigVMPinCategory>,FRigVMNodeLayoutWidget_OnGetCategories). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-744030"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMNodeLayoutWidget_OnCategoryAdded,FString)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMNodeLayoutWidget_OnCategoryAdded,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744031"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMNodeLayoutWidget_OnCategoryRemoved,FString)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMNodeLayoutWidget_OnCategoryRemoved,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744032"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FRigVMNodeLayoutWidget_OnCategoryRenamed,FString,FString)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMNodeLayoutWidget_OnCategoryRenamed,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-744033"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FRigVMNodeLayoutWidget_OnGetElementLabel,FString)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FRigVMNodeLayoutWidget_OnGetElementLabel,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744034"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 19 · prototype

```
DECLARE_DELEGATE_TwoParams(FRigVMNodeLayoutWidget_OnElementLabelChanged,FString,FString)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMNodeLayoutWidget_OnElementLabelChanged,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-744035"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FRigVMNodeLayoutWidget_OnGetElementCategory,FString)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FRigVMNodeLayoutWidget_OnGetElementCategory,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744036"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FRigVMNodeLayoutWidget_OnGetElementIndexInCategory,FString)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FRigVMNodeLayoutWidget_OnGetElementIndexInCategory,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744037"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FLinearColor,FRigVMNodeLayoutWidget_OnGetElementColor,FString)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FLinearColor,FRigVMNodeLayoutWidget_OnGetElementColor,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744038"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(const FSlateBrush *,FRigVMNodeLayoutWidget_OnGetElementIcon,FString)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FRigVMNodeLayoutWidget_OnGetElementIcon,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744039"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 24 · prototype

```
DECLARE_DELEGATE_TwoParams(FRigVMNodeLayoutWidget_OnElementIndexInCategoryChanged,FString,int32)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMNodeLayoutWidget_OnElementIndexInCategoryChanged,FString,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-744040"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FRigVMNodeLayoutWidget_OnElementCategoryChanged,FString,FString)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMNodeLayoutWidget_OnElementCategoryChanged,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-744041"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal(uint32,FRigVMNodeLayoutWidget_OnGetStructuralHash)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (uint32,FRigVMNodeLayoutWidget_OnGetStructuralHash). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-744042"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FRigVMNodeLayoutWidget_ValidateName,FString,FString,FText &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMNodeLayoutWidget_ValidateName,FString,FString,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-744043"></a>

## SRigVMNodeLayoutWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 33 · function

```
SRigVMNodeLayoutWidget::SLATE_BEGIN_ARGS(SRigVMNodeLayoutWidget)
```

AST · строки 33–36

```
34 Инициализирует — : _MaxScrollBoxSize(300.f)
35 Пустое тело функции.
```

<a id="sym-744044"></a>

## SRigVMNodeLayoutWidget::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 37 · prototype

```
SRigVMNodeLayoutWidget::SLATE_EVENT(FRigVMNodeLayoutWidget_OnGetUncategorizedPins,OnGetUncategorizedPins)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-744045"></a>

## SRigVMNodeLayoutWidget::~SRigVMNodeLayoutWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 57 · prototype

```
UE_API SRigVMNodeLayoutWidget::~SRigVMNodeLayoutWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741663)

<a id="sym-744046"></a>

## SRigVMNodeLayoutWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 59 · prototype

```
UE_API void SRigVMNodeLayoutWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741664)

<a id="sym-744047"></a>

## SRigVMNodeLayoutWidget::Refresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 60 · prototype

```
UE_API void SRigVMNodeLayoutWidget::Refresh()
```

[Разбор связанной реализации](symbols-0742.md#sym-741666)

<a id="sym-744048"></a>

## SRigVMNodeLayoutWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 61 · prototype

```
UE_API void SRigVMNodeLayoutWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741672)

<a id="sym-744049"></a>

## SRigVMNodeLayoutWidget::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 62 · prototype

```
UE_API FReply SRigVMNodeLayoutWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741673)

<a id="sym-744050"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::FNodeLayoutRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 85 · function

```
SRigVMNodeLayoutWidget::FNodeLayoutRow::FNodeLayoutRow()
```

AST · строки 85–91

```
86 Инициализирует — : bIsCategory(true) , bIsUncategorized(false) , Color(FLinearColor::White) , Icon(nullptr)
90 Пустое тело функции.
```

<a id="sym-744051"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::FState::FState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 95 · function

```
SRigVMNodeLayoutWidget::FNodeLayoutRow::FState::FState()
```

AST · строки 95–99

```
96 Инициализирует — : bExpanded(false) , bSelected(false)
98 Пустое тело функции.
```

<a id="sym-744052"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::IsCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 115 · function

```
bool SRigVMNodeLayoutWidget::FNodeLayoutRow::IsCategory() const
```

AST · строки 115–118

```
117 Возвращает bIsCategory
```

<a id="sym-744053"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::IsPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 120 · function

```
bool SRigVMNodeLayoutWidget::FNodeLayoutRow::IsPin() const
```

Возвращает результат применения оператора ! к bIsCategory.

AST · строки 120–123

```
122 Возвращает !bIsCategory
```

<a id="sym-744054"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::IsUncategorizedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 125 · function

```
bool SRigVMNodeLayoutWidget::FNodeLayoutRow::IsUncategorizedPin() const
```

AST · строки 125–128

```
127 Возвращает IsPin() && bIsUncategorized
```

<a id="sym-744055"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::IsCategorizedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 130 · function

```
bool SRigVMNodeLayoutWidget::FNodeLayoutRow::IsCategorizedPin() const
```

AST · строки 130–133

```
132 Возвращает IsPin() && !bIsUncategorized
```

<a id="sym-744056"></a>

## SRigVMNodeLayoutWidget::FNodeLayoutRow::RequestRename

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 135 · function

```
void SRigVMNodeLayoutWidget::FNodeLayoutRow::RequestRename()
```

AST · строки 135–138

```
137 Операция — (void)OnRequestRename.ExecuteIfBound()
```

<a id="sym-744057"></a>

## SRigVMNodeLayoutWidget::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 141 · prototype

```
SRigVMNodeLayoutWidget::DECLARE_DELEGATE_RetVal_ThreeParams(TOptional<EItemDropZone>,FRigVMNodeLayoutWidget_OnElementCanDrop,TSharedPtr<FNodeLayoutRow>,TSharedPtr<FNodeLayoutRow>,EItemDropZone)
```

Явное объявление · строки 141–141

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FRigVMNodeLayoutWidget_OnElementCanDrop,TSharedPtr<FNodeLayoutRow>,TSharedPtr<FNodeLayoutRow>,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-744058"></a>

## SRigVMNodeLayoutWidget::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 142 · prototype

```
SRigVMNodeLayoutWidget::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FRigVMNodeLayoutWidget_OnElementAcceptDrop,TSharedPtr<FNodeLayoutRow>,TSharedPtr<FNodeLayoutRow>,EItemDropZone)
```

Явное объявление · строки 142–142

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FRigVMNodeLayoutWidget_OnElementAcceptDrop,TSharedPtr<FNodeLayoutRow>,TSharedPtr<FNodeLayoutRow>,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-744059"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 149 · function

```
SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::SLATE_BEGIN_ARGS(SRigVMNowLayoutRow)
```

AST · строки 149–150

```
150 Пустое тело функции.
```

<a id="sym-744060"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 151 · prototype

```
SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::SLATE_ARGUMENT(TSharedPtr<FNodeLayoutRow>,NodeLayoutRow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744061"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 171 · prototype

```
UE_API void SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-0742.md#sym-741675)

<a id="sym-744062"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::ConstructLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 172 · prototype

```
UE_API TSharedPtr<SInlineEditableTextBlock> SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::ConstructLabel(TSharedPtr<FNodeLayoutRow> InNodeLayoutRow,TSharedRef<SHorizontalBox> OutHorizontalBox,SRigVMNowLayoutRow * InRow)
```

[Разбор связанной реализации](symbols-0742.md#sym-741679)

<a id="sym-744063"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::GetNodeLayoutRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 174 · function

```
TSharedPtr<FNodeLayoutRow> SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::GetNodeLayoutRow() const
```

AST · строки 174–174

```
174 Возвращает NodeLayoutRow
```

<a id="sym-744064"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnLabelCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 175 · prototype

```
UE_API void SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnLabelCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741680)

<a id="sym-744065"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnVerifyLabelChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 176 · prototype

```
UE_API bool SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnVerifyLabelChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0742.md#sym-741681)

<a id="sym-744066"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::IsSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 177 · prototype

```
UE_API bool SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::IsSelected() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741682)

<a id="sym-744067"></a>

## SRigVMNodeLayoutWidget::GenerateRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 192 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMNodeLayoutWidget::GenerateRow(TSharedPtr<FNodeLayoutRow> InRow,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741683)

<a id="sym-744068"></a>

## SRigVMNodeLayoutWidget::GetChildrenForRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 193 · prototype

```
UE_API void SRigVMNodeLayoutWidget::GetChildrenForRow(TSharedPtr<FNodeLayoutRow> InRow,TArray<TSharedPtr<FNodeLayoutRow>> & OutChildren)
```

[Разбор связанной реализации](symbols-0742.md#sym-741688)

<a id="sym-744069"></a>

## SRigVMNodeLayoutWidget::OnItemExpansionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 194 · prototype

```
UE_API void SRigVMNodeLayoutWidget::OnItemExpansionChanged(TSharedPtr<FNodeLayoutRow> InRow,bool bExpanded)
```

[Разбор связанной реализации](symbols-0742.md#sym-741689)

<a id="sym-744070"></a>

## SRigVMNodeLayoutWidget::OnItemSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 195 · prototype

```
UE_API void SRigVMNodeLayoutWidget::OnItemSelectionChanged(TSharedPtr<FNodeLayoutRow> InRow,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741690)

<a id="sym-744071"></a>

## SRigVMNodeLayoutWidget::IsNodeLayoutEditable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 196 · prototype

```
UE_API bool SRigVMNodeLayoutWidget::IsNodeLayoutEditable() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741693)

<a id="sym-744072"></a>

## SRigVMNodeLayoutWidget::HandleAddCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 197 · prototype

```
UE_API FReply SRigVMNodeLayoutWidget::HandleAddCategory()
```

[Разбор связанной реализации](symbols-0742.md#sym-741694)

<a id="sym-744073"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 202 · prototype

```
SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::DRAG_DROP_OPERATOR_TYPE(FRigVMNodeLayoutDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-744074"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDefaultDecorator

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 206 · prototype

```
TSharedPtr<SWidget> SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741696)

<a id="sym-744075"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDecoratorPosition

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 207 · prototype

```
FVector2D SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDecoratorPosition() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741697)

<a id="sym-744076"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::IsWindowlessOperation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 208 · function

```
bool SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::IsWindowlessOperation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–208

```
208 Возвращает true
```

<a id="sym-744077"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetNodeLayoutRows

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 210 · function

```
const TArray<TSharedPtr<FNodeLayoutRow>> & SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetNodeLayoutRows() const
```

Границы Ctags · строки 210–213

```
212 Возвращает NodeLayoutRows
```

<a id="sym-744078"></a>

## SRigVMNodeLayoutWidget::OnDragDetectedForRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 221 · prototype

```
UE_API FReply SRigVMNodeLayoutWidget::OnDragDetectedForRow(TSharedPtr<FNodeLayoutRow> InSourceRow)
```

[Разбор связанной реализации](symbols-0742.md#sym-741698)

<a id="sym-744079"></a>

## SRigVMNodeLayoutWidget::OnCanAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 222 · prototype

```
UE_API TOptional<EItemDropZone> SRigVMNodeLayoutWidget::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,TSharedPtr<FNodeLayoutRow> InTargetRow,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0742.md#sym-741699)

<a id="sym-744080"></a>

## SRigVMNodeLayoutWidget::OnAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 223 · prototype

```
UE_API FReply SRigVMNodeLayoutWidget::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,TSharedPtr<FNodeLayoutRow> InTargetRow,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0742.md#sym-741700)

<a id="sym-744081"></a>

## SRigVMNodeLayoutWidget::OnDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodeLayoutWidget.h, строка 224 · prototype

```
UE_API FReply SRigVMNodeLayoutWidget::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741701)

<a id="sym-744082"></a>

## SRigVMNodePreviewWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodePreviewWidget.h, строка 15 · function

```
SRigVMNodePreviewWidget::SLATE_BEGIN_ARGS(SRigVMNodePreviewWidget)
```

AST · строки 15–19

```
16 Инициализирует — : _Padding(16.f) , _NodeEnabled(false) , _PinDragAndDropEnabled(false)
19 Пустое тело функции.
```

<a id="sym-744083"></a>

## SRigVMNodePreviewWidget::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodePreviewWidget.h, строка 20 · prototype

```
SRigVMNodePreviewWidget::SLATE_ATTRIBUTE(FMargin,Padding)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-744084"></a>

## SRigVMNodePreviewWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodePreviewWidget.h, строка 28 · prototype

```
UE_API void SRigVMNodePreviewWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741703)

<a id="sym-744085"></a>

## SRigVMNodePreviewWidget::UpdateNodeWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMNodePreviewWidget.h, строка 31 · prototype

```
UE_API void SRigVMNodePreviewWidget::UpdateNodeWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741704)

<a id="sym-744086"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 11 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TArray<FSoftObjectPath>,FOnGetReferences,FAssetData)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FSoftObjectPath>,FOnGetReferences,FAssetData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744087"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 12 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnSwapReference,FSoftObjectPath,FAssetData)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSwapReference,FSoftObjectPath,FAssetData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-744088"></a>

## FRigVMSwapAssetReferencesContext::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 17 · function

```
FRigVMSwapAssetReferencesContext::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMSwapAssetReferencesContext,FRigVMTreeContext) const
```

Границы Ctags · строки 17–22

```
21 Возвращает SourceAsset
```

<a id="sym-744089"></a>

## FRigVMSwapAssetReferencesContext::SetSourceAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 24 · function

```
void FRigVMSwapAssetReferencesContext::SetSourceAsset(const FAssetData & InAsset)
```

Выполняет присваивание SourceAsset из InAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в SourceAsset значение InAsset
```

<a id="sym-744090"></a>

## FRigVMSwapAssetReferencesContext::GetTargetAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 29 · function

```
const FAssetData & FRigVMSwapAssetReferencesContext::GetTargetAsset()
```

Границы Ctags · строки 29–32

```
31 Возвращает TargetAsset
```

<a id="sym-744091"></a>

## FRigVMSwapAssetReferencesContext::SetTargetAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 34 · function

```
void FRigVMSwapAssetReferencesContext::SetTargetAsset(const FAssetData & InAsset)
```

Выполняет присваивание TargetAsset из InAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в TargetAsset значение InAsset
```

<a id="sym-744092"></a>

## FRigVMSwapAssetReferencesContext::GetReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 39 · function

```
const TArray<FSoftObjectPath> & FRigVMSwapAssetReferencesContext::GetReferences()
```

Границы Ctags · строки 39–42

```
41 Возвращает References
```

<a id="sym-744093"></a>

## FRigVMSwapAssetReferencesContext::SetReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 44 · function

```
void FRigVMSwapAssetReferencesContext::SetReferences(const TArray<FSoftObjectPath> & InReferences)
```

Выполняет присваивание References из InReferences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в References значение InReferences
```

<a id="sym-744094"></a>

## FRigVMSwapAssetReferencesContext::ClearReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 49 · function

```
void FRigVMSwapAssetReferencesContext::ClearReferences()
```

Передаёт управление References.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает References.Reset()
```

<a id="sym-744095"></a>

## FRigVMSwapAssetReferencesContext::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 54 · prototype

```
uint32 FRigVMSwapAssetReferencesContext::GetVisibleChildrenHash() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741705)

<a id="sym-744096"></a>

## FRigVMTreeReferenceNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 66 · function

```
FRigVMTreeReferenceNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeReferenceNode,FRigVMTreeNode)
```

Границы Ctags · строки 66–73

```
71 Пустое тело функции.
```

<a id="sym-744097"></a>

## FRigVMTreeReferenceNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 75 · function

```
bool FRigVMTreeReferenceNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-744098"></a>

## FRigVMTreeReferenceNode::GetReferencePath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 80 · function

```
const FSoftObjectPath & FRigVMTreeReferenceNode::GetReferencePath() const
```

Границы Ctags · строки 80–83

```
82 Возвращает ModulePath
```

<a id="sym-744099"></a>

## FRigVMTreeAssetRefAssetNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 93 · function

```
FRigVMTreeAssetRefAssetNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeAssetRefAssetNode,FRigVMTreePackageNode)
```

Границы Ctags · строки 93–99

```
97 Пустое тело функции.
```

<a id="sym-744100"></a>

## FRigVMTreeAssetRefAssetNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 101 · function

```
bool FRigVMTreeAssetRefAssetNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-744101"></a>

## FRigVMTreeAssetRefAssetNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 107 · prototype

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeAssetRefAssetNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741706)

<a id="sym-744102"></a>

## FRigVMTreeTargetAssetFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 116 · prototype

```
FRigVMTreeTargetAssetFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeTargetAssetFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744103"></a>

## FRigVMTreeAssetVariantFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 124 · prototype

```
FRigVMTreeAssetVariantFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeAssetVariantFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744104"></a>

## FRigVMTreeAssetVariantFilter::CanBeToggledInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 125 · function

```
bool FRigVMTreeAssetVariantFilter::CanBeToggledInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-744105"></a>

## FRigVMTreeAssetVariantFilter::IsInvertedInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 129 · function

```
bool FRigVMTreeAssetVariantFilter::IsInvertedInUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-744106"></a>

## FRigVMTreeAssetVariantFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 133 · prototype

```
FText FRigVMTreeAssetVariantFilter::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741708)

<a id="sym-744107"></a>

## FRigVMTreeAssetVariantFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 135 · prototype

```
bool FRigVMTreeAssetVariantFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741709)

<a id="sym-744108"></a>

## FRigVMSwapAssetReferenceTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 144 · function

```
FRigVMSwapAssetReferenceTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMSwapAssetReferenceTask,FRigVMTreeTask)
```

Границы Ctags · строки 144–151

```
150 Пустое тело функции.
```

<a id="sym-744109"></a>

## FRigVMSwapAssetReferenceTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 153 · prototype

```
bool FRigVMSwapAssetReferenceTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741711)

<a id="sym-744110"></a>

## FRigVMSwapAssetReferenceTask::RequiresRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 155 · function

```
bool FRigVMSwapAssetReferenceTask::RequiresRefresh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–158

```
157 Возвращает true
```

<a id="sym-744111"></a>

## FRigVMSwapAssetReferenceTask::RequiresUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 160 · function

```
bool FRigVMSwapAssetReferenceTask::RequiresUndo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–163

```
162 Возвращает true
```

<a id="sym-744112"></a>

## SRigVMSwapAssetReferencesWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 176 · function

```
SRigVMSwapAssetReferencesWidget::SLATE_BEGIN_ARGS(SRigVMSwapAssetReferencesWidget)
```

AST · строки 176–180

```
177 Инициализирует — : _SkipPickingRefs(false) , _EnableUndo(false) , _CloseOnSuccess(false)
180 Пустое тело функции.
```

<a id="sym-744113"></a>

## SRigVMSwapAssetReferencesWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 181 · prototype

```
SRigVMSwapAssetReferencesWidget::SLATE_ARGUMENT(FAssetData,Source)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744114"></a>

## SRigVMSwapAssetReferencesWidget::GetBulkEditWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 195 · function

```
TSharedRef<SRigVMBulkEditWidget> SRigVMSwapAssetReferencesWidget::GetBulkEditWidget()
```

Возвращает результат BulkEditWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает BulkEditWidget.ToSharedRef()
```

<a id="sym-744115"></a>

## SRigVMSwapAssetReferencesWidget::GetAssetNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 213 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMSwapAssetReferencesWidget::GetAssetNodes(const FArguments & InArgs,const int32 & InPhase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741723)

<a id="sym-744116"></a>

## SRigVMSwapAssetReferencesWidget::OnPhaseActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 214 · prototype

```
UE_API void SRigVMSwapAssetReferencesWidget::OnPhaseActivated(TSharedRef<FRigVMTreePhase> Phase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741725)

<a id="sym-744117"></a>

## SRigVMSwapAssetReferencesWidget::OnNodeSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 215 · prototype

```
UE_API FReply SRigVMSwapAssetReferencesWidget::OnNodeSelected(TSharedRef<FRigVMTreeNode> Node)
```

[Разбор связанной реализации](symbols-0742.md#sym-741726)

<a id="sym-744118"></a>

## SRigVMSwapAssetReferencesWidget::OnNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 216 · prototype

```
UE_API FReply SRigVMSwapAssetReferencesWidget::OnNodeDoubleClicked(TSharedRef<FRigVMTreeNode> Node)
```

[Разбор связанной реализации](symbols-0742.md#sym-741727)

<a id="sym-744119"></a>

## SRigVMSwapAssetReferencesWidget::SetSourceAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 217 · prototype

```
UE_API void SRigVMSwapAssetReferencesWidget::SetSourceAsset(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0742.md#sym-741728)

<a id="sym-744120"></a>

## SRigVMSwapAssetReferencesWidget::SetTargetAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapAssetReferencesWidget.h, строка 218 · prototype

```
UE_API void SRigVMSwapAssetReferencesWidget::SetTargetAsset(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0742.md#sym-741729)

<a id="sym-744121"></a>

## FRigVMSwapFunctionContext::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 19 · function

```
FRigVMSwapFunctionContext::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMSwapFunctionContext,FRigVMTreeContext) const
```

Границы Ctags · строки 19–24

```
23 Возвращает SourceIdentifier
```

<a id="sym-744122"></a>

## FRigVMSwapFunctionContext::SetSourceIdentifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 26 · function

```
void FRigVMSwapFunctionContext::SetSourceIdentifier(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

Выполняет присваивание SourceIdentifier из InIdentifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в SourceIdentifier значение InIdentifier
```

<a id="sym-744123"></a>

## FRigVMSwapFunctionContext::GetTargetIdentifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 31 · function

```
const FRigVMGraphFunctionIdentifier & FRigVMSwapFunctionContext::GetTargetIdentifier()
```

Границы Ctags · строки 31–34

```
33 Возвращает TargetIdentifier
```

<a id="sym-744124"></a>

## FRigVMSwapFunctionContext::SetTargetIdentifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 36 · function

```
void FRigVMSwapFunctionContext::SetTargetIdentifier(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

Выполняет присваивание TargetIdentifier из InIdentifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в TargetIdentifier значение InIdentifier
```

<a id="sym-744125"></a>

## FRigVMSwapFunctionContext::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 41 · prototype

```
uint32 FRigVMSwapFunctionContext::GetVisibleChildrenHash() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741730)

<a id="sym-744126"></a>

## FRigVMTreeFunctionRefNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 51 · function

```
FRigVMTreeFunctionRefNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionRefNode,FRigVMTreeNode)
```

Границы Ctags · строки 51–57

```
56 Пустое тело функции.
```

<a id="sym-744127"></a>

## FRigVMTreeFunctionRefNode::FRigVMTreeFunctionRefNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 59 · function

```
FRigVMTreeFunctionRefNode::FRigVMTreeFunctionRefNode(const FRigVMReferenceNodeData & InRefNodeData)
```

AST · строки 59–63

```
60 Инициализирует — : FRigVMTreeNode(InRefNodeData.ReferenceNodePath) , Identifier(InRefNodeData.ReferencedFunctionIdentifier)
62 Пустое тело функции.
```

<a id="sym-744128"></a>

## FRigVMTreeFunctionRefNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 65 · function

```
bool FRigVMTreeFunctionRefNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–68

```
67 Возвращает true
```

<a id="sym-744129"></a>

## FRigVMTreeFunctionRefNode::GetIdentifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 70 · function

```
const FRigVMGraphFunctionIdentifier & FRigVMTreeFunctionRefNode::GetIdentifier() const
```

Границы Ctags · строки 70–73

```
72 Возвращает Identifier
```

<a id="sym-744130"></a>

## FRigVMTreeFunctionRefNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 75 · prototype

```
const FSlateBrush * FRigVMTreeFunctionRefNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741731)

<a id="sym-744131"></a>

## FRigVMTreeFunctionRefGraphNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 84 · prototype

```
FRigVMTreeFunctionRefGraphNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionRefGraphNode,FRigVMTreeNode)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744132"></a>

## FRigVMTreeFunctionRefGraphNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 88 · prototype

```
FText FRigVMTreeFunctionRefGraphNode::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741735)

<a id="sym-744133"></a>

## FRigVMTreeFunctionRefGraphNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 90 · prototype

```
const FSlateBrush * FRigVMTreeFunctionRefGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741736)

<a id="sym-744134"></a>

## FRigVMTreeFunctionRefGraphNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 92 · function

```
bool FRigVMTreeFunctionRefGraphNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–95

```
94 Возвращает true
```

<a id="sym-744135"></a>

## FRigVMTreeFunctionRefGraphNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 97 · prototype

```
void FRigVMTreeFunctionRefGraphNode::DirtyChildren()
```

[Разбор связанной реализации](symbols-0742.md#sym-741737)

<a id="sym-744136"></a>

## FRigVMTreeFunctionRefGraphNode::ContainsFunctionReference

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 98 · prototype

```
bool FRigVMTreeFunctionRefGraphNode::ContainsFunctionReference(const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741738)

<a id="sym-744137"></a>

## FRigVMTreeFunctionRefGraphNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 101 · prototype

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeFunctionRefGraphNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741734)

<a id="sym-744138"></a>

## FRigVMTreeFunctionRefAssetNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 111 · prototype

```
FRigVMTreeFunctionRefAssetNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionRefAssetNode,FRigVMTreePackageNode)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744139"></a>

## FRigVMTreeFunctionRefAssetNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 115 · function

```
bool FRigVMTreeFunctionRefAssetNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–118

```
117 Возвращает true
```

<a id="sym-744140"></a>

## FRigVMTreeFunctionRefAssetNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 120 · prototype

```
void FRigVMTreeFunctionRefAssetNode::DirtyChildren()
```

[Разбор связанной реализации](symbols-0742.md#sym-741740)

<a id="sym-744141"></a>

## FRigVMTreeFunctionRefAssetNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 123 · prototype

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeFunctionRefAssetNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741741)

<a id="sym-744142"></a>

## FRigVMTreeFunctionIdentifierNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 136 · function

```
FRigVMTreeFunctionIdentifierNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionIdentifierNode,FRigVMTreeNode)
```

Границы Ctags · строки 136–142

```
141 Пустое тело функции.
```

<a id="sym-744143"></a>

## FRigVMTreeFunctionIdentifierNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 144 · prototype

```
FText FRigVMTreeFunctionIdentifierNode::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741742)

<a id="sym-744144"></a>

## FRigVMTreeFunctionIdentifierNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 145 · function

```
bool FRigVMTreeFunctionIdentifierNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-744145"></a>

## FRigVMTreeFunctionIdentifierNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 146 · prototype

```
const FSlateBrush * FRigVMTreeFunctionIdentifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741743)

<a id="sym-744146"></a>

## FRigVMTreeFunctionIdentifierNode::GetTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 147 · prototype

```
const TArray<FRigVMTag> & FRigVMTreeFunctionIdentifierNode::GetTags() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741744)

<a id="sym-744147"></a>

## FRigVMTreeFunctionIdentifierNode::GetIdentifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 149 · function

```
const FRigVMGraphFunctionIdentifier & FRigVMTreeFunctionIdentifierNode::GetIdentifier() const
```

Границы Ctags · строки 149–152

```
151 Возвращает Identifier
```

<a id="sym-744148"></a>

## FRigVMTreeFunctionIdentifierAssetNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 161 · function

```
FRigVMTreeFunctionIdentifierAssetNode::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionIdentifierAssetNode,FRigVMTreePackageNode)
```

Границы Ctags · строки 161–166

```
165 Пустое тело функции.
```

<a id="sym-744149"></a>

## FRigVMTreeFunctionIdentifierAssetNode::ShouldExpandByDefault

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 168 · function

```
bool FRigVMTreeFunctionIdentifierAssetNode::ShouldExpandByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–171

```
170 Возвращает true
```

<a id="sym-744150"></a>

## FRigVMTreeFunctionIdentifierAssetNode::IsCheckable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 173 · function

```
bool FRigVMTreeFunctionIdentifierAssetNode::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-744151"></a>

## FRigVMTreeFunctionIdentifierAssetNode::AddChildNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 174 · prototype

```
void FRigVMTreeFunctionIdentifierAssetNode::AddChildNode(const TSharedRef<FRigVMTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0742.md#sym-741745)

<a id="sym-744152"></a>

## FRigVMTreeFunctionIdentifierAssetNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 175 · prototype

```
void FRigVMTreeFunctionIdentifierAssetNode::DirtyChildren()
```

[Разбор связанной реализации](symbols-0742.md#sym-741746)

<a id="sym-744153"></a>

## FRigVMTreeEmptyFunctionRefGraphFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 181 · prototype

```
FRigVMTreeEmptyFunctionRefGraphFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeEmptyFunctionRefGraphFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744154"></a>

## FRigVMTreeEmptyFunctionRefAssetFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 188 · prototype

```
FRigVMTreeEmptyFunctionRefAssetFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeEmptyFunctionRefAssetFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744155"></a>

## FRigVMTreeFunctionWithNoRefsFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 195 · prototype

```
FRigVMTreeFunctionWithNoRefsFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionWithNoRefsFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744156"></a>

## FRigVMTreeFunctionWithNoRefsFilter::CanBeToggledInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 196 · function

```
bool FRigVMTreeFunctionWithNoRefsFilter::CanBeToggledInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–199

```
198 Возвращает true
```

<a id="sym-744157"></a>

## FRigVMTreeFunctionWithNoRefsFilter::IsInvertedInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 200 · function

```
bool FRigVMTreeFunctionWithNoRefsFilter::IsInvertedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–203

```
202 Возвращает true
```

<a id="sym-744158"></a>

## FRigVMTreeFunctionWithNoRefsFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 204 · prototype

```
FText FRigVMTreeFunctionWithNoRefsFilter::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741749)

<a id="sym-744159"></a>

## FRigVMTreeFunctionWithNoRefsFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 205 · prototype

```
bool FRigVMTreeFunctionWithNoRefsFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741750)

<a id="sym-744160"></a>

## FRigVMTreeSourceFunctionFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 211 · prototype

```
FRigVMTreeSourceFunctionFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeSourceFunctionFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744161"></a>

## FRigVMTreeTargetFunctionFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 218 · prototype

```
FRigVMTreeTargetFunctionFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeTargetFunctionFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744162"></a>

## FRigVMTreeFunctionVariantFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 225 · prototype

```
FRigVMTreeFunctionVariantFilter::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMTreeFunctionVariantFilter,FRigVMTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-447)

<a id="sym-744163"></a>

## FRigVMTreeFunctionVariantFilter::CanBeToggledInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 226 · function

```
bool FRigVMTreeFunctionVariantFilter::CanBeToggledInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–229

```
228 Возвращает true
```

<a id="sym-744164"></a>

## FRigVMTreeFunctionVariantFilter::IsInvertedInUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 230 · function

```
bool FRigVMTreeFunctionVariantFilter::IsInvertedInUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–233

```
232 Возвращает false
```

<a id="sym-744165"></a>

## FRigVMTreeFunctionVariantFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 234 · prototype

```
FText FRigVMTreeFunctionVariantFilter::GetLabel() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741753)

<a id="sym-744166"></a>

## FRigVMTreeFunctionVariantFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 235 · prototype

```
bool FRigVMTreeFunctionVariantFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

[Разбор связанной реализации](symbols-0742.md#sym-741754)

<a id="sym-744167"></a>

## FRigVMTreeFunctionVariantFilter::IsFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 238 · prototype

```
bool FRigVMTreeFunctionVariantFilter::IsFunctionVariant(const FRigVMGraphFunctionIdentifier & InIdentifier) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741755)

<a id="sym-744168"></a>

## FRigVMTreeFunctionVariantFilter::IsFunctionVariantOf

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 239 · prototype

```
bool FRigVMTreeFunctionVariantFilter::IsFunctionVariantOf(const FRigVMGraphFunctionIdentifier & InIdentifier,const FRigVMGraphFunctionIdentifier & InSourceIdentifier) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741756)

<a id="sym-744169"></a>

## FRigVMSwapFunctionTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 247 · function

```
FRigVMSwapFunctionTask::DEFINE_RIGVMTREETOOLKIT_ELEMENT(FRigVMSwapFunctionTask,FRigVMTreeTask)
```

Границы Ctags · строки 247–253

```
252 Пустое тело функции.
```

<a id="sym-744170"></a>

## FRigVMSwapFunctionTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 255 · prototype

```
bool FRigVMSwapFunctionTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741757)

<a id="sym-744171"></a>

## FRigVMSwapFunctionTask::RequiresRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 257 · function

```
bool FRigVMSwapFunctionTask::RequiresRefresh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 257–260

```
259 Возвращает true
```

<a id="sym-744172"></a>

## FRigVMSwapFunctionTask::RequiresUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 262 · function

```
bool FRigVMSwapFunctionTask::RequiresUndo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 262–265

```
264 Возвращает true
```

<a id="sym-744173"></a>

## FRigVMSwapFunctionTask::GetAffectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 267 · function

```
TArray<FString> FRigVMSwapFunctionTask::GetAffectedNodes() const
```

AST · строки 267–270

```
269 Возвращает { ObjectPath }
```

<a id="sym-744174"></a>

## FRigVMSwapFunctionTask::GetReferenceNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 274 · prototype

```
URigVMFunctionReferenceNode * FRigVMSwapFunctionTask::GetReferenceNode(const TSharedRef<FRigVMTreePhase> & InPhase) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741759)

<a id="sym-744175"></a>

## FRigVMSwapFunctionTask::GetRigVMAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 275 · prototype

```
FRigVMEditorAssetInterfacePtr FRigVMSwapFunctionTask::GetRigVMAsset(const TSharedRef<FRigVMTreePhase> & InPhase) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741760)

<a id="sym-744176"></a>

## SRigVMSwapFunctionsWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 285 · function

```
SRigVMSwapFunctionsWidget::SLATE_BEGIN_ARGS(SRigVMSwapFunctionsWidget)
```

AST · строки 285–289

```
286 Инициализирует — : _SkipPickingFunctionRefs(false) , _EnableUndo(false) , _CloseOnSuccess(false)
289 Пустое тело функции.
```

<a id="sym-744177"></a>

## SRigVMSwapFunctionsWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 290 · prototype

```
SRigVMSwapFunctionsWidget::SLATE_ARGUMENT(FRigVMGraphFunctionIdentifier,Source)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744178"></a>

## SRigVMSwapFunctionsWidget::GetBulkEditWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 302 · function

```
TSharedRef<SRigVMBulkEditWidget> SRigVMSwapFunctionsWidget::GetBulkEditWidget()
```

Возвращает результат BulkEditWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает BulkEditWidget.ToSharedRef()
```

<a id="sym-744179"></a>

## SRigVMSwapFunctionsWidget::GetFunctionIdentifierNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 316 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMSwapFunctionsWidget::GetFunctionIdentifierNodes(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741774)

<a id="sym-744180"></a>

## SRigVMSwapFunctionsWidget::GetFunctionRefNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 317 · prototype

```
UE_API TArray<TSharedRef<FRigVMTreeNode>> SRigVMSwapFunctionsWidget::GetFunctionRefNodes(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741775)

<a id="sym-744181"></a>

## SRigVMSwapFunctionsWidget::OnPhaseActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 318 · prototype

```
UE_API void SRigVMSwapFunctionsWidget::OnPhaseActivated(TSharedRef<FRigVMTreePhase> Phase)
```

[Разбор связанной реализации](symbols-0742.md#sym-741776)

<a id="sym-744182"></a>

## SRigVMSwapFunctionsWidget::OnNodeSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 319 · prototype

```
UE_API FReply SRigVMSwapFunctionsWidget::OnNodeSelected(TSharedRef<FRigVMTreeNode> Node)
```

[Разбор связанной реализации](symbols-0742.md#sym-741777)

<a id="sym-744183"></a>

## SRigVMSwapFunctionsWidget::OnNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 320 · prototype

```
UE_API FReply SRigVMSwapFunctionsWidget::OnNodeDoubleClicked(TSharedRef<FRigVMTreeNode> Node)
```

[Разбор связанной реализации](symbols-0742.md#sym-741778)

<a id="sym-744184"></a>

## SRigVMSwapFunctionsWidget::SetSourceFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 321 · prototype

```
UE_API void SRigVMSwapFunctionsWidget::SetSourceFunction(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-0742.md#sym-741779)

<a id="sym-744185"></a>

## SRigVMSwapFunctionsWidget::SetTargetFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMSwapFunctionsWidget.h, строка 322 · prototype

```
UE_API void SRigVMSwapFunctionsWidget::SetTargetFunction(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-0742.md#sym-741780)

<a id="sym-744186"></a>

## FRigVMVariableMappingInfo::Make

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 33 · function

```
TSharedRef<FRigVMVariableMappingInfo> FRigVMVariableMappingInfo::Make(const FName InPathName)
```

AST · строки 33–36

```
35 Возвращает MakeShareable(new FRigVMVariableMappingInfo(InPathName))
```

<a id="sym-744187"></a>

## FRigVMVariableMappingInfo::GetPathName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 38 · function

```
FName FRigVMVariableMappingInfo::GetPathName() const
```

AST · строки 38–41

```
40 Возвращает PropertyName
```

<a id="sym-744188"></a>

## FRigVMVariableMappingInfo::GetDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 43 · function

```
FString FRigVMVariableMappingInfo::GetDisplayName() const
```

AST · строки 43–46

```
45 Возвращает DisplayName
```

<a id="sym-744189"></a>

## FRigVMVariableMappingInfo::FRigVMVariableMappingInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 50 · function

```
FRigVMVariableMappingInfo::FRigVMVariableMappingInfo(const FName InPathName)
```

AST · строки 50–56

```
51 Инициализирует — : PropertyName(InPathName)
53 Объявляет — FString PathString = InPathName.ToString();
54 Объявляет — int32 Found = PathString.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
55 Записывает в DisplayName значение (Found != INDEX_NONE) ? PathString.RightChop(Found + 1) : PathString
```

<a id="sym-744190"></a>

## FRigVMVariableMappingInfo::FRigVMVariableMappingInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 59 · function

```
FRigVMVariableMappingInfo::FRigVMVariableMappingInfo()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-744191"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 67 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRigVMVariableMappingChanged,const FName &,const FName &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRigVMVariableMappingChanged,const FName &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-744192"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 78 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRigVMPinCheckStateChanged,ECheckBoxState,FName)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRigVMPinCheckStateChanged,ECheckBoxState,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-744193"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 79 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(ECheckBoxState,FOnRigVMPinGetCheckState,FName)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FOnRigVMPinGetCheckState,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744194"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 80 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnRigVMPinIsCheckEnabled,FName)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRigVMPinIsCheckEnabled,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744195"></a>

## SRigVMVariableMappingTreeRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 87 · function

```
SRigVMVariableMappingTreeRow::SLATE_BEGIN_ARGS(SRigVMVariableMappingTreeRow)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-744196"></a>

## SRigVMVariableMappingTreeRow::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 90 · prototype

```
SRigVMVariableMappingTreeRow::SLATE_ARGUMENT(FRigVMVariableMappingInfoPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-744197"></a>

## SRigVMVariableMappingTreeRow::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 96 · prototype

```
SRigVMVariableMappingTreeRow::SLATE_EVENT(FOnRigVMPinCheckStateChanged,OnPinCheckStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-744198"></a>

## SRigVMVariableMappingTreeRow::OnClearButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 113 · prototype

```
UE_API FReply SRigVMVariableMappingTreeRow::OnClearButtonClicked()
```

[Разбор связанной реализации](symbols-0742.md#sym-741786)

Комментарий исходника

```
Curve combo box options
```

<a id="sym-744199"></a>

## SRigVMVariableMappingTreeRow::GetFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 114 · prototype

```
UE_API FText SRigVMVariableMappingTreeRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741787)

<a id="sym-744200"></a>

## SRigVMVariableMappingTreeRow::MakeVarOptionComboWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 116 · prototype

```
UE_API TSharedRef<SWidget> SRigVMVariableMappingTreeRow::MakeVarOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0742.md#sym-741792)

<a id="sym-744201"></a>

## SRigVMVariableMappingTreeRow::OnVarOptionSourceChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 117 · prototype

```
UE_API void SRigVMVariableMappingTreeRow::OnVarOptionSourceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741789)

<a id="sym-744202"></a>

## SRigVMVariableMappingTreeRow::GetVarOptionComboBoxContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 118 · prototype

```
UE_API FText SRigVMVariableMappingTreeRow::GetVarOptionComboBoxContent() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741790)

<a id="sym-744203"></a>

## SRigVMVariableMappingTreeRow::GetVarOptionComboBoxToolTip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 119 · prototype

```
UE_API FText SRigVMVariableMappingTreeRow::GetVarOptionComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741791)

<a id="sym-744204"></a>

## SRigVMVariableMappingTreeRow::OnVarOptionComboOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 120 · prototype

```
UE_API void SRigVMVariableMappingTreeRow::OnVarOptionComboOpening()
```

[Разбор связанной реализации](symbols-0742.md#sym-741788)

<a id="sym-744205"></a>

## SRigVMVariableMappingTreeRow::IsVarOptionEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 121 · prototype

```
UE_API bool SRigVMVariableMappingTreeRow::IsVarOptionEnabled() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741782)

<a id="sym-744206"></a>

## SRigVMVariableMappingTreeRow::IsPinChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 123 · prototype

```
UE_API ECheckBoxState SRigVMVariableMappingTreeRow::IsPinChecked() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741783)

<a id="sym-744207"></a>

## SRigVMVariableMappingTreeRow::OnPinCheckStatusChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 124 · prototype

```
UE_API void SRigVMVariableMappingTreeRow::OnPinCheckStatusChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0742.md#sym-741784)

<a id="sym-744208"></a>

## SRigVMVariableMappingTreeRow::IsPinEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 125 · prototype

```
UE_API bool SRigVMVariableMappingTreeRow::IsPinEnabled() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741785)

<a id="sym-744209"></a>

## SRigVMVariableMappingWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 142 · function

```
SRigVMVariableMappingWidget::SLATE_BEGIN_ARGS(SRigVMVariableMappingWidget)
```

AST · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-744210"></a>

## SRigVMVariableMappingWidget::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 145 · prototype

```
SRigVMVariableMappingWidget::SLATE_EVENT(FOnRigVMVariableMappingChanged,OnVariableMappingChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-744211"></a>

## SRigVMVariableMappingWidget::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 151 · prototype

```
SRigVMVariableMappingWidget::SLATE_EVENT(FOnRigVMPinCheckStateChanged,OnPinCheckStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-744212"></a>

## SRigVMVariableMappingWidget::OnFilterTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 170 · prototype

```
UE_API void SRigVMVariableMappingWidget::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0742.md#sym-741796)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-744213"></a>

## SRigVMVariableMappingWidget::OnFilterTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 180 · prototype

```
UE_API void SRigVMVariableMappingWidget::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0742.md#sym-741797)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-744214"></a>

## SRigVMVariableMappingWidget::GenerateVariableMappingRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 190 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMVariableMappingWidget::GenerateVariableMappingRow(TSharedPtr<FRigVMVariableMappingInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741798)

Комментарий исходника

```
Create a widget for an entry in the tree from an info

@param InInfo - Shared pointer to the morph target we're generating a row for
@param OwnerTable - The table that owns this row

@return A new Slate widget, containing the UI for this row
```

<a id="sym-744215"></a>

## SRigVMVariableMappingWidget::RefreshVariableMappingList

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 195 · prototype

```
UE_API void SRigVMVariableMappingWidget::RefreshVariableMappingList()
```

[Разбор связанной реализации](symbols-0742.md#sym-741799)

Комментарий исходника

```
Handler for the delete of retarget source
```

<a id="sym-744216"></a>

## SRigVMVariableMappingWidget::GetFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 203 · function

```
FText & SRigVMVariableMappingWidget::GetFilterText()
```

Границы Ctags · строки 203–203

```
203 Возвращает FilterText
```

<a id="sym-744217"></a>

## SRigVMVariableMappingWidget::PostUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 218 · prototype

```
UE_API void SRigVMVariableMappingWidget::PostUndo()
```

Комментарий исходника

```
Delegate for undo/redo transaction *
```

<a id="sym-744218"></a>

## SRigVMVariableMappingWidget::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 221 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMVariableMappingWidget::MakeTreeRowWidget(TSharedPtr<FRigVMVariableMappingInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741794)

Комментарий исходника

```
Make a single tree row widget
```

<a id="sym-744219"></a>

## SRigVMVariableMappingWidget::GetChildrenForInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariableMappingWidget.h, строка 224 · prototype

```
UE_API void SRigVMVariableMappingWidget::GetChildrenForInfo(TSharedPtr<FRigVMVariableMappingInfo> InInfo,TArray<TSharedPtr<FRigVMVariableMappingInfo>> & OutChildren)
```

[Разбор связанной реализации](symbols-0742.md#sym-741795)

Комментарий исходника

```
Get the children for the provided bone info
```

<a id="sym-744220"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<FRigVMTag>,FRigVMVariant_OnGetTags)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FRigVMTag>,FRigVMVariant_OnGetTags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-744221"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMVariant_OnAddTag,const FName &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMVariant_OnAddTag,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744222"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMVariant_OnRemoveTag,const FName &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMVariant_OnRemoveTag,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744223"></a>

## SRigVMVariantCapsule::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 21 · function

```
SRigVMVariantCapsule::SLATE_BEGIN_ARGS(SRigVMVariantCapsule)
```

AST · строки 21–27

```
22 Инициализирует — : _Padding(0.f) , _EnableContextMenu(false) , _MinDesiredLabelWidth(0.f) , _CapsuleTagBorder(FRigVMEditorStyle::Get().GetBrush("RigVM.TagCapsule"))
26 Пустое тело функции.
```

<a id="sym-744224"></a>

## SRigVMVariantCapsule::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 28 · prototype

```
SRigVMVariantCapsule::SLATE_ATTRIBUTE(FName,Name)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-744225"></a>

## SRigVMVariantCapsule::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 43 · prototype

```
void SRigVMVariantCapsule::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741802)

<a id="sym-744226"></a>

## SRigVMVariantCapsule::GetColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 45 · prototype

```
FSlateColor SRigVMVariantCapsule::GetColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741803)

<a id="sym-744227"></a>

## SRigVMVariantCapsule::GetLabelColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 46 · prototype

```
FSlateColor SRigVMVariantCapsule::GetLabelColor() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741804)

<a id="sym-744228"></a>

## SRigVMVariantCapsule::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 48 · prototype

```
FReply SRigVMVariantCapsule::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741805)

<a id="sym-744229"></a>

## SRigVMVariantCapsule::HandleRemoveTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 52 · prototype

```
void SRigVMVariantCapsule::HandleRemoveTag()
```

[Разбор связанной реализации](symbols-0742.md#sym-741806)

<a id="sym-744230"></a>

## SRigVMVariantTagWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 64 · function

```
SRigVMVariantTagWidget::SLATE_BEGIN_ARGS(SRigVMVariantTagWidget)
```

AST · строки 64–72

```
65 Инициализирует — : _Orientation(EOrientation::Orient_Vertical) , _CanAddTags(false) , _EnableContextMenu(false) , _MinDesiredLabelWidth(0.f) , _EnableTick(true) , _CapsuleTagBorder(FRigVMEditorStyle::Get().GetBrush("RigVM.TagCapsule"))
71 Пустое тело функции.
```

<a id="sym-744231"></a>

## SRigVMVariantTagWidget::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 73 · prototype

```
SRigVMVariantTagWidget::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744232"></a>

## SRigVMVariantTagWidget::~SRigVMVariantTagWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 85 · prototype

```
UE_API SRigVMVariantTagWidget::~SRigVMVariantTagWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741808)

<a id="sym-744233"></a>

## SRigVMVariantTagWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 87 · prototype

```
UE_API void SRigVMVariantTagWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741809)

<a id="sym-744234"></a>

## SRigVMVariantTagWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 89 · prototype

```
UE_API void SRigVMVariantTagWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741813)

<a id="sym-744235"></a>

## SRigVMVariantTagWidget::UpdateCapsules

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 93 · prototype

```
UE_API void SRigVMVariantTagWidget::UpdateCapsules()
```

[Разбор связанной реализации](symbols-0742.md#sym-741814)

<a id="sym-744236"></a>

## SRigVMVariantTagWidget::OnAddTagClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 94 · prototype

```
UE_API FReply SRigVMVariantTagWidget::OnAddTagClicked(const FName & InTagName) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741816)

<a id="sym-744237"></a>

## SRigVMVariantTagWidget::OnBuildAddTagMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantTagWidget.h, строка 95 · prototype

```
UE_API TSharedRef<SWidget> SRigVMVariantTagWidget::OnBuildAddTagMenuContent() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741817)

<a id="sym-744238"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMVariantWidget_OnVariantChanged,const FRigVMVariant &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMVariantWidget_OnVariantChanged,const FRigVMVariant &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744239"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FRigVMVariantWidget_OnCreateVariantRefRow,const FRigVMVariantRef &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FRigVMVariantWidget_OnCreateVariantRefRow,const FRigVMVariantRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744240"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMVariantWidget_OnBrowseVariantRef,const FRigVMVariantRef &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMVariantWidget_OnBrowseVariantRef,const FRigVMVariantRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744241"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FRigVMVariantWidget_OnVariantRefContextMenu,const FRigVMVariantRef &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FRigVMVariantWidget_OnVariantRefContextMenu,const FRigVMVariantRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-744242"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<SWidget>,FRigVMVariantWidget_OnContextMenu)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FRigVMVariantWidget_OnContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-744243"></a>

## FRigVMVariantWidgetContext::FRigVMVariantWidgetContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 23 · function

```
FRigVMVariantWidgetContext::FRigVMVariantWidgetContext()
```

AST · строки 23–26

```
24 Инициализирует — : ParentPath()
25 Пустое тело функции.
```

<a id="sym-744244"></a>

## SRigVMVariantToolTipWithTags::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 35 · function

```
SRigVMVariantToolTipWithTags::SLATE_BEGIN_ARGS(SRigVMVariantToolTipWithTags)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-744245"></a>

## SRigVMVariantToolTipWithTags::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 36 · prototype

```
SRigVMVariantToolTipWithTags::SLATE_ATTRIBUTE(FText,ToolTipText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-744246"></a>

## SRigVMVariantToolTipWithTags::IsEmpty

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 43 · prototype

```
bool SRigVMVariantToolTipWithTags::IsEmpty() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741822)

Комментарий исходника

```
IToolTip interface
```

<a id="sym-744247"></a>

## SRigVMVariantToolTipWithTags::OnOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 44 · prototype

```
void SRigVMVariantToolTipWithTags::OnOpening()
```

[Разбор связанной реализации](symbols-0742.md#sym-741823)

<a id="sym-744248"></a>

## SRigVMVariantToolTipWithTags::OnClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 45 · prototype

```
void SRigVMVariantToolTipWithTags::OnClosed()
```

[Разбор связанной реализации](symbols-0742.md#sym-741825)

<a id="sym-744249"></a>

## SRigVMVariantGuidWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 55 · function

```
SRigVMVariantGuidWidget::SLATE_BEGIN_ARGS(SRigVMVariantGuidWidget)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-744250"></a>

## SRigVMVariantGuidWidget::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 56 · prototype

```
SRigVMVariantGuidWidget::SLATE_ATTRIBUTE(FGuid,Guid)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-744251"></a>

## SRigVMVariantGuidWidget::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 62 · prototype

```
FReply SRigVMVariantGuidWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0742.md#sym-741828)

<a id="sym-744252"></a>

## SRigVMVariantWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 73 · function

```
SRigVMVariantWidget::SLATE_BEGIN_ARGS(SRigVMVariantWidget)
```

AST · строки 73–79

```
74 Инициализирует — : _Context(FRigVMVariantWidgetContext()) , _MaxVariantRefListHeight(200.f) , _CanAddTags(false) , _EnableTagContextMenu(false)
78 Пустое тело функции.
```

<a id="sym-744253"></a>

## SRigVMVariantWidget::SLATE_ATTRIBUTE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 80 · prototype

```
SRigVMVariantWidget::SLATE_ATTRIBUTE(FRigVMVariant,Variant)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-744254"></a>

## SRigVMVariantWidget::SLATE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 86 · prototype

```
SRigVMVariantWidget::SLATE_EVENT(FRigVMVariantWidget_OnBrowseVariantRef,OnBrowseVariantRef)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-744255"></a>

## SRigVMVariantWidget::~SRigVMVariantWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 97 · prototype

```
UE_API SRigVMVariantWidget::~SRigVMVariantWidget()
```

[Разбор связанной реализации](symbols-0742.md#sym-741830)

<a id="sym-744256"></a>

## SRigVMVariantWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 99 · prototype

```
UE_API void SRigVMVariantWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0742.md#sym-741831)

<a id="sym-744257"></a>

## SRigVMVariantWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 101 · prototype

```
UE_API void SRigVMVariantWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0742.md#sym-741837)

<a id="sym-744258"></a>

## SRigVMVariantWidget::SRigVMVariantRefTreeRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 117 · function

```
SRigVMVariantWidget::SRigVMVariantRefTreeRow::SLATE_BEGIN_ARGS(SRigVMVariantRefTreeRow)
```

AST · строки 117–118

```
118 Пустое тело функции.
```

<a id="sym-744259"></a>

## SRigVMVariantWidget::SRigVMVariantRefTreeRow::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 119 · prototype

```
SRigVMVariantWidget::SRigVMVariantRefTreeRow::SLATE_ARGUMENT(TSharedPtr<SWidget>,Content)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-744260"></a>

## SRigVMVariantWidget::SRigVMVariantRefTreeRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 124 · prototype

```
UE_API void SRigVMVariantWidget::SRigVMVariantRefTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-0742.md#sym-741840)

<a id="sym-744261"></a>

## SRigVMVariantWidget::GetVariantContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 127 · prototype

```
UE_API const FRigVMVariantWidgetContext & SRigVMVariantWidget::GetVariantContext() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741841)

<a id="sym-744262"></a>

## SRigVMVariantWidget::GetVariantRefListVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 128 · prototype

```
UE_API EVisibility SRigVMVariantWidget::GetVariantRefListVisibility() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741842)

<a id="sym-744263"></a>

## SRigVMVariantWidget::GenerateVariantTreeRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 129 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMVariantWidget::GenerateVariantTreeRow(TSharedPtr<FVariantTreeRowInfo> InRowInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0742.md#sym-741843)

<a id="sym-744264"></a>

## SRigVMVariantWidget::GetChildrenForVariantInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 130 · prototype

```
UE_API void SRigVMVariantWidget::GetChildrenForVariantInfo(TSharedPtr<FVariantTreeRowInfo> InInfo,TArray<TSharedPtr<FVariantTreeRowInfo>> & OutChildren)
```

[Разбор связанной реализации](symbols-0742.md#sym-741844)

<a id="sym-744265"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 131 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMVariantWidget::CreateDefaultVariantRefRow(const FRigVMVariantRef & InVariantRef) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741845)

<a id="sym-744266"></a>

## SRigVMVariantWidget::RebuildVariantRefList

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 132 · prototype

```
UE_API void SRigVMVariantWidget::RebuildVariantRefList()
```

[Разбор связанной реализации](symbols-0742.md#sym-741849)

<a id="sym-744267"></a>

## SRigVMVariantWidget::GetThumbnailBorder

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 133 · prototype

```
UE_API const FSlateBrush * SRigVMVariantWidget::GetThumbnailBorder(TSharedRef<SBorder> InThumbnailBorder) const
```

[Разбор связанной реализации](symbols-0742.md#sym-741850)

<a id="sym-744268"></a>

## SRigVMVariantWidget::OnVariantRefTreeContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 134 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMVariantWidget::OnVariantRefTreeContextMenu()
```

[Разбор связанной реализации](symbols-0742.md#sym-741851)

<a id="sym-744269"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Widgets/SRigVMVariantWidget.h, строка 135 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMVariantWidget::CreateDefaultVariantRefContextMenu(const FRigVMVariantRef & InVariantRef)
```

[Разбор связанной реализации](symbols-0742.md#sym-741852)

<a id="sym-744270"></a>

## FEditorScriptableToolsFrameworkModule::StartupModule

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/EditorScriptableToolsFrameworkModule.cpp, строка 8 · function

```
void FEditorScriptableToolsFrameworkModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-744271"></a>

## FEditorScriptableToolsFrameworkModule::ShutdownModule

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/EditorScriptableToolsFrameworkModule.cpp, строка 13 · function

```
void FEditorScriptableToolsFrameworkModule::ShutdownModule()
```

AST · строки 13–17

```
14 Пустое тело функции.
```

<a id="sym-744272"></a>

## UScriptableToolSet::UScriptableToolSet

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 21 · function

```
UScriptableToolSet::UScriptableToolSet()
```

AST · строки 21–24

```
23 Записывает в AssetCanDeleteHandle значение FEditorDelegates::OnAssetsCanDelete.AddUObject(this, &UScriptableToolSet::HandleAssetCanDelete)
```

<a id="sym-744273"></a>

## UScriptableToolSet::~UScriptableToolSet

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 26 · function

```
UScriptableToolSet::~UScriptableToolSet()
```

AST · строки 26–31

```
28 Вызывает FEditorDelegates::OnAssetsCanDelete.Remove(AssetCanDeleteHandle)
30 Вызывает UnloadAllTools()
```

<a id="sym-744274"></a>

## UScriptableToolSet::UnloadAllTools

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 33 · function

```
void UScriptableToolSet::UnloadAllTools()
```

AST · строки 33–44

```
35 Если (bActiveLoading)
37   Вызывает AsyncLoadHandle->CancelHandle()
40 Вызывает Tools.Reset()
41 Вызывает ToolBuilders.Reset()
43 Записывает в bActiveLoading значение false
```

<a id="sym-744275"></a>

## UScriptableToolSet::HandleAssetCanDelete

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 46 · function

```
void UScriptableToolSet::HandleAssetCanDelete(const TArray<UObject * > & InObjectsToDelete,FCanDeleteAssetResult & OutCanDelete)
```

AST · строки 46–61

```
48 Вызывает OutCanDelete.Set(true)
50 Перебор — for (UObject* Obj : InObjectsToDelete)
52   Если (Tools.ContainsByPredicate([&Obj](const FScriptableToolInfo& ToolInfo) { return ToolInfo.ToolPath == Obj->GetPathName() || ToolInfo.BuilderPath == Obj->GetPathName(); }))
56     Вызывает UE_LOGF(LogScriptableTools, Error, "Unable to delete asset. Asset is currently loaded as part of current scriptable tool palette: %ls", *Obj->GetPathName())
58     Вызывает OutCanDelete.Set(false)
```

<a id="sym-744276"></a>

## UScriptableToolSet::HandleAssetCanDelete::__anon9dae1d6c0102

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 52 · function

```
UScriptableToolSet::HandleAssetCanDelete::__anon9dae1d6c0102(const FScriptableToolInfo& ToolInfo)
```

Лямбда AST · строки 52–54

```
52 Захват лямбды — [&Obj]
53 Возвращает ToolInfo.ToolPath == Obj->GetPathName() || ToolInfo.BuilderPath == Obj->GetPathName()
```

<a id="sym-744277"></a>

## UScriptableToolSet::ReinitializeScriptableTools

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 63 · function

```
void UScriptableToolSet::ReinitializeScriptableTools(FPreToolsLoadedDelegate PreDelegate,FToolsLoadedDelegate PostDelegate,FToolsLoadingUpdateDelegate UpdateDelegate,FScriptableToolGroupSet * TagsToFilter)
```

AST с фрагментами · строки 63–131

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UScriptableToolSet::ReinitializeScriptableTools)
67 Если (bActiveLoading)
69   Вызывает AsyncLoadHandle->CancelHandle()
72 Вызывает PreDelegate.ExecuteIfBound()
74 Записывает в bActiveLoading значение true
75 Вызывает Tools.Reset()
76 Вызывает ToolBuilders.Reset()
78 Объявляет — UClass* ScriptableToolClass = UScriptableInteractiveTool::StaticClass();
79 Объявляет — UScriptableInteractiveTool* ScriptableToolCDO = ScriptableToolClass->GetDefaultObject<UScriptableInteractiveTool>();
85 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
86 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
91 Объявляет — TArray< FString > ContentPaths;
92 Вызывает ContentPaths.Add(TEXT("/Game"))
93 Вызывает AssetRegistry.ScanPathsSynchronous(ContentPaths)
95 Объявляет — FTopLevelAssetPath BaseClassPath = ScriptableToolClass->GetClassPathName();
98 Объявляет — TArray<FTopLevelAssetPath> BaseModeClasses;
99 Вызывает BaseModeClasses.Add(BaseClassPath)
100 Объявляет — TSet<FTopLevelAssetPath> DerivedClassPaths;
101 Вызывает AssetRegistry.GetDerivedClassNames(BaseModeClasses, TSet<FTopLevelAssetPath>(), DerivedClassPaths)
103 Объявляет — TArray< FSoftObjectPath > ObjectPathsToLoad;
104 Перебор — for (const FTopLevelAssetPath& ClassPath : DerivedClassPaths)
107   Если (ClassPath.ToString().Contains(TEXT("ScriptableToolsFramework")))
109     Переходит к следующей итерации — continue;
112   Вызывает ObjectPathsToLoad.Add(ClassPath.ToString())
115 Объявляет — TSharedPtr<FScriptableToolGroupSet> TagsToFilterCopy;
116 Если (TagsToFilter)
118   Записывает в TagsToFilterCopy значение MakeShared<FScriptableToolGroupSet>(*TagsToFilter)
121 Записывает в AsyncLoadHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad(ObjectPathsToLoad, [this, PostDelegate, ObjectPathsToLoad, TagsToFilterCopy]() { PostToolLoad(PostDelegate, ObjectPathsToLoad, TagsToFilterCopy); })
123 Если (AsyncLoadHandle)
125   Вызывает AsyncLoadHandle->BindUpdateDelegate(UpdateDelegate)
127 Иначе
129   Вызывает PostToolLoad(PostDelegate, ObjectPathsToLoad, TagsToFilterCopy)
```

<a id="sym-744278"></a>

## UScriptableToolSet::ReinitializeScriptableTools::__anon9dae1d6c0202

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 121 · function

```
UScriptableToolSet::ReinitializeScriptableTools::__anon9dae1d6c0202()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this, PostDelegate, ObjectPathsToLoad, TagsToFilterCopy]
121 Вызывает PostToolLoad(PostDelegate, ObjectPathsToLoad, TagsToFilterCopy)
```

<a id="sym-744279"></a>

## UScriptableToolSet::ForEachScriptableTool

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 136 · function

```
void UScriptableToolSet::ForEachScriptableTool(TFunctionRef<void (UClass * ToolClass,UBaseScriptableToolBuilder * ToolBuilder)> ProcessToolFunc)
```

AST · строки 136–151

```
139 Если (bActiveLoading)
141   Завершает вызов без значения
144 Перебор — for (FScriptableToolInfo& ToolInfo : Tools)
146   Если (ToolInfo.ToolClass.IsValid() && ToolInfo.ToolBuilder.IsValid())
148     Вызывает ProcessToolFunc(ToolInfo.ToolClass.Get(), ToolInfo.ToolBuilder.Get())
```

<a id="sym-744280"></a>

## UScriptableToolSet::PostToolLoad

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Private/ScriptableToolSet.cpp, строка 154 · function

```
void UScriptableToolSet::PostToolLoad(FToolsLoadedDelegate Delegate,TArray<FSoftObjectPath> ObjectsLoaded,TSharedPtr<FScriptableToolGroupSet> TagsToFilter)
```

AST с фрагментами · строки 154–234

```
156 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UScriptableToolSet::PostToolLoad)
158 Объявляет — TSet<UClass*> PotentialToolClasses;
159 Объявляет — UClass* ScriptableToolClass = UScriptableInteractiveTool::StaticClass();
161 Перебор — for(FSoftObjectPath& ObjectPath : ObjectsLoaded)
163   Объявляет — TSoftClassPtr<UScriptableInteractiveTool> SoftClass = TSoftClassPtr<UScriptableInteractiveTool>(ObjectPath);
164   Если (UClass* Class = SoftClass.LoadSynchronous())
166     Если (Class->HasAnyClassFlags(CLASS_Abstract) || (Class->GetAuthoritativeClass() != Class))
168       Переходит к следующей итерации — continue;
171     Если (TagsToFilter)
173       Если (!TagsToFilter->Matches(Cast<UScriptableInteractiveTool>(Class->GetDefaultObject())->GroupTags))
175         Переходит к следующей итерации — continue;
179     Вызывает PotentialToolClasses.Add(Class)
184 Перебор — for (UClass* Class : PotentialToolClasses)
186   Если (Class->IsChildOf(ScriptableToolClass))
188     Объявляет — FScriptableToolInfo ToolInfo;
189     Записывает в ToolInfo.ToolPath значение Class->GetPathName().LeftChop(2)
190     Записывает в ToolInfo.ToolClass значение Class
191     Записывает в ToolInfo.ToolCDO значение Class->GetDefaultObject<UScriptableInteractiveTool>()
193     Если (!ToolInfo.ToolCDO->bShowToolInEditor)
195       Переходит к следующей итерации — continue;
199     Объявляет — UBaseScriptableToolBuilder* ToolBuilder = ToolInfo.ToolCDO->GetNewCustomToolBuilderInstance(this);
200     Если (ToolBuilder == nullptr)
202       Записывает в ToolBuilder значение NewObject<UBaseScriptableToolBuilder>(this)
205     Записывает в ToolBuilder->ToolClass значение Class
206     Вызывает ToolBuilders.Add(ToolBuilder)
208     Выбор ветви — switch (ToolInfo.ToolCDO->ToolStartupRequirements)
212       Ветка EScriptableToolStartupRequirements::ToolTarget
214         Записывает в ToolInfo.BuilderPath значение ToolInfo.ToolCDO->ToolTargetToolBuilderClass->GetPathName().LeftChop(2)
215         Выходит из ближайшего цикла или switch — break;
217       Ветка EScriptableToolStartupRequirements::Custom
219         Записывает в ToolInfo.BuilderPath значение ToolInfo.ToolCDO->CustomToolBuilderClass->GetPathName().LeftChop(2)
220         Выходит из ближайшего цикла или switch — break;
224     Записывает в ToolInfo.ToolBuilder значение ToolBuilder
226     Вызывает Tools.Add(ToolInfo)
230 Записывает в bActiveLoading значение false
231 Вызывает Delegate.ExecuteIfBound()
233 Вызывает AsyncLoadHandle.Reset()
```

<a id="sym-744281"></a>

## FEditorScriptableToolsFrameworkModule::StartupModule

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/EditorScriptableToolsFrameworkModule.h, строка 13 · prototype

```
void FEditorScriptableToolsFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0745.md#sym-744270)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-744282"></a>

## FEditorScriptableToolsFrameworkModule::ShutdownModule

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/EditorScriptableToolsFrameworkModule.h, строка 14 · prototype

```
void FEditorScriptableToolsFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0745.md#sym-744271)

<a id="sym-744283"></a>

## DECLARE_DELEGATE

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 16 · prototype

```
DECLARE_DELEGATE(FPreToolsLoadedDelegate)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FPreToolsLoadedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-744284"></a>

## DECLARE_DELEGATE

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 17 · prototype

```
DECLARE_DELEGATE(FToolsLoadedDelegate)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolsLoadedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-744285"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FToolsLoadingUpdateDelegate,TSharedRef<struct FStreamableHandle>)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolsLoadingUpdateDelegate,TSharedRef<struct FStreamableHandle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-744286"></a>

## UScriptableToolSet::UScriptableToolSet

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 29 · prototype

```
UE_API UScriptableToolSet::UScriptableToolSet()
```

[Разбор связанной реализации](symbols-0745.md#sym-744272)

<a id="sym-744287"></a>

## UScriptableToolSet::~UScriptableToolSet

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 31 · prototype

```
UE_API UScriptableToolSet::~UScriptableToolSet()
```

[Разбор связанной реализации](symbols-0745.md#sym-744273)

<a id="sym-744288"></a>

## UScriptableToolSet::UnloadAllTools

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 36 · prototype

```
UE_API void UScriptableToolSet::UnloadAllTools()
```

[Разбор связанной реализации](symbols-0745.md#sym-744274)

Комментарий исходника

```
Forces the unloading of all tools loaded
```

<a id="sym-744289"></a>

## UScriptableToolSet::ReinitializeScriptableTools

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 42 · prototype

```
UE_API void UScriptableToolSet::ReinitializeScriptableTools(FPreToolsLoadedDelegate PreDelegate,FToolsLoadedDelegate PostDelegate,FToolsLoadingUpdateDelegate UpdateDelegate,FScriptableToolGroupSet * TagsToFilter=nullptr)
```

[Разбор связанной реализации](symbols-0745.md#sym-744277)

Комментарий исходника

```
Find all UScriptableInteractiveTool classes in the current project.
(Currently no support for filtering/etc)
```

<a id="sym-744290"></a>

## UScriptableToolSet::ForEachScriptableTool

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 47 · prototype

```
UE_API void UScriptableToolSet::ForEachScriptableTool(TFunctionRef<void (UClass * ToolClass,UBaseScriptableToolBuilder * ToolBuilder)> ProcessToolFunc)
```

[Разбор связанной реализации](symbols-0745.md#sym-744279)

Комментарий исходника

```
Allow external code to process each UScriptableInteractiveTool in the current ToolSet
```

<a id="sym-744291"></a>

## UScriptableToolSet::HandleAssetCanDelete

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 52 · prototype

```
UE_API void UScriptableToolSet::HandleAssetCanDelete(const TArray<UObject * > & InObjectsToDelete,FCanDeleteAssetResult & OutCanDelete)
```

[Разбор связанной реализации](symbols-0745.md#sym-744275)

<a id="sym-744292"></a>

## UScriptableToolSet::PostToolLoad

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/Public/ScriptableToolSet.h, строка 54 · prototype

```
UE_API void UScriptableToolSet::PostToolLoad(FToolsLoadedDelegate Delegate,TArray<FSoftObjectPath> ObjectsLoaded,TSharedPtr<FScriptableToolGroupSet> TagsToFilter)
```

[Разбор связанной реализации](symbols-0745.md#sym-744280)

<a id="sym-744293"></a>

## UScriptableClickDragTool::Setup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 11 · function

```
void UScriptableClickDragTool::Setup()
```

AST · строки 11–37

```
13 Вызывает UScriptableInteractiveTool::Setup()
16 Записывает в ClickDragBehavior значение NewObject<UClickDragInputBehavior>()
17 Вызывает ClickDragBehavior->Initialize(this)
18 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
19 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
20 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
21 Записывает в ClickDragBehavior->bUpdateModifiersDuringDrag значение this->bUpdateModifiersDuringDrag
22 Вызывает AddInputBehavior(ClickDragBehavior)
24 Записывает в bShiftModifier значение false
25 Записывает в bCtrlModifier значение false
26 Записывает в bAltModifier значение false
28 Если (bWantMouseHover)
30   Записывает в MouseHoverBehavior значение NewObject<UMouseHoverBehavior>()
31   Вызывает MouseHoverBehavior->Initialize(this)
32   Вызывает MouseHoverBehavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
33   Вызывает MouseHoverBehavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
34   Вызывает MouseHoverBehavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
35   Вызывает AddInputBehavior(MouseHoverBehavior)
```

<a id="sym-744294"></a>

## UScriptableClickDragTool::CanBeginClickDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 40 · function

```
FInputRayHit UScriptableClickDragTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 40–43

```
42 Возвращает TestIfCanBeginClickDrag(PressPos, GetActiveModifiers())
```

<a id="sym-744295"></a>

## UScriptableClickDragTool::OnClickPress

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 45 · function

```
void UScriptableClickDragTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 45–49

```
47 Записывает в bInClickDrag значение true
48 Вызывает OnDragBegin(PressPos, GetActiveModifiers())
```

<a id="sym-744296"></a>

## UScriptableClickDragTool::OnClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 51 · function

```
void UScriptableClickDragTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 51–54

```
53 Вызывает OnDragUpdatePosition(DragPos, GetActiveModifiers())
```

<a id="sym-744297"></a>

## UScriptableClickDragTool::OnClickRelease

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 56 · function

```
void UScriptableClickDragTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 56–60

```
58 Вызывает OnDragEnd(ReleasePos, GetActiveModifiers())
59 Записывает в bInClickDrag значение false
```

<a id="sym-744298"></a>

## UScriptableClickDragTool::OnTerminateDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 62 · function

```
void UScriptableClickDragTool::OnTerminateDragSequence()
```

AST · строки 62–66

```
64 Вызывает OnDragSequenceCancelled()
65 Записывает в bInClickDrag значение false
```

<a id="sym-744299"></a>

## UScriptableClickDragTool::InActiveClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 69 · function

```
bool UScriptableClickDragTool::InActiveClickDrag() const
```

AST · строки 69–72

```
71 Возвращает bInClickDrag
```

<a id="sym-744300"></a>

## UScriptableClickDragTool::TestIfCanBeginClickDrag_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 75 · function

```
FInputRayHit UScriptableClickDragTool::TestIfCanBeginClickDrag_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Возвращает результат FInputRayHit с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
78 Возвращает FInputRayHit(0.0f)
```

<a id="sym-744301"></a>

## UScriptableClickDragTool::OnDragBegin_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 81 · function

```
void UScriptableClickDragTool::OnDragBegin_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-744302"></a>

## UScriptableClickDragTool::OnDragUpdatePosition_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 85 · function

```
void UScriptableClickDragTool::OnDragUpdatePosition_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-744303"></a>

## UScriptableClickDragTool::OnDragEnd_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 89 · function

```
void UScriptableClickDragTool::OnDragEnd_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-744304"></a>

## UScriptableClickDragTool::OnDragSequenceCancelled_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 93 · function

```
void UScriptableClickDragTool::OnDragSequenceCancelled_Implementation()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-744305"></a>

## UScriptableClickDragTool::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 100 · function

```
void UScriptableClickDragTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 100–114

```
102 Если (ModifierID == 1)
104   Записывает в bShiftModifier значение bIsOn
106 Если (ModifierID == 2)
108   Записывает в bCtrlModifier значение bIsOn
110 Если (ModifierID == 3)
112   Записывает в bAltModifier значение bIsOn
```

<a id="sym-744306"></a>

## UScriptableClickDragTool::IsShiftDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 116 · function

```
bool UScriptableClickDragTool::IsShiftDown() const
```

AST · строки 116–119

```
118 Возвращает bShiftModifier
```

<a id="sym-744307"></a>

## UScriptableClickDragTool::IsCtrlDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 121 · function

```
bool UScriptableClickDragTool::IsCtrlDown() const
```

AST · строки 121–124

```
123 Возвращает bCtrlModifier
```

<a id="sym-744308"></a>

## UScriptableClickDragTool::IsAltDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 126 · function

```
bool UScriptableClickDragTool::IsAltDown() const
```

AST · строки 126–129

```
128 Возвращает bAltModifier
```

<a id="sym-744309"></a>

## UScriptableClickDragTool::GetActiveModifiers

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 131 · function

```
FScriptableToolModifierStates UScriptableClickDragTool::GetActiveModifiers()
```

AST · строки 131–138

```
133 Объявляет — FScriptableToolModifierStates Modifiers;
134 Записывает в Modifiers.bShiftDown значение bShiftModifier
135 Записывает в Modifiers.bCtrlDown значение bCtrlModifier
136 Записывает в Modifiers.bAltDown значение bAltModifier
137 Возвращает Modifiers
```

<a id="sym-744310"></a>

## UScriptableClickDragTool::OnHoverHitTest_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 143 · function

```
FInputRayHit UScriptableClickDragTool::OnHoverHitTest_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Возвращает результат FInputRayHit с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–147

```
146 Возвращает FInputRayHit(0.0f)
```

<a id="sym-744311"></a>

## UScriptableClickDragTool::BeginHoverSequenceHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 148 · function

```
FInputRayHit UScriptableClickDragTool::BeginHoverSequenceHitTest(const FInputDeviceRay & ClickPos)
```

AST · строки 148–151

```
150 Возвращает OnHoverHitTest(ClickPos, GetActiveModifiers())
```

<a id="sym-744312"></a>

## UScriptableClickDragTool::OnHoverBegin_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 153 · function

```
void UScriptableClickDragTool::OnHoverBegin_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-744313"></a>

## UScriptableClickDragTool::OnBeginHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 157 · function

```
void UScriptableClickDragTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 157–161

```
159 Записывает в bInHover значение true
160 Вызывает OnHoverBegin(DevicePos, GetActiveModifiers())
```

<a id="sym-744314"></a>

## UScriptableClickDragTool::OnHoverUpdate_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 163 · function

```
bool UScriptableClickDragTool::OnHoverUpdate_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–166

```
165 Возвращает true
```

<a id="sym-744315"></a>

## UScriptableClickDragTool::OnUpdateHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 168 · function

```
bool UScriptableClickDragTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 168–171

```
170 Возвращает OnHoverUpdate(DevicePos, GetActiveModifiers())
```

<a id="sym-744316"></a>

## UScriptableClickDragTool::OnHoverEnd_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 174 · function

```
void UScriptableClickDragTool::OnHoverEnd_Implementation(const FScriptableToolModifierStates & Modifiers)
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-744317"></a>

## UScriptableClickDragTool::OnEndHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 178 · function

```
void UScriptableClickDragTool::OnEndHover()
```

AST · строки 178–182

```
180 Вызывает OnHoverEnd(GetActiveModifiers())
181 Записывает в bInHover значение false
```

<a id="sym-744318"></a>

## UScriptableClickDragTool::InActiveHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableClickDragTool.cpp, строка 184 · function

```
bool UScriptableClickDragTool::InActiveHover() const
```

AST · строки 184–187

```
186 Возвращает bInHover
```

<a id="sym-744319"></a>

## UScriptableModularBehaviorTool::AddSingleClickBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 16 · function

```
void UScriptableModularBehaviorTool::AddSingleClickBehavior(const FTestIfHitByClickDelegate TestIfHitByClickDelegate,const FOnHitByClickDelegate OnHitByClickDelegate,const FMouseBehaviorModiferCheckDelegate ModifierCheckFunction,int CapturePriority,EScriptableToolMouseButton MouseButton,bool bHitTestOnRelease)
```

AST · строки 16–30

```
25 Объявляет — TObjectPtr<UScriptableToolSingleClickBehavior> BehaviorContainer = NewObject<UScriptableToolSingleClickBehavior>();
26 Вызывает BehaviorContainer->Init(this, ModifierCheckFunction, TestIfHitByClickDelegate, OnHitByClickDelegate, MouseButton, bHitTestOnRelease)
27 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
29 Вызывает SingleClickBehaviors.Add(BehaviorContainer)
```

<a id="sym-744320"></a>

## UScriptableModularBehaviorTool::AddDoubleClickBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 33 · function

```
void UScriptableModularBehaviorTool::AddDoubleClickBehavior(const FTestIfHitByClickDelegate IfHitByClick,const FOnHitByClickDelegate OnHitByClick,const FMouseBehaviorModiferCheckDelegate ModifierCheckFunction,int CapturePriority,EScriptableToolMouseButton MouseButton,bool bHitTestOnRelease)
```

AST · строки 33–46

```
41 Объявляет — TObjectPtr<UScriptableToolDoubleClickBehavior> BehaviorContainer = NewObject<UScriptableToolDoubleClickBehavior>();
42 Вызывает BehaviorContainer->Init(this, ModifierCheckFunction, IfHitByClick, OnHitByClick, MouseButton, bHitTestOnRelease)
43 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
45 Вызывает DoubleClickBehaviors.Add(BehaviorContainer)
```

<a id="sym-744321"></a>

## UScriptableModularBehaviorTool::AddClickDragBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 49 · function

```
void UScriptableModularBehaviorTool::AddClickDragBehavior(const FTestCanBeginClickDragSequenceDelegate TestCanBeginClickDragSequenceFuncIn,const FOnClickPressDelegate OnClickPressFuncIn,const FOnClickDragDelegate OnClickDragFuncIn,const FOnClickReleaseDelegate OnClickReleaseFuncIn,const FOnTerminateDragSequenceDelegate OnTerminateDragSequenceFuncIn,const FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,int CapturePriority,EScriptableToolMouseButton MouseButtonIn,bool bUpdateModifiersDuringDrag)
```

AST · строки 49–66

```
61 Объявляет — TObjectPtr<UScriptableToolClickDragBehavior> BehaviorContainer = NewObject<UScriptableToolClickDragBehavior>();
62 Вызывает BehaviorContainer->Init(this, ModifierCheckFuncIn, TestCanBeginClickDragSequenceFuncIn, OnClickPressFuncIn, OnClickDragFuncIn, OnClickReleaseFuncIn, OnTerminateDragSequenceFuncIn, MouseButtonIn, bUpdateModifiersDuringDrag)
63 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
65 Вызывает ClickDragBehaviors.Add(BehaviorContainer)
```

<a id="sym-744322"></a>

## UScriptableModularBehaviorTool::AddSingleClickOrDragBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 69 · function

```
void UScriptableModularBehaviorTool::AddSingleClickOrDragBehavior(FTestIfHitByClickDelegate TestIfHitByClickFuncIn,FOnHitByClickDelegate OnHitByClickFuncIn,FTestCanBeginClickDragSequenceDelegate TestCanBeginClickDragSequenceFuncIn,FOnClickPressDelegate OnClickPressFuncIn,FOnClickDragDelegate OnClickDragFuncIn,FOnClickReleaseDelegate OnClickReleaseFuncIn,FOnTerminateDragSequenceDelegate OnTerminateDragSequenceFuncIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,int CapturePriority,EScriptableToolMouseButton MouseButtonIn,bool bBeginDragIfClickTargetNotHit,float ClickDistanceThreshold)
```

AST · строки 69–92

```
84 Объявляет — TObjectPtr<UScriptableToolSingleClickOrDragBehavior> BehaviorContainer = NewObject<UScriptableToolSingleClickOrDragBehavior>();
85 Вызывает BehaviorContainer->Init(this, ModifierCheckFuncIn, TestIfHitByClickFuncIn, OnHitByClickFuncIn, TestCanBeginClickDragSequenceFuncIn, OnClickPressFuncIn, OnClickDragFuncIn, OnClickReleaseFuncIn, OnTerminateDragSequenceFuncIn, MouseButtonIn, bBeginDragIfClickTargetNotHit, ClickDistanceThreshold)
89 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
91 Вызывает SingleClickOrDragBehaviors.Add(BehaviorContainer)
```

<a id="sym-744323"></a>

## UScriptableModularBehaviorTool::AddMouseWheelBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 96 · function

```
void UScriptableModularBehaviorTool::AddMouseWheelBehavior(FTestShouldRespondToMouseWheelDelegate TestShouldRespondToMouseWheelFuncIn,FOnMouseWheelScrollUpDelegate OnMouseWheelScrollUpFuncIn,FOnMouseWheelScrollDownDelegate OnMouseWheelScrollDownFuncIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,int CapturePriority)
```

AST · строки 96–109

```
104 Объявляет — TObjectPtr<UScriptableToolMouseWheelBehavior> BehaviorContainer = NewObject<UScriptableToolMouseWheelBehavior>();
105 Вызывает BehaviorContainer->Init(this, ModifierCheckFuncIn, TestShouldRespondToMouseWheelFuncIn, OnMouseWheelScrollUpFuncIn, OnMouseWheelScrollDownFuncIn)
106 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
108 Вызывает MouseWheelBehaviors.Add(BehaviorContainer)
```

<a id="sym-744324"></a>

## UScriptableModularBehaviorTool::AddMultiClickSequenceBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 113 · function

```
void UScriptableModularBehaviorTool::AddMultiClickSequenceBehavior(FOnBeginSequencePreviewDelegate OnBeginSequencePreviewFuncIn,FCanBeginClickSequenceDelegate CanBeginClickSequenceFuncIn,FOnBeginClickSequenceDelegate OnBeginClickSequenceFuncIn,FOnNextSequencePreviewDelegate OnNextSequencePreviewFuncIn,FOnNextSequenceClickDelegate OnNextSequenceClickFuncIn,FOnTerminateClickSequenceDelegate OnTerminateClickSequenceFuncIn,FRequestAbortClickSequenceDelegate RequestAbortClickSequenceFuncIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FMouseBehaviorModiferCheckDelegate HoverModifierCheckFuncIn,int CapturePriority,EScriptableToolMouseButton MouseButtonIn)
```

AST · строки 113–133

```
127 Объявляет — TObjectPtr<UScriptableToolClickSequenceBehavior> BehaviorContainer = NewObject<UScriptableToolClickSequenceBehavior>();
128 Вызывает BehaviorContainer->Init(this, ModifierCheckFuncIn, HoverModifierCheckFuncIn, OnBeginSequencePreviewFuncIn, CanBeginClickSequenceFuncIn, OnBeginClickSequenceFuncIn, OnNextSequencePreviewFuncIn, OnNextSequenceClickFuncIn, OnTerminateClickSequenceFuncIn, RequestAbortClickSequenceFuncIn, MouseButtonIn)
130 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
132 Вызывает MultiClickSequenceBehaviors.Add(BehaviorContainer)
```

<a id="sym-744325"></a>

## UScriptableModularBehaviorTool::AddMouseHoverBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 138 · function

```
void UScriptableModularBehaviorTool::AddMouseHoverBehavior(FBeginHoverSequenceHitTestDelegate BeginHoverSequenceHitTestFuncIn,FOnBeginHoverDelegate OnBeginHoverFuncIn,FOnUpdateHoverDelegate OnUpdateHoverFuncIn,FOnEndHoverDelegate OnEndHoverFuncIn,FMouseBehaviorModiferCheckDelegate HoverModifierCheckFuncIn,int CapturePriority)
```

AST · строки 138–152

```
147 Объявляет — TObjectPtr<UScriptableToolMouseHoverBehavior> BehaviorContainer = NewObject<UScriptableToolMouseHoverBehavior>();
148 Вызывает BehaviorContainer->Init(this, HoverModifierCheckFuncIn, BeginHoverSequenceHitTestFuncIn, OnBeginHoverFuncIn, OnUpdateHoverFuncIn, OnEndHoverFuncIn)
149 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
151 Вызывает MouseHoverBehaviors.Add(BehaviorContainer)
```

<a id="sym-744326"></a>

## UScriptableModularBehaviorTool::AddSingleKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 155 · function

```
void UScriptableModularBehaviorTool::AddSingleKeyInputBehavior(FOnKeyStateToggleDelegate OnKeyPressedFuncIn,FOnKeyStateToggleDelegate OnKeyReleasedFuncIn,FOnForceEndCaptureDelegate_ScriptableTools OnForceEndCaptureFuncIn,FKey Key,const FMouseBehaviorModiferCheckDelegate ModifierCheckFunction,int CapturePriority)
```

AST · строки 155–172

```
164 Объявляет — TArray<FKey> Keys;
165 Вызывает Keys.Add(Key)
167 Объявляет — TObjectPtr<UScriptableToolKeyInputBehavior> BehaviorContainer = NewObject<UScriptableToolKeyInputBehavior>();
168 Вызывает BehaviorContainer->Init(this, ModifierCheckFunction, OnKeyPressedFuncIn, OnKeyReleasedFuncIn, OnForceEndCaptureFuncIn, Keys, true)
169 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
171 Вызывает KeyInputBehaviors.Add(BehaviorContainer)
```

<a id="sym-744327"></a>

## UScriptableModularBehaviorTool::AddMultiKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 175 · function

```
void UScriptableModularBehaviorTool::AddMultiKeyInputBehavior(FOnKeyStateToggleDelegate OnKeyPressedFuncIn,FOnKeyStateToggleDelegate OnKeyReleasedFuncIn,FOnForceEndCaptureDelegate_ScriptableTools OnForceEndCaptureFuncIn,TArray<FKey> Keys,bool bRequireAllKeys,const FMouseBehaviorModiferCheckDelegate ModifierCheckFunction,int CapturePriority)
```

AST · строки 175–190

```
185 Объявляет — TObjectPtr<UScriptableToolKeyInputBehavior> BehaviorContainer = NewObject<UScriptableToolKeyInputBehavior>();
186 Вызывает BehaviorContainer->Init(this, ModifierCheckFunction, OnKeyPressedFuncIn, OnKeyReleasedFuncIn, OnForceEndCaptureFuncIn, Keys, bRequireAllKeys)
187 Вызывает BehaviorContainer->SetDefaultPriority(FInputCapturePriority(CapturePriority))
189 Вызывает KeyInputBehaviors.Add(BehaviorContainer)
```

<a id="sym-744328"></a>

## UScriptableModularBehaviorTool::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 192 · function

```
void UScriptableModularBehaviorTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 192–206

```
194 Если (ModifierID == 1)
196   Записывает в bShiftModifier значение bIsOn
198 Если (ModifierID == 2)
200   Записывает в bCtrlModifier значение bIsOn
202 Если (ModifierID == 3)
204   Записывает в bAltModifier значение bIsOn
```

<a id="sym-744329"></a>

## UScriptableModularBehaviorTool::IsShiftDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 208 · function

```
bool UScriptableModularBehaviorTool::IsShiftDown() const
```

AST · строки 208–211

```
210 Возвращает bShiftModifier
```

<a id="sym-744330"></a>

## UScriptableModularBehaviorTool::IsCtrlDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 213 · function

```
bool UScriptableModularBehaviorTool::IsCtrlDown() const
```

AST · строки 213–216

```
215 Возвращает bCtrlModifier
```

<a id="sym-744331"></a>

## UScriptableModularBehaviorTool::IsAltDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 218 · function

```
bool UScriptableModularBehaviorTool::IsAltDown() const
```

AST · строки 218–221

```
220 Возвращает bAltModifier
```

<a id="sym-744332"></a>

## UScriptableModularBehaviorTool::GetActiveModifiers

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableModularBehaviorTool.cpp, строка 223 · function

```
FScriptableToolModifierStates UScriptableModularBehaviorTool::GetActiveModifiers()
```

AST · строки 223–230

```
225 Объявляет — FScriptableToolModifierStates Modifiers;
226 Записывает в Modifiers.bShiftDown значение bShiftModifier
227 Записывает в Modifiers.bCtrlDown значение bCtrlModifier
228 Записывает в Modifiers.bAltDown значение bAltModifier
229 Возвращает Modifiers
```

<a id="sym-744333"></a>

## UScriptableSingleClickTool::Setup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 12 · function

```
void UScriptableSingleClickTool::Setup()
```

AST · строки 12–36

```
14 Вызывает UScriptableInteractiveTool::Setup()
17 Записывает в SingleClickBehavior значение NewObject<USingleClickInputBehavior>()
18 Вызывает SingleClickBehavior->Initialize(this)
19 Вызывает AddInputBehavior(SingleClickBehavior)
21 Вызывает SingleClickBehavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
22 Вызывает SingleClickBehavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
23 Вызывает SingleClickBehavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
24 Записывает в bShiftModifier значение false
25 Записывает в bCtrlModifier значение false
26 Записывает в bAltModifier значение false
29 Если (bWantMouseHover)
31   Записывает в MouseHoverBehavior значение NewObject<UMouseHoverBehavior>()
32   Вызывает MouseHoverBehavior->Initialize(this)
33   Вызывает AddInputBehavior(MouseHoverBehavior)
```

<a id="sym-744334"></a>

## UScriptableSingleClickTool::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 39 · function

```
void UScriptableSingleClickTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 39–53

```
41 Если (ModifierID == 1)
43   Записывает в bShiftModifier значение bIsOn
45 Если (ModifierID == 2)
47   Записывает в bCtrlModifier значение bIsOn
49 Если (ModifierID == 3)
51   Записывает в bAltModifier значение bIsOn
```

<a id="sym-744335"></a>

## UScriptableSingleClickTool::IsShiftDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 55 · function

```
bool UScriptableSingleClickTool::IsShiftDown() const
```

AST · строки 55–58

```
57 Возвращает bShiftModifier
```

<a id="sym-744336"></a>

## UScriptableSingleClickTool::IsCtrlDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 60 · function

```
bool UScriptableSingleClickTool::IsCtrlDown() const
```

AST · строки 60–63

```
62 Возвращает bCtrlModifier
```

<a id="sym-744337"></a>

## UScriptableSingleClickTool::IsAltDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 65 · function

```
bool UScriptableSingleClickTool::IsAltDown() const
```

AST · строки 65–68

```
67 Возвращает bAltModifier
```

<a id="sym-744338"></a>

## UScriptableSingleClickTool::GetActiveModifiers

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 70 · function

```
FScriptableToolModifierStates UScriptableSingleClickTool::GetActiveModifiers()
```

AST · строки 70–77

```
72 Объявляет — FScriptableToolModifierStates Modifiers;
73 Записывает в Modifiers.bShiftDown значение bShiftModifier
74 Записывает в Modifiers.bCtrlDown значение bCtrlModifier
75 Записывает в Modifiers.bAltDown значение bAltModifier
76 Возвращает Modifiers
```

<a id="sym-744339"></a>

## UScriptableSingleClickTool::TestIfHitByClick_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 80 · function

```
FInputRayHit UScriptableSingleClickTool::TestIfHitByClick_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

AST · строки 80–86

```
82 Вызывает UE_LOGF(LogTemp, Warning, "UScriptableSingleClickTool: Default TestIfHitByClick Implementation always consumes hit")
85 Возвращает FInputRayHit(0.0f)
```

<a id="sym-744340"></a>

## UScriptableSingleClickTool::IsHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 87 · function

```
FInputRayHit UScriptableSingleClickTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 87–90

```
89 Возвращает TestIfHitByClick(ClickPos, GetActiveModifiers())
```

<a id="sym-744341"></a>

## UScriptableSingleClickTool::OnHitByClick_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 92 · function

```
void UScriptableSingleClickTool::OnHitByClick_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Передаёт управление UE_LOGF с аргументами LogTemp, Warning, "UScriptableSingleClickTool: Empty OnHitByClick Implementation". Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает UE_LOGF(LogTemp, Warning, "UScriptableSingleClickTool: Empty OnHitByClick Implementation")
```

<a id="sym-744342"></a>

## UScriptableSingleClickTool::OnClicked

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 96 · function

```
void UScriptableSingleClickTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 96–99

```
98 Вызывает OnHitByClick(ClickPos, GetActiveModifiers())
```

<a id="sym-744343"></a>

## UScriptableSingleClickTool::OnHoverHitTest_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 102 · function

```
FInputRayHit UScriptableSingleClickTool::OnHoverHitTest_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Возвращает результат FInputRayHit с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–106

```
105 Возвращает FInputRayHit(0.0f)
```

<a id="sym-744344"></a>

## UScriptableSingleClickTool::BeginHoverSequenceHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 107 · function

```
FInputRayHit UScriptableSingleClickTool::BeginHoverSequenceHitTest(const FInputDeviceRay & ClickPos)
```

AST · строки 107–110

```
109 Возвращает OnHoverHitTest(ClickPos, GetActiveModifiers())
```

<a id="sym-744345"></a>

## UScriptableSingleClickTool::OnHoverBegin_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 112 · function

```
void UScriptableSingleClickTool::OnHoverBegin_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-744346"></a>

## UScriptableSingleClickTool::OnBeginHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 116 · function

```
void UScriptableSingleClickTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 116–120

```
118 Записывает в bInHover значение true
119 Вызывает OnHoverBegin(DevicePos, GetActiveModifiers())
```

<a id="sym-744347"></a>

## UScriptableSingleClickTool::OnHoverUpdate_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 122 · function

```
bool UScriptableSingleClickTool::OnHoverUpdate_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-744348"></a>

## UScriptableSingleClickTool::OnUpdateHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 127 · function

```
bool UScriptableSingleClickTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 127–130

```
129 Возвращает OnHoverUpdate(DevicePos, GetActiveModifiers())
```

<a id="sym-744349"></a>

## UScriptableSingleClickTool::OnHoverEnd_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 133 · function

```
void UScriptableSingleClickTool::OnHoverEnd_Implementation(const FScriptableToolModifierStates & Modifiers)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-744350"></a>

## UScriptableSingleClickTool::OnEndHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 137 · function

```
void UScriptableSingleClickTool::OnEndHover()
```

AST · строки 137–141

```
139 Вызывает OnHoverEnd(GetActiveModifiers())
140 Записывает в bInHover значение false
```

<a id="sym-744351"></a>

## UScriptableSingleClickTool::InActiveHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/BaseTools/ScriptableSingleClickTool.cpp, строка 143 · function

```
bool UScriptableSingleClickTool::InActiveHover() const
```

AST · строки 143–146

```
145 Возвращает bInHover
```

<a id="sym-744352"></a>

## UScriptableToolBehavior::SetDefaultPriority

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolBehavior.cpp, строка 7 · function

```
void UScriptableToolBehavior::SetDefaultPriority(const FInputCapturePriority & Priority)
```

AST · строки 7–10

```
9 Вызывает GetWrappedBehavior()->SetDefaultPriority(Priority)
```

<a id="sym-744353"></a>

## UScriptableToolBehavior::UScriptableToolBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolBehavior.h, строка 16 · function

```
UScriptableToolBehavior::UScriptableToolBehavior()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-744354"></a>

## UScriptableToolBehavior::SetDefaultPriority

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolBehavior.h, строка 18 · prototype

```
void UScriptableToolBehavior::SetDefaultPriority(const FInputCapturePriority & Priority)
```

[Разбор связанной реализации](symbols-0745.md#sym-744352)

<a id="sym-744355"></a>

## UScriptableToolBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolBehavior.h, строка 20 · prototype

```
UInputBehavior * UScriptableToolBehavior::GetWrappedBehavior()
```

Явное объявление · строки 20–20

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-744356"></a>

## UScriptableToolClickDragBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 11 · function

```
void UScriptableToolClickDragBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestCanBeginClickDragSequenceDelegate TestCanBeginClickDragSequenceFuncIn,FOnClickPressDelegate OnClickPressFuncIn,FOnClickDragDelegate OnClickDragFuncIn,FOnClickReleaseDelegate OnClickReleaseFuncIn,FOnTerminateDragSequenceDelegate OnTerminateDragSequenceFuncIn,EScriptableToolMouseButton MouseButtonIn,bool bUpdateModifiersDuringDragIn)
```

AST · строки 11–69

```
21 Записывает в BehaviorHost значение BehaviorHostIn
22 Записывает в Behavior значение NewObject<UClickDragInputBehavior>()
23 Записывает в ModifierCheckFunc значение ModifierCheckFuncIn
24 Записывает в TestCanBeginClickDragSequenceFunc значение TestCanBeginClickDragSequenceFuncIn
25 Записывает в OnClickPressFunc значение OnClickPressFuncIn
26 Записывает в OnClickDragFunc значение OnClickDragFuncIn
27 Записывает в OnClickReleaseFunc значение OnClickReleaseFuncIn
28 Записывает в OnTerminateDragSequenceFunc значение OnTerminateDragSequenceFuncIn
29 Записывает в MouseButton значение MouseButtonIn
31 Вызывает Behavior->Initialize(this)
32 Записывает в Behavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (ModifierCheckFunc.IsBound()) { bResult = ModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
41 Записывает в Behavior->bUpdateModifiersDuringDrag значение bUpdateModifiersDuringDragIn
43 Вызывает BehaviorHost->AddInputBehavior(Behavior)
45 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
46 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
47 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
49 Выбор ветви — switch (MouseButton)
51   Ветка EScriptableToolMouseButton::LeftButton
53     Вызывает Behavior->SetUseLeftMouseButton()
54     Выходит из ближайшего цикла или switch — break;
56   Ветка EScriptableToolMouseButton::RightButton
58     Вызывает Behavior->SetUseRightMouseButton()
59     Выходит из ближайшего цикла или switch — break;
61   Ветка EScriptableToolMouseButton::MiddleButton
63     Вызывает Behavior->SetUseMiddleMouseButton()
64     Выходит из ближайшего цикла или switch — break;
66   Ветка default
67     Вызывает ensure(false)
```

<a id="sym-744357"></a>

## UScriptableToolClickDragBehavior::Init::__anon7150fd1f0102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 32 · function

```
UScriptableToolClickDragBehavior::Init::__anon7150fd1f0102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 32–39

```
32 Захват лямбды — [this]
33 Объявляет — bool bResult = true;
34 Если (ModifierCheckFunc.IsBound())
36   Записывает в bResult значение ModifierCheckFunc.Execute(InputDeviceState)
38 Возвращает bResult
```

<a id="sym-744358"></a>

## UScriptableToolClickDragBehavior::CanBeginClickDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 71 · function

```
FInputRayHit UScriptableToolClickDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 71–79

```
73 Объявляет — FInputRayHit RayHit;
74 Если (TestCanBeginClickDragSequenceFunc.IsBound())
76   Записывает в RayHit значение TestCanBeginClickDragSequenceFunc.Execute(PressPos, BehaviorHost->GetActiveModifiers(), MouseButton)
78 Возвращает RayHit
```

<a id="sym-744359"></a>

## UScriptableToolClickDragBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 81 · function

```
UInputBehavior * UScriptableToolClickDragBehavior::GetWrappedBehavior()
```

AST · строки 81–84

```
83 Возвращает Behavior
```

<a id="sym-744360"></a>

## UScriptableToolClickDragBehavior::OnClickPress

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 86 · function

```
void UScriptableToolClickDragBehavior::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 86–89

```
88 Вызывает OnClickPressFunc.ExecuteIfBound(PressPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744361"></a>

## UScriptableToolClickDragBehavior::OnClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 91 · function

```
void UScriptableToolClickDragBehavior::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 91–94

```
93 Вызывает OnClickDragFunc.ExecuteIfBound(DragPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744362"></a>

## UScriptableToolClickDragBehavior::OnClickRelease

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 96 · function

```
void UScriptableToolClickDragBehavior::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 96–99

```
98 Вызывает OnClickReleaseFunc.ExecuteIfBound(ReleasePos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744363"></a>

## UScriptableToolClickDragBehavior::OnTerminateDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 101 · function

```
void UScriptableToolClickDragBehavior::OnTerminateDragSequence()
```

AST · строки 101–104

```
103 Вызывает OnTerminateDragSequenceFunc.ExecuteIfBound(BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744364"></a>

## UScriptableToolClickDragBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.cpp, строка 106 · function

```
void UScriptableToolClickDragBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744365"></a>

## UScriptableToolClickDragBehavior::UScriptableToolClickDragBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 21 · function

```
UScriptableToolClickDragBehavior::UScriptableToolClickDragBehavior()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-744366"></a>

## UScriptableToolClickDragBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 23 · prototype

```
void UScriptableToolClickDragBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestCanBeginClickDragSequenceDelegate TestCanBeginClickDragSequenceFuncIn,FOnClickPressDelegate OnClickPressFuncIn,FOnClickDragDelegate OnClickDragFuncIn,FOnClickReleaseDelegate OnClickReleaseFuncIn,FOnTerminateDragSequenceDelegate OnTerminateDragSequenceFuncIn,EScriptableToolMouseButton MouseButtonIn,bool bUpdateModifiersDuringDragIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744356)

<a id="sym-744367"></a>

## UScriptableToolClickDragBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 33 · prototype

```
UInputBehavior * UScriptableToolClickDragBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744359)

<a id="sym-744368"></a>

## UScriptableToolClickDragBehavior::CanBeginClickDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 35 · prototype

```
FInputRayHit UScriptableToolClickDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744358)

<a id="sym-744369"></a>

## UScriptableToolClickDragBehavior::OnClickPress

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 36 · prototype

```
void UScriptableToolClickDragBehavior::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744360)

<a id="sym-744370"></a>

## UScriptableToolClickDragBehavior::OnClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 37 · prototype

```
void UScriptableToolClickDragBehavior::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744361)

<a id="sym-744371"></a>

## UScriptableToolClickDragBehavior::OnClickRelease

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 38 · prototype

```
void UScriptableToolClickDragBehavior::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744362)

<a id="sym-744372"></a>

## UScriptableToolClickDragBehavior::OnTerminateDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 39 · prototype

```
void UScriptableToolClickDragBehavior::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0745.md#sym-744363)

<a id="sym-744373"></a>

## UScriptableToolClickDragBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolClickDragBehavior.h, строка 40 · prototype

```
void UScriptableToolClickDragBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744364)

<a id="sym-744374"></a>

## UScriptableToolDoubleClickBehavior::CreateNewBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolDoubleClickBehavior.cpp, строка 8 · function

```
USingleClickInputBehavior * UScriptableToolDoubleClickBehavior::CreateNewBehavior() const
```

AST · строки 8–11

```
10 Возвращает NewObject<UDoubleClickInputBehavior>()
```

<a id="sym-744375"></a>

## UScriptableToolDoubleClickBehavior::UScriptableToolDoubleClickBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolDoubleClickBehavior.h, строка 15 · function

```
UScriptableToolDoubleClickBehavior::UScriptableToolDoubleClickBehavior()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-744376"></a>

## UScriptableToolDoubleClickBehavior::CreateNewBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolDoubleClickBehavior.h, строка 17 · prototype

```
USingleClickInputBehavior * UScriptableToolDoubleClickBehavior::CreateNewBehavior() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744374)

<a id="sym-744377"></a>

## UScriptableToolKeyInputBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 10 · function

```
void UScriptableToolKeyInputBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FOnKeyStateToggleDelegate OnKeyPressedFuncIn,FOnKeyStateToggleDelegate OnKeyReleasedFuncIn,FOnForceEndCaptureDelegate_ScriptableTools OnForceEndCaptureFuncIn,const TArray<FKey> & ListenKeysIn,bool bRequireAllKeysIn)
```

AST · строки 10–45

```
20 Записывает в BehaviorHost значение BehaviorHostIn
21 Записывает в Behavior значение CreateNewBehavior()
22 Записывает в ModifierCheckFunc значение ModifierCheckFuncIn
23 Записывает в OnKeyPressedFunc значение OnKeyPressedFuncIn
24 Записывает в OnKeyReleasedFunc значение OnKeyReleasedFuncIn
25 Записывает в OnForceEndCaptureFunc значение OnForceEndCaptureFuncIn
26 Записывает в ListenKeys значение ListenKeysIn
28 Вызывает Behavior->Initialize(this, ListenKeys)
29 Записывает в Behavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (ModifierCheckFunc.IsBound()) { bResult = ModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
37 Записывает в Behavior->bRequireAllKeys значение bRequireAllKeysIn
39 Вызывает BehaviorHost->AddInputBehavior(Behavior)
41 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
42 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
43 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
```

<a id="sym-744378"></a>

## UScriptableToolKeyInputBehavior::Init::__anon12ee44d40102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 29 · function

```
UScriptableToolKeyInputBehavior::Init::__anon12ee44d40102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 29–36

```
29 Захват лямбды — [this]
30 Объявляет — bool bResult = true;
31 Если (ModifierCheckFunc.IsBound())
33   Записывает в bResult значение ModifierCheckFunc.Execute(InputDeviceState)
35 Возвращает bResult
```

<a id="sym-744379"></a>

## UScriptableToolKeyInputBehavior::CreateNewBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 47 · function

```
UKeyInputBehavior * UScriptableToolKeyInputBehavior::CreateNewBehavior() const
```

AST · строки 47–50

```
49 Возвращает NewObject<UKeyInputBehavior>()
```

<a id="sym-744380"></a>

## UScriptableToolKeyInputBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 52 · function

```
UInputBehavior * UScriptableToolKeyInputBehavior::GetWrappedBehavior()
```

AST · строки 52–55

```
54 Возвращает Behavior
```

<a id="sym-744381"></a>

## UScriptableToolKeyInputBehavior::OnKeyPressed

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 57 · function

```
void UScriptableToolKeyInputBehavior::OnKeyPressed(const FKey & Key)
```

AST · строки 57–63

```
59 Если (OnKeyPressedFunc.IsBound())
61   Вызывает OnKeyPressedFunc.Execute(Key, BehaviorHost->GetActiveModifiers())
```

<a id="sym-744382"></a>

## UScriptableToolKeyInputBehavior::OnKeyReleased

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 65 · function

```
void UScriptableToolKeyInputBehavior::OnKeyReleased(const FKey & Key)
```

AST · строки 65–71

```
67 Если (OnKeyReleasedFunc.IsBound())
69   Вызывает OnKeyReleasedFunc.Execute(Key, BehaviorHost->GetActiveModifiers())
```

<a id="sym-744383"></a>

## UScriptableToolKeyInputBehavior::OnForceEndCapture

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 73 · function

```
void UScriptableToolKeyInputBehavior::OnForceEndCapture()
```

AST · строки 73–79

```
75 Если (OnForceEndCaptureFunc.IsBound())
77   Вызывает OnForceEndCaptureFunc.Execute()
```

<a id="sym-744384"></a>

## UScriptableToolKeyInputBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.cpp, строка 81 · function

```
void UScriptableToolKeyInputBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744385"></a>

## UScriptableToolKeyInputBehavior::UScriptableToolKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 20 · function

```
UScriptableToolKeyInputBehavior::UScriptableToolKeyInputBehavior()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-744386"></a>

## UScriptableToolKeyInputBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 22 · prototype

```
void UScriptableToolKeyInputBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FOnKeyStateToggleDelegate OnKeyPressedFuncIn,FOnKeyStateToggleDelegate OnKeyReleasedFuncIn,FOnForceEndCaptureDelegate_ScriptableTools OnForceEndCaptureFuncIn,const TArray<FKey> & ListenKeysIn,bool bRequireAllKeys)
```

[Разбор связанной реализации](symbols-0745.md#sym-744377)

<a id="sym-744387"></a>

## UScriptableToolKeyInputBehavior::CreateNewBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 30 · prototype

```
UKeyInputBehavior * UScriptableToolKeyInputBehavior::CreateNewBehavior() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744379)

<a id="sym-744388"></a>

## UScriptableToolKeyInputBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 31 · prototype

```
UInputBehavior * UScriptableToolKeyInputBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744380)

<a id="sym-744389"></a>

## UScriptableToolKeyInputBehavior::OnKeyPressed

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 33 · prototype

```
void UScriptableToolKeyInputBehavior::OnKeyPressed(const FKey & KeyID)
```

[Разбор связанной реализации](symbols-0745.md#sym-744381)

<a id="sym-744390"></a>

## UScriptableToolKeyInputBehavior::OnKeyReleased

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 34 · prototype

```
void UScriptableToolKeyInputBehavior::OnKeyReleased(const FKey & KeyID)
```

[Разбор связанной реализации](symbols-0745.md#sym-744382)

<a id="sym-744391"></a>

## UScriptableToolKeyInputBehavior::OnForceEndCapture

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 35 · prototype

```
void UScriptableToolKeyInputBehavior::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-0745.md#sym-744383)

<a id="sym-744392"></a>

## UScriptableToolKeyInputBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolKeyInputBehavior.h, строка 37 · prototype

```
void UScriptableToolKeyInputBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744384)

<a id="sym-744393"></a>

## UScriptableToolMouseHoverBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 11 · function

```
void UScriptableToolMouseHoverBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate HoverModifierCheckFuncIn,FBeginHoverSequenceHitTestDelegate BeginHoverSequenceHitTestFuncIn,FOnBeginHoverDelegate OnBeginHoverFuncIn,FOnUpdateHoverDelegate OnUpdateHoverFuncIn,FOnEndHoverDelegate OnEndHoverFuncIn)
```

AST · строки 11–43

```
18 Записывает в BehaviorHost значение BehaviorHostIn
19 Записывает в Behavior значение NewObject<UMouseHoverBehavior>()
20 Записывает в HoverModifierCheckFunc значение HoverModifierCheckFuncIn
21 Записывает в BeginHoverSequenceHitTestFunc значение BeginHoverSequenceHitTestFuncIn
22 Записывает в OnBeginHoverFunc значение OnBeginHoverFuncIn
23 Записывает в OnUpdateHoverFunc значение OnUpdateHoverFuncIn
24 Записывает в OnEndHoverFunc значение OnEndHoverFuncIn
26 Вызывает Behavior->Initialize(this)
28 Записывает в Behavior->HoverModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (HoverModifierCheckFunc.IsBound()) { bResult = HoverModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
38 Вызывает BehaviorHost->AddInputBehavior(Behavior)
40 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
41 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
42 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
```

<a id="sym-744394"></a>

## UScriptableToolMouseHoverBehavior::Init::__anon87249de80102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 29 · function

```
UScriptableToolMouseHoverBehavior::Init::__anon87249de80102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 29–36

```
28 Захват лямбды — [this]
30 Объявляет — bool bResult = true;
31 Если (HoverModifierCheckFunc.IsBound())
33   Записывает в bResult значение HoverModifierCheckFunc.Execute(InputDeviceState)
35 Возвращает bResult
```

<a id="sym-744395"></a>

## UScriptableToolMouseHoverBehavior::BeginHoverSequenceHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 45 · function

```
FInputRayHit UScriptableToolMouseHoverBehavior::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 45–53

```
47 Объявляет — FInputRayHit RayHit;
48 Если (BeginHoverSequenceHitTestFunc.IsBound())
50   Записывает в RayHit значение BeginHoverSequenceHitTestFunc.Execute(PressPos, BehaviorHost->GetActiveModifiers())
52 Возвращает RayHit
```

<a id="sym-744396"></a>

## UScriptableToolMouseHoverBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 55 · function

```
UInputBehavior * UScriptableToolMouseHoverBehavior::GetWrappedBehavior()
```

AST · строки 55–58

```
57 Возвращает Behavior
```

<a id="sym-744397"></a>

## UScriptableToolMouseHoverBehavior::OnBeginHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 60 · function

```
void UScriptableToolMouseHoverBehavior::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 60–63

```
62 Вызывает OnBeginHoverFunc.ExecuteIfBound(DevicePos, BehaviorHost->GetActiveModifiers())
```

<a id="sym-744398"></a>

## UScriptableToolMouseHoverBehavior::OnUpdateHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 65 · function

```
bool UScriptableToolMouseHoverBehavior::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 65–73

```
67 Объявляет — bool bShouldContinue = false;
68 Если (OnUpdateHoverFunc.IsBound())
70   Записывает в bShouldContinue значение OnUpdateHoverFunc.Execute(DevicePos, BehaviorHost->GetActiveModifiers())
72 Возвращает bShouldContinue
```

<a id="sym-744399"></a>

## UScriptableToolMouseHoverBehavior::OnEndHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 75 · function

```
void UScriptableToolMouseHoverBehavior::OnEndHover()
```

Передаёт управление OnEndHoverFunc.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает OnEndHoverFunc.ExecuteIfBound()
```

<a id="sym-744400"></a>

## UScriptableToolMouseHoverBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.cpp, строка 80 · function

```
void UScriptableToolMouseHoverBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744401"></a>

## UScriptableToolMouseHoverBehavior::UScriptableToolMouseHoverBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 21 · function

```
UScriptableToolMouseHoverBehavior::UScriptableToolMouseHoverBehavior()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-744402"></a>

## UScriptableToolMouseHoverBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 23 · prototype

```
void UScriptableToolMouseHoverBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate HoverModifierCheckFuncIn,FBeginHoverSequenceHitTestDelegate BeginHoverSequenceHitTestFuncIn,FOnBeginHoverDelegate OnBeginHoverFuncIn,FOnUpdateHoverDelegate OnUpdateHoverFuncIn,FOnEndHoverDelegate OnEndHoverFuncIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744393)

<a id="sym-744403"></a>

## UScriptableToolMouseHoverBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 30 · prototype

```
UInputBehavior * UScriptableToolMouseHoverBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744396)

<a id="sym-744404"></a>

## UScriptableToolMouseHoverBehavior::BeginHoverSequenceHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 32 · prototype

```
FInputRayHit UScriptableToolMouseHoverBehavior::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744395)

<a id="sym-744405"></a>

## UScriptableToolMouseHoverBehavior::OnBeginHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 33 · prototype

```
void UScriptableToolMouseHoverBehavior::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744397)

<a id="sym-744406"></a>

## UScriptableToolMouseHoverBehavior::OnUpdateHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 34 · prototype

```
bool UScriptableToolMouseHoverBehavior::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744398)

<a id="sym-744407"></a>

## UScriptableToolMouseHoverBehavior::OnEndHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 35 · prototype

```
void UScriptableToolMouseHoverBehavior::OnEndHover()
```

[Разбор связанной реализации](symbols-0745.md#sym-744399)

<a id="sym-744408"></a>

## UScriptableToolMouseHoverBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseHoverBehavior.h, строка 36 · prototype

```
void UScriptableToolMouseHoverBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744400)

<a id="sym-744409"></a>

## UScriptableToolMouseWheelBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 11 · function

```
void UScriptableToolMouseWheelBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestShouldRespondToMouseWheelDelegate TestShouldRespondToMouseWheelFuncIn,FOnMouseWheelScrollUpDelegate OnMouseWheelScrollUpFuncIn,FOnMouseWheelScrollDownDelegate OnMouseWheelScrollDownFuncIn)
```

AST · строки 11–41

```
17 Записывает в BehaviorHost значение BehaviorHostIn
18 Записывает в Behavior значение NewObject<UMouseWheelInputBehavior>()
19 Записывает в ModifierCheckFunc значение ModifierCheckFuncIn
20 Записывает в TestShouldRespondToMouseWheelFunc значение TestShouldRespondToMouseWheelFuncIn
21 Записывает в OnMouseWheelScrollUpFunc значение OnMouseWheelScrollUpFuncIn
22 Записывает в OnMouseWheelScrollDownFunc значение OnMouseWheelScrollDownFuncIn
24 Вызывает Behavior->Initialize(this)
25 Записывает в Behavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (ModifierCheckFunc.IsBound()) { bResult = ModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
35 Вызывает BehaviorHost->AddInputBehavior(Behavior)
37 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
38 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
39 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
```

<a id="sym-744410"></a>

## UScriptableToolMouseWheelBehavior::Init::__anon187c4ff90102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 25 · function

```
UScriptableToolMouseWheelBehavior::Init::__anon187c4ff90102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 25–32

```
25 Захват лямбды — [this]
26 Объявляет — bool bResult = true;
27 Если (ModifierCheckFunc.IsBound())
29   Записывает в bResult значение ModifierCheckFunc.Execute(InputDeviceState)
31 Возвращает bResult
```

<a id="sym-744411"></a>

## UScriptableToolMouseWheelBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 43 · function

```
UInputBehavior * UScriptableToolMouseWheelBehavior::GetWrappedBehavior()
```

AST · строки 43–46

```
45 Возвращает Behavior
```

<a id="sym-744412"></a>

## UScriptableToolMouseWheelBehavior::ShouldRespondToMouseWheel

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 48 · function

```
FInputRayHit UScriptableToolMouseWheelBehavior::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

AST · строки 48–56

```
50 Объявляет — FInputRayHit RayHit;
51 Если (TestShouldRespondToMouseWheelFunc.IsBound())
53   Записывает в RayHit значение TestShouldRespondToMouseWheelFunc.Execute(CurrentPos)
55 Возвращает RayHit
```

<a id="sym-744413"></a>

## UScriptableToolMouseWheelBehavior::OnMouseWheelScrollUp

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 58 · function

```
void UScriptableToolMouseWheelBehavior::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

AST · строки 58–61

```
60 Вызывает OnMouseWheelScrollUpFunc.ExecuteIfBound(CurrentPos, BehaviorHost->GetActiveModifiers())
```

<a id="sym-744414"></a>

## UScriptableToolMouseWheelBehavior::OnMouseWheelScrollDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 63 · function

```
void UScriptableToolMouseWheelBehavior::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

AST · строки 63–66

```
65 Вызывает OnMouseWheelScrollDownFunc.ExecuteIfBound(CurrentPos, BehaviorHost->GetActiveModifiers())
```

<a id="sym-744415"></a>

## UScriptableToolMouseWheelBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.cpp, строка 68 · function

```
void UScriptableToolMouseWheelBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744416"></a>

## UScriptableToolMouseWheelBehavior::UScriptableToolMouseWheelBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 21 · function

```
UScriptableToolMouseWheelBehavior::UScriptableToolMouseWheelBehavior()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-744417"></a>

## UScriptableToolMouseWheelBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 23 · prototype

```
void UScriptableToolMouseWheelBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestShouldRespondToMouseWheelDelegate TestShouldRespondToMouseWheelFuncIn,FOnMouseWheelScrollUpDelegate OnMouseWheelScrollUpFuncIn,FOnMouseWheelScrollDownDelegate OnMouseWheelScrollDownFuncIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744409)

<a id="sym-744418"></a>

## UScriptableToolMouseWheelBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 29 · prototype

```
UInputBehavior * UScriptableToolMouseWheelBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744411)

<a id="sym-744419"></a>

## UScriptableToolMouseWheelBehavior::ShouldRespondToMouseWheel

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 31 · prototype

```
FInputRayHit UScriptableToolMouseWheelBehavior::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744412)

<a id="sym-744420"></a>

## UScriptableToolMouseWheelBehavior::OnMouseWheelScrollUp

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 32 · prototype

```
void UScriptableToolMouseWheelBehavior::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744413)

<a id="sym-744421"></a>

## UScriptableToolMouseWheelBehavior::OnMouseWheelScrollDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 33 · prototype

```
void UScriptableToolMouseWheelBehavior::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744414)

<a id="sym-744422"></a>

## UScriptableToolMouseWheelBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMouseWheelBehavior.h, строка 34 · prototype

```
void UScriptableToolMouseWheelBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744415)

<a id="sym-744423"></a>

## UScriptableToolClickSequenceBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 10 · function

```
void UScriptableToolClickSequenceBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FMouseBehaviorModiferCheckDelegate HoverModifierCheckFuncIn,FOnBeginSequencePreviewDelegate OnBeginSequencePreviewFuncIn,FCanBeginClickSequenceDelegate CanBeginClickSequenceFuncIn,FOnBeginClickSequenceDelegate OnBeginClickSequenceFuncIn,FOnNextSequencePreviewDelegate OnNextSequencePreviewFuncIn,FOnNextSequenceClickDelegate OnNextSequenceClickFuncIn,FOnTerminateClickSequenceDelegate OnTerminateClickSequenceFuncIn,FRequestAbortClickSequenceDelegate RequestAbortClickSequenceFuncIn,EScriptableToolMouseButton MouseButtonIn)
```

AST · строки 10–80

```
22 Записывает в BehaviorHost значение BehaviorHostIn
23 Записывает в Behavior значение NewObject<UMultiClickSequenceInputBehavior>()
24 Записывает в ModifierCheckFunc значение ModifierCheckFuncIn
25 Записывает в HoverModifierCheckFunc значение HoverModifierCheckFuncIn
26 Записывает в OnBeginSequencePreviewFunc значение OnBeginSequencePreviewFuncIn
27 Записывает в CanBeginClickSequenceFunc значение CanBeginClickSequenceFuncIn
28 Записывает в OnBeginClickSequenceFunc значение OnBeginClickSequenceFuncIn
29 Записывает в OnNextSequencePreviewFunc значение OnNextSequencePreviewFuncIn
30 Записывает в OnNextSequenceClickFunc значение OnNextSequenceClickFuncIn
31 Записывает в OnTerminateClickSequenceFunc значение OnTerminateClickSequenceFuncIn
32 Записывает в RequestAbortClickSequenceFunc значение RequestAbortClickSequenceFuncIn
33 Записывает в MouseButton значение MouseButtonIn
35 Вызывает Behavior->Initialize(this)
36 Записывает в Behavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (ModifierCheckFunc.IsBound()) { bResult = ModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
45 Записывает в Behavior->HoverModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (HoverModifierCheckFunc.IsBound()) { bResult = HoverModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
54 Вызывает BehaviorHost->AddInputBehavior(Behavior)
56 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
57 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
58 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
60 Выбор ветви — switch (MouseButton)
62   Ветка EScriptableToolMouseButton::LeftButton
64     Вызывает Behavior->SetUseLeftMouseButton()
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EScriptableToolMouseButton::RightButton
69     Вызывает Behavior->SetUseRightMouseButton()
70     Выходит из ближайшего цикла или switch — break;
72   Ветка EScriptableToolMouseButton::MiddleButton
74     Вызывает Behavior->SetUseMiddleMouseButton()
75     Выходит из ближайшего цикла или switch — break;
77   Ветка default
78     Вызывает ensure(false)
```

<a id="sym-744424"></a>

## UScriptableToolClickSequenceBehavior::Init::__anone06261050102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 36 · function

```
UScriptableToolClickSequenceBehavior::Init::__anone06261050102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 36–43

```
36 Захват лямбды — [this]
37 Объявляет — bool bResult = true;
38 Если (ModifierCheckFunc.IsBound())
40   Записывает в bResult значение ModifierCheckFunc.Execute(InputDeviceState)
42 Возвращает bResult
```

<a id="sym-744425"></a>

## UScriptableToolClickSequenceBehavior::Init::__anone06261050202

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 45 · function

```
UScriptableToolClickSequenceBehavior::Init::__anone06261050202(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 45–52

```
45 Захват лямбды — [this]
46 Объявляет — bool bResult = true;
47 Если (HoverModifierCheckFunc.IsBound())
49   Записывает в bResult значение HoverModifierCheckFunc.Execute(InputDeviceState)
51 Возвращает bResult
```

<a id="sym-744426"></a>

## UScriptableToolClickSequenceBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 82 · function

```
UInputBehavior * UScriptableToolClickSequenceBehavior::GetWrappedBehavior()
```

AST · строки 82–85

```
84 Возвращает Behavior
```

<a id="sym-744427"></a>

## UScriptableToolClickSequenceBehavior::OnBeginSequencePreview

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 87 · function

```
void UScriptableToolClickSequenceBehavior::OnBeginSequencePreview(const FInputDeviceRay & ClickPos)
```

AST · строки 87–90

```
89 Вызывает OnBeginSequencePreviewFunc.ExecuteIfBound(ClickPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744428"></a>

## UScriptableToolClickSequenceBehavior::CanBeginClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 92 · function

```
bool UScriptableToolClickSequenceBehavior::CanBeginClickSequence(const FInputDeviceRay & ClickPos)
```

AST · строки 92–100

```
94 Объявляет — bool bShouldBegin = false;
95 Если (CanBeginClickSequenceFunc.IsBound())
97   Записывает в bShouldBegin значение CanBeginClickSequenceFunc.Execute(ClickPos, MouseButton)
99 Возвращает bShouldBegin
```

<a id="sym-744429"></a>

## UScriptableToolClickSequenceBehavior::OnBeginClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 102 · function

```
void UScriptableToolClickSequenceBehavior::OnBeginClickSequence(const FInputDeviceRay & ClickPos)
```

AST · строки 102–106

```
104 Вызывает OnBeginClickSequenceFunc.ExecuteIfBound(ClickPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744430"></a>

## UScriptableToolClickSequenceBehavior::OnNextSequencePreview

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 108 · function

```
void UScriptableToolClickSequenceBehavior::OnNextSequencePreview(const FInputDeviceRay & ClickPos)
```

AST · строки 108–111

```
110 Вызывает OnNextSequencePreviewFunc.ExecuteIfBound(ClickPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744431"></a>

## UScriptableToolClickSequenceBehavior::OnNextSequenceClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 113 · function

```
bool UScriptableToolClickSequenceBehavior::OnNextSequenceClick(const FInputDeviceRay & ClickPos)
```

AST · строки 113–121

```
115 Объявляет — bool bShouldContinue = false;
116 Если (OnNextSequenceClickFunc.IsBound())
118   Записывает в bShouldContinue значение OnNextSequenceClickFunc.Execute(ClickPos, BehaviorHost->GetActiveModifiers(), MouseButton)
120 Возвращает bShouldContinue
```

<a id="sym-744432"></a>

## UScriptableToolClickSequenceBehavior::OnTerminateClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 123 · function

```
void UScriptableToolClickSequenceBehavior::OnTerminateClickSequence()
```

AST · строки 123–126

```
125 Вызывает OnTerminateClickSequenceFunc.ExecuteIfBound(BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744433"></a>

## UScriptableToolClickSequenceBehavior::RequestAbortClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 128 · function

```
bool UScriptableToolClickSequenceBehavior::RequestAbortClickSequence()
```

AST · строки 128–136

```
130 Объявляет — bool bShouldTerminate = false;
131 Если (RequestAbortClickSequenceFunc.IsBound())
133   Записывает в bShouldTerminate значение RequestAbortClickSequenceFunc.Execute()
135 Возвращает bShouldTerminate
```

<a id="sym-744434"></a>

## UScriptableToolClickSequenceBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.cpp, строка 138 · function

```
void UScriptableToolClickSequenceBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744435"></a>

## UScriptableToolClickSequenceBehavior::UScriptableToolClickSequenceBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 21 · function

```
UScriptableToolClickSequenceBehavior::UScriptableToolClickSequenceBehavior()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-744436"></a>

## UScriptableToolClickSequenceBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 23 · prototype

```
void UScriptableToolClickSequenceBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FMouseBehaviorModiferCheckDelegate HoverModifierCheckFuncIn,FOnBeginSequencePreviewDelegate OnBeginSequencePreviewFuncIn,FCanBeginClickSequenceDelegate CanBeginClickSequenceFuncIn,FOnBeginClickSequenceDelegate OnBeginClickSequenceFuncIn,FOnNextSequencePreviewDelegate OnNextSequencePreviewFuncIn,FOnNextSequenceClickDelegate OnNextSequenceClickFuncIn,FOnTerminateClickSequenceDelegate OnTerminateClickSequenceFuncIn,FRequestAbortClickSequenceDelegate RequestAbortClickSequenceFuncIn,EScriptableToolMouseButton MouseButtonIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744423)

<a id="sym-744437"></a>

## UScriptableToolClickSequenceBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 35 · prototype

```
UInputBehavior * UScriptableToolClickSequenceBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744426)

<a id="sym-744438"></a>

## UScriptableToolClickSequenceBehavior::OnBeginSequencePreview

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 37 · prototype

```
void UScriptableToolClickSequenceBehavior::OnBeginSequencePreview(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744427)

<a id="sym-744439"></a>

## UScriptableToolClickSequenceBehavior::CanBeginClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 38 · prototype

```
bool UScriptableToolClickSequenceBehavior::CanBeginClickSequence(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744428)

<a id="sym-744440"></a>

## UScriptableToolClickSequenceBehavior::OnBeginClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 39 · prototype

```
void UScriptableToolClickSequenceBehavior::OnBeginClickSequence(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744429)

<a id="sym-744441"></a>

## UScriptableToolClickSequenceBehavior::OnNextSequencePreview

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 40 · prototype

```
void UScriptableToolClickSequenceBehavior::OnNextSequencePreview(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744430)

<a id="sym-744442"></a>

## UScriptableToolClickSequenceBehavior::OnNextSequenceClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 41 · prototype

```
bool UScriptableToolClickSequenceBehavior::OnNextSequenceClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744431)

<a id="sym-744443"></a>

## UScriptableToolClickSequenceBehavior::OnTerminateClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 42 · prototype

```
void UScriptableToolClickSequenceBehavior::OnTerminateClickSequence()
```

[Разбор связанной реализации](symbols-0745.md#sym-744432)

<a id="sym-744444"></a>

## UScriptableToolClickSequenceBehavior::RequestAbortClickSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 43 · prototype

```
bool UScriptableToolClickSequenceBehavior::RequestAbortClickSequence()
```

[Разбор связанной реализации](symbols-0745.md#sym-744433)

<a id="sym-744445"></a>

## UScriptableToolClickSequenceBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolMultiClickSequenceBehavior.h, строка 44 · prototype

```
void UScriptableToolClickSequenceBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744434)

<a id="sym-744446"></a>

## UScriptableToolSingleClickBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 10 · function

```
void UScriptableToolSingleClickBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestIfHitByClickDelegate TestIfHitByClickFuncIn,FOnHitByClickDelegate OnHitByClickFuncIn,EScriptableToolMouseButton MouseButtonIn,bool bHitTestOnReleaseIn)
```

AST · строки 10–64

```
19 Записывает в BehaviorHost значение BehaviorHostIn
20 Записывает в Behavior значение CreateNewBehavior()
21 Записывает в ModifierCheckFunc значение ModifierCheckFuncIn
22 Записывает в TestIfHitByClickFunc значение TestIfHitByClickFuncIn
23 Записывает в OnHitByClickFunc значение OnHitByClickFuncIn
24 Записывает в MouseButton значение MouseButtonIn
26 Вызывает Behavior->Initialize(this)
27 Записывает в Behavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (ModifierCheckFunc.IsBound()) { bResult = ModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
36 Записывает в Behavior->HitTestOnRelease значение bHitTestOnReleaseIn
38 Вызывает BehaviorHost->AddInputBehavior(Behavior)
40 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
41 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
42 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
44 Выбор ветви — switch (MouseButton)
46   Ветка EScriptableToolMouseButton::LeftButton
48     Вызывает Behavior->SetUseLeftMouseButton()
49     Выходит из ближайшего цикла или switch — break;
51   Ветка EScriptableToolMouseButton::RightButton
53     Вызывает Behavior->SetUseRightMouseButton()
54     Выходит из ближайшего цикла или switch — break;
56   Ветка EScriptableToolMouseButton::MiddleButton
58     Вызывает Behavior->SetUseMiddleMouseButton()
59     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Вызывает ensure(false)
```

<a id="sym-744447"></a>

## UScriptableToolSingleClickBehavior::Init::__anon012b73830102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 27 · function

```
UScriptableToolSingleClickBehavior::Init::__anon012b73830102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 27–34

```
27 Захват лямбды — [this]
28 Объявляет — bool bResult = true;
29 Если (ModifierCheckFunc.IsBound())
31   Записывает в bResult значение ModifierCheckFunc.Execute(InputDeviceState)
33 Возвращает bResult
```

<a id="sym-744448"></a>

## UScriptableToolSingleClickBehavior::CreateNewBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 66 · function

```
USingleClickInputBehavior * UScriptableToolSingleClickBehavior::CreateNewBehavior() const
```

AST · строки 66–69

```
68 Возвращает NewObject<USingleClickInputBehavior>()
```

<a id="sym-744449"></a>

## UScriptableToolSingleClickBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 71 · function

```
UInputBehavior * UScriptableToolSingleClickBehavior::GetWrappedBehavior()
```

AST · строки 71–74

```
73 Возвращает Behavior
```

<a id="sym-744450"></a>

## UScriptableToolSingleClickBehavior::IsHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 76 · function

```
FInputRayHit UScriptableToolSingleClickBehavior::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 76–84

```
78 Объявляет — FInputRayHit RayHit;
79 Если (TestIfHitByClickFunc.IsBound())
81   Записывает в RayHit значение TestIfHitByClickFunc.Execute(ClickPos, MouseButton)
83 Возвращает RayHit
```

<a id="sym-744451"></a>

## UScriptableToolSingleClickBehavior::OnClicked

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 86 · function

```
void UScriptableToolSingleClickBehavior::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 86–89

```
88 Вызывает OnHitByClickFunc.ExecuteIfBound(ClickPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744452"></a>

## UScriptableToolSingleClickBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.cpp, строка 91 · function

```
void UScriptableToolSingleClickBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744453"></a>

## UScriptableToolSingleClickBehavior::UScriptableToolSingleClickBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 20 · function

```
UScriptableToolSingleClickBehavior::UScriptableToolSingleClickBehavior()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-744454"></a>

## UScriptableToolSingleClickBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 22 · prototype

```
void UScriptableToolSingleClickBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestIfHitByClickDelegate TestIfHitByClickFuncIn,FOnHitByClickDelegate OnHitByClickFuncIn,EScriptableToolMouseButton MouseButtonIn,bool bHitTestOnReleaseIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744446)

<a id="sym-744455"></a>

## UScriptableToolSingleClickBehavior::CreateNewBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 29 · prototype

```
USingleClickInputBehavior * UScriptableToolSingleClickBehavior::CreateNewBehavior() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744448)

<a id="sym-744456"></a>

## UScriptableToolSingleClickBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 30 · prototype

```
UInputBehavior * UScriptableToolSingleClickBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744449)

<a id="sym-744457"></a>

## UScriptableToolSingleClickBehavior::IsHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 32 · prototype

```
FInputRayHit UScriptableToolSingleClickBehavior::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744450)

<a id="sym-744458"></a>

## UScriptableToolSingleClickBehavior::OnClicked

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 33 · prototype

```
void UScriptableToolSingleClickBehavior::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744451)

<a id="sym-744459"></a>

## UScriptableToolSingleClickBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickBehavior.h, строка 34 · prototype

```
void UScriptableToolSingleClickBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744452)

<a id="sym-744460"></a>

## UScriptableToolSingleClickOrDragBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 11 · function

```
void UScriptableToolSingleClickOrDragBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestIfHitByClickDelegate TestIfHitByClickFuncIn,FOnHitByClickDelegate OnHitByClickFuncIn,FTestCanBeginClickDragSequenceDelegate TestCanBeginClickDragSequenceFuncIn,FOnClickPressDelegate OnClickPressFuncIn,FOnClickDragDelegate OnClickDragFuncIn,FOnClickReleaseDelegate OnClickReleaseFuncIn,FOnTerminateDragSequenceDelegate OnTerminateDragSequenceFuncIn,EScriptableToolMouseButton MouseButtonIn,bool bBeginDragIfClickTargetNotHitIn,float ClickDistanceThresholdIn)
```

AST · строки 11–75

```
24 Записывает в BehaviorHost значение BehaviorHostIn
25 Записывает в Behavior значение NewObject<USingleClickOrDragInputBehavior>()
26 Записывает в ModifierCheckFunc значение ModifierCheckFuncIn
27 Записывает в TestIfHitByClickFunc значение TestIfHitByClickFuncIn
28 Записывает в OnHitByClickFunc значение OnHitByClickFuncIn
29 Записывает в TestCanBeginClickDragSequenceFunc значение TestCanBeginClickDragSequenceFuncIn
30 Записывает в OnClickPressFunc значение OnClickPressFuncIn
31 Записывает в OnClickDragFunc значение OnClickDragFuncIn
32 Записывает в OnClickReleaseFunc значение OnClickReleaseFuncIn
33 Записывает в OnTerminateDragSequenceFunc значение OnTerminateDragSequenceFuncIn
34 Записывает в MouseButton значение MouseButtonIn
36 Вызывает Behavior->Initialize(this, this)
37 Записывает в Behavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { bool bResult = true; if (ModifierCheckFunc.IsBound()) { bResult = ModifierCheckFunc.Execute(InputDeviceState); } return bResult; }
46 Записывает в Behavior->bBeginDragIfClickTargetNotHit значение bBeginDragIfClickTargetNotHitIn
47 Записывает в Behavior->ClickDistanceThreshold значение ClickDistanceThresholdIn
49 Вызывает BehaviorHost->AddInputBehavior(Behavior)
51 Вызывает Behavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
52 Вызывает Behavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
53 Вызывает Behavior->Modifiers.RegisterModifier(3, FInputDeviceState::IsAltKeyDown)
55 Выбор ветви — switch (MouseButton)
57   Ветка EScriptableToolMouseButton::LeftButton
59     Вызывает Behavior->SetUseLeftMouseButton()
60     Выходит из ближайшего цикла или switch — break;
62   Ветка EScriptableToolMouseButton::RightButton
64     Вызывает Behavior->SetUseRightMouseButton()
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EScriptableToolMouseButton::MiddleButton
69     Вызывает Behavior->SetUseMiddleMouseButton()
70     Выходит из ближайшего цикла или switch — break;
72   Ветка default
73     Вызывает ensure(false)
```

<a id="sym-744461"></a>

## UScriptableToolSingleClickOrDragBehavior::Init::__anon0eee52420102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 37 · function

```
UScriptableToolSingleClickOrDragBehavior::Init::__anon0eee52420102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 37–44

```
37 Захват лямбды — [this]
38 Объявляет — bool bResult = true;
39 Если (ModifierCheckFunc.IsBound())
41   Записывает в bResult значение ModifierCheckFunc.Execute(InputDeviceState)
43 Возвращает bResult
```

<a id="sym-744462"></a>

## UScriptableToolSingleClickOrDragBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 77 · function

```
UInputBehavior * UScriptableToolSingleClickOrDragBehavior::GetWrappedBehavior()
```

AST · строки 77–80

```
79 Возвращает Behavior
```

<a id="sym-744463"></a>

## UScriptableToolSingleClickOrDragBehavior::IsHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 82 · function

```
FInputRayHit UScriptableToolSingleClickOrDragBehavior::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 82–90

```
84 Объявляет — FInputRayHit RayHit;
85 Если (TestIfHitByClickFunc.IsBound())
87   Записывает в RayHit значение TestIfHitByClickFunc.Execute(ClickPos, MouseButton)
89 Возвращает RayHit
```

<a id="sym-744464"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClicked

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 92 · function

```
void UScriptableToolSingleClickOrDragBehavior::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 92–95

```
94 Вызывает OnHitByClickFunc.ExecuteIfBound(ClickPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744465"></a>

## UScriptableToolSingleClickOrDragBehavior::CanBeginClickDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 97 · function

```
FInputRayHit UScriptableToolSingleClickOrDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 97–105

```
99 Объявляет — FInputRayHit RayHit;
100 Если (TestCanBeginClickDragSequenceFunc.IsBound())
102   Записывает в RayHit значение TestCanBeginClickDragSequenceFunc.Execute(PressPos, BehaviorHost->GetActiveModifiers(), MouseButton)
104 Возвращает RayHit
```

<a id="sym-744466"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClickPress

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 107 · function

```
void UScriptableToolSingleClickOrDragBehavior::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 107–110

```
109 Вызывает OnClickPressFunc.ExecuteIfBound(PressPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744467"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 112 · function

```
void UScriptableToolSingleClickOrDragBehavior::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 112–115

```
114 Вызывает OnClickDragFunc.ExecuteIfBound(DragPos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744468"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClickRelease

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 117 · function

```
void UScriptableToolSingleClickOrDragBehavior::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 117–120

```
119 Вызывает OnClickReleaseFunc.ExecuteIfBound(ReleasePos, BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744469"></a>

## UScriptableToolSingleClickOrDragBehavior::OnTerminateDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 122 · function

```
void UScriptableToolSingleClickOrDragBehavior::OnTerminateDragSequence()
```

AST · строки 122–125

```
124 Вызывает OnTerminateDragSequenceFunc.ExecuteIfBound(BehaviorHost->GetActiveModifiers(), MouseButton)
```

<a id="sym-744470"></a>

## UScriptableToolSingleClickOrDragBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.cpp, строка 127 · function

```
void UScriptableToolSingleClickOrDragBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Передаёт управление BehaviorHost->OnUpdateModifierState с аргументами ModifierID, bIsOn. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает BehaviorHost->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-744471"></a>

## UScriptableToolSingleClickOrDragBehavior::UScriptableToolSingleClickOrDragBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 21 · function

```
UScriptableToolSingleClickOrDragBehavior::UScriptableToolSingleClickOrDragBehavior()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-744472"></a>

## UScriptableToolSingleClickOrDragBehavior::Init

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 23 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::Init(TObjectPtr<UScriptableModularBehaviorTool> BehaviorHostIn,FMouseBehaviorModiferCheckDelegate ModifierCheckFuncIn,FTestIfHitByClickDelegate TestIfHitByClickFuncIn,FOnHitByClickDelegate OnHitByClickFuncIn,FTestCanBeginClickDragSequenceDelegate TestCanBeginClickDragSequenceFuncIn,FOnClickPressDelegate OnClickPressFuncIn,FOnClickDragDelegate OnClickDragFuncIn,FOnClickReleaseDelegate OnClickReleaseFuncIn,FOnTerminateDragSequenceDelegate OnTerminateDragSequenceFuncIn,EScriptableToolMouseButton MouseButtonIn,bool bBeginDragIfClickTargetNotHitIn,float ClickDistanceThresholdIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744460)

<a id="sym-744473"></a>

## UScriptableToolSingleClickOrDragBehavior::GetWrappedBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 36 · prototype

```
UInputBehavior * UScriptableToolSingleClickOrDragBehavior::GetWrappedBehavior()
```

[Разбор связанной реализации](symbols-0745.md#sym-744462)

<a id="sym-744474"></a>

## UScriptableToolSingleClickOrDragBehavior::IsHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 38 · prototype

```
FInputRayHit UScriptableToolSingleClickOrDragBehavior::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744463)

<a id="sym-744475"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClicked

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 39 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744464)

<a id="sym-744476"></a>

## UScriptableToolSingleClickOrDragBehavior::CanBeginClickDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 40 · prototype

```
FInputRayHit UScriptableToolSingleClickOrDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744465)

<a id="sym-744477"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClickPress

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 41 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744466)

<a id="sym-744478"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 42 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744467)

<a id="sym-744479"></a>

## UScriptableToolSingleClickOrDragBehavior::OnClickRelease

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 43 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744468)

<a id="sym-744480"></a>

## UScriptableToolSingleClickOrDragBehavior::OnTerminateDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 44 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0745.md#sym-744469)

<a id="sym-744481"></a>

## UScriptableToolSingleClickOrDragBehavior::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Behaviors/ScriptableToolSingleClickOrDragBehavior.h, строка 45 · prototype

```
void UScriptableToolSingleClickOrDragBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744470)

<a id="sym-744482"></a>

## UScriptableToolLine::SetLineID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 8 · function

```
void UScriptableToolLine::SetLineID(int32 LineIDIn)
```

Выполняет присваивание LineID из LineIDIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в LineID значение LineIDIn
```

<a id="sym-744483"></a>

## UScriptableToolLine::GetLineID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 13 · function

```
int32 UScriptableToolLine::GetLineID() const
```

AST · строки 13–16

```
15 Возвращает LineID
```

<a id="sym-744484"></a>

## UScriptableToolLine::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 18 · function

```
bool UScriptableToolLine::IsDirty() const
```

AST · строки 18–21

```
20 Возвращает bIsDirty
```

<a id="sym-744485"></a>

## UScriptableToolLine::GenerateLineDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 23 · function

```
FRenderableLine UScriptableToolLine::GenerateLineDescription()
```

AST · строки 23–27

```
25 Записывает в bIsDirty значение false
26 Возвращает LineDescription
```

<a id="sym-744486"></a>

## UScriptableToolLine::SetLineStart

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 29 · function

```
void UScriptableToolLine::SetLineStart(FVector LineStartIn)
```

AST · строки 29–33

```
31 Записывает в LineDescription.Start значение LineStartIn
32 Записывает в bIsDirty значение true
```

<a id="sym-744487"></a>

## UScriptableToolLine::SetLineEnd

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 35 · function

```
void UScriptableToolLine::SetLineEnd(FVector LineEndIn)
```

AST · строки 35–39

```
37 Записывает в LineDescription.End значение LineEndIn
38 Записывает в bIsDirty значение true
```

<a id="sym-744488"></a>

## UScriptableToolLine::SetLineEndPoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 41 · function

```
void UScriptableToolLine::SetLineEndPoints(FVector LineStartIn,FVector LineEndIn)
```

AST · строки 41–46

```
43 Записывает в LineDescription.Start значение LineStartIn
44 Записывает в LineDescription.End значение LineEndIn
45 Записывает в bIsDirty значение true
```

<a id="sym-744489"></a>

## UScriptableToolLine::SetLineColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 48 · function

```
void UScriptableToolLine::SetLineColor(FColor LineColorIn)
```

AST · строки 48–52

```
50 Записывает в LineDescription.Color значение LineColorIn
51 Записывает в bIsDirty значение true
```

<a id="sym-744490"></a>

## UScriptableToolLine::SetLineThickness

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 54 · function

```
void UScriptableToolLine::SetLineThickness(float LineThicknessIn)
```

AST · строки 54–58

```
56 Записывает в LineDescription.Thickness значение LineThicknessIn
57 Записывает в bIsDirty значение true
```

<a id="sym-744491"></a>

## UScriptableToolLine::SetLineDepthBias

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLine.cpp, строка 60 · function

```
void UScriptableToolLine::SetLineDepthBias(float LineDepthBiasIn)
```

AST · строки 60–64

```
62 Записывает в LineDescription.DepthBias значение LineDepthBiasIn
63 Записывает в bIsDirty значение true
```

<a id="sym-744492"></a>

## UScriptableToolLineSet::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 11 · function

```
void UScriptableToolLineSet::Initialize(TObjectPtr<UPreviewGeometry> PreviewGeometry)
```

AST · строки 11–15

```
13 Объявляет — FString LineSetID = FGuid::NewGuid().ToString();
14 Записывает в WeakLineSet значение PreviewGeometry->AddLineSet(LineSetID)
```

<a id="sym-744493"></a>

## UScriptableToolLineSet::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 17 · function

```
void UScriptableToolLineSet::OnTick()
```

AST · строки 17–35

```
19 Если (ULineSetComponent* ResolvedLineSet = WeakLineSet.Get())
21   Перебор — for (TObjectPtr<UScriptableToolLine> LineComponent : LineComponents)
23     Если (LineComponent->IsDirty())
25       Объявляет — int32 LineID = LineComponent->GetLineID();
26       Объявляет — FRenderableLine LineDescription = LineComponent->GenerateLineDescription();
28       Вызывает ResolvedLineSet->SetLineStart(LineID, LineDescription.Start)
29       Вызывает ResolvedLineSet->SetLineEnd(LineID, LineDescription.End)
30       Вызывает ResolvedLineSet->SetLineColor(LineID, LineDescription.Color)
31       Вызывает ResolvedLineSet->SetLineThickness(LineID, LineDescription.Thickness)
```

<a id="sym-744494"></a>

## UScriptableToolLineSet::AddLine

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 37 · function

```
UScriptableToolLine * UScriptableToolLineSet::AddLine()
```

AST · строки 37–47

```
39 Объявляет — UScriptableToolLine* NewLine = nullptr;
40 Если (ULineSetComponent* ResolvedLineSet = WeakLineSet.Get())
42   Вызывает LineComponents.Add(NewObject<UScriptableToolLine>(this))
43   Записывает в NewLine значение LineComponents.Last()
44   Вызывает NewLine->SetLineID(ResolvedLineSet->AddLine(NewLine->GenerateLineDescription()))
46 Возвращает NewLine
```

<a id="sym-744495"></a>

## UScriptableToolLineSet::RemoveLine

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 49 · function

```
void UScriptableToolLineSet::RemoveLine(UScriptableToolLine * Line)
```

AST · строки 49–59

```
51 Если (ULineSetComponent* ResolvedLineSet = WeakLineSet.Get())
53   Если (ensure(Line))
55     Вызывает ResolvedLineSet->RemoveLine(Line->GetLineID())
56     Вызывает LineComponents.Remove(Line)
```

<a id="sym-744496"></a>

## UScriptableToolLineSet::RemoveAllLines

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 61 · function

```
void UScriptableToolLineSet::RemoveAllLines()
```

AST · строки 61–68

```
63 Если (ULineSetComponent* ResolvedLineSet = WeakLineSet.Get())
65   Вызывает ResolvedLineSet->Clear()
67 Вызывает LineComponents.Empty()
```

<a id="sym-744497"></a>

## UScriptableToolLineSet::SetAllLinesColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 70 · function

```
void UScriptableToolLineSet::SetAllLinesColor(FColor Color)
```

AST · строки 70–76

```
72 Если (ULineSetComponent* ResolvedLineSet = WeakLineSet.Get())
74   Вызывает ResolvedLineSet->SetAllLinesColor(Color)
```

<a id="sym-744498"></a>

## UScriptableToolLineSet::SetAllLinesThickness

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolLineSet.cpp, строка 78 · function

```
void UScriptableToolLineSet::SetAllLinesThickness(float Thickness)
```

AST · строки 78–84

```
80 Если (ULineSetComponent* ResolvedLineSet = WeakLineSet.Get())
82   Вызывает ResolvedLineSet->SetAllLinesThickness(Thickness)
```

<a id="sym-744499"></a>

## UScriptableToolPoint::SetPointID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 8 · function

```
void UScriptableToolPoint::SetPointID(int32 PointIDIn)
```

Выполняет присваивание PointID из PointIDIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в PointID значение PointIDIn
```

<a id="sym-744500"></a>

## UScriptableToolPoint::GetPointID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 13 · function

```
int32 UScriptableToolPoint::GetPointID() const
```

AST · строки 13–16

```
15 Возвращает PointID
```

<a id="sym-744501"></a>

## UScriptableToolPoint::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 18 · function

```
bool UScriptableToolPoint::IsDirty() const
```

AST · строки 18–21

```
20 Возвращает bIsDirty
```

<a id="sym-744502"></a>

## UScriptableToolPoint::GeneratePointDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 23 · function

```
FRenderablePoint UScriptableToolPoint::GeneratePointDescription()
```

AST · строки 23–27

```
25 Записывает в bIsDirty значение false
26 Возвращает PointDescription
```

<a id="sym-744503"></a>

## UScriptableToolPoint::SetPointPosition

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 29 · function

```
void UScriptableToolPoint::SetPointPosition(FVector PositionIn)
```

AST · строки 29–33

```
31 Записывает в PointDescription.Position значение PositionIn
32 Записывает в bIsDirty значение true
```

<a id="sym-744504"></a>

## UScriptableToolPoint::SetPointColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 35 · function

```
void UScriptableToolPoint::SetPointColor(FColor PointColorIn)
```

AST · строки 35–39

```
37 Записывает в PointDescription.Color значение PointColorIn
38 Записывает в bIsDirty значение true
```

<a id="sym-744505"></a>

## UScriptableToolPoint::SetPointSize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 41 · function

```
void UScriptableToolPoint::SetPointSize(float SizeIn)
```

AST · строки 41–45

```
43 Записывает в PointDescription.Size значение SizeIn
44 Записывает в bIsDirty значение true
```

<a id="sym-744506"></a>

## UScriptableToolPoint::SetPointDepthBias

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPoint.cpp, строка 47 · function

```
void UScriptableToolPoint::SetPointDepthBias(float PointDepthBiasIn)
```

AST · строки 47–51

```
49 Записывает в PointDescription.DepthBias значение PointDepthBiasIn
50 Записывает в bIsDirty значение true
```

<a id="sym-744507"></a>

## UScriptableToolPointSet::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 11 · function

```
void UScriptableToolPointSet::Initialize(TObjectPtr<UPreviewGeometry> PreviewGeometry)
```

AST · строки 11–15

```
13 Объявляет — FString PointSetID = FGuid::NewGuid().ToString();
14 Записывает в WeakPointSet значение PreviewGeometry->AddPointSet(PointSetID)
```

<a id="sym-744508"></a>

## UScriptableToolPointSet::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 17 · function

```
void UScriptableToolPointSet::OnTick()
```

AST · строки 17–34

```
19 Если (UPointSetComponent* ResolvedPointSet = WeakPointSet.Get())
21   Перебор — for (TObjectPtr<UScriptableToolPoint> PointComponent : PointComponents)
23     Если (PointComponent->IsDirty())
25       Объявляет — int32 PointID = PointComponent->GetPointID();
26       Объявляет — FRenderablePoint PointDescription = PointComponent->GeneratePointDescription();
28       Вызывает ResolvedPointSet->SetPointPosition(PointID, PointDescription.Position)
29       Вызывает ResolvedPointSet->SetPointColor(PointID, PointDescription.Color)
30       Вызывает ResolvedPointSet->SetPointSize(PointID, PointDescription.Size)
```

<a id="sym-744509"></a>

## UScriptableToolPointSet::AddPoint

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 36 · function

```
UScriptableToolPoint * UScriptableToolPointSet::AddPoint()
```

AST · строки 36–46

```
38 Объявляет — UScriptableToolPoint* NewPoint = nullptr;
39 Если (UPointSetComponent* ResolvedPointSet = WeakPointSet.Get())
41   Вызывает PointComponents.Add(NewObject<UScriptableToolPoint>(this))
42   Записывает в NewPoint значение PointComponents.Last()
43   Вызывает NewPoint->SetPointID(ResolvedPointSet->AddPoint(NewPoint->GeneratePointDescription()))
45 Возвращает NewPoint
```

<a id="sym-744510"></a>

## UScriptableToolPointSet::RemovePoint

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 48 · function

```
void UScriptableToolPointSet::RemovePoint(UScriptableToolPoint * Point)
```

AST · строки 48–58

```
50 Если (UPointSetComponent* ResolvedPointSet = WeakPointSet.Get())
52   Если (ensure(Point))
54     Вызывает ResolvedPointSet->RemovePoint(Point->GetPointID())
55     Вызывает PointComponents.Remove(Point)
```

<a id="sym-744511"></a>

## UScriptableToolPointSet::RemoveAllPoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 60 · function

```
void UScriptableToolPointSet::RemoveAllPoints()
```

AST · строки 60–67

```
62 Если (UPointSetComponent* ResolvedPointSet = WeakPointSet.Get())
64   Вызывает ResolvedPointSet->Clear()
66 Вызывает PointComponents.Empty()
```

<a id="sym-744512"></a>

## UScriptableToolPointSet::SetAllPointsColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 69 · function

```
void UScriptableToolPointSet::SetAllPointsColor(FColor Color)
```

AST · строки 69–75

```
71 Если (UPointSetComponent* ResolvedPointSet = WeakPointSet.Get())
73   Вызывает ResolvedPointSet->SetAllPointsColor(Color)
```

<a id="sym-744513"></a>

## UScriptableToolPointSet::SetAllPointsSize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolPointSet.cpp, строка 77 · function

```
void UScriptableToolPointSet::SetAllPointsSize(float Size)
```

AST · строки 77–83

```
79 Если (UPointSetComponent* ResolvedPointSet = WeakPointSet.Get())
81   Вызывает ResolvedPointSet->SetAllPointsSize(Size)
```

<a id="sym-744514"></a>

## UScriptableToolTriangle::UScriptableToolTriangle

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 9 · function

```
UScriptableToolTriangle::UScriptableToolTriangle()
```

AST · строки 9–12

```
11 Записывает в TriangleDescription.Material значение UMaterial::GetDefaultMaterial(EMaterialDomain::MD_Surface)
```

<a id="sym-744515"></a>

## UScriptableToolTriangle::SetTriangleID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 14 · function

```
void UScriptableToolTriangle::SetTriangleID(int32 TriangleIDIn)
```

Выполняет присваивание TriangleID из TriangleIDIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в TriangleID значение TriangleIDIn
```

<a id="sym-744516"></a>

## UScriptableToolTriangle::GetTriangleID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 19 · function

```
int32 UScriptableToolTriangle::GetTriangleID() const
```

AST · строки 19–22

```
21 Возвращает TriangleID
```

<a id="sym-744517"></a>

## UScriptableToolTriangle::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 24 · function

```
bool UScriptableToolTriangle::IsDirty() const
```

AST · строки 24–27

```
26 Возвращает bIsDirty
```

<a id="sym-744518"></a>

## UScriptableToolTriangle::GenerateTriangleDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 29 · function

```
FRenderableTriangle UScriptableToolTriangle::GenerateTriangleDescription()
```

AST · строки 29–33

```
31 Записывает в bIsDirty значение false
32 Возвращает TriangleDescription
```

<a id="sym-744519"></a>

## UScriptableToolTriangle::SetTriangleMaterial

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 35 · function

```
void UScriptableToolTriangle::SetTriangleMaterial(UMaterialInterface * Material)
```

AST · строки 35–39

```
37 Записывает в TriangleDescription.Material значение Material
38 Записывает в bIsDirty значение true
```

<a id="sym-744520"></a>

## UScriptableToolTriangle::SetTrianglePoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 41 · function

```
void UScriptableToolTriangle::SetTrianglePoints(FVector A,FVector B,FVector C)
```

AST · строки 41–47

```
43 Записывает в TriangleDescription.Vertex0.Position значение A
44 Записывает в TriangleDescription.Vertex1.Position значение B
45 Записывает в TriangleDescription.Vertex2.Position значение C
46 Записывает в bIsDirty значение true
```

<a id="sym-744521"></a>

## UScriptableToolTriangle::SetTriangleUVs

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 49 · function

```
void UScriptableToolTriangle::SetTriangleUVs(FVector2D A,FVector2D B,FVector2D C)
```

AST · строки 49–55

```
51 Записывает в TriangleDescription.Vertex0.UV значение A
52 Записывает в TriangleDescription.Vertex1.UV значение B
53 Записывает в TriangleDescription.Vertex2.UV значение C
54 Записывает в bIsDirty значение true
```

<a id="sym-744522"></a>

## UScriptableToolTriangle::SetTriangleNormals

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 57 · function

```
void UScriptableToolTriangle::SetTriangleNormals(FVector A,FVector B,FVector C)
```

AST · строки 57–63

```
59 Записывает в TriangleDescription.Vertex0.Normal значение A
60 Записывает в TriangleDescription.Vertex1.Normal значение B
61 Записывает в TriangleDescription.Vertex2.Normal значение C
62 Записывает в bIsDirty значение true
```

<a id="sym-744523"></a>

## UScriptableToolTriangle::SetTriangleColors

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 65 · function

```
void UScriptableToolTriangle::SetTriangleColors(FColor A,FColor B,FColor C)
```

AST · строки 65–71

```
67 Записывает в TriangleDescription.Vertex0.Color значение A
68 Записывает в TriangleDescription.Vertex1.Color значение B
69 Записывает в TriangleDescription.Vertex2.Color значение C
70 Записывает в bIsDirty значение true
```

<a id="sym-744524"></a>

## UScriptableToolQuad::UScriptableToolQuad

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 76 · function

```
UScriptableToolQuad::UScriptableToolQuad()
```

AST · строки 76–80

```
78 Записывает в TriangleADescription.Material значение UMaterial::GetDefaultMaterial(EMaterialDomain::MD_Surface)
79 Записывает в TriangleBDescription.Material значение UMaterial::GetDefaultMaterial(EMaterialDomain::MD_Surface)
```

<a id="sym-744525"></a>

## UScriptableToolQuad::SetTriangleAID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 83 · function

```
void UScriptableToolQuad::SetTriangleAID(int32 TriangleIDIn)
```

Выполняет присваивание TriangleAID из TriangleIDIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в TriangleAID значение TriangleIDIn
```

<a id="sym-744526"></a>

## UScriptableToolQuad::GetTriangleAID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 88 · function

```
int32 UScriptableToolQuad::GetTriangleAID() const
```

AST · строки 88–91

```
90 Возвращает TriangleAID
```

<a id="sym-744527"></a>

## UScriptableToolQuad::SetTriangleBID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 93 · function

```
void UScriptableToolQuad::SetTriangleBID(int32 TriangleIDIn)
```

Выполняет присваивание TriangleBID из TriangleIDIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в TriangleBID значение TriangleIDIn
```

<a id="sym-744528"></a>

## UScriptableToolQuad::GetTriangleBID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 98 · function

```
int32 UScriptableToolQuad::GetTriangleBID() const
```

AST · строки 98–101

```
100 Возвращает TriangleBID
```

<a id="sym-744529"></a>

## UScriptableToolQuad::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 103 · function

```
bool UScriptableToolQuad::IsDirty() const
```

AST · строки 103–106

```
105 Возвращает bIsDirty
```

<a id="sym-744530"></a>

## UScriptableToolQuad::GenerateQuadDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 108 · function

```
TPair<FRenderableTriangle,FRenderableTriangle> UScriptableToolQuad::GenerateQuadDescription()
```

AST · строки 108–112

```
110 Записывает в bIsDirty значение false
111 Возвращает TPair<FRenderableTriangle, FRenderableTriangle>(TriangleADescription, TriangleBDescription)
```

<a id="sym-744531"></a>

## UScriptableToolQuad::SetQuadMaterial

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 114 · function

```
void UScriptableToolQuad::SetQuadMaterial(UMaterialInterface * Material)
```

AST · строки 114–119

```
116 Записывает в TriangleADescription.Material значение Material
117 Записывает в TriangleBDescription.Material значение Material
118 Записывает в bIsDirty значение true
```

<a id="sym-744532"></a>

## UScriptableToolQuad::SetQuadPoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 121 · function

```
void UScriptableToolQuad::SetQuadPoints(FVector A,FVector B,FVector C,FVector D)
```

AST · строки 121–128

```
123 Записывает в TriangleADescription.Vertex0.Position значение TriangleBDescription.Vertex0.Position = A
124 Записывает в TriangleADescription.Vertex1.Position значение B
125 Записывает в TriangleADescription.Vertex2.Position значение TriangleBDescription.Vertex1.Position = C
126 Записывает в TriangleBDescription.Vertex2.Position значение D
127 Записывает в bIsDirty значение true
```

<a id="sym-744533"></a>

## UScriptableToolQuad::SetQuadUVs

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 130 · function

```
void UScriptableToolQuad::SetQuadUVs(FVector2D A,FVector2D B,FVector2D C,FVector2D D)
```

AST · строки 130–137

```
132 Записывает в TriangleADescription.Vertex0.UV значение TriangleBDescription.Vertex0.UV = A
133 Записывает в TriangleADescription.Vertex1.UV значение B
134 Записывает в TriangleADescription.Vertex2.UV значение TriangleBDescription.Vertex1.UV = C
135 Записывает в TriangleBDescription.Vertex2.UV значение D
136 Записывает в bIsDirty значение true
```

<a id="sym-744534"></a>

## UScriptableToolQuad::SetQuadNormals

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 139 · function

```
void UScriptableToolQuad::SetQuadNormals(FVector A,FVector B,FVector C,FVector D)
```

AST · строки 139–146

```
141 Записывает в TriangleADescription.Vertex0.Normal значение TriangleBDescription.Vertex0.Normal = A
142 Записывает в TriangleADescription.Vertex1.Normal значение B
143 Записывает в TriangleADescription.Vertex2.Normal значение TriangleBDescription.Vertex1.Normal = C
144 Записывает в TriangleBDescription.Vertex2.Normal значение D
145 Записывает в bIsDirty значение true
```

<a id="sym-744535"></a>

## UScriptableToolQuad::SetQuadColors

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangle.cpp, строка 148 · function

```
void UScriptableToolQuad::SetQuadColors(FColor A,FColor B,FColor C,FColor D)
```

AST · строки 148–155

```
150 Записывает в TriangleADescription.Vertex0.Color значение TriangleBDescription.Vertex0.Color = A
151 Записывает в TriangleADescription.Vertex1.Color значение B
152 Записывает в TriangleADescription.Vertex2.Color значение TriangleBDescription.Vertex1.Color = C
153 Записывает в TriangleBDescription.Vertex2.Color значение D
154 Записывает в bIsDirty значение true
```

<a id="sym-744536"></a>

## UScriptableToolTriangleSet::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 11 · function

```
void UScriptableToolTriangleSet::Initialize(TObjectPtr<UPreviewGeometry> PreviewGeometry)
```

AST · строки 11–15

```
13 Объявляет — FString TriangleSetID = FGuid::NewGuid().ToString();
14 Записывает в WeakTriangleSet значение PreviewGeometry->AddTriangleSet(TriangleSetID)
```

<a id="sym-744537"></a>

## UScriptableToolTriangleSet::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 17 · function

```
void UScriptableToolTriangleSet::OnTick()
```

AST · строки 17–50

```
19 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
21   Перебор — for (TObjectPtr<UScriptableToolTriangle> TriangleComponent : TriangleComponents)
23     Если (TriangleComponent->IsDirty())
25       Объявляет — int32 TriangleID = TriangleComponent->GetTriangleID();
26       Объявляет — FRenderableTriangle TriangleDescription = TriangleComponent->GenerateTriangleDescription();
28       Вызывает ResolvedTriangleSet->RemoveTriangle(TriangleID)
29       Вызывает ResolvedTriangleSet->InsertTriangle(TriangleID, TriangleDescription)
33   Перебор — for (TObjectPtr<UScriptableToolQuad> QuadComponent : QuadComponents)
35     Если (QuadComponent->IsDirty())
37       Объявляет — int32 TriangleAID = QuadComponent->GetTriangleAID();
38       Объявляет — int32 TriangleBID = QuadComponent->GetTriangleBID();
40       Объявляет — TPair<FRenderableTriangle, FRenderableTriangle> TriangleDescriptions = QuadComponent->GenerateQuadDescription();
42       Вызывает ResolvedTriangleSet->RemoveTriangle(TriangleAID)
43       Вызывает ResolvedTriangleSet->InsertTriangle(TriangleAID, TriangleDescriptions.Key)
44       Вызывает ResolvedTriangleSet->RemoveTriangle(TriangleBID)
45       Вызывает ResolvedTriangleSet->InsertTriangle(TriangleBID, TriangleDescriptions.Value)
```

<a id="sym-744538"></a>

## UScriptableToolTriangleSet::AddTriangle

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 52 · function

```
UScriptableToolTriangle * UScriptableToolTriangleSet::AddTriangle()
```

AST · строки 52–62

```
54 Объявляет — UScriptableToolTriangle* NewTriangle = nullptr;
55 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
57   Вызывает TriangleComponents.Add(NewObject<UScriptableToolTriangle>(this))
58   Записывает в NewTriangle значение TriangleComponents.Last()
59   Вызывает NewTriangle->SetTriangleID(ResolvedTriangleSet->AddTriangle(NewTriangle->GenerateTriangleDescription()))
61 Возвращает NewTriangle
```

<a id="sym-744539"></a>

## UScriptableToolTriangleSet::AddQuad

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 64 · function

```
UScriptableToolQuad * UScriptableToolTriangleSet::AddQuad()
```

AST · строки 64–81

```
66 Объявляет — UScriptableToolQuad* NewQuad = nullptr;
67 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
69   Вызывает QuadComponents.Add(NewObject<UScriptableToolQuad>(this))
70   Записывает в NewQuad значение QuadComponents.Last()
72   Объявляет — TPair<FRenderableTriangle, FRenderableTriangle> TriDescriptions = NewQuad->GenerateQuadDescription();
74   Объявляет — int32 TriAID = ResolvedTriangleSet->AddTriangle(TriDescriptions.Key);
75   Объявляет — int32 TriBID = ResolvedTriangleSet->AddTriangle(TriDescriptions.Value);
77   Вызывает NewQuad->SetTriangleAID(TriAID)
78   Вызывает NewQuad->SetTriangleBID(TriBID)
80 Возвращает NewQuad
```

<a id="sym-744540"></a>

## UScriptableToolTriangleSet::RemoveTriangle

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 83 · function

```
void UScriptableToolTriangleSet::RemoveTriangle(UScriptableToolTriangle * Triangle)
```

AST · строки 83–93

```
85 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
87   Если (ensure(Triangle))
89     Вызывает ResolvedTriangleSet->RemoveTriangle(Triangle->GetTriangleID())
90     Вызывает TriangleComponents.Remove(Triangle)
```

<a id="sym-744541"></a>

## UScriptableToolTriangleSet::RemoveQuad

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 95 · function

```
void UScriptableToolTriangleSet::RemoveQuad(UScriptableToolQuad * Quad)
```

AST · строки 95–106

```
97 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
99   Если (ensure(Quad))
101     Вызывает ResolvedTriangleSet->RemoveTriangle(Quad->GetTriangleAID())
102     Вызывает ResolvedTriangleSet->RemoveTriangle(Quad->GetTriangleBID())
103     Вызывает QuadComponents.Remove(Quad)
```

<a id="sym-744542"></a>

## UScriptableToolTriangleSet::RemoveAllFaces

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 109 · function

```
void UScriptableToolTriangleSet::RemoveAllFaces()
```

AST · строки 109–116

```
111 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
113   Вызывает ResolvedTriangleSet->Clear()
115 Вызывает TriangleComponents.Empty()
```

<a id="sym-744543"></a>

## UScriptableToolTriangleSet::SetAllTrianglesColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 118 · function

```
void UScriptableToolTriangleSet::SetAllTrianglesColor(FColor Color)
```

AST · строки 118–124

```
120 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
122   Вызывает ResolvedTriangleSet->SetAllTrianglesColor(Color)
```

<a id="sym-744544"></a>

## UScriptableToolTriangleSet::SetAllTrianglesMaterial

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Drawing/ScriptableToolTriangleSet.cpp, строка 126 · function

```
void UScriptableToolTriangleSet::SetAllTrianglesMaterial(UMaterialInterface * Material)
```

AST · строки 126–132

```
128 Если (UTriangleSetComponent* ResolvedTriangleSet = WeakTriangleSet.Get())
130   Вызывает ResolvedTriangleSet->SetAllTrianglesMaterial(Material)
```

<a id="sym-744545"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 37 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogScriptableInteractiveTool,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-744546"></a>

## UELocal::FindValidPropertyByTypeAndName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 48 · function

```
PropertyType * UELocal::FindValidPropertyByTypeAndName(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,FString CallerString)
```

AST · строки 48–79

```
53 Если (PropertySet == nullptr)
55   Вызывает UE_LOGF(LogTemp, Warning, "%ls: Property Set is null", *CallerString)
56   Возвращает nullptr
59 Цикл — for (TFieldIterator<FProperty> PropIt(PropertySet->GetClass(), EFieldIterationFlags::None); PropIt; ++PropIt)
61   Объявляет — FProperty* Property = *PropIt;
62   Если (Property->GetName() == PropertyName)
64     Если (PropertyType* TypedProp = CastField<PropertyType>(*PropIt))
66       Возвращает TypedProp
68     Иначе
70       Вызывает UE_LOGF(LogTemp, Warning, "%ls: Property %ls does not have a compatible Type", *CallerString, *PropertyName)
71       Возвращает nullptr
76 Вызывает UE_LOGF(LogTemp, Warning, "%ls: Could not find a Property named %ls in the Property Set %ls", *CallerString, *PropertyName, *PropertySet->GetName())
78 Возвращает nullptr
```

<a id="sym-744547"></a>

## UScriptableInteractiveToolPropertySet::SetPropertyAsReadOnly

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 84 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveToolPropertySet::SetPropertyAsReadOnly(FString PropertyName,bool bReadOnly)
```

AST · строки 84–107

```
86 Объявляет — FProperty* Property = UELocal::FindValidPropertyByTypeAndName<FProperty>( this, PropertyName, TEXT("SetReadOnly"));
88 Если (Property == nullptr)
90   Возвращает this
92 Если (!bReadOnly)
94   Вызывает Property->ClearPropertyFlags(EPropertyFlags::CPF_EditConst)
96 Иначе
98   Вызывает Property->SetPropertyFlags(EPropertyFlags::CPF_EditConst)
101 Если (UScriptableInteractiveTool* OwningTool = ParentTool.Get())
103   Вызывает OwningTool->OnPropertyModifiedDirectlyByTool.Broadcast(this)
106 Возвращает this
```

<a id="sym-744548"></a>

## UScriptableInteractiveToolPropertySet::SetPropertyAsHidden

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 109 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveToolPropertySet::SetPropertyAsHidden(FString PropertyName,bool bHidden)
```

AST · строки 109–132

```
111 Объявляет — FProperty* Property = UELocal::FindValidPropertyByTypeAndName<FProperty>( this, PropertyName, TEXT("SetHidden"));
113 Если (Property == nullptr)
115   Возвращает this
117 Если (bHidden)
119   Вызывает Property->ClearPropertyFlags(EPropertyFlags::CPF_Edit)
121 Иначе
123   Вызывает Property->SetPropertyFlags(EPropertyFlags::CPF_Edit)
126 Если (UScriptableInteractiveTool* OwningTool = ParentTool.Get())
128   Вызывает OwningTool->OnPropertyModifiedDirectlyByTool.Broadcast(this)
131 Возвращает this
```

<a id="sym-744549"></a>

## UScriptableInteractiveToolPropertySet::MakeTransactional

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 134 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveToolPropertySet::MakeTransactional()
```

AST · строки 134–138

```
136 Вызывает SetFlags(RF_Transactional)
137 Возвращает this
```

<a id="sym-744550"></a>

## UScriptableInteractiveToolPropertySet::GetOwningTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 140 · function

```
UScriptableInteractiveTool * UScriptableInteractiveToolPropertySet::GetOwningTool(EToolsFrameworkOutcomePins & Outcome)
```

AST · строки 140–149

```
142 Если (UScriptableInteractiveTool* OwningTool = ParentTool.Get())
144   Записывает в Outcome значение EToolsFrameworkOutcomePins::Success
145   Возвращает OwningTool
147 Записывает в Outcome значение EToolsFrameworkOutcomePins::Failure
148 Возвращает nullptr
```

<a id="sym-744551"></a>

## UScriptableInteractiveToolPropertySet::GetWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 151 · function

```
UWorld * UScriptableInteractiveToolPropertySet::GetWorld() const
```

AST · строки 151–159

```
153 Объявляет — UWorld* Result = nullptr;
154 Если (UScriptableInteractiveTool* OwningTool = ParentTool.Get())
156   Записывает в Result значение OwningTool->GetWorld()
158 Возвращает Result
```

<a id="sym-744552"></a>

## UScriptableTool_RenderAPI::DrawLine

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 161 · function

```
UScriptableTool_RenderAPI * UScriptableTool_RenderAPI::DrawLine(FVector Start,FVector End,FLinearColor Color,float Thickness,float DepthBias,bool bDepthTested)
```

AST · строки 161–172

```
163 Если (ActiveVisualizer == nullptr)
165   Вызывает UE_LOGF(LogTemp, Warning, "[ScriptableInteractiveTool::DrawLine] DrawLine can only be called during OnScriptRender event callback")
166   Возвращает this
169 Записывает в ActiveVisualizer->DepthBias значение DepthBias
170 Вызывает ActiveVisualizer->DrawLine(Start, End, Color, Thickness, bDepthTested)
171 Возвращает this
```

<a id="sym-744553"></a>

## UScriptableTool_RenderAPI::DrawRectWidthHeightXY

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 175 · function

```
UScriptableTool_RenderAPI * UScriptableTool_RenderAPI::DrawRectWidthHeightXY(FTransform Transform,double Width,double Height,FLinearColor Color,float LineThickness,float DepthBias,bool bDepthTested,bool bOriginIsCenter)
```

AST · строки 175–209

```
177 Если (ActiveVisualizer == nullptr)
179   Вызывает UE_LOGF(LogTemp, Warning, "[ScriptableInteractiveTool::DrawRectWidthHeight] DrawRectWidthHeight can only be called during OnScriptRender event callback")
180   Возвращает this
183 Записывает в ActiveVisualizer->DepthBias значение DepthBias
185 Вызывает ActiveVisualizer->PushTransform(Transform)
187 Если (bOriginIsCenter)
189   Объявляет — FVector DeltaX(Width*0.5, 0, 0), DeltaY(0,Height*0.5,0);
190   Объявляет — FVector A(-DeltaX-DeltaY), B(DeltaX-DeltaY), C(DeltaX+DeltaY), D(-DeltaX+DeltaY);
191   Вызывает ActiveVisualizer->DrawLine(A, B, Color, LineThickness, bDepthTested)
192   Вызывает ActiveVisualizer->DrawLine(B, C, Color, LineThickness, bDepthTested)
193   Вызывает ActiveVisualizer->DrawLine(C, D, Color, LineThickness, bDepthTested)
194   Вызывает ActiveVisualizer->DrawLine(D, A, Color, LineThickness, bDepthTested)
196 Иначе
198   Объявляет — FVector DeltaX(Width, 0, 0), DeltaY(0,Height,0);
199   Объявляет — FVector A(0,0,0), B(DeltaX), C(DeltaX+DeltaY), D(DeltaY);
200   Вызывает ActiveVisualizer->DrawLine(A, B, Color, LineThickness, bDepthTested)
201   Вызывает ActiveVisualizer->DrawLine(B, C, Color, LineThickness, bDepthTested)
202   Вызывает ActiveVisualizer->DrawLine(C, D, Color, LineThickness, bDepthTested)
203   Вызывает ActiveVisualizer->DrawLine(D, A, Color, LineThickness, bDepthTested)
206 Вызывает ActiveVisualizer->PopTransform()
208 Возвращает this
```

<a id="sym-744554"></a>

## UScriptableTool_HUDAPI::DrawTextAtLocation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 213 · function

```
UScriptableTool_HUDAPI * UScriptableTool_HUDAPI::DrawTextAtLocation(FVector Location,FString String,FLinearColor Color,bool bCentered,float ShiftRowsY)
```

AST · строки 213–240

```
215 Если (ActiveCanvas == nullptr || ActiveSceneView == nullptr)
217   Вызывает UE_LOGF(LogTemp, Warning, "[ScriptableInteractiveTool::DrawTextAtLocation] DrawTextAtLocation can only be called during OnScriptDrawHUD event callback")
218   Возвращает this
221 Объявляет — float DPIScale = ActiveCanvas->GetDPIScale();
222 Объявляет — UFont* UseFont = GEngine->GetSmallFont();
224 Объявляет — FVector2D PixelPos;
225 Вызывает ActiveSceneView->WorldToPixel(Location, PixelPos)
227 Объявляет — double Height = (double)UseFont->GetStringHeightSize(TEXT("yjMT"));
228 Обновляет PixelPos.Y операцией -= с Height
229 Обновляет PixelPos.Y операцией -= с ShiftRowsY * Height
231 Если ( bCentered )
233   Объявляет — float StringWidth = UseFont->GetStringSize(*String);
234   Обновляет PixelPos.X операцией -= с 0.5*StringWidth
237 Вызывает ActiveCanvas->DrawShadowedString(PixelPos.X / (double)DPIScale, PixelPos.Y / (double)DPIScale, *String, UseFont, Color)
239 Возвращает this
```

<a id="sym-744555"></a>

## UScriptableTool_HUDAPI::DrawTextArrayAtLocation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 243 · function

```
UScriptableTool_HUDAPI * UScriptableTool_HUDAPI::DrawTextArrayAtLocation(FVector Location,TArray<FString> Strings,FLinearColor Color,bool bCentered,float ShiftRowsY)
```

AST · строки 243–283

```
245 Если (ActiveCanvas == nullptr || ActiveSceneView == nullptr)
247   Вызывает UE_LOGF(LogTemp, Warning, "[ScriptableInteractiveTool::DrawTextAtLocation] DrawTextAtLocation can only be called during OnScriptDrawHUD event callback")
248   Возвращает this
251 Объявляет — float DPIScale = ActiveCanvas->GetDPIScale();
252 Объявляет — UFont* UseFont = GEngine->GetSmallFont();
254 Объявляет — FVector2D PixelPos;
255 Вызывает ActiveSceneView->WorldToPixel(Location, PixelPos)
257 Объявляет — double Height = (double)UseFont->GetStringHeightSize(TEXT("yjMT"));
258 Объявляет — double CurY = PixelPos.Y;
259 Обновляет CurY операцией -= с Height
260 Обновляет CurY операцией -= с ShiftRowsY * Height
262 Объявляет — int32 NumStrings = Strings.Num();
263 Если (NumStrings > 1)
265   Обновляет Height операцией *= с 1.5
268 Цикл — for (int32 k = 0; k < NumStrings; ++k)
270   Объявляет — const FString& CurString = Strings[NumStrings-k-1];
272   Объявляет — double ShiftX = 0;
273   Если (bCentered)
275     Записывает в ShiftX значение -0.5 * UseFont->GetStringSize(*CurString)
278   Вызывает ActiveCanvas->DrawShadowedString((PixelPos.X + ShiftX) / (double)DPIScale, CurY / (double)DPIScale, *CurString, UseFont, Color)
279   Обновляет CurY операцией -= с Height
282 Возвращает this
```

<a id="sym-744556"></a>

## UScriptableTool_HUDAPI::GetCanvasLocation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 286 · function

```
UScriptableTool_HUDAPI * UScriptableTool_HUDAPI::GetCanvasLocation(FVector Location,FVector2D & CanvasLocation)
```

AST · строки 286–301

```
288 Если (ActiveCanvas == nullptr || ActiveSceneView == nullptr)
290   Вызывает UE_LOGF(LogTemp, Warning, "[ScriptableInteractiveTool::GetCanvasLocation] DrawTextAtLocation can only be called during OnScriptDrawHUD event callback")
291   Записывает в CanvasLocation значение FVector2D::Zero()
293 Иначе
295   Объявляет — float DPIScale = ActiveCanvas->GetDPIScale();
296   Объявляет — FVector2D PixelPos;
297   Вызывает ActiveSceneView->WorldToPixel(Location, PixelPos)
298   Записывает в CanvasLocation значение PixelPos / (double)DPIScale
300 Возвращает this
```

<a id="sym-744557"></a>

## UScriptableInteractiveTool::Setup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 305 · function

```
void UScriptableInteractiveTool::Setup()
```

AST · строки 305–325

```
307 Вызывает UInteractiveTool::Setup()
309 Записывает в RenderHelper значение NewObject<UScriptableTool_RenderAPI>()
310 Записывает в DrawHUDHelper значение NewObject<UScriptableTool_HUDAPI>()
312 Записывает в ToolDrawableGeometry значение NewObject<UPreviewGeometry>()
313 Вызывает ToolDrawableGeometry->CreateInWorld(GetWorld(), FTransform::Identity)
315 Записывает в DefaultLineSet значение NewObject<UScriptableToolLineSet>()
316 Вызывает DefaultLineSet->Initialize(ToolDrawableGeometry)
318 Записывает в DefaultPointSet значение NewObject<UScriptableToolPointSet>()
319 Вызывает DefaultPointSet->Initialize(ToolDrawableGeometry)
321 Записывает в DefaultTriangleSet значение NewObject<UScriptableToolTriangleSet>()
322 Вызывает DefaultTriangleSet->Initialize(ToolDrawableGeometry)
324 Вызывает OnScriptSetup()
```

<a id="sym-744558"></a>

## UScriptableInteractiveTool::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 327 · function

```
void UScriptableInteractiveTool::OnTick(float DeltaTime)
```

AST · строки 327–349

```
329 Вызывает UInteractiveTool::OnTick(DeltaTime)
330 Вызывает OnScriptTick(DeltaTime)
332 Вызывает DefaultLineSet->OnTick()
333 Перебор — for (UScriptableToolLineSet* LineSet : LineSets)
335   Вызывает LineSet->OnTick()
338 Вызывает DefaultPointSet->OnTick()
339 Перебор — for (UScriptableToolPointSet* PointSet : PointSets)
341   Вызывает PointSet->OnTick()
344 Вызывает DefaultTriangleSet->OnTick()
345 Перебор — for (UScriptableToolTriangleSet* TriangleSet : TriangleSets)
347   Вызывает TriangleSet->OnTick()
```

<a id="sym-744559"></a>

## UScriptableInteractiveTool::HasAccept

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 351 · function

```
bool UScriptableInteractiveTool::HasAccept() const
```

AST · строки 351–354

```
353 Возвращает (ToolShutdownType == EScriptableToolShutdownType::AcceptCancel)
```

<a id="sym-744560"></a>

## UScriptableInteractiveTool::HasCancel

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 355 · function

```
bool UScriptableInteractiveTool::HasCancel() const
```

AST · строки 355–358

```
357 Возвращает (ToolShutdownType == EScriptableToolShutdownType::AcceptCancel)
```

<a id="sym-744561"></a>

## UScriptableInteractiveTool::CanAccept

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 360 · function

```
bool UScriptableInteractiveTool::CanAccept() const
```

AST · строки 360–367

```
362 Если (ToolShutdownType != EScriptableToolShutdownType::AcceptCancel)
364   Возвращает false
366 Возвращает OnScriptCanAccept()
```

<a id="sym-744562"></a>

## UScriptableInteractiveTool::OnScriptCanAccept_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 369 · function

```
bool UScriptableInteractiveTool::OnScriptCanAccept_Implementation() const
```

Возвращает результат HasAccept без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает HasAccept()
```

<a id="sym-744563"></a>

## UScriptableInteractiveTool::Shutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 375 · function

```
void UScriptableInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 375–393

```
377 Вызывает OnScriptShutdown(ShutdownType)
380 Перебор — for (TPair<FString, TObjectPtr<UInteractiveGizmo>> Gizmo : Gizmos)
382   Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(Gizmo.Value)
384 Вызывает Gizmos.Reset()
386 Записывает в RenderHelper значение nullptr
387 Записывает в DrawHUDHelper значение nullptr
389 Вызывает ToolDrawableGeometry->Disconnect()
390 Записывает в ToolDrawableGeometry значение nullptr
392 Вызывает UInteractiveTool::Shutdown(ShutdownType)
```

<a id="sym-744564"></a>

## UScriptableInteractiveTool::RequestToolShutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 395 · function

```
void UScriptableInteractiveTool::RequestToolShutdown(bool bAccept,bool bShowUserPopupMessage,FText UserMessage)
```

AST · строки 395–409

```
400 Если (UInteractiveToolManager* ToolManager = GetToolManager())
402   Объявляет — EToolShutdownType UseShutdownType = EToolShutdownType::Completed;
403   Если (ToolShutdownType == EScriptableToolShutdownType::AcceptCancel)
405     Записывает в UseShutdownType значение (bAccept) ? EToolShutdownType::Accept : EToolShutdownType::Cancel
407   Вызывает ToolManager->PostActiveToolShutdownRequest(this, UseShutdownType, bShowUserPopupMessage, UserMessage)
```

<a id="sym-744565"></a>

## UScriptableInteractiveTool::PostInitProperties

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 413 · function

```
void UScriptableInteractiveTool::PostInitProperties()
```

AST · строки 413–423

```
415 Вызывает Super::PostInitProperties()
419 Если (InputBehaviors == nullptr)
421   Записывает в InputBehaviors значение NewObject<UInputBehaviorSet>(this, TEXT("InputBehaviors"))
```

<a id="sym-744566"></a>

## UScriptableInteractiveTool::GetNewCustomToolBuilderInstance

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 426 · function

```
UBaseScriptableToolBuilder * UScriptableInteractiveTool::GetNewCustomToolBuilderInstance(UObject * Outer)
```

AST · строки 426–463

```
428 Выбор ветви — switch (ToolStartupRequirements)
430   Ветка EScriptableToolStartupRequirements::None
431     Возвращает NewObject<UBaseScriptableToolBuilder>(Outer)
432   Ветка EScriptableToolStartupRequirements::ToolTarget
434     Если (!ToolTargetToolBuilderClass->IsValidLowLevelFast())
436       Возвращает NewObject<UBaseScriptableToolBuilder>(Outer)
439     Объявляет — TObjectPtr<UCustomScriptableToolBuilderContainer> BuilderWrapper = NewObject<UCustomScriptableToolBuilderContainer>(Outer);
440     Объявляет — TObjectPtr<UCustomScriptableToolBuilderComponentBase> InterfacePointer = NewObject<UCustomScriptableToolBuilderComponentBase>(Outer, ToolTargetToolBuilderClass.Get());
441     Вызывает Cast<UToolTargetScriptableToolBuilder>(InterfacePointer)->Initialize()
442     Вызывает BuilderWrapper->Initialize(InterfacePointer)
444     Возвращает BuilderWrapper
446   Ветка EScriptableToolStartupRequirements::Custom
448     Если (!CustomToolBuilderClass->IsValidLowLevelFast())
450       Возвращает NewObject<UBaseScriptableToolBuilder>(Outer)
453     Объявляет — TObjectPtr<UCustomScriptableToolBuilderContainer> BuilderWrapper = NewObject<UCustomScriptableToolBuilderContainer>(Outer);
454     Объявляет — TObjectPtr<UCustomScriptableToolBuilderComponentBase> InterfacePointer = NewObject<UCustomScriptableToolBuilderComponentBase>(Outer, CustomToolBuilderClass.Get());
455     Вызывает BuilderWrapper->Initialize(InterfacePointer)
457     Возвращает BuilderWrapper
459   Ветка default
460     Вызывает ensure(false)
461     Возвращает NewObject<UBaseScriptableToolBuilder>(Outer)
```

<a id="sym-744567"></a>

## UScriptableInteractiveTool::SetTargetWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 466 · function

```
void UScriptableInteractiveTool::SetTargetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–469

```
468 Записывает в TargetWorld значение World
```

<a id="sym-744568"></a>

## UScriptableInteractiveTool::GetWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 471 · function

```
UWorld * UScriptableInteractiveTool::GetWorld() const
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает TargetWorld.Get()
```

<a id="sym-744569"></a>

## UScriptableInteractiveTool::GetToolWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 477 · function

```
UWorld * UScriptableInteractiveTool::GetToolWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает TargetWorld.Get()
```

<a id="sym-744570"></a>

## UScriptableInteractiveTool::Render

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 485 · function

```
void UScriptableInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 485–497

```
487 Объявляет — FToolDataVisualizer Renderer;
488 Вызывает Renderer.BeginFrame(RenderAPI)
490 Записывает в RenderHelper->ActiveVisualizer значение &Renderer
492 Вызывает OnScriptRender(RenderHelper)
494 Записывает в RenderHelper->ActiveVisualizer значение nullptr
496 Вызывает Renderer.EndFrame()
```

<a id="sym-744571"></a>

## UScriptableInteractiveTool::DrawHUD

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 498 · function

```
void UScriptableInteractiveTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 498–508

```
500 Записывает в DrawHUDHelper->ActiveCanvas значение Canvas
501 Записывает в DrawHUDHelper->ActiveSceneView значение RenderAPI->GetSceneView()
503 Вызывает OnScriptDrawHUD(DrawHUDHelper)
505 Записывает в DrawHUDHelper->ActiveCanvas значение nullptr
506 Записывает в DrawHUDHelper->ActiveSceneView значение nullptr
```

<a id="sym-744572"></a>

## UScriptableInteractiveTool::AddPropertySetOfType

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 511 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::AddPropertySetOfType(TSubclassOf<UScriptableInteractiveToolPropertySet> PropertySetType,FString Identifier,EToolsFrameworkOutcomePins & Outcome)
```

AST · строки 511–550

```
516 Записывает в Outcome значение EToolsFrameworkOutcomePins::Failure
518 Если (NamedPropertySets.Contains(Identifier) || Identifier.Len() == 0 )
520   Вызывает UE_LOGF(LogTemp, Warning, "[AddPropertySetOfType] PropertySet Identifier %ls is invalid or already in use!", *Identifier)
521   Возвращает nullptr
524 Объявляет — UClass* Class = PropertySetType.Get();
525 Объявляет — UClass* BasePropertySetClass = UScriptableInteractiveToolPropertySet::StaticClass();
526 Если (Class->IsChildOf(BasePropertySetClass) == false)
528   Вызывает UE_LOGF(LogTemp, Warning, "[AddPropertySetOfType] Class Type %ls is not a UScriptableInteractiveToolPropertySet Subclass!", *Class->GetAuthoredName())
529   Возвращает nullptr
532 Объявляет — UObject* NewPropertySetObj = NewObject<UScriptableInteractiveToolPropertySet>(this, Class);
533 Если (NewPropertySetObj == nullptr)
535   Вызывает UE_LOGF(LogTemp, Warning, "[AddPropertySetOfType] failed to create instance of Class Type %ls", *Class->GetAuthoredName())
536   Возвращает nullptr
538 Объявляет — UScriptableInteractiveToolPropertySet* NewPropertySet = Cast<UScriptableInteractiveToolPropertySet>(NewPropertySetObj);
541 Вызывает NewPropertySet->SetFlags(RF_Transient)
543 Записывает в NewPropertySet->ParentTool значение this
545 Вызывает AddToolPropertySource(NewPropertySet)
546 Вызывает NamedPropertySets.Add(Identifier, NewPropertySet)
548 Записывает в Outcome значение EToolsFrameworkOutcomePins::Success
549 Возвращает NewPropertySet
```

<a id="sym-744573"></a>

## UScriptableInteractiveTool::RemovePropertySetByName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 553 · function

```
void UScriptableInteractiveTool::RemovePropertySetByName(FString Identifier,EToolsFrameworkOutcomePins & Outcome)
```

AST · строки 553–570

```
557 Записывает в Outcome значение EToolsFrameworkOutcomePins::Failure
559 Объявляет — TWeakObjectPtr<UScriptableInteractiveToolPropertySet>* Found = NamedPropertySets.Find(Identifier);
560 Если (Found != nullptr)
562   Вызывает NamedPropertySets.Remove(Identifier)
563   Если ((*Found).IsValid())
565     Объявляет — bool bRemoved = RemoveToolPropertySource( (*Found).Get() );
566     Вызывает ensure(bRemoved == true)
568   Записывает в Outcome значение EToolsFrameworkOutcomePins::Success
```

<a id="sym-744574"></a>

## UScriptableInteractiveTool::SetPropertySetVisibleByName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 572 · function

```
void UScriptableInteractiveTool::SetPropertySetVisibleByName(FString Identifier,bool bVisible)
```

AST · строки 572–581

```
576 Объявляет — TWeakObjectPtr<UScriptableInteractiveToolPropertySet>* Found = NamedPropertySets.Find(Identifier);
577 Если (Found != nullptr && (*Found).IsValid() )
579   Вызывает SetToolPropertySourceEnabled( (*Found).Get(), bVisible )
```

<a id="sym-744575"></a>

## UScriptableInteractiveTool::ForcePropertySetUpdateByName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 583 · function

```
void UScriptableInteractiveTool::ForcePropertySetUpdateByName(FString Identifier)
```

AST · строки 583–591

```
586 Объявляет — TWeakObjectPtr<UScriptableInteractiveToolPropertySet>* Found = NamedPropertySets.Find(Identifier);
587 Если (Found != nullptr && (*Found).IsValid())
589   Вызывает NotifyOfPropertyChangeByTool((*Found).Get())
```

<a id="sym-744576"></a>

## UScriptableInteractiveTool::RestorePropertySetSettings

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 594 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::RestorePropertySetSettings(UScriptableInteractiveToolPropertySet * PropertySet,FString SaveKey)
```

AST · строки 594–603

```
598 Если (PropertySet)
600   Вызывает PropertySet->RestoreProperties(this, SaveKey)
602 Возвращает PropertySet
```

<a id="sym-744577"></a>

## UScriptableInteractiveTool::SavePropertySetSettings

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 606 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::SavePropertySetSettings(UScriptableInteractiveToolPropertySet * PropertySet,FString SaveKey)
```

AST · строки 606–615

```
610 Если (PropertySet)
612   Вызывает PropertySet->SaveProperties(this, SaveKey)
614 Возвращает PropertySet
```

<a id="sym-744578"></a>

## UScriptableInteractiveTool::WatchFloatProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 623 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchFloatProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolFloatPropertyModifiedDelegate & OnModified)
```

AST · строки 623–651

```
628 Если (FNumericProperty* NumericProp = UELocal::FindValidPropertyByTypeAndName<FNumericProperty>( PropertySet, PropertyName, TEXT("WatchFloatProperty")))
631   Если (NumericProp->IsFloatingPoint() == false)
633     Вызывает UE_LOGF(LogTemp, Warning, "WatchFloatProperty: Property %ls is not Float type", *PropertyName)
634     Возвращает PropertySet
637   Объявляет — int32 ArrayIndex = WatchFloatPropertyDelegates.Num();
638   Вызывает WatchFloatPropertyDelegates.Add(OnModified)
640   Вызывает PropertySet->WatchProperty<float>( [NumericProp, PropertySet]()->float { // is this value stable? could it be captured instead? const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet); return (double)NumericProp->GetFloatingPointPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](double NewValue) { WatchFloatPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue); } )
650 Возвращает PropertySet
```

<a id="sym-744579"></a>

## UScriptableInteractiveTool::WatchFloatProperty::__anon9cbd2c970102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 641 · function

```
float UScriptableInteractiveTool::WatchFloatProperty::__anon9cbd2c970102()
```

Лямбда AST · строки 641–645

```
641 Захват лямбды — [NumericProp, PropertySet]
643 Объявляет — const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet);
644 Возвращает (double)NumericProp->GetFloatingPointPropertyValue(ValuePtr)
```

<a id="sym-744580"></a>

## UScriptableInteractiveTool::WatchFloatProperty::__anon9cbd2c970202

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 646 · function

```
UScriptableInteractiveTool::WatchFloatProperty::__anon9cbd2c970202(double NewValue)
```

Лямбда AST · строки 646–648

```
646 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
647 Вызывает WatchFloatPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue)
```

<a id="sym-744581"></a>

## UScriptableInteractiveTool::WatchIntProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 655 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchIntProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolIntPropertyModifiedDelegate & OnModified)
```

AST · строки 655–682

```
660 Если (FNumericProperty* NumericProp = UELocal::FindValidPropertyByTypeAndName<FNumericProperty>( PropertySet, PropertyName, TEXT("WatchIntProperty")))
663   Если (NumericProp->IsInteger() == false)
665     Вызывает UE_LOGF(LogTemp, Warning, "WatchIntProperty: Property %ls is not Integer type", *PropertyName)
666     Возвращает PropertySet
669   Объявляет — int32 ArrayIndex = WatchIntPropertyDelegates.Num();
670   Вызывает WatchIntPropertyDelegates.Add(OnModified)
672   Вызывает PropertySet->WatchProperty<int>( [NumericProp, PropertySet]()->int { const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet); return (int)NumericProp->GetSignedIntPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](int NewValue) { WatchIntPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue); } )
681 Возвращает PropertySet
```

<a id="sym-744582"></a>

## UScriptableInteractiveTool::WatchIntProperty::__anon9cbd2c970302

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 673 · function

```
int UScriptableInteractiveTool::WatchIntProperty::__anon9cbd2c970302()
```

Лямбда AST · строки 673–676

```
673 Захват лямбды — [NumericProp, PropertySet]
674 Объявляет — const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet);
675 Возвращает (int)NumericProp->GetSignedIntPropertyValue(ValuePtr)
```

<a id="sym-744583"></a>

## UScriptableInteractiveTool::WatchIntProperty::__anon9cbd2c970402

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 677 · function

```
UScriptableInteractiveTool::WatchIntProperty::__anon9cbd2c970402(int NewValue)
```

Лямбда AST · строки 677–679

```
677 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
678 Вызывает WatchIntPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue)
```

<a id="sym-744584"></a>

## UScriptableInteractiveTool::WatchBoolProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 686 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchBoolProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolBoolPropertyModifiedDelegate & OnModified)
```

AST · строки 686–708

```
691 Если (FBoolProperty* BoolProp = UELocal::FindValidPropertyByTypeAndName<FBoolProperty>( PropertySet, PropertyName, TEXT("WatchBoolProperty")))
694   Объявляет — int32 ArrayIndex = WatchBoolPropertyDelegates.Num();
695   Вызывает WatchBoolPropertyDelegates.Add(OnModified)
697   Вызывает PropertySet->WatchProperty<bool>( [BoolProp, PropertySet]()->bool { const void* ValuePtr = BoolProp->ContainerPtrToValuePtr<void>(PropertySet); bool bValue = BoolProp->GetPropertyValue(ValuePtr); return bValue; }, [this, PropertySet, PropertyName, ArrayIndex](bool bNewValue) { WatchBoolPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, bNewValue); } )
707 Возвращает PropertySet
```

<a id="sym-744585"></a>

## UScriptableInteractiveTool::WatchBoolProperty::__anon9cbd2c970502

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 698 · function

```
bool UScriptableInteractiveTool::WatchBoolProperty::__anon9cbd2c970502()
```

Лямбда AST · строки 698–702

```
698 Захват лямбды — [BoolProp, PropertySet]
699 Объявляет — const void* ValuePtr = BoolProp->ContainerPtrToValuePtr<void>(PropertySet);
700 Объявляет — bool bValue = BoolProp->GetPropertyValue(ValuePtr);
701 Возвращает bValue
```

<a id="sym-744586"></a>

## UScriptableInteractiveTool::WatchBoolProperty::__anon9cbd2c970602

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 703 · function

```
UScriptableInteractiveTool::WatchBoolProperty::__anon9cbd2c970602(bool bNewValue)
```

Лямбда AST · строки 703–705

```
703 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
704 Вызывает WatchBoolPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, bNewValue)
```

<a id="sym-744587"></a>

## UScriptableInteractiveTool::WatchEnumProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 711 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchEnumProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolEnumPropertyModifiedDelegate & OnModified)
```

AST · строки 711–750

```
716 Если (FEnumProperty* EnumProperty = UELocal::FindValidPropertyByTypeAndName<FEnumProperty>( PropertySet, PropertyName, TEXT("WatchEnumProperty")))
719   Объявляет — FNumericProperty* EnumIntProperty = EnumProperty->GetUnderlyingProperty();
720   Объявляет — int32 ArrayIndex = WatchEnumPropertyDelegates.Num();
721   Вызывает WatchEnumPropertyDelegates.Add(OnModified)
723   Вызывает PropertySet->WatchProperty<int>( [EnumIntProperty, EnumProperty, PropertySet]()->int64 { const void* ValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(PropertySet); int64 Value = EnumIntProperty->GetSignedIntPropertyValue(ValuePtr); return Value; }, [this, PropertySet, PropertyName, ArrayIndex](int64 NewValue) { WatchEnumPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, (uint8)NewValue); } )
732 Иначе
732   Если (FByteProperty* ByteProperty = UELocal::FindValidPropertyByTypeAndName<FByteProperty>( PropertySet, PropertyName, TEXT("WatchEnumProperty")))
735     Объявляет — int32 ArrayIndex = WatchEnumPropertyDelegates.Num();
736     Вызывает WatchEnumPropertyDelegates.Add(OnModified)
738     Вызывает PropertySet->WatchProperty<int>( [ByteProperty, PropertySet]()->int64 { const void* ValuePtr = ByteProperty->ContainerPtrToValuePtr<void>(PropertySet); int64 Value = ByteProperty->GetSignedIntPropertyValue(ValuePtr); return Value; }, [this, PropertySet, PropertyName, ArrayIndex](int64 NewValue) { WatchEnumPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, (uint8)NewValue); })
749 Возвращает PropertySet
```

<a id="sym-744588"></a>

## UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970702

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 724 · function

```
int64 UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970702()
```

Лямбда AST · строки 724–728

```
724 Захват лямбды — [EnumIntProperty, EnumProperty, PropertySet]
725 Объявляет — const void* ValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(PropertySet);
726 Объявляет — int64 Value = EnumIntProperty->GetSignedIntPropertyValue(ValuePtr);
727 Возвращает Value
```

<a id="sym-744589"></a>

## UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970802

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 729 · function

```
UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970802(int64 NewValue)
```

Лямбда AST · строки 729–731

```
729 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
730 Вызывает WatchEnumPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, (uint8)NewValue)
```

<a id="sym-744590"></a>

## UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970902

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 739 · function

```
int64 UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970902()
```

Лямбда AST · строки 739–743

```
739 Захват лямбды — [ByteProperty, PropertySet]
740 Объявляет — const void* ValuePtr = ByteProperty->ContainerPtrToValuePtr<void>(PropertySet);
741 Объявляет — int64 Value = ByteProperty->GetSignedIntPropertyValue(ValuePtr);
742 Возвращает Value
```

<a id="sym-744591"></a>

## UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970a02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 744 · function

```
UScriptableInteractiveTool::WatchEnumProperty::__anon9cbd2c970a02(int64 NewValue)
```

Лямбда AST · строки 744–746

```
744 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
745 Вызывает WatchEnumPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, (uint8)NewValue)
```

<a id="sym-744592"></a>

## UScriptableInteractiveTool::WatchStringProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 754 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchStringProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolStringPropertyModifiedDelegate & OnModified)
```

AST · строки 754–775

```
759 Если (FStrProperty* StringProp = UELocal::FindValidPropertyByTypeAndName<FStrProperty>( PropertySet, PropertyName, TEXT("WatchStringProperty")))
762   Объявляет — int32 ArrayIndex = WatchStringPropertyDelegates.Num();
763   Вызывает WatchStringPropertyDelegates.Add(OnModified)
765   Вызывает PropertySet->WatchProperty<FString>( [StringProp, PropertySet]()->FString { const void* ValuePtr = StringProp->ContainerPtrToValuePtr<void>(PropertySet); return StringProp->GetPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](FString NewValue) { WatchStringPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue); } )
774 Возвращает PropertySet
```

<a id="sym-744593"></a>

## UScriptableInteractiveTool::WatchStringProperty::__anon9cbd2c970b02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 766 · function

```
FString UScriptableInteractiveTool::WatchStringProperty::__anon9cbd2c970b02()
```

Лямбда AST · строки 766–769

```
766 Захват лямбды — [StringProp, PropertySet]
767 Объявляет — const void* ValuePtr = StringProp->ContainerPtrToValuePtr<void>(PropertySet);
768 Возвращает StringProp->GetPropertyValue(ValuePtr)
```

<a id="sym-744594"></a>

## UScriptableInteractiveTool::WatchStringProperty::__anon9cbd2c970c02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 770 · function

```
UScriptableInteractiveTool::WatchStringProperty::__anon9cbd2c970c02(FString NewValue)
```

Лямбда AST · строки 770–772

```
770 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
771 Вызывает WatchStringPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue)
```

<a id="sym-744595"></a>

## UScriptableInteractiveTool::WatchNameProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 778 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchNameProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolFNamePropertyModifiedDelegate & OnModified)
```

AST · строки 778–799

```
783 Если (FNameProperty* NameProp = UELocal::FindValidPropertyByTypeAndName<FNameProperty>( PropertySet, PropertyName, TEXT("WatchNameProperty")))
786   Объявляет — int32 ArrayIndex = WatchFNamePropertyDelegates.Num();
787   Вызывает WatchFNamePropertyDelegates.Add(OnModified)
789   Вызывает PropertySet->WatchProperty<FName>( [NameProp, PropertySet]()->FName { const void* ValuePtr = NameProp->ContainerPtrToValuePtr<void>(PropertySet); return NameProp->GetPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](FName NewValue) { WatchFNamePropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue); } )
798 Возвращает PropertySet
```

<a id="sym-744596"></a>

## UScriptableInteractiveTool::WatchNameProperty::__anon9cbd2c970d02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 790 · function

```
FName UScriptableInteractiveTool::WatchNameProperty::__anon9cbd2c970d02()
```

Лямбда AST · строки 790–793

```
790 Захват лямбды — [NameProp, PropertySet]
791 Объявляет — const void* ValuePtr = NameProp->ContainerPtrToValuePtr<void>(PropertySet);
792 Возвращает NameProp->GetPropertyValue(ValuePtr)
```

<a id="sym-744597"></a>

## UScriptableInteractiveTool::WatchNameProperty::__anon9cbd2c970e02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 794 · function

```
UScriptableInteractiveTool::WatchNameProperty::__anon9cbd2c970e02(FName NewValue)
```

Лямбда AST · строки 794–796

```
794 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
795 Вызывает WatchFNamePropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue)
```

<a id="sym-744598"></a>

## UScriptableInteractiveTool::WatchObjectProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 802 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchObjectProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolObjectPropertyModifiedDelegate & OnModified)
```

AST · строки 802–823

```
807 Если (FObjectPropertyBase* ObjectProp = UELocal::FindValidPropertyByTypeAndName<FObjectPropertyBase>( PropertySet, PropertyName, TEXT("WatchObjectProperty")))
810   Объявляет — int32 ArrayIndex = WatchObjectPropertyDelegates.Num();
811   Вызывает WatchObjectPropertyDelegates.Add(OnModified)
813   Вызывает PropertySet->WatchProperty<UObject*>( [ObjectProp, PropertySet]() { const void* ValuePtr = ObjectProp->ContainerPtrToValuePtr<void>(PropertySet); return ObjectProp->GetObjectPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](UObject* NewValue) { WatchObjectPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue); } )
822 Возвращает PropertySet
```

<a id="sym-744599"></a>

## UScriptableInteractiveTool::WatchObjectProperty::__anon9cbd2c970f02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 814 · function

```
UScriptableInteractiveTool::WatchObjectProperty::__anon9cbd2c970f02()
```

Лямбда AST · строки 814–817

```
814 Захват лямбды — [ObjectProp, PropertySet]
815 Объявляет — const void* ValuePtr = ObjectProp->ContainerPtrToValuePtr<void>(PropertySet);
816 Возвращает ObjectProp->GetObjectPropertyValue(ValuePtr)
```

<a id="sym-744600"></a>

## UScriptableInteractiveTool::WatchObjectProperty::__anon9cbd2c971002

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 818 · function

```
UScriptableInteractiveTool::WatchObjectProperty::__anon9cbd2c971002(UObject* NewValue)
```

Лямбда AST · строки 818–820

```
818 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
819 Вызывает WatchObjectPropertyDelegates[ArrayIndex].ExecuteIfBound(PropertySet, PropertyName, NewValue)
```

<a id="sym-744601"></a>

## UScriptableInteractiveTool::WatchProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 828 · function

```
UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolPropertyModifiedDelegate & OnModified)
```

AST с фрагментами · строки 828–994

```
833 Объявляет — FProperty* Property = UELocal::FindValidPropertyByTypeAndName<FProperty>( PropertySet, PropertyName, TEXT("WatchProperty"));
835 Если (Property == nullptr)
837   Возвращает PropertySet
840 Объявляет — int32 ArrayIndex = WatchAnyPropertyInfo.Num();
841 Объявляет — FAnyPropertyWatchInfo NewWatchInfo;
842 Записывает в NewWatchInfo.Delegate значение OnModified
843 Вызывает WatchAnyPropertyInfo.Add(NewWatchInfo)
847 Если (FNumericProperty* NumericProp = CastField<FNumericProperty>(Property))
849   Если (NumericProp->IsInteger())
851     Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Integer
852     Вызывает PropertySet->WatchProperty<int>( [NumericProp, PropertySet]()->int { const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet); return (int)NumericProp->GetSignedIntPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](int NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
861   Иначе
861     Если (NumericProp->IsFloatingPoint())
863       Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Double
864       Вызывает PropertySet->WatchProperty<float>( [NumericProp, PropertySet]()->float { // is this value stable? could it be captured instead? const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet); return (double)NumericProp->GetFloatingPointPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](double NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
874     Иначе
876       Вызывает UE_LOGF(LogTemp, Warning, "WatchProperty: Property %ls is an unsupported type", *PropertyName)
879 Иначе
879   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
881     Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Enum
882     Объявляет — FNumericProperty* EnumIntProperty = EnumProperty->GetUnderlyingProperty();
883     Вызывает PropertySet->WatchProperty<int>( [EnumIntProperty, EnumProperty, PropertySet]()->int64 { const void* ValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(PropertySet); return (int)EnumIntProperty->GetSignedIntPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](int64 NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
892   Иначе
892     Если (FBoolProperty* BoolProp = CastField<FBoolProperty>(Property))
894       Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Bool
895       Вызывает PropertySet->WatchProperty<bool>( [BoolProp, PropertySet]()->bool { const void* ValuePtr = BoolProp->ContainerPtrToValuePtr<void>(PropertySet); return BoolProp->GetPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](bool bNewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
904     Иначе
904       Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property))
906         Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::String
907         Вызывает PropertySet->WatchProperty<FString>( [StringProperty, PropertySet]()->FString { const void* ValuePtr = StringProperty->ContainerPtrToValuePtr<void>(PropertySet); return StringProperty->GetPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](FString NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
916       Иначе
916         Если (FNameProperty* NameProp = CastField<FNameProperty>(Property))
918           Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::FName
919           Вызывает PropertySet->WatchProperty<FName>( [NameProp, PropertySet]()->FName { const void* ValuePtr = NameProp->ContainerPtrToValuePtr<void>(PropertySet); return NameProp->GetPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](FName NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
928         Иначе
928           Если (FObjectPropertyBase* BaseObjProperty = CastField<FObjectPropertyBase>(Property) )
930             Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Object
931             Вызывает PropertySet->WatchProperty<UObject*>( [BaseObjProperty, PropertySet]() { const void* ValuePtr = BaseObjProperty->ContainerPtrToValuePtr<void>(PropertySet); return BaseObjProperty->GetObjectPropertyValue(ValuePtr); }, [this, PropertySet, PropertyName, ArrayIndex](UObject* NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
940           Иначе
940             Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
942               Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Struct
943               Вызывает PropertySet->WatchProperty<uint32>( [this, ArrayIndex, StructProperty, PropertySet]()->uint32 { const void* StructValuePtr = StructProperty->ContainerPtrToValuePtr<void>(PropertySet); uint32 ValueHash = StructProperty->GetValueTypeHash(StructValuePtr); return ValueHash; }, [this, PropertySet, PropertyName, ArrayIndex](uint32 NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
953             Иначе
953               Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
955                 Записывает в WatchAnyPropertyInfo[ArrayIndex].KnownType значение EAnyPropertyWatchTypes::Array
956                 Вызывает PropertySet->WatchProperty<uint32>( [this, ArrayIndex, ArrayProperty, PropertySet]()->uint32 { const void* ArrayValuePtr = ArrayProperty->ContainerPtrToValuePtr<void>(PropertySet); FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayValuePtr); int32 ElementSize = ArrayProperty->Inner->GetElementSize(); int32 NumElements = ArrayHelper.Num(); uint32 CRCValue = NumElements; for ( int32 k = 0; k < NumElements; ++k ) { CRCValue = FCrc::MemCrc32(ArrayHelper.GetRawPtr(k), ElementSize, CRCValue); } return CRCValue; }, [this, PropertySet, PropertyName, ArrayIndex](uint32 NewValue) { WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName); } )
973               Иначе
975                 Вызывает UE_LOGF(LogTemp, Warning, "WatchProperty: Property Type for Property %ls is not currently supported", *PropertyName)
993 Возвращает PropertySet
```

<a id="sym-744602"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 853 · function

```
int UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971102()
```

Лямбда AST · строки 853–856

```
853 Захват лямбды — [NumericProp, PropertySet]
854 Объявляет — const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet);
855 Возвращает (int)NumericProp->GetSignedIntPropertyValue(ValuePtr)
```

<a id="sym-744603"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971202

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 857 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971202(int NewValue)
```

Лямбда AST · строки 857–859

```
857 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
858 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744604"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971302

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 865 · function

```
float UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971302()
```

Лямбда AST · строки 865–869

```
865 Захват лямбды — [NumericProp, PropertySet]
867 Объявляет — const void* ValuePtr = NumericProp->ContainerPtrToValuePtr<void>(PropertySet);
868 Возвращает (double)NumericProp->GetFloatingPointPropertyValue(ValuePtr)
```

<a id="sym-744605"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971402

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 870 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971402(double NewValue)
```

Лямбда AST · строки 870–872

```
870 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
871 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744606"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971502

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 884 · function

```
int64 UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971502()
```

Лямбда AST · строки 884–887

```
884 Захват лямбды — [EnumIntProperty, EnumProperty, PropertySet]
885 Объявляет — const void* ValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(PropertySet);
886 Возвращает (int)EnumIntProperty->GetSignedIntPropertyValue(ValuePtr)
```

<a id="sym-744607"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971602

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 888 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971602(int64 NewValue)
```

Лямбда AST · строки 888–890

```
888 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
889 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744608"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971702

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 896 · function

```
bool UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971702()
```

Лямбда AST · строки 896–899

```
896 Захват лямбды — [BoolProp, PropertySet]
897 Объявляет — const void* ValuePtr = BoolProp->ContainerPtrToValuePtr<void>(PropertySet);
898 Возвращает BoolProp->GetPropertyValue(ValuePtr)
```

<a id="sym-744609"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971802

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 900 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971802(bool bNewValue)
```

Лямбда AST · строки 900–902

```
900 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
901 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744610"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971902

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 908 · function

```
FString UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971902()
```

Лямбда AST · строки 908–911

```
908 Захват лямбды — [StringProperty, PropertySet]
909 Объявляет — const void* ValuePtr = StringProperty->ContainerPtrToValuePtr<void>(PropertySet);
910 Возвращает StringProperty->GetPropertyValue(ValuePtr)
```

<a id="sym-744611"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971a02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 912 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971a02(FString NewValue)
```

Лямбда AST · строки 912–914

```
912 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
913 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744612"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971b02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 920 · function

```
FName UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971b02()
```

Лямбда AST · строки 920–923

```
920 Захват лямбды — [NameProp, PropertySet]
921 Объявляет — const void* ValuePtr = NameProp->ContainerPtrToValuePtr<void>(PropertySet);
922 Возвращает NameProp->GetPropertyValue(ValuePtr)
```

<a id="sym-744613"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971c02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 924 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971c02(FName NewValue)
```

Лямбда AST · строки 924–926

```
924 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
925 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744614"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971d02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 932 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971d02()
```

Лямбда AST · строки 932–935

```
932 Захват лямбды — [BaseObjProperty, PropertySet]
933 Объявляет — const void* ValuePtr = BaseObjProperty->ContainerPtrToValuePtr<void>(PropertySet);
934 Возвращает BaseObjProperty->GetObjectPropertyValue(ValuePtr)
```

<a id="sym-744615"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971e02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 936 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971e02(UObject* NewValue)
```

Лямбда AST · строки 936–938

```
936 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
937 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744616"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971f02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 944 · function

```
uint32 UScriptableInteractiveTool::WatchProperty::__anon9cbd2c971f02()
```

Лямбда AST · строки 944–948

```
944 Захват лямбды — [this, ArrayIndex, StructProperty, PropertySet]
945 Объявляет — const void* StructValuePtr = StructProperty->ContainerPtrToValuePtr<void>(PropertySet);
946 Объявляет — uint32 ValueHash = StructProperty->GetValueTypeHash(StructValuePtr);
947 Возвращает ValueHash
```

<a id="sym-744617"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c972002

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 949 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c972002(uint32 NewValue)
```

Лямбда AST · строки 949–951

```
949 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
950 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744618"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c972102

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 957 · function

```
uint32 UScriptableInteractiveTool::WatchProperty::__anon9cbd2c972102()
```

Лямбда AST · строки 957–968

```
957 Захват лямбды — [this, ArrayIndex, ArrayProperty, PropertySet]
958 Объявляет — const void* ArrayValuePtr = ArrayProperty->ContainerPtrToValuePtr<void>(PropertySet);
959 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayValuePtr);
960 Объявляет — int32 ElementSize = ArrayProperty->Inner->GetElementSize();
961 Объявляет — int32 NumElements = ArrayHelper.Num();
962 Объявляет — uint32 CRCValue = NumElements;
963 Цикл — for ( int32 k = 0; k < NumElements; ++k )
965   Записывает в CRCValue значение FCrc::MemCrc32(ArrayHelper.GetRawPtr(k), ElementSize, CRCValue)
967 Возвращает CRCValue
```

<a id="sym-744619"></a>

## UScriptableInteractiveTool::WatchProperty::__anon9cbd2c972202

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 969 · function

```
UScriptableInteractiveTool::WatchProperty::__anon9cbd2c972202(uint32 NewValue)
```

Лямбда AST · строки 969–971

```
969 Захват лямбды — [this, PropertySet, PropertyName, ArrayIndex]
970 Вызывает WatchAnyPropertyInfo[ArrayIndex].Delegate.ExecuteIfBound(PropertySet, PropertyName)
```

<a id="sym-744620"></a>

## UScriptableInteractiveTool::CreateTRSGizmo

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 999 · function

```
void UScriptableInteractiveTool::CreateTRSGizmo(FString Identifier,FTransform InitialTransform,FScriptableToolGizmoOptions GizmoOptions,EToolsFrameworkOutcomePins & Outcome)
```

AST · строки 999–1125

```
1005 Записывает в Outcome значение EToolsFrameworkOutcomePins::Failure
1007 Если (Gizmos.Contains(Identifier) || Identifier.Len() == 0)
1009   Вызывает UE_LOGF(LogTemp, Warning, "[CreateTRSGizmo] Gizmo Identifier %ls is invalid or already in use!", *Identifier)
1010   Завершает вызов без значения
1013 Объявляет — ETransformGizmoSubElements SubElements = ETransformGizmoSubElements::None;
1014 Объявляет — auto ConfigureGizmoTranslation = [&SubElements, &GizmoOptions](EScriptableToolGizmoTranslation SettingFlag, ETransformGizmoSubElements GizmoFlag) { EnumAddFlags(SubElements, ((GizmoOptions.TranslationParts & (int32)SettingFlag) != 0) ? GizmoFlag : ETransformGizmoSubElements::None); };
1018 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::TranslateAxisX, ETransformGizmoSubElements::TranslateAxisX)
1019 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::TranslateAxisY, ETransformGizmoSubElements::TranslateAxisY)
1020 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::TranslateAxisZ, ETransformGizmoSubElements::TranslateAxisZ)
1021 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::TranslatePlaneXY, ETransformGizmoSubElements::TranslatePlaneXY)
1022 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::TranslatePlaneXZ, ETransformGizmoSubElements::TranslatePlaneXZ)
1023 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::TranslatePlaneYZ, ETransformGizmoSubElements::TranslatePlaneYZ)
1024 Вызывает ConfigureGizmoTranslation(EScriptableToolGizmoTranslation::FreeTranslate, ETransformGizmoSubElements::FreeTranslate)
1026 Объявляет — auto ConfigureGizmoRotation = [&SubElements, &GizmoOptions](EScriptableToolGizmoRotation SettingFlag, ETransformGizmoSubElements GizmoFlag) { EnumAddFlags(SubElements, ((GizmoOptions.RotationParts & (int32)SettingFlag) != 0) ? GizmoFlag : ETransformGizmoSubElements::None); };
1030 Вызывает ConfigureGizmoRotation(EScriptableToolGizmoRotation::RotateAxisX, ETransformGizmoSubElements::RotateAxisX)
1031 Вызывает ConfigureGizmoRotation(EScriptableToolGizmoRotation::RotateAxisY, ETransformGizmoSubElements::RotateAxisY)
1032 Вызывает ConfigureGizmoRotation(EScriptableToolGizmoRotation::RotateAxisZ, ETransformGizmoSubElements::RotateAxisZ)
1033 Вызывает ConfigureGizmoRotation(EScriptableToolGizmoRotation::FreeRotate, ETransformGizmoSubElements::FreeRotate)
1035 Объявляет — auto ConfigureGizmoScale = [&SubElements, &GizmoOptions](EScriptableToolGizmoScale SettingFlag, ETransformGizmoSubElements GizmoFlag) { EnumAddFlags(SubElements, ((GizmoOptions.ScaleParts & (int32)SettingFlag) != 0) ? GizmoFlag : ETransformGizmoSubElements::None); };
1039 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScaleAxisX, ETransformGizmoSubElements::ScaleAxisX)
1040 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScaleAxisY, ETransformGizmoSubElements::ScaleAxisY)
1041 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScaleAxisZ, ETransformGizmoSubElements::ScaleAxisZ)
1042 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScalePlaneXY, ETransformGizmoSubElements::ScalePlaneXY)
1043 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScalePlaneXZ, ETransformGizmoSubElements::ScalePlaneXZ)
1044 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScalePlaneYZ, ETransformGizmoSubElements::ScalePlaneYZ)
1045 Вызывает ConfigureGizmoScale(EScriptableToolGizmoScale::ScaleUniform, ETransformGizmoSubElements::ScaleUniform)
1047 Если (SubElements == ETransformGizmoSubElements::None)
1049   Вызывает UE_LOGF(LogTemp, Warning, "[CreateTRSGizmo] Cannot create a Transform Gizmo thath as no sub-widgets")
1050   Завершает вызов без значения
1053 Объявляет — UCombinedTransformGizmo* NewGizmo = ( GizmoOptions.bRepositionable ) ? UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), SubElements, this, Identifier) : UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), SubElements, this, Identifier);
1056 Если (NewGizmo == nullptr)
1058   Вызывает UE_LOGF(LogTemp, Warning, "[CreateTRSGizmo] Gizmo creation failed")
1059   Завершает вызов без значения
1062 Записывает в NewGizmo->bUseContextGizmoMode значение (GizmoOptions.GizmoMode == EScriptableToolGizmoMode::FromViewportSettings)
1063 Выбор ветви — switch (GizmoOptions.GizmoMode)
1065   Ветка EScriptableToolGizmoMode::Combined
1066     Записывает в NewGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
1067     Выходит из ближайшего цикла или switch — break;
1068   Ветка EScriptableToolGizmoMode::TranslationOnly
1069     Записывает в NewGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Translation
1070     Выходит из ближайшего цикла или switch — break;
1071   Ветка EScriptableToolGizmoMode::RotationOnly
1072     Записывает в NewGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Rotation
1073     Выходит из ближайшего цикла или switch — break;
1074   Ветка EScriptableToolGizmoMode::ScaleOnly
1075     Записывает в NewGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Scale
1076     Выходит из ближайшего цикла или switch — break;
1079 Записывает в NewGizmo->bUseContextCoordinateSystem значение (GizmoOptions.CoordSystem == EScriptableToolGizmoCoordinateSystem::FromViewportSettings)
1080 Выбор ветви — switch (GizmoOptions.CoordSystem)
1082   Ветка EScriptableToolGizmoCoordinateSystem::Local
1083     Записывает в NewGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
1084     Выходит из ближайшего цикла или switch — break;
1085   Ветка EScriptableToolGizmoCoordinateSystem::World
1086     Записывает в NewGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::World
1087     Выходит из ближайшего цикла или switch — break;
1090 Записывает в NewGizmo->bSnapToWorldGrid значение GizmoOptions.bSnapTranslation
1091 Записывает в NewGizmo->bSnapToWorldRotGrid значение GizmoOptions.bSnapRotation
1094 Объявляет — UTransformProxy* GizmoProxy = NewObject<UTransformProxy>(this);
1095 Вызывает GizmoProxy->SetTransform(InitialTransform)
1096 Вызывает NewGizmo->SetActiveTarget(GizmoProxy, GetToolManager())
1098 Вызывает GizmoProxy->OnTransformChanged.AddWeakLambda(this, [this, Identifier](UTransformProxy*, FTransform NewTransform) { OnGizmoTransformChanged_Handler(Identifier, NewTransform); })
1102 Вызывает GizmoProxy->OnBeginTransformEdit.AddWeakLambda(this, [this, Identifier](UTransformProxy* Proxy) { OnGizmoTransformStateChange_Handler(Identifier, Proxy->GetTransform(), EScriptableToolGizmoStateChangeType::BeginTransform); })
1106 Вызывает GizmoProxy->OnEndTransformEdit.AddWeakLambda(this, [this, Identifier](UTransformProxy* Proxy) { OnGizmoTransformStateChange_Handler(Identifier, Proxy->GetTransform(), EScriptableToolGizmoStateChangeType::EndTransform); })
1110 Вызывает GizmoProxy->OnTransformChangedUndoRedo.AddWeakLambda(this, [this, Identifier](UTransformProxy*, FTransform NewTransform) { OnGizmoTransformStateChange_Handler(Identifier, NewTransform, EScriptableToolGizmoStateChangeType::UndoRedo); })
1116 Если (GizmoOptions.bAllowNegativeScaling == false)
1118   Вызывает NewGizmo->SetDisallowNegativeScaling(true)
1121 Вызывает Gizmos.Add(Identifier, NewGizmo)
1124 Записывает в Outcome значение EToolsFrameworkOutcomePins::Success
```

<a id="sym-744621"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972302

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1015 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972302(EScriptableToolGizmoTranslation SettingFlag, ETransformGizmoSubElements GizmoFlag)
```

Лямбда AST · строки 1015–1017

```
1014 Захват лямбды — [&SubElements, &GizmoOptions]
1016 Вызывает EnumAddFlags(SubElements, ((GizmoOptions.TranslationParts & (int32)SettingFlag) != 0) ? GizmoFlag : ETransformGizmoSubElements::None)
```

<a id="sym-744622"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972402

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1027 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972402(EScriptableToolGizmoRotation SettingFlag, ETransformGizmoSubElements GizmoFlag)
```

Лямбда AST · строки 1027–1029

```
1026 Захват лямбды — [&SubElements, &GizmoOptions]
1028 Вызывает EnumAddFlags(SubElements, ((GizmoOptions.RotationParts & (int32)SettingFlag) != 0) ? GizmoFlag : ETransformGizmoSubElements::None)
```

<a id="sym-744623"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972502

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1036 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972502(EScriptableToolGizmoScale SettingFlag, ETransformGizmoSubElements GizmoFlag)
```

Лямбда AST · строки 1036–1038

```
1035 Захват лямбды — [&SubElements, &GizmoOptions]
1037 Вызывает EnumAddFlags(SubElements, ((GizmoOptions.ScaleParts & (int32)SettingFlag) != 0) ? GizmoFlag : ETransformGizmoSubElements::None)
```

<a id="sym-744624"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972602

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1099 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972602(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 1099–1101

```
1098 Захват лямбды — [this, Identifier]
1100 Вызывает OnGizmoTransformChanged_Handler(Identifier, NewTransform)
```

<a id="sym-744625"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972702

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1103 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972702(UTransformProxy* Proxy)
```

Лямбда AST · строки 1103–1105

```
1102 Захват лямбды — [this, Identifier]
1104 Вызывает OnGizmoTransformStateChange_Handler(Identifier, Proxy->GetTransform(), EScriptableToolGizmoStateChangeType::BeginTransform)
```

<a id="sym-744626"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972802

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1107 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972802(UTransformProxy* Proxy)
```

Лямбда AST · строки 1107–1109

```
1106 Захват лямбды — [this, Identifier]
1108 Вызывает OnGizmoTransformStateChange_Handler(Identifier, Proxy->GetTransform(), EScriptableToolGizmoStateChangeType::EndTransform)
```

<a id="sym-744627"></a>

## UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972902

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1111 · function

```
UScriptableInteractiveTool::CreateTRSGizmo::__anon9cbd2c972902(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 1111–1113

```
1110 Захват лямбды — [this, Identifier]
1112 Вызывает OnGizmoTransformStateChange_Handler(Identifier, NewTransform, EScriptableToolGizmoStateChangeType::UndoRedo)
```

<a id="sym-744628"></a>

## UScriptableInteractiveTool::DestroyTRSGizmo

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1128 · function

```
void UScriptableInteractiveTool::DestroyTRSGizmo(FString Identifier,EToolsFrameworkOutcomePins & Outcome)
```

AST · строки 1128–1152

```
1132 Записывает в Outcome значение EToolsFrameworkOutcomePins::Failure
1134 Объявляет — TObjectPtr<UCombinedTransformGizmo>* Found = Gizmos.Find(Identifier);
1135 Если ( Found == nullptr )
1137   Вызывает UE_LOGF(LogTemp, Warning, "[DestroyTRSGizmo] Gizmo Identifier %ls could not be found", *Identifier)
1138   Завершает вызов без значения
1141 Если ((*Found)->ActiveTarget)
1143   Вызывает (*Found)->ActiveTarget->OnTransformChanged.RemoveAll(this)
1144   Вызывает (*Found)->ActiveTarget->OnBeginTransformEdit.RemoveAll(this)
1145   Вызывает (*Found)->ActiveTarget->OnEndTransformEdit.RemoveAll(this)
1146   Вызывает (*Found)->ActiveTarget->OnTransformChangedUndoRedo.RemoveAll(this)
1149 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(*Found)
1150 Вызывает Gizmos.Remove(Identifier)
1151 Записывает в Outcome значение EToolsFrameworkOutcomePins::Success
```

<a id="sym-744629"></a>

## UScriptableInteractiveTool::SetGizmoVisible

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1156 · function

```
void UScriptableInteractiveTool::SetGizmoVisible(FString Identifier,bool bVisible)
```

AST · строки 1156–1169

```
1160 Объявляет — TObjectPtr<UCombinedTransformGizmo>* Found = Gizmos.Find(Identifier);
1161 Если (Found != nullptr)
1163   Вызывает (*Found)->SetVisibility(bVisible)
1165 Иначе
1167   Вызывает UE_LOGF(LogTemp, Warning, "[SetGizmoVisible] Gizmo Identifier %ls could not be found", *Identifier)
```

<a id="sym-744630"></a>

## UScriptableInteractiveTool::SetGizmoTransform

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1173 · function

```
void UScriptableInteractiveTool::SetGizmoTransform(FString Identifier,FTransform NewTransform,bool bUndoable)
```

AST · строки 1173–1194

```
1178 Объявляет — TObjectPtr<UCombinedTransformGizmo>* Found = Gizmos.Find(Identifier);
1179 Если (Found != nullptr)
1181   Если (bUndoable)
1183     Вызывает (*Found)->SetNewGizmoTransform(NewTransform)
1185   Иначе
1187     Вызывает (*Found)->ReinitializeGizmoTransform(NewTransform)
1190 Иначе
1192   Вызывает UE_LOGF(LogTemp, Warning, "[SetGizmoTransform] Gizmo Identifier %ls could not be found", *Identifier)
```

<a id="sym-744631"></a>

## UScriptableInteractiveTool::GetGizmoTransform

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1197 · function

```
FTransform UScriptableInteractiveTool::GetGizmoTransform(FString Identifier)
```

AST · строки 1197–1210

```
1200 Объявляет — TObjectPtr<UCombinedTransformGizmo>* Found = Gizmos.Find(Identifier);
1201 Если (Found != nullptr)
1203   Возвращает (*Found)->GetGizmoTransform()
1205 Иначе
1207   Вызывает UE_LOGF(LogTemp, Warning, "[GetGizmoTransform] Gizmo Identifier %ls could not be found", *Identifier)
1208   Возвращает FTransform::Identity
```

<a id="sym-744632"></a>

## UScriptableInteractiveTool::OnGizmoTransformChanged_Handler

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1214 · function

```
void UScriptableInteractiveTool::OnGizmoTransformChanged_Handler(FString GizmoIdentifier,FTransform NewTransform)
```

Передаёт управление OnGizmoTransformChanged с аргументами GizmoIdentifier, NewTransform. Сам вызов записан как отдельная инструкция.

AST · строки 1214–1218

```
1217 Вызывает OnGizmoTransformChanged(GizmoIdentifier, NewTransform)
```

<a id="sym-744633"></a>

## UScriptableInteractiveTool::OnGizmoTransformStateChange_Handler

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1220 · function

```
void UScriptableInteractiveTool::OnGizmoTransformStateChange_Handler(FString GizmoIdentifier,FTransform CurrentTransform,EScriptableToolGizmoStateChangeType ChangeType)
```

Передаёт управление OnGizmoTransformStateChange с аргументами GizmoIdentifier, CurrentTransform, ChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1224

```
1223 Вызывает OnGizmoTransformStateChange(GizmoIdentifier, CurrentTransform, ChangeType)
```

<a id="sym-744634"></a>

## UScriptableInteractiveTool::AddLogMessage

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1229 · function

```
void UScriptableInteractiveTool::AddLogMessage(FText Message,bool bHighlighted)
```

AST · строки 1229–1242

```
1231 Если (UInteractiveToolManager* ToolManager = GetToolManager())
1233   Если (bHighlighted)
1235     Вызывает UE_LOGF(LogScriptableInteractiveTool, Warning, "%ls", *Message.ToString() )
1237   Иначе
1239     Вызывает UE_LOGF(LogScriptableInteractiveTool, Display, "%ls", *Message.ToString() )
```

<a id="sym-744635"></a>

## UScriptableInteractiveTool::DisplayUserHelpMessage

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1244 · function

```
void UScriptableInteractiveTool::DisplayUserHelpMessage(FText Message)
```

AST · строки 1244–1250

```
1246 Если (UInteractiveToolManager* ToolManager = GetToolManager())
1248   Вызывает ToolManager->DisplayMessage(Message, EToolMessageLevel::UserNotification)
```

<a id="sym-744636"></a>

## UScriptableInteractiveTool::DisplayUserWarningMessage

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1252 · function

```
void UScriptableInteractiveTool::DisplayUserWarningMessage(FText Message)
```

AST · строки 1252–1258

```
1254 Если (UInteractiveToolManager* ToolManager = GetToolManager())
1256   Вызывает ToolManager->DisplayMessage(Message, EToolMessageLevel::UserWarning)
```

<a id="sym-744637"></a>

## UScriptableInteractiveTool::ClearUserMessages

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1260 · function

```
void UScriptableInteractiveTool::ClearUserMessages(bool bNotifications,bool bWarnings)
```

AST · строки 1260–1273

```
1262 Если (UInteractiveToolManager* ToolManager = GetToolManager())
1264   Если (bNotifications)
1266     Вызывает ToolManager->DisplayMessage(FText(), EToolMessageLevel::UserNotification)
1268   Если (bWarnings)
1270     Вызывает ToolManager->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
```

<a id="sym-744638"></a>

## UScriptableInteractiveTool::SetTargets

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1276 · function

```
void UScriptableInteractiveTool::SetTargets(TArray<TObjectPtr<UToolTarget>> TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1276–1279

```
1278 Записывает в Targets значение TargetsIn
```

<a id="sym-744639"></a>

## UScriptableInteractiveTool::GetToolTargets

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1281 · function

```
TArray<UToolTarget * > UScriptableInteractiveTool::GetToolTargets() const
```

AST · строки 1281–1284

```
1283 Возвращает Targets
```

<a id="sym-744640"></a>

## UScriptableInteractiveTool::GetDrawableGeometryActor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1287 · function

```
AActor * UScriptableInteractiveTool::GetDrawableGeometryActor() const
```

AST · строки 1287–1290

```
1289 Возвращает ToolDrawableGeometry ? ToolDrawableGeometry->GetActor() : nullptr
```

<a id="sym-744641"></a>

## UScriptableInteractiveTool::GetDefaultLineSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1292 · function

```
UScriptableToolLineSet * UScriptableInteractiveTool::GetDefaultLineSet() const
```

AST · строки 1292–1295

```
1294 Возвращает DefaultLineSet
```

<a id="sym-744642"></a>

## UScriptableInteractiveTool::AddLineSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1298 · function

```
UScriptableToolLineSet * UScriptableInteractiveTool::AddLineSet()
```

AST · строки 1298–1304

```
1300 Объявляет — TObjectPtr<UScriptableToolLineSet> LineSet = NewObject<UScriptableToolLineSet>();
1301 Вызывает LineSet->Initialize(ToolDrawableGeometry)
1302 Вызывает LineSets.Add( LineSet )
1303 Возвращает LineSet
```

<a id="sym-744643"></a>

## UScriptableInteractiveTool::GetDefaultPointSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1306 · function

```
UScriptableToolPointSet * UScriptableInteractiveTool::GetDefaultPointSet() const
```

AST · строки 1306–1309

```
1308 Возвращает DefaultPointSet
```

<a id="sym-744644"></a>

## UScriptableInteractiveTool::AddPointSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1312 · function

```
UScriptableToolPointSet * UScriptableInteractiveTool::AddPointSet()
```

AST · строки 1312–1318

```
1314 Объявляет — TObjectPtr<UScriptableToolPointSet> PointSet = NewObject<UScriptableToolPointSet>();
1315 Вызывает PointSet->Initialize(ToolDrawableGeometry)
1316 Вызывает PointSets.Add(PointSet)
1317 Возвращает PointSet
```

<a id="sym-744645"></a>

## UScriptableInteractiveTool::GetDefaultTriangleSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1321 · function

```
UScriptableToolTriangleSet * UScriptableInteractiveTool::GetDefaultTriangleSet() const
```

AST · строки 1321–1324

```
1323 Возвращает DefaultTriangleSet
```

<a id="sym-744646"></a>

## UScriptableInteractiveTool::AddTriangleSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1327 · function

```
UScriptableToolTriangleSet * UScriptableInteractiveTool::AddTriangleSet()
```

AST · строки 1327–1333

```
1329 Объявляет — TObjectPtr<UScriptableToolTriangleSet> TriangleSet = NewObject<UScriptableToolTriangleSet>();
1330 Вызывает TriangleSet->Initialize(ToolDrawableGeometry)
1331 Вызывает TriangleSets.Add(TriangleSet)
1332 Возвращает TriangleSet
```

<a id="sym-744647"></a>

## UScriptableInteractiveTool::SetToolPanelToolHeaderWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1336 · function

```
void UScriptableInteractiveTool::SetToolPanelToolHeaderWidget(UUserWidget * Widget)
```

AST · строки 1336–1347

```
1338 Записывает в ToolPanelToolHeaderWidget значение Widget
1343 Если (ToolPanelToolHeaderWidget)
1345   Вызывает ToolPanelToolHeaderWidget->TakeWidget()
```

<a id="sym-744648"></a>

## UScriptableInteractiveTool::GetToolPanelToolHeaderWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1349 · function

```
TSharedRef<SWidget> UScriptableInteractiveTool::GetToolPanelToolHeaderWidget() const
```

AST · строки 1349–1352

```
1351 Возвращает ToolPanelToolHeaderWidget ? ToolPanelToolHeaderWidget->TakeWidget() : SNullWidget::NullWidget
```

<a id="sym-744649"></a>

## UScriptableInteractiveTool::SetOverlayWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1355 · function

```
void UScriptableInteractiveTool::SetOverlayWidget(UUserWidget * Widget,bool bMakeDraggable)
```

AST · строки 1355–1384

```
1357 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
1359 Объявляет — UScriptableToolViewportWidgetAPI* ViewportWidgetAPI = ContextStore->FindContext< UScriptableToolViewportWidgetAPI>();
1360 Если (ViewportWidgetAPI && Widget)
1362   Если (bMakeDraggable)
1364     Если (ViewportWidgetAPI->MakeDraggableWidgetFunc)
1366       Объявляет — TSharedRef<SWidget> WrappedWidget = Widget->TakeDerivedWidget<ScriptableInteractiveToolLocals::SScriptableToolViewportOverlayDragContainer>([&ViewportWidgetAPI](UUserWidget* Widget, TSharedRef<SWidget> Content) { return SNew(ScriptableInteractiveToolLocals::SScriptableToolViewportOverlayDragContainer, Widget) [ ViewportWidgetAPI->MakeDraggableWidgetFunc(Content) ]; });
1372       Вызывает ViewportWidgetAPI->SetOverlayWidget(WrappedWidget)
1374     Иначе
1376       Вызывает ViewportWidgetAPI->SetOverlayWidget(Widget->TakeWidget())
1379   Иначе
1381     Вызывает ViewportWidgetAPI->SetOverlayWidget(Widget->TakeWidget())
```

<a id="sym-744650"></a>

## UScriptableInteractiveTool::SetOverlayWidget::__anon9cbd2c972a02

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1366 · function

```
UScriptableInteractiveTool::SetOverlayWidget::__anon9cbd2c972a02(UUserWidget* Widget, TSharedRef<SWidget> Content)
```

Лямбда AST · строки 1366–1371

```
1366 Захват лямбды — [&ViewportWidgetAPI]
1367 Возвращает SNew(ScriptableInteractiveToolLocals::SScriptableToolViewportOverlayDragContainer, Widget) [ ViewportWidgetAPI->MakeDraggableWidgetFunc(Content) ]
```

<a id="sym-744651"></a>

## UScriptableInteractiveTool::ClearOverlayWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1386 · function

```
void UScriptableInteractiveTool::ClearOverlayWidget()
```

AST · строки 1386–1395

```
1388 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
1390 Объявляет — UScriptableToolViewportWidgetAPI* ViewportWidgetAPI = ContextStore->FindContext< UScriptableToolViewportWidgetAPI>();
1391 Если (ViewportWidgetAPI)
1393   Вызывает ViewportWidgetAPI->ClearOverlayWidget()
```

<a id="sym-744652"></a>

## UScriptableInteractiveTool::SetFocusInViewport

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1397 · function

```
void UScriptableInteractiveTool::SetFocusInViewport()
```

AST · строки 1397–1406

```
1399 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
1401 Объявляет — UScriptableToolViewportFocusAPI* ViewportFocusAPI = ContextStore->FindContext< UScriptableToolViewportFocusAPI>();
1402 Если (ViewportFocusAPI)
1404   Вызывает ViewportFocusAPI->SetFocusInViewport()
```

<a id="sym-744653"></a>

## UScriptableToolsUtilityLibrary::MakeInputRayHit_Miss

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1408 · function

```
FInputRayHit UScriptableToolsUtilityLibrary::MakeInputRayHit_Miss()
```

Возвращает результат FInputRayHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1411

```
1410 Возвращает FInputRayHit()
```

<a id="sym-744654"></a>

## UScriptableToolsUtilityLibrary::MakeInputRayHit_MaxDepth

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1413 · function

```
FInputRayHit UScriptableToolsUtilityLibrary::MakeInputRayHit_MaxDepth()
```

AST · строки 1413–1416

```
1415 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-744655"></a>

## UScriptableToolsUtilityLibrary::MakeInputRayHit

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableInteractiveTool.cpp, строка 1418 · function

```
FInputRayHit UScriptableToolsUtilityLibrary::MakeInputRayHit(double HitDepth,UObject * OptionalHitObject)
```

AST · строки 1418–1423

```
1420 Объявляет — FInputRayHit Result(HitDepth);
1421 Записывает в Result.HitObject значение OptionalHitObject
1422 Возвращает Result
```

<a id="sym-744656"></a>

## UBaseScriptableToolBuilder::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 16 · function

```
bool UBaseScriptableToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Возвращает результат ToolClass.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает ToolClass.IsValid()
```

<a id="sym-744657"></a>

## UBaseScriptableToolBuilder::BuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 22 · function

```
UInteractiveTool * UBaseScriptableToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 22–32

```
24 Объявляет — UClass* UseClass = ToolClass.Get();
26 Объявляет — UObject* NewToolObj = NewObject<UScriptableInteractiveTool>(SceneState.ToolManager, UseClass);
27 Вызывает check(NewToolObj != nullptr)
28 Объявляет — UScriptableInteractiveTool* NewTool = Cast<UScriptableInteractiveTool>(NewToolObj);
29 Вызывает NewTool->SetTargetWorld(SceneState.World)
30 Вызывает check(NewTool != nullptr)
31 Возвращает NewTool
```

<a id="sym-744658"></a>

## UCustomScriptableToolBuilderContainer::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 34 · function

```
void UCustomScriptableToolBuilderContainer::Initialize(TObjectPtr<UCustomScriptableToolBuilderComponentBase> BuilderInstanceIn)
```

Выполняет присваивание BuilderInstance из BuilderInstanceIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в BuilderInstance значение BuilderInstanceIn
```

<a id="sym-744659"></a>

## UCustomScriptableToolBuilderContainer::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 39 · function

```
bool UCustomScriptableToolBuilderContainer::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 39–48

```
41 Объявляет — bool bCanBuild = Super::CanBuildTool(SceneState);
43 Объявляет — ICustomScriptableToolBuilderBaseInterface* Builder = Cast<ICustomScriptableToolBuilderBaseInterface>(BuilderInstance);
44 Записывает в bCanBuild значение bCanBuild && Builder->CanBuildTool(SceneState)
46 Возвращает bCanBuild
```

<a id="sym-744660"></a>

## UCustomScriptableToolBuilderContainer::BuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 50 · function

```
UInteractiveTool * UCustomScriptableToolBuilderContainer::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 50–58

```
52 Объявляет — UInteractiveTool* NewToolObj = UBaseScriptableToolBuilder::BuildTool(SceneState);
54 Объявляет — ICustomScriptableToolBuilderBaseInterface* Builder = Cast<ICustomScriptableToolBuilderBaseInterface>(BuilderInstance);
55 Вызывает Builder->SetupTool(SceneState, NewToolObj)
57 Возвращает NewToolObj
```

<a id="sym-744661"></a>

## UScriptableToolTargetRequirements::BuildToolTargetRequirements

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 61 · function

```
UScriptableToolTargetRequirements * UScriptableToolTargetRequirements::BuildToolTargetRequirements(TArray<UClass * > RequirementInterfaces)
```

AST · строки 61–71

```
63 Объявляет — TObjectPtr<UScriptableToolTargetRequirements> ScriptableToolRequirements = NewObject<UScriptableToolTargetRequirements>();
65 Перебор — for (UClass*& ClassPtr : RequirementInterfaces)
67   Вызывает ScriptableToolRequirements->Requirements.Add(ClassPtr)
70 Возвращает ScriptableToolRequirements
```

<a id="sym-744662"></a>

## UCustomScriptableToolBuilder::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 74 · function

```
bool UCustomScriptableToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Возвращает результат OnCanBuildTool с аргументами SceneState.SelectedActors, SceneState.SelectedComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает OnCanBuildTool(SceneState.SelectedActors, SceneState.SelectedComponents)
```

<a id="sym-744663"></a>

## UCustomScriptableToolBuilder::OnCanBuildTool_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 79 · function

```
bool UCustomScriptableToolBuilder::OnCanBuildTool_Implementation(const TArray<AActor * > & SelectedActors,const TArray<UActorComponent * > & SelectedComponents) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–82

```
81 Возвращает true
```

<a id="sym-744664"></a>

## UCustomScriptableToolBuilder::SetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 84 · function

```
void UCustomScriptableToolBuilder::SetupTool(const FToolBuilderState & SceneState,UInteractiveTool * Tool) const
```

AST · строки 84–89

```
86 Объявляет — UScriptableInteractiveTool* NewTool = Cast<UScriptableInteractiveTool>(Tool);
88 Вызывает OnSetupTool(NewTool, SceneState.SelectedActors, SceneState.SelectedComponents)
```

<a id="sym-744665"></a>

## UCustomScriptableToolBuilder::OnSetupTool_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 91 · function

```
void UCustomScriptableToolBuilder::OnSetupTool_Implementation(UScriptableInteractiveTool * Tool,const TArray<AActor * > & SelectedActors,const TArray<UActorComponent * > & SelectedComponents) const
```

AST · строки 91–94

```
92 Пустое тело функции.
```

<a id="sym-744666"></a>

## UToolTargetScriptableToolBuilder::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 97 · function

```
void UToolTargetScriptableToolBuilder::Initialize()
```

AST · строки 97–100

```
99 Записывает в Requirements значение GetToolTargetRequirements()
```

<a id="sym-744667"></a>

## UToolTargetScriptableToolBuilder::GetToolTargetRequirements_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 102 · function

```
UScriptableToolTargetRequirements * UToolTargetScriptableToolBuilder::GetToolTargetRequirements_Implementation() const
```

AST · строки 102–105

```
104 Возвращает NewObject<UScriptableToolTargetRequirements>()
```

<a id="sym-744668"></a>

## UToolTargetScriptableToolBuilder::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 107 · function

```
bool UToolTargetScriptableToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 107–111

```
109 Объявляет — int MatchingTargetCount = SceneState.TargetManager->CountSelectedAndTargetable(SceneState, Requirements->GetRequirements());
110 Возвращает MatchingTargetCount >= Requirements->MinMatchingTargets && MatchingTargetCount <= Requirements->MaxMatchingTargets
```

<a id="sym-744669"></a>

## UToolTargetScriptableToolBuilder::SetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 113 · function

```
void UToolTargetScriptableToolBuilder::SetupTool(const FToolBuilderState & SceneState,UInteractiveTool * Tool) const
```

AST · строки 113–121

```
115 Объявляет — UScriptableInteractiveTool* NewTool = Cast<UScriptableInteractiveTool>(Tool);
116 Объявляет — TArray<TObjectPtr<UToolTarget>> Targets = SceneState.TargetManager->BuildAllSelectedTargetable(SceneState, Requirements->GetRequirements());
117 Объявляет — const int NumTargets = Targets.Num();
118 Вызывает Targets.SetNum(FMath::Min(NumTargets, Requirements->MaxMatchingTargets))
119 Вызывает NewTool->SetTargets(Targets)
120 Вызывает OnSetupTool(NewTool)
```

<a id="sym-744670"></a>

## UToolTargetScriptableToolBuilder::OnSetupTool_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolBuilder.cpp, строка 123 · function

```
void UToolTargetScriptableToolBuilder::OnSetupTool_Implementation(UScriptableInteractiveTool * Tool) const
```

AST · строки 123–126

```
124 Пустое тело функции.
```

<a id="sym-744671"></a>

## FScriptableToolsFrameworkModule::StartupModule

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolsFrameworkModule.cpp, строка 8 · function

```
void FScriptableToolsFrameworkModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-744672"></a>

## FScriptableToolsFrameworkModule::ShutdownModule

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/ScriptableToolsFrameworkModule.cpp, строка 13 · function

```
void FScriptableToolsFrameworkModule::ShutdownModule()
```

AST · строки 13–17

```
14 Пустое тело функции.
```

<a id="sym-744673"></a>

## FScriptableToolGroupSet::SanitizeGroups

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Private/Tags/ScriptableToolGroupSet.cpp, строка 7 · function

```
void FScriptableToolGroupSet::SanitizeGroups()
```

AST · строки 7–12

```
9 Объявляет — FGroupSet GroupSetCopy = Groups;
10 Вызывает GroupSetCopy.Remove(nullptr)
11 Записывает в Groups значение GroupSetCopy
```

<a id="sym-744674"></a>

## UScriptableClickDragTool::TestIfCanBeginClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 50 · prototype

```
UE_API FInputRayHit UScriptableClickDragTool::TestIfCanBeginClickDrag(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 50–50

```
50 Событие UScriptableClickDragTool::TestIfCanBeginClickDrag допускает переопределение в Blueprint. Нативная точка реализации — TestIfCanBeginClickDrag_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744300)

<a id="sym-744675"></a>

## UScriptableClickDragTool::TestIfCanBeginClickDrag_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 52 · prototype

```
UE_API FInputRayHit UScriptableClickDragTool::TestIfCanBeginClickDrag_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744300)

<a id="sym-744676"></a>

## UScriptableClickDragTool::OnDragBegin

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 56 · prototype

```
UE_API void UScriptableClickDragTool::OnDragBegin(FInputDeviceRay StartPosition,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 56–56

```
56 Событие UScriptableClickDragTool::OnDragBegin допускает переопределение в Blueprint. Нативная точка реализации — OnDragBegin_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744301)

<a id="sym-744677"></a>

## UScriptableClickDragTool::OnDragBegin_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 58 · prototype

```
UE_API void UScriptableClickDragTool::OnDragBegin_Implementation(FInputDeviceRay StartPosition,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744301)

<a id="sym-744678"></a>

## UScriptableClickDragTool::OnDragUpdatePosition

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 62 · prototype

```
UE_API void UScriptableClickDragTool::OnDragUpdatePosition(FInputDeviceRay NewPosition,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 62–62

```
62 Событие UScriptableClickDragTool::OnDragUpdatePosition допускает переопределение в Blueprint. Нативная точка реализации — OnDragUpdatePosition_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744302)

<a id="sym-744679"></a>

## UScriptableClickDragTool::OnDragUpdatePosition_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 64 · prototype

```
UE_API void UScriptableClickDragTool::OnDragUpdatePosition_Implementation(FInputDeviceRay NewPosition,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744302)

<a id="sym-744680"></a>

## UScriptableClickDragTool::OnDragEnd

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 68 · prototype

```
UE_API void UScriptableClickDragTool::OnDragEnd(FInputDeviceRay EndPosition,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 68–68

```
68 Событие UScriptableClickDragTool::OnDragEnd допускает переопределение в Blueprint. Нативная точка реализации — OnDragEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744303)

<a id="sym-744681"></a>

## UScriptableClickDragTool::OnDragEnd_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 70 · prototype

```
UE_API void UScriptableClickDragTool::OnDragEnd_Implementation(FInputDeviceRay EndPosition,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744303)

<a id="sym-744682"></a>

## UScriptableClickDragTool::OnDragSequenceCancelled

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 74 · prototype

```
UE_API void UScriptableClickDragTool::OnDragSequenceCancelled()
```

Явное объявление · строки 74–74

```
74 Событие UScriptableClickDragTool::OnDragSequenceCancelled допускает переопределение в Blueprint. Нативная точка реализации — OnDragSequenceCancelled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744304)

<a id="sym-744683"></a>

## UScriptableClickDragTool::OnDragSequenceCancelled_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 76 · prototype

```
UE_API void UScriptableClickDragTool::OnDragSequenceCancelled_Implementation()
```

[Разбор связанной реализации](symbols-0745.md#sym-744304)

<a id="sym-744684"></a>

## UScriptableClickDragTool::InActiveClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 79 · prototype

```
UE_API bool UScriptableClickDragTool::InActiveClickDrag() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744299)

<a id="sym-744685"></a>

## UScriptableClickDragTool::OnHoverHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 100 · prototype

```
UE_API FInputRayHit UScriptableClickDragTool::OnHoverHitTest(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 100–100

```
100 Событие UScriptableClickDragTool::OnHoverHitTest допускает переопределение в Blueprint. Нативная точка реализации — OnHoverHitTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744310)

<a id="sym-744686"></a>

## UScriptableClickDragTool::OnHoverHitTest_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 102 · prototype

```
UE_API FInputRayHit UScriptableClickDragTool::OnHoverHitTest_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744310)

<a id="sym-744687"></a>

## UScriptableClickDragTool::OnHoverBegin

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 110 · prototype

```
UE_API void UScriptableClickDragTool::OnHoverBegin(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 110–110

```
110 Событие UScriptableClickDragTool::OnHoverBegin допускает переопределение в Blueprint. Нативная точка реализации — OnHoverBegin_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744312)

<a id="sym-744688"></a>

## UScriptableClickDragTool::OnHoverBegin_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 112 · prototype

```
UE_API void UScriptableClickDragTool::OnHoverBegin_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744312)

<a id="sym-744689"></a>

## UScriptableClickDragTool::OnHoverUpdate

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 122 · prototype

```
UE_API bool UScriptableClickDragTool::OnHoverUpdate(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 170](symbols-0745.md#sym-744315)

<a id="sym-744690"></a>

## UScriptableClickDragTool::OnHoverUpdate_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 124 · prototype

```
UE_API bool UScriptableClickDragTool::OnHoverUpdate_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744314)

<a id="sym-744691"></a>

## UScriptableClickDragTool::OnHoverEnd

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 131 · prototype

```
UE_API void UScriptableClickDragTool::OnHoverEnd(const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 131–131

```
131 Событие UScriptableClickDragTool::OnHoverEnd допускает переопределение в Blueprint. Нативная точка реализации — OnHoverEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744316)

<a id="sym-744692"></a>

## UScriptableClickDragTool::OnHoverEnd_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 133 · prototype

```
UE_API void UScriptableClickDragTool::OnHoverEnd_Implementation(const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744316)

<a id="sym-744693"></a>

## UScriptableClickDragTool::InActiveHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 136 · prototype

```
UE_API bool UScriptableClickDragTool::InActiveHover() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744318)

<a id="sym-744694"></a>

## UScriptableClickDragTool::IsShiftDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 145 · prototype

```
UE_API bool UScriptableClickDragTool::IsShiftDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744306)

Комментарий исходника

```
@return true if the Shift key is currently held down
```

<a id="sym-744695"></a>

## UScriptableClickDragTool::IsCtrlDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 149 · prototype

```
UE_API bool UScriptableClickDragTool::IsCtrlDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744307)

Комментарий исходника

```
@return true if the Ctrl key is currently held down
```

<a id="sym-744696"></a>

## UScriptableClickDragTool::IsAltDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 153 · prototype

```
UE_API bool UScriptableClickDragTool::IsAltDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744308)

Комментарий исходника

```
@return true if the Alt key is currently held down
```

<a id="sym-744697"></a>

## UScriptableClickDragTool::GetActiveModifiers

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 157 · prototype

```
UE_API FScriptableToolModifierStates UScriptableClickDragTool::GetActiveModifiers()
```

[Разбор связанной реализации](symbols-0745.md#sym-744309)

Комментарий исходника

```
@return a struct containing the current Modifier key states
```

<a id="sym-744698"></a>

## UScriptableClickDragTool::Setup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 162 · prototype

```
UE_API void UScriptableClickDragTool::Setup()
```

[Разбор связанной реализации](symbols-0745.md#sym-744293)

<a id="sym-744699"></a>

## UScriptableClickDragTool::CanBeginClickDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 179 · prototype

```
UE_API FInputRayHit UScriptableClickDragTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744294)

Комментарий исходника

```
IClickDragBehaviorTarget API
```

<a id="sym-744700"></a>

## UScriptableClickDragTool::OnClickPress

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 180 · prototype

```
UE_API void UScriptableClickDragTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744295)

<a id="sym-744701"></a>

## UScriptableClickDragTool::OnClickDrag

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 181 · prototype

```
UE_API void UScriptableClickDragTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744296)

<a id="sym-744702"></a>

## UScriptableClickDragTool::OnClickRelease

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 182 · prototype

```
UE_API void UScriptableClickDragTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744297)

<a id="sym-744703"></a>

## UScriptableClickDragTool::OnTerminateDragSequence

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 183 · prototype

```
UE_API void UScriptableClickDragTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0745.md#sym-744298)

<a id="sym-744704"></a>

## UScriptableClickDragTool::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 184 · prototype

```
UE_API void UScriptableClickDragTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744305)

<a id="sym-744705"></a>

## UScriptableClickDragTool::BeginHoverSequenceHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 187 · prototype

```
UE_API FInputRayHit UScriptableClickDragTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744311)

Комментарий исходника

```
IHoverBehaviorTarget API
```

<a id="sym-744706"></a>

## UScriptableClickDragTool::OnBeginHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 188 · prototype

```
UE_API void UScriptableClickDragTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744313)

<a id="sym-744707"></a>

## UScriptableClickDragTool::OnUpdateHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 189 · prototype

```
UE_API bool UScriptableClickDragTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744315)

<a id="sym-744708"></a>

## UScriptableClickDragTool::OnEndHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableClickDragTool.h, строка 190 · prototype

```
UE_API void UScriptableClickDragTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0745.md#sym-744317)

<a id="sym-744709"></a>

## UScriptableModularBehaviorTool::AddSingleClickBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 52 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddSingleClickBehavior(const FTestIfHitByClickDelegate IfHitByClick,const FOnHitByClickDelegate OnHitByClick,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority=100,EScriptableToolMouseButton MouseButton=EScriptableToolMouseButton::LeftButton,bool bHitTestOnRelease=true)
```

[Разбор связанной реализации](symbols-0745.md#sym-744319)

Комментарий исходника

```
Implements a standard "button-click"-style input behavior
  The state machine works as follows:
   1) on input-device-button-press, hit-test the target. If hit, begin capture
   2) on input-device-button-release, hit-test the target. If hit, call OnHitByClick(). If not hit, ignore click.
   
  The second hit-test is required to allow the click to be "cancelled" by moving away
  from the target. This is standard GUI behavior. You can disable this second hit test
  using the HitTestOnRelease property. This is strongly discouraged.

@param IfHitByClick Test if hit by a click
@param OnHitByClick Notify that click occurred
@param CaptureCheck Only enable capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture. Lower values, including negative, have higher priority.
@param MouseButton Determines which mouse button the behavior captures on
```

<a id="sym-744710"></a>

## UScriptableModularBehaviorTool::AddDoubleClickBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 78 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddDoubleClickBehavior(const FTestIfHitByClickDelegate IfHitByClick,const FOnHitByClickDelegate OnHitByClick,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority=100,EScriptableToolMouseButton MouseButton=EScriptableToolMouseButton::LeftButton,bool bHitTestOnRelease=true)
```

[Разбор связанной реализации](symbols-0745.md#sym-744320)

Комментарий исходника

```
Implements a standard "button-click"-style input behavior
  The state machine works as follows:
   1) on input-device-button-press, hit-test the target. If hit, begin capture
   2) on input-device-button-release, hit-test the target. If hit, call OnHitByClick(). If not hit, ignore click.
   
  The second hit-test is required to allow the click to be "cancelled" by moving away
  from the target. This is standard GUI behavior. You can disable this second hit test
  using the HitTestOnRelease property. This is strongly discouraged.

@param IfHitByClick Test if hit by a click
@param OnHitByClick Notify that double click occurred
@param CaptureCheck Only enable capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture. Lower values, including negative, have higher priority.
@param MouseButton Determines which mouse button the behavior captures on
```

<a id="sym-744711"></a>

## UScriptableModularBehaviorTool::AddClickDragBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 107 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddClickDragBehavior(const FTestCanBeginClickDragSequenceDelegate CanBeginClickDragSequence,const FOnClickPressDelegate OnClickPress,const FOnClickDragDelegate OnClickDrag,const FOnClickReleaseDelegate OnClickRelease,const FOnTerminateDragSequenceDelegate OnTerminateDragSequence,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority=100,EScriptableToolMouseButton MouseButton=EScriptableToolMouseButton::LeftButton,bool bUpdateModifiersDuringDrag=false)
```

[Разбор связанной реализации](symbols-0745.md#sym-744321)

Комментарий исходника

```
Implements a standard "button-click-drag"-style input behavior.
 
  The state machine works as follows:
     1) on input-device-button-press, call CanBeginClickDragSequence to determine if capture should begin
     2) on input-device-move, call OnClickDrag
     3) on input-device-button-release, call OnClickRelease
   
  If a ForceEndCapture occurs we call OnTerminateDragSequence   

  @param CanBeginClickDragSequence Test if target can begin click-drag interaction at this point
@param OnClickPress Notify Target that click press occurred
@param OnClickDrag Notify Target that input position has changed
@param OnClickRelease Notify Target that click release occurred
@param OnTerminateDragSequence Notify Target that click-drag sequence has been explicitly terminated (eg by escape key)
@param CaptureCheck Only enable capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture. Lower values, including negative, have higher priority.
@param MouseButton Determines which mouse button the behavior captures on
```

<a id="sym-744712"></a>

## UScriptableModularBehaviorTool::AddSingleClickOrDragBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 145 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddSingleClickOrDragBehavior(FTestIfHitByClickDelegate IfHitByClick,FOnHitByClickDelegate OnHitByClick,FTestCanBeginClickDragSequenceDelegate CanBeginClickDragSequence,FOnClickPressDelegate OnClickPress,FOnClickDragDelegate OnClickDrag,FOnClickReleaseDelegate OnClickRelease,FOnTerminateDragSequenceDelegate OnTerminateDragSequence,FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority=100,EScriptableToolMouseButton MouseButton=EScriptableToolMouseButton::LeftButton,bool bBeginDragIfClickTargetNotHit=true,float ClickDistanceThreshold=5.0)
```

[Разбор связанной реализации](symbols-0745.md#sym-744322)

Комментарий исходника

```
SingleClickOrDragBehavior is a combination of a SingleClickBehavior and ClickDragBehavior,
  and allows for the common UI interaction where a click-and-release does one action, but if the mouse 
  is moved, then a drag interaction is started. For example click-to-select is often combined with
  a drag-marquee-rectangle in this way. This can be directly implemented with a ClickDragBehavior but
  requires the client to (eg) detect movement thresholds, etc. This class encapsulates all that state/logic.

  The ClickDistanceThreshold parameter determines how far the mouse must move (in whatever device units are in use)
  to switch from a click to drag interaction

  The bBeginDragIfClickTargetNotHit parameter determines if the drag interaction will be immediately initiated 
  if the initial 'click' mouse-down does not hit a valid clickable target. Defaults to true. 

@param IfHitByClick Test if hit by a click
@param OnHitByClick Notify that click occurred
  @param CanBeginClickDragSequence Test if target can begin click-drag interaction at this point
@param OnClickPress Notify Target that click press occurred
@param OnClickDrag Notify Target that input position has changed
@param OnClickRelease Notify Target that click release occurred
@param OnTerminateDragSequence Notify Target that click-drag sequence has been explicitly terminated (eg by escape key)
@param CaptureCheck Only enable capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture
@param MouseButton Determines which mouse button the behavior captures on
```

<a id="sym-744713"></a>

## UScriptableModularBehaviorTool::AddMouseWheelBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 172 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddMouseWheelBehavior(FTestShouldRespondToMouseWheelDelegate TestShouldRespondToMouseWheel,FOnMouseWheelScrollUpDelegate OnMouseWheelScrollUp,FOnMouseWheelScrollDownDelegate OnMouseWheelScrollDown,FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority=100)
```

[Разбор связанной реализации](symbols-0745.md#sym-744323)

Комментарий исходника

```
AddMouseWheelBehavior will run the event "OnMouseWheelScrollUp" and "OnMouseWheelScrollDown" each time the mouse wheel is rotated.
It is up to the user to record these in variables or otherwise react to these events.

@param TestShouldRespondToMouseWheel The result's bHit property determines whether the mouse wheel action will be captured. (Perhaps the mouse wheel only does something when mousing over some part of a mesh)
@param OnMouseWheelScrollUp CurrentPos device position/ray at point where mouse wheel is engaged
@param OnMouseWheelScrollDown CurrentPos device position/ray at point where mouse wheel is engaged
@param CaptureCheck Only enable capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture. Lower values, including negative, have higher priority.
```

<a id="sym-744714"></a>

## UScriptableModularBehaviorTool::AddMultiClickSequenceBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 207 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddMultiClickSequenceBehavior(FOnBeginSequencePreviewDelegate OnBeginSequencePreview,FCanBeginClickSequenceDelegate CanBeginClickSequence,FOnBeginClickSequenceDelegate OnBeginClickSequence,FOnNextSequencePreviewDelegate OnNextSequencePreview,FOnNextSequenceClickDelegate OnNextSequenceClick,FOnTerminateClickSequenceDelegate OnTerminateClickSequence,FRequestAbortClickSequenceDelegate RequestAbortClickSequence,FMouseBehaviorModiferCheckDelegate CaptureCheck,const FMouseBehaviorModiferCheckDelegate HoverCaptureCheck,int CapturePriority=100,EScriptableToolMouseButton MouseButton=EScriptableToolMouseButton::LeftButton)
```

[Разбор связанной реализации](symbols-0745.md#sym-744324)

Комментарий исходника

```
MultiClickSequenceBehavior implements a generic multi-click-sequence input behavior.
  For example this behavior could be used to implement a multi-click polygon-drawing interaction.

  The internal state machine works as follows:
    1) on input-device-button-press, check if target wants to begin sequence. If so, begin capture.
    2) on button *release*, check if target wants to continue or terminate sequence
        a) if terminate, release capture
        b) if continue, do nothing (capture continues between presses)

  The target will receive "preview" notifications (basically hover) during updates where there is
  not a release. This can be used to (eg) update a rubber-band selection end point

@param OnBeginSequencePreview Notify Target device position has changed but a click sequence hasn't begun yet (eg for interactive previews)
@param CanBeginClickSequence Test if target would like to begin sequence based on this click. Gets checked both on mouse down and mouse up.
@param OnBeginClickSequence Notify Target about the first click in the sequence.
@param OnNextSequencePreview Notify Target device position has changed but a click hasn't occurred yet (eg for interactive previews)
@param OnNextSequenceClick  Notify Target about next click in sqeuence, returns false to terminate sequence
@param OnTerminateClickSequence Notify Target that click sequence has been explicitly terminated (eg by escape key, cancel tool, etc).
@param RequestAbortClickSequence Target overrides this and returns true if it wants to abort click sequence, checked every update
@param CaptureCheck Only enable capture if returns true
  @param HoverCaptureCheck  Only enable hover capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture
@param MouseButton Determines which mouse button the behavior captures on
```

<a id="sym-744715"></a>

## UScriptableModularBehaviorTool::AddMouseHoverBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 234 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddMouseHoverBehavior(FBeginHoverSequenceHitTestDelegate BeginHoverSequenceHitTest,FOnBeginHoverDelegate OnBeginHover,FOnUpdateHoverDelegate OnUpdateHover,FOnEndHoverDelegate OnEndHover,const FMouseBehaviorModiferCheckDelegate HoverCaptureCheck,int CapturePriority=100)
```

[Разбор связанной реализации](symbols-0745.md#sym-744325)

Комментарий исходника

```
AddMouseHoverBehavior implements a generic mouse hover behavior.
  For example, this can be used to change the "mode" of the current tool depending on what actor (if any) the mouse is hovering over.

@param BeginHoverSequenceHitTest  Do hover hit-test. If this returns False, no further events below are executed.
@param OnBeginHover Initialize hover sequence at given position
@param OnUpdateHover Update active hover sequence with new input position
@param OnEndHover Terminate active hover sequence
  @param HoverCaptureCheck  Only enable hover capture if returns true
@param CapturePriority The priority is used to resolve situations where multiple behaviors want the same capture. Lower values, including negative, have higher priority.
```

<a id="sym-744716"></a>

## UScriptableModularBehaviorTool::AddSingleKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 261 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddSingleKeyInputBehavior(FOnKeyStateToggleDelegate OnKeyPressed,FOnKeyStateToggleDelegate OnKeyReleased,FOnForceEndCaptureDelegate_ScriptableTools OnForceEndCaptureFuncIn,FKey Key,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority)
```

[Разбор связанной реализации](symbols-0745.md#sym-744326)

<a id="sym-744717"></a>

## UScriptableModularBehaviorTool::AddSingleKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 271 · function

```
void UScriptableModularBehaviorTool::AddSingleKeyInputBehavior(FOnKeyStateToggleDelegate OnKeyPressed,FOnKeyStateToggleDelegate OnKeyReleased,FKey Key,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority)
```

AST · строки 271–279

```
278 Вызывает AddSingleKeyInputBehavior(OnKeyPressed, OnKeyReleased, FOnForceEndCaptureDelegate_ScriptableTools(), Key, CaptureCheck, CapturePriority)
```

<a id="sym-744718"></a>

## UScriptableModularBehaviorTool::AddMultiKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 296 · prototype

```
UE_API void UScriptableModularBehaviorTool::AddMultiKeyInputBehavior(FOnKeyStateToggleDelegate OnKeyPressed,FOnKeyStateToggleDelegate OnKeyReleased,FOnForceEndCaptureDelegate_ScriptableTools OnForceEndCaptureFuncIn,TArray<FKey> Keys,bool bRequireAllKeys,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority)
```

[Разбор связанной реализации](symbols-0745.md#sym-744327)

<a id="sym-744719"></a>

## UScriptableModularBehaviorTool::AddMultiKeyInputBehavior

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 307 · function

```
void UScriptableModularBehaviorTool::AddMultiKeyInputBehavior(FOnKeyStateToggleDelegate OnKeyPressed,FOnKeyStateToggleDelegate OnKeyReleased,TArray<FKey> Keys,bool bRequireAllKeys,const FMouseBehaviorModiferCheckDelegate CaptureCheck,int CapturePriority)
```

AST · строки 307–316

```
315 Вызывает AddMultiKeyInputBehavior(OnKeyPressed, OnKeyReleased, FOnForceEndCaptureDelegate_ScriptableTools(), Keys, bRequireAllKeys, CaptureCheck, CapturePriority)
```

<a id="sym-744720"></a>

## UScriptableModularBehaviorTool::IsShiftDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 354 · prototype

```
UE_API bool UScriptableModularBehaviorTool::IsShiftDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744329)

Комментарий исходника

```
@return true if the Shift key is currently held down
```

<a id="sym-744721"></a>

## UScriptableModularBehaviorTool::IsCtrlDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 358 · prototype

```
UE_API bool UScriptableModularBehaviorTool::IsCtrlDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744330)

Комментарий исходника

```
@return true if the Ctrl key is currently held down
```

<a id="sym-744722"></a>

## UScriptableModularBehaviorTool::IsAltDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 362 · prototype

```
UE_API bool UScriptableModularBehaviorTool::IsAltDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744331)

Комментарий исходника

```
@return true if the Alt key is currently held down
```

<a id="sym-744723"></a>

## UScriptableModularBehaviorTool::GetActiveModifiers

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 366 · prototype

```
UE_API FScriptableToolModifierStates UScriptableModularBehaviorTool::GetActiveModifiers()
```

[Разбор связанной реализации](symbols-0745.md#sym-744332)

Комментарий исходника

```
@return a struct containing the current Modifier key states
```

<a id="sym-744724"></a>

## UScriptableModularBehaviorTool::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableModularBehaviorTool.h, строка 368 · prototype

```
UE_API void UScriptableModularBehaviorTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744328)

<a id="sym-744725"></a>

## UScriptableSingleClickTool::TestIfHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 59 · prototype

```
UE_API FInputRayHit UScriptableSingleClickTool::TestIfHitByClick(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 59–59

```
59 Событие UScriptableSingleClickTool::TestIfHitByClick допускает переопределение в Blueprint. Нативная точка реализации — TestIfHitByClick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744339)

<a id="sym-744726"></a>

## UScriptableSingleClickTool::TestIfHitByClick_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 61 · prototype

```
UE_API FInputRayHit UScriptableSingleClickTool::TestIfHitByClick_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744339)

<a id="sym-744727"></a>

## UScriptableSingleClickTool::OnHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 70 · prototype

```
UE_API void UScriptableSingleClickTool::OnHitByClick(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 70–70

```
70 Событие UScriptableSingleClickTool::OnHitByClick допускает переопределение в Blueprint. Нативная точка реализации — OnHitByClick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744341)

<a id="sym-744728"></a>

## UScriptableSingleClickTool::OnHitByClick_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 72 · prototype

```
UE_API void UScriptableSingleClickTool::OnHitByClick_Implementation(FInputDeviceRay ClickPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744341)

<a id="sym-744729"></a>

## UScriptableSingleClickTool::OnHoverHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 94 · prototype

```
UE_API FInputRayHit UScriptableSingleClickTool::OnHoverHitTest(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 94–94

```
94 Событие UScriptableSingleClickTool::OnHoverHitTest допускает переопределение в Blueprint. Нативная точка реализации — OnHoverHitTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744343)

<a id="sym-744730"></a>

## UScriptableSingleClickTool::OnHoverHitTest_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 96 · prototype

```
UE_API FInputRayHit UScriptableSingleClickTool::OnHoverHitTest_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744343)

<a id="sym-744731"></a>

## UScriptableSingleClickTool::OnHoverBegin

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 104 · prototype

```
UE_API void UScriptableSingleClickTool::OnHoverBegin(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 104–104

```
104 Событие UScriptableSingleClickTool::OnHoverBegin допускает переопределение в Blueprint. Нативная точка реализации — OnHoverBegin_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744345)

<a id="sym-744732"></a>

## UScriptableSingleClickTool::OnHoverBegin_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 106 · prototype

```
UE_API void UScriptableSingleClickTool::OnHoverBegin_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744345)

<a id="sym-744733"></a>

## UScriptableSingleClickTool::OnHoverUpdate

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 116 · prototype

```
UE_API bool UScriptableSingleClickTool::OnHoverUpdate(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 129](symbols-0745.md#sym-744348)

<a id="sym-744734"></a>

## UScriptableSingleClickTool::OnHoverUpdate_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 118 · prototype

```
UE_API bool UScriptableSingleClickTool::OnHoverUpdate_Implementation(FInputDeviceRay HoverPos,const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744347)

<a id="sym-744735"></a>

## UScriptableSingleClickTool::OnHoverEnd

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 125 · prototype

```
UE_API void UScriptableSingleClickTool::OnHoverEnd(const FScriptableToolModifierStates & Modifiers)
```

Явное объявление · строки 125–125

```
125 Событие UScriptableSingleClickTool::OnHoverEnd допускает переопределение в Blueprint. Нативная точка реализации — OnHoverEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744349)

<a id="sym-744736"></a>

## UScriptableSingleClickTool::OnHoverEnd_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 127 · prototype

```
UE_API void UScriptableSingleClickTool::OnHoverEnd_Implementation(const FScriptableToolModifierStates & Modifiers)
```

[Разбор связанной реализации](symbols-0745.md#sym-744349)

<a id="sym-744737"></a>

## UScriptableSingleClickTool::InActiveHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 130 · prototype

```
UE_API bool UScriptableSingleClickTool::InActiveHover() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744351)

<a id="sym-744738"></a>

## UScriptableSingleClickTool::IsShiftDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 139 · prototype

```
UE_API bool UScriptableSingleClickTool::IsShiftDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744335)

Комментарий исходника

```
@return true if the Shift key is currently held down
```

<a id="sym-744739"></a>

## UScriptableSingleClickTool::IsCtrlDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 143 · prototype

```
UE_API bool UScriptableSingleClickTool::IsCtrlDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744336)

Комментарий исходника

```
@return true if the Ctrl key is currently held down
```

<a id="sym-744740"></a>

## UScriptableSingleClickTool::IsAltDown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 147 · prototype

```
UE_API bool UScriptableSingleClickTool::IsAltDown() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744337)

Комментарий исходника

```
@return true if the Alt key is currently held down
```

<a id="sym-744741"></a>

## UScriptableSingleClickTool::GetActiveModifiers

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 151 · prototype

```
UE_API FScriptableToolModifierStates UScriptableSingleClickTool::GetActiveModifiers()
```

[Разбор связанной реализации](symbols-0745.md#sym-744338)

Комментарий исходника

```
@return a struct containing the current Modifier key states
```

<a id="sym-744742"></a>

## UScriptableSingleClickTool::Setup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 156 · prototype

```
UE_API void UScriptableSingleClickTool::Setup()
```

[Разбор связанной реализации](symbols-0745.md#sym-744333)

<a id="sym-744743"></a>

## UScriptableSingleClickTool::IsHitByClick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 171 · prototype

```
UE_API FInputRayHit UScriptableSingleClickTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744340)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-744744"></a>

## UScriptableSingleClickTool::OnClicked

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 172 · prototype

```
UE_API void UScriptableSingleClickTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744342)

<a id="sym-744745"></a>

## UScriptableSingleClickTool::OnUpdateModifierState

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 173 · prototype

```
UE_API void UScriptableSingleClickTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744334)

<a id="sym-744746"></a>

## UScriptableSingleClickTool::BeginHoverSequenceHitTest

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 176 · prototype

```
UE_API FInputRayHit UScriptableSingleClickTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744344)

Комментарий исходника

```
IHoverBehaviorTarget API
```

<a id="sym-744747"></a>

## UScriptableSingleClickTool::OnBeginHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 177 · prototype

```
UE_API void UScriptableSingleClickTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744346)

<a id="sym-744748"></a>

## UScriptableSingleClickTool::OnUpdateHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 178 · prototype

```
UE_API bool UScriptableSingleClickTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744348)

<a id="sym-744749"></a>

## UScriptableSingleClickTool::OnEndHover

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/BaseTools/ScriptableSingleClickTool.h, строка 179 · prototype

```
UE_API void UScriptableSingleClickTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0745.md#sym-744350)

<a id="sym-744750"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 18 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FMouseBehaviorModiferCheckDelegate,const FInputDeviceState &,InputDeviceState)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMouseBehaviorModiferCheckDelegate,const FInputDeviceState &,InputDeviceState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-744751"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 20 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(FInputRayHit,FTestIfHitByClickDelegate,FInputDeviceRay,ClickPos,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputRayHit,FTestIfHitByClickDelegate,FInputDeviceRay,ClickPos,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744752"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 21 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnHitByClickDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHitByClickDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744753"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 23 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams(FInputRayHit,FTestCanBeginClickDragSequenceDelegate,FInputDeviceRay,PressPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputRayHit,FTestCanBeginClickDragSequenceDelegate,FInputDeviceRay,PressPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:73  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744754"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 24 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnClickPressDelegate,FInputDeviceRay,PressPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClickPressDelegate,FInputDeviceRay,PressPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744755"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 25 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnClickDragDelegate,FInputDeviceRay,DragPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClickDragDelegate,FInputDeviceRay,DragPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744756"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 26 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnClickReleaseDelegate,FInputDeviceRay,ReleasePos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClickReleaseDelegate,FInputDeviceRay,ReleasePos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744757"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 27 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnTerminateDragSequenceDelegate,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTerminateDragSequenceDelegate,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744758"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 29 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(FInputRayHit,FTestShouldRespondToMouseWheelDelegate,FInputDeviceRay,CurrentPos)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputRayHit,FTestShouldRespondToMouseWheelDelegate,FInputDeviceRay,CurrentPos). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-744759"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 30 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnMouseWheelScrollUpDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMouseWheelScrollUpDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744760"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 31 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnMouseWheelScrollDownDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMouseWheelScrollDownDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744761"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 33 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnBeginSequencePreviewDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginSequencePreviewDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744762"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 34 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FCanBeginClickSequenceDelegate,FInputDeviceRay,ClickPos,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanBeginClickSequenceDelegate,FInputDeviceRay,ClickPos,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744763"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 35 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnBeginClickSequenceDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginClickSequenceDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744764"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 36 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FOnNextSequencePreviewDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNextSequencePreviewDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744765"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 37 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_ThreeParams(bool,FOnNextSequenceClickDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNextSequenceClickDelegate,FInputDeviceRay,ClickPos,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:73  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744766"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 38 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnTerminateClickSequenceDelegate,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTerminateClickSequenceDelegate,FScriptableToolModifierStates,Modifiers,EScriptableToolMouseButton,MouseButton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744767"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 39 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal(bool,FRequestAbortClickSequenceDelegate)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRequestAbortClickSequenceDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-744768"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 41 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(FInputRayHit,FBeginHoverSequenceHitTestDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputRayHit,FBeginHoverSequenceHitTestDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744769"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 42 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnBeginHoverDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginHoverDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744770"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 43 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FOnUpdateHoverDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUpdateHoverDelegate,FInputDeviceRay,CurrentPos,FScriptableToolModifierStates,Modifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744771"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 44 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnEndHoverDelegate)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEndHoverDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-744772"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 46 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnKeyStateToggleDelegate,FKey,Key,FScriptableToolModifierStates,Modifiers)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnKeyStateToggleDelegate,FKey,Key,FScriptableToolModifierStates,Modifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744773"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Behaviors/ScriptableToolBehaviorDelegates.h, строка 47 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnForceEndCaptureDelegate_ScriptableTools)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnForceEndCaptureDelegate_ScriptableTools). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-744774"></a>

## UScriptableToolLine::SetLineID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 22 · prototype

```
UE_API void UScriptableToolLine::SetLineID(int32 LineIDIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744482)

<a id="sym-744775"></a>

## UScriptableToolLine::GetLineID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 23 · prototype

```
UE_API int32 UScriptableToolLine::GetLineID() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744483)

<a id="sym-744776"></a>

## UScriptableToolLine::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 25 · prototype

```
UE_API bool UScriptableToolLine::IsDirty() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744484)

<a id="sym-744777"></a>

## UScriptableToolLine::GenerateLineDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 26 · prototype

```
UE_API FRenderableLine UScriptableToolLine::GenerateLineDescription()
```

[Разбор связанной реализации](symbols-0745.md#sym-744485)

<a id="sym-744778"></a>

## UScriptableToolLine::SetLineStart

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 33 · prototype

```
UE_API void UScriptableToolLine::SetLineStart(FVector Start)
```

[Разбор связанной реализации](symbols-0745.md#sym-744486)

Комментарий исходника

```
Set the starting position of the line
@param Start The position in space of the start of the line
```

<a id="sym-744779"></a>

## UScriptableToolLine::SetLineEnd

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 40 · prototype

```
UE_API void UScriptableToolLine::SetLineEnd(FVector End)
```

[Разбор связанной реализации](symbols-0745.md#sym-744487)

Комментарий исходника

```
Set the ending position of the line
@param End The position in space of the end of the line
```

<a id="sym-744780"></a>

## UScriptableToolLine::SetLineEndPoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 48 · prototype

```
UE_API void UScriptableToolLine::SetLineEndPoints(FVector Start,FVector End)
```

[Разбор связанной реализации](symbols-0745.md#sym-744488)

Комментарий исходника

```
Set the starting and ending positions of the line
@param Start The position in space of the start of the line
@param End The position in space of the end of the line
```

<a id="sym-744781"></a>

## UScriptableToolLine::SetLineColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 55 · prototype

```
UE_API void UScriptableToolLine::SetLineColor(FColor Color)
```

[Разбор связанной реализации](symbols-0745.md#sym-744489)

Комментарий исходника

```
Set the line's color
@param Color The color the line should be rendered as
```

<a id="sym-744782"></a>

## UScriptableToolLine::SetLineThickness

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 62 · prototype

```
UE_API void UScriptableToolLine::SetLineThickness(float Thickness)
```

[Разбор связанной реализации](symbols-0745.md#sym-744490)

Комментарий исходника

```
Set the line's thickness
@param Thickness The visual thickness in pixels the line should be rendered as
```

<a id="sym-744783"></a>

## UScriptableToolLine::SetLineDepthBias

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLine.h, строка 71 · prototype

```
UE_API void UScriptableToolLine::SetLineDepthBias(float DepthBias)
```

[Разбор связанной реализации](symbols-0745.md#sym-744491)

Комментарий исходника

```
Set the line's depth bias. The depth bias controls small micro adjustments in effective
displacement towards or away from the camera, to prevent the line from causing clipping
or z-fighting with other objects in the scene it's overlaid directly on top of.
@param DepthBias The depth bias adjustment for the line
```

<a id="sym-744784"></a>

## UScriptableToolLineSet::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 23 · prototype

```
UE_API void UScriptableToolLineSet::Initialize(TObjectPtr<UPreviewGeometry> PreviewGeometry)
```

[Разбор связанной реализации](symbols-0745.md#sym-744492)

<a id="sym-744785"></a>

## UScriptableToolLineSet::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 25 · prototype

```
UE_API void UScriptableToolLineSet::OnTick()
```

[Разбор связанной реализации](symbols-0745.md#sym-744493)

<a id="sym-744786"></a>

## UScriptableToolLineSet::AddLine

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 33 · prototype

```
UE_API UScriptableToolLine * UScriptableToolLineSet::AddLine()
```

[Разбор связанной реализации](symbols-0745.md#sym-744494)

Комментарий исходника

```
Create and return a new line object. Users should save a reference to this object for future updates or removal from the set.
@return The new line object added to the set.
```

<a id="sym-744787"></a>

## UScriptableToolLineSet::RemoveLine

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 40 · prototype

```
UE_API void UScriptableToolLineSet::RemoveLine(UScriptableToolLine * Line)
```

[Разбор связанной реализации](symbols-0745.md#sym-744495)

Комментарий исходника

```
Remove a specific line object from the set, removing it fromt the scene.
@param Line A reference to a line to be removed from the set.
```

<a id="sym-744788"></a>

## UScriptableToolLineSet::RemoveAllLines

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 47 · prototype

```
UE_API void UScriptableToolLineSet::RemoveAllLines()
```

[Разбор связанной реализации](symbols-0745.md#sym-744496)

Комментарий исходника

```
Remove all current lines in the set.
```

<a id="sym-744789"></a>

## UScriptableToolLineSet::SetAllLinesColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 53 · prototype

```
UE_API void UScriptableToolLineSet::SetAllLinesColor(FColor Color)
```

[Разбор связанной реализации](symbols-0745.md#sym-744497)

Комментарий исходника

```
Set the color of all lines in the set simultaneously.
```

<a id="sym-744790"></a>

## UScriptableToolLineSet::SetAllLinesThickness

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolLineSet.h, строка 59 · prototype

```
UE_API void UScriptableToolLineSet::SetAllLinesThickness(float Thickness)
```

[Разбор связанной реализации](symbols-0745.md#sym-744498)

Комментарий исходника

```
Set the thickness of all lines in the set simultaneously.
```

<a id="sym-744791"></a>

## UScriptableToolPoint::SetPointID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 22 · prototype

```
UE_API void UScriptableToolPoint::SetPointID(int32 PointIDIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744499)

<a id="sym-744792"></a>

## UScriptableToolPoint::GetPointID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 23 · prototype

```
UE_API int32 UScriptableToolPoint::GetPointID() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744500)

<a id="sym-744793"></a>

## UScriptableToolPoint::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 25 · prototype

```
UE_API bool UScriptableToolPoint::IsDirty() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744501)

<a id="sym-744794"></a>

## UScriptableToolPoint::GeneratePointDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 26 · prototype

```
UE_API FRenderablePoint UScriptableToolPoint::GeneratePointDescription()
```

[Разбор связанной реализации](symbols-0745.md#sym-744502)

<a id="sym-744795"></a>

## UScriptableToolPoint::SetPointPosition

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 33 · prototype

```
UE_API void UScriptableToolPoint::SetPointPosition(FVector Position)
```

[Разбор связанной реализации](symbols-0745.md#sym-744503)

Комментарий исходника

```
Set the position of the point
@param Position The position in space of the point
```

<a id="sym-744796"></a>

## UScriptableToolPoint::SetPointColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 40 · prototype

```
UE_API void UScriptableToolPoint::SetPointColor(FColor Color)
```

[Разбор связанной реализации](symbols-0745.md#sym-744504)

Комментарий исходника

```
Set the point's color
@param Color The color the point should be rendered as
```

<a id="sym-744797"></a>

## UScriptableToolPoint::SetPointSize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 47 · prototype

```
UE_API void UScriptableToolPoint::SetPointSize(float Thickness)
```

[Разбор связанной реализации](symbols-0745.md#sym-744505)

Комментарий исходника

```
Set the point's size
@param Size The visual size in pixels the point should be rendered as
```

<a id="sym-744798"></a>

## UScriptableToolPoint::SetPointDepthBias

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPoint.h, строка 56 · prototype

```
UE_API void UScriptableToolPoint::SetPointDepthBias(float DepthBias)
```

[Разбор связанной реализации](symbols-0745.md#sym-744506)

Комментарий исходника

```
Set the point's depth bias. The depth bias controls small micro adjustments in effective
displacement towards or away from the camera, to prevent the point from causing clipping
or z-fighting with other objects in the scene it's overlaid directly on top of.
@param DepthBias The depth bias adjustment for the point
```

<a id="sym-744799"></a>

## UScriptableToolPointSet::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 23 · prototype

```
UE_API void UScriptableToolPointSet::Initialize(TObjectPtr<UPreviewGeometry> PreviewGeometry)
```

[Разбор связанной реализации](symbols-0745.md#sym-744507)

<a id="sym-744800"></a>

## UScriptableToolPointSet::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 25 · prototype

```
UE_API void UScriptableToolPointSet::OnTick()
```

[Разбор связанной реализации](symbols-0745.md#sym-744508)

<a id="sym-744801"></a>

## UScriptableToolPointSet::AddPoint

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 32 · prototype

```
UE_API UScriptableToolPoint * UScriptableToolPointSet::AddPoint()
```

[Разбор связанной реализации](symbols-0745.md#sym-744509)

Комментарий исходника

```
Create and return a new point object. Users should save a reference to this object for future updates or removal from the set.
@return The new point object added to the set.
```

<a id="sym-744802"></a>

## UScriptableToolPointSet::RemovePoint

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 40 · prototype

```
UE_API void UScriptableToolPointSet::RemovePoint(UScriptableToolPoint * Point)
```

[Разбор связанной реализации](symbols-0745.md#sym-744510)

Комментарий исходника

```
Remove a specific point object from the set, removing it from the scene.
@param Point A reference to a point to be removed from the set.
```

<a id="sym-744803"></a>

## UScriptableToolPointSet::RemoveAllPoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 46 · prototype

```
UE_API void UScriptableToolPointSet::RemoveAllPoints()
```

[Разбор связанной реализации](symbols-0745.md#sym-744511)

Комментарий исходника

```
Remove all current points in the set.
```

<a id="sym-744804"></a>

## UScriptableToolPointSet::SetAllPointsColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 52 · prototype

```
UE_API void UScriptableToolPointSet::SetAllPointsColor(FColor Color)
```

[Разбор связанной реализации](symbols-0745.md#sym-744512)

Комментарий исходника

```
Set the color of all points in the set simultaneously.
```

<a id="sym-744805"></a>

## UScriptableToolPointSet::SetAllPointsSize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolPointSet.h, строка 58 · prototype

```
UE_API void UScriptableToolPointSet::SetAllPointsSize(float Size)
```

[Разбор связанной реализации](symbols-0745.md#sym-744513)

Комментарий исходника

```
Set the size of all points in the set simultaneously.
```

<a id="sym-744806"></a>

## UScriptableToolTriangle::UScriptableToolTriangle

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 22 · prototype

```
UE_API UScriptableToolTriangle::UScriptableToolTriangle()
```

[Разбор связанной реализации](symbols-0745.md#sym-744514)

<a id="sym-744807"></a>

## UScriptableToolTriangle::SetTriangleID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 24 · prototype

```
UE_API void UScriptableToolTriangle::SetTriangleID(int32 TriangleIDIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744515)

<a id="sym-744808"></a>

## UScriptableToolTriangle::GetTriangleID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 25 · prototype

```
UE_API int32 UScriptableToolTriangle::GetTriangleID() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744516)

<a id="sym-744809"></a>

## UScriptableToolTriangle::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 27 · prototype

```
UE_API bool UScriptableToolTriangle::IsDirty() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744517)

<a id="sym-744810"></a>

## UScriptableToolTriangle::GenerateTriangleDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 28 · prototype

```
UE_API FRenderableTriangle UScriptableToolTriangle::GenerateTriangleDescription()
```

[Разбор связанной реализации](symbols-0745.md#sym-744518)

<a id="sym-744811"></a>

## UScriptableToolTriangle::SetTriangleMaterial

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 36 · prototype

```
UE_API void UScriptableToolTriangle::SetTriangleMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0745.md#sym-744519)

Комментарий исходника

```
Set the material of the triangle

@param Material The new material that should be assigned to the triangle
```

<a id="sym-744812"></a>

## UScriptableToolTriangle::SetTrianglePoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 46 · prototype

```
UE_API void UScriptableToolTriangle::SetTrianglePoints(FVector A,FVector B,FVector C)
```

[Разбор связанной реализации](symbols-0745.md#sym-744520)

Комментарий исходника

```
Set the points of the triangle

@param A The position of the first corner of the triangle
@param B The position of the second corner of the triangle
@param C The position of the third corner of the triangle
```

<a id="sym-744813"></a>

## UScriptableToolTriangle::SetTriangleUVs

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 56 · prototype

```
UE_API void UScriptableToolTriangle::SetTriangleUVs(FVector2D A,FVector2D B,FVector2D C)
```

[Разбор связанной реализации](symbols-0745.md#sym-744521)

Комментарий исходника

```
Set the UV coordinates of the triangle

@param A The UV coordinate of the first corner of the triangle
@param B The UV coordinate of the second corner of the triangle
@param C The UV coordinate of the third corner of the triangle
```

<a id="sym-744814"></a>

## UScriptableToolTriangle::SetTriangleNormals

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 66 · prototype

```
UE_API void UScriptableToolTriangle::SetTriangleNormals(FVector A,FVector B,FVector C)
```

[Разбор связанной реализации](symbols-0745.md#sym-744522)

Комментарий исходника

```
Set the normal values of the triangle

@param A The normal of the first corner of the triangle
@param B The normal of the second corner of the triangle
@param C The normal of the third corner of the triangle
```

<a id="sym-744815"></a>

## UScriptableToolTriangle::SetTriangleColors

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 77 · prototype

```
UE_API void UScriptableToolTriangle::SetTriangleColors(FColor A,FColor B,FColor C)
```

[Разбор связанной реализации](symbols-0745.md#sym-744523)

Комментарий исходника

```
Set the vertex colors of the triangle

@param A The vertex color of the first corner of the triangle
@param B The vertex color of the second corner of the triangle
@param C The vertex color of the third corner of the triangle
```

<a id="sym-744816"></a>

## UScriptableToolQuad::UScriptableToolQuad

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 98 · prototype

```
UE_API UScriptableToolQuad::UScriptableToolQuad()
```

[Разбор связанной реализации](symbols-0745.md#sym-744524)

<a id="sym-744817"></a>

## UScriptableToolQuad::SetTriangleAID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 100 · prototype

```
UE_API void UScriptableToolQuad::SetTriangleAID(int32 TriangleIDIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744525)

<a id="sym-744818"></a>

## UScriptableToolQuad::GetTriangleAID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 101 · prototype

```
UE_API int32 UScriptableToolQuad::GetTriangleAID() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744526)

<a id="sym-744819"></a>

## UScriptableToolQuad::SetTriangleBID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 102 · prototype

```
UE_API void UScriptableToolQuad::SetTriangleBID(int32 TriangleIDIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744527)

<a id="sym-744820"></a>

## UScriptableToolQuad::GetTriangleBID

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 103 · prototype

```
UE_API int32 UScriptableToolQuad::GetTriangleBID() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744528)

<a id="sym-744821"></a>

## UScriptableToolQuad::IsDirty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 105 · prototype

```
UE_API bool UScriptableToolQuad::IsDirty() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744529)

<a id="sym-744822"></a>

## UScriptableToolQuad::GenerateQuadDescription

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 106 · prototype

```
UE_API TPair<FRenderableTriangle,FRenderableTriangle> UScriptableToolQuad::GenerateQuadDescription()
```

[Разбор связанной реализации](symbols-0745.md#sym-744530)

<a id="sym-744823"></a>

## UScriptableToolQuad::SetQuadMaterial

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 113 · prototype

```
UE_API void UScriptableToolQuad::SetQuadMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0745.md#sym-744531)

Комментарий исходника

```
Set the material of the quad
@param Material The new material that should be assigned to the quad
```

<a id="sym-744824"></a>

## UScriptableToolQuad::SetQuadPoints

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 123 · prototype

```
UE_API void UScriptableToolQuad::SetQuadPoints(FVector A,FVector B,FVector C,FVector D)
```

[Разбор связанной реализации](symbols-0745.md#sym-744532)

Комментарий исходника

```
Set the points of the quad
@param A The position of the first corner of the quad
@param B The position of the second corner of the quad
@param C The position of the third corner of the quad
@param D The position of the fourth corner of the quad
```

<a id="sym-744825"></a>

## UScriptableToolQuad::SetQuadUVs

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 133 · prototype

```
UE_API void UScriptableToolQuad::SetQuadUVs(FVector2D A,FVector2D B,FVector2D C,FVector2D D)
```

[Разбор связанной реализации](symbols-0745.md#sym-744533)

Комментарий исходника

```
Set the UV coordinates of the quad
@param A The UV coordinate of the first corner of the quad
@param B The UV coordinate of the second corner of the quad
@param C The UV coordinate of the third corner of the quad
@param D The UV coordinate of the fourth corner of the quad
```

<a id="sym-744826"></a>

## UScriptableToolQuad::SetQuadNormals

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 143 · prototype

```
UE_API void UScriptableToolQuad::SetQuadNormals(FVector A,FVector B,FVector C,FVector D)
```

[Разбор связанной реализации](symbols-0745.md#sym-744534)

Комментарий исходника

```
Set the normal values of the quad
@param A The normal of the first corner of the quad
@param B The normal of the second corner of the quad
@param C The normal of the third corner of the quad
@param D The normal of the fourth corner of the quad
```

<a id="sym-744827"></a>

## UScriptableToolQuad::SetQuadColors

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangle.h, строка 153 · prototype

```
UE_API void UScriptableToolQuad::SetQuadColors(FColor A,FColor B,FColor C,FColor D)
```

[Разбор связанной реализации](symbols-0745.md#sym-744535)

Комментарий исходника

```
Set the vertex colors of the quad
@param A The vertex color of the first corner of the quad
@param B The vertex color of the second corner of the quad
@param C The vertex color of the third corner of the quad
@param D The vertex color of the fourth corner of the quad
```

<a id="sym-744828"></a>

## UScriptableToolTriangleSet::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 24 · prototype

```
UE_API void UScriptableToolTriangleSet::Initialize(TObjectPtr<UPreviewGeometry> PreviewGeometry)
```

[Разбор связанной реализации](symbols-0745.md#sym-744536)

<a id="sym-744829"></a>

## UScriptableToolTriangleSet::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 26 · prototype

```
UE_API void UScriptableToolTriangleSet::OnTick()
```

[Разбор связанной реализации](symbols-0745.md#sym-744537)

<a id="sym-744830"></a>

## UScriptableToolTriangleSet::AddTriangle

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 33 · prototype

```
UE_API UScriptableToolTriangle * UScriptableToolTriangleSet::AddTriangle()
```

[Разбор связанной реализации](symbols-0745.md#sym-744538)

Комментарий исходника

```
Create and return a new triangle object. Users should save a reference to this object for future updates or removal from the set.
@return The new triangle object added to the set
```

<a id="sym-744831"></a>

## UScriptableToolTriangleSet::AddQuad

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 40 · prototype

```
UE_API UScriptableToolQuad * UScriptableToolTriangleSet::AddQuad()
```

[Разбор связанной реализации](symbols-0745.md#sym-744539)

Комментарий исходника

```
Create and return a new quad object. Quad objects are two paired triangles. Users should save a reference to this object for future updates or removal from the set.
@return The new quad object added to the set
```

<a id="sym-744832"></a>

## UScriptableToolTriangleSet::RemoveTriangle

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 47 · prototype

```
UE_API void UScriptableToolTriangleSet::RemoveTriangle(UScriptableToolTriangle * Triangle)
```

[Разбор связанной реализации](symbols-0745.md#sym-744540)

Комментарий исходника

```
Remove a specific triangle object from the set, removing it from the scene.
@param Triangle A reference to a triangle to be removed from the set.
```

<a id="sym-744833"></a>

## UScriptableToolTriangleSet::RemoveQuad

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 54 · prototype

```
UE_API void UScriptableToolTriangleSet::RemoveQuad(UScriptableToolQuad * Quad)
```

[Разбор связанной реализации](symbols-0745.md#sym-744541)

Комментарий исходника

```
Remove a specific quad object from the set, removing it from the scene.
@param Quad A reference to a quad to be removed from the set.
```

<a id="sym-744834"></a>

## UScriptableToolTriangleSet::RemoveAllFaces

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 60 · prototype

```
UE_API void UScriptableToolTriangleSet::RemoveAllFaces()
```

[Разбор связанной реализации](symbols-0745.md#sym-744542)

Комментарий исходника

```
Remove all current triangles and quads in the set.
```

<a id="sym-744835"></a>

## UScriptableToolTriangleSet::SetAllTrianglesColor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 66 · prototype

```
UE_API void UScriptableToolTriangleSet::SetAllTrianglesColor(FColor Color)
```

[Разбор связанной реализации](symbols-0745.md#sym-744543)

Комментарий исходника

```
Set the color of all triangles and quads in the set simultaneously .
```

<a id="sym-744836"></a>

## UScriptableToolTriangleSet::SetAllTrianglesMaterial

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Drawing/ScriptableToolTriangleSet.h, строка 72 · prototype

```
UE_API void UScriptableToolTriangleSet::SetAllTrianglesMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0745.md#sym-744544)

Комментарий исходника

```
Set the material of all triangles and quads in the set simultaneously .
```

<a id="sym-744837"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 106 · prototype

```
ENUM_CLASS_FLAGS(EScriptableToolGizmoTranslation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-744838"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 122 · prototype

```
ENUM_CLASS_FLAGS(EScriptableToolGizmoRotation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-744839"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 140 · prototype

```
ENUM_CLASS_FLAGS(EScriptableToolGizmoScale)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-744840"></a>

## UScriptableTool_RenderAPI::DrawLine

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 207 · prototype

```
UE_API UScriptableTool_RenderAPI * UScriptableTool_RenderAPI::DrawLine(FVector Start,FVector End,FLinearColor Color,float Thickness=1.0,float DepthBias=0.0f,bool bDepthTested=true)
```

[Разбор связанной реализации](symbols-0745.md#sym-744552)

<a id="sym-744841"></a>

## UScriptableTool_RenderAPI::DrawRectWidthHeightXY

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 211 · prototype

```
UE_API UScriptableTool_RenderAPI * UScriptableTool_RenderAPI::DrawRectWidthHeightXY(FTransform Transform,double Width,double Height,FLinearColor Color,float LineThickness=1.0,float DepthBias=0.0f,bool bDepthTested=true,bool bCentered=true)
```

[Разбор связанной реализации](symbols-0745.md#sym-744553)

<a id="sym-744842"></a>

## UScriptableTool_HUDAPI::DrawTextAtLocation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 236 · prototype

```
UE_API UScriptableTool_HUDAPI * UScriptableTool_HUDAPI::DrawTextAtLocation(FVector Location,FString String,FLinearColor Color,bool bCentered,float ShiftRowsY)
```

[Разбор связанной реализации](symbols-0745.md#sym-744554)

<a id="sym-744843"></a>

## UScriptableTool_HUDAPI::DrawTextArrayAtLocation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 240 · prototype

```
UE_API UScriptableTool_HUDAPI * UScriptableTool_HUDAPI::DrawTextArrayAtLocation(FVector Location,TArray<FString> Strings,FLinearColor Color,bool bCentered,float ShiftRowsY)
```

[Разбор связанной реализации](symbols-0745.md#sym-744555)

<a id="sym-744844"></a>

## UScriptableTool_HUDAPI::GetCanvasLocation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 244 · prototype

```
UE_API UScriptableTool_HUDAPI * UScriptableTool_HUDAPI::GetCanvasLocation(FVector Location,FVector2D & CanvasLocation)
```

[Разбор связанной реализации](symbols-0745.md#sym-744556)

<a id="sym-744845"></a>

## UScriptableInteractiveToolPropertySet::GetOwningTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 281 · prototype

```
UE_API UScriptableInteractiveTool * UScriptableInteractiveToolPropertySet::GetOwningTool(EToolsFrameworkOutcomePins & Outcome)
```

[Разбор связанной реализации](symbols-0745.md#sym-744550)

Комментарий исходника

```
Access the Tool that owns this PropertySet
```

<a id="sym-744846"></a>

## UScriptableInteractiveToolPropertySet::SetPropertyAsReadOnly

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 286 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveToolPropertySet::SetPropertyAsReadOnly(FString PropertyName,bool bReadOnly)
```

[Разбор связанной реализации](symbols-0745.md#sym-744547)

Комментарий исходника

```
Toggle whether or not the named property should be displayed as a readonly field in the tool's details view.
```

<a id="sym-744847"></a>

## UScriptableInteractiveToolPropertySet::SetPropertyAsHidden

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 290 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveToolPropertySet::SetPropertyAsHidden(FString PropertyName,bool bHidden)
```

[Разбор связанной реализации](symbols-0745.md#sym-744548)

Комментарий исходника

```
Toggle whether or not the named property should be displayed at all as a field in the tool's details view.
```

<a id="sym-744848"></a>

## UScriptableInteractiveToolPropertySet::MakeTransactional

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 293 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveToolPropertySet::MakeTransactional()
```

[Разбор связанной реализации](symbols-0745.md#sym-744549)

<a id="sym-744849"></a>

## UScriptableInteractiveToolPropertySet::GetWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 295 · prototype

```
UE_API UWorld * UScriptableInteractiveToolPropertySet::GetWorld() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744551)

<a id="sym-744850"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 305 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FToolPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName)
```

Явное объявление · строки 305–305

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-744851"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 306 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolFloatPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,double,NewValue)
```

Явное объявление · строки 306–306

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolFloatPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,double,NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744852"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 307 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolIntPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,int,NewValue)
```

Явное объявление · строки 307–307

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolIntPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,int,NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744853"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 308 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolBoolPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,bool,bNewValue)
```

Явное объявление · строки 308–308

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolBoolPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,bool,bNewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744854"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 309 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolEnumPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,uint8,NewValue)
```

Явное объявление · строки 309–309

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolEnumPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,uint8,NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744855"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 310 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolStringPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,FString,NewValue)
```

Явное объявление · строки 310–310

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolStringPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,FString,NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744856"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 311 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolFNamePropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,FName,NewValue)
```

Явное объявление · строки 311–311

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolFNamePropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,FName,NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744857"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 312 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FToolObjectPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,UObject *,NewValue)
```

Явное объявление · строки 312–312

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolObjectPropertyModifiedDelegate,UScriptableInteractiveToolPropertySet *,PropertySet,FString,PropertyName,UObject *,NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-744858"></a>

## UScriptableInteractiveTool::OnScriptSetup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 387 · prototype

```
UE_API void UScriptableInteractiveTool::OnScriptSetup()
```

Явное объявление · строки 387–387

```
387 Объявляет событие UScriptableInteractiveTool::OnScriptSetup для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744859"></a>

## UScriptableInteractiveTool::Setup

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 389 · prototype

```
UE_API void UScriptableInteractiveTool::Setup()
```

[Разбор связанной реализации](symbols-0745.md#sym-744557)

<a id="sym-744860"></a>

## UScriptableInteractiveTool::OnScriptTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 397 · prototype

```
UE_API void UScriptableInteractiveTool::OnScriptTick(float DeltaTime)
```

Явное объявление · строки 397–397

```
397 Объявляет событие UScriptableInteractiveTool::OnScriptTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744861"></a>

## UScriptableInteractiveTool::OnTick

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 399 · prototype

```
UE_API void UScriptableInteractiveTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0745.md#sym-744558)

<a id="sym-744862"></a>

## UScriptableInteractiveTool::OnScriptCanAccept

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 407 · prototype

```
UE_API bool UScriptableInteractiveTool::OnScriptCanAccept() const
```

Явное объявление · строки 407–407

```
407 Событие UScriptableInteractiveTool::OnScriptCanAccept допускает переопределение в Blueprint. Нативная точка реализации — OnScriptCanAccept_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744562)

<a id="sym-744863"></a>

## UScriptableInteractiveTool::OnScriptCanAccept_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 409 · prototype

```
UE_API bool UScriptableInteractiveTool::OnScriptCanAccept_Implementation() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744562)

<a id="sym-744864"></a>

## UScriptableInteractiveTool::HasAccept

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 411 · prototype

```
UE_API bool UScriptableInteractiveTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744559)

<a id="sym-744865"></a>

## UScriptableInteractiveTool::HasCancel

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 412 · prototype

```
UE_API bool UScriptableInteractiveTool::HasCancel() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744560)

<a id="sym-744866"></a>

## UScriptableInteractiveTool::CanAccept

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 413 · prototype

```
UE_API bool UScriptableInteractiveTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744561)

<a id="sym-744867"></a>

## UScriptableInteractiveTool::OnScriptShutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 427 · prototype

```
UE_API void UScriptableInteractiveTool::OnScriptShutdown(EToolShutdownType ShutdownType)
```

Явное объявление · строки 427–427

```
427 Объявляет событие UScriptableInteractiveTool::OnScriptShutdown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744868"></a>

## UScriptableInteractiveTool::Shutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 429 · prototype

```
UE_API void UScriptableInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0745.md#sym-744563)

<a id="sym-744869"></a>

## UScriptableInteractiveTool::RequestToolShutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 437 · prototype

```
UE_API void UScriptableInteractiveTool::RequestToolShutdown(bool bAccept,bool bShowUserPopupMessage,FText UserMessage)
```

[Разбор связанной реализации](symbols-0745.md#sym-744564)

Комментарий исходника

```
Request that the active Tool be shut down. The Tool can post this to shut itself down (eg in a Tool where
the interaction paradigm is "click to do something and exit"). 
@param bAccept if this is an Accept/Cancel Tool, Accept it, otherwise Cancel. Ignored for Complete-type Tools.
```

<a id="sym-744870"></a>

## UScriptableInteractiveTool::PostInitProperties

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 445 · prototype

```
UE_API void UScriptableInteractiveTool::PostInitProperties()
```

[Разбор связанной реализации](symbols-0745.md#sym-744565)

<a id="sym-744871"></a>

## UScriptableInteractiveTool::GetNewCustomToolBuilderInstance

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 449 · prototype

```
UE_API UBaseScriptableToolBuilder * UScriptableInteractiveTool::GetNewCustomToolBuilderInstance(UObject * Outer)
```

[Разбор связанной реализации](symbols-0745.md#sym-744566)

Комментарий исходника

```
return instance of custom tool builder. Should only be called on CDO.
```

<a id="sym-744872"></a>

## UScriptableInteractiveTool::GetWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 458 · prototype

```
UE_API UWorld * UScriptableInteractiveTool::GetWorld() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744568)

<a id="sym-744873"></a>

## UScriptableInteractiveTool::SetTargetWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 460 · prototype

```
UE_API void UScriptableInteractiveTool::SetTargetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0745.md#sym-744567)

<a id="sym-744874"></a>

## UScriptableInteractiveTool::GetToolWorld

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 466 · prototype

```
UE_API UWorld * UScriptableInteractiveTool::GetToolWorld()
```

[Разбор связанной реализации](symbols-0745.md#sym-744569)

Комментарий исходника

```
Access the World this Tool is currently operating on.
```

<a id="sym-744875"></a>

## UScriptableInteractiveTool::Render

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 473 · prototype

```
UE_API void UScriptableInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0745.md#sym-744570)

<a id="sym-744876"></a>

## UScriptableInteractiveTool::OnScriptRender

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 481 · prototype

```
UE_API void UScriptableInteractiveTool::OnScriptRender(UScriptableTool_RenderAPI * RenderAPI)
```

Явное объявление · строки 481–481

```
481 Объявляет событие UScriptableInteractiveTool::OnScriptRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744877"></a>

## UScriptableInteractiveTool::DrawHUD

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 483 · prototype

```
UE_API void UScriptableInteractiveTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0745.md#sym-744571)

<a id="sym-744878"></a>

## UScriptableInteractiveTool::OnScriptDrawHUD

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 491 · prototype

```
UE_API void UScriptableInteractiveTool::OnScriptDrawHUD(UScriptableTool_HUDAPI * DrawHUDAPI)
```

Явное объявление · строки 491–491

```
491 Объявляет событие UScriptableInteractiveTool::OnScriptDrawHUD для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744879"></a>

## UScriptableInteractiveTool::AddPropertySetOfType

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 514 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::AddPropertySetOfType(TSubclassOf<UScriptableInteractiveToolPropertySet> PropertySetType,FString Identifier,EToolsFrameworkOutcomePins & Outcome)
```

[Разбор связанной реализации](symbols-0745.md#sym-744572)

<a id="sym-744880"></a>

## UScriptableInteractiveTool::RemovePropertySetByName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 524 · prototype

```
UE_API void UScriptableInteractiveTool::RemovePropertySetByName(FString Identifier,EToolsFrameworkOutcomePins & Outcome)
```

[Разбор связанной реализации](symbols-0745.md#sym-744573)

Комментарий исходника

```
Remove a Property Set from the current Tool, found via it's unique Identifier.
Unless the Property Set absolutely needs to stop existing, it is likely preferable to use SetPropertySetVisibleByName() to simply hide it.
```

<a id="sym-744881"></a>

## UScriptableInteractiveTool::SetPropertySetVisibleByName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 532 · prototype

```
UE_API void UScriptableInteractiveTool::SetPropertySetVisibleByName(FString Identifier,bool bVisible)
```

[Разбор связанной реализации](symbols-0745.md#sym-744574)

Комментарий исходника

```
Set the visibility of a Property Set that is paired with the given unique Identifier.
```

<a id="sym-744882"></a>

## UScriptableInteractiveTool::ForcePropertySetUpdateByName

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 543 · prototype

```
UE_API void UScriptableInteractiveTool::ForcePropertySetUpdateByName(FString Identifier)
```

[Разбор связанной реализации](symbols-0745.md#sym-744575)

Комментарий исходника

```
Force the Property Set associated with the given Identifier to be updated. 
This may be necessary if you change the Property Set values directly via Blueprints, and want to
see your changes reflected in (eg) a Details Panel showing the Tool Property values. 
Currently these changes cannot be detected automatically, necessitating this function.
```

<a id="sym-744883"></a>

## UScriptableInteractiveTool::RestorePropertySetSettings

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 552 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::RestorePropertySetSettings(UScriptableInteractiveToolPropertySet * PropertySet,FString SaveKey)
```

[Разбор связанной реализации](symbols-0745.md#sym-744576)

Комментарий исходника

```
Restore the values of the specified PropertySet, optionally with a specific SaveKey string.
This will have no effect unless SavePropertySetSettings() has been called on a compatible Property Set
in the same Engine session (ie in a previous invocation of the Tool, or another Tool that uses the same Property Set)
```

<a id="sym-744884"></a>

## UScriptableInteractiveTool::SavePropertySetSettings

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 561 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::SavePropertySetSettings(UScriptableInteractiveToolPropertySet * PropertySet,FString SaveKey)
```

[Разбор связанной реализации](symbols-0745.md#sym-744577)

Комментарий исходника

```
Save the values of the specified PropertySet, optionally with a specific SaveKey string.
These saved values can be restored in future Tool invocations based on the SaveKey.
```

<a id="sym-744885"></a>

## UScriptableInteractiveTool::WatchFloatProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 578 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchFloatProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolFloatPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744578)

Комментарий исходника

```
Watch a Float-valued Property for changes (double precision)
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744886"></a>

## UScriptableInteractiveTool::WatchIntProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 590 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchIntProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolIntPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744581)

Комментарий исходника

```
Watch an Integer-valued Property for changes
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744887"></a>

## UScriptableInteractiveTool::WatchBoolProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 602 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchBoolProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolBoolPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744584)

Комментарий исходника

```
Watch a Bool-valued Property for changes
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744888"></a>

## UScriptableInteractiveTool::WatchEnumProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 615 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchEnumProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolEnumPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744587)

Комментарий исходника

```
Watch an Enum-valued Property for changes. Note that in this case the OnModified
delegate will be called with a uint8 integer, which can be cast back to the original Enum type.
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744889"></a>

## UScriptableInteractiveTool::WatchStringProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 627 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchStringProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolStringPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744592)

Комментарий исходника

```
Watch a String-valued Property for changes
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744890"></a>

## UScriptableInteractiveTool::WatchNameProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 639 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchNameProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolFNamePropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744595)

Комментарий исходника

```
Watch an (F)Name-valued Property for changes
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744891"></a>

## UScriptableInteractiveTool::WatchObjectProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 651 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchObjectProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolObjectPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744598)

Комментарий исходника

```
Watch an Object-valued Property for changes (ie UObject, UClass, etc)
@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744892"></a>

## UScriptableInteractiveTool::WatchProperty

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 669 · prototype

```
UE_API UScriptableInteractiveToolPropertySet * UScriptableInteractiveTool::WatchProperty(UScriptableInteractiveToolPropertySet * PropertySet,FString PropertyName,const FToolPropertyModifiedDelegate & OnModified)
```

[Разбор связанной реализации](symbols-0745.md#sym-744601)

Комментарий исходника

```
Watch any Property in a PropertySet for changes. This function handles most basic
properties, as well as Struct and Array properties, at some cost. The OnModified
delegate cannot be passed the new property value, it must be fetched from the PropertySet.

Note also that in the case of Structs and Arrays, changes are currently detected by hashes,
and there is always a small chance of hash collision.

@param PropertySet the Property Set which contains the desired Property to watch.
@param PropertyName the string name of the Property in the given Property Set
@param OnModified this delegate will be called if the Property value changes.
```

<a id="sym-744893"></a>

## UScriptableInteractiveTool::CreateTRSGizmo

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 722 · prototype

```
UE_API void UScriptableInteractiveTool::CreateTRSGizmo(FString Identifier,FTransform InitialTransform,FScriptableToolGizmoOptions GizmoOptions,EToolsFrameworkOutcomePins & Outcome)
```

[Разбор связанной реализации](symbols-0745.md#sym-744620)

Комментарий исходника

```
Create a Translate/Rotate/Scale Gizmo with the given Options at the specified InitialTransform.
The Gizmo must be given a unique Identifier, which will be used to access it in other functions.
The Gizmo can be explicitly destroyed with DestroyTRSGizmo(), or it will be
automatically destroyed when the Tool exits
```

<a id="sym-744894"></a>

## UScriptableInteractiveTool::DestroyTRSGizmo

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 732 · prototype

```
UE_API void UScriptableInteractiveTool::DestroyTRSGizmo(FString Identifier,EToolsFrameworkOutcomePins & Outcome)
```

[Разбор связанной реализации](symbols-0745.md#sym-744628)

Комментарий исходника

```
Destroy a created Gizmo by name Identifier
```

<a id="sym-744895"></a>

## UScriptableInteractiveTool::SetGizmoVisible

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 740 · prototype

```
UE_API void UScriptableInteractiveTool::SetGizmoVisible(FString Identifier,bool bVisible)
```

[Разбор связанной реализации](symbols-0745.md#sym-744629)

Комментарий исходника

```
Set an existing Gizmo visible/hidden based on its name Identifier
```

<a id="sym-744896"></a>

## UScriptableInteractiveTool::SetGizmoTransform

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 749 · prototype

```
UE_API void UScriptableInteractiveTool::SetGizmoTransform(FString Identifier,FTransform NewTransform,bool bUndoable)
```

[Разбор связанной реализации](symbols-0745.md#sym-744630)

Комментарий исходника

```
Update the Transform on the Gizmo specified by the name Identifier
@param bUndoable if true, this transform change will be transacted into the undo/redo history, ie undoable
```

<a id="sym-744897"></a>

## UScriptableInteractiveTool::GetGizmoTransform

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 759 · prototype

```
UE_API FTransform UScriptableInteractiveTool::GetGizmoTransform(FString Identifier)
```

[Разбор связанной реализации](symbols-0745.md#sym-744631)

<a id="sym-744898"></a>

## UScriptableInteractiveTool::OnGizmoTransformChanged

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 766 · prototype

```
UE_API void UScriptableInteractiveTool::OnGizmoTransformChanged(const FString & GizmoIdentifier,FTransform NewTransform)
```

Явное объявление · строки 766–766

```
766 Объявляет событие UScriptableInteractiveTool::OnGizmoTransformChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744899"></a>

## UScriptableInteractiveTool::OnGizmoTransformStateChange

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 774 · prototype

```
UE_API void UScriptableInteractiveTool::OnGizmoTransformStateChange(const FString & GizmoIdentifier,FTransform CurrentTransform,EScriptableToolGizmoStateChangeType ChangeType)
```

Явное объявление · строки 774–774

```
774 Объявляет событие UScriptableInteractiveTool::OnGizmoTransformStateChange для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-744900"></a>

## UScriptableInteractiveTool::OnGizmoTransformChanged_Handler

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 782 · prototype

```
UE_API void UScriptableInteractiveTool::OnGizmoTransformChanged_Handler(FString GizmoIdentifier,FTransform NewTransform)
```

[Разбор связанной реализации](symbols-0745.md#sym-744632)

<a id="sym-744901"></a>

## UScriptableInteractiveTool::OnGizmoTransformStateChange_Handler

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 783 · prototype

```
UE_API void UScriptableInteractiveTool::OnGizmoTransformStateChange_Handler(FString GizmoIdentifier,FTransform CurrentTransform,EScriptableToolGizmoStateChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0745.md#sym-744633)

<a id="sym-744902"></a>

## UScriptableInteractiveTool::AddLogMessage

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 796 · prototype

```
UE_API void UScriptableInteractiveTool::AddLogMessage(FText Message,bool bHighlighted=false)
```

[Разбор связанной реализации](symbols-0745.md#sym-744634)

Комментарий исходника

```
Append a Message to the UE Editor Log. 
@param bHighlighted if true, the message is emitted as a Warning, otherwise as a Log (normal)
```

<a id="sym-744903"></a>

## UScriptableInteractiveTool::DisplayUserHelpMessage

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 803 · prototype

```
UE_API void UScriptableInteractiveTool::DisplayUserHelpMessage(FText Message)
```

[Разбор связанной реализации](symbols-0745.md#sym-744635)

Комментарий исходника

```
Display a short Help message for the user, ie to guide them in Tool usage.
In the UE5 Editor this message appears in the bottom bar of the window.
```

<a id="sym-744904"></a>

## UScriptableInteractiveTool::DisplayUserWarningMessage

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 809 · prototype

```
UE_API void UScriptableInteractiveTool::DisplayUserWarningMessage(FText Message)
```

[Разбор связанной реализации](symbols-0745.md#sym-744636)

Комментарий исходника

```
Display a Warning message to the user, ie to indicate a problem/issue occurred.
```

<a id="sym-744905"></a>

## UScriptableInteractiveTool::ClearUserMessages

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 815 · prototype

```
UE_API void UScriptableInteractiveTool::ClearUserMessages(bool bHelpMessage=true,bool bWarningMessage=true)
```

[Разбор связанной реализации](symbols-0745.md#sym-744637)

Комментарий исходника

```
Clear any active message shown via DisplayUserHelpMessage and/or DisplayUserWarningMessage
```

<a id="sym-744906"></a>

## UScriptableInteractiveTool::SetTargets

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 828 · prototype

```
UE_API void UScriptableInteractiveTool::SetTargets(TArray<TObjectPtr<UToolTarget>> TargetsIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744638)

<a id="sym-744907"></a>

## UScriptableInteractiveTool::GetToolTargets

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 831 · prototype

```
UE_API TArray<UToolTarget * > UScriptableInteractiveTool::GetToolTargets() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744639)

<a id="sym-744908"></a>

## UScriptableInteractiveTool::GetDrawableGeometryActor

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 848 · prototype

```
UE_API AActor * UScriptableInteractiveTool::GetDrawableGeometryActor() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744640)

Комментарий исходника

```
Return the actor that owns any line, point and triangle sets added to this tool.
@return A reference to the actor object that owns drawable geometry sets.
```

<a id="sym-744909"></a>

## UScriptableInteractiveTool::GetDefaultLineSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 855 · prototype

```
UE_API UScriptableToolLineSet * UScriptableInteractiveTool::GetDefaultLineSet() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744641)

Комментарий исходника

```
Retrieve the default line set object for the tool, used for drawing persistent line objects in the scene.
@return A reference to the tool's default line set object
```

<a id="sym-744910"></a>

## UScriptableInteractiveTool::AddLineSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 863 · prototype

```
UE_API UScriptableToolLineSet * UScriptableInteractiveTool::AddLineSet()
```

[Разбор связанной реализации](symbols-0745.md#sym-744642)

Комментарий исходника

```
Create and return a new, independent line set, used for drawing persistent line objects in the scene.
Users must save a reference to the created object for future access.
@return A reference to a new line set object
```

<a id="sym-744911"></a>

## UScriptableInteractiveTool::GetDefaultPointSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 870 · prototype

```
UE_API UScriptableToolPointSet * UScriptableInteractiveTool::GetDefaultPointSet() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744643)

Комментарий исходника

```
Retrieve the default point set object for the tool, used for drawing persistent point objects in the scene.
@return A reference to the tool's default point set object
```

<a id="sym-744912"></a>

## UScriptableInteractiveTool::AddPointSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 878 · prototype

```
UE_API UScriptableToolPointSet * UScriptableInteractiveTool::AddPointSet()
```

[Разбор связанной реализации](symbols-0745.md#sym-744644)

Комментарий исходника

```
Create and return a new, independent point set, used for drawing persistent point objects in the scene.
Users must save a reference to the created object for future access.
@return A reference to a new point set object
```

<a id="sym-744913"></a>

## UScriptableInteractiveTool::GetDefaultTriangleSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 885 · prototype

```
UE_API UScriptableToolTriangleSet * UScriptableInteractiveTool::GetDefaultTriangleSet() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744645)

Комментарий исходника

```
Retrieve the default triangle set object for the tool, used for drawing persistent triangle and quad objects in the scene.
@return A reference to the tool's default triangle set object
```

<a id="sym-744914"></a>

## UScriptableInteractiveTool::AddTriangleSet

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 893 · prototype

```
UE_API UScriptableToolTriangleSet * UScriptableInteractiveTool::AddTriangleSet()
```

[Разбор связанной реализации](symbols-0745.md#sym-744646)

Комментарий исходника

```
Create and return a new, independent triangle set, used for drawing persistent triangle and quad objects in the scene.
Users must save a reference to the created object for future access.
@return A reference to a new triangle set object
```

<a id="sym-744915"></a>

## UScriptableInteractiveTool::SetToolPanelToolHeaderWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 928 · prototype

```
UE_API void UScriptableInteractiveTool::SetToolPanelToolHeaderWidget(UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-0745.md#sym-744647)

Комментарий исходника

```
Set a UUserWidget to display at the head of the Scriptable Tool panel details view.
Will only take effect when set during OnScriptSetup.
@param Widget The UUserWidget to set.
```

<a id="sym-744916"></a>

## UScriptableInteractiveTool::GetToolPanelToolHeaderWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 935 · prototype

```
UE_API TSharedRef<SWidget> UScriptableInteractiveTool::GetToolPanelToolHeaderWidget() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744648)

Комментарий исходника

```
Retrieve an SWidget reference from the Scriptable Tool panel details view
header widget.
@return A reference to an SWidget
```

<a id="sym-744917"></a>

## UScriptableInteractiveTool::SetOverlayWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 947 · prototype

```
UE_API void UScriptableInteractiveTool::SetOverlayWidget(UUserWidget * Widget,bool bMakeDraggable=true)
```

[Разбор связанной реализации](symbols-0745.md#sym-744649)

<a id="sym-744918"></a>

## UScriptableInteractiveTool::ClearOverlayWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 950 · prototype

```
UE_API void UScriptableInteractiveTool::ClearOverlayWidget()
```

[Разбор связанной реализации](symbols-0745.md#sym-744651)

<a id="sym-744919"></a>

## UScriptableInteractiveTool::SetFocusInViewport

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 963 · prototype

```
UE_API void UScriptableInteractiveTool::SetFocusInViewport()
```

[Разбор связанной реализации](symbols-0745.md#sym-744652)

<a id="sym-744920"></a>

## UScriptableToolsUtilityLibrary::MakeInputRayHit_Miss

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 975 · prototype

```
UE_API FInputRayHit UScriptableToolsUtilityLibrary::MakeInputRayHit_Miss()
```

[Разбор связанной реализации](symbols-0745.md#sym-744653)

<a id="sym-744921"></a>

## UScriptableToolsUtilityLibrary::MakeInputRayHit_MaxDepth

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 979 · prototype

```
UE_API FInputRayHit UScriptableToolsUtilityLibrary::MakeInputRayHit_MaxDepth()
```

[Разбор связанной реализации](symbols-0745.md#sym-744654)

<a id="sym-744922"></a>

## UScriptableToolsUtilityLibrary::MakeInputRayHit

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableInteractiveTool.h, строка 983 · prototype

```
UE_API FInputRayHit UScriptableToolsUtilityLibrary::MakeInputRayHit(double HitDepth,UObject * OptionalHitObject)
```

[Разбор связанной реализации](symbols-0745.md#sym-744655)

<a id="sym-744923"></a>

## UBaseScriptableToolBuilder::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 30 · prototype

```
UE_API bool UBaseScriptableToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744656)

<a id="sym-744924"></a>

## UBaseScriptableToolBuilder::BuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 31 · prototype

```
UE_API UInteractiveTool * UBaseScriptableToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744657)

<a id="sym-744925"></a>

## ICustomScriptableToolBuilderBaseInterface::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 46 · prototype

```
bool ICustomScriptableToolBuilderBaseInterface::CanBuildTool(const FToolBuilderState & SceneState) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-744926"></a>

## ICustomScriptableToolBuilderBaseInterface::SetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 47 · prototype

```
void ICustomScriptableToolBuilderBaseInterface::SetupTool(const FToolBuilderState & SceneState,UInteractiveTool * Tool) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-744927"></a>

## UCustomScriptableToolBuilderContainer::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 68 · prototype

```
UE_API void UCustomScriptableToolBuilderContainer::Initialize(TObjectPtr<UCustomScriptableToolBuilderComponentBase> BuilderInstanceIn)
```

[Разбор связанной реализации](symbols-0745.md#sym-744658)

<a id="sym-744928"></a>

## UCustomScriptableToolBuilderContainer::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 70 · prototype

```
UE_API bool UCustomScriptableToolBuilderContainer::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744659)

<a id="sym-744929"></a>

## UCustomScriptableToolBuilderContainer::BuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 71 · prototype

```
UE_API UInteractiveTool * UCustomScriptableToolBuilderContainer::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744660)

<a id="sym-744930"></a>

## UCustomScriptableToolBuilder::OnCanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 93 · prototype

```
UE_API bool UCustomScriptableToolBuilder::OnCanBuildTool(const TArray<AActor * > & SelectedActors,const TArray<UActorComponent * > & SelectedComponents) const
```

Явное объявление · строки 93–93

```
93 Событие UCustomScriptableToolBuilder::OnCanBuildTool допускает переопределение в Blueprint. Нативная точка реализации — OnCanBuildTool_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744663)

<a id="sym-744931"></a>

## UCustomScriptableToolBuilder::OnCanBuildTool_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 95 · prototype

```
UE_API bool UCustomScriptableToolBuilder::OnCanBuildTool_Implementation(const TArray<AActor * > & SelectedActors,const TArray<UActorComponent * > & SelectedComponents) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744663)

<a id="sym-744932"></a>

## UCustomScriptableToolBuilder::OnSetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 98 · prototype

```
UE_API void UCustomScriptableToolBuilder::OnSetupTool(UScriptableInteractiveTool * Tool,const TArray<AActor * > & SelectedActors,const TArray<UActorComponent * > & SelectedComponents) const
```

Явное объявление · строки 98–98

```
98 Событие UCustomScriptableToolBuilder::OnSetupTool допускает переопределение в Blueprint. Нативная точка реализации — OnSetupTool_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744665)

<a id="sym-744933"></a>

## UCustomScriptableToolBuilder::OnSetupTool_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 100 · prototype

```
UE_API void UCustomScriptableToolBuilder::OnSetupTool_Implementation(UScriptableInteractiveTool * Tool,const TArray<AActor * > & SelectedActors,const TArray<UActorComponent * > & SelectedComponents) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744665)

<a id="sym-744934"></a>

## UCustomScriptableToolBuilder::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 102 · prototype

```
UE_API bool UCustomScriptableToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744662)

<a id="sym-744935"></a>

## UCustomScriptableToolBuilder::SetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 103 · prototype

```
UE_API void UCustomScriptableToolBuilder::SetupTool(const FToolBuilderState & SceneState,UInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744664)

<a id="sym-744936"></a>

## UScriptableToolTargetRequirements::BuildToolTargetRequirements

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 121 · prototype

```
UE_API UScriptableToolTargetRequirements * UScriptableToolTargetRequirements::BuildToolTargetRequirements(TArray<UClass * > RequirementInterfaces)
```

[Разбор связанной реализации](symbols-0745.md#sym-744661)

<a id="sym-744937"></a>

## UScriptableToolTargetRequirements::GetRequirements

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 123 · function

```
const FToolTargetTypeRequirements & UScriptableToolTargetRequirements::GetRequirements() const
```

Границы Ctags · строки 123–123

```
123 Возвращает Requirements
```

<a id="sym-744938"></a>

## UToolTargetScriptableToolBuilder::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 144 · prototype

```
UE_API void UToolTargetScriptableToolBuilder::Initialize()
```

[Разбор связанной реализации](symbols-0745.md#sym-744666)

<a id="sym-744939"></a>

## UToolTargetScriptableToolBuilder::GetToolTargetRequirements

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 147 · prototype

```
UE_API UScriptableToolTargetRequirements * UToolTargetScriptableToolBuilder::GetToolTargetRequirements() const
```

Явное объявление · строки 147–147

```
147 Событие UToolTargetScriptableToolBuilder::GetToolTargetRequirements допускает переопределение в Blueprint. Нативная точка реализации — GetToolTargetRequirements_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744667)

<a id="sym-744940"></a>

## UToolTargetScriptableToolBuilder::GetToolTargetRequirements_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 149 · prototype

```
UE_API UScriptableToolTargetRequirements * UToolTargetScriptableToolBuilder::GetToolTargetRequirements_Implementation() const
```

[Разбор связанной реализации](symbols-0745.md#sym-744667)

<a id="sym-744941"></a>

## UToolTargetScriptableToolBuilder::OnSetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 152 · prototype

```
UE_API void UToolTargetScriptableToolBuilder::OnSetupTool(UScriptableInteractiveTool * Tool) const
```

Явное объявление · строки 152–152

```
152 Событие UToolTargetScriptableToolBuilder::OnSetupTool допускает переопределение в Blueprint. Нативная точка реализации — OnSetupTool_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0745.md#sym-744670)

<a id="sym-744942"></a>

## UToolTargetScriptableToolBuilder::OnSetupTool_Implementation

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 154 · prototype

```
UE_API void UToolTargetScriptableToolBuilder::OnSetupTool_Implementation(UScriptableInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744670)

<a id="sym-744943"></a>

## UToolTargetScriptableToolBuilder::CanBuildTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 156 · prototype

```
UE_API bool UToolTargetScriptableToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744668)

<a id="sym-744944"></a>

## UToolTargetScriptableToolBuilder::SetupTool

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolBuilder.h, строка 157 · prototype

```
UE_API void UToolTargetScriptableToolBuilder::SetupTool(const FToolBuilderState & SceneState,UInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-0745.md#sym-744669)

<a id="sym-744945"></a>

## FScriptableToolsFrameworkModule::StartupModule

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolsFrameworkModule.h, строка 13 · prototype

```
void FScriptableToolsFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0745.md#sym-744671)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-744946"></a>

## FScriptableToolsFrameworkModule::ShutdownModule

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/ScriptableToolsFrameworkModule.h, строка 14 · prototype

```
void FScriptableToolsFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0745.md#sym-744672)

<a id="sym-744947"></a>

## FScriptableToolGroupSet::Matches

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Tags/ScriptableToolGroupSet.h, строка 25 · function

```
bool FScriptableToolGroupSet::Matches(const FScriptableToolGroupSet & OtherSet) const
```

AST · строки 25–28

```
27 Возвращает !GetGroups().Intersect(OtherSet.GetGroups()).IsEmpty()
```

<a id="sym-744948"></a>

## FScriptableToolGroupSet::SetGroups

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Tags/ScriptableToolGroupSet.h, строка 30 · function

```
void FScriptableToolGroupSet::SetGroups(const FGroupSet & GroupsIn)
```

AST · строки 30–34

```
32 Записывает в Groups значение GroupsIn
33 Вызывает SanitizeGroups()
```

<a id="sym-744949"></a>

## FScriptableToolGroupSet::GetGroups

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Tags/ScriptableToolGroupSet.h, строка 36 · function

```
const FGroupSet & FScriptableToolGroupSet::GetGroups() const
```

Границы Ctags · строки 36–39

```
38 Возвращает Groups
```

<a id="sym-744950"></a>

## FScriptableToolGroupSet::GetGroups

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Tags/ScriptableToolGroupSet.h, строка 41 · function

```
FGroupSet & FScriptableToolGroupSet::GetGroups()
```

Границы Ctags · строки 41–44

```
43 Возвращает Groups
```

<a id="sym-744951"></a>

## FScriptableToolGroupSet::SanitizeGroups

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Tags/ScriptableToolGroupSet.h, строка 48 · prototype

```
UE_API void FScriptableToolGroupSet::SanitizeGroups()
```

[Разбор связанной реализации](symbols-0745.md#sym-744673)

<a id="sym-744952"></a>

## UScriptableToolContextObject::Shutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 24 · function

```
void UScriptableToolContextObject::Shutdown()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-744953"></a>

## UScriptableToolContextObject::OnToolEnded

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 30 · function

```
void UScriptableToolContextObject::OnToolEnded(UInteractiveTool * DeadTool)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-744954"></a>

## UScriptableToolViewportWidgetAPI::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 41 · function

```
void UScriptableToolViewportWidgetAPI::Initialize(TUniqueFunction<void (TSharedRef<SWidget> InOverlaidWidget)> ReplaceOverlaidWidgetFuncIn,TUniqueFunction<void (TSharedRef<SWidget> InOverlaidWidget)> ClearOverlaidWidgetFuncIn)
```

AST · строки 41–46

```
44 Записывает в ReplaceOverlaidWidgetFunc значение MoveTemp(ReplaceOverlaidWidgetFuncIn)
45 Записывает в ClearOverlaidWidgetFunc значение MoveTemp(ClearOverlaidWidgetFuncIn)
```

<a id="sym-744955"></a>

## UScriptableToolViewportWidgetAPI::SetOverlayWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 48 · function

```
void UScriptableToolViewportWidgetAPI::SetOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

AST · строки 48–61

```
50 Если (CurrentOverlaidWidget.IsValid())
52   Вызывает ClearOverlayWidget()
55 Записывает в CurrentOverlaidWidget значение InOverlaidWidget.ToWeakPtr()
57 Если (ReplaceOverlaidWidgetFunc)
59   Вызывает ReplaceOverlaidWidgetFunc(InOverlaidWidget)
```

<a id="sym-744956"></a>

## UScriptableToolViewportWidgetAPI::ClearOverlayWidget

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 62 · function

```
void UScriptableToolViewportWidgetAPI::ClearOverlayWidget()
```

AST · строки 62–72

```
64 Если (CurrentOverlaidWidget.IsValid())
66   Если (ClearOverlaidWidgetFunc)
68     Вызывает ClearOverlaidWidgetFunc(CurrentOverlaidWidget.Pin().ToSharedRef())
70   Вызывает CurrentOverlaidWidget.Reset()
```

<a id="sym-744957"></a>

## UScriptableToolViewportWidgetAPI::Shutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 74 · function

```
void UScriptableToolViewportWidgetAPI::Shutdown()
```

Передаёт управление ClearOverlayWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ClearOverlayWidget()
```

<a id="sym-744958"></a>

## UScriptableToolViewportWidgetAPI::OnToolEnded

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 80 · function

```
void UScriptableToolViewportWidgetAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

Передаёт управление ClearOverlayWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает ClearOverlayWidget()
```

<a id="sym-744959"></a>

## UScriptableToolViewportFocusAPI::Initialize

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 102 · function

```
void UScriptableToolViewportFocusAPI::Initialize(TUniqueFunction<void ()> SetFocusInViewportFuncIn)
```

AST · строки 102–105

```
104 Записывает в SetFocusInViewportFunc значение MoveTemp(SetFocusInViewportFuncIn)
```

<a id="sym-744960"></a>

## UScriptableToolViewportFocusAPI::SetFocusInViewport

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 107 · function

```
void UScriptableToolViewportFocusAPI::SetFocusInViewport()
```

AST · строки 107–113

```
109 Если (SetFocusInViewportFunc)
111   Вызывает SetFocusInViewportFunc()
```

<a id="sym-744961"></a>

## UScriptableToolViewportFocusAPI::Shutdown

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 115 · function

```
void UScriptableToolViewportFocusAPI::Shutdown()
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-744962"></a>

## UScriptableToolViewportFocusAPI::OnToolEnded

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/Public/Utility/ScriptableToolContextObjects.h, строка 119 · function

```
void UScriptableToolViewportFocusAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-744963"></a>

## FSignificanceManagerModule::StartupModule

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 23 · prototype

```
void FSignificanceManagerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0745.md#sym-744976)

Комментарий исходника

```
Begin IModuleInterface overrides
```

<a id="sym-744964"></a>

## FSignificanceManagerModule::AddReferencedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 27 · prototype

```
void FSignificanceManagerModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0745.md#sym-744977)

Комментарий исходника

```
Begin FGCObject overrides
```

<a id="sym-744965"></a>

## FSignificanceManagerModule::GetReferencerName

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 28 · function

```
FString FSignificanceManagerModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSignificanceManagerModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TEXT("FSignificanceManagerModule")
```

<a id="sym-744966"></a>

## FSignificanceManagerModule::Get

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 35 · function

```
USignificanceManager * FSignificanceManagerModule::Get(const UWorld * World)
```

Возвращает результат WorldSignificanceManagers.FindRef с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–38

```
37 Возвращает WorldSignificanceManagers.FindRef(World)
```

<a id="sym-744967"></a>

## FSignificanceManagerModule::OnWorldInit

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 43 · prototype

```
void FSignificanceManagerModule::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0745.md#sym-744978)

Комментарий исходника

```
Callback function registered with global world delegates to instantiate significance manager when a game world is created
```

<a id="sym-744968"></a>

## FSignificanceManagerModule::OnWorldCleanup

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 46 · prototype

```
void FSignificanceManagerModule::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0745.md#sym-744979)

Комментарий исходника

```
Callback function registered with global world delegates to cleanup significance manager when a game world is destroyed
```

<a id="sym-744969"></a>

## FSignificanceManagerModule::OnShowDebugInfo

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 49 · prototype

```
void FSignificanceManagerModule::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0745.md#sym-744980)

Комментарий исходника

```
Callback function registered with HUD to supply debug info when ShowDebug SignificanceManager has been entered on the console
```

<a id="sym-744970"></a>

## FSignificanceManagerModule::PopulateAutoCompleteEntries

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 53 · prototype

```
void FSignificanceManagerModule::PopulateAutoCompleteEntries(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

[Разбор связанной реализации](symbols-0745.md#sym-744981)

Комментарий исходника

```
Callback function registered with Console to inject show debug auto complete command
```

<a id="sym-744971"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 64 · prototype

```
IMPLEMENT_MODULE(FSignificanceManagerModule,SignificanceManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-744972"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 75 · prototype

```
DEFINE_LOG_CATEGORY(LogSignificance)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-744973"></a>

## CompareBySignificanceAscending

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 77 · function

```
bool CompareBySignificanceAscending(const USignificanceManager::FManagedObjectInfo & A,const USignificanceManager::FManagedObjectInfo & B)
```

AST · строки 77–80

```
79 Возвращает A.GetSignificance() < B.GetSignificance()
```

<a id="sym-744974"></a>

## CompareBySignificanceDescending

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 82 · function

```
bool CompareBySignificanceDescending(const USignificanceManager::FManagedObjectInfo & A,const USignificanceManager::FManagedObjectInfo & B)
```

AST · строки 82–85

```
84 Возвращает A.GetSignificance() > B.GetSignificance()
```

<a id="sym-744975"></a>

## PickCompareBySignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 89 · function

```
CompareFunctionType & PickCompareBySignificance(const bool bAscending)
```

Границы Ctags · строки 89–92

```
91 Возвращает (bAscending ? CompareBySignificanceAscending : CompareBySignificanceDescending)
```

<a id="sym-744976"></a>

## FSignificanceManagerModule::StartupModule

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 97 · function

```
void FSignificanceManagerModule::StartupModule()
```

AST · строки 97–109

```
99 Вызывает FWorldDelegates::OnPreWorldInitialization.AddStatic(&FSignificanceManagerModule::OnWorldInit)
100 Вызывает FWorldDelegates::OnPostWorldCleanup.AddStatic(&FSignificanceManagerModule::OnWorldCleanup)
101 Если (!IsRunningDedicatedServer())
103   Вызывает AHUD::OnShowDebugInfo.AddStatic(&FSignificanceManagerModule::OnShowDebugInfo)
106 Ветка препроцессора — #if ALLOW_CONSOLE
107   Вызывает UConsole::RegisterConsoleAutoCompleteEntries.AddStatic(&FSignificanceManagerModule::PopulateAutoCompleteEntries)
```

<a id="sym-744977"></a>

## FSignificanceManagerModule::AddReferencedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 111 · function

```
void FSignificanceManagerModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 111–120

```
113 Перебор — for (auto& WorldSignificanceManagerPair : WorldSignificanceManagers)
115   Вызывает Collector.AddReferencedObject(WorldSignificanceManagerPair.Value, WorldSignificanceManagerPair.Key)
117 Объявляет — UClass* SignificanceManagerClassPtr = *SignificanceManagerClass;
118 Вызывает Collector.AddReferencedObject(SignificanceManagerClass.GetGCPtr())
119 Записывает в SignificanceManagerClass значение SignificanceManagerClassPtr
```

<a id="sym-744978"></a>

## FSignificanceManagerModule::OnWorldInit

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 122 · function

```
void FSignificanceManagerModule::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 122–140

```
124 Если (World->IsGameWorld())
126   Если (*SignificanceManagerClass == nullptr)
128     Записывает в SignificanceManagerClass значение LoadClass<USignificanceManager>(nullptr, *GetDefault<USignificanceManager>()->SignificanceManagerClassName.ToString())
131   Если (*SignificanceManagerClass != nullptr)
133     Объявляет — const USignificanceManager* ManagerToCreateDefault = SignificanceManagerClass->GetDefaultObject<USignificanceManager>();
134     Если ((ManagerToCreateDefault->bCreateOnServer && !IsRunningClientOnly()) || (ManagerToCreateDefault->bCreateOnClient && !IsRunningDedicatedServer()))
136       Вызывает WorldSignificanceManagers.Add(World, NewObject<USignificanceManager>(World, SignificanceManagerClass))
```

<a id="sym-744979"></a>

## FSignificanceManagerModule::OnWorldCleanup

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 142 · function

```
void FSignificanceManagerModule::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

Передаёт управление WorldSignificanceManagers.Remove с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает WorldSignificanceManagers.Remove(World)
```

<a id="sym-744980"></a>

## FSignificanceManagerModule::OnShowDebugInfo

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 147 · function

```
void FSignificanceManagerModule::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 147–157

```
149 Объявляет — static const FName NAME_SignificanceManager("SignificanceManager");
150 Если (Canvas && HUD->ShouldDisplayDebug(NAME_SignificanceManager))
152   Если (USignificanceManager* SignificanceManager = Get(HUD->GetWorld()))
154     Вызывает SignificanceManager->OnShowDebugInfo(HUD, Canvas, DisplayInfo, YL, YPos)
```

<a id="sym-744981"></a>

## FSignificanceManagerModule::PopulateAutoCompleteEntries

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 160 · function

```
void FSignificanceManagerModule::PopulateAutoCompleteEntries(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

AST · строки 160–170

```
162 Объявляет — const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>();
164 Вызывает AutoCompleteList.AddDefaulted()
166 Объявляет — FAutoCompleteCommand& AutoCompleteCommand = AutoCompleteList.Last();
167 Записывает в AutoCompleteCommand.Command значение TEXT("showdebug SIGNIFICANCEMANAGER")
168 Записывает в AutoCompleteCommand.Desc значение TEXT("Toggles display of significance manager calculations")
169 Записывает в AutoCompleteCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
```

<a id="sym-744982"></a>

## USignificanceManager::USignificanceManager

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 173 · function

```
USignificanceManager::USignificanceManager()
```

AST · строки 173–181

```
174 Инициализирует — : Super()
176 Записывает в SignificanceManagerClassName значение FSoftClassPath(GetClass())
178 Записывает в bCreateOnClient значение true
179 Записывает в bCreateOnServer значение true
180 Записывает в bSortSignificanceAscending значение false
```

<a id="sym-744983"></a>

## USignificanceManager::BeginDestroy

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 183 · function

```
void USignificanceManager::BeginDestroy()
```

AST · строки 183–195

```
185 Вызывает Super::BeginDestroy()
187 Перебор — for (const auto& ObjectToObjectInfoPair : ManagedObjects)
189   Операция — delete ObjectToObjectInfoPair.Value
191 Вызывает ManagedObjects.Reset()
192 Вызывает ManagedObjectsByTag.Reset()
193 Вызывает ObjArray.Reset()
194 Вызывает ObjWithSequentialPostWork.Reset()
```

<a id="sym-744984"></a>

## USignificanceManager::GetWorld

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 197 · function

```
UWorld * USignificanceManager::GetWorld() const
```

AST · строки 197–200

```
199 Возвращает CastChecked<UWorld>(GetOuter())
```

<a id="sym-744985"></a>

## USignificanceManager::RegisterObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 202 · function

```
void USignificanceManager::RegisterObject(UObject * Object,const FName Tag,FManagedObjectSignificanceFunction SignificanceFunction,USignificanceManager::EPostSignificanceType PostSignificanceType,FManagedObjectPostSignificanceFunction PostSignificanceFunction)
```

AST · строки 202–206

```
204 Объявляет — FManagedObjectInfo* ObjectInfo = new FManagedObjectInfo(Object, Tag, SignificanceFunction, PostSignificanceType, PostSignificanceFunction);
205 Вызывает RegisterManagedObject(ObjectInfo)
```

<a id="sym-744986"></a>

## USignificanceManager::RegisterManagedObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 208 · function

```
void USignificanceManager::RegisterManagedObject(FManagedObjectInfo * ObjectInfo)
```

AST · строки 208–280

```
210 Вызывает INC_DWORD_STAT(STAT_SignificanceManager_NumObjects)
211 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_RegisterObject)
213 Объявляет — UObject* Object = ObjectInfo->GetObject();
215 Вызывает check(Object)
216 Если (!ensureMsgf(!ManagedObjects.Contains(Object), TEXT("'%s' already added to significance manager. Original Tag: '%s' New Tag: '%s'"), *Object->GetName(), *ManagedObjects.FindChecked(Object)->GetTag().ToString(), *ObjectInfo->GetTag().ToString()))
218   Вызывает UE_LOGF(LogSignificance, Warning, "'%ls' already added to significance manager. Original Tag: '%ls' New Tag: '%ls'", *Object->GetName(), *ManagedObjects.FindChecked(Object)->GetTag().ToString(), *ObjectInfo->GetTag().ToString())
219   Операция — delete ObjectInfo
220   Завершает вызов без значения
223 Если (ObjectInfo->GetPostSignificanceType() == EPostSignificanceType::Sequential)
225   Вызывает ObjWithSequentialPostWork.Add({ ObjectInfo, ObjectInfo->GetSignificance() })
229 Если (Viewpoints.Num())
231   Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_InitialSignificanceUpdate)
232   Вызывает ObjectInfo->UpdateSignificance(Viewpoints,bSortSignificanceAscending)
234   Если (ObjectInfo->GetPostSignificanceType() == EPostSignificanceType::Sequential)
236     Вызывает ObjectInfo->PostSignificanceFunction(ObjectInfo, 1.f, ObjectInfo->GetSignificance(), false)
240 Вызывает ManagedObjects.Add(Object, ObjectInfo)
241 Вызывает ObjArray.Add(ObjectInfo)
242 Объявляет — TArray<FManagedObjectInfo*>& ManagedObjectInfos = ManagedObjectsByTag.FindOrAdd(ObjectInfo->GetTag());
244 Если (ManagedObjectInfos.Num() > 0)
247   Объявляет — int32 LowIndex = 0;
248   Объявляет — int32 HighIndex = ManagedObjectInfos.Num() - 1;
249   Объявляет — auto CompareFunction = PickCompareBySignificance(bSortSignificanceAscending);
250   Цикл с условием — while (true)
252     Объявляет — int32 MidIndex = LowIndex + (HighIndex - LowIndex) / 2;
253     Если (CompareFunction(*ObjectInfo, *ManagedObjectInfos[MidIndex]))
255       Если (LowIndex == MidIndex)
257         Вызывает ManagedObjectInfos.Insert(ObjectInfo, LowIndex)
258         Выходит из ближайшего цикла или switch — break;
260       Иначе
262         Записывает в HighIndex значение MidIndex - 1
265     Иначе
265       Если (LowIndex == HighIndex)
267         Вызывает ManagedObjectInfos.Insert(ObjectInfo, LowIndex + 1)
268         Выходит из ближайшего цикла или switch — break;
270       Иначе
272         Записывает в LowIndex значение MidIndex + 1
276 Иначе
278   Вызывает ManagedObjectInfos.Add(ObjectInfo)
```

<a id="sym-744987"></a>

## USignificanceManager::AddReferencedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 282 · function

```
void USignificanceManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 282–293

```
284 Вызывает Super::AddReferencedObjects(InThis, Collector)
286 Объявляет — USignificanceManager* This = CastChecked<USignificanceManager>(InThis);
289 Вызывает Collector.AllowEliminatingReferences(false)
291 Вызывает Collector.AddReferencedObjects<UObject, FManagedObjectInfo*>(This->ManagedObjects, This)
292 Вызывает Collector.AllowEliminatingReferences(true)
```

<a id="sym-744988"></a>

## USignificanceManager::UnregisterObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 295 · function

```
void USignificanceManager::UnregisterObject(UObject * Object)
```

AST · строки 295–332

```
297 Вызывает DEC_DWORD_STAT(STAT_SignificanceManager_NumObjects)
298 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_UnregisterObject)
300 Объявляет — FManagedObjectInfo* ObjectInfo;
301 Если (ManagedObjects.RemoveAndCopyValue(Object, ObjectInfo))
303   Если (ObjectInfo->GetPostSignificanceType() == EPostSignificanceType::Sequential)
305     Объявляет — const int32 Index = ObjWithSequentialPostWork.IndexOfByPredicate([ObjectInfo](const FSequentialPostWorkPair& WorkPair) { return WorkPair.ObjectInfo == ObjectInfo; });
306     Если (Index != -1)
308       Вызывает ObjWithSequentialPostWork.RemoveAtSwap(Index, EAllowShrinking::No)
312   Вызывает ObjArray.RemoveSingleSwap(ObjectInfo, EAllowShrinking::No)
314   Объявляет — TArray<FManagedObjectInfo*>& ObjectsWithTag = ManagedObjectsByTag.FindChecked(ObjectInfo->GetTag());
315   Если (ObjectsWithTag.Num() == 1)
317     Вызывает check(ObjectsWithTag[0] == ObjectInfo)
318     Вызывает ManagedObjectsByTag.Remove(ObjectInfo->GetTag())
320   Иначе
322     Вызывает ObjectsWithTag.RemoveSingle(ObjectInfo)
325   Если (ObjectInfo->PostSignificanceFunction)
327     Вызывает ObjectInfo->PostSignificanceFunction(ObjectInfo, ObjectInfo->Significance, 1.0f, true)
330   Операция — delete ObjectInfo
```

<a id="sym-744989"></a>

## USignificanceManager::UnregisterObject::__anon0acdebbc0102

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 305 · function

```
USignificanceManager::UnregisterObject::__anon0acdebbc0102(const FSequentialPostWorkPair& WorkPair)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [ObjectInfo]
305 Возвращает WorkPair.ObjectInfo == ObjectInfo
```

<a id="sym-744990"></a>

## USignificanceManager::UnregisterAll

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 334 · function

```
void USignificanceManager::UnregisterAll(FName Tag)
```

AST · строки 334–360

```
336 Если (TArray<FManagedObjectInfo*>* ObjectsWithTag = ManagedObjectsByTag.Find(Tag))
338   Перебор — for (FManagedObjectInfo* ManagedObj : *ObjectsWithTag)
340     Если (ManagedObj->GetPostSignificanceType() == EPostSignificanceType::Sequential)
342       Объявляет — const int32 Index = ObjWithSequentialPostWork.IndexOfByPredicate([ManagedObj](const FSequentialPostWorkPair& WorkPair) { return WorkPair.ObjectInfo == ManagedObj; });
343       Если (Index != -1)
345         Вызывает ObjWithSequentialPostWork.RemoveAtSwap(Index, EAllowShrinking::No)
349     Вызывает ObjArray.RemoveSingleSwap(ManagedObj, EAllowShrinking::No)
350     Вызывает ManagedObjects.Remove(ManagedObj->GetObject())
351     Если (ManagedObj->PostSignificanceFunction != nullptr)
353       Вызывает ManagedObj->PostSignificanceFunction(ManagedObj, ManagedObj->Significance, 1.0f, true)
356     Операция — delete ManagedObj
358   Вызывает ManagedObjectsByTag.Remove(Tag)
```

<a id="sym-744991"></a>

## USignificanceManager::UnregisterAll::__anon0acdebbc0202

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 342 · function

```
USignificanceManager::UnregisterAll::__anon0acdebbc0202(const FSequentialPostWorkPair& WorkPair)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — [ManagedObj]
342 Возвращает WorkPair.ObjectInfo == ManagedObj
```

<a id="sym-744992"></a>

## USignificanceManager::GetManagedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 362 · function

```
const TArray<USignificanceManager::FManagedObjectInfo * > & USignificanceManager::GetManagedObjects(const FName Tag) const
```

Границы Ctags · строки 362–371

```
364 Если (const TArray<FManagedObjectInfo*>* ObjectsWithTag = ManagedObjectsByTag.Find(Tag))
366   Возвращает *ObjectsWithTag
369 Объявляет — static const TArray<FManagedObjectInfo*> EmptySet;
370 Возвращает EmptySet
```

<a id="sym-744993"></a>

## USignificanceManager::GetManagedObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 373 · function

```
USignificanceManager::FManagedObjectInfo * USignificanceManager::GetManagedObject(UObject * Object) const
```

AST · строки 373–381

```
375 Если (const auto* Info = ManagedObjects.Find(Object))
377   Возвращает (*Info)
380 Возвращает nullptr
```

<a id="sym-744994"></a>

## USignificanceManager::GetManagedObject

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 383 · function

```
const USignificanceManager::USignificanceManager::FManagedObjectInfo * USignificanceManager::GetManagedObject(const UObject * Object) const
```

AST · строки 383–391

```
385 Если (const auto* Info = ManagedObjects.Find(Object))
387   Возвращает (*Info)
390 Возвращает nullptr
```

<a id="sym-744995"></a>

## USignificanceManager::GetManagedObjects

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 393 · function

```
void USignificanceManager::GetManagedObjects(TArray<USignificanceManager::FManagedObjectInfo * > & OutManagedObjects,bool bInSignificanceOrder) const
```

AST · строки 393–404

```
395 Вызывает OutManagedObjects.Reserve(ManagedObjects.Num())
396 Перебор — for (const TPair<FName, TArray<FManagedObjectInfo*>>& TagToObjectInfoArrayPair : ManagedObjectsByTag)
398   Вызывает OutManagedObjects.Append(TagToObjectInfoArrayPair.Value)
400 Если (bInSignificanceOrder)
402   Вызывает OutManagedObjects.Sort(PickCompareBySignificance(bSortSignificanceAscending))
```

<a id="sym-744996"></a>

## USignificanceManager::GetSignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 406 · function

```
float USignificanceManager::GetSignificance(const UObject * Object) const
```

AST · строки 406–415

```
408 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_SignificanceCheck)
409 Объявляет — float Significance = 0.f;
410 Если (const auto* Info = ManagedObjects.Find(Object))
412   Записывает в Significance значение (*Info)->GetSignificance()
414 Возвращает Significance
```

<a id="sym-744997"></a>

## USignificanceManager::QuerySignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 417 · function

```
bool USignificanceManager::QuerySignificance(const UObject * Object,float & OutSignificance) const
```

AST · строки 417–430

```
419 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_SignificanceCheck)
420 Если (const auto* Info = ManagedObjects.Find(Object))
422   Записывает в OutSignificance значение (*Info)->GetSignificance()
423   Возвращает true
425 Иначе
427   Записывает в OutSignificance значение 0.0f
428   Возвращает false
```

<a id="sym-744998"></a>

## USignificanceManager::Get

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 432 · function

```
USignificanceManager * USignificanceManager::Get(const UWorld * World)
```

Возвращает результат FSignificanceManagerModule::Get с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает FSignificanceManagerModule::Get(World)
```

<a id="sym-744999"></a>

## USignificanceManager::FManagedObjectInfo::UpdateSignificance

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 437 · function

```
void USignificanceManager::FManagedObjectInfo::UpdateSignificance(const TArray<FTransform> & InViewpoints,const bool bSortAscending)
```

Границы Ctags · строки 437–476

```
439 Объявляет — float OldSignificance = Significance;
440 Если (InViewpoints.Num())
442   Если (bSortAscending)
444     Записывает в Significance значение TNumericLimits<float>::Max()
445     Перебор — for (const FTransform& Viewpoint : InViewpoints)
447       Объявляет — const float ViewpointSignificance = SignificanceFunction(this, Viewpoint);
448       Если (ViewpointSignificance < Significance)
450         Записывает в Significance значение ViewpointSignificance
454   Иначе
456     Записывает в Significance значение TNumericLimits<float>::Lowest()
457     Перебор — for (const FTransform& Viewpoint : InViewpoints)
459       Объявляет — const float ViewpointSignificance = SignificanceFunction(this, Viewpoint);
460       Если (ViewpointSignificance > Significance)
462         Записывает в Significance значение ViewpointSignificance
467 Иначе
469   Записывает в Significance значение 0.f
472 Если (PostSignificanceType == EPostSignificanceType::Concurrent)
474   Вызывает PostSignificanceFunction(this, OldSignificance, Significance, false)
```

<a id="sym-745000"></a>

## USignificanceManager::Update

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/Private/SignificanceManager.cpp, строка 478 · function

```
void USignificanceManager::Update(TArrayView<const FTransform> InViewpoints)
```

AST · строки 478–523

```
480 Вызывает Viewpoints.Reset(InViewpoints.Num())
481 Вызывает Viewpoints.Append(InViewpoints.GetData(), InViewpoints.Num())
483 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_Update)
486 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_SignificanceUpdate)
489 Перебор — for (FSequentialPostWorkPair& SequentialPostWorkPair : ObjWithSequentialPostWork)
491   Записывает в SequentialPostWorkPair.OldSignificance значение SequentialPostWorkPair.ObjectInfo->GetSignificance()
496 Записывает в ObjArrayCopy значение ObjArray
497 Записывает в ObjWithSequentialPostWorkCopy значение ObjWithSequentialPostWork
499 Вызывает ParallelFor(ObjArrayCopy.Num(), [&](int32 Index) { FManagedObjectInfo* ObjectInfo = ObjArrayCopy[Index]; checkSlow(ObjectInfo->GetObject()->IsValidLowLevel()); ObjectInfo->UpdateSignificance(Viewpoints,bSortSignificanceAscending); })
509 Перебор — for (const FSequentialPostWorkPair& SequentialPostWorkPair : ObjWithSequentialPostWorkCopy)
511   Объявляет — FManagedObjectInfo* ObjectInfo = SequentialPostWorkPair.ObjectInfo;
512   Вызывает ObjectInfo->PostSignificanceFunction(ObjectInfo, SequentialPostWorkPair.OldSignificance, ObjectInfo->GetSignificance(), false)
517 Вызывает SCOPE_CYCLE_COUNTER(STAT_SignificanceManager_SignificanceSort)
518 Перебор — for (TPair<FName, TArray<FManagedObjectInfo*>>& TagToObjectInfoArrayPair : ManagedObjectsByTag)
520   Вызывает TagToObjectInfoArrayPair.Value.StableSort(PickCompareBySignificance(bSortSignificanceAscending))
```

