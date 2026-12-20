# Записи 1032001–1033000

[По модулям](README.md) · [Предыдущий том](symbols-1032.md) · [Следующий том](symbols-1034.md)

<a id="sym-1032001"></a>

## UE::EditorWidgets::IObjectNameEditSink::GetObjectDisplayName

Source/Editor/EditorWidgets/Public/IObjectNameEditSink.h, строка 21 · prototype

```
FText UE::EditorWidgets::IObjectNameEditSink::GetObjectDisplayName(UObject * Object) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032002"></a>

## UE::EditorWidgets::IObjectNameEditSink::IsObjectDisplayNameReadOnly

Source/Editor/EditorWidgets/Public/IObjectNameEditSink.h, строка 24 · function

```
bool UE::EditorWidgets::IObjectNameEditSink::IsObjectDisplayNameReadOnly(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-1032003"></a>

## UE::EditorWidgets::IObjectNameEditSink::SetObjectDisplayName

Source/Editor/EditorWidgets/Public/IObjectNameEditSink.h, строка 33 · function

```
bool UE::EditorWidgets::IObjectNameEditSink::SetObjectDisplayName(UObject * Object,FString DisplayName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1032004"></a>

## UE::EditorWidgets::IObjectNameEditSink::GetObjectNameTooltip

Source/Editor/EditorWidgets/Public/IObjectNameEditSink.h, строка 39 · prototype

```
FText UE::EditorWidgets::IObjectNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032005"></a>

## UE::EditorWidgets::IObjectNameEditSink::ObjectDisplayNameHasSuffix

Source/Editor/EditorWidgets/Public/IObjectNameEditSink.h, строка 42 · function

```
bool UE::EditorWidgets::IObjectNameEditSink::ObjectDisplayNameHasSuffix(const UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1032006"></a>

## UE::EditorWidgets::IObjectNameEditSink::GetObjectDisplayNameSuffix

Source/Editor/EditorWidgets/Public/IObjectNameEditSink.h, строка 48 · function

```
FText UE::EditorWidgets::IObjectNameEditSink::GetObjectDisplayNameSuffix(const UObject * Object) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FText()
```

<a id="sym-1032007"></a>

## ENUM_RANGE_BY_COUNT

Source/Editor/EditorWidgets/Public/ITransportControl.h, строка 41 · prototype

```
ENUM_RANGE_BY_COUNT(ETransportControlWidgetType,ETransportControlWidgetType::Custom)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1032008"></a>

## FTransportControlWidget::FTransportControlWidget

Source/Editor/EditorWidgets/Public/ITransportControl.h, строка 46 · function

```
FTransportControlWidget::FTransportControlWidget(ETransportControlWidgetType InWidgetType)
```

AST · строки 46–48

```
47 Инициализирует — : WidgetType(InWidgetType)
48 Пустое тело функции.
```

<a id="sym-1032009"></a>

## FTransportControlWidget::FTransportControlWidget

Source/Editor/EditorWidgets/Public/ITransportControl.h, строка 50 · function

```
FTransportControlWidget::FTransportControlWidget(FOnMakeTransportWidget InMakeCustomWidgetDelegate)
```

AST · строки 50–53

```
51 Инициализирует — : WidgetType(ETransportControlWidgetType::Custom) , MakeCustomWidgetDelegate(InMakeCustomWidgetDelegate)
53 Пустое тело функции.
```

<a id="sym-1032010"></a>

## FTransportControlArgs::FTransportControlArgs

Source/Editor/EditorWidgets/Public/ITransportControl.h, строка 64 · function

```
FTransportControlArgs::FTransportControlArgs()
```

AST · строки 64–79

```
65 Инициализирует — : OnForwardPlay() , OnRecord() , OnBackwardPlay() , OnForwardStep() , OnBackwardStep() , OnForwardEnd() , OnBackwardEnd() , OnToggleLooping() , OnGetLooping() , OnGetPlaybackMode() , OnTickPlayback() , OnGetRecording() , bAreButtonsFocusable(true) , OnGetRecordButtonVisibility()
79 Пустое тело функции.
```

<a id="sym-1032011"></a>

## UE::EditorWidgets::FObjectNameEditSinkRegistry::FObjectNameEditSinkRegistry

Source/Editor/EditorWidgets/Public/ObjectNameEditSinkRegistry.h, строка 20 · prototype

```
UE_API UE::EditorWidgets::FObjectNameEditSinkRegistry::FObjectNameEditSinkRegistry()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031614)

<a id="sym-1032012"></a>

## UE::EditorWidgets::FObjectNameEditSinkRegistry::RegisterObjectNameEditSink

Source/Editor/EditorWidgets/Public/ObjectNameEditSinkRegistry.h, строка 23 · prototype

```
UE_API void UE::EditorWidgets::FObjectNameEditSinkRegistry::RegisterObjectNameEditSink(const TSharedRef<IObjectNameEditSink> & NewSink)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031615)

Комментарий исходника

```
Registers an object name edit sink so it can provide a name editing interface for an object type.
```

<a id="sym-1032013"></a>

## UE::EditorWidgets::FObjectNameEditSinkRegistry::UnregisterObjectNameEditSink

Source/Editor/EditorWidgets/Public/ObjectNameEditSinkRegistry.h, строка 26 · prototype

```
UE_API void UE::EditorWidgets::FObjectNameEditSinkRegistry::UnregisterObjectNameEditSink(const TSharedRef<IObjectNameEditSink> & SinkToRemove)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031616)

Комментарий исходника

```
Unregisters a name edit sink. It will no longer provide a name editing interface for an object type.
```

<a id="sym-1032014"></a>

## UE::EditorWidgets::FObjectNameEditSinkRegistry::GetObjectNameEditSinkForClass

Source/Editor/EditorWidgets/Public/ObjectNameEditSinkRegistry.h, строка 29 · prototype

```
UE_API TSharedPtr<IObjectNameEditSink> UE::EditorWidgets::FObjectNameEditSinkRegistry::GetObjectNameEditSinkForClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031617)

Комментарий исходника

```
Gets the appropriate ObjectNameEditSink for the supplied class
```

<a id="sym-1032015"></a>

## SAssetDropTarget::DECLARE_DELEGATE_OneParam

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 32 · prototype

```
SAssetDropTarget::DECLARE_DELEGATE_OneParam(FOnAssetDropped,UObject *)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetDropped,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1032016"></a>

## SAssetDropTarget::DECLARE_DELEGATE_TwoParams

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 35 · prototype

```
SAssetDropTarget::DECLARE_DELEGATE_TwoParams(FOnAssetsDropped,const FDragDropEvent &,TArrayView<FAssetData>)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetsDropped,const FDragDropEvent &,TArrayView<FAssetData>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1032017"></a>

## SAssetDropTarget::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 38 · prototype

```
SAssetDropTarget::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsAssetAcceptableForDrop,const UObject *)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsAssetAcceptableForDrop,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1032018"></a>

## SAssetDropTarget::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 41 · prototype

```
SAssetDropTarget::DECLARE_DELEGATE_RetVal_OneParam(bool,FAreAssetsAcceptableForDrop,TArrayView<FAssetData>)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAreAssetsAcceptableForDrop,TArrayView<FAssetData>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1032019"></a>

## SAssetDropTarget::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 44 · prototype

```
SAssetDropTarget::DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsAssetAcceptableForDropWithReason,const UObject *,FText &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsAssetAcceptableForDropWithReason,const UObject *,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1032020"></a>

## SAssetDropTarget::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 47 · prototype

```
SAssetDropTarget::DECLARE_DELEGATE_RetVal_TwoParams(bool,FAreAssetsAcceptableForDropWithReason,TArrayView<FAssetData>,FText &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAreAssetsAcceptableForDropWithReason,TArrayView<FAssetData>,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1032021"></a>

## SAssetDropTarget::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 49 · function

```
SAssetDropTarget::SLATE_BEGIN_ARGS(SAssetDropTarget)
```

AST · строки 49–51

```
50 Инициализирует — : _bSupportsMultiDrop(false)
51 Пустое тело функции.
```

<a id="sym-1032022"></a>

## SAssetDropTarget::SLATE_DEFAULT_SLOT

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 53 · function

```
SAssetDropTarget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 53–74

```
67 Возвращает FOnAssetsDropped::CreateLambda([LegacyDelegate](const FDragDropEvent&, TArrayView<FAssetData> InAssets) { if (InAssets.Num() == 1) { LegacyDelegate.Execute(InAssets[0].GetAsset()); } })
```

<a id="sym-1032023"></a>

## SAssetDropTarget::SLATE_DEFAULT_SLOT::__anonb57c2dbb0102

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 68 · function

```
SAssetDropTarget::SLATE_DEFAULT_SLOT::__anonb57c2dbb0102(const FDragDropEvent&, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [LegacyDelegate]
69 Если (InAssets.Num() == 1)
71   Вызывает LegacyDelegate.Execute(InAssets[0].GetAsset())
```

<a id="sym-1032024"></a>

## SAssetDropTarget::ConvertObjectAcceptableDropDelegate

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 77 · function

```
SAssetDropTarget::ConvertObjectAcceptableDropDelegate(const FIsAssetAcceptableForDrop & LegacyDelegate)
```

AST · строки 77–88

```
79 Возвращает FAreAssetsAcceptableForDrop::CreateLambda([LegacyDelegate](TArrayView<FAssetData> InAssets) { if (InAssets.Num() == 1) { return LegacyDelegate.Execute(InAssets[0].GetAsset()); } return false; })
```

<a id="sym-1032025"></a>

## SAssetDropTarget::ConvertObjectAcceptableDropDelegate::__anonb57c2dbb0202

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 80 · function

```
SAssetDropTarget::ConvertObjectAcceptableDropDelegate::__anonb57c2dbb0202(TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 80–87

```
79 Захват лямбды — [LegacyDelegate]
81 Если (InAssets.Num() == 1)
83   Возвращает LegacyDelegate.Execute(InAssets[0].GetAsset())
86 Возвращает false
```

<a id="sym-1032026"></a>

## SAssetDropTarget::ConvertObjectAcceptableDropWithReasonDelegate

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 91 · function

```
SAssetDropTarget::ConvertObjectAcceptableDropWithReasonDelegate(const FIsAssetAcceptableForDropWithReason & LegacyDelegate)
```

AST · строки 91–103

```
93 Возвращает FAreAssetsAcceptableForDropWithReason::CreateLambda([LegacyDelegate](TArrayView<FAssetData> InAssets, FText& OutText) { if (InAssets.Num() == 1) { return LegacyDelegate.Execute(InAssets[0].GetAsset(), OutText); } OutText = NSLOCTEXT("SAssetDropTarget", "NoDroppedArgs", "No valid objects were dropped."); return false; })
```

<a id="sym-1032027"></a>

## SAssetDropTarget::ConvertObjectAcceptableDropWithReasonDelegate::__anonb57c2dbb0302

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 94 · function

```
SAssetDropTarget::ConvertObjectAcceptableDropWithReasonDelegate::__anonb57c2dbb0302(TArrayView<FAssetData> InAssets, FText& OutText)
```

Лямбда AST · строки 94–102

```
93 Захват лямбды — [LegacyDelegate]
95 Если (InAssets.Num() == 1)
97   Возвращает LegacyDelegate.Execute(InAssets[0].GetAsset(), OutText)
100 Записывает в OutText значение NSLOCTEXT("SAssetDropTarget", "NoDroppedArgs", "No valid objects were dropped.")
101 Возвращает false
```

<a id="sym-1032028"></a>

## SAssetDropTarget::SLATE_END_ARGS

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 105 · prototype

```
5.0,"Use FAreAssetsAcceptableForDropWithReason instead.",FIsAssetAcceptableForDropWithReason,OnIsAssetAcceptableForDropWithReason,OnAreAssetsAcceptableForDropWithReason,ConvertObjectAcceptableDropWithReasonDelegate SAssetDropTarget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1032029"></a>

## SAssetDropTarget::OnDropped

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 110 · prototype

```
UE_API FReply SAssetDropTarget::OnDropped(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031649)

<a id="sym-1032030"></a>

## SAssetDropTarget::OnAllowDrop

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 111 · prototype

```
UE_API bool SAssetDropTarget::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031650)

<a id="sym-1032031"></a>

## SAssetDropTarget::OnIsRecognized

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 112 · prototype

```
UE_API bool SAssetDropTarget::OnIsRecognized(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031651)

<a id="sym-1032032"></a>

## SAssetDropTarget::OnDragLeave

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 113 · prototype

```
UE_API void SAssetDropTarget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031652)

<a id="sym-1032033"></a>

## SAssetDropTarget::GetDroppedAssets

Source/Editor/EditorWidgets/Public/SAssetDropTarget.h, строка 116 · prototype

```
UE_API TArray<FAssetData> SAssetDropTarget::GetDroppedAssets(TSharedPtr<FDragDropOperation> DragDropOperation,bool & bOutRecognizedEvent) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031653)

<a id="sym-1032034"></a>

## FAssetSearchBoxSuggestion::MakeSimpleSuggestion

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 51 · function

```
FAssetSearchBoxSuggestion FAssetSearchBoxSuggestion::MakeSimpleSuggestion(FString InSuggestionString)
```

AST · строки 51–57

```
53 Объявляет — FAssetSearchBoxSuggestion SimpleSuggestion;
54 Записывает в SimpleSuggestion.SuggestionString значение MoveTemp(InSuggestionString)
55 Записывает в SimpleSuggestion.DisplayName значение FText::FromString(SimpleSuggestion.SuggestionString)
56 Возвращает SimpleSuggestion
```

<a id="sym-1032035"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 61 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnAssetSearchBoxSuggestionFilter,const FText &,TArray<FAssetSearchBoxSuggestion> &,FText &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetSearchBoxSuggestionFilter,const FText &,TArray<FAssetSearchBoxSuggestion> &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1032036"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 64 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnAssetSearchBoxSuggestionChosen,const FText &,const FString &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnAssetSearchBoxSuggestionChosen,const FText &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1032037"></a>

## SAssetSearchBox::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 75 · function

```
SAssetSearchBox::SLATE_BEGIN_ARGS(SAssetSearchBox)
```

AST · строки 75–86

```
76 Инициализирует — : _SuggestionListPlacement( MenuPlacement_BelowAnchor ) , _OnTextChanged() , _OnTextCommitted() , _InitialText() , _HintText() , _PossibleSuggestions(TArray<FAssetSearchBoxSuggestion>()) , _DelayChangeNotificationsWhileTyping( false ) , _MustMatchPossibleSuggestions( false ) , _ShowSearchHistory(false) , _SuggestionListHeight(250.f)
86 Пустое тело функции.
```

<a id="sym-1032038"></a>

## SAssetSearchBox::SLATE_ARGUMENT

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 89 · prototype

```
SAssetSearchBox::SLATE_ARGUMENT(EMenuPlacement,SuggestionListPlacement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Where to place the suggestion list
```

<a id="sym-1032039"></a>

## SAssetSearchBox::SetText

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 144 · prototype

```
UE_API void SAssetSearchBox::SetText(const TAttribute<FText> & InNewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031659)

Комментарий исходника

```
Sets the text string currently being edited
```

<a id="sym-1032040"></a>

## SAssetSearchBox::GetText

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 147 · prototype

```
UE_API FText SAssetSearchBox::GetText() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031660)

Комментарий исходника

```
Get the text string currently being edited
```

<a id="sym-1032041"></a>

## SAssetSearchBox::SetError

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 150 · prototype

```
UE_API void SAssetSearchBox::SetError(const FText & InError)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031661)

Комментарий исходника

```
Set or clear the current error reporting information for this search box
```

<a id="sym-1032042"></a>

## SAssetSearchBox::SetError

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 151 · prototype

```
UE_API void SAssetSearchBox::SetError(const FString & InError)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031662)

<a id="sym-1032043"></a>

## SAssetSearchBox::SetOnSaveSearchHandler

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 154 · prototype

```
UE_API void SAssetSearchBox::SetOnSaveSearchHandler(SFilterSearchBox::FOnSaveSearchClicked InOnSaveSearchHandler)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031681)

Комментарий исходника

```
Show a + button next to the current search and set the handler for when that is clicked
```

<a id="sym-1032044"></a>

## SAssetSearchBox::OnPreviewKeyDown

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 157 · prototype

```
UE_API FReply SAssetSearchBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031663)

Комментарий исходника

```
SWidget implementation
```

<a id="sym-1032045"></a>

## SAssetSearchBox::SupportsKeyboardFocus

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 158 · prototype

```
UE_API bool SAssetSearchBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031665)

<a id="sym-1032046"></a>

## SAssetSearchBox::HasKeyboardFocus

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 159 · prototype

```
UE_API bool SAssetSearchBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031666)

<a id="sym-1032047"></a>

## SAssetSearchBox::OnFocusReceived

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 160 · prototype

```
UE_API FReply SAssetSearchBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031667)

<a id="sym-1032048"></a>

## SAssetSearchBox::HandleKeyDown

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 171 · prototype

```
UE_API FReply SAssetSearchBox::HandleKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031664)

Комментарий исходника

```
First chance handler for key down events to the editable text widget
```

<a id="sym-1032049"></a>

## SAssetSearchBox::HandleTextChanged

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 174 · prototype

```
UE_API void SAssetSearchBox::HandleTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031668)

Комментарий исходника

```
Handler for when text in the editable text box changed
```

<a id="sym-1032050"></a>

## SAssetSearchBox::HandleTextCommitted

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 177 · prototype

```
UE_API void SAssetSearchBox::HandleTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031669)

Комментарий исходника

```
Handler for when text in the editable text box changed
```

<a id="sym-1032051"></a>

## SAssetSearchBox::OnSelectionChanged

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 180 · prototype

```
UE_API void SAssetSearchBox::OnSelectionChanged(TSharedPtr<FSuggestionListEntry> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031671)

Комментарий исходника

```
Called by SListView when the selection changes in the suggestion list
```

<a id="sym-1032052"></a>

## SAssetSearchBox::MakeSuggestionListItemWidget

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 183 · prototype

```
UE_API TSharedRef<ITableRow> SAssetSearchBox::MakeSuggestionListItemWidget(TSharedPtr<FSuggestionListEntry> Suggestion,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031672)

Комментарий исходника

```
Makes the widget for a suggestion message in the list view
```

<a id="sym-1032053"></a>

## SAssetSearchBox::GetHighlightText

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 186 · prototype

```
UE_API FText SAssetSearchBox::GetHighlightText() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031673)

Комментарий исходника

```
Gets the text to highlight in the suggestion list
```

<a id="sym-1032054"></a>

## SAssetSearchBox::UpdateSuggestionList

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 189 · prototype

```
UE_API void SAssetSearchBox::UpdateSuggestionList()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031674)

Комментарий исходника

```
Updates and shows or hides the suggestion list
```

<a id="sym-1032055"></a>

## SAssetSearchBox::FocusEditBox

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 192 · prototype

```
UE_API void SAssetSearchBox::FocusEditBox()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031675)

Комментарий исходника

```
Sets the focus to the InputText box
```

<a id="sym-1032056"></a>

## SAssetSearchBox::GetSelectedSuggestion

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 195 · prototype

```
UE_API TSharedPtr<FSuggestionListEntry> SAssetSearchBox::GetSelectedSuggestion() const
```

Комментарий исходника

```
Returns the currently selected suggestion
```

<a id="sym-1032057"></a>

## SAssetSearchBox::DefaultSuggestionFilterImpl

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 198 · prototype

```
UE_API void SAssetSearchBox::DefaultSuggestionFilterImpl(const FText & SearchText,TArray<FAssetSearchBoxSuggestion> & PossibleSuggestions,FText & SuggestionHighlightText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031677)

Комментарий исходника

```
Default implementation of OnAssetSearchBoxSuggestionFilter, if no external implementation is provided
```

<a id="sym-1032058"></a>

## SAssetSearchBox::DefaultSuggestionChosenImpl

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 201 · prototype

```
UE_API FText SAssetSearchBox::DefaultSuggestionChosenImpl(const FText & SearchText,const FString & Suggestion)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031679)

Комментарий исходника

```
Default implementation of OnAssetSearchBoxSuggestionChosen, if no external implementation is provided
```

<a id="sym-1032059"></a>

## SAssetSearchBox::GetSuggestionListWidth

Source/Editor/EditorWidgets/Public/SAssetSearchBox.h, строка 204 · prototype

```
UE_API FOptionalSize SAssetSearchBox::GetSuggestionListWidth() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031680)

Комментарий исходника

```
Returns the width for the suggestion list
```

<a id="sym-1032060"></a>

## SDropTarget::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 37 · prototype

```
SDropTarget::DECLARE_DELEGATE_RetVal_OneParam(bool,FVerifyDrag,TSharedPtr<FDragDropOperation>)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FVerifyDrag,TSharedPtr<FDragDropOperation>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1032061"></a>

## SDropTarget::DECLARE_DELEGATE_OneParam

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 38 · prototype

```
SDropTarget::DECLARE_DELEGATE_OneParam(FOnDragAction,const FDragDropEvent &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDragAction,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1032062"></a>

## SDropTarget::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 39 · prototype

```
SDropTarget::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnDropDeprecated,TSharedPtr<FDragDropOperation>)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDropDeprecated,TSharedPtr<FDragDropOperation>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1032063"></a>

## SDropTarget::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 41 · function

```
SDropTarget::SLATE_BEGIN_ARGS(SDropTarget)
```

AST · строки 41–49

```
42 Инициализирует — : _ValidColor(FStyleColors::AccentBlue) , _InvalidColor(FStyleColors::Error) , _VerticalImage(FAppStyle::GetBrush("WideDash.Vertical")) , _HorizontalImage(FAppStyle::GetBrush("WideDash.Horizontal")) , _BackgroundImage(FAppStyle::GetBrush("DropTarget.Background")) , _bOnlyRecognizeOnDragEnter(false) , _bUseAllowDropCache(false)
49 Пустое тело функции.
```

<a id="sym-1032064"></a>

## SDropTarget::BackgroundColor

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 52 · function

```
FArguments & SDropTarget::BackgroundColor(const FLinearColor & InBackgroundColor)
```

Возвращает результат Me без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает Me()
```

<a id="sym-1032065"></a>

## SDropTarget::BackgroundColorHover

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 58 · function

```
FArguments & SDropTarget::BackgroundColorHover(const FLinearColor & InBackgroundColor)
```

Возвращает результат Me без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–61

```
60 Возвращает Me()
```

<a id="sym-1032066"></a>

## SDropTarget::SLATE_DEFAULT_SLOT

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 63 · function

```
SDropTarget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 63–98

```
89 Возвращает FOnDrop::CreateLambda([LegacyDelegate](const FGeometry&, const FDragDropEvent& DragDropEvent) { if (LegacyDelegate.IsBound()) { return LegacyDelegate.Execute(DragDropEvent.GetOperation()); } return FReply::Unhandled(); })
```

<a id="sym-1032067"></a>

## SDropTarget::SLATE_DEFAULT_SLOT::__anonce3c411b0102

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 90 · function

```
SDropTarget::SLATE_DEFAULT_SLOT::__anonce3c411b0102(const FGeometry&, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [LegacyDelegate]
91 Если (LegacyDelegate.IsBound())
93   Возвращает LegacyDelegate.Execute(DragDropEvent.GetOperation())
96 Возвращает FReply::Unhandled()
```

<a id="sym-1032068"></a>

## SDropTarget::SLATE_END_ARGS

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 100 · prototype

```
5.0,"Use OnDropped instead.",FOnDropDeprecated,OnDrop,OnDropped,ConvertOnDropFn SDropTarget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1032069"></a>

## SDropTarget::ClearAllowDropCache

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 104 · function

```
void SDropTarget::ClearAllowDropCache()
```

Передаёт управление AllowDropCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает AllowDropCache.Reset()
```

<a id="sym-1032070"></a>

## SDropTarget::AllowDrop

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 111 · prototype

```
UE_API bool SDropTarget::AllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031686)

<a id="sym-1032071"></a>

## SDropTarget::OnAllowDrop

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 113 · prototype

```
UE_API bool SDropTarget::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031687)

<a id="sym-1032072"></a>

## SDropTarget::OnIsRecognized

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 114 · prototype

```
UE_API bool SDropTarget::OnIsRecognized(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031688)

<a id="sym-1032073"></a>

## SDropTarget::Tick

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 116 · prototype

```
UE_API void SDropTarget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031689)

<a id="sym-1032074"></a>

## SDropTarget::OnDragOver

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 119 · prototype

```
UE_API FReply SDropTarget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031685)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1032075"></a>

## SDropTarget::OnDrop

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 120 · prototype

```
UE_API FReply SDropTarget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031690)

<a id="sym-1032076"></a>

## SDropTarget::OnDragEnter

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 121 · prototype

```
UE_API void SDropTarget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031691)

<a id="sym-1032077"></a>

## SDropTarget::OnDragLeave

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 122 · prototype

```
UE_API void SDropTarget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031692)

<a id="sym-1032078"></a>

## SDropTarget::OnPaint

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 123 · prototype

```
UE_API int32 SDropTarget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031693)

<a id="sym-1032079"></a>

## SDropTarget::GetDragOverlayVisibility

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 127 · prototype

```
UE_API EVisibility SDropTarget::GetDragOverlayVisibility() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031684)

Комментарий исходника

```
@return Visibility of the overlay text when dragging is occurring.
```

<a id="sym-1032080"></a>

## SDropTarget::GetBackgroundBrightness

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 130 · prototype

```
UE_API FSlateColor SDropTarget::GetBackgroundBrightness() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031683)

Комментарий исходника

```
Get the brightness on the background.
```

<a id="sym-1032081"></a>

## SDropTarget::IsDragOver

Source/Editor/EditorWidgets/Public/SDropTarget.h, строка 133 · function

```
bool SDropTarget::IsDragOver() const
```

AST · строки 133–133

```
133 Возвращает bIsDragOver
```

<a id="sym-1032082"></a>

## SEnumComboBox::DECLARE_DELEGATE_TwoParams

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 27 · prototype

```
SEnumComboBox::DECLARE_DELEGATE_TwoParams(FOnEnumSelectionChanged,int32,ESelectInfo::Type)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEnumSelectionChanged,int32,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1032083"></a>

## SEnumComboBox::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 31 · function

```
SEnumComboBox::SLATE_BEGIN_ARGS(SEnumComboBox)
```

AST · строки 31–38

```
32 Инициализирует — : _CurrentValue() , _ContentPadding(FMargin(4.0, 2.0)) , _ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) , _ButtonStyle(nullptr) , _TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) , _bForceBitFlags(false)
38 Пустое тело функции.
```

<a id="sym-1032084"></a>

## SEnumComboBox::SLATE_ATTRIBUTE

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 40 · prototype

```
SEnumComboBox::SLATE_ATTRIBUTE(int32,CurrentValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1032085"></a>

## SEnumComboBox::GetCurrentValueText

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 56 · prototype

```
UE_API FText SEnumComboBox::GetCurrentValueText() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031695)

<a id="sym-1032086"></a>

## SEnumComboBox::GetCurrentValueTooltip

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 57 · prototype

```
UE_API FText SEnumComboBox::GetCurrentValueTooltip() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031696)

<a id="sym-1032087"></a>

## SEnumComboBox::OnGetMenuContent

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 58 · prototype

```
UE_API TSharedRef<SWidget> SEnumComboBox::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031697)

<a id="sym-1032088"></a>

## SEnumComboBox::FEnumInfo::FEnumInfo

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 64 · prototype

```
SEnumComboBox::FEnumInfo::FEnumInfo()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1032089"></a>

## SEnumComboBox::FEnumInfo::FEnumInfo

Source/Editor/EditorWidgets/Public/SEnumCombo.h, строка 65 · function

```
SEnumComboBox::FEnumInfo::FEnumInfo(const int32 InIndex,const int32 InValue,const FText InDisplayName,const FText InTooltipText)
```

AST · строки 65–67

```
66 Инициализирует — : Index(InIndex), Value(InValue), DisplayName(InDisplayName), TooltipText(InTooltipText)
67 Пустое тело функции.
```

<a id="sym-1032090"></a>

## SInputChord::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SInputChord.h, строка 20 · function

```
SInputChord::SLATE_BEGIN_ARGS(SInputChord)
```

AST · строки 20–23

```
21 Инициализирует — : _InputLabelStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText"))) , _ActionLabelStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText")))
23 Пустое тело функции.
```

<a id="sym-1032091"></a>

## SInputChord::SLATE_ARGUMENT

Source/Editor/EditorWidgets/Public/SInputChord.h, строка 25 · prototype

```
SInputChord::SLATE_ARGUMENT(const FSlateBrush *,Icon)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The Icon should be derived from an FInputChord, usually a keyboard or mouse icon.
```

<a id="sym-1032092"></a>

## SInputChord::MakeForInputChord

Source/Editor/EditorWidgets/Public/SInputChord.h, строка 42 · prototype

```
UE_API TSharedRef<SInputChord> SInputChord::MakeForInputChord(const FInputChord & InInputChord,const FText & InActionLabel={ })
```

[Разбор связанной реализации](symbols-1032.md#sym-1031701)

Комментарий исходника

```
Create an SInputChord widget for the given InputChord and (optional) ActionLabel. The InputLabel (ie. "Ctrl + C") is derived from the InputChord.
```

<a id="sym-1032093"></a>

## SInputChord::MakeForCommandInfo

Source/Editor/EditorWidgets/Public/SInputChord.h, строка 45 · prototype

```
UE_API TSharedRef<SInputChord> SInputChord::MakeForCommandInfo(const FUICommandInfo & InCommandInfo,const EMultipleKeyBindingIndex InKeyBindingIndex=EMultipleKeyBindingIndex::Primary)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031702)

Комментарий исходника

```
Create an SInputChord widget for the given CommandInfo. Optionally, provide a KeyBindingIndex for commands with multiple bindings.
```

<a id="sym-1032094"></a>

## SInputChord::GetIconForInputChord

Source/Editor/EditorWidgets/Public/SInputChord.h, строка 48 · prototype

```
UE_API const FSlateBrush * SInputChord::GetIconForInputChord(const FInputChord & InInputChord)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031703)

<a id="sym-1032095"></a>

## SMetaDataView::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SMetaDataView.h, строка 26 · function

```
SMetaDataView::SLATE_BEGIN_ARGS(SMetaDataView)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1032096"></a>

## SMetaDataView::SLATE_END_ARGS

Source/Editor/EditorWidgets/Public/SMetaDataView.h, строка 27 · prototype

```
SMetaDataView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1032097"></a>

## SMetaDataView::OnGenerateRow

Source/Editor/EditorWidgets/Public/SMetaDataView.h, строка 40 · prototype

```
UE_API TSharedRef<ITableRow> SMetaDataView::OnGenerateRow(const TSharedPtr<FMetaDataLine> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031711)

<a id="sym-1032098"></a>

## SPopoutTabInlineContent::DECLARE_DELEGATE_RetVal

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 25 · prototype

```
SPopoutTabInlineContent::DECLARE_DELEGATE_RetVal(bool,FOnIsPoppedOut)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsPoppedOut). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1032099"></a>

## SPopoutTabInlineContent::CreateToggleButton

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 29 · prototype

```
UE_API TSharedRef<SButton> SPopoutTabInlineContent::CreateToggleButton(const TSharedRef<SPopoutTabInlineContent> & InOwner,const FText & InTooltipText=NSLOCTEXT ("ToolWidgets","PopoutTabInlineContentToolTip","Open this content in its own tab window"),const FSlateBrush * const InIconBrush=FAppStyle::GetBrush (TEXT ("Profiler.EventGraph.ExpandSelection")))
```

[Разбор связанной реализации](symbols-1032.md#sym-1031739)

Комментарий исходника

```
Constructs a default toggle button that can be used to pop out or pop in the content
```

<a id="sym-1032100"></a>

## SPopoutTabInlineContent::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 33 · function

```
SPopoutTabInlineContent::SLATE_BEGIN_ARGS(SPopoutTabInlineContent)
```

AST · строки 33–50

```
34 Инициализирует — : _ContentHAlign(HAlign_Center) , _ContentVAlign(VAlign_Center) , _TabManager(nullptr) , _TabId(NAME_None) , _TabDisplayName(FText::GetEmpty()) , _TabIcon() , _TabRole(ETabRole::NomadTab) , _TabGroup(nullptr) , _Autosize(false) , _AutosizeWhenFloating(false) , _CanDragToPopout(false) , _ShowDragBorder(true) , _HideDockTabStackTab(false) , _InitiallyPoppedOut(false) , _OnPopoutStateChanged() , _OnGetMenuContent()
50 Пустое тело функции.
```

<a id="sym-1032101"></a>

## SPopoutTabInlineContent::SLATE_DEFAULT_SLOT

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 52 · prototype

```
SPopoutTabInlineContent::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Inline content to pop out
```

<a id="sym-1032102"></a>

## SPopoutTabInlineContent::Construct

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 92 · prototype

```
UE_API void SPopoutTabInlineContent::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031738)

<a id="sym-1032103"></a>

## SPopoutTabInlineContent::OnCursorQuery

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 95 · prototype

```
UE_API FCursorReply SPopoutTabInlineContent::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031756)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1032104"></a>

## SPopoutTabInlineContent::OnMouseButtonDown

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 96 · prototype

```
UE_API FReply SPopoutTabInlineContent::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031757)

<a id="sym-1032105"></a>

## SPopoutTabInlineContent::OnMouseButtonUp

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 97 · prototype

```
UE_API FReply SPopoutTabInlineContent::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031758)

<a id="sym-1032106"></a>

## SPopoutTabInlineContent::OnMouseLeave

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 98 · prototype

```
UE_API void SPopoutTabInlineContent::OnMouseLeave(const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031759)

<a id="sym-1032107"></a>

## SPopoutTabInlineContent::OnDragDetected

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 99 · prototype

```
UE_API FReply SPopoutTabInlineContent::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031760)

<a id="sym-1032108"></a>

## SPopoutTabInlineContent::IsPoppedOut

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 107 · prototype

```
UE_API bool SPopoutTabInlineContent::IsPoppedOut() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031742)

Комментарий исходника

```
Checks whether the inline content is currently popped out as a tab window.

@return True if the content is popped out, otherwise false.
```

<a id="sym-1032109"></a>

## SPopoutTabInlineContent::Popout

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 117 · prototype

```
UE_API void SPopoutTabInlineContent::Popout(const bool bInPopout)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031743)

Комментарий исходника

```
Modifies the popout state of the inline content.
Popping out the content detaches it from its current container and moves it to a new tab window,
while turning off the popout state reattaches it to its original container.

@param bInPopout If true, the content is popped out to a separate tab window.
                 If false, the content is returned to its original container.
```

<a id="sym-1032110"></a>

## SPopoutTabInlineContent::TogglePopout

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 122 · prototype

```
UE_API void SPopoutTabInlineContent::TogglePopout()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031744)

Комментарий исходника

```
Toggles the popout state of the inline content. Switches the content between its popped-out and embedded states.
```

<a id="sym-1032111"></a>

## SPopoutTabInlineContent::GetTabManager

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 126 · prototype

```
TSharedPtr<FTabManager> SPopoutTabInlineContent::GetTabManager() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031745)

Комментарий исходника

```
Gets the passed in tab manager or the global tab manager none was passed or null
```

<a id="sym-1032112"></a>

## SPopoutTabInlineContent::IsUniqueTabId

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 129 · prototype

```
bool SPopoutTabInlineContent::IsUniqueTabId() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031746)

Комментарий исходника

```
Checks if the passed in tab Id is unique and does not conflict with any other existing tabs
```

<a id="sym-1032113"></a>

## SPopoutTabInlineContent::RegisterTab

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 131 · prototype

```
void SPopoutTabInlineContent::RegisterTab()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031747)

<a id="sym-1032114"></a>

## SPopoutTabInlineContent::UnregisterTab

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 132 · prototype

```
void SPopoutTabInlineContent::UnregisterTab()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031748)

<a id="sym-1032115"></a>

## SPopoutTabInlineContent::SpawnTab

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 134 · prototype

```
TSharedRef<SDockTab> SPopoutTabInlineContent::SpawnTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031749)

<a id="sym-1032116"></a>

## SPopoutTabInlineContent::CloseTab

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 135 · prototype

```
void SPopoutTabInlineContent::CloseTab()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031750)

<a id="sym-1032117"></a>

## SPopoutTabInlineContent::OnTabActivated

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 137 · prototype

```
void SPopoutTabInlineContent::OnTabActivated(const TSharedRef<SDockTab> InDockTab,const ETabActivationCause InActivationCause)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031751)

<a id="sym-1032118"></a>

## SPopoutTabInlineContent::OnTabClosed

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 138 · prototype

```
void SPopoutTabInlineContent::OnTabClosed(const TSharedRef<SDockTab> InDockTab)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031752)

<a id="sym-1032119"></a>

## SPopoutTabInlineContent::OnTabRelocated

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 139 · prototype

```
void SPopoutTabInlineContent::OnTabRelocated()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031753)

<a id="sym-1032120"></a>

## SPopoutTabInlineContent::OnTabForegrounded

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 140 · prototype

```
void SPopoutTabInlineContent::OnTabForegrounded(const TSharedPtr<SDockTab> InNewTab,const TSharedPtr<SDockTab> InPreviousTab)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031754)

<a id="sym-1032121"></a>

## SPopoutTabInlineContent::CreateDefaultMenuContent

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 142 · prototype

```
TSharedRef<SWidget> SPopoutTabInlineContent::CreateDefaultMenuContent()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031761)

<a id="sym-1032122"></a>

## SPopoutTabInlineContent::GetContentVisibility

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 144 · prototype

```
EVisibility SPopoutTabInlineContent::GetContentVisibility() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031762)

<a id="sym-1032123"></a>

## SPopoutTabInlineContent::GetContentBorderVisibility

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 145 · prototype

```
EVisibility SPopoutTabInlineContent::GetContentBorderVisibility() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031763)

<a id="sym-1032124"></a>

## SPopoutTabInlineContent::RegisterAutoSizeTimer

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 147 · prototype

```
void SPopoutTabInlineContent::RegisterAutoSizeTimer(const TSharedPtr<SDockTab> & InDockTab=nullptr)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031764)

<a id="sym-1032125"></a>

## SPopoutTabInlineContent::UnregisterAutoSizeTimer

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 148 · prototype

```
void SPopoutTabInlineContent::UnregisterAutoSizeTimer()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031766)

<a id="sym-1032126"></a>

## SPopoutTabInlineContent::HandleAutoSizeWindowTimer

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 149 · prototype

```
EActiveTimerReturnType SPopoutTabInlineContent::HandleAutoSizeWindowTimer(const double InCurrentTime,const float InDeltaTime,const TWeakPtr<SDockTab> InWeakTab)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031767)

<a id="sym-1032127"></a>

## SPopoutTabInlineContent::TryHideStackTab

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 152 · prototype

```
void SPopoutTabInlineContent::TryHideStackTab()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031768)

<a id="sym-1032128"></a>

## SPopoutTabInlineContent::BroadcastPopoutStateChanged

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 154 · prototype

```
void SPopoutTabInlineContent::BroadcastPopoutStateChanged(const bool bInNewPoppedOut)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031769)

<a id="sym-1032129"></a>

## SPopoutTabInlineContent::RestoreInlineContent

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 156 · prototype

```
void SPopoutTabInlineContent::RestoreInlineContent()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031770)

<a id="sym-1032130"></a>

## SPopoutTabInlineContent::SubscribeToTabForegrounded

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 158 · prototype

```
void SPopoutTabInlineContent::SubscribeToTabForegrounded()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031771)

<a id="sym-1032131"></a>

## SPopoutTabInlineContent::UnsubscribeFromTabForegrounded

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 159 · prototype

```
void SPopoutTabInlineContent::UnsubscribeFromTabForegrounded()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031772)

<a id="sym-1032132"></a>

## SPopoutTabInlineContent::IsTabFloating

Source/Editor/EditorWidgets/Public/SPopoutTabInlineContent.h, строка 162 · prototype

```
bool SPopoutTabInlineContent::IsTabFloating(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031773)

Комментарий исходника

```
@return True if the tab is popped out and the tab is undocked
```

<a id="sym-1032133"></a>

## STemplateStringEditableTextBox::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 20 · function

```
STemplateStringEditableTextBox::SLATE_BEGIN_ARGS(STemplateStringEditableTextBox)
```

AST · строки 20–24

```
21 Инициализирует — : _Style(nullptr) , _AllowMultiLine(false) , _IsReadOnly(false)
24 Пустое тело функции.
```

<a id="sym-1032134"></a>

## STemplateStringEditableTextBox::SLATE_STYLE_ARGUMENT

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 26 · prototype

```
STemplateStringEditableTextBox::SLATE_STYLE_ARGUMENT(FEditableTextBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The styling of the textbox.
```

<a id="sym-1032135"></a>

## STemplateStringEditableTextBox::GetText

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 62 · prototype

```
FText STemplateStringEditableTextBox::GetText() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031775)

Комментарий исходника

```
@return Text contents based on current state
```

<a id="sym-1032136"></a>

## STemplateStringEditableTextBox::GetBorderImage

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 64 · prototype

```
const FSlateBrush * STemplateStringEditableTextBox::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031776)

<a id="sym-1032137"></a>

## STemplateStringEditableTextBox::GetForegroundColor

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 65 · prototype

```
FSlateColor STemplateStringEditableTextBox::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031777)

<a id="sym-1032138"></a>

## STemplateStringEditableTextBox::SetStyle

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 67 · prototype

```
void STemplateStringEditableTextBox::SetStyle(const FEditableTextBoxStyle * InStyle)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031778)

<a id="sym-1032139"></a>

## STemplateStringEditableTextBox::SetError

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 69 · prototype

```
void STemplateStringEditableTextBox::SetError(const FText & InError) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031779)

<a id="sym-1032140"></a>

## STemplateStringEditableTextBox::HasKeyboardFocus

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 71 · prototype

```
bool STemplateStringEditableTextBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031780)

<a id="sym-1032141"></a>

## STemplateStringEditableTextBox::OnFocusReceived

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 72 · prototype

```
FReply STemplateStringEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031781)

<a id="sym-1032142"></a>

## STemplateStringEditableTextBox::OnKeyDown

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 73 · prototype

```
FReply STemplateStringEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031782)

<a id="sym-1032143"></a>

## STemplateStringEditableTextBox::ValidateTokenizedText

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 75 · prototype

```
bool STemplateStringEditableTextBox::ValidateTokenizedText(const FText & InTokenizedText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031783)

<a id="sym-1032144"></a>

## STemplateStringEditableTextBox::ValidateTokenBraces

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 76 · prototype

```
bool STemplateStringEditableTextBox::ValidateTokenBraces(const FText & InTokenizedText,FText & OutError)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031784)

<a id="sym-1032145"></a>

## STemplateStringEditableTextBox::ValidateTokenArgs

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 77 · prototype

```
bool STemplateStringEditableTextBox::ValidateTokenArgs(const FText & InTokenizedText,FText & OutError)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031786)

<a id="sym-1032146"></a>

## STemplateStringEditableTextBox::ParseArgs

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 79 · prototype

```
bool STemplateStringEditableTextBox::ParseArgs(const FString & InTokenizedTextString,TArray<FString> & OutArgs)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031788)

<a id="sym-1032147"></a>

## STemplateStringEditableTextBox::OnEditableTextChanged

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 81 · prototype

```
void STemplateStringEditableTextBox::OnEditableTextChanged(const FText & InTokenizedText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031789)

<a id="sym-1032148"></a>

## STemplateStringEditableTextBox::OnEditableTextCommitted

Source/Editor/EditorWidgets/Public/STemplateStringEditableTextBox.h, строка 82 · prototype

```
void STemplateStringEditableTextBox::OnEditableTextCommitted(const FText & InTokenizedText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031790)

<a id="sym-1032149"></a>

## IEditableTextProperty::~IEditableTextProperty

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 63 · prototype

```
IEditableTextProperty::~IEditableTextProperty()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1032150"></a>

## IEditableTextProperty::IsMultiLineText

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 66 · prototype

```
bool IEditableTextProperty::IsMultiLineText() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032151"></a>

## IEditableTextProperty::IsPassword

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 69 · prototype

```
bool IEditableTextProperty::IsPassword() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032152"></a>

## IEditableTextProperty::IsReadOnly

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 72 · prototype

```
bool IEditableTextProperty::IsReadOnly() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032153"></a>

## IEditableTextProperty::IsDefaultValue

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 75 · prototype

```
bool IEditableTextProperty::IsDefaultValue() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032154"></a>

## IEditableTextProperty::GetToolTipText

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 78 · prototype

```
FText IEditableTextProperty::GetToolTipText() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032155"></a>

## IEditableTextProperty::GetNumTexts

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 81 · prototype

```
int32 IEditableTextProperty::GetNumTexts() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032156"></a>

## IEditableTextProperty::GetText

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 84 · prototype

```
FText IEditableTextProperty::GetText(const int32 InIndex) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032157"></a>

## IEditableTextProperty::SetText

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 87 · prototype

```
void IEditableTextProperty::SetText(const int32 InIndex,const FText & InText)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032158"></a>

## IEditableTextProperty::IsValidText

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 90 · prototype

```
bool IEditableTextProperty::IsValidText(const FText & InText,FText & OutErrorMsg) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032159"></a>

## IEditableTextProperty::GetStableTextId

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 94 · prototype

```
void IEditableTextProperty::GetStableTextId(const int32 InIndex,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032160"></a>

## IEditableTextProperty::StaticStableTextId

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 100 · prototype

```
void IEditableTextProperty::StaticStableTextId(UObject * InObject,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031791)

Комментарий исходника

```
Get the localization ID we should use for the given object, and the given text instance
```

<a id="sym-1032161"></a>

## IEditableTextProperty::StaticStableTextId

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 103 · prototype

```
void IEditableTextProperty::StaticStableTextId(UPackage * InPackage,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031792)

Комментарий исходника

```
Get the localization ID we should use for the given package, and the given text instance
```

<a id="sym-1032162"></a>

## STextPropertyEditableStringTableReference::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 110 · function

```
STextPropertyEditableStringTableReference::SLATE_BEGIN_ARGS(STextPropertyEditableStringTableReference)
```

AST · строки 110–114

```
111 Инициализирует — : _ComboStyle(&FCoreStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox")) , _ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) , _AllowUnlink(false)
114 Пустое тело функции.
```

<a id="sym-1032163"></a>

## STextPropertyEditableStringTableReference::Construct

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 126 · prototype

```
UE_API void STextPropertyEditableStringTableReference::Construct(const FArguments & Arguments,const TSharedRef<IEditableTextProperty> & InEditableTextProperty)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031793)

<a id="sym-1032164"></a>

## STextPropertyEditableStringTableReference::GetTableIdAndKey

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 135 · prototype

```
UE_API void STextPropertyEditableStringTableReference::GetTableIdAndKey(FName & OutTableId,FString & OutKey) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031803)

<a id="sym-1032165"></a>

## STextPropertyEditableStringTableReference::SetTableIdAndKey

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 136 · prototype

```
UE_API void STextPropertyEditableStringTableReference::SetTableIdAndKey(const FName InTableId,const FString & InKey)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031804)

<a id="sym-1032166"></a>

## STextPropertyEditableStringTableReference::OnOptionsFilterTextChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 138 · prototype

```
UE_API void STextPropertyEditableStringTableReference::OnOptionsFilterTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031796)

<a id="sym-1032167"></a>

## STextPropertyEditableStringTableReference::OnKeysFilterTextChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 139 · prototype

```
UE_API void STextPropertyEditableStringTableReference::OnKeysFilterTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031797)

<a id="sym-1032168"></a>

## STextPropertyEditableStringTableReference::OnGetStringTableComboOptions

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 141 · prototype

```
UE_API TSharedRef<SWidget> STextPropertyEditableStringTableReference::OnGetStringTableComboOptions()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031798)

<a id="sym-1032169"></a>

## STextPropertyEditableStringTableReference::OnGenerateStringTableComboOption

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 142 · prototype

```
UE_API TSharedRef<class ITableRow> STextPropertyEditableStringTableReference::OnGenerateStringTableComboOption(TSharedPtr<FAvailableStringTable> InItem,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031800)

<a id="sym-1032170"></a>

## STextPropertyEditableStringTableReference::OnGetStringTableKeyOptions

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 143 · prototype

```
UE_API TSharedRef<SWidget> STextPropertyEditableStringTableReference::OnGetStringTableKeyOptions()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031801)

<a id="sym-1032171"></a>

## STextPropertyEditableStringTableReference::OnGenerateStringTableKeyOption

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 144 · prototype

```
UE_API TSharedRef<class ITableRow> STextPropertyEditableStringTableReference::OnGenerateStringTableKeyOption(TSharedPtr<FString> InItem,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031802)

<a id="sym-1032172"></a>

## STextPropertyEditableStringTableReference::OnStringTableComboChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 146 · prototype

```
UE_API void STextPropertyEditableStringTableReference::OnStringTableComboChanged(TSharedPtr<FAvailableStringTable> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031805)

<a id="sym-1032173"></a>

## STextPropertyEditableStringTableReference::UpdateStringTableComboOptions

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 147 · prototype

```
UE_API void STextPropertyEditableStringTableReference::UpdateStringTableComboOptions()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031807)

<a id="sym-1032174"></a>

## STextPropertyEditableStringTableReference::GetStringTableComboContent

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 148 · prototype

```
UE_API FText STextPropertyEditableStringTableReference::GetStringTableComboContent() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031813)

<a id="sym-1032175"></a>

## STextPropertyEditableStringTableReference::GetStringTableComboToolTip

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 149 · prototype

```
UE_API FText STextPropertyEditableStringTableReference::GetStringTableComboToolTip() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031814)

<a id="sym-1032176"></a>

## STextPropertyEditableStringTableReference::OnKeyComboChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 151 · prototype

```
UE_API void STextPropertyEditableStringTableReference::OnKeyComboChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031815)

<a id="sym-1032177"></a>

## STextPropertyEditableStringTableReference::UpdateStringTableKeyOptions

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 152 · prototype

```
UE_API void STextPropertyEditableStringTableReference::UpdateStringTableKeyOptions()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031816)

<a id="sym-1032178"></a>

## STextPropertyEditableStringTableReference::GetKeyComboContent

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 153 · prototype

```
UE_API FText STextPropertyEditableStringTableReference::GetKeyComboContent() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031819)

<a id="sym-1032179"></a>

## STextPropertyEditableStringTableReference::GetKeyComboToolTip

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 154 · prototype

```
UE_API FText STextPropertyEditableStringTableReference::GetKeyComboToolTip() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031820)

<a id="sym-1032180"></a>

## STextPropertyEditableStringTableReference::IsUnlinkEnabled

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 156 · prototype

```
UE_API bool STextPropertyEditableStringTableReference::IsUnlinkEnabled() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031821)

<a id="sym-1032181"></a>

## STextPropertyEditableStringTableReference::OnUnlinkClicked

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 157 · prototype

```
UE_API FReply STextPropertyEditableStringTableReference::OnUnlinkClicked()
```

[Разбор связанной реализации](symbols-1032.md#sym-1031822)

<a id="sym-1032182"></a>

## STextPropertyEditableTextBox::SLATE_BEGIN_ARGS

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 181 · function

```
STextPropertyEditableTextBox::SLATE_BEGIN_ARGS(STextPropertyEditableTextBox)
```

AST · строки 181–189

```
182 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) , _Font() , _ForegroundColor() , _WrapTextAt(0.0f) , _AutoWrapText(false) , _MinDesiredWidth() , _MaxDesiredHeight(300.0f)
189 Пустое тело функции.
```

<a id="sym-1032183"></a>

## STextPropertyEditableTextBox::Construct

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 207 · prototype

```
UE_API void STextPropertyEditableTextBox::Construct(const FArguments & Arguments,const TSharedRef<IEditableTextProperty> & InEditableTextProperty)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031826)

<a id="sym-1032184"></a>

## STextPropertyEditableTextBox::SupportsKeyboardFocus

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 208 · prototype

```
UE_API bool STextPropertyEditableTextBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031829)

<a id="sym-1032185"></a>

## STextPropertyEditableTextBox::OnFocusReceived

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 209 · prototype

```
UE_API FReply STextPropertyEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031830)

<a id="sym-1032186"></a>

## STextPropertyEditableTextBox::GetDesiredWidth

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 212 · prototype

```
UE_API void STextPropertyEditableTextBox::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031828)

<a id="sym-1032187"></a>

## STextPropertyEditableTextBox::CanEdit

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 213 · prototype

```
UE_API bool STextPropertyEditableTextBox::CanEdit() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031831)

<a id="sym-1032188"></a>

## STextPropertyEditableTextBox::IsCultureInvariantFlagEnabled

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 214 · prototype

```
UE_API bool STextPropertyEditableTextBox::IsCultureInvariantFlagEnabled() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031832)

<a id="sym-1032189"></a>

## STextPropertyEditableTextBox::IsSourceTextReadOnly

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 215 · prototype

```
UE_API bool STextPropertyEditableTextBox::IsSourceTextReadOnly() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031833)

<a id="sym-1032190"></a>

## STextPropertyEditableTextBox::IsIdentityReadOnly

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 216 · prototype

```
UE_API bool STextPropertyEditableTextBox::IsIdentityReadOnly() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031834)

<a id="sym-1032191"></a>

## STextPropertyEditableTextBox::GetToolTipText

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 217 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031835)

<a id="sym-1032192"></a>

## STextPropertyEditableTextBox::IsTextLocalizable

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 218 · prototype

```
UE_API bool STextPropertyEditableTextBox::IsTextLocalizable() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031827)

<a id="sym-1032193"></a>

## STextPropertyEditableTextBox::GetTextValue

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 220 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetTextValue() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031836)

<a id="sym-1032194"></a>

## STextPropertyEditableTextBox::OnTextChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 221 · prototype

```
UE_API void STextPropertyEditableTextBox::OnTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031837)

<a id="sym-1032195"></a>

## STextPropertyEditableTextBox::OnTextCommitted

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 222 · prototype

```
UE_API void STextPropertyEditableTextBox::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031838)

<a id="sym-1032196"></a>

## STextPropertyEditableTextBox::SetTextError

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 223 · prototype

```
UE_API void STextPropertyEditableTextBox::SetTextError(const FText & InErrorMsg)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031839)

<a id="sym-1032197"></a>

## STextPropertyEditableTextBox::GetNamespaceValue

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 225 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetNamespaceValue() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031840)

<a id="sym-1032198"></a>

## STextPropertyEditableTextBox::OnNamespaceChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 226 · prototype

```
UE_API void STextPropertyEditableTextBox::OnNamespaceChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031841)

<a id="sym-1032199"></a>

## STextPropertyEditableTextBox::OnNamespaceCommitted

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 227 · prototype

```
UE_API void STextPropertyEditableTextBox::OnNamespaceCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031842)

<a id="sym-1032200"></a>

## STextPropertyEditableTextBox::GetKeyValue

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 229 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetKeyValue() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031843)

<a id="sym-1032201"></a>

## STextPropertyEditableTextBox::OnKeyChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 231 · prototype

```
UE_API void STextPropertyEditableTextBox::OnKeyChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031844)

<a id="sym-1032202"></a>

## STextPropertyEditableTextBox::OnKeyCommitted

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 232 · prototype

```
UE_API void STextPropertyEditableTextBox::OnKeyCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031845)

<a id="sym-1032203"></a>

## STextPropertyEditableTextBox::GetPackageValue

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 234 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetPackageValue() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031846)

<a id="sym-1032204"></a>

## STextPropertyEditableTextBox::GetDevNotesValue

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 237 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetDevNotesValue() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031847)

<a id="sym-1032205"></a>

## STextPropertyEditableTextBox::OnDevNotesCommitted

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 238 · prototype

```
UE_API void STextPropertyEditableTextBox::OnDevNotesCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031848)

<a id="sym-1032206"></a>

## STextPropertyEditableTextBox::GetLocalizableCheckState

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 240 · prototype

```
UE_API ECheckBoxState STextPropertyEditableTextBox::GetLocalizableCheckState() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031849)

<a id="sym-1032207"></a>

## STextPropertyEditableTextBox::HandleLocalizableCheckStateChanged

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 242 · prototype

```
UE_API void STextPropertyEditableTextBox::HandleLocalizableCheckStateChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031850)

<a id="sym-1032208"></a>

## STextPropertyEditableTextBox::GetAdvancedTextSettingsComboToolTip

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 244 · prototype

```
UE_API FText STextPropertyEditableTextBox::GetAdvancedTextSettingsComboToolTip() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031851)

<a id="sym-1032209"></a>

## STextPropertyEditableTextBox::GetAdvancedTextSettingsComboImage

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 245 · prototype

```
UE_API const FSlateBrush * STextPropertyEditableTextBox::GetAdvancedTextSettingsComboImage() const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031852)

<a id="sym-1032210"></a>

## STextPropertyEditableTextBox::IsValidIdentity

Source/Editor/EditorWidgets/Public/STextPropertyEditableTextBox.h, строка 247 · prototype

```
UE_API bool STextPropertyEditableTextBox::IsValidIdentity(const FText & InIdentity,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031853)

<a id="sym-1032211"></a>

## IMPLEMENT_MODULE

Source/Editor/EnvironmentLightingViewer/Private/EnvironmentLightingModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FEnvironmentLightingViewerModule,EnvironmentLightingViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1032212"></a>

## CreateEnvLightTab

Source/Editor/EnvironmentLightingViewer/Private/EnvironmentLightingModule.cpp, строка 32 · function

```
TSharedRef<SDockTab> CreateEnvLightTab(const FSpawnTabArgs & Args)
```

AST · строки 32–39

```
34 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SEnvironmentLightingViewer) ]
```

<a id="sym-1032213"></a>

## FEnvironmentLightingViewerModule::StartupModule

Source/Editor/EnvironmentLightingViewer/Private/EnvironmentLightingModule.cpp, строка 43 · function

```
void FEnvironmentLightingViewerModule::StartupModule()
```

AST · строки 43–52

```
45 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(EnvironmentLightingViewerModule::EnvironmentLightingViewerApp, FOnSpawnTab::CreateStatic(&CreateEnvLightTab))//TODO picker tab .SetDisplayName(NSLOCTEXT("EnvironmentLightingViewerApp", "TabTitle", "EnvironmentLighting Viewer")) .SetTooltipText(NSLOCTEXT("EnvironmentLightingViewerApp", "TooltipText", "Environment lighting window.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassViewer.TabIcon"))
```

<a id="sym-1032214"></a>

## FEnvironmentLightingViewerModule::ShutdownModule

Source/Editor/EnvironmentLightingViewer/Private/EnvironmentLightingModule.cpp, строка 54 · function

```
void FEnvironmentLightingViewerModule::ShutdownModule()
```

AST · строки 54–68

```
56 Если (FSlateApplication::IsInitialized())
58   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(EnvironmentLightingViewerModule::EnvironmentLightingViewerApp)
62 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
64 Если (SettingsModule)
66   Вызывает SettingsModule->UnregisterSettings("Project", "Editor", "EnvironmentLightingViewer")
```

<a id="sym-1032215"></a>

## FEnvironmentLightingViewerModule::CreateEnvironmentLightingViewer

Source/Editor/EnvironmentLightingViewer/Private/EnvironmentLightingModule.cpp, строка 70 · function

```
TSharedRef<SWidget> FEnvironmentLightingViewerModule::CreateEnvironmentLightingViewer()
```

Возвращает результат SNew с аргументами SEnvironmentLightingViewer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает SNew(SEnvironmentLightingViewer)
```

<a id="sym-1032216"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorEnvironmentLightingViewer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1032217"></a>

## SEnvironmentLightingViewer::Construct

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEnvironmentLightingViewer::Construct(const FArguments & InArgs)
```

AST · строки 37–231

```
39 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
41 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
42 Объявляет — FDetailsViewArgs DetailsViewArgs;
43 Записывает в DetailsViewArgs.bAllowSearch значение true
44 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ComponentsAndActorsUseNameArea
46 Цикл — for (int i = 0; i < ENVLIGHT_MAX_DETAILSVIEWS; ++i)
48   Записывает в DetailsViews[i] значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
49   Вызывает DetailsViews[i]->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SEnvironmentLightingViewer::GetIsPropertyVisible))
50   Вызывает DetailsViews[i]->SetDisableCustomDetailLayouts(true)
52 Записывает в DefaultForegroundColor значение DetailsViews[0]->GetColorAndOpacity()
54 Записывает в CheckBoxAtmosphericLightsOnly значение SNew(SCheckBox) .Padding(5.0f) .ToolTipText(LOCTEXT("CheckBoxAtmosphericLightsOnlyToolTip", "Wether to only present atmospheric lights."))
58 Вызывает ComboBoxDetailFilterOptions.Add(MakeShared<FString>(LOCTEXT("FilterMinimal", "Minimal").ToString()))
59 Вызывает ComboBoxDetailFilterOptions.Add(MakeShared<FString>(LOCTEXT("FilterNormal", "Normal").ToString()))
60 Вызывает ComboBoxDetailFilterOptions.Add(MakeShared<FString>(LOCTEXT("FilterNormalAdv", "Normal+Advanced").ToString()))
62 Записывает в SelectedComboBoxDetailFilterOptions значение 0
63 Записывает в ComboBoxDetailFilter значение SNew(SComboBox<TSharedPtr<FString>>) .ToolTipText(LOCTEXT("ComboBoxDetailFilterTooTip", "Select the amount of details desired.")) .OptionsSource(&ComboBoxDetailFilterOptions) .InitiallySelectedItem(ComboBoxDetailFilterOptions[SelectedComboBoxDetailFilterOptions]) .OnSelectionChanged(this, &SEnvironmentLightingViewer::ComboBoxDetailFilterWidgetSelectionChanged) .OnGenerateWidget(this, &SEnvironmentLightingViewer::ComboBoxDetailFilterWidget) [ SNew(STextBlock) .Text(this, &SEnvironmentLightingViewer::GetSelectedComboBoxDetailFilterTextLabel) ]
74 Объявляет — uint32 Zero = 0;
75 Записывает в ButtonCreateSkyLight значение SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SEnvironmentLightingViewer::OnButtonCreateSkyLight) .Text(LOCTEXT("CreateSkyLight", "Create Sky Light"))
79 Записывает в ButtonCreateAtmosphericLight0 значение SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SEnvironmentLightingViewer::OnButtonCreateDirectionalLight, Zero) .Text(LOCTEXT("CreateAtmosphericLight0", "Create Directional Light"))
83 Записывает в ButtonCreateSkyAtmosphere значение SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SEnvironmentLightingViewer::OnButtonCreateSkyAtmosphere) .Text(LOCTEXT("CreateSkyAtmosphere", "Create Sky Atmosphere"))
87 Записывает в ButtonCreateVolumetricCloud значение SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SEnvironmentLightingViewer::OnButtonCreateVolumetricCloud) .Text(LOCTEXT("CreateVolumetricCloud", "Create Volumetric Cloud"))
91 Записывает в ButtonCreateHeightFog значение SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SEnvironmentLightingViewer::OnButtonCreateHeightFog) .Text(LOCTEXT("CreateHeightFog", "Create Height Fog"))
96 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("AtmosphericLightsOnly", "Only show atmospheric lights  ")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ CheckBoxAtmosphericLightsOnly->AsShared() ] ] +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ComboBoxDetailFilter->AsShared() ] +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ButtonCreateSkyLight->AsShared() ] +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ButtonCreateAtmosphericLight0->AsShared() ] +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ButtonCreateSkyAtmosphere->AsShared() ] +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ButtonCreateVolumetricCloud->AsShared() ] +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ButtonCreateHeightFog->AsShared() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SSeparator) .Thickness(5.f) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() //.AutoHeight() // Cannot use that otherwise scrollbars disapear. .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ScrollBarAlwaysVisible(false) + SScrollBox::Slot() [ SNew(SWrapBox) .UseAllottedSize(true) .PreferredSize(384.0f) +SWrapBox::Slot() .FillLineWhenSizeLessThan(384) .Padding(5.0f, 20.0f, 5.0f, 20.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ DetailsViews[0]->AsShared() ] +SWrapBox::Slot() .Padding(5.0f, 20.0f, 5.0f, 20.0f) .FillLineWhenSizeLessThan(384) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ DetailsViews[1]->AsShared() ] +SWrapBox::Slot() .Padding(5.0f, 20.0f, 5.0f, 20.0f) .FillLineWhenSizeLessThan(384) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ DetailsViews[2]->AsShared() ] +SWrapBox::Slot() .Padding(5.0f, 20.0f, 5.0f, 20.0f) .FillLineWhenSizeLessThan(384) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ DetailsViews[3]->AsShared() ] +SWrapBox::Slot() .Padding(5.0f, 20.0f, 5.0f, 20.0f) .FillLineWhenSizeLessThan(384) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ DetailsViews[4]->AsShared() ] ] ] ]
```

<a id="sym-1032218"></a>

## SEnvironmentLightingViewer::GetContent

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 234 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SEnvironmentLightingViewer::GetContent()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает SharedThis(this)
```

<a id="sym-1032219"></a>

## SEnvironmentLightingViewer::~SEnvironmentLightingViewer

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 239 · function

```
SEnvironmentLightingViewer::~SEnvironmentLightingViewer()
```

AST · строки 239–248

```
241 Цикл — for (int i = 0; i < ENVLIGHT_MAX_DETAILSVIEWS; ++i)
243   Если (DetailsViews[i].IsValid())
245     Вызывает DetailsViews[i].Reset()
```

<a id="sym-1032220"></a>

## SEnvironmentLightingViewer::Tick

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 250 · function

```
void SEnvironmentLightingViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 250–361

```
252 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
253 Если (!World)
255   Завершает вызов без значения
258 Объявляет — int NumDetailsView = 0;
260 Объявляет — auto GetAtmosphericLight = [&](const uint8 DesiredLightIndex) { UDirectionalLightComponent* SelectedAtmosphericLight = nullptr; float SelectedLightLuminance = 0.0f; for (TObjectIterator<UDirectionalLightComponent> ComponentIt; ComponentIt; ++ComponentIt) { if (ComponentIt->GetWorld() == World && ComponentIt->IsRenderStateCreated()) { UDirectionalLightComponent* AtmosphericLight = *ComponentIt; if ((CheckBoxAtmosphericLightsOnly->IsChecked() && !AtmosphericLight->IsUsedAsAtmosphereSunLight()) || AtmosphericLight->GetAtmosphereSunLightIndex() != DesiredLightIndex || !AtmosphericLight->GetVisibleFlag() /*|| AtmosphericLight->*/) continue; float LightLuminance = AtmosphericLight->GetColoredLightBrightness().GetLuminance(); if (!SelectedAtmosphericLight || // Set it if null SelectedLightLuminance < LightLuminance) // Or choose the brightest atmospheric light { SelectedAtmosphericLight = AtmosphericLight; } } } return SelectedAtmosphericLight; };
286 Объявляет — FLinearColor DirLightColor = DefaultForegroundColor + FLinearColor(1.0f, 1.0f, 0.0f, 0.0f);
287 Объявляет — FLinearColor SkyLightColor = DefaultForegroundColor + FLinearColor(0.0f, 1.0f, 1.0f, 0.0f);
288 Объявляет — FLinearColor SkyAtmosColor = DefaultForegroundColor + FLinearColor(0.0f, 0.0f, 1.0f, 0.0f);
289 Объявляет — FLinearColor VolCloudColor = DefaultForegroundColor;
291 Объявляет — auto AddComponentDetailView = [&](auto* InComponent, const char* ComponentName, FLinearColor& ColorAndOpacity) { if (InComponent) { DetailsViews[NumDetailsView]->SetObject(InComponent); NumDetailsView++; } };
300 Объявляет — UDirectionalLightComponent* AtmosphericLight0 = GetAtmosphericLight(0);
301 Вызывает AddComponentDetailView(AtmosphericLight0, "Directional Light 0", DirLightColor)
302 Вызывает ButtonCreateAtmosphericLight0->SetVisibility(AtmosphericLight0 ? EVisibility::Collapsed : EVisibility::Visible)
304 Объявляет — USkyLightComponent* SkyLightComp = nullptr;
305 Цикл — for (TObjectIterator<USkyLightComponent> ComponentIt; ComponentIt; ++ComponentIt)
307   Если (ComponentIt->GetWorld() == World && ComponentIt->IsRenderStateCreated())
309     Записывает в SkyLightComp значение *ComponentIt
310     Выходит из ближайшего цикла или switch — break;
313 Вызывает AddComponentDetailView(SkyLightComp, "Sky Light", SkyLightColor)
314 Вызывает ButtonCreateSkyLight->SetVisibility(SkyLightComp ? EVisibility::Collapsed : EVisibility::Visible)
316 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComp = nullptr;
317 Цикл — for (TObjectIterator<USkyAtmosphereComponent> ComponentIt; ComponentIt; ++ComponentIt)
319   Если (ComponentIt->GetWorld() == World && ComponentIt->IsRenderStateCreated())
321     Записывает в SkyAtmosphereComp значение *ComponentIt
322     Выходит из ближайшего цикла или switch — break;
325 Вызывает AddComponentDetailView(SkyAtmosphereComp, "Sky Atmosphere", SkyAtmosColor)
326 Вызывает ButtonCreateSkyAtmosphere->SetVisibility(SkyAtmosphereComp ? EVisibility::Collapsed : EVisibility::Visible)
328 Объявляет — UVolumetricCloudComponent* VolumetricCloudComp = nullptr;
329 Цикл — for (TObjectIterator<UVolumetricCloudComponent> ComponentIt; ComponentIt; ++ComponentIt)
331   Если (ComponentIt->GetWorld() == World && ComponentIt->IsRenderStateCreated())
333     Записывает в VolumetricCloudComp значение *ComponentIt
334     Выходит из ближайшего цикла или switch — break;
337 Вызывает AddComponentDetailView(VolumetricCloudComp, "Volumetric Cloud", VolCloudColor)
338 Вызывает ButtonCreateVolumetricCloud->SetVisibility(VolumetricCloudComp ? EVisibility::Collapsed : EVisibility::Visible)
340 Объявляет — UExponentialHeightFogComponent* HeightFogComp = nullptr;
341 Цикл — for (TObjectIterator<UExponentialHeightFogComponent> ComponentIt; ComponentIt; ++ComponentIt)
343   Если (ComponentIt->GetWorld() == World && ComponentIt->IsRenderStateCreated())
345     Записывает в HeightFogComp значение *ComponentIt
346     Выходит из ближайшего цикла или switch — break;
349 Вызывает AddComponentDetailView(HeightFogComp, "Height Fog", VolCloudColor)
350 Вызывает ButtonCreateHeightFog->SetVisibility(HeightFogComp ? EVisibility::Collapsed : EVisibility::Visible)
352 Цикл — for (int i = NumDetailsView; i < ENVLIGHT_MAX_DETAILSVIEWS; ++i)
356   Если (DetailsViews[i]->GetSelectedObjects().Num() > 0)
358     Вызывает DetailsViews[i]->SetObject(nullptr)
```

<a id="sym-1032221"></a>

## SEnvironmentLightingViewer::Tick::__anona6cd2b920102

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 261 · function

```
SEnvironmentLightingViewer::Tick::__anona6cd2b920102(const uint8 DesiredLightIndex)
```

Лямбда AST · строки 261–284

```
260 Захват лямбды — [&]
262 Объявляет — UDirectionalLightComponent* SelectedAtmosphericLight = nullptr;
263 Объявляет — float SelectedLightLuminance = 0.0f;
264 Цикл — for (TObjectIterator<UDirectionalLightComponent> ComponentIt; ComponentIt; ++ComponentIt)
266   Если (ComponentIt->GetWorld() == World && ComponentIt->IsRenderStateCreated())
268     Объявляет — UDirectionalLightComponent* AtmosphericLight = *ComponentIt;
270     Если ((CheckBoxAtmosphericLightsOnly->IsChecked() && !AtmosphericLight->IsUsedAsAtmosphereSunLight()) || AtmosphericLight->GetAtmosphereSunLightIndex() != DesiredLightIndex || !AtmosphericLight->GetVisibleFlag() /*|| AtmosphericLight->*/)
273       Переходит к следующей итерации — continue;
275     Объявляет — float LightLuminance = AtmosphericLight->GetColoredLightBrightness().GetLuminance();
276     Если (!SelectedAtmosphericLight || // Set it if null SelectedLightLuminance < LightLuminance)
279       Записывает в SelectedAtmosphericLight значение AtmosphericLight
283 Возвращает SelectedAtmosphericLight
```

<a id="sym-1032222"></a>

## SEnvironmentLightingViewer::Tick::__anona6cd2b920202

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 292 · function

```
SEnvironmentLightingViewer::Tick::__anona6cd2b920202(auto* InComponent, const char* ComponentName, FLinearColor& ColorAndOpacity)
```

Лямбда AST · строки 292–298

```
291 Захват лямбды — [&]
293 Если (InComponent)
295   Вызывает DetailsViews[NumDetailsView]->SetObject(InComponent)
296   Операция — NumDetailsView++
```

<a id="sym-1032223"></a>

## SEnvironmentLightingViewer::OnButtonCreateSkyLight

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 363 · function

```
FReply SEnvironmentLightingViewer::OnButtonCreateSkyLight()
```

AST · строки 363–377

```
365 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
366 Если (!World)
368   Возвращает FReply::Handled()
371 Объявляет — const FTransform Transform(FVector(0.0f, 0.0f, 0.0f));
372 Объявляет — ASkyLight* SkyLight = Cast<ASkyLight>(GEditor->AddActor(World->GetCurrentLevel(), ASkyLight::StaticClass(), Transform));
373 Вызывает SkyLight->GetLightComponent()->SetMobility(EComponentMobility::Movable)
374 Вызывает SkyLight->GetLightComponent()->SetRealTimeCaptureEnabled(true)
376 Возвращает FReply::Handled()
```

<a id="sym-1032224"></a>

## SEnvironmentLightingViewer::OnButtonCreateDirectionalLight

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 379 · function

```
FReply SEnvironmentLightingViewer::OnButtonCreateDirectionalLight(uint32 Index)
```

AST · строки 379–399

```
381 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
382 Если (!World)
384   Возвращает FReply::Handled()
387 Объявляет — const FTransform Transform(FVector(0.0f, 0.0f, 0.0f));
388 Объявляет — ADirectionalLight* DirectionalLight = Cast<ADirectionalLight>(GEditor->AddActor(World->GetCurrentLevel(), ADirectionalLight::StaticClass(), Transform));
389 Вызывает DirectionalLight->SetMobility(EComponentMobility::Movable)
390 Вызывает DirectionalLight->SetActorRotation(FRotator(329, 346, -105))
391 Ветка препроцессора — #if WITH_EDITORONLY_DATA
392   Записывает в DirectionalLight->GetComponent()->bAtmosphereSunLight значение 1
393   Записывает в DirectionalLight->GetComponent()->AtmosphereSunLightIndex значение Index
395   Вызывает DirectionalLight->MarkComponentsRenderStateDirty()
398 Возвращает FReply::Handled()
```

<a id="sym-1032225"></a>

## SEnvironmentLightingViewer::OnButtonCreateSkyAtmosphere

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 401 · function

```
FReply SEnvironmentLightingViewer::OnButtonCreateSkyAtmosphere()
```

AST · строки 401–413

```
403 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
404 Если (!World)
406   Возвращает FReply::Handled()
409 Объявляет — const FTransform Transform(FVector(0.0f, 0.0f, 0.0f));
410 Объявляет — ASkyAtmosphere* SkyLight = Cast<ASkyAtmosphere>(GEditor->AddActor(World->GetCurrentLevel(), ASkyAtmosphere::StaticClass(), Transform));
412 Возвращает FReply::Handled()
```

<a id="sym-1032226"></a>

## SEnvironmentLightingViewer::OnButtonCreateVolumetricCloud

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 415 · function

```
FReply SEnvironmentLightingViewer::OnButtonCreateVolumetricCloud()
```

AST · строки 415–427

```
417 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
418 Если (!World)
420   Возвращает FReply::Handled()
423 Объявляет — const FTransform Transform(FVector(0.0f, 0.0f, 0.0f));
424 Объявляет — AVolumetricCloud* SkyLight = Cast<AVolumetricCloud>(GEditor->AddActor(World->GetCurrentLevel(), AVolumetricCloud::StaticClass(), Transform));
426 Возвращает FReply::Handled()
```

<a id="sym-1032227"></a>

## SEnvironmentLightingViewer::OnButtonCreateHeightFog

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 429 · function

```
FReply SEnvironmentLightingViewer::OnButtonCreateHeightFog()
```

AST · строки 429–441

```
431 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
432 Если (!World)
434   Возвращает FReply::Handled()
437 Объявляет — const FTransform Transform(FVector(0.0f, 0.0f, 0.0f));
438 Объявляет — AExponentialHeightFog* HeightFog = Cast<AExponentialHeightFog>(GEditor->AddActor(World->GetCurrentLevel(), AExponentialHeightFog::StaticClass(), Transform));
440 Возвращает FReply::Handled()
```

<a id="sym-1032228"></a>

## SEnvironmentLightingViewer::ComboBoxDetailFilterWidget

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 445 · function

```
TSharedRef<SWidget> SEnvironmentLightingViewer::ComboBoxDetailFilterWidget(TSharedPtr<FString> InItem)
```

AST · строки 445–453

```
447 Объявляет — FString ItemString;
448 Если (InItem.IsValid())
450   Записывает в ItemString значение *InItem
452 Возвращает SNew(STextBlock).Text(FText::FromString(*ItemString))
```

<a id="sym-1032229"></a>

## SEnvironmentLightingViewer::ComboBoxDetailFilterWidgetSelectionChanged

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 454 · function

```
void SEnvironmentLightingViewer::ComboBoxDetailFilterWidgetSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 454–469

```
456 Цикл — for (int32 i = 0; i < ComboBoxDetailFilterOptions.Num(); ++i)
458   Если (ComboBoxDetailFilterOptions[i] == NewSelection)
460     Записывает в SelectedComboBoxDetailFilterOptions значение i
461     Выходит из ближайшего цикла или switch — break;
464 Цикл — for (int i = 0; i < ENVLIGHT_MAX_DETAILSVIEWS; ++i)
466   Вызывает DetailsViews[i]->Invalidate(EInvalidateWidgetReason::Paint)
467   Вызывает DetailsViews[i]->ForceRefresh()
```

<a id="sym-1032230"></a>

## SEnvironmentLightingViewer::GetSelectedComboBoxDetailFilterTextLabel

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 470 · function

```
FText SEnvironmentLightingViewer::GetSelectedComboBoxDetailFilterTextLabel() const
```

AST · строки 470–475

```
472 Объявляет — int32 ComboBoxDetailFilterOptionsNum = ComboBoxDetailFilterOptions.Num();
473 Объявляет — int32 SelectionIndex = SelectedComboBoxDetailFilterOptions < 0 ? 0 : (SelectedComboBoxDetailFilterOptions < ComboBoxDetailFilterOptionsNum ? SelectedComboBoxDetailFilterOptions : ComboBoxDetailFilterOptionsNum-1);
474 Возвращает FText::FromString(*ComboBoxDetailFilterOptions[SelectionIndex])
```

<a id="sym-1032231"></a>

## SEnvironmentLightingViewer::GetIsPropertyVisible

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.cpp, строка 479 · function

```
bool SEnvironmentLightingViewer::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 479–607

```
481 Объявляет — const UClass* OwnerClass = PropertyAndParent.Property.GetOwner<UClass>();
482 Объявляет — const UStruct* OwnerStruct = PropertyAndParent.Property.GetOwner<UStruct>();
484 Объявляет — bool bShowAdvanced = SelectedComboBoxDetailFilterOptions == 0 || SelectedComboBoxDetailFilterOptions == 2;
485 Объявляет — bool bShowMinimalOnly = SelectedComboBoxDetailFilterOptions == 0;
487 Если ((PropertyAndParent.Property.PropertyFlags & CPF_AdvancedDisplay) == CPF_AdvancedDisplay && !bShowAdvanced)
489   Возвращает false
492 Если (OwnerClass == USceneComponent::StaticClass())
494   Возвращает false
497 Если (OwnerClass == USkyLightComponent::StaticClass())
499   Если (bShowMinimalOnly)
501     Возвращает PropertyAndParent.Property.GetNameCPP().Equals(TEXT("Intensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("LightColor")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("bLowerHemisphereIsBlack")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("LowerHemisphereColor")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("IndirectLightingIntensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("VolumetricScatteringIntensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("OcclusionMaxDistance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("OcclusionExponent")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("MinOcclusion")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("OcclusionTint")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("CloudAmbientOcclusionStrength")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("CloudAmbientOcclusionApertureScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("bCloudAmbientOcclusion"))
515   Возвращает true
517 Иначе
517   Если (OwnerStruct && OwnerStruct->GetName().Equals(TEXT("TentDistribution")))
520     Если (bShowMinimalOnly)
522       Возвращает false
524     Возвращает true
526   Иначе
526     Если (OwnerClass == USkyAtmosphereComponent::StaticClass())
528       Если (bShowMinimalOnly)
530         Возвращает PropertyAndParent.Property.GetNameCPP().Equals(TEXT("GroundAlbedo")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("MultiScatteringFactor")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("RayleighScattering")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("RayleighScatteringScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("MieScattering")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("MieAbsorptionScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("MieAnisotropy")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("OtherAbsorptionScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("OtherAbsorption")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("SkyLuminanceFactor")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("SkyAndAerialPerspectiveLuminanceFactor")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("HeightFogContribution")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("AerialPespectiveViewDistanceScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("AerialPerspectiveStartDepth"))
545       Возвращает true
547     Иначе
547       Если (OwnerClass == UVolumetricCloudComponent::StaticClass())
549         Если (bShowMinimalOnly)
551           Возвращает PropertyAndParent.Property.GetNameCPP().Equals(TEXT("LayerBottomAltitude")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("LayerHeight")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("TracingStartMaxDistance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("TracingMaxDistance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("GroundAlbedo")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("Material"))
558         Возвращает true
560       Иначе
560         Если (OwnerStruct && OwnerStruct->GetName().Equals(TEXT("ExponentialHeightFogData")))
562           Если (bShowMinimalOnly)
564             Возвращает false
566           Возвращает true
568         Иначе
568           Если (OwnerClass == UExponentialHeightFogComponent::StaticClass())
570             Если (bShowMinimalOnly)
572               Возвращает PropertyAndParent.Property.GetNameCPP().Equals(TEXT("FogDensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("FogHeightFalloff")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("FogInscatteringLuminance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("DirectionalInscatteringExponent")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("DirectionalInscatteringLuminance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("StartDistance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("FogCutoffDistance")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("bEnableVolumetricFog"))
581             Возвращает true
583           Иначе
583             Если (OwnerClass == ULightComponent::StaticClass() || OwnerClass == ULightComponentBase::StaticClass() || OwnerClass == UDirectionalLightComponent::StaticClass())
587               Если (bShowMinimalOnly)
589                 Возвращает PropertyAndParent.Property.GetNameCPP().Equals(TEXT("Intensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("LightColor")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("IndirectLightingSaturation")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("ShadowAmount")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("SpecularScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("DiffuseScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("IndirectLightingIntensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("VolumetricScatteringIntensity")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("AtmosphereSunDiskColorScale")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("CloudShadowStrength")) || PropertyAndParent.Property.GetNameCPP().Equals(TEXT("CloudScatteredLuminanceScale"))
602               Вызывает UE_LOGF(LogEditorEnvironmentLightingViewer, Log, "%ls - %ls", *PropertyAndParent.Property.GetNameCPP(), *PropertyAndParent.Property.GetAuthoredName())
603               Возвращает true
606 Возвращает false
```

<a id="sym-1032232"></a>

## SEnvironmentLightingViewer::SLATE_BEGIN_ARGS

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 35 · function

```
SEnvironmentLightingViewer::SLATE_BEGIN_ARGS(SEnvironmentLightingViewer)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1032233"></a>

## SEnvironmentLightingViewer::SLATE_END_ARGS

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 38 · prototype

```
SEnvironmentLightingViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1032234"></a>

## SEnvironmentLightingViewer::GetContent

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 48 · prototype

```
TSharedRef<SWidget> SEnvironmentLightingViewer::GetContent()
```

Комментарий исходника

```
Gets the widget contents of the app
```

<a id="sym-1032235"></a>

## SEnvironmentLightingViewer::~SEnvironmentLightingViewer

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 50 · prototype

```
SEnvironmentLightingViewer::~SEnvironmentLightingViewer()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032219)

<a id="sym-1032236"></a>

## SEnvironmentLightingViewer::Tick

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 53 · prototype

```
void SEnvironmentLightingViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032220)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1032237"></a>

## SEnvironmentLightingViewer::OnButtonCreateSkyLight

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 72 · prototype

```
FReply SEnvironmentLightingViewer::OnButtonCreateSkyLight()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032223)

<a id="sym-1032238"></a>

## SEnvironmentLightingViewer::OnButtonCreateDirectionalLight

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 73 · prototype

```
FReply SEnvironmentLightingViewer::OnButtonCreateDirectionalLight(uint32 Index)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032224)

<a id="sym-1032239"></a>

## SEnvironmentLightingViewer::OnButtonCreateSkyAtmosphere

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 74 · prototype

```
FReply SEnvironmentLightingViewer::OnButtonCreateSkyAtmosphere()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032225)

<a id="sym-1032240"></a>

## SEnvironmentLightingViewer::OnButtonCreateVolumetricCloud

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 75 · prototype

```
FReply SEnvironmentLightingViewer::OnButtonCreateVolumetricCloud()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032226)

<a id="sym-1032241"></a>

## SEnvironmentLightingViewer::OnButtonCreateHeightFog

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 76 · prototype

```
FReply SEnvironmentLightingViewer::OnButtonCreateHeightFog()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032227)

<a id="sym-1032242"></a>

## SEnvironmentLightingViewer::ComboBoxDetailFilterWidget

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 78 · prototype

```
TSharedRef<SWidget> SEnvironmentLightingViewer::ComboBoxDetailFilterWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032228)

<a id="sym-1032243"></a>

## SEnvironmentLightingViewer::ComboBoxDetailFilterWidgetSelectionChanged

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 79 · prototype

```
void SEnvironmentLightingViewer::ComboBoxDetailFilterWidgetSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032229)

<a id="sym-1032244"></a>

## SEnvironmentLightingViewer::GetSelectedComboBoxDetailFilterTextLabel

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 80 · prototype

```
FText SEnvironmentLightingViewer::GetSelectedComboBoxDetailFilterTextLabel() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032230)

<a id="sym-1032245"></a>

## SEnvironmentLightingViewer::GetIsPropertyVisible

Source/Editor/EnvironmentLightingViewer/Private/SEnvironmentLightingViewer.h, строка 82 · prototype

```
bool SEnvironmentLightingViewer::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032231)

<a id="sym-1032246"></a>

## FEnvironmentLightingViewerModule::StartupModule

Source/Editor/EnvironmentLightingViewer/Public/EnvironmentLightingModule.h, строка 18 · prototype

```
void FEnvironmentLightingViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032213)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1032247"></a>

## FEnvironmentLightingViewerModule::ShutdownModule

Source/Editor/EnvironmentLightingViewer/Public/EnvironmentLightingModule.h, строка 23 · prototype

```
void FEnvironmentLightingViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032214)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1032248"></a>

## FEnvironmentLightingViewerModule::CreateEnvironmentLightingViewer

Source/Editor/EnvironmentLightingViewer/Public/EnvironmentLightingModule.h, строка 25 · prototype

```
TSharedRef<class SWidget> FEnvironmentLightingViewerModule::CreateEnvironmentLightingViewer()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032215)

<a id="sym-1032249"></a>

## UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::FTransformGizmoScaleAdjuster

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 27 · prototype

```
UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::FTransformGizmoScaleAdjuster(const IToolsContextQueriesAPI * InQueriesAPI,const TWeakInterfacePtr<ITransformGizmoSource> & InTransformGizmoSource)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032755)

<a id="sym-1032250"></a>

## UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::GetAdjustedComponentToWorld

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 29 · prototype

```
FTransform UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::GetAdjustedComponentToWorld(const GizmoRenderingUtil::ISceneViewInterface & InView,const FTransform & InCurrentComponentToWorld)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032756)

<a id="sym-1032251"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 37 · function

```
FVector UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 37–40

```
39 Возвращает FVector::ZeroVector
```

<a id="sym-1032252"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 43 · function

```
FVector UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 43–46

```
45 Возвращает FVector::XAxisVector
```

<a id="sym-1032253"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 49 · function

```
FVector UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 49–54

```
51 Возвращает InAxisCoordinateSystem == EAxisList::LeftUpForward ? -FVector::YAxisVector : FVector::YAxisVector
```

<a id="sym-1032254"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 57 · function

```
FVector UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 57–60

```
59 Возвращает FVector::ZAxisVector
```

<a id="sym-1032255"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 63 · function

```
FVector UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector()
```

AST · строки 63–66

```
65 Возвращает GetAxisVector<Axis>(AxisDisplayInfo::GetAxisDisplayCoordinateSystem())
```

<a id="sym-1032256"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 68 · function

```
FVector UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(EAxis::Type InAxis)
```

AST · строки 68–85

```
70 Выбор ветви — switch (InAxis)
72   Ветка EAxis::X
73     Возвращает GetAxisVector<EAxis::X>()
75   Ветка EAxis::Y
76     Возвращает GetAxisVector<EAxis::Y>()
78   Ветка EAxis::Z
79     Возвращает GetAxisVector<EAxis::Z>()
81   Ветка EAxis::None
82   Ветка default
83     Возвращает FVector::ZeroVector
```

<a id="sym-1032257"></a>

## UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 87 · function

```
bool UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(const EAxisList::Type InAxisList)
```

AST · строки 87–105

```
89 Если (InAxisList == EAxisList::X || InAxisList == EAxisList::Y || InAxisList == EAxisList::Z)
91   Возвращает true
94 Если (InAxisList == EAxisList::Left || InAxisList == EAxisList::Forward || InAxisList == EAxisList::Up)
96   Возвращает true
99 Если (InAxisList == EAxisList::Screen)
101   Возвращает true
104 Возвращает false
```

<a id="sym-1032258"></a>

## UE::Editor::InteractiveToolsFramework::Internal::IsAxisPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 107 · function

```
bool UE::Editor::InteractiveToolsFramework::Internal::IsAxisPlanar(const EAxisList::Type InAxisList)
```

AST · строки 107–120

```
109 Если (InAxisList == EAxisList::XY || InAxisList == EAxisList::XZ || InAxisList == EAxisList::YZ)
111   Возвращает true
114 Если (InAxisList == EAxisList::LU || InAxisList == EAxisList::LF || InAxisList == EAxisList::UF)
116   Возвращает true
119 Возвращает false
```

<a id="sym-1032259"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 128 · prototype

```
void UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide,const EAxisList::Type InAxisCoordinateSystem)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032270)

Комментарий исходника

```
Compute Forward, Up, and Side vectors for the given axis.
Vectors are returned so that they're aligned with the "positive" direction for that axis, depending on the provided AxisCoordinateSystem.
@note: Not for use with an FFrame, which requires a specific orientation. The result may be invalid if used to construct one.
```

<a id="sym-1032260"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 136 · prototype

```
void UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032271)

Комментарий исходника

```
Compute Forward, Up, and Side vectors for the given axis.
Vectors are returned so that they're aligned with the "positive" direction for that axis, depending on the provided AxisCoordinateSystem.
@note: Not for use with an FFrame, which requires a specific orientation. The result may be invalid if used to construct one.
```

<a id="sym-1032261"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 146 · prototype

```
void UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide,const EAxisList::Type InAxisCoordinateSystem)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032272)

Комментарий исходника

```
Compute Forward, Up, and Side vectors for the given axis.
Vectors are returned so that when viewed along the axis (for example, top-down for Z),
'Side' points left and 'Up' points upward in that view. This can result in a negative
Up vector in world space. The orientation is selected to provide a consistent basis
for plane and other calculations that rely on a stable axis orientation relative to the input normal.
```

<a id="sym-1032262"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 156 · prototype

```
void UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032273)

Комментарий исходника

```
Compute Forward, Up, and Side vectors for the given axis.
Vectors are returned so that when viewed along the axis (for example, top-down for Z),
'Side' points left and 'Up' points upward in that view. This can result in a negative
Up vector in world space. The orientation is selected to provide a consistent basis
for plane and other calculations that rely on a stable axis orientation relative to the input normal.
```

<a id="sym-1032263"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisIndex

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 159 · prototype

```
int32 UE::Editor::InteractiveToolsFramework::Internal::GetAxisIndex(const EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032758)

Комментарий исходника

```
Returns an index (0-2) from the given AxisList. The AxisList should specify a single value.
```

<a id="sym-1032264"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeScreenAlignedPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 162 · prototype

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::MakeScreenAlignedPlane(const FVector & InPlaneOrigin,const UGizmoViewContext * InViewContext)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032759)

Комментарий исходника

```
Utility to create a screen-aligned plane from the given ViewContext and world origin.
```

<a id="sym-1032265"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 165 · prototype

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlane(const FTransform & InTransform,const EToolContextCoordinateSystem InCoordinateSystem,const FVector & InForwardDirection,const FVector & InUpDirection,const FVector & InSideDirection)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032760)

Комментарий исходника

```
Utility to create a plane for the given transform and coordinate space.
```

<a id="sym-1032266"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlaneForAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 173 · prototype

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlaneForAxisList(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList,const TFunctionRef<const UGizmoElementBox * (const EAxisList::Type InAxisList)> & InGetPlanarElementFunc,const TFunctionRef<const IPlaneProvider * (const EAxisList::Type InAxisList)> & InGetAxisPlaneProvider)
```

Комментарий исходника

```
Utility to create a plane for the given transform, coordinate space and axis list.
```

<a id="sym-1032267"></a>

## UE::Editor::InteractiveToolsFramework::Internal::ModifyPlaneForView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 185 · prototype

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::ModifyPlaneForView(const Geometry::FFrame3d & InPlane,const UGizmoViewContext * InViewContext,FVector & OutDirectionToRemove)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032763)

Комментарий исходника

```
Modifies the given plane so that it, as much as possible, faces the camera while remaining aligned with the original.
OutDirectionToRemove can be used to constrain derived movement to a single axis.
```

<a id="sym-1032268"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetClockwiseAngleSignForAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.h, строка 195 · prototype

```
int8 UE::Editor::InteractiveToolsFramework::Internal::GetClockwiseAngleSignForAxis(const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032764)

Комментарий исходника

```
Returns a corrective sign for the given axis such that a positive angle results in a clockwise rotation, relative to that axis' plane. 
To visualize the need for this, add a positive angle to each axis while is ortho mode for that axis and not how X and Y are negated.
Take care to only apply this once, and only to angles. A quat applied to a rotation corrects for this (so in effect, a positive angle in a quat is inverted when applied to X, Y).
```

<a id="sym-1032269"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetPlaneNormalAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.inl, строка 20 · function

```
EAxisList::Type UE::Editor::InteractiveToolsFramework::Internal::GetPlaneNormalAxis(EAxisList::Type InPlaneAxis)
```

AST · строки 20–55

```
22 Если (InPlaneAxis == EAxisList::YZ)
24   Возвращает EAxisList::X
27 Если (InPlaneAxis == EAxisList::XZ)
29   Возвращает EAxisList::Y
32 Если (InPlaneAxis == EAxisList::XY)
34   Возвращает EAxisList::Z
37 Если (InPlaneAxis == EAxisList::LU)
39   Возвращает EAxisList::Forward
42 Если (InPlaneAxis == EAxisList::UF)
44   Возвращает EAxisList::Left
47 Если (InPlaneAxis == EAxisList::LF)
49   Возвращает EAxisList::Up
52 Вызывает ensure(false)
54 Возвращает EAxisList::None
```

<a id="sym-1032270"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.inl, строка 59 · function

```
void UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide,const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 59–97

```
62 Объявляет — const FVector ModifiedY = FVector::YAxisVector * (InAxisCoordinateSystem == EAxisList::LeftUpForward ? -1 : 1);
64 Выбор ветви — switch (InAxis)
66   Ветка EAxisList::X
67   Ветка EAxisList::Forward
68     Записывает в OutForward значение Math::TVector<RealType>::XAxisVector
69     Записывает в OutUp значение Math::TVector<RealType>::ZAxisVector
70     Записывает в OutSide значение ModifiedY
71     Выходит из ближайшего цикла или switch — break;
73   Ветка EAxisList::Y
74   Ветка EAxisList::Left
75     Записывает в OutForward значение ModifiedY
76     Записывает в OutUp значение Math::TVector<RealType>::ZAxisVector
77     Записывает в OutSide значение Math::TVector<RealType>::XAxisVector
78     Выходит из ближайшего цикла или switch — break;
80   Ветка EAxisList::Z
81   Ветка EAxisList::Up
82     Записывает в OutForward значение Math::TVector<RealType>::ZAxisVector
83     Записывает в OutUp значение Math::TVector<RealType>::XAxisVector
84     Записывает в OutSide значение ModifiedY
85     Выходит из ближайшего цикла или switch — break;
88   Ветка EAxisList::Screen
89   Ветка EAxisList::All
90   Ветка EAxisList::LeftUpForward
91   Ветка default
92     Записывает в OutForward значение Math::TVector<RealType>::XAxisVector
93     Записывает в OutUp значение Math::TVector<RealType>::ZAxisVector
94     Записывает в OutSide значение ModifiedY
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1032271"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.inl, строка 101 · function

```
void UE::Editor::InteractiveToolsFramework::Internal::GetSignedAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide)
```

AST · строки 101–104

```
103 Возвращает GetSignedAxisBasis(InAxis, OutForward, OutUp, OutSide, AxisDisplayInfo::GetAxisDisplayCoordinateSystem())
```

<a id="sym-1032272"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.inl, строка 108 · function

```
void UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide,const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 108–149

```
110 Выбор ветви — switch (InAxis)
112   Ветка EAxisList::X
113   Ветка EAxisList::Forward
114     Записывает в OutForward значение Math::TVector<RealType>::XAxisVector
115     Записывает в OutUp значение Math::TVector<RealType>::ZAxisVector
116     Записывает в OutSide значение Math::TVector<RealType>::YAxisVector
117     Выходит из ближайшего цикла или switch — break;
119   Ветка EAxisList::Y
120   Ветка EAxisList::Left
121     Записывает в OutForward значение Math::TVector<RealType>::YAxisVector
122     Записывает в OutUp значение Math::TVector<RealType>::ZAxisVector
123     Записывает в OutSide значение -Math::TVector<RealType>::XAxisVector
124     Если (InAxisCoordinateSystem == EAxisList::LeftUpForward)
127       Обновляет OutForward операцией *= с -1
128       Обновляет OutSide операцией *= с -1
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EAxisList::Z
133   Ветка EAxisList::Up
134     Записывает в OutForward значение Math::TVector<RealType>::ZAxisVector
135     Записывает в OutUp значение -Math::TVector<RealType>::XAxisVector
136     Записывает в OutSide значение Math::TVector<RealType>::YAxisVector
137     Выходит из ближайшего цикла или switch — break;
140   Ветка EAxisList::Screen
141   Ветка EAxisList::All
142   Ветка EAxisList::LeftUpForward
143   Ветка default
144     Записывает в OutForward значение Math::TVector<RealType>::XAxisVector
145     Записывает в OutUp значение Math::TVector<RealType>::ZAxisVector
146     Записывает в OutSide значение Math::TVector<RealType>::YAxisVector
147     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1032273"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoElementSharedInternal.inl, строка 153 · function

```
void UE::Editor::InteractiveToolsFramework::Internal::GetAxisBasis(EAxisList::Type InAxis,Math::TVector<RealType> & OutForward,Math::TVector<RealType> & OutUp,Math::TVector<RealType> & OutSide)
```

AST · строки 153–156

```
155 Возвращает GetAxisBasis(InAxis, OutForward, OutUp, OutSide, AxisDisplayInfo::GetAxisDisplayCoordinateSystem())
```

<a id="sym-1032274"></a>

## UE::Editor::GizmoMath::PlaceRectOutsideCircle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 15 · prototype

```
UE_API FBox2d UE::Editor::GizmoMath::PlaceRectOutsideCircle(const Geometry::FCircle2d & InCircle,const FBox2d & InRect)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032765)

Комментарий исходника

```
Pushes the given rectangle to touch the outside of the given circle.
```

<a id="sym-1032275"></a>

## UE::Editor::GizmoMath::ClipLineToBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 22 · prototype

```
UE_API bool UE::Editor::GizmoMath::ClipLineToBox(const FVector2d & InLineStart,const FVector2d & InLineEnd,const FBox2d & InBox,FVector2d::FReal & OutClippedStart,FVector2d::FReal & OutClippedEnd)
```

Комментарий исходника

```
Clips the given line within the give box (2D).
Returns true if clipped, where the start and end clipped parameters (normalized distance along line) are output.
To get positions, use: LineStart + LineDelta * ClippedStart (or End)
```

<a id="sym-1032276"></a>

## UE::Editor::GizmoMath::ComputePlaneToScreenMatrix

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 30 · prototype

```
UE_API bool UE::Editor::GizmoMath::ComputePlaneToScreenMatrix(const UGizmoViewContext * InView,const UE::Geometry::FFrame3d & InPlane,Geometry::FMatrix3d & OutPlaneToScreen)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032768)

Комментарий исходника

```
Compute (World) Plane -> Screen matrix. Use inverse for Screen -> Plane.
```

<a id="sym-1032277"></a>

## UE::Editor::GizmoMath::ComputeProjectedPointOnPlaneFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 39 · prototype

```
UE_API bool UE::Editor::GizmoMath::ComputeProjectedPointOnPlaneFromScreen(const UGizmoViewContext * InView,const FVector2d & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FVector & OutPoint)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032771)

Комментарий исходника

```
Compute a point on the given plane (from screen).
Note that the OutPoint will be in a correct location but is not a ray/plane intersection.
```

<a id="sym-1032278"></a>

## UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 49 · prototype

```
UE_API bool UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen(const UGizmoViewContext * InView,const FVector2d & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FVector & OutPoint,double & OutAngle)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032772)

Комментарий исходника

```
Compute a signed angle in the given plane (from screen). 
Note that the OutPoint will be in a correct location but is not a ray/plane intersection.
```

<a id="sym-1032279"></a>

## UE::Editor::GizmoMath::ComputePointOnPlaneFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 60 · prototype

```
UE_API bool UE::Editor::GizmoMath::ComputePointOnPlaneFromScreen(const UGizmoViewContext * InView,const FRay & InRay,const FVector2d & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FVector & OutPoint)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032773)

Комментарий исходника

```
Compute a point on the given plane from screen.
This will compute a correct ray/plane intersection when applicable.
```

<a id="sym-1032280"></a>

## UE::Editor::GizmoMath::ComputePointOnCircleFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 67 · prototype

```
UE_API bool UE::Editor::GizmoMath::ComputePointOnCircleFromScreen(const UGizmoViewContext * InView,const FVector2d & InScreenPoint,const double & InCircleRadius,const UE::Geometry::FFrame3d & InPlane,FVector & OutPointOnCircle)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032774)

<a id="sym-1032281"></a>

## UE::Editor::GizmoMath::ComputePositivePlaneSignForView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 78 · prototype

```
UE_API float UE::Editor::GizmoMath::ComputePositivePlaneSignForView(const UGizmoViewContext * InView,const UE::Geometry::FFrame3d & InPlane,const float InDefaultSign=1.0f)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032775)

Комментарий исходника

```
Compute the positive sign of a plane axis for a given view (which may differ to the plane orientation).
 Used to determine the direction of manipulation relative to viewport drag.
 Optionally provide the default sign to fallback to if the sign cannot be determined.
```

<a id="sym-1032282"></a>

## UE::Editor::GizmoMath::GetAxisListFromBools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 84 · prototype

```
UE_API EAxisList::Type UE::Editor::GizmoMath::GetAxisListFromBools(const bool bInEnableX,const bool bInEnableY,const bool bInEnableZ)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032776)

Комментарий исходника

```
Convert three bools to an EAxisList::Type
```

<a id="sym-1032283"></a>

## UE::Editor::GizmoMath::GetBoolsFromAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 90 · prototype

```
UE_API bool UE::Editor::GizmoMath::GetBoolsFromAxisList(const EAxisList::Type InAxisList,bool bOutActiveAxis[3])
```

[Разбор связанной реализации](symbols-1033.md#sym-1032777)

Комментарий исходника

```
Convert an EAxisList::Type to three bools indicating which axes are active.
Returns true if all three axes are active, false otherwise.
Based on FComponentElementLevelEditorViewportInteractionCustomization::ValidateScale::CheckActiveAxes
```

<a id="sym-1032284"></a>

## UE::Editor::GizmoMath::GetAxisMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 93 · prototype

```
UE_API FVector UE::Editor::GizmoMath::GetAxisMultiplier(const EAxisList::Type InAxisList,const FVector & InScreenSpaceMultiplier=FVector (0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-1033.md#sym-1032778)

Комментарий исходника

```
Return a Vector to be used as a multiplier for per-axis values.
```

<a id="sym-1032285"></a>

## UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 99 · prototype

```
UE_API FVector UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier(const EAxisList::Type InAxisCoordinateSystem)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032779)

Комментарий исходника

```
Return a Vector representing the positive sign for each axis, depending on the provided coordinate system. 
@example EAxisList::LeftUpForward will return FVector(1, -1, 1)
```

<a id="sym-1032286"></a>

## UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/EditorGizmoMath.h, строка 105 · prototype

```
UE_API FVector UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032780)

Комментарий исходника

```
Return a Vector representing the positive sign for each axis, depending on the current coordinate system. 
@example EAxisList::LeftUpForward will return FVector(1, -1, 1)
```

<a id="sym-1032287"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetLastHitPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/TransformGizmoAccessor.h, строка 15 · prototype

```
UE_API ETransformGizmoPartIdentifier UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetLastHitPart(const UTransformGizmo & InGizmo) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033811)

<a id="sym-1032288"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::IsPartSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/TransformGizmoAccessor.h, строка 17 · prototype

```
UE_API bool UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::IsPartSelected(const UTransformGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033812)

<a id="sym-1032289"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetGizmoTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/TransformGizmoAccessor.h, строка 19 · prototype

```
UE_API FTransform UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetGizmoTransform(const UTransformGizmo & InGizmo) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033813)

<a id="sym-1032290"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetHitTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/TransformGizmoAccessor.h, строка 20 · prototype

```
UE_API UGizmoElementHitMultiTarget * UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetHitTarget(const UTransformGizmo & InGizmo) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033814)

<a id="sym-1032291"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetCurrentMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/TransformGizmoAccessor.h, строка 21 · prototype

```
UE_API EGizmoTransformMode UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetCurrentMode(const UTransformGizmo & InGizmo) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033815)

<a id="sym-1032292"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetScreenProjectedDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Internal/EditorGizmos/TransformGizmoAccessor.h, строка 23 · prototype

```
UE_API FVector2D UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetScreenProjectedDirection(const UTransformGizmo & InGizmo,const FVector & InLocalAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033816)

<a id="sym-1032293"></a>

## FEditor2DScrollBehaviorTarget::FEditor2DScrollBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 6 · function

```
FEditor2DScrollBehaviorTarget::FEditor2DScrollBehaviorTarget(FEditorViewportClient * ViewportClientIn)
```

AST · строки 6–9

```
7 Инициализирует — : ViewportClient(ViewportClientIn)
8 Пустое тело функции.
```

<a id="sym-1032294"></a>

## FEditor2DScrollBehaviorTarget::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 11 · function

```
FInputRayHit FEditor2DScrollBehaviorTarget::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 11–26

```
13 Если (ViewportClient->IsOrtho())
15   Возвращает FInputRayHit(TNumericLimits<float>::Max())
17 Иначе
20   Если (PressPos.WorldRay.Direction.Z * PressPos.WorldRay.Origin.Z < 0)
22     Возвращает FInputRayHit(static_cast<float>(-PressPos.WorldRay.Origin.Z / PressPos.WorldRay.Direction.Z))
25 Возвращает FInputRayHit()
```

<a id="sym-1032295"></a>

## FEditor2DScrollBehaviorTarget::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 28 · function

```
void FEditor2DScrollBehaviorTarget::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 28–49

```
30 Если (ViewportClient->IsOrtho())
32   Записывает в DragStart значение FVector3d(PressPos.ScreenPosition.X, PressPos.ScreenPosition.Y, 0.0)
33   Записывает в OriginalCameraLocation значение ViewportClient->GetViewLocation()
35 Иначе
37   Если (ensure(PressPos.WorldRay.Direction.Z * PressPos.WorldRay.Origin.Z < 0))
40     Объявляет — double T = -PressPos.WorldRay.Origin.Z / PressPos.WorldRay.Direction.Z;
41     Записывает в DragStart значение FVector3d( PressPos.WorldRay.Origin.X + T * PressPos.WorldRay.Direction.X, PressPos.WorldRay.Origin.Y + T * PressPos.WorldRay.Direction.Y, 0)
46     Записывает в OriginalCameraLocation значение (FVector3d)ViewportClient->GetViewLocation()
```

<a id="sym-1032296"></a>

## FEditor2DScrollBehaviorTarget::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 51 · function

```
void FEditor2DScrollBehaviorTarget::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 51–107

```
53 Если (ViewportClient->IsPerspective() || ViewportClient->GetViewportType() == LVT_OrthoFreelook)
55   Если (ensure(DragPos.WorldRay.Direction.Z * DragPos.WorldRay.Origin.Z < 0))
60     Объявляет — double T = -OriginalCameraLocation.Z / DragPos.WorldRay.Direction.Z;
61     Объявляет — FVector3d DragEnd = FVector3d( OriginalCameraLocation.X + T * DragPos.WorldRay.Direction.X, OriginalCameraLocation.Y + T * DragPos.WorldRay.Direction.Y, 0);
68     Объявляет — FVector3d CameraDisplacement = DragStart - DragEnd;
69     Вызывает check(CameraDisplacement.Z == 0)
70     Вызывает ViewportClient->SetViewLocation((FVector)(OriginalCameraLocation + CameraDisplacement))
73 Иначе
75   Объявляет — const float UnitsPerPixel = ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport) * ViewportClient->GetDPIScale();
76   Объявляет — const double DX = DragPos.ScreenPosition.X - DragStart.X;
77   Объявляет — const double DY = DragPos.ScreenPosition.Y - DragStart.Y;
79   Объявляет — FVector CameraDisplacement(0.0, 0.0, 0.0);
80   Выбор ветви — switch (ViewportClient->GetViewportType())
82     Ветка LVT_OrthoXY
83       Записывает в CameraDisplacement значение FVector(-DY * UnitsPerPixel, DX * UnitsPerPixel, 0.0)
84       Выходит из ближайшего цикла или switch — break;
85     Ветка LVT_OrthoXZ
86       Записывает в CameraDisplacement значение FVector(-DX * UnitsPerPixel, 0.0, DY * UnitsPerPixel)
87       Выходит из ближайшего цикла или switch — break;
88     Ветка LVT_OrthoYZ
89       Записывает в CameraDisplacement значение FVector(0.0, -DX * UnitsPerPixel, DY * UnitsPerPixel)
90       Выходит из ближайшего цикла или switch — break;
91     Ветка LVT_OrthoNegativeXY
92       Записывает в CameraDisplacement значение FVector(-DY * UnitsPerPixel, -DX * UnitsPerPixel, 0.0)
93       Выходит из ближайшего цикла или switch — break;
94     Ветка LVT_OrthoNegativeXZ
95       Записывает в CameraDisplacement значение FVector(DX * UnitsPerPixel, 0.0, DY * UnitsPerPixel)
96       Выходит из ближайшего цикла или switch — break;
97     Ветка LVT_OrthoNegativeYZ
98       Записывает в CameraDisplacement значение FVector(0.0, DX * UnitsPerPixel, DY * UnitsPerPixel)
99       Выходит из ближайшего цикла или switch — break;
100     Ветка default
101       Вызывает checkf(false, TEXT("Unexpected viewport type in FEditor2DScrollBehaviorTarget"))
102       Выходит из ближайшего цикла или switch — break;
105   Вызывает ViewportClient->SetViewLocation(OriginalCameraLocation + CameraDisplacement)
```

<a id="sym-1032297"></a>

## FEditor2DScrollBehaviorTarget::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 109 · function

```
void FEditor2DScrollBehaviorTarget::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1032298"></a>

## FEditor2DScrollBehaviorTarget::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 113 · function

```
void FEditor2DScrollBehaviorTarget::OnTerminateDragSequence()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-1032299"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::FEditor2DMouseWheelZoomBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 121 · function

```
FEditor2DMouseWheelZoomBehaviorTarget::FEditor2DMouseWheelZoomBehaviorTarget(FEditorViewportClient * ViewportClientIn)
```

AST · строки 121–125

```
122 Инициализирует — : ViewportClient(ViewportClientIn)
124 Вызывает SetZoomAmount(DEFAULT_ZOOM_AMOUNT)
```

<a id="sym-1032300"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 127 · function

```
FInputRayHit FEditor2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

AST · строки 127–133

```
130 Объявляет — FInputRayHit ToReturn;
131 Записывает в ToReturn.bHit значение true
132 Возвращает ToReturn
```

<a id="sym-1032301"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 135 · function

```
void FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

AST · строки 135–152

```
137 Объявляет — const FVector OriginalLocation = ViewportClient->GetViewLocation();
139 Объявляет — const double TToPlane = -OriginalLocation.Z / CurrentPos.WorldRay.Direction.Z;
140 Объявляет — const FVector NewLocation = OriginalLocation + (ZoomInProportion * TToPlane * CurrentPos.WorldRay.Direction);
141 Объявляет — const double AbsZ = FMath::Abs(NewLocation.Z);
143 Вызывает ViewportClient->OverrideFarClipPlane(static_cast<float>(AbsZ - CameraFarPlaneWorldZ))
144 Вызывает ViewportClient->OverrideNearClipPlane(static_cast<float>(AbsZ * (1.0-CameraNearPlaneProportionZ)))
148 Если (AbsZ > ViewportClient->GetNearClipPlane() && AbsZ > ZoomInLimit)
150   Вызывает ViewportClient->SetViewLocation(NewLocation)
```

<a id="sym-1032302"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 154 · function

```
void FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

AST · строки 154–169

```
156 Объявляет — const FVector OriginalLocation = ViewportClient->GetViewLocation();
158 Объявляет — const double TToPlane = -OriginalLocation.Z / CurrentPos.WorldRay.Direction.Z;
159 Объявляет — const FVector NewLocation = OriginalLocation - (ZoomOutProportion * TToPlane * CurrentPos.WorldRay.Direction);
160 Объявляет — const double AbsZ = FMath::Abs(NewLocation.Z);
162 Вызывает ViewportClient->OverrideFarClipPlane(static_cast<float>(AbsZ - CameraFarPlaneWorldZ))
163 Вызывает ViewportClient->OverrideNearClipPlane(static_cast<float>(AbsZ * (1.0 - CameraNearPlaneProportionZ)))
165 Если (AbsZ < ZoomOutLimit)
167   Вызывает ViewportClient->SetViewLocation(NewLocation)
```

<a id="sym-1032303"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetZoomAmount

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 171 · function

```
void FEditor2DMouseWheelZoomBehaviorTarget::SetZoomAmount(double PercentZoomIn)
```

AST · строки 171–180

```
173 Вызывает check(PercentZoomIn < 100 && PercentZoomIn >= 0)
175 Записывает в ZoomInProportion значение PercentZoomIn / 100
179 Записывает в ZoomOutProportion значение ZoomInProportion / (1 - ZoomInProportion)
```

<a id="sym-1032304"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetZoomLimits

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 182 · function

```
void FEditor2DMouseWheelZoomBehaviorTarget::SetZoomLimits(double ZoomInLimitIn,double ZoomOutLimitIn)
```

AST · строки 182–186

```
184 Записывает в ZoomInLimit значение ZoomInLimitIn
185 Записывает в ZoomOutLimit значение ZoomOutLimitIn
```

<a id="sym-1032305"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 188 · function

```
void FEditor2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldZ(double CameraFarPlaneWorldZIn)
```

Выполняет присваивание CameraFarPlaneWorldZ из CameraFarPlaneWorldZIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в CameraFarPlaneWorldZ значение CameraFarPlaneWorldZIn
```

<a id="sym-1032306"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/2DViewportBehaviorTargets.cpp, строка 193 · function

```
void FEditor2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionZ(double CameraNearPlaneProportionZIn)
```

Выполняет присваивание CameraNearPlaneProportionZ из CameraNearPlaneProportionZIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в CameraNearPlaneProportionZ значение CameraNearPlaneProportionZIn
```

<a id="sym-1032307"></a>

## UMultiButtonClickDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 7 · function

```
void UMultiButtonClickDragBehavior::Initialize()
```

Передаёт управление this->Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает this->Initialize(this)
```

<a id="sym-1032308"></a>

## UMultiButtonClickDragBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 12 · function

```
FInputCaptureRequest UMultiButtonClickDragBehavior::WantsCapture(const FInputDeviceState & InInput)
```

AST · строки 12–25

```
14 Записывает в bInClickDrag значение false
16 Если (IsAnyButtonDown(InInput) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(InInput)) )
18   Объявляет — const FInputRayHit HitResult = CanBeginClickDragSequence(GetDeviceRay(InInput));
19   Если (HitResult.bHit)
21     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
24 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1032309"></a>

## UMultiButtonClickDragBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 28 · function

```
FInputCaptureUpdate UMultiButtonClickDragBehavior::BeginCapture(const FInputDeviceState & InInput,EInputCaptureSide Side)
```

AST · строки 28–38

```
30 Вызывает Modifiers.UpdateModifiers(InInput, Target)
32 Вызывает OnStateUpdated(InInput)
34 Вызывает OnClickPressInternal(InInput, Side)
36 Записывает в bInClickDrag значение true
37 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1032310"></a>

## UMultiButtonClickDragBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 41 · function

```
FInputCaptureUpdate UMultiButtonClickDragBehavior::UpdateCapture(const FInputDeviceState & InInput,const FInputCaptureData & Data)
```

AST · строки 41–69

```
43 Если (bUpdateModifiersDuringDrag)
45   Вызывает Modifiers.UpdateModifiers(InInput, Target)
50 Если ((GetSupportedDevices() & InInput.InputDevice) == EInputDevices::None)
52   Возвращает FInputCaptureUpdate::Continue()
55 Если (!IsAnyButtonDown(InInput))
57   Вызывает OnClickReleaseInternal(InInput, Data)
58   Записывает в bInClickDrag значение false
59   Возвращает FInputCaptureUpdate::End()
62 Если (DidAnyButtonChangeState(InInput))
64   Вызывает OnStateUpdated(InInput)
67 Вызывает OnClickDragInternal(InInput, Data)
68 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1032311"></a>

## UMultiButtonClickDragBehavior::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 71 · function

```
FInputRayHit UMultiButtonClickDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

Возвращает результат CanBeginClickDragFunc с аргументами InPressPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает CanBeginClickDragFunc(InPressPos)
```

<a id="sym-1032312"></a>

## UMultiButtonClickDragBehavior::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 76 · function

```
void UMultiButtonClickDragBehavior::OnClickPress(const FInputDeviceRay & InPressPos)
```

Передаёт управление OnClickPressFunc с аргументами InPressPos. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает OnClickPressFunc(InPressPos)
```

<a id="sym-1032313"></a>

## UMultiButtonClickDragBehavior::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 81 · function

```
void UMultiButtonClickDragBehavior::OnClickDrag(const FInputDeviceRay & InDragPos)
```

Передаёт управление OnClickDragFunc с аргументами InDragPos. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает OnClickDragFunc(InDragPos)
```

<a id="sym-1032314"></a>

## UMultiButtonClickDragBehavior::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 86 · function

```
void UMultiButtonClickDragBehavior::OnClickRelease(const FInputDeviceRay & InReleasePos)
```

Передаёт управление OnClickReleaseFunc с аргументами InReleasePos. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает OnClickReleaseFunc(InReleasePos)
```

<a id="sym-1032315"></a>

## UMultiButtonClickDragBehavior::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 91 · function

```
void UMultiButtonClickDragBehavior::OnTerminateDragSequence()
```

Передаёт управление OnTerminateFunc без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает OnTerminateFunc()
```

<a id="sym-1032316"></a>

## UMultiButtonClickDragBehavior::EnableButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 96 · function

```
void UMultiButtonClickDragBehavior::EnableButton(const FKey & InButton)
```

AST · строки 96–105

```
98 Объявляет — const int32 Index = (InButton == EKeys::LeftMouseButton) ? 0 : (InButton == EKeys::MiddleMouseButton) ? 1 : (InButton == EKeys::RightMouseButton) ? 2 : INDEX_NONE;
101 Если (ensure(Index != INDEX_NONE))
103   Записывает в CapturedInputs[Index] значение 1
```

<a id="sym-1032317"></a>

## UMultiButtonClickDragBehavior::DisableButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 107 · function

```
void UMultiButtonClickDragBehavior::DisableButton(const FKey & InButton)
```

AST · строки 107–116

```
109 Объявляет — const int32 Index = (InButton == EKeys::LeftMouseButton) ? 0 : (InButton == EKeys::MiddleMouseButton) ? 1 : (InButton == EKeys::RightMouseButton) ? 2 : INDEX_NONE;
112 Если (ensure(Index != INDEX_NONE))
114   Записывает в CapturedInputs[Index] значение 0
```

<a id="sym-1032318"></a>

## UMultiButtonClickDragBehavior::HandlesLeftMouseButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 118 · function

```
bool UMultiButtonClickDragBehavior::HandlesLeftMouseButton() const
```

AST · строки 118–121

```
120 Возвращает CapturedInputs[0] == 1
```

<a id="sym-1032319"></a>

## UMultiButtonClickDragBehavior::HandlesMiddleMouseButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 123 · function

```
bool UMultiButtonClickDragBehavior::HandlesMiddleMouseButton() const
```

AST · строки 123–126

```
125 Возвращает CapturedInputs[1] == 1
```

<a id="sym-1032320"></a>

## UMultiButtonClickDragBehavior::HandlesRightMouseButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 128 · function

```
bool UMultiButtonClickDragBehavior::HandlesRightMouseButton() const
```

AST · строки 128–131

```
130 Возвращает CapturedInputs[2] == 1
```

<a id="sym-1032321"></a>

## UMultiButtonClickDragBehavior::IsAnyButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 133 · function

```
bool UMultiButtonClickDragBehavior::IsAnyButtonDown(const FInputDeviceState & InInput)
```

AST · строки 133–151

```
135 Если (InInput.IsFromDevice(EInputDevices::Mouse))
137   Записывает в ActiveDevice значение EInputDevices::Mouse
139   Объявляет — const FDeviceButtonState& Left = InInput.Mouse.Left;
140   Объявляет — const FDeviceButtonState& Middle = InInput.Mouse.Middle;
141   Объявляет — const FDeviceButtonState& Right = InInput.Mouse.Right;
143   Объявляет — const bool bLeftDown = HandlesLeftMouseButton() ? Left.bDown : false;
144   Объявляет — const bool bMiddleDown = HandlesMiddleMouseButton() ? Middle.bDown : false;
145   Объявляет — const bool bRightDown = HandlesRightMouseButton() ? Right.bDown : false;
147   Возвращает bLeftDown || bMiddleDown || bRightDown
150 Возвращает false
```

<a id="sym-1032322"></a>

## UMultiButtonClickDragBehavior::DidAnyButtonChangeState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/MultiButtonClickDragBehavior.cpp, строка 153 · function

```
bool UMultiButtonClickDragBehavior::DidAnyButtonChangeState(const FInputDeviceState & InInput) const
```

AST · строки 153–168

```
155 Если (InInput.IsFromDevice(EInputDevices::Mouse))
157   Объявляет — const FDeviceButtonState& Left = InInput.Mouse.Left;
158   Объявляет — const FDeviceButtonState& Middle = InInput.Mouse.Middle;
159   Объявляет — const FDeviceButtonState& Right = InInput.Mouse.Right;
161   Объявляет — const bool bLeftChanged = HandlesLeftMouseButton() ? Left.bPressed || Left.bReleased : false;
162   Объявляет — const bool bMiddleChanged = HandlesMiddleMouseButton() ? Middle.bPressed || Middle.bReleased : false;
163   Объявляет — const bool bRightChanged = HandlesRightMouseButton() ? Right.bPressed || Right.bReleased : false;
165   Возвращает bLeftChanged || bMiddleChanged || bRightChanged
167 Возвращает false
```

<a id="sym-1032323"></a>

## USingleClickAndDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 5 · function

```
void USingleClickAndDragBehavior::Initialize(ISingleClickAndDragBehaviorTarget * InTarget)
```

AST · строки 5–13

```
7 Если (!ensure(InTarget))
9   Завершает вызов без значения
12 Записывает в Target значение InTarget
```

<a id="sym-1032324"></a>

## USingleClickAndDragBehavior::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 15 · function

```
FInputCapturePriority USingleClickAndDragBehavior::GetPriority()
```

AST · строки 15–22

```
17 Если (!bIsBeyondDragDistance && PendingDragPriority.IsSet())
19   Возвращает PendingDragPriority.GetValue()
21 Возвращает Super::GetPriority()
```

<a id="sym-1032325"></a>

## USingleClickAndDragBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 24 · function

```
FInputCaptureRequest USingleClickAndDragBehavior::WantsCapture(const FInputDeviceState & InInputState)
```

AST · строки 24–74

```
26 Если (!Target)
28   Возвращает FInputCaptureRequest::Ignore()
34 Если (bHasActiveCapture)
36   Возвращает FInputCaptureRequest::Ignore()
39 Если (IsPressed(InInputState) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(InInputState)))
41   Объявляет — const FInputDeviceRay DeviceRay = GetDeviceRay(InInputState);
42   Объявляет — const FInputRayHit HitResult = Target->CanBeginSingleClickAndDragSequence(DeviceRay);
44   Если (HitResult.bHit)
46     Если (!InitialMouseDownRay.IsSet())
48       Записывает в InitialMouseDownRay значение DeviceRay
49       Записывает в bIsBeyondDragDistance значение false
51     Иначе
53       Вызывает UpdateDragDistance(InInputState)
55     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
58 Иначе
58   Если (InitialMouseDownRay.IsSet() && IsDown(InInputState) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(InInputState)))
60     Объявляет — const FInputRayHit HitResult = Target->CanBeginSingleClickAndDragSequence(GetDeviceRay(InInputState));
61     Если (HitResult.bHit)
63       Вызывает UpdateDragDistance(InInputState)
64       Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
68 Если (InitialMouseDownRay.IsSet())
70   Вызывает InitialMouseDownRay.Reset()
73 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1032326"></a>

## USingleClickAndDragBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 76 · function

```
FInputCaptureUpdate USingleClickAndDragBehavior::BeginCapture(const FInputDeviceState & InInputState,EInputCaptureSide InCaptureSide)
```

AST · строки 76–93

```
78 Записывает в bHasActiveCapture значение true
80 Если (Target)
82   Вызывает Modifiers.UpdateModifiers(InInputState, Target)
85 Вызывает OnClickPressInternal(InInputState, InCaptureSide)
86 Записывает в bIsDragging значение false
87 Если (!InitialMouseDownRay.IsSet())
89   Записывает в InitialMouseDownRay значение GetDeviceRay(InInputState)
92 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1032327"></a>

## USingleClickAndDragBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 95 · function

```
FInputCaptureUpdate USingleClickAndDragBehavior::UpdateCapture(const FInputDeviceState & InInputState,const FInputCaptureData & InData)
```

AST · строки 95–141

```
99 Если ((GetSupportedDevices() & InInputState.InputDevice) == EInputDevices::None)
101   Возвращает FInputCaptureUpdate::Continue()
104 Если (!bIsDragging)
106   Вызывает UpdateDragDistance(InInputState)
108   Если (bIsBeyondDragDistance)
110     Записывает в bIsDragging значение true
111     Вызывает OnDragStartedInternal(InInputState, InData)
112     Возвращает FInputCaptureUpdate::Continue()
114   Иначе
114     Если (IsReleased(InInputState))
116       Если (bIsBeyondDragDistance)
118         Записывает в bHasActiveCapture значение false
119         Вызывает InitialMouseDownRay.Reset()
120         Возвращает FInputCaptureUpdate::End()
124       Вызывает OnClickReleaseInternal(InInputState, InData)
125       Возвращает FInputCaptureUpdate::End()
128   Возвращает FInputCaptureUpdate::Continue()
131 Если (IsReleased(InInputState))
133   Вызывает OnClickReleaseInternal(InInputState, InData)
134   Возвращает FInputCaptureUpdate::End()
136 Иначе
138   Вызывает OnClickDragInternal(InInputState, InData)
139   Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1032328"></a>

## USingleClickAndDragBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 143 · function

```
void USingleClickAndDragBehavior::ForceEndCapture(const FInputCaptureData & InData)
```

AST · строки 143–152

```
145 Записывает в bHasActiveCapture значение false
146 Вызывает InitialMouseDownRay.Reset()
148 Если (Target)
150   Вызывает Target->OnTerminateSingleClickAndDragSequence()
```

<a id="sym-1032329"></a>

## USingleClickAndDragBehavior::UpdateDragDistance

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 154 · function

```
void USingleClickAndDragBehavior::UpdateDragDistance(const FInputDeviceState & InInputState)
```

AST · строки 154–165

```
156 Если (InitialMouseDownRay.IsSet())
158   Объявляет — const float DistanceSquared = static_cast<float>((InInputState.Mouse.Position2D - InitialMouseDownRay.GetValue().ScreenPosition).SizeSquared());
159   Записывает в bIsBeyondDragDistance значение DistanceSquared >= (DragDistanceThreshold * DragDistanceThreshold)
161 Иначе
163   Записывает в bIsBeyondDragDistance значение false
```

<a id="sym-1032330"></a>

## USingleClickAndDragBehavior::GetDeviceRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 167 · function

```
FInputDeviceRay USingleClickAndDragBehavior::GetDeviceRay(const FInputDeviceState & InInputDeviceState)
```

AST · строки 167–177

```
169 Если (InInputDeviceState.IsFromDevice(EInputDevices::Mouse))
171   Записывает в ActiveDevice значение EInputDevices::Mouse
172   Объявляет — const FVector2D& MousePosition = UsesUnboundedCursor() ? InInputDeviceState.Mouse.UnboundedPosition2D : InInputDeviceState.Mouse.Position2D;
173   Объявляет — const FRay& WorldRay = UsesUnboundedCursor() ? InInputDeviceState.Mouse.UnboundedWorldRay : InInputDeviceState.Mouse.WorldRay;
174   Возвращает FInputDeviceRay(WorldRay, MousePosition)
176 Возвращает FInputDeviceRay(FRay(FVector::ZeroVector, FVector(0, 0, 1), true))
```

<a id="sym-1032331"></a>

## USingleClickAndDragBehavior::UsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 179 · function

```
bool USingleClickAndDragBehavior::UsesUnboundedCursor() const
```

AST · строки 179–182

```
181 Возвращает UseUnboundedCursor.IsSet() ? UseUnboundedCursor.Get() : false
```

<a id="sym-1032332"></a>

## USingleClickAndDragBehavior::SetUsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 184 · function

```
void USingleClickAndDragBehavior::SetUsesUnboundedCursor(TAttribute<bool> InUsesUnboundedCursor)
```

Выполняет присваивание UseUnboundedCursor из InUsesUnboundedCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в UseUnboundedCursor значение InUsesUnboundedCursor
```

<a id="sym-1032333"></a>

## USingleClickAndDragBehavior::SetPendingDragPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 189 · function

```
void USingleClickAndDragBehavior::SetPendingDragPriority(TOptional<FInputCapturePriority> InPriority)
```

Выполняет присваивание PendingDragPriority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в PendingDragPriority значение InPriority
```

<a id="sym-1032334"></a>

## USingleClickAndDragBehavior::OnClickPressInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 194 · function

```
void USingleClickAndDragBehavior::OnClickPressInternal(const FInputDeviceState & InInput,EInputCaptureSide InSide)
```

AST · строки 194–200

```
196 Если (Target)
198   Вызывает Target->OnClickPress(GetDeviceRay(InInput))
```

<a id="sym-1032335"></a>

## USingleClickAndDragBehavior::OnDragStartedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 202 · function

```
void USingleClickAndDragBehavior::OnDragStartedInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 202–208

```
204 Если (Target)
206   Вызывает Target->OnDragStart(GetDeviceRay(InInput))
```

<a id="sym-1032336"></a>

## USingleClickAndDragBehavior::OnClickDragInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 210 · function

```
void USingleClickAndDragBehavior::OnClickDragInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 210–216

```
212 Если (Target)
214   Вызывает Target->OnClickDrag(GetDeviceRay(InInput))
```

<a id="sym-1032337"></a>

## USingleClickAndDragBehavior::OnClickReleaseInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 218 · function

```
void USingleClickAndDragBehavior::OnClickReleaseInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 218–228

```
220 Записывает в bHasActiveCapture значение false
222 Если (Target)
224   Вызывает Target->OnClickRelease(GetDeviceRay(InInput), bIsDragging)
227 Вызывает InitialMouseDownRay.Reset()
```

<a id="sym-1032338"></a>

## ULocalSingleClickAndDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 230 · function

```
void ULocalSingleClickAndDragBehavior::Initialize(ISingleClickAndDragBehaviorTarget * InTarget)
```

AST · строки 230–234

```
232 Записывает в FallbackTarget значение InTarget
233 Вызывает USingleClickAndDragBehavior::Initialize(this)
```

<a id="sym-1032339"></a>

## ULocalSingleClickAndDragBehavior::CanBeginSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 236 · function

```
FInputRayHit ULocalSingleClickAndDragBehavior::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 236–247

```
238 Если (CanBeginSingleClickAndDragSequenceFunc)
240   Возвращает CanBeginSingleClickAndDragSequenceFunc(InPressPos)
242 Если (FallbackTarget)
244   Возвращает FallbackTarget->CanBeginSingleClickAndDragSequence(InPressPos)
246 Возвращает FInputRayHit()
```

<a id="sym-1032340"></a>

## ULocalSingleClickAndDragBehavior::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 249 · function

```
void ULocalSingleClickAndDragBehavior::OnClickPress(const FInputDeviceRay & InPressPos)
```

AST · строки 249–259

```
251 Если (OnClickPressFunc)
253   Вызывает OnClickPressFunc(InPressPos)
255 Иначе
255   Если (FallbackTarget)
257     Вызывает FallbackTarget->OnClickPress(InPressPos)
```

<a id="sym-1032341"></a>

## ULocalSingleClickAndDragBehavior::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 261 · function

```
void ULocalSingleClickAndDragBehavior::OnDragStart(const FInputDeviceRay & InDragPos)
```

AST · строки 261–271

```
263 Если (OnDragStartFunc)
265   Вызывает OnDragStartFunc(InDragPos)
267 Иначе
267   Если (FallbackTarget)
269     Вызывает FallbackTarget->OnDragStart(InDragPos)
```

<a id="sym-1032342"></a>

## ULocalSingleClickAndDragBehavior::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 273 · function

```
void ULocalSingleClickAndDragBehavior::OnClickDrag(const FInputDeviceRay & InDragPos)
```

AST · строки 273–283

```
275 Если (OnClickDragFunc)
277   Вызывает OnClickDragFunc(InDragPos)
279 Иначе
279   Если (FallbackTarget)
281     Вызывает FallbackTarget->OnClickDrag(InDragPos)
```

<a id="sym-1032343"></a>

## ULocalSingleClickAndDragBehavior::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 285 · function

```
void ULocalSingleClickAndDragBehavior::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

AST · строки 285–295

```
287 Если (OnClickReleaseFunc)
289   Вызывает OnClickReleaseFunc(InReleasePos, bInIsDragOperation)
291 Иначе
291   Если (FallbackTarget)
293     Вызывает FallbackTarget->OnClickRelease(InReleasePos, bInIsDragOperation)
```

<a id="sym-1032344"></a>

## ULocalSingleClickAndDragBehavior::OnTerminateSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/SingleClickAndDragBehavior.cpp, строка 297 · function

```
void ULocalSingleClickAndDragBehavior::OnTerminateSingleClickAndDragSequence()
```

AST · строки 297–307

```
299 Если (OnTerminateSingleClickAndDragSequenceFunc)
301   Вызывает OnTerminateSingleClickAndDragSequenceFunc()
303 Иначе
303   Если (FallbackTarget)
305     Вызывает FallbackTarget->OnTerminateSingleClickAndDragSequence()
```

<a id="sym-1032345"></a>

## UViewportClickBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 7 · function

```
void UViewportClickBehavior::Initialize(IViewportClickBehaviorTarget * InTarget)
```

AST · строки 7–13

```
9 Вызывает check (InTarget != nullptr)
10 Записывает в Target значение InTarget
12 Записывает в DefaultPriority значение UE::Editor::ViewportInteractions::CLICK_PRIORITY
```

<a id="sym-1032346"></a>

## UViewportClickBehavior::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 15 · function

```
FInputCapturePriority UViewportClickBehavior::GetPriority()
```

AST · строки 15–22

```
17 Если (const FInputCapturePriority* Priority = CachedCapturePriority.GetPtrOrNull())
19   Возвращает *Priority
21 Возвращает Super::GetPriority()
```

<a id="sym-1032347"></a>

## UViewportClickBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 24 · function

```
FInputCaptureRequest UViewportClickBehavior::WantsCapture(const FInputDeviceState & InInputState)
```

AST · строки 24–61

```
26 Если (!Target)
28   Возвращает FInputCaptureRequest::Ignore()
31 Если (!CachedCapturePriority.IsSet())
33   Записывает в CachedCapturePriority значение GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage::Start, InInputState)
35 Иначе
35   Если (InInputState.IsFromDevice(EInputDevices::Mouse))
37     Объявляет — TOptional<FInputCapturePriority> NewPriority = GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage::Continue, InInputState);
42     Если (NewPriority.IsSet() || !bIsClicking)
44       Записывает в CachedCapturePriority значение NewPriority
48 Если (!CachedCapturePriority.IsSet())
50   Возвращает FInputCaptureRequest::Ignore()
53 Объявляет — const FInputRayHit HitResult = Target->IsHitByClick(GetDeviceRay(InInputState));
54 Если (!HitResult.bHit)
56   Вызывает CachedCapturePriority.Reset()
57   Возвращает FInputCaptureRequest::Ignore()
60 Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
```

<a id="sym-1032348"></a>

## UViewportClickBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 63 · function

```
FInputCaptureUpdate UViewportClickBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 63–69

```
65 Вызывает OnStateUpdatedInternal(InputState)
66 Вызывает OnClickDownInternal(InputState)
67 Записывает в bIsClicking значение true
68 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1032349"></a>

## UViewportClickBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 71 · function

```
FInputCaptureUpdate UViewportClickBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

AST · строки 71–94

```
75 Если (!InputState.IsFromDevice(EInputDevices::Mouse))
77   Возвращает FInputCaptureUpdate::Continue()
80 Если (Bindings.DidAnyBindingStateChange(InputState))
82   Вызывает OnStateUpdatedInternal(InputState)
85 Записывает в CachedCapturePriority значение GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage::Continue, InputState)
86 Если (!CachedCapturePriority.IsSet())
88   Вызывает OnClickUpInternal(InputState)
89   Записывает в bIsClicking значение false
90   Возвращает FInputCaptureUpdate::End()
93 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1032350"></a>

## UViewportClickBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 96 · function

```
void UViewportClickBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

AST · строки 96–104

```
98 Вызывает CachedCapturePriority.Reset()
99 Записывает в bIsClicking значение false
100 Если (Target)
102   Вызывает Target->OnForceEndCapture()
```

<a id="sym-1032351"></a>

## UViewportClickBehavior::SetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 106 · function

```
void UViewportClickBehavior::SetBindings(const TArray<UE::Editor::ViewportInteractions::FButtonBinding> & InBindings)
```

Выполняет присваивание Bindings из InBindings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в Bindings значение InBindings
```

<a id="sym-1032352"></a>

## UViewportClickBehavior::GetDeviceRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 111 · function

```
FInputDeviceRay UViewportClickBehavior::GetDeviceRay(const FInputDeviceState & InInputDeviceState)
```

AST · строки 111–122

```
113 Если (InInputDeviceState.IsFromDevice(EInputDevices::Mouse))
115   Объявляет — const FVector2D& MousePosition = GetMousePosition(InInputDeviceState);
116   Объявляет — const FRay& WorldRay = InInputDeviceState.Mouse.WorldRay;
118   Возвращает FInputDeviceRay(WorldRay, MousePosition)
121 Возвращает FInputDeviceRay(FRay(FVector::ZeroVector, FVector(0, 0, 1), true))
```

<a id="sym-1032353"></a>

## UViewportClickBehavior::GetMousePosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 124 · function

```
const FVector2D & UViewportClickBehavior::GetMousePosition(const FInputDeviceState & InInputDeviceState) const
```

Границы Ctags · строки 124–127

```
126 Возвращает InInputDeviceState.Mouse.Position2D
```

<a id="sym-1032354"></a>

## UViewportClickBehavior::OnClickDownInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 129 · function

```
void UViewportClickBehavior::OnClickDownInternal(const FInputDeviceState & InputState)
```

AST · строки 129–135

```
131 Если (Target)
133   Вызывает Target->OnClickDown(GetDeviceRay(InputState))
```

<a id="sym-1032355"></a>

## UViewportClickBehavior::OnClickUpInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 137 · function

```
void UViewportClickBehavior::OnClickUpInternal(const FInputDeviceState & InputState)
```

AST · строки 137–143

```
139 Если (Target)
141   Вызывает Target->OnClickUp(GetDeviceRay(InputState))
```

<a id="sym-1032356"></a>

## UViewportClickBehavior::OnStateUpdatedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 145 · function

```
void UViewportClickBehavior::OnStateUpdatedInternal(const FInputDeviceState & InInputDeviceState)
```

AST · строки 145–151

```
147 Если (Target)
149   Вызывает Target->OnStateUpdated(InInputDeviceState)
```

<a id="sym-1032357"></a>

## UViewportClickBehavior::GetCapturePriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickBehavior.cpp, строка 153 · function

```
TOptional<FInputCapturePriority> UViewportClickBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

AST · строки 153–162

```
155 Объявляет — const int32 Complexity = Bindings.GetBindingComplexity(Stage, InputState);
156 Если (Complexity <= 0)
158   Возвращает TOptional<FInputCapturePriority>()
161 Возвращает DefaultPriority.MakeHigher(Complexity * FInputCapturePriority::BINDING_COMPLEXITY_PRIORITY_STEP)
```

<a id="sym-1032358"></a>

## UViewportClickDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 16 · function

```
void UViewportClickDragBehavior::Initialize(IViewportClickDragBehaviorTarget * InTarget)
```

AST · строки 16–23

```
18 Вызывает check(InTarget != nullptr)
19 Записывает в Target значение InTarget
21 Записывает в DefaultPriority значение UE::Editor::ViewportInteractions::DRAG_PRIORITY
22 Записывает в DragConfirmedPriority значение UE::Editor::ViewportInteractions::DRAG_CONFIRMED_PRIORITY
```

<a id="sym-1032359"></a>

## UViewportClickDragBehavior::SetDragConfirmedPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 25 · function

```
void UViewportClickDragBehavior::SetDragConfirmedPriority(FInputCapturePriority InDragConfirmedPriority)
```

Выполняет присваивание DragConfirmedPriority из InDragConfirmedPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в DragConfirmedPriority значение InDragConfirmedPriority
```

<a id="sym-1032360"></a>

## UViewportClickDragBehavior::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 30 · function

```
FInputCapturePriority UViewportClickDragBehavior::GetPriority()
```

AST · строки 30–37

```
32 Если (const FInputCapturePriority* Priority = CachedCapturePriority.GetPtrOrNull())
34   Возвращает *Priority
36 Возвращает Super::GetPriority()
```

<a id="sym-1032361"></a>

## UViewportClickDragBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 39 · function

```
FInputCaptureRequest UViewportClickDragBehavior::WantsCapture(const FInputDeviceState & InInputState)
```

AST · строки 39–86

```
41 Объявляет — const FVector2D& MousePosition = GetMousePosition(InInputState);
43 Если (!MouseTraveledDistance.IsSet())
45   Записывает в CachedCapturePriority значение GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage::Start, InInputState)
46   Если (CachedCapturePriority.IsSet())
49     Записывает в bDragging значение false
52     Записывает в MouseTraveledDistance значение 0.0f
55     Записывает в MouseDownPosition значение MousePosition
57   Иначе
59     Возвращает FInputCaptureRequest::Ignore()
62 Иначе
64   Если (InInputState.IsFromDevice(EInputDevices::Mouse))
66     Записывает в CachedCapturePriority значение GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage::Continue, InInputState)
67     Если (!CachedCapturePriority.IsSet())
69       Записывает в MouseTraveledDistance значение TOptional<float>()
70       Возвращает FInputCaptureRequest::Ignore()
74   Записывает в MouseTraveledDistance значение static_cast<float>(FVector2D::Distance(MousePosition, MouseDownPosition))
77 Объявляет — const FInputRayHit HitResult = Target->CanBeginClickDragSequence(GetDeviceRay(InInputState));
78 Если (!HitResult.bHit)
80   Записывает в MouseTraveledDistance значение TOptional<float>()
81   Вызывает CachedCapturePriority.Reset()
82   Возвращает FInputCaptureRequest::Ignore()
85 Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
```

<a id="sym-1032362"></a>

## UViewportClickDragBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 88 · function

```
FInputCaptureUpdate UViewportClickDragBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 88–104

```
90 Если (Target)
92   Вызывает Target->OnBeginCapture(GetDeviceRay(InputState))
95 Вызывает OnStateUpdatedInternal(InputState)
97 Если (!bDragging && (!RequireDistanceThresholdOnCapture.Get(false) || HasMovedEnoughForDrag()))
99   Записывает в bDragging значение true
100   Вызывает OnDragStartInternal(InputState)
103 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1032363"></a>

## UViewportClickDragBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 106 · function

```
FInputCaptureUpdate UViewportClickDragBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

AST · строки 106–148

```
108 Объявляет — const FVector2D& MousePosition = GetMousePosition(InputState);
112 Если (!InputState.IsFromDevice(EInputDevices::Mouse))
114   Возвращает FInputCaptureUpdate::Continue()
117 Если (GetBindings().DidAnyBindingStateChange(InputState))
119   Вызывает OnStateUpdatedInternal(InputState)
122 Записывает в CachedCapturePriority значение GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage::Continue, InputState)
123 Если (!CachedCapturePriority.IsSet())
125   Если (bDragging)
127     Вызывает OnDragEndInternal(InputState, CaptureData)
129   Записывает в MouseTraveledDistance значение TOptional<float>()
130   Вызывает Target->OnEndCapture(IViewportClickDragBehaviorTarget::EEndCaptureReason::End)
131   Возвращает FInputCaptureUpdate::End()
134 Записывает в MouseTraveledDistance значение static_cast<float>(FVector2D::Distance(MousePosition, MouseDownPosition))
136 Если (!bDragging && HasMovedEnoughForDrag())
138   Записывает в bDragging значение true
139   Вызывает OnDragStartInternal(InputState)
142 Если (bDragging)
144   Вызывает OnClickDragInternal(InputState, CaptureData)
147 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1032364"></a>

## UViewportClickDragBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 150 · function

```
void UViewportClickDragBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

AST · строки 150–161

```
152 Записывает в MouseTraveledDistance значение TOptional<float>()
153 Вызывает CachedCapturePriority.Reset()
155 Если (bDragging)
157   Вызывает OnDragEndInternal(FInputDeviceState(), CaptureData)
160 Вызывает Target->OnEndCapture(IViewportClickDragBehaviorTarget::EEndCaptureReason::Forced)
```

<a id="sym-1032365"></a>

## UViewportClickDragBehavior::SetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 163 · function

```
void UViewportClickDragBehavior::SetBindings(const TArray<UE::Editor::ViewportInteractions::FButtonBinding> & InBindings)
```

Выполняет присваивание Bindings из InBindings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в Bindings значение InBindings
```

<a id="sym-1032366"></a>

## UViewportClickDragBehavior::SetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 168 · function

```
void UViewportClickDragBehavior::SetBindings(const FGetBindingsDelegate & InDelegate)
```

Выполняет присваивание GetBindingsDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в GetBindingsDelegate значение InDelegate
```

<a id="sym-1032367"></a>

## UViewportClickDragBehavior::GetDeviceRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 173 · function

```
FInputDeviceRay UViewportClickDragBehavior::GetDeviceRay(const FInputDeviceState & InInputDeviceState)
```

AST · строки 173–184

```
175 Если (InInputDeviceState.IsFromDevice(EInputDevices::Mouse))
177   Объявляет — const FVector2D& MousePosition = GetMousePosition(InInputDeviceState);
178   Объявляет — const FRay& WorldRay = UsesUnboundedCursor() ? InInputDeviceState.Mouse.UnboundedWorldRay : InInputDeviceState.Mouse.WorldRay;
180   Возвращает FInputDeviceRay(WorldRay, MousePosition)
183 Возвращает FInputDeviceRay(FRay(FVector::ZeroVector, FVector(0, 0, 1), true))
```

<a id="sym-1032368"></a>

## UViewportClickDragBehavior::GetMousePosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 186 · function

```
const FVector2D & UViewportClickDragBehavior::GetMousePosition(const FInputDeviceState & InInputDeviceState) const
```

Границы Ctags · строки 186–189

```
188 Возвращает UsesUnboundedCursor() ? InInputDeviceState.Mouse.UnboundedPosition2D : InInputDeviceState.Mouse.Position2D
```

<a id="sym-1032369"></a>

## UViewportClickDragBehavior::UsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 191 · function

```
bool UViewportClickDragBehavior::UsesUnboundedCursor() const
```

AST · строки 191–194

```
193 Возвращает UnboundedCursor.IsSet() ? UnboundedCursor.Get() : false
```

<a id="sym-1032370"></a>

## UViewportClickDragBehavior::SetUsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 196 · function

```
void UViewportClickDragBehavior::SetUsesUnboundedCursor(TAttribute<bool> InUsesUnboundedCursor)
```

Выполняет присваивание UnboundedCursor из InUsesUnboundedCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–199

```
198 Записывает в UnboundedCursor значение InUsesUnboundedCursor
```

<a id="sym-1032371"></a>

## UViewportClickDragBehavior::SetRequireDistanceThresholdOnCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 201 · function

```
void UViewportClickDragBehavior::SetRequireDistanceThresholdOnCapture(TAttribute<bool> InRequireDistanceThresholdOnCapture)
```

Выполняет присваивание RequireDistanceThresholdOnCapture из InRequireDistanceThresholdOnCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в RequireDistanceThresholdOnCapture значение InRequireDistanceThresholdOnCapture
```

<a id="sym-1032372"></a>

## UViewportClickDragBehavior::ResetDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 206 · function

```
void UViewportClickDragBehavior::ResetDrag(const FInputDeviceState & InputState)
```

AST · строки 206–215

```
208 Если (bDragging)
210   Вызывает OnDragEndInternal(InputState, {})
213 Записывает в MouseDownPosition значение GetMousePosition(InputState)
214 Записывает в MouseTraveledDistance значение 0.0f
```

<a id="sym-1032373"></a>

## UViewportClickDragBehavior::OnDragStartInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 217 · function

```
void UViewportClickDragBehavior::OnDragStartInternal(const FInputDeviceState & InputState)
```

AST · строки 217–220

```
219 Вызывает Target->OnDragStart(GetDeviceRay(InputState))
```

<a id="sym-1032374"></a>

## UViewportClickDragBehavior::OnClickDragInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 222 · function

```
void UViewportClickDragBehavior::OnClickDragInternal(const FInputDeviceState & InputState,const FInputCaptureData & Data)
```

AST · строки 222–228

```
224 Вызывает Target->OnDrag({ .Ray = GetDeviceRay(InputState), .ScreenDelta = UsesUnboundedCursor() ? InputState.Mouse.UnboundedMouseDelta2D : InputState.Mouse.Delta2D })
```

<a id="sym-1032375"></a>

## UViewportClickDragBehavior::OnDragEndInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 230 · function

```
void UViewportClickDragBehavior::OnDragEndInternal(const FInputDeviceState & InputState,const FInputCaptureData & Data)
```

AST · строки 230–234

```
232 Вызывает Target->OnDragEnd(GetDeviceRay(InputState))
233 Записывает в bDragging значение false
```

<a id="sym-1032376"></a>

## UViewportClickDragBehavior::OnStateUpdatedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 236 · function

```
void UViewportClickDragBehavior::OnStateUpdatedInternal(const FInputDeviceState & InInputDeviceState)
```

Передаёт управление Target->OnStateUpdated с аргументами InInputDeviceState. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает Target->OnStateUpdated(InInputDeviceState)
```

<a id="sym-1032377"></a>

## UViewportClickDragBehavior::HasMovedEnoughForDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 241 · function

```
bool UViewportClickDragBehavior::HasMovedEnoughForDrag() const
```

AST · строки 241–255

```
243 Если (const float* TraveledDistance = MouseTraveledDistance.GetPtrOrNull())
245   Объявляет — const float Override = UE::Editor::ViewportInteractions::DragThresholdOverride.GetValueOnAnyThread();
246   Объявляет — const float EffectiveThreshold = Override >= 0.0f ? Override : DragDistanceThreshold;
248   Если (*TraveledDistance > EffectiveThreshold)
250     Возвращает true
254 Возвращает false
```

<a id="sym-1032378"></a>

## UViewportClickDragBehavior::GetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 257 · function

```
const UE::Editor::ViewportInteractions::FButtonBindings & UViewportClickDragBehavior::GetBindings() const
```

Границы Ctags · строки 257–264

```
259 Если (GetBindingsDelegate.IsBound())
261   Возвращает GetBindingsDelegate.Execute()
263 Возвращает Bindings
```

<a id="sym-1032379"></a>

## UViewportClickDragBehavior::GetCapturePriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportClickDragBehavior.cpp, строка 266 · function

```
TOptional<FInputCapturePriority> UViewportClickDragBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

AST · строки 266–282

```
268 Объявляет — FInputCapturePriority BasePriority = DefaultPriority;
270 Если (HasMovedEnoughForDrag())
272   Записывает в BasePriority значение DragConfirmedPriority
275 Объявляет — const int32 Complexity = GetBindings().GetBindingComplexity(Stage, InputState);
276 Если (Complexity <= 0)
278   Возвращает TOptional<FInputCapturePriority>()
281 Возвращает BasePriority.MakeHigher(Complexity * FInputCapturePriority::BINDING_COMPLEXITY_PRIORITY_STEP)
```

<a id="sym-1032380"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportInteractionBindings.cpp, строка 10 · function

```
UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings(const TArray<FButtonBinding> & InBindings)
```

AST · строки 10–14

```
11 Инициализирует — : Bindings(InBindings)
13 Записывает в bRequiresTrigger значение Algo::FindByPredicate(Bindings, [](const FButtonBinding& InBinding) { return InBinding.bTriggersStart; }) != nullptr
```

<a id="sym-1032381"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings::__anonab4a46c60102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportInteractionBindings.cpp, строка 13 · function

```
UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings::__anonab4a46c60102(const FButtonBinding& InBinding)
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — []
13 Возвращает InBinding.bTriggersStart
```

<a id="sym-1032382"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::GetBindingComplexity

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportInteractionBindings.cpp, строка 16 · function

```
int32 UE::Editor::ViewportInteractions::FButtonBindings::GetBindingComplexity(EInputStage Stage,const FInputDeviceState & InputDeviceState) const
```

AST · строки 16–31

```
18 Объявляет — int32 Complexity = 0;
19 Объявляет — bool bHasTrigger = false;
21 Перебор — for (const FButtonBinding& Binding : Bindings)
23   Вызывает ProcessBinding(Stage, InputDeviceState, Binding, Complexity, bHasTrigger)
24   Если (Complexity == INDEX_NONE)
26     Возвращает INDEX_NONE
30 Возвращает (!bRequiresTrigger || bHasTrigger) ? Complexity : INDEX_NONE
```

<a id="sym-1032383"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::DidAnyBindingStateChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportInteractionBindings.cpp, строка 33 · function

```
bool UE::Editor::ViewportInteractions::FButtonBindings::DidAnyBindingStateChange(const FInputDeviceState & InputDeviceState) const
```

AST · строки 33–64

```
35 Перебор — for (const FButtonBinding& Binding : Bindings)
37   Если (TSharedPtr<FUICommandInfo> Command = Binding.Command.Pin())
39     Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
41       Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
42       Объявляет — const FInputChord& Chord = *Command->GetActiveChord(ChordIndex);
43       Если (Chord.IsValidChord())
45         Объявляет — const FDeviceButtonState State = InputDeviceState.GetButtonState(Chord.Key);
46         Если (State.bPressed || State.bReleased)
48           Возвращает true
53   Иначе
55     Объявляет — const FDeviceButtonState State = InputDeviceState.GetButtonState(Binding.Chord.Key);
56     Если (State.bPressed || State.bReleased)
58       Возвращает true
63 Возвращает false
```

<a id="sym-1032384"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::ProcessBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportInteractionBindings.cpp, строка 66 · function

```
void UE::Editor::ViewportInteractions::FButtonBindings::ProcessBinding(EInputStage Stage,const FInputDeviceState & InputDeviceState,const FButtonBinding & Binding,int32 & OutComplexity,bool & bOutTrigger)
```

AST · строки 66–105

```
68 Если (TSharedPtr<FUICommandInfo> Command = Binding.Command.Pin())
70   Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
72     Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
73     Объявляет — const FInputChord& Chord = *Command->GetActiveChord(ChordIndex);
74     Если (Chord.IsValidChord())
77       Объявляет — int32 ChordComplexity = 0;
78       Объявляет — bool bHasTrigger = false;
80       Вызывает ProcessBindingChord(Stage, InputDeviceState, Binding, Chord, ChordComplexity, bHasTrigger)
81       Если (ChordComplexity == INDEX_NONE)
83         Переходит к следующей итерации — continue;
86       Если (ChordComplexity > 0)
88         Обновляет OutComplexity операцией += с ChordComplexity
89         Записывает в bOutTrigger значение bOutTrigger || bHasTrigger
90         Завершает вызов без значения
96   Если (Stage == EInputStage::Start ? Binding.bRequiredToStart : Binding.bRequiredToContinue)
98     Записывает в OutComplexity значение INDEX_NONE
101 Иначе
103   Вызывает ProcessBindingChord(Stage, InputDeviceState, Binding, Binding.Chord, OutComplexity, bOutTrigger)
```

<a id="sym-1032385"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::ProcessBindingChord

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportInteractionBindings.cpp, строка 107 · function

```
void UE::Editor::ViewportInteractions::FButtonBindings::ProcessBindingChord(EInputStage Stage,const FInputDeviceState & InputDeviceState,const FButtonBinding & Binding,const FInputChord & Chord,int32 & OutComplexity,bool & bOutTrigger)
```

AST · строки 107–140

```
109 Объявляет — const FDeviceButtonState State = InputDeviceState.GetButtonState(Chord.Key);
111 Объявляет — const bool bRequired = Stage == EInputStage::Start ? Binding.bRequiredToStart : Binding.bRequiredToContinue;
113 Операция — #define CHECK_REQUIRED(value) if (value) { ++OutComplexity; } else if (bRequired) { OutComplexity = INDEX_NONE; return; }
115 Вызывает CHECK_REQUIRED(State.bDown)
117 Если (Chord.NeedsShift())
119   Вызывает CHECK_REQUIRED(InputDeviceState.bShiftKeyDown)
122 Если (Chord.NeedsAlt())
124   Вызывает CHECK_REQUIRED(InputDeviceState.bAltKeyDown)
127 Если (Chord.NeedsControl())
129   Вызывает CHECK_REQUIRED(InputDeviceState.bCtrlKeyDown)
132 Если (Chord.NeedsCommand())
134   Вызывает CHECK_REQUIRED(InputDeviceState.bCmdKeyDown)
137 Операция — #undef CHECK_REQUIRED
139 Записывает в bOutTrigger значение bOutTrigger || (Binding.bTriggersStart && (Stage == EInputStage::Start ? State.bPressed : State.bDown))
```

<a id="sym-1032386"></a>

## UViewportQuickToggleInputBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 6 · function

```
void UViewportQuickToggleInputBehavior::Initialize(IQuickToggleBehaviorTarget * InTarget,const FKey & InKey)
```

AST · строки 6–12

```
8 Вызывает Super::Initialize(InTarget, InKey)
10 Записывает в QuickToggleTarget значение InTarget
11 Вызывает KeyPressedTime.Init(0.0, 1)
```

<a id="sym-1032387"></a>

## UViewportQuickToggleInputBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 14 · function

```
void UViewportQuickToggleInputBehavior::Initialize(IQuickToggleBehaviorTarget * InTarget,const TArray<FKey> & InKeys)
```

AST · строки 14–20

```
16 Вызывает Super::Initialize(InTarget, InKeys)
18 Записывает в QuickToggleTarget значение InTarget
19 Вызывает KeyPressedTime.Init(0.0, InKeys.Num())
```

<a id="sym-1032388"></a>

## UViewportQuickToggleInputBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 22 · function

```
FInputCaptureRequest UViewportQuickToggleInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

Возвращает результат Super::WantsCapture с аргументами InputState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Super::WantsCapture(InputState)
```

<a id="sym-1032389"></a>

## UViewportQuickToggleInputBehavior::WantsForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 27 · function

```
bool UViewportQuickToggleInputBehavior::WantsForceEndCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-1032390"></a>

## UViewportQuickToggleInputBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 32 · function

```
void UViewportQuickToggleInputBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

AST · строки 32–43

```
37 Если (QuickToggleTarget)
39   Вызывает QuickToggleTarget->OnForceEndCapture()
42 Вызывает KeyPressedTime.Init(0.0, KeyPressedTime.Num())
```

<a id="sym-1032391"></a>

## UViewportQuickToggleInputBehavior::OnKeyPressedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 45 · function

```
void UViewportQuickToggleInputBehavior::OnKeyPressedInternal(const FInputDeviceState & Input)
```

AST · строки 45–54

```
47 Вызывает Super::OnKeyPressedInternal(Input)
49 Объявляет — const int32 KeyIndex = TargetKeys.Find(Input.Keyboard.ActiveKey.Button);
50 Если (KeyIndex > -1)
52   Записывает в KeyPressedTime[KeyIndex] значение FPlatformTime::Seconds()
```

<a id="sym-1032392"></a>

## UViewportQuickToggleInputBehavior::OnKeyReleasedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 56 · function

```
void UViewportQuickToggleInputBehavior::OnKeyReleasedInternal(const FInputDeviceState & Input)
```

AST · строки 56–74

```
58 Если (QuickToggleTarget && CanQuickToggle(Input))
61   Объявляет — FKey Key = Input.Keyboard.ActiveKey.Button;
62   Объявляет — const int32 KeyIndex = TargetKeys.Find(Key);
63   Если (KeyIndex > -1)
65     Объявляет — const double TimeSinceLastPress = FPlatformTime::Seconds() - KeyPressedTime[KeyIndex];
66     Если (TimeSinceLastPress <= QuickToggleDelay)
68       Вызывает QuickToggleTarget->OnQuickToggle(Key)
73 Вызывает Super::OnKeyReleasedInternal(Input)
```

<a id="sym-1032393"></a>

## UViewportQuickToggleInputBehavior::CanQuickToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Behaviors/ViewportQuickToggleInputBehavior.cpp, строка 76 · function

```
bool UViewportQuickToggleInputBehavior::CanQuickToggle(const FInputDeviceState & Input) const
```

AST · строки 76–79

```
78 Возвращает CanQuickToggleFunc == nullptr || CanQuickToggleFunc(Input)
```

<a id="sym-1032394"></a>

## TCVarToggle::TCVarToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/CVarToggle.h, строка 12 · function

```
TCVarToggle::TCVarToggle(const FString & InName)
```

AST · строки 12–20

```
13 Инициализирует — : Name(InName)
15 Если (IConsoleVariable* FoundCVar = IConsoleManager::Get().FindConsoleVariable(*InName, false))
17   Вызывает FoundCVar->GetValue(Value)
18   Записывает в OnChangedHandle значение FoundCVar->OnChangedDelegate().AddRaw(this, &TCVarToggle<ValueType>::OnChanged)
```

<a id="sym-1032395"></a>

## TCVarToggle::~TCVarToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/CVarToggle.h, строка 22 · function

```
TCVarToggle::~TCVarToggle()
```

AST · строки 22–28

```
24 Если (IConsoleVariable* FoundCVar = IConsoleManager::Get().FindConsoleVariable(*Name, false))
26   Вызывает FoundCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-1032396"></a>

## TCVarToggle::GetValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/CVarToggle.h, строка 30 · function

```
ValueType TCVarToggle::GetValue() const
```

AST · строки 30–30

```
30 Возвращает Value
```

<a id="sym-1032397"></a>

## TCVarToggle::SetValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/CVarToggle.h, строка 32 · function

```
void TCVarToggle::SetValue(const ValueType & InValue)
```

AST · строки 32–39

```
34 Если (IConsoleVariable* FoundCVar = IConsoleManager::Get().FindConsoleVariable(*Name, false))
36   Вызывает FoundCVar->Set(InValue)
37   Записывает в Value значение InValue
```

<a id="sym-1032398"></a>

## TCVarToggle::OnChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/CVarToggle.h, строка 42 · function

```
void TCVarToggle::OnChanged(IConsoleVariable * InCVar)
```

AST · строки 42–48

```
44 Если (InCVar)
46   Вызывает InCVar->GetValue(Value)
```

<a id="sym-1032399"></a>

## UE::Editor::GizmoSettings::Private::GetNestedPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 11 · function

```
const void * UE::Editor::GizmoSettings::Private::GetNestedPropertyValue(const void * InRootContainer,const TSharedPtr<FPropertyPath> & InPropertyPath)
```

AST · строки 11–58

```
13 Если (!InRootContainer || !InPropertyPath.IsValid() || InPropertyPath->GetNumProperties() == 0)
15   Возвращает nullptr
18 Объявляет — const void* CurrentContainer = InRootContainer;
21 Цикл — for (int32 PathIdx = 0; PathIdx < InPropertyPath->GetNumProperties(); ++PathIdx)
23   Объявляет — const FPropertyInfo& PropertyInfo = InPropertyPath->GetPropertyInfo(PathIdx);
24   Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
26   Если (!Property || !CurrentContainer)
28     Возвращает nullptr
32   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
35     Записывает в CurrentContainer значение Property->ContainerPtrToValuePtr<void>(CurrentContainer)
37   Иначе
37     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
40       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentContainer));
41       Объявляет — const int32 Index = PropertyInfo.ArrayIndex;
43       Если (!ArrayHelper.IsValidIndex(Index))
45         Возвращает nullptr
48       Записывает в CurrentContainer значение ArrayHelper.GetRawPtr(Index)
50     Иначе
53       Записывает в CurrentContainer значение Property->ContainerPtrToValuePtr<void>(CurrentContainer)
57 Возвращает CurrentContainer
```

<a id="sym-1032400"></a>

## UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 60 · function

```
const void * UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue(const FPropertyOuterVariant & InOuter,const TSharedPtr<FPropertyPath> & InPropertyPath,TSharedPtr<FStructOnScope> & OutDefaultStruct)
```

AST · строки 60–86

```
62 Если (!InOuter.IsValid() || !InPropertyPath.IsValid())
64   Возвращает nullptr
67 Если (InOuter.Struct.IsValid())
69   Записывает в OutDefaultStruct значение MakeShared<FStructOnScope>(InOuter.Struct->GetStruct())
70   Возвращает GetNestedPropertyValue(OutDefaultStruct->GetStructMemory(), InPropertyPath)
73 Если (InOuter.Object.IsValid())
75   Вызывает OutDefaultStruct.Reset()
76   Объявляет — const UObject* DefaultOuterObject = InOuter.Object->StaticClass()->GetDefaultObject();
77   Возвращает GetNestedPropertyValue(DefaultOuterObject, InPropertyPath)
80 Вызывает ensureAlwaysMsgf( false, TEXT("GetDefaultPropertyValue: Property '%s' had no outers to get a default value from."), *InPropertyPath->ToString())
85 Возвращает nullptr
```

<a id="sym-1032401"></a>

## UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 88 · function

```
const void * UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue(const TSharedPtr<IPropertyHandle> & InPropertyHandle,TSharedPtr<FStructOnScope> & OutDefaultStruct)
```

AST · строки 88–110

```
90 Объявляет — const FPropertyOuterVariant PropertyOuter = GetPropertyOuter(InPropertyHandle);
91 Если (!PropertyOuter.IsValid())
93   Возвращает nullptr
96 Объявляет — const TSharedPtr<FPropertyPath> PropertyPath = GetPropertyPathRelativeToOuter(InPropertyHandle, PropertyOuter);
97 Если (!PropertyPath.IsValid() || PropertyPath->GetNumProperties() == 0)
99   Возвращает nullptr
103 Объявляет — const void* DefaultValuePtr = GetDefaultPropertyValue(PropertyOuter, PropertyPath, OutDefaultStruct);
104 Если (!DefaultValuePtr)
106   Возвращает nullptr
109 Возвращает DefaultValuePtr
```

<a id="sym-1032402"></a>

## UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 112 · function

```
const void * UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 112–116

```
114 Объявляет — TSharedPtr<FStructOnScope> DefaultStruct = nullptr;
115 Возвращает GetDefaultPropertyValue(InPropertyHandle, DefaultStruct)
```

<a id="sym-1032403"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToStructOfType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 118 · function

```
TSharedPtr<FPropertyPath> UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToStructOfType(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const UScriptStruct * InStructType)
```

AST · строки 118–121

```
120 Возвращает GetPropertyPathRelativeToOuter(InPropertyHandle, FPropertyOuterVariant(InStructType->GetOwnerStruct()))
```

<a id="sym-1032404"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 123 · function

```
TSharedPtr<FPropertyPath> UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const FPropertyOuterVariant & InOuter)
```

AST · строки 123–189

```
125 Объявляет — const bool bIsStructOuter = InOuter.Struct.IsValid();
126 Объявляет — const bool bIsObjectOuter = InOuter.Object.IsValid();
128 Если (!ensure(bIsStructOuter || bIsObjectOuter))
130   Возвращает nullptr
133 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = InPropertyHandle->CreateFPropertyPath();
134 Объявляет — auto GetPropertyPathRelativeToOuterInternal = [&](const TUniqueFunction<bool(int32 InPathSegmentIndex, FProperty* InProperty)>&& InMatchFunc) { for (int32 PathSegmentIndex = 0; PathSegmentIndex < PropertyPath->GetNumProperties(); ++PathSegmentIndex) { const FPropertyInfo& PropertyInfo = PropertyPath->GetPropertyInfo(PathSegmentIndex); if (FProperty* PathSegmentProperty = PropertyInfo.Property.Get()) { if (InMatchFunc(PathSegmentIndex, PathSegmentProperty)) { // Found break; } } } return PropertyPath; };
152 Если (bIsStructOuter)
154   Возвращает GetPropertyPathRelativeToOuterInternal([&PropertyPath, OuterStructType = InOuter.Struct->GetStruct()](int32 InPathSegmentIndex, FProperty* InProperty) { if (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty)) { if (StructProperty->Struct == OuterStructType) { // Trim the path up until this segment PropertyPath = PropertyPath->TrimRoot(InPathSegmentIndex + 1); return true; } } return false; })
170 Если (bIsObjectOuter)
172   Возвращает GetPropertyPathRelativeToOuterInternal([&PropertyPath, OuterObjectType = InOuter.Object->StaticClass()](int32 InPathSegmentIndex, FProperty* InProperty) { if (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty)) { if (ObjectProperty->PropertyClass == OuterObjectType) { // Trim the path up until this segment PropertyPath = PropertyPath->TrimRoot(InPathSegmentIndex + 1); return true; } } return false; })
188 Возвращает nullptr
```

<a id="sym-1032405"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter::__anon3fbf706b0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 135 · function

```
UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter::__anon3fbf706b0102(const TUniqueFunction<bool(int32 InPathSegmentIndex, FProperty* InProperty)>&& InMatchFunc)
```

Лямбда AST · строки 135–150

```
134 Захват лямбды — [&]
136 Цикл — for (int32 PathSegmentIndex = 0; PathSegmentIndex < PropertyPath->GetNumProperties(); ++PathSegmentIndex)
138   Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetPropertyInfo(PathSegmentIndex);
139   Если (FProperty* PathSegmentProperty = PropertyInfo.Property.Get())
141     Если (InMatchFunc(PathSegmentIndex, PathSegmentProperty))
144       Выходит из ближайшего цикла или switch — break;
149 Возвращает PropertyPath
```

<a id="sym-1032406"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter::__anon3fbf706b0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 155 · function

```
UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter::__anon3fbf706b0202(int32 InPathSegmentIndex, FProperty* InProperty)
```

Лямбда AST · строки 155–167

```
154 Захват лямбды — [&PropertyPath, OuterStructType = InOuter.Struct->GetStruct()]
156 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
158   Если (StructProperty->Struct == OuterStructType)
161     Записывает в PropertyPath значение PropertyPath->TrimRoot(InPathSegmentIndex + 1)
162     Возвращает true
166 Возвращает false
```

<a id="sym-1032407"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter::__anon3fbf706b0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 173 · function

```
UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter::__anon3fbf706b0302(int32 InPathSegmentIndex, FProperty* InProperty)
```

Лямбда AST · строки 173–185

```
172 Захват лямбды — [&PropertyPath, OuterObjectType = InOuter.Object->StaticClass()]
174 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
176   Если (ObjectProperty->PropertyClass == OuterObjectType)
179     Записывает в PropertyPath значение PropertyPath->TrimRoot(InPathSegmentIndex + 1)
180     Возвращает true
184 Возвращает false
```

<a id="sym-1032408"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyOuter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.cpp, строка 191 · function

```
FPropertyOuterVariant UE::Editor::GizmoSettings::Private::GetPropertyOuter(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 191–223

```
193 Если (!InPropertyHandle.IsValid())
195   Возвращает FPropertyOuterVariant()
198 Объявляет — TArray<TSharedPtr<FStructOnScope>> OuterStructs;
199 Вызывает InPropertyHandle->GetOuterStructs(OuterStructs)
201 Если (!OuterStructs.IsEmpty())
203   Объявляет — const TSharedPtr<FStructOnScope> FirstOuterStruct = OuterStructs[0];
204   Возвращает FPropertyOuterVariant(FirstOuterStruct)
207 Объявляет — TArray<UObject*> OuterObjects;
208 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
209 Если (!OuterObjects.IsEmpty())
211   Объявляет — UObject* FirstOuterObject = OuterObjects[0];
212   Возвращает FPropertyOuterVariant(FirstOuterObject)
216 Объявляет — const FString PropertyPathString = FString(InPropertyHandle->GetPropertyPath());
217 Вызывает ensureAlwaysMsgf( false, TEXT("GetDefaultPropertyValue: Property '%s' had no valid outers."), *PropertyPathString)
222 Возвращает FPropertyOuterVariant()
```

<a id="sym-1032409"></a>

## UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::FPropertyOuterVariant

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 17 · prototype

```
UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::FPropertyOuterVariant()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1032410"></a>

## UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::FPropertyOuterVariant

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 19 · function

```
UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::FPropertyOuterVariant(UObject * InObject)
```

AST · строки 19–23

```
20 Инициализирует — : Object(MakeWeakObjectPtr(InObject)) , bIsValid(InObject != nullptr)
22 Пустое тело функции.
```

<a id="sym-1032411"></a>

## UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::FPropertyOuterVariant

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 25 · function

```
UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::FPropertyOuterVariant(const TSharedPtr<FStructOnScope> & InStruct)
```

AST · строки 25–29

```
26 Инициализирует — : Struct(InStruct) , bIsValid(InStruct.IsValid())
28 Пустое тело функции.
```

<a id="sym-1032412"></a>

## UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::IsValid

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 34 · function

```
bool UE::Editor::GizmoSettings::Private::FPropertyOuterVariant::IsValid() const
```

AST · строки 34–34

```
34 Возвращает bIsValid
```

<a id="sym-1032413"></a>

## UE::Editor::GizmoSettings::Private::GetNestedPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 40 · prototype

```
const void * UE::Editor::GizmoSettings::Private::GetNestedPropertyValue(const void * InRootContainer,const TSharedPtr<FPropertyPath> & InPropertyPath)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032399)

<a id="sym-1032414"></a>

## UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 43 · prototype

```
const void * UE::Editor::GizmoSettings::Private::GetDefaultPropertyValue(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032402)

Комментарий исходника

```
Get's the default value by constructing a default struct/object of the outer.
```

<a id="sym-1032415"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToStructOfType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 45 · prototype

```
TSharedPtr<FPropertyPath> UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToStructOfType(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const UScriptStruct * InStructType)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032403)

<a id="sym-1032416"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 47 · prototype

```
TSharedPtr<FPropertyPath> UE::Editor::GizmoSettings::Private::GetPropertyPathRelativeToOuter(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const FPropertyOuterVariant & InOuter)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032404)

<a id="sym-1032417"></a>

## UE::Editor::GizmoSettings::Private::GetPropertyOuter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/EditorTRSCustomizationUtils.h, строка 50 · prototype

```
FPropertyOuterVariant UE::Editor::GizmoSettings::Private::GetPropertyOuter(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032408)

Комментарий исходника

```
Gets the first valid outer.
```

<a id="sym-1032418"></a>

## UE::Editor::GizmoSettings::Private::GizmoSettingsLocals::GetNestedPropertyValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 15 · function

```
const void * UE::Editor::GizmoSettings::Private::GizmoSettingsLocals::GetNestedPropertyValue(const void * InRootContainer,const TSharedPtr<FPropertyPath> & InPropertyPath)
```

AST · строки 15–62

```
17 Если (!InRootContainer || !InPropertyPath.IsValid() || InPropertyPath->GetNumProperties() == 0)
19   Возвращает nullptr
22 Объявляет — const void* CurrentContainer = InRootContainer;
25 Цикл — for (int32 PathIdx = 0; PathIdx < InPropertyPath->GetNumProperties(); ++PathIdx)
27   Объявляет — const FPropertyInfo& PropertyInfo = InPropertyPath->GetPropertyInfo(PathIdx);
28   Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
30   Если (!Property || !CurrentContainer)
32     Возвращает nullptr
36   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
39     Записывает в CurrentContainer значение Property->ContainerPtrToValuePtr<void>(CurrentContainer)
41   Иначе
41     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
44       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentContainer));
45       Объявляет — const int32 Index = PropertyInfo.ArrayIndex;
47       Если (!ArrayHelper.IsValidIndex(Index))
49         Возвращает nullptr
52       Записывает в CurrentContainer значение ArrayHelper.GetRawPtr(Index)
54     Иначе
57       Записывает в CurrentContainer значение Property->ContainerPtrToValuePtr<void>(CurrentContainer)
61 Возвращает CurrentContainer
```

<a id="sym-1032419"></a>

## UE::Editor::GizmoSettings::Private::GizmoSettingsLocals::GetPropertyPathRelativeToStructOfType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 64 · function

```
TSharedPtr<FPropertyPath> UE::Editor::GizmoSettings::Private::GizmoSettingsLocals::GetPropertyPathRelativeToStructOfType(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const UScriptStruct * InStructType)
```

AST · строки 64–84

```
66 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = InPropertyHandle->CreateFPropertyPath();
67 Цикл — for (int32 PathSegmentIndex = 0; PathSegmentIndex < PropertyPath->GetNumProperties(); ++PathSegmentIndex)
69   Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetPropertyInfo(PathSegmentIndex);
70   Если (FProperty* PathSegmentProperty = PropertyInfo.Property.Get())
72     Если (FStructProperty* StructProperty = CastField<FStructProperty>(PathSegmentProperty))
74       Если (StructProperty->Struct == InStructType)
77         Записывает в PropertyPath значение PropertyPath->TrimRoot(PathSegmentIndex + 1)
78         Выходит из ближайшего цикла или switch — break;
83 Возвращает PropertyPath
```

<a id="sym-1032420"></a>

## FTransformGizmoEditorSettingsCustomizationBase::CustomizeDetails

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 88 · function

```
void FTransformGizmoEditorSettingsCustomizationBase::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 88–133

```
90 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
91 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
93 Если (Objects.IsEmpty())
95   Завершает вызов без значения
98 Объявляет — const TSharedPtr<IPropertyHandle> GizmoParametersPropertyHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, GizmosParameters));
100 Объявляет — const TSharedPtr<IPropertyHandle> IsolatedPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GetTargetPropertyName());
101 Если (!ensure(IsolatedPropertyHandle))
103   Завершает вызов без значения
108 Объявляет — TArray<FName> AllCategories;
109 Вызывает InDetailBuilder.GetCategoryNames(AllCategories)
112 Вызывает AllCategories.Remove(GetTargetCategoryName())
114 Перебор — for (const FName& CategoryName : AllCategories)
116   Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(CategoryName);
119   Объявляет — TArray<TSharedRef<IPropertyHandle>> AllCategoryProperties;
120   Вызывает CategoryBuilder.GetDefaultProperties(AllCategoryProperties)
122   Перебор — for (TSharedRef<IPropertyHandle> Property : AllCategoryProperties)
124     Если (Property != IsolatedPropertyHandle)
126       Вызывает InDetailBuilder.HideProperty(Property)
132 Вызывает IsolateCategory(InDetailBuilder, IsolatedPropertyHandle.ToSharedRef(), GetTargetCategoryName())
```

<a id="sym-1032421"></a>

## FTransformGizmoEditorSettingsCustomizationBase::HideAllProperties

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 135 · function

```
void FTransformGizmoEditorSettingsCustomizationBase::HideAllProperties(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 135–152

```
137 Объявляет — TArray<FName> AllCategories;
138 Вызывает InDetailBuilder.GetCategoryNames(AllCategories)
140 Перебор — for (const FName& CategoryName : AllCategories)
142   Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(CategoryName);
143   Вызывает CategoryBuilder.SetIsEmpty(true)
145   Объявляет — TArray<TSharedRef<IPropertyHandle>> AllCategoryProperties;
146   Вызывает CategoryBuilder.GetDefaultProperties(AllCategoryProperties)
147   Перебор — for (TSharedRef<IPropertyHandle> Property : AllCategoryProperties)
149     Вызывает InDetailBuilder.HideProperty(Property)
```

<a id="sym-1032422"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 154 · function

```
void FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory(IDetailLayoutBuilder & InDetailBuilder,const TSharedRef<IPropertyHandle> & InContainerProperty,const FName InCategoryName)
```

AST · строки 154–273

```
159 Объявляет — bool bAllChildrenInSameCategory = true;
161 Объявляет — uint32 NumChildren;
162 Если (InContainerProperty->GetNumChildren(NumChildren) == FPropertyAccess::Success)
164   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
166     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = InContainerProperty->GetChildHandle(ChildIndex);
167     Если (ChildProperty.IsValid())
169       Объявляет — const FName ChildCategory = ChildProperty->GetDefaultCategoryName();
170       Если (!ChildCategory.IsEqual(InCategoryName))
172         Записывает в bAllChildrenInSameCategory значение false
173         Выходит из ближайшего цикла или switch — break;
180 Если (!bAllChildrenInSameCategory)
182   Вызывает InDetailBuilder.HideCategory(InCategoryName)
185 Объявляет — const auto ResetToDefault = FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FTransformGizmoEditorSettingsCustomizationBase::IsResetToDefaultVisible), FResetToDefaultHandler::CreateSP(this, &FTransformGizmoEditorSettingsCustomizationBase::OnResetToDefault), true);
190 Объявляет — TMap<FName, TArray<IDetailGroup*>> CategoryGroups;
191 Объявляет — auto EditGroup = [&](const FName InCatName, const FName InGroupName, const FText& InGroupText) -> IDetailGroup* { IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(InCatName); TArray<IDetailGroup*>& Groups = CategoryGroups.FindOrAdd(InCatName, TArray<IDetailGroup*>()); if (IDetailGroup** ExistingGroup = Groups.FindByPredicate( [&](const IDetailGroup* InGroup) { return InGroup->GetGroupName() == InGroupName; })) { return *ExistingGroup; // Group already exists } IDetailGroup* Group = &CategoryBuilder.AddGroup(InGroupName, InGroupText, false, true); Groups.Add(Group); return Group; };
210 Объявляет — const FName NestedCategoryName = InCategoryName;
212 Объявляет — TFunction<void(const TSharedPtr<IPropertyHandle>&, const int32, const FName)> AddProperty;
213 Записывает в AddProperty значение [&](const TSharedPtr<IPropertyHandle>& InPropertyHandle, const int32 InDepth = 0, const FName InCategoryNameOverride = NAME_None) -> void { if (!InPropertyHandle.IsValid()) { return; } uint32 NumChildren; if (InPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success && NumChildren > 0) { const FName ParentCategoryName = InPropertyHandle->GetDefaultCategoryName(); for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex) { TSharedPtr<IPropertyHandle> ChildProperty = InPropertyHandle->GetChildHandle(ChildIndex); if (!ChildProperty.IsValid()) { continue; } FName ChildCategoryName = ChildProperty->GetDefaultCategoryName(); ChildCategoryName = ChildCategoryName.IsEqual(NestedCategoryName) ? ParentCategoryName : ChildCategoryName; const FName CategoryNameToUse = InCategoryNameOverride.IsNone() ? ChildCategoryName : InCategoryNameOverride; const FName ChildGroupName = ChildCategoryName; if (ChildProperty->HasMetaData("ShowOnlyInnerProperties")) { AddProperty(ChildProperty, InDepth + 1, CategoryNameToUse); continue; } IDetailCategoryBuilder& Category = InDetailBuilder.EditCategory(CategoryNameToUse); if (!InCategoryNameOverride.IsNone() && !ChildGroupName.IsEqual(InCategoryNameOverride)) { const FText& ChildGroupText = ChildProperty->GetDefaultCategoryText(); EditGroup(CategoryNameToUse, ChildGroupName, ChildGroupText) ->AddPropertyRow(ChildProperty.ToSharedRef()) .ShowPropertyButtons(true) .IsEnabled(IsPropertyEnabledAttribute.IsSet() ? IsPropertyEnabledAttribute : true) .OverrideResetToDefault(ResetToDefault); } else { Category.AddProperty(ChildProperty) .ShowPropertyButtons(true) .IsEnabled(IsPropertyEnabledAttribute.IsSet() ? IsPropertyEnabledAttribute : true) .OverrideResetToDefault(ResetToDefault); } } } }
272 Вызывает AddProperty(InContainerProperty, 0, NAME_None)
```

<a id="sym-1032423"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory::__anon2c16b7a00102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 192 · function

```
IDetailGroup * FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory::__anon2c16b7a00102(const FName InCatName, const FName InGroupName, const FText& InGroupText)
```

Лямбда AST · строки 192–207

```
191 Захват лямбды — [&]
193 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(InCatName);
194 Объявляет — TArray<IDetailGroup*>& Groups = CategoryGroups.FindOrAdd(InCatName, TArray<IDetailGroup*>());
195 Если (IDetailGroup** ExistingGroup = Groups.FindByPredicate( [&](const IDetailGroup* InGroup) { return InGroup->GetGroupName() == InGroupName; }))
201   Возвращает *ExistingGroup
204 Объявляет — IDetailGroup* Group = &CategoryBuilder.AddGroup(InGroupName, InGroupText, false, true);
205 Вызывает Groups.Add(Group)
206 Возвращает Group
```

<a id="sym-1032424"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory::__anon2c16b7a00102::__anon2c16b7a00202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 197 · function

```
FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory::__anon2c16b7a00102::__anon2c16b7a00202(const IDetailGroup* InGroup)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [&]
198 Возвращает InGroup->GetGroupName() == InGroupName
```

<a id="sym-1032425"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory::__anon2c16b7a00302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 214 · function

```
void FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory::__anon2c16b7a00302(const TSharedPtr<IPropertyHandle>& InPropertyHandle, const int32 InDepth = 0, const FName InCategoryNameOverride = NAME_None)
```

Лямбда AST · строки 214–270

```
213 Захват лямбды — [&]
215 Если (!InPropertyHandle.IsValid())
217   Завершает вызов без значения
220 Объявляет — uint32 NumChildren;
221 Если (InPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success && NumChildren > 0)
223   Объявляет — const FName ParentCategoryName = InPropertyHandle->GetDefaultCategoryName();
225   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
227     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = InPropertyHandle->GetChildHandle(ChildIndex);
228     Если (!ChildProperty.IsValid())
230       Переходит к следующей итерации — continue;
233     Объявляет — FName ChildCategoryName = ChildProperty->GetDefaultCategoryName();
234     Записывает в ChildCategoryName значение ChildCategoryName.IsEqual(NestedCategoryName) ? ParentCategoryName : ChildCategoryName
236     Объявляет — const FName CategoryNameToUse = InCategoryNameOverride.IsNone() ? ChildCategoryName : InCategoryNameOverride;
240     Объявляет — const FName ChildGroupName = ChildCategoryName;
242     Если (ChildProperty->HasMetaData("ShowOnlyInnerProperties"))
244       Вызывает AddProperty(ChildProperty, InDepth + 1, CategoryNameToUse)
245       Переходит к следующей итерации — continue;
248     Объявляет — IDetailCategoryBuilder& Category = InDetailBuilder.EditCategory(CategoryNameToUse);
250     Если (!InCategoryNameOverride.IsNone() && !ChildGroupName.IsEqual(InCategoryNameOverride))
253       Объявляет — const FText& ChildGroupText = ChildProperty->GetDefaultCategoryText();
255       Вызывает EditGroup(CategoryNameToUse, ChildGroupName, ChildGroupText) ->AddPropertyRow(ChildProperty.ToSharedRef()) .ShowPropertyButtons(true) .IsEnabled(IsPropertyEnabledAttribute.IsSet() ? IsPropertyEnabledAttribute : true) .OverrideResetToDefault(ResetToDefault)
261     Иначе
263       Вызывает Category.AddProperty(ChildProperty) .ShowPropertyButtons(true) .IsEnabled(IsPropertyEnabledAttribute.IsSet() ? IsPropertyEnabledAttribute : true) .OverrideResetToDefault(ResetToDefault)
```

<a id="sym-1032426"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsResetToDefaultVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 275 · function

```
bool FTransformGizmoEditorSettingsCustomizationBase::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 275–307

```
277 Объявляет — using namespace UE::Editor::GizmoSettings::Private::GizmoSettingsLocals;
279 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
280 Если (!Property)
282   Возвращает false
285 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = GetPropertyPathRelativeToStructOfType(InPropertyHandle, GetTargetStructType());
286 Если (!PropertyPath.IsValid() || PropertyPath->GetNumProperties() == 0)
288   Возвращает false
292 Объявляет — void* ValuePtr = nullptr;
293 Если (InPropertyHandle->GetValueData(ValuePtr) != FPropertyAccess::Success || !ValuePtr)
295   Возвращает false
299 Объявляет — const void* DefaultValuePtr = GetNestedPropertyValue(GetDefaultValue(), PropertyPath);
300 Если (!DefaultValuePtr)
302   Возвращает false
306 Возвращает !Property->Identical(ValuePtr, DefaultValuePtr)
```

<a id="sym-1032427"></a>

## FTransformGizmoEditorSettingsCustomizationBase::OnResetToDefault

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.cpp, строка 309 · function

```
void FTransformGizmoEditorSettingsCustomizationBase::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 309–343

```
311 Объявляет — using namespace UE::Editor::GizmoSettings::Private::GizmoSettingsLocals;
313 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
314 Если (!Property)
316   Завершает вызов без значения
319 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = GetPropertyPathRelativeToStructOfType(InPropertyHandle, GetTargetStructType());
320 Если (!PropertyPath.IsValid() || PropertyPath->GetNumProperties() == 0)
322   Завершает вызов без значения
326 Объявляет — void* ValuePtr = nullptr;
327 Если (InPropertyHandle->GetValueData(ValuePtr) != FPropertyAccess::Success || !ValuePtr)
329   Завершает вызов без значения
333 Объявляет — const void* DefaultValuePtr = GetNestedPropertyValue(GetDefaultValue(), PropertyPath);
334 Если (!DefaultValuePtr)
336   Завершает вызов без значения
339 Вызывает Property->CopyCompleteValue(ValuePtr, DefaultValuePtr)
340 Вызывает InPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
342 Вызывает GetMutableDefault<UTransformGizmoEditorSettings>()->SaveConfig()
```

<a id="sym-1032428"></a>

## FTransformGizmoEditorSettingsCustomizationBase::CustomizeDetails

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 21 · prototype

```
void FTransformGizmoEditorSettingsCustomizationBase::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032420)

<a id="sym-1032429"></a>

## FTransformGizmoEditorSettingsCustomizationBase::HideAllProperties

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 25 · prototype

```
void FTransformGizmoEditorSettingsCustomizationBase::HideAllProperties(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032421)

Комментарий исходника

```
Hides every category and property in the detail layout.
```

<a id="sym-1032430"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 31 · prototype

```
void FTransformGizmoEditorSettingsCustomizationBase::IsolateCategory(IDetailLayoutBuilder & InDetailBuilder,const TSharedRef<IPropertyHandle> & InContainerProperty,const FName InCategoryName)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032422)

Комментарий исходника

```
Hides the original category for @p InContainerProperty and re-adds its children with per-property
reset-to-default overrides and optional enabled-state gating via IsPropertyEnabledAttribute.
```

<a id="sym-1032431"></a>

## FTransformGizmoEditorSettingsCustomizationBase::IsResetToDefaultVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 34 · prototype

```
bool FTransformGizmoEditorSettingsCustomizationBase::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032426)

Комментарий исходника

```
Returns true when the property's current value differs from its default, indicating the reset arrow should be shown.
```

<a id="sym-1032432"></a>

## FTransformGizmoEditorSettingsCustomizationBase::OnResetToDefault

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 37 · prototype

```
void FTransformGizmoEditorSettingsCustomizationBase::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032427)

Комментарий исходника

```
Copies the default value into the property and saves the config.
```

<a id="sym-1032433"></a>

## FTransformGizmoEditorSettingsCustomizationBase::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 40 · prototype

```
FName FTransformGizmoEditorSettingsCustomizationBase::GetTargetPropertyName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032434"></a>

## FTransformGizmoEditorSettingsCustomizationBase::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 43 · prototype

```
FName FTransformGizmoEditorSettingsCustomizationBase::GetTargetCategoryName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032435"></a>

## FTransformGizmoEditorSettingsCustomizationBase::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 46 · prototype

```
const UScriptStruct * FTransformGizmoEditorSettingsCustomizationBase::GetTargetStructType() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032436"></a>

## FTransformGizmoEditorSettingsCustomizationBase::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoCustomization.h, строка 49 · prototype

```
const void * FTransformGizmoEditorSettingsCustomizationBase::GetDefaultValue() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032437"></a>

## FGizmoDebugSettingsCustomization::FGizmoDebugSettingsCustomization

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.cpp, строка 7 · function

```
FGizmoDebugSettingsCustomization::FGizmoDebugSettingsCustomization()
```

AST · строки 7–11

```
9 Записывает в CVarDebugDraw значение MakeShared<TCVarToggle<bool>>(TEXT("Gizmos.DebugDraw"))
10 Записывает в IsPropertyEnabledAttribute значение TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateRaw(this, &FGizmoDebugSettingsCustomization::IsPropertyEnabled))
```

<a id="sym-1032438"></a>

## FGizmoDebugSettingsCustomization::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.cpp, строка 13 · function

```
FName FGizmoDebugSettingsCustomization::GetTargetPropertyName() const
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FGizmosParameters, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает GET_MEMBER_NAME_CHECKED(FGizmosParameters, Debug)
```

<a id="sym-1032439"></a>

## FGizmoDebugSettingsCustomization::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.cpp, строка 18 · function

```
FName FGizmoDebugSettingsCustomization::GetTargetCategoryName() const
```

AST · строки 18–22

```
20 Объявляет — static FLazyName CategoryName(TEXT("Debug"));
21 Возвращает CategoryName
```

<a id="sym-1032440"></a>

## FGizmoDebugSettingsCustomization::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.cpp, строка 24 · function

```
const UScriptStruct * FGizmoDebugSettingsCustomization::GetTargetStructType() const
```

AST · строки 24–28

```
26 Объявляет — static const UScriptStruct* StructType = FGizmoDebugSettings::StaticStruct();
27 Возвращает StructType
```

<a id="sym-1032441"></a>

## FGizmoDebugSettingsCustomization::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.cpp, строка 30 · function

```
const void * FGizmoDebugSettingsCustomization::GetDefaultValue() const
```

Применяет унарный оператор & к DefaultSettings и возвращает результат.

AST · строки 30–33

```
32 Возвращает &DefaultSettings
```

<a id="sym-1032442"></a>

## FGizmoDebugSettingsCustomization::IsPropertyEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.cpp, строка 35 · function

```
bool FGizmoDebugSettingsCustomization::IsPropertyEnabled() const
```

AST · строки 35–38

```
37 Возвращает CVarDebugDraw.IsValid() && CVarDebugDraw->GetValue()
```

<a id="sym-1032443"></a>

## FGizmoDebugSettingsCustomization::FGizmoDebugSettingsCustomization

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.h, строка 15 · prototype

```
FGizmoDebugSettingsCustomization::FGizmoDebugSettingsCustomization()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032437)

<a id="sym-1032444"></a>

## FGizmoDebugSettingsCustomization::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.h, строка 21 · prototype

```
FName FGizmoDebugSettingsCustomization::GetTargetPropertyName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032438)

Комментарий исходника

```
Returns the property name for the debug settings struct within the gizmo settings.
```

<a id="sym-1032445"></a>

## FGizmoDebugSettingsCustomization::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.h, строка 24 · prototype

```
FName FGizmoDebugSettingsCustomization::GetTargetCategoryName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032439)

Комментарий исходника

```
Returns the category name under which the debug settings are displayed.
```

<a id="sym-1032446"></a>

## FGizmoDebugSettingsCustomization::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.h, строка 27 · prototype

```
const UScriptStruct * FGizmoDebugSettingsCustomization::GetTargetStructType() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032440)

Комментарий исходника

```
Returns the UScriptStruct type descriptor for FGizmoDebugSettings.
```

<a id="sym-1032447"></a>

## FGizmoDebugSettingsCustomization::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.h, строка 30 · prototype

```
const void * FGizmoDebugSettingsCustomization::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032441)

Комментарий исходника

```
Returns the default FGizmoDebugSettings values used for reset-to-default.
```

<a id="sym-1032448"></a>

## FGizmoDebugSettingsCustomization::IsPropertyEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoDebugCustomization.h, строка 36 · prototype

```
bool FGizmoDebugSettingsCustomization::IsPropertyEnabled() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032442)

Комментарий исходника

```
Returns true if the debug draw CVar is currently enabled.
```

<a id="sym-1032449"></a>

## FTransformGizmoInteractionCustomization::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.cpp, строка 10 · function

```
FName FTransformGizmoInteractionCustomization::GetTargetPropertyName() const
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FGizmosParameters, Interaction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает GET_MEMBER_NAME_CHECKED(FGizmosParameters, Interaction)
```

<a id="sym-1032450"></a>

## FTransformGizmoInteractionCustomization::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.cpp, строка 15 · function

```
FName FTransformGizmoInteractionCustomization::GetTargetCategoryName() const
```

AST · строки 15–19

```
17 Объявляет — static FLazyName CategoryName(TEXT("Interaction"));
18 Возвращает CategoryName
```

<a id="sym-1032451"></a>

## FTransformGizmoInteractionCustomization::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.cpp, строка 21 · function

```
const UScriptStruct * FTransformGizmoInteractionCustomization::GetTargetStructType() const
```

AST · строки 21–25

```
23 Объявляет — static const UScriptStruct* StructType = FTransformGizmoInteraction::StaticStruct();
24 Возвращает StructType
```

<a id="sym-1032452"></a>

## FTransformGizmoInteractionCustomization::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.cpp, строка 27 · function

```
const void * FTransformGizmoInteractionCustomization::GetDefaultValue() const
```

Применяет унарный оператор & к DefaultInteraction и возвращает результат.

AST · строки 27–30

```
29 Возвращает &DefaultInteraction
```

<a id="sym-1032453"></a>

## FTransformGizmoInteractionCustomization::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.h, строка 14 · prototype

```
FName FTransformGizmoInteractionCustomization::GetTargetPropertyName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032449)

<a id="sym-1032454"></a>

## FTransformGizmoInteractionCustomization::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.h, строка 15 · prototype

```
FName FTransformGizmoInteractionCustomization::GetTargetCategoryName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032450)

<a id="sym-1032455"></a>

## FTransformGizmoInteractionCustomization::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.h, строка 16 · prototype

```
const UScriptStruct * FTransformGizmoInteractionCustomization::GetTargetStructType() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032451)

<a id="sym-1032456"></a>

## FTransformGizmoInteractionCustomization::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoInteractionCustomization.h, строка 17 · prototype

```
const void * FTransformGizmoInteractionCustomization::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032452)

<a id="sym-1032457"></a>

## TGizmoPerStateValueCustomization::MakeInstance

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 23 · function

```
TSharedRef<IPropertyTypeCustomization> TGizmoPerStateValueCustomization::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<TGizmoPerStateValueCustomization<StructType, ValueType>>()
```

<a id="sym-1032458"></a>

## TGizmoPerStateValueCustomization::CustomizeHeader

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 28 · function

```
void TGizmoPerStateValueCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 28–130

```
33 Записывает в StructPropertyHandle значение InStructPropertyHandle
37 Записывает в DefaultPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(StructType, Default))
38 Записывает в HoverPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(StructType, Hover))
39 Записывает в InteractPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(StructType, Interact))
40 Записывает в SelectPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(StructType, Select))
41 Записывает в SubduePropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(StructType, Subdue))
44 Объявляет — auto MakeStateWidget = [this](const TSharedPtr<IPropertyHandle>& InStateValueHandle) -> TSharedRef<SWidget> { const TSharedRef<SWidget> InnerValueWidget = MakeStateValueWidget(InStateValueHandle); constexpr float BorderPadding = 2.0f; FOptionalSize HeightOverride = GetHeightOverride(); if (HeightOverride.IsSet()) { HeightOverride = HeightOverride.Get() - BorderPadding; } return SNew(SBorder) .Padding(BorderPadding) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RoundedSolidBackground")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.InputOutline")) .VAlign(VAlign_Fill) [ SNew(SBox) .Padding(0.0f) .MinDesiredHeight(HeightOverride) [ InnerValueWidget ] ]; };
71 Объявляет — const FMargin GridSlotPadding(2.0f, 0.0f, 2.0f, 0.0f);
72 Объявляет — constexpr EVerticalAlignment GridSlotVAlign = VAlign_Fill;
74 Операция — InHeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .Padding(0.0f) .WidthOverride(500.0f) .HeightOverride(GetHeightOverride()) .VAlign(VAlign_Fill) [ SNew(SGridPanel) .FillColumn(0, 1.0f) .FillColumn(1, 1.0f) .FillColumn(2, 1.0f) .FillColumn(3, 1.0f) .FillColumn(4, 1.0f) + SGridPanel::Slot(0, 0) .Padding(GridSlotPadding) .VAlign(GridSlotVAlign) [ MakeStateWidget(DefaultPropertyHandle) ] + SGridPanel::Slot(1, 0) .Padding(GridSlotPadding) .VAlign(GridSlotVAlign) [ MakeStateWidget(HoverPropertyHandle) ] + SGridPanel::Slot(2, 0) .Padding(GridSlotPadding) .VAlign(GridSlotVAlign) [ MakeStateWidget(InteractPropertyHandle) ] + SGridPanel::Slot(3, 0) .Padding(GridSlotPadding) .VAlign(GridSlotVAlign) [ MakeStateWidget(SelectPropertyHandle) ] + SGridPanel::Slot(4, 0) .Padding(GridSlotPadding) .VAlign(GridSlotVAlign) [ MakeStateWidget(SubduePropertyHandle) ] ] ]
```

<a id="sym-1032459"></a>

## TGizmoPerStateValueCustomization::CustomizeHeader::__anon91bc25ca0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 45 · function

```
TSharedRef<SWidget> TGizmoPerStateValueCustomization::CustomizeHeader::__anon91bc25ca0102(const TSharedPtr<IPropertyHandle>& InStateValueHandle)
```

Лямбда AST · строки 45–69

```
44 Захват лямбды — [this]
46 Объявляет — const TSharedRef<SWidget> InnerValueWidget = MakeStateValueWidget(InStateValueHandle);
48 Объявляет — constexpr float BorderPadding = 2.0f;
50 Объявляет — FOptionalSize HeightOverride = GetHeightOverride();
51 Если (HeightOverride.IsSet())
53   Записывает в HeightOverride значение HeightOverride.Get() - BorderPadding
56 Возвращает SNew(SBorder) .Padding(BorderPadding) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RoundedSolidBackground")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.InputOutline")) .VAlign(VAlign_Fill) [ SNew(SBox) .Padding(0.0f) .MinDesiredHeight(HeightOverride) [ InnerValueWidget ] ]
```

<a id="sym-1032460"></a>

## TGizmoPerStateValueCustomization::CustomizeChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 132 · function

```
void TGizmoPerStateValueCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 132–149

```
134 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle())
136   Объявляет — uint32 NumChildren = 0;
137   Если (StructPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
139     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
141       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex);
142       Если (ChildHandle.IsValid() && ChildHandle->IsValidHandle())
144         Вызывает InChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-1032461"></a>

## TGizmoPerStateValueCustomization::GetHeightOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 152 · function

```
FOptionalSize TGizmoPerStateValueCustomization::GetHeightOverride()
```

AST · строки 152–155

```
154 Возвращает { }
```

<a id="sym-1032462"></a>

## TGizmoPerStateValueCustomization::MakeStateValueWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 157 · function

```
TSharedRef<SWidget> TGizmoPerStateValueCustomization::MakeStateValueWidget(const TSharedPtr<IPropertyHandle> & InStateValueHandle)
```

AST · строки 157–173

```
159 Если (InStateValueHandle.IsValid() && InStateValueHandle->IsValidHandle())
161   Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = InStateValueHandle->GetChildHandle(0);
162   Если (ValueHandle.IsValid() && ValueHandle->IsValidHandle())
164     Возвращает ValueHandle->CreatePropertyValueWidget()
166   Иначе
168     Возвращает InStateValueHandle->CreatePropertyValueWidget()
172 Возвращает SNullWidget::NullWidget
```

<a id="sym-1032463"></a>

## TGizmoPerStateValueCustomization::GetBorderColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 175 · function

```
FSlateColor TGizmoPerStateValueCustomization::GetBorderColor(TSharedPtr<SWidget> InWidget) const
```

AST · строки 175–180

```
177 Объявляет — static const FSlateColor HoveredColor = FAppStyle::Get().GetSlateColor("Colors.Hover");
178 Объявляет — static const FSlateColor DefaultColor = FAppStyle::Get().GetSlateColor("Colors.InputOutline");
179 Возвращает InWidget.IsValid() && InWidget->IsHovered() ? HoveredColor : DefaultColor
```

<a id="sym-1032464"></a>

## TGizmoPerStateValueCustomization::GetHeightOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoPerStateValueCustomization.h, строка 193 · function

```
FOptionalSize TGizmoPerStateValueCustomization::GetHeightOverride()
```

AST · строки 193–196

```
195 Возвращает 55.0f
```

<a id="sym-1032465"></a>

## FTransformGizmoStyleCustomization::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.cpp, строка 8 · function

```
FName FTransformGizmoStyleCustomization::GetTargetPropertyName() const
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FGizmosParameters, Style. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает GET_MEMBER_NAME_CHECKED(FGizmosParameters, Style)
```

<a id="sym-1032466"></a>

## FTransformGizmoStyleCustomization::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.cpp, строка 13 · function

```
FName FTransformGizmoStyleCustomization::GetTargetCategoryName() const
```

AST · строки 13–17

```
15 Объявляет — static FLazyName CategoryName(TEXT("Style"));
16 Возвращает CategoryName
```

<a id="sym-1032467"></a>

## FTransformGizmoStyleCustomization::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.cpp, строка 19 · function

```
const UScriptStruct * FTransformGizmoStyleCustomization::GetTargetStructType() const
```

AST · строки 19–23

```
21 Объявляет — static const UScriptStruct* StructType = FTransformGizmoStyle::StaticStruct();
22 Возвращает StructType
```

<a id="sym-1032468"></a>

## FTransformGizmoStyleCustomization::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.cpp, строка 25 · function

```
const void * FTransformGizmoStyleCustomization::GetDefaultValue() const
```

Применяет унарный оператор & к DefaultStyle и возвращает результат.

AST · строки 25–28

```
27 Возвращает &DefaultStyle
```

<a id="sym-1032469"></a>

## FTransformGizmoStyleCustomization::GetTargetPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.h, строка 14 · prototype

```
FName FTransformGizmoStyleCustomization::GetTargetPropertyName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032465)

<a id="sym-1032470"></a>

## FTransformGizmoStyleCustomization::GetTargetCategoryName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.h, строка 15 · prototype

```
FName FTransformGizmoStyleCustomization::GetTargetCategoryName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032466)

<a id="sym-1032471"></a>

## FTransformGizmoStyleCustomization::GetTargetStructType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.h, строка 16 · prototype

```
const UScriptStruct * FTransformGizmoStyleCustomization::GetTargetStructType() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032467)

<a id="sym-1032472"></a>

## FTransformGizmoStyleCustomization::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/GizmoStyleCustomization.h, строка 17 · prototype

```
const void * FTransformGizmoStyleCustomization::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032468)

<a id="sym-1032473"></a>

## TransformGizmoEditorSettingsCustomizationLocals::SPresetComparisonRow::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 49 · function

```
TransformGizmoEditorSettingsCustomizationLocals::SPresetComparisonRow::SLATE_BEGIN_ARGS(SPresetComparisonRow)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1032474"></a>

## TransformGizmoEditorSettingsCustomizationLocals::SPresetComparisonRow::SLATE_ARGUMENT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 50 · function

```
TransformGizmoEditorSettingsCustomizationLocals::SPresetComparisonRow::SLATE_ARGUMENT(TSharedPtr<FPresetSettingComparison>,Item)
```

Границы Ctags · строки 50–60

```
55 Записывает в Item значение InArgs._Item
56 Вызывает SMultiColumnTableRow<TSharedPtr<FPresetSettingComparison>>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle::GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")), InOwnerTable)
```

<a id="sym-1032475"></a>

## TransformGizmoEditorSettingsCustomizationLocals::SPresetComparisonRow::GenerateWidgetForColumn

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 62 · function

```
TSharedRef<SWidget> TransformGizmoEditorSettingsCustomizationLocals::SPresetComparisonRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 62–100

```
64 Если (!Item.IsValid())
66   Возвращает SNullWidget::NullWidget
69 Объявляет — const FSlateFontInfo RowFont = FCoreStyle::GetDefaultFontStyle("Regular", 9);
71 Если (InColumnName == ColumnId_Setting)
73   Возвращает SNew(STextBlock) .Text(Item->SettingName) .Font(RowFont) .IsEnabled(Item->bCurrentValueDiffersToPresetValue) .Margin(FMargin(4.0f, 2.0f))
80 Если (Item->bIsBool)
82   Объявляет — const bool bValue = (InColumnName == ColumnId_Current) ? Item->bCurrentValue : Item->bPresetValue;
83   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 1.0f)) [ SNew(SCheckBox) .IsChecked(bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .IsEnabled(Item->bCurrentValueDiffersToPresetValue) ]
94 Объявляет — const FText& ValueText = (InColumnName == ColumnId_Current) ? Item->CurrentValue : Item->PresetValue;
95 Возвращает SNew(STextBlock) .Text(ValueText) .Font(RowFont) .IsEnabled(Item->bCurrentValueDiffersToPresetValue) .Margin(FMargin(4.0f, 2.0f))
```

<a id="sym-1032476"></a>

## TransformGizmoEditorSettingsCustomizationLocals::GetNestedPropertyHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 107 · function

```
TSharedPtr<IPropertyHandle> TransformGizmoEditorSettingsCustomizationLocals::GetNestedPropertyHandle(const TSharedPtr<IPropertyHandle> & InParentHandle,const std::initializer_list<FName> InPropertyPath)
```

AST · строки 107–120

```
109 Объявляет — TSharedPtr<IPropertyHandle> CurrentHandle = InParentHandle;
110 Перебор — for (const FName PropertyName : InPropertyPath)
112   Записывает в CurrentHandle значение CurrentHandle->GetChildHandle(PropertyName)
113   Если (!CurrentHandle.IsValid())
115     Возвращает nullptr
119 Возвращает CurrentHandle
```

<a id="sym-1032477"></a>

## TransformGizmoEditorSettingsCustomizationLocals::SetPropertyClamping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 122 · function

```
void TransformGizmoEditorSettingsCustomizationLocals::SetPropertyClamping(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TOptional<float> & InUIMin,const TOptional<float> & InUIMax,const TOptional<float> & InClampMin,const TOptional<float> & InClampMax)
```

AST · строки 122–148

```
129 Объявляет — auto ApplyIfSet = [InPropertyHandle](FName InKey, const TOptional<float>& InValue) { if (!InValue.IsSet()) { return; } InPropertyHandle->SetInstanceMetaData(InKey, FString::Printf(TEXT("%.1f"), InValue.GetValue())); };
139 Объявляет — constexpr FLazyName UIMinKey = FLazyName("UIMin");
140 Объявляет — constexpr FLazyName UIMaxKey = FLazyName("UIMax");
141 Объявляет — constexpr FLazyName ClampMinKey = FLazyName("ClampMin");
142 Объявляет — constexpr FLazyName ClampMaxKey = FLazyName("ClampMax");
144 Вызывает ApplyIfSet(UIMinKey, InUIMin)
145 Вызывает ApplyIfSet(UIMaxKey, InUIMax)
146 Вызывает ApplyIfSet(ClampMinKey, InClampMin)
147 Вызывает ApplyIfSet(ClampMaxKey, InClampMax)
```

<a id="sym-1032478"></a>

## TransformGizmoEditorSettingsCustomizationLocals::SetPropertyClamping::__anon15d3aa940102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 130 · function

```
TransformGizmoEditorSettingsCustomizationLocals::SetPropertyClamping::__anon15d3aa940102(FName InKey, const TOptional<float>& InValue)
```

Лямбда AST · строки 130–137

```
129 Захват лямбды — [InPropertyHandle]
131 Если (!InValue.IsSet())
133   Завершает вызов без значения
136 Вызывает InPropertyHandle->SetInstanceMetaData(InKey, FString::Printf(TEXT("%.1f"), InValue.GetValue()))
```

<a id="sym-1032479"></a>

## TransformGizmoEditorSettingsCustomizationLocals::SetPropertyAsMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 150 · function

```
void TransformGizmoEditorSettingsCustomizationLocals::SetPropertyAsMultiplier(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

Передаёт управление InPropertyHandle->SetInstanceMetaData с аргументами "Units", "Multiplier". Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает InPropertyHandle->SetInstanceMetaData("Units", "Multiplier")
```

<a id="sym-1032480"></a>

## TransformGizmoEditorSettingsCustomizationLocals::MakeToolTipTextWithDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 155 · function

```
FText TransformGizmoEditorSettingsCustomizationLocals::MakeToolTipTextWithDefaultValue(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const FText & InDefaultValueText)
```

AST · строки 155–173

```
157 Объявляет — FText ToolTipText = InPropertyHandle->GetToolTipText();
158 Если (ToolTipText.IsEmpty())
160   Записывает в ToolTipText значение FText::Format( LOCTEXT("EmptyToolTipWithDefaultValueFormat", "(Default: {0})"), InDefaultValueText)
164 Иначе
166   Записывает в ToolTipText значение FText::Format( LOCTEXT("ToolTipWithDefaultValueFormat", "{0}\n(Default: {1})"), ToolTipText, InDefaultValueText)
172 Возвращает ToolTipText
```

<a id="sym-1032481"></a>

## FTransformGizmoEditorSettingsCustomization::MakeInstance

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 176 · function

```
TSharedRef<IDetailCustomization> FTransformGizmoEditorSettingsCustomization::MakeInstance()
```

AST · строки 176–179

```
178 Возвращает MakeShared<FTransformGizmoEditorSettingsCustomization>()
```

<a id="sym-1032482"></a>

## FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 181 · function

```
FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization()
```

AST · строки 181–194

```
183 Записывает в IsUsingNewGizmosAttribute значение TAttribute<bool>::Create( []() { return UEditorInteractiveGizmoManager::GetTransformGizmoVersion() >= 1; })
189 Записывает в IsUsingLegacyGizmosAttribute значение TAttribute<bool>::Create( []() { return UEditorInteractiveGizmoManager::GetTransformGizmoVersion() == 0; })
```

<a id="sym-1032483"></a>

## FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization::__anon15d3aa940202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 185 · function

```
FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization::__anon15d3aa940202()
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — []
186 Возвращает UEditorInteractiveGizmoManager::GetTransformGizmoVersion() >= 1
```

<a id="sym-1032484"></a>

## FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization::__anon15d3aa940302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 191 · function

```
FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization::__anon15d3aa940302()
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — []
192 Возвращает UEditorInteractiveGizmoManager::GetTransformGizmoVersion() == 0
```

<a id="sym-1032485"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 196 · function

```
void FTransformGizmoEditorSettingsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 196–685

```
198 Объявляет — using namespace TransformGizmoEditorSettingsCustomizationLocals;
200 Записывает в WeakDetailBuilder значение InDetailBuilder
202 Объявляет — UTransformGizmoEditorSettings* TransformGizmoEditorSettings = GetMutableDefault<UTransformGizmoEditorSettings>();
203 Если (!ensure(TransformGizmoEditorSettings))
205   Завершает вызов без значения
208 Объявляет — UEditorStyleSettings* EditorStyleSettings = GetMutableDefault<UEditorStyleSettings>();
209 Если (!ensure(EditorStyleSettings))
211   Завершает вызов без значения
214 Объявляет — auto MakeResetToDefault = [this](TFunction<const void*()> InGetDefaultValueFunc) { return FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, InGetDefaultValueFunc](TSharedPtr<IPropertyHandle> InPropertyHandle) { return IsResetToDefaultVisible(InPropertyHandle, InGetDefaultValueFunc); }), FResetToDefaultHandler::CreateLambda([this, InGetDefaultValueFunc](TSharedPtr<IPropertyHandle> InPropertyHandle) { OnResetToDefault(InPropertyHandle, InGetDefaultValueFunc); }), true); };
228 Объявляет — static TSet<FName> CategoryNamesToDisplay{ "GizmoPreset", "GizmoAppearance", "GizmoInteraction", "Legacy" };
237 Объявляет — TArray<FName> CategoryNamesToHide;
238 Вызывает InDetailBuilder->GetCategoryNames(CategoryNamesToHide)
240 Объявляет — TSet<FName> DefaultCategoryNamesSet(CategoryNamesToHide);
241 Записывает в CategoryNamesToHide значение DefaultCategoryNamesSet.Difference(CategoryNamesToDisplay).Array()
243 Перебор — for (FName CategoryNameToHide : CategoryNamesToHide)
245   Вызывает InDetailBuilder->HideCategory(CategoryNameToHide)
249 Объявляет — IDetailCategoryBuilder& GizmoPresetCategory = InDetailBuilder->EditCategory( "GizmoPreset", LOCTEXT("GizmoPresetCategoryName", "Gizmo Preset"));
253 Вызывает GizmoPresetCategory.SetCategoryVisibility(true)
254 Вызывает GizmoPresetCategory.SetSortOrder(-1)
258 Объявляет — const FText PresetDisplayName = LOCTEXT("PresetDisplayName", "Preset");
259 Вызывает GizmoPresetCategory .AddCustomRow(PresetDisplayName) .RowTag(TEXT("Preset")) .NameContent() [ SNew(STextBlock) .Text(PresetDisplayName) .ToolTipText(LOCTEXT("PresetTooltip", "Select a predefined configuration preset to quickly apply a set of gizmo style and interaction settings.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ GeneratePresetComboBoxContent() ] .EditCondition(IsUsingNewGizmosAttribute, { })
277 Объявляет — const TSharedPtr<IPropertyHandle> GizmoParametersPropertyHandle = InDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, GizmosParameters));
279 Объявляет — IDetailCategoryBuilder& GizmoInteractionCategory = InDetailBuilder->EditCategory( "GizmoInteraction", LOCTEXT("GizmoInteractionCategoryName", "Gizmo Interaction"));
283 Вызывает GizmoInteractionCategory.SetCategoryVisibility(true)
284 Вызывает GizmoInteractionCategory.SetSortOrder(0)
286 Объявляет — const TSharedPtr<IPropertyHandle> DragDuplicateOnRotationProperty = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bDragDuplicateOnRotation));
287 Вызывает GizmoInteractionCategory.AddProperty(DragDuplicateOnRotationProperty) .EditCondition(IsUsingNewGizmosAttribute, { })
290 Объявляет — const TSharedPtr<IPropertyHandle> ScreenSpaceNudgeProperty = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bScreenSpaceNudge));
291 Вызывает GizmoInteractionCategory.AddProperty(ScreenSpaceNudgeProperty) .EditCondition(IsUsingNewGizmosAttribute, { })
294 Объявляет — TSharedPtr<IPropertyHandle> InteractionPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, Interaction));
298 Объявляет — const TSharedPtr<IPropertyHandle> EnableExplicitPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bEnableExplicit));
299 Объявляет — const TSharedPtr<IPropertyHandle> AdditionalCoordinateSystemsPropertyHandle = InteractionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoInteraction, AdditionalCoordinateSystems));
301 Объявляет — const FText AdditionalCoordinateSystemsDisplayName = LOCTEXT("AdditionalCoordinateSystemsDisplayName", "Additional Coordinate Systems");
302 Операция — GizmoInteractionCategory .AddCustomRow(AdditionalCoordinateSystemsDisplayName) .RowTag("AdditionalCoordinateSystems") .EditCondition(IsUsingNewGizmosAttribute, { }) .NameContent() [ SNew(STextBlock) .Text(AdditionalCoordinateSystemsDisplayName) .ToolTipText(LOCTEXT("AdditionalCoordinateSystems_Tooltip", "Select which additional coordinate systems are available for the transform gizmo. World and Local are always enabled.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ // @todo: remove use of GizmoParameters after EditorTRS -> EditorITF SNew(SCoordinateSystemBitmask) .ValuesToHide({ ECoordSystem::COORD_World, ECoordSystem::COORD_Local }) .Value_Lambda([EnableExplicitPropertyHandle]() -> TOptional<int32> { int32 AdditionalCoordinateSystems = INDEX_NONE; // All enabled (all bits on) if (!EnableExplicitPropertyHandle.IsValid()) { return TOptional<int32>(); } bool bIsExplicitEnabled = false; if (EnableExplicitPropertyHandle->GetValue(bIsExplicitEnabled) == FPropertyAccess::Success) { if (bIsExplicitEnabled) { AdditionalCoordinateSystems |= (1 << COORD_Explicit); } else { AdditionalCoordinateSystems &= ~(1 << COORD_Explicit); } return AdditionalCoordinateSystems; } return TOptional<int32>(); }) .OnSetValue_Lambda([AdditionalCoordinateSystemsPropertyHandle, EnableExplicitPropertyHandle](int32 InNewValue) { if (AdditionalCoordinateSystemsPropertyHandle.IsValid()) { AdditionalCoordinateSystemsPropertyHandle->SetValue(InNewValue); bool bIsExplicitEnabled = (InNewValue & (1 << COORD_Explicit)) != 0; if (EnableExplicitPropertyHandle.IsValid()) { EnableExplicitPropertyHandle->SetValue(bIsExplicitEnabled); } } }) ]
362 Объявляет — const TSharedPtr<IPropertyHandle> IndirectScaleIsUniformPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bUniformIndirectScale));
363 Вызывает GizmoInteractionCategory.AddProperty(IndirectScaleIsUniformPropertyHandle) .EditCondition(IsUsingNewGizmosAttribute, { })
366 Объявляет — const TSharedPtr<IPropertyHandle> PersistHandleSelectionPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bPersistHandleSelection));
367 Вызывает GizmoInteractionCategory.AddProperty(PersistHandleSelectionPropertyHandle) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoInteraction DefaultInteraction; return &DefaultInteraction.bPersistHandleSelection; })) .EditCondition(IsUsingNewGizmosAttribute, { })
375 Объявляет — const TSharedPtr<IPropertyHandle> SequentialIndirectAxesButtonsPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bSequentialIndirectAxesButtons));
376 Вызывает GizmoInteractionCategory.AddProperty(SequentialIndirectAxesButtonsPropertyHandle) .EditCondition(IsUsingNewGizmosAttribute, { })
379 Объявляет — const TSharedPtr<IPropertyHandle> AdditiveIndirectAxesPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bAdditiveIndirectAxes));
380 Вызывает GizmoInteractionCategory.AddProperty(AdditiveIndirectAxesPropertyHandle) .EditCondition(IsUsingNewGizmosAttribute, { })
383 Объявляет — const TSharedPtr<IPropertyHandle> ScreenSpaceIndirectOrthographicManipulationPropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, bScreenSpaceIndirectOrthographicManipulation));
384 Вызывает GizmoInteractionCategory.AddProperty(ScreenSpaceIndirectOrthographicManipulationPropertyHandle) .EditCondition(IsUsingNewGizmosAttribute, { })
387 Объявляет — const TSharedPtr<IPropertyHandle> DefaultRotateModePropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, RotateMode));
388 Вызывает GizmoInteractionCategory.AddProperty(DefaultRotateModePropertyHandle) .EditCondition(IsUsingNewGizmosAttribute, { }) .OverrideResetToDefault(MakeResetToDefault([]() -> EAxisRotateMode::Type* { static EAxisRotateMode::Type DefaultRotateMode = FGizmoElementRotateInteraction::GetDefaultRotateMode(); return &DefaultRotateMode; }))
396 Объявляет — const TSharedPtr<IPropertyHandle> ScaleTypePropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, ScaleType));
397 Вызывает GizmoInteractionCategory.AddProperty(ScaleTypePropertyHandle) .EditCondition(IsUsingNewGizmosAttribute, { }) .OverrideResetToDefault(MakeResetToDefault([]() -> EGizmoTransformScaleType* { static EGizmoTransformScaleType DefaultScaleType = FGizmoElementScaleInteraction::GetDefaultScaleType(); return &DefaultScaleType; }))
406 Объявляет — IDetailCategoryBuilder& GizmoAppearanceCategory = InDetailBuilder->EditCategory( "GizmoAppearance", LOCTEXT("GizmoAppearanceCategoryName", "Gizmo Appearance"));
410 Вызывает GizmoAppearanceCategory.SetSortOrder(1)
412 Объявляет — const TSharedPtr<IPropertyHandle> StylePropertyHandle = GizmoParametersPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmosParameters, Style));
416 Объявляет — constexpr float UIMaxAxisSizeMultiplier = 10.0f;
418 Объявляет — const TSharedPtr<IPropertyHandle> AxisSizeMultiplierPropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, AxisSizeMultiplier));
419 Вызывает SetPropertyClamping(AxisSizeMultiplierPropertyHandle, { }, UIMaxAxisSizeMultiplier, { }, { })
420 Вызывает SetPropertyAsMultiplier(AxisSizeMultiplierPropertyHandle)
422 Вызывает GizmoAppearanceCategory.AddProperty(AxisSizeMultiplierPropertyHandle) .DisplayName(LOCTEXT("AxisLineLengthDisplayName", "Axis Line Length")) .ToolTip(MakeToolTipTextWithDefaultValue(AxisSizeMultiplierPropertyHandle, FText::AsNumber(FTransformGizmoStyle().AxisSizeMultiplier))) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.AxisSizeMultiplier; })) .EditCondition(IsUsingNewGizmosAttribute, { })
436 Объявляет — constexpr float UIMaxLineThickness = 8.0f;
438 Объявляет — const TSharedPtr<IPropertyHandle> AxisLineThicknessPropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, LineThicknessMultiplier));
439 Вызывает SetPropertyClamping(AxisLineThicknessPropertyHandle, { }, UIMaxLineThickness, { }, { })
440 Вызывает SetPropertyAsMultiplier(AxisLineThicknessPropertyHandle)
442 Вызывает GizmoAppearanceCategory.AddProperty(AxisLineThicknessPropertyHandle) .DisplayName(LOCTEXT("AxisLineThicknessDisplayName", "Axis Line Thickness")) .ToolTip(MakeToolTipTextWithDefaultValue(AxisLineThicknessPropertyHandle, FText::AsNumber(FTransformGizmoStyle().LineThicknessMultiplier))) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.LineThicknessMultiplier; })) .EditCondition(IsUsingNewGizmosAttribute, { })
455 Объявляет — constexpr float UIMaxHandleSize = 4.0f;
457 Объявляет — const TSharedPtr<IPropertyHandle> HandleSizePropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, HandleSizeMultiplier));
458 Вызывает SetPropertyClamping(HandleSizePropertyHandle, { }, UIMaxHandleSize, { }, { })
459 Вызывает SetPropertyAsMultiplier(HandleSizePropertyHandle)
461 Вызывает GizmoAppearanceCategory.AddProperty(HandleSizePropertyHandle) .DisplayName(LOCTEXT("HandleSizeDisplayName", "Handle Size")) .ToolTip(MakeToolTipTextWithDefaultValue(HandleSizePropertyHandle, FText::AsNumber(FTransformGizmoStyle().HandleSizeMultiplier))) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.HandleSizeMultiplier; })) .EditCondition(IsUsingNewGizmosAttribute, { })
474 Объявляет — const TSharedPtr<IPropertyHandle> PlanarAxisOffsetPropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, PlanarAxisOffsetFromOrigin));
475 Вызывает GizmoAppearanceCategory.AddProperty(PlanarAxisOffsetPropertyHandle) .DisplayName(LOCTEXT("PlanarAxisOffsetDisplayName", "Planar Axis Offset (from origin)")) .ToolTip(MakeToolTipTextWithDefaultValue(PlanarAxisOffsetPropertyHandle, FText::AsNumber(FTransformGizmoStyle().PlanarAxisOffsetFromOrigin))) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.PlanarAxisOffsetFromOrigin; })) .EditCondition(IsUsingNewGizmosAttribute, { })
488 Объявляет — const TSharedPtr<IPropertyHandle> ShowFlagsPropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, ShowFlags));
489 Вызывает GizmoAppearanceCategory.AddProperty(ShowFlagsPropertyHandle) .DisplayName(LOCTEXT("ElementsDisplayName", "Element Visibility")) .ToolTip(LOCTEXT("ElementsTooltip", "Select what gizmo elements are visible.")) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.ShowFlags; })) .EditCondition(IsUsingNewGizmosAttribute, { })
502 Объявляет — const TSharedPtr<IPropertyHandle> ArcballOpacityPropertyHandle = GetNestedPropertyHandle( StylePropertyHandle, { GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, RotateStyle), GET_MEMBER_NAME_CHECKED(FGizmoElementRotateStyle, ArcballStyle), GET_MEMBER_NAME_CHECKED(FGizmoElementRotateArcballStyle, Colors), GET_MEMBER_NAME_CHECKED(FGizmoPerStateValueLinearColor, Default), GET_MEMBER_NAME_CHECKED(FLinearColor, A) });
514 Вызывает SetPropertyClamping(ArcballOpacityPropertyHandle, 0.0f, 1.0f, 0.0f, 1.0f)
516 Вызывает GizmoAppearanceCategory.AddProperty(ArcballOpacityPropertyHandle) .DisplayName(LOCTEXT("ArcballOpacityDisplayName", "Arcball Opacity")) .ToolTip(MakeToolTipTextWithDefaultValue(ArcballOpacityPropertyHandle, FText::AsNumber( FTransformGizmoStyle().RotateStyle.ArcballStyle.Colors.Default.Get(FLinearColor::White).A))) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.RotateStyle.ArcballStyle.Colors.GetDefaultValue().A; })) .EditCondition(IsUsingNewGizmosAttribute, { })
531 Объявляет — const TSharedPtr<IPropertyHandle> ShadingTogglePropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, bUseShading));
532 Вызывает GizmoAppearanceCategory.AddProperty(ShadingTogglePropertyHandle) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.bUseShading; })) .EditCondition(IsUsingNewGizmosAttribute, { })
540 Объявляет — const TSharedPtr<IPropertyHandle> ShadingAmbientPropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, ShadingAmbient));
541 Вызывает GizmoAppearanceCategory.AddProperty(ShadingAmbientPropertyHandle) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.ShadingAmbient; })) .EditCondition(IsUsingNewGizmosAttribute, { })
549 Объявляет — const TSharedPtr<IPropertyHandle> ShadingGlossinessPropertyHandle = StylePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformGizmoStyle, ShadingSpecularGlossiness));
550 Вызывает GizmoAppearanceCategory.AddProperty(ShadingGlossinessPropertyHandle) .OverrideResetToDefault(MakeResetToDefault([]() { static FTransformGizmoStyle DefaultStyle; return &DefaultStyle.ShadingSpecularGlossiness; })) .EditCondition(IsUsingNewGizmosAttribute, { })
561 Объявляет — const FText OcclusionSettingsGroupDisplayName = LOCTEXT("OcclusionSettingsGroupName", "Occlusion Settings");
562 Объявляет — IDetailGroup& OcclusionGroup = GizmoAppearanceCategory.AddGroup( "OcclusionSettings", OcclusionSettingsGroupDisplayName);
566 Объявляет — const FMargin IconPadding(4.0f, 0.0, 0.0f, 0.0f);
568 Объявляет — FDetailWidgetRow& OcclusionGroupRow = OcclusionGroup.HeaderRow();
569 Операция — OcclusionGroupRow .ShouldAutoExpand(true) .WholeRowContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText( LOCTEXT( "OcclusionSettingsGroupTooltip", "Changing this occlusion value also updates the other occlusion setting in the General > Appearance section and affects spline occlusion.")) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(OcclusionSettingsGroupDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(IconPadding) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Info")) ] ]
599 Объявляет — const UEditorStyleSettings* DefaultEditorStyleSettings = GetDefault<UEditorStyleSettings>();
601 Объявляет — const TSharedPtr<IPropertyHandle> OcclusionDitheringPatternSizePropertyHandle = InDetailBuilder->AddObjectPropertyData({ EditorStyleSettings }, GET_MEMBER_NAME_CHECKED(UEditorStyleSettings, OccludedDitheringPatternSize));
602 Вызывает OcclusionGroup.AddPropertyRow(OcclusionDitheringPatternSizePropertyHandle.ToSharedRef()) .ToolTip(MakeToolTipTextWithDefaultValue(OcclusionDitheringPatternSizePropertyHandle, FText::AsNumber(DefaultEditorStyleSettings->OccludedDitheringPatternSize)))
605 Объявляет — const TSharedPtr<IPropertyHandle> OcclusionOpacityPropertyHandle = InDetailBuilder->AddObjectPropertyData({ EditorStyleSettings }, GET_MEMBER_NAME_CHECKED(UEditorStyleSettings, OccludedDithering));
606 Вызывает OcclusionGroup.AddPropertyRow(OcclusionOpacityPropertyHandle.ToSharedRef()) .ToolTip(MakeToolTipTextWithDefaultValue(OcclusionOpacityPropertyHandle, FText::AsNumber(DefaultEditorStyleSettings->OccludedDithering)))
609 Объявляет — const TSharedPtr<IPropertyHandle> OcclusionBrightnessPropertyHandle = InDetailBuilder->AddObjectPropertyData({ EditorStyleSettings }, GET_MEMBER_NAME_CHECKED(UEditorStyleSettings, OccludedBrightness));
610 Вызывает OcclusionGroup.AddPropertyRow(OcclusionBrightnessPropertyHandle.ToSharedRef()) .ToolTip(MakeToolTipTextWithDefaultValue(OcclusionBrightnessPropertyHandle, FText::AsNumber(DefaultEditorStyleSettings->OccludedBrightness)))
615 Объявляет — IDetailCategoryBuilder& LegacyGizmoCategory = InDetailBuilder->EditCategory( "LegacyGizmo", LOCTEXT("LegacyGizmoCategoryName", "Legacy Gizmo"));
619 Вызывает LegacyGizmoCategory.SetSortOrder(2)
625 Объявляет — const FText EnableLegacyGizmoDisplayName = LOCTEXT("UseLegacyGizmoDisplayName", "Enable Legacy");
626 Операция — LegacyGizmoCategory .AddCustomRow(EnableLegacyGizmoDisplayName) .RowTag("bUseLegacyGizmo") .NameContent() [ SNew(STextBlock) .Text(EnableLegacyGizmoDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([]() { const bool bUseLegacyGizmo = UEditorInteractiveGizmoManager::GetTransformGizmoVersion() == 0; return bUseLegacyGizmo ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState InCheckState) { const bool bEnableLegacyGizmo = (InCheckState == ECheckBoxState::Checked); // @note: when legacy is turned off, we always switch to the default 5.8 Gizmo, not the "old" experimental one. UEditorInteractiveGizmoManager::SetTransformGizmoVersion(bEnableLegacyGizmo ? 0 : 2); // Ensure that we switch away from the combined translation/rotation widget mode // SetTransformGizmoVersion() can't do this conveniently due to it running at module startup prior to the level editor being created. if (!bEnableLegacyGizmo && GLevelEditorModeTools().GetWidgetMode() == UE::Widget::WM_TranslateRotateZ) { GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate); } }) ]
661 Объявляет — TSharedPtr<IPropertyHandle> GizmoSizePropertyHandle = InDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, TransformGizmoSize));
662 Вызывает LegacyGizmoCategory.AddProperty(GizmoSizePropertyHandle) .EditCondition(IsUsingLegacyGizmosAttribute, { })
666 Объявляет — TSharedPtr<IPropertyHandle> EnableArcballPropertyHandle = InDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableArcballRotate));
667 Вызывает LegacyGizmoCategory.AddProperty(EnableArcballPropertyHandle) .EditCondition(IsUsingLegacyGizmosAttribute, { })
671 Объявляет — TSharedPtr<IPropertyHandle> EnableScreenRotatePropertyHandle = InDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableScreenRotate));
672 Вызывает LegacyGizmoCategory.AddProperty(EnableScreenRotatePropertyHandle) .EditCondition(IsUsingLegacyGizmosAttribute, { })
676 Объявляет — TSharedPtr<IPropertyHandle> EnableAxisDrawingPropertyHandle = InDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableAxisDrawing));
677 Вызывает LegacyGizmoCategory.AddProperty(EnableAxisDrawingPropertyHandle) .EditCondition(IsUsingLegacyGizmosAttribute, { })
681 Объявляет — TSharedPtr<IPropertyHandle> EnableCombinedTranslateRotatePropertyHandle = InDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableCombinedTranslateRotate));
682 Вызывает LegacyGizmoCategory.AddProperty(EnableCombinedTranslateRotatePropertyHandle) .EditCondition(IsUsingLegacyGizmosAttribute, { })
```

<a id="sym-1032486"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 215 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940402(TFunction<const void*()> InGetDefaultValueFunc)
```

Лямбда AST · строки 215–226

```
214 Захват лямбды — [this]
216 Возвращает FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, InGetDefaultValueFunc](TSharedPtr<IPropertyHandle> InPropertyHandle) { return IsResetToDefaultVisible(InPropertyHandle, InGetDefaultValueFunc); }), FResetToDefaultHandler::CreateLambda([this, InGetDefaultValueFunc](TSharedPtr<IPropertyHandle> InPropertyHandle) { OnResetToDefault(InPropertyHandle, InGetDefaultValueFunc); }), true)
```

<a id="sym-1032487"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940402::__anon15d3aa940502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 218 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940402::__anon15d3aa940502(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this, InGetDefaultValueFunc]
219 Возвращает IsResetToDefaultVisible(InPropertyHandle, InGetDefaultValueFunc)
```

<a id="sym-1032488"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940402::__anon15d3aa940602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 222 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940402::__anon15d3aa940602(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this, InGetDefaultValueFunc]
223 Вызывает OnResetToDefault(InPropertyHandle, InGetDefaultValueFunc)
```

<a id="sym-1032489"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 322 · function

```
TOptional<int32> FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940702()
```

Лямбда AST · строки 322–345

```
321 Захват лямбды — [EnableExplicitPropertyHandle]
323 Объявляет — int32 AdditionalCoordinateSystems = INDEX_NONE;
324 Если (!EnableExplicitPropertyHandle.IsValid())
326   Возвращает TOptional<int32>()
329 Объявляет — bool bIsExplicitEnabled = false;
330 Если (EnableExplicitPropertyHandle->GetValue(bIsExplicitEnabled) == FPropertyAccess::Success)
332   Если (bIsExplicitEnabled)
334     Обновляет AdditionalCoordinateSystems операцией |= с (1 << COORD_Explicit)
336   Иначе
338     Обновляет AdditionalCoordinateSystems операцией &= с ~(1 << COORD_Explicit)
341   Возвращает AdditionalCoordinateSystems
344 Возвращает TOptional<int32>()
```

<a id="sym-1032490"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 347 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940802(int32 InNewValue)
```

Лямбда AST · строки 347–358

```
346 Захват лямбды — [AdditionalCoordinateSystemsPropertyHandle, EnableExplicitPropertyHandle]
348 Если (AdditionalCoordinateSystemsPropertyHandle.IsValid())
350   Вызывает AdditionalCoordinateSystemsPropertyHandle->SetValue(InNewValue)
352   Объявляет — bool bIsExplicitEnabled = (InNewValue & (1 << COORD_Explicit)) != 0;
353   Если (EnableExplicitPropertyHandle.IsValid())
355     Вызывает EnableExplicitPropertyHandle->SetValue(bIsExplicitEnabled)
```

<a id="sym-1032491"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 369 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940902()
```

Лямбда AST · строки 369–372

```
368 Захват лямбды — []
370 Объявляет — static FTransformGizmoInteraction DefaultInteraction;
371 Возвращает &DefaultInteraction.bPersistHandleSelection
```

<a id="sym-1032492"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 391 · function

```
EAxisRotateMode::Type * FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940a02()
```

Лямбда AST · строки 391–394

```
390 Захват лямбды — []
392 Объявляет — static EAxisRotateMode::Type DefaultRotateMode = FGizmoElementRotateInteraction::GetDefaultRotateMode();
393 Возвращает &DefaultRotateMode
```

<a id="sym-1032493"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 400 · function

```
EGizmoTransformScaleType * FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940b02()
```

Лямбда AST · строки 400–403

```
399 Захват лямбды — []
401 Объявляет — static EGizmoTransformScaleType DefaultScaleType = FGizmoElementScaleInteraction::GetDefaultScaleType();
402 Возвращает &DefaultScaleType
```

<a id="sym-1032494"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 426 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940c02()
```

Лямбда AST · строки 426–429

```
425 Захват лямбды — []
427 Объявляет — static FTransformGizmoStyle DefaultStyle;
428 Возвращает &DefaultStyle.AxisSizeMultiplier
```

<a id="sym-1032495"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 446 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940d02()
```

Лямбда AST · строки 446–449

```
445 Захват лямбды — []
447 Объявляет — static FTransformGizmoStyle DefaultStyle;
448 Возвращает &DefaultStyle.LineThicknessMultiplier
```

<a id="sym-1032496"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 465 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940e02()
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — []
466 Объявляет — static FTransformGizmoStyle DefaultStyle;
467 Возвращает &DefaultStyle.HandleSizeMultiplier
```

<a id="sym-1032497"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 479 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa940f02()
```

Лямбда AST · строки 479–482

```
478 Захват лямбды — []
480 Объявляет — static FTransformGizmoStyle DefaultStyle;
481 Возвращает &DefaultStyle.PlanarAxisOffsetFromOrigin
```

<a id="sym-1032498"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 493 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941002()
```

Лямбда AST · строки 493–496

```
492 Захват лямбды — []
494 Объявляет — static FTransformGizmoStyle DefaultStyle;
495 Возвращает &DefaultStyle.ShowFlags
```

<a id="sym-1032499"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 522 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941102()
```

Лямбда AST · строки 522–525

```
521 Захват лямбды — []
523 Объявляет — static FTransformGizmoStyle DefaultStyle;
524 Возвращает &DefaultStyle.RotateStyle.ArcballStyle.Colors.GetDefaultValue().A
```

<a id="sym-1032500"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 534 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941202()
```

Лямбда AST · строки 534–537

```
533 Захват лямбды — []
535 Объявляет — static FTransformGizmoStyle DefaultStyle;
536 Возвращает &DefaultStyle.bUseShading
```

<a id="sym-1032501"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 543 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941302()
```

Лямбда AST · строки 543–546

```
542 Захват лямбды — []
544 Объявляет — static FTransformGizmoStyle DefaultStyle;
545 Возвращает &DefaultStyle.ShadingAmbient
```

<a id="sym-1032502"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 552 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941402()
```

Лямбда AST · строки 552–555

```
551 Захват лямбды — []
553 Объявляет — static FTransformGizmoStyle DefaultStyle;
554 Возвращает &DefaultStyle.ShadingSpecularGlossiness
```

<a id="sym-1032503"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 639 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941502()
```

Лямбда AST · строки 639–642

```
638 Захват лямбды — []
640 Объявляет — const bool bUseLegacyGizmo = UEditorInteractiveGizmoManager::GetTransformGizmoVersion() == 0;
641 Возвращает bUseLegacyGizmo ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1032504"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 644 · function

```
FTransformGizmoEditorSettingsCustomization::CustomizeDetails::__anon15d3aa941602(ECheckBoxState InCheckState)
```

Лямбда AST · строки 644–656

```
643 Захват лямбды — []
645 Объявляет — const bool bEnableLegacyGizmo = (InCheckState == ECheckBoxState::Checked);
648 Вызывает UEditorInteractiveGizmoManager::SetTransformGizmoVersion(bEnableLegacyGizmo ? 0 : 2)
652 Если (!bEnableLegacyGizmo && GLevelEditorModeTools().GetWidgetMode() == UE::Widget::WM_TranslateRotateZ)
654   Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
```

<a id="sym-1032505"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 687 · function

```
void FTransformGizmoEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 687–690

```
688 Пустое тело функции.
```

<a id="sym-1032506"></a>

## FTransformGizmoEditorSettingsCustomization::GetActivePresetDisplayName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 692 · function

```
FText FTransformGizmoEditorSettingsCustomization::GetActivePresetDisplayName() const
```

AST · строки 692–706

```
694 Объявляет — const FText CustomText = LOCTEXT("PresetCustom", "Custom");
696 Объявляет — UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor PresetAccessor;
697 Перебор — for (const FTransformGizmoPreset& Preset : FTransformGizmoPreset::GetBuiltInPresets())
699   Если (PresetAccessor.CurrentSettingsMatchPreset(Preset))
701     Возвращает Preset.DisplayName
705 Возвращает CustomText
```

<a id="sym-1032507"></a>

## FTransformGizmoEditorSettingsCustomization::ApplyPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 708 · function

```
void FTransformGizmoEditorSettingsCustomization::ApplyPreset(const FTransformGizmoPreset & InPreset)
```

AST · строки 708–715

```
710 Объявляет — UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor PresetAccessor;
711 Вызывает PresetAccessor.ApplyPreset(InPreset)
714 Вызывает SaveConfigs()
```

<a id="sym-1032508"></a>

## FTransformGizmoEditorSettingsCustomization::SaveConfigs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 717 · function

```
void FTransformGizmoEditorSettingsCustomization::SaveConfigs()
```

AST · строки 717–720

```
719 Вызывает GetMutableDefault<UTransformGizmoEditorSettings>()->SaveConfig()
```

<a id="sym-1032509"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetTooltip

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 722 · function

```
TSharedRef<IToolTip> FTransformGizmoEditorSettingsCustomization::GeneratePresetTooltip(const FTransformGizmoPreset & InPreset)
```

AST · строки 722–792

```
724 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
725 Объявляет — using namespace TransformGizmoEditorSettingsCustomizationLocals;
727 Объявляет — constexpr FTransformGizmoPresetAccessor PresetAccessor;
728 Объявляет — TArray<FPresetSettingComparison> RawComparisons = PresetAccessor.BuildComparisonWithPreset(InPreset);
730 Объявляет — TSharedRef<TArray<TSharedPtr<FPresetSettingComparison>>> Items = MakeShared<TArray<TSharedPtr<FPresetSettingComparison>>>();
731 Вызывает Items->Reserve(RawComparisons.Num())
732 Перебор — for (FPresetSettingComparison& Comparison : RawComparisons)
734   Вызывает Items->Add(MakeShared<FPresetSettingComparison>(MoveTemp(Comparison)))
737 Объявляет — const FSlateFontInfo HeaderFont = FCoreStyle::GetDefaultFontStyle("Bold", 9);
739 Объявляет — const TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(ColumnId_Setting) .DefaultLabel(LOCTEXT("TooltipHeaderSetting", "Setting")) .FillWidth(0.5f) .HAlignHeader(HAlign_Left) .HAlignCell(HAlign_Left) + SHeaderRow::Column(ColumnId_Current) .DefaultLabel(LOCTEXT("TooltipHeaderCurrent", "Current")) .FillWidth(0.25f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) + SHeaderRow::Column(ColumnId_Preset) .DefaultLabel(LOCTEXT("TooltipHeaderPreset", "Preset")) .FillWidth(0.25f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center);
756 Объявляет — const TSharedRef<SListView<TSharedPtr<FPresetSettingComparison>>> ListView = SNew(SListView<TSharedPtr<FPresetSettingComparison>>) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("ListView")) .ListItemsSource(&Items.Get()) .HeaderRow(HeaderRow) .SelectionMode(ESelectionMode::None) .OnGenerateRow_Lambda([Items](TSharedPtr<FPresetSettingComparison> InItem, const TSharedRef<STableViewBase>& InOwnerTable) -> TSharedRef<ITableRow> { return SNew(SPresetComparisonRow, InOwnerTable) .Item(InItem); });
768 Возвращает SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(STextBlock) .Text(InPreset.ToolTipText) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 9)) .ColorAndOpacity(FStyleColors::ForegroundHeader) ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(300.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(550.0f) [ ListView ] ] ]
```

<a id="sym-1032510"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetTooltip::__anon15d3aa941702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 763 · function

```
TSharedRef<ITableRow> FTransformGizmoEditorSettingsCustomization::GeneratePresetTooltip::__anon15d3aa941702(TSharedPtr<FPresetSettingComparison> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 763–766

```
762 Захват лямбды — [Items]
764 Возвращает SNew(SPresetComparisonRow, InOwnerTable) .Item(InItem)
```

<a id="sym-1032511"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 794 · function

```
TSharedRef<SWidget> FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent()
```

AST · строки 794–837

```
796 Возвращает SNew(SComboButton) .OnGetMenuContent_Lambda([WeakThis = AsWeak()]() -> TSharedRef<SWidget> { constexpr bool bCloseWindowAfterMenuSelection = true; FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, nullptr); if (const TSharedPtr<FTransformGizmoEditorSettingsCustomization> StrongThis = StaticCastSharedPtr<FTransformGizmoEditorSettingsCustomization>(WeakThis.Pin())) { for (const FTransformGizmoPreset& Preset : FTransformGizmoPreset::GetBuiltInPresets()) { const TSharedRef<SWidget> EntryWidget = SNew(STextBlock) .Text(Preset.DisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(StrongThis->GeneratePresetTooltip(Preset)); MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([PresetCopy = Preset]() { FTransformGizmoEditorSettingsCustomization::ApplyPreset(PresetCopy); })), EntryWidget); } } return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([WeakThis = AsWeak()]() -> FText { if (const TSharedPtr<FTransformGizmoEditorSettingsCustomization> StrongThis = StaticCastSharedPtr<FTransformGizmoEditorSettingsCustomization>(WeakThis.Pin())) { return StrongThis->GetActivePresetDisplayName(); } return FText::GetEmpty(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1032512"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent::__anon15d3aa941802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 798 · function

```
TSharedRef<SWidget> FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent::__anon15d3aa941802()
```

Лямбда AST · строки 798–822

```
797 Захват лямбды — [WeakThis = AsWeak()]
799 Объявляет — constexpr bool bCloseWindowAfterMenuSelection = true;
800 Объявляет — FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, nullptr);
802 Если (const TSharedPtr<FTransformGizmoEditorSettingsCustomization> StrongThis = StaticCastSharedPtr<FTransformGizmoEditorSettingsCustomization>(WeakThis.Pin()))
804   Перебор — for (const FTransformGizmoPreset& Preset : FTransformGizmoPreset::GetBuiltInPresets())
806     Объявляет — const TSharedRef<SWidget> EntryWidget = SNew(STextBlock) .Text(Preset.DisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(StrongThis->GeneratePresetTooltip(Preset));
812     Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([PresetCopy = Preset]() { FTransformGizmoEditorSettingsCustomization::ApplyPreset(PresetCopy); })), EntryWidget)
821 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1032513"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent::__anon15d3aa941802::__anon15d3aa941902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 814 · function

```
FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent::__anon15d3aa941802::__anon15d3aa941902()
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [PresetCopy = Preset]
815 Вызывает FTransformGizmoEditorSettingsCustomization::ApplyPreset(PresetCopy)
```

<a id="sym-1032514"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent::__anon15d3aa941a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 827 · function

```
FText FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent::__anon15d3aa941a02()
```

Лямбда AST · строки 827–834

```
826 Захват лямбды — [WeakThis = AsWeak()]
828 Если (const TSharedPtr<FTransformGizmoEditorSettingsCustomization> StrongThis = StaticCastSharedPtr<FTransformGizmoEditorSettingsCustomization>(WeakThis.Pin()))
830   Возвращает StrongThis->GetActivePresetDisplayName()
833 Возвращает FText::GetEmpty()
```

<a id="sym-1032515"></a>

## FTransformGizmoEditorSettingsCustomization::IsResetToDefaultVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 839 · function

```
bool FTransformGizmoEditorSettingsCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,const TFunction<const void * ()> & InGetDefaultValueFunc)
```

AST · строки 839–870

```
841 Объявляет — using namespace UE::Editor::GizmoSettings::Private;
843 Если (!InPropertyHandle.IsValid() || !InPropertyHandle->IsValidHandle())
845   Возвращает false
848 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
849 Если (!Property)
851   Возвращает false
855 Объявляет — void* ValuePtr = nullptr;
856 Если (InPropertyHandle->GetValueData(ValuePtr) != FPropertyAccess::Success || !ValuePtr)
858   Возвращает false
862 Объявляет — const void* DefaultValuePtr = InGetDefaultValueFunc();
863 Если (!DefaultValuePtr)
865   Возвращает false
869 Возвращает !Property->Identical(ValuePtr, DefaultValuePtr)
```

<a id="sym-1032516"></a>

## FTransformGizmoEditorSettingsCustomization::OnResetToDefault

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.cpp, строка 872 · function

```
void FTransformGizmoEditorSettingsCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle,const TFunction<const void * ()> & InGetDefaultValueFunc)
```

AST · строки 872–905

```
874 Объявляет — using namespace UE::Editor::GizmoSettings::Private;
876 Если (!InPropertyHandle.IsValid() || !InPropertyHandle->IsValidHandle())
878   Завершает вызов без значения
881 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
882 Если (!Property)
884   Завершает вызов без значения
888 Объявляет — void* ValuePtr = nullptr;
889 Если (InPropertyHandle->GetValueData(ValuePtr) != FPropertyAccess::Success || !ValuePtr)
891   Завершает вызов без значения
895 Объявляет — const void* DefaultValuePtr = InGetDefaultValueFunc();
896 Если (!DefaultValuePtr)
898   Завершает вызов без значения
901 Вызывает Property->CopyCompleteValue(ValuePtr, DefaultValuePtr)
902 Вызывает InPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
904 Вызывает SaveConfigs()
```

<a id="sym-1032517"></a>

## FTransformGizmoEditorSettingsCustomization::MakeInstance

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FTransformGizmoEditorSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032481)

<a id="sym-1032518"></a>

## FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 19 · prototype

```
FTransformGizmoEditorSettingsCustomization::FTransformGizmoEditorSettingsCustomization()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032482)

<a id="sym-1032519"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 21 · prototype

```
void FTransformGizmoEditorSettingsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032485)

<a id="sym-1032520"></a>

## FTransformGizmoEditorSettingsCustomization::CustomizeDetails

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 22 · prototype

```
void FTransformGizmoEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032505)

<a id="sym-1032521"></a>

## FTransformGizmoEditorSettingsCustomization::IsResetToDefaultVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 25 · prototype

```
bool FTransformGizmoEditorSettingsCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,const TFunction<const void * ()> & InGetDefaultValueFunc)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032515)

<a id="sym-1032522"></a>

## FTransformGizmoEditorSettingsCustomization::OnResetToDefault

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 26 · prototype

```
void FTransformGizmoEditorSettingsCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle,const TFunction<const void * ()> & InGetDefaultValueFunc)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032516)

<a id="sym-1032523"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 29 · prototype

```
TSharedRef<SWidget> FTransformGizmoEditorSettingsCustomization::GeneratePresetComboBoxContent()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032511)

Комментарий исходника

```
Generate the preset combobox widget.
```

<a id="sym-1032524"></a>

## FTransformGizmoEditorSettingsCustomization::GetActivePresetDisplayName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 32 · prototype

```
FText FTransformGizmoEditorSettingsCustomization::GetActivePresetDisplayName() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032506)

Комментарий исходника

```
Returns the current display name for the active preset (or "Custom").
```

<a id="sym-1032525"></a>

## FTransformGizmoEditorSettingsCustomization::GeneratePresetTooltip

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 35 · prototype

```
TSharedRef<IToolTip> FTransformGizmoEditorSettingsCustomization::GeneratePresetTooltip(const FTransformGizmoPreset & InPreset)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032509)

Комментарий исходника

```
Generates a rich tooltip widget showing a comparison table between current settings and a preset.
```

<a id="sym-1032526"></a>

## FTransformGizmoEditorSettingsCustomization::ApplyPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 38 · prototype

```
void FTransformGizmoEditorSettingsCustomization::ApplyPreset(const FTransformGizmoPreset & InPreset)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032507)

Комментарий исходника

```
Apply the given preset values to the settings objects.
```

<a id="sym-1032527"></a>

## FTransformGizmoEditorSettingsCustomization::SaveConfigs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Customizations/TransformGizmoEditorSettingsCustomization.h, строка 41 · prototype

```
void FTransformGizmoEditorSettingsCustomization::SaveConfigs()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032508)

Комментарий исходника

```
Calls SaveConfig on the common Settings objects.
```

<a id="sym-1032528"></a>

## UE::EditorDragTools::Private::GetElementsIntersectingBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 28 · function

```
TArray<FTypedElementHandle> UE::EditorDragTools::Private::GetElementsIntersectingBox(const AActor * Actor,const FBox & InBox,const IEditorViewportClientProxy * InEditorViewportClientProxy,const FWorldSelectionElementArgs & SelectionArgs)
```

AST · строки 28–48

```
35 Если (InEditorViewportClientProxy && InEditorViewportClientProxy->IsActorVisible(Actor))
37   Если (FTypedElementHandle ActorHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
39     Если (TTypedElement<ITypedElementWorldInterface> WorldElement = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementWorldInterface>(ActorHandle))
42       Возвращает WorldElement.GetSelectionElementsInBox(InBox, SelectionArgs)
47 Возвращает {}
```

<a id="sym-1032529"></a>

## UE::EditorDragTools::Private::AddHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 50 · function

```
void UE::EditorDragTools::Private::AddHoverEffect(const FViewportHoverTarget & InHoverTarget)
```

AST · строки 50–54

```
52 Вызывает FLevelEditorViewportClient::AddHoverEffect(InHoverTarget)
53 Вызывает FLevelEditorViewportClient::HoveredObjects.Add(InHoverTarget)
```

<a id="sym-1032530"></a>

## UE::EditorDragTools::Private::RemoveHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 56 · function

```
void UE::EditorDragTools::Private::RemoveHoverEffect(const FViewportHoverTarget & InHoverTarget)
```

AST · строки 56–64

```
58 Объявляет — FSetElementId Id = FLevelEditorViewportClient::HoveredObjects.FindId(InHoverTarget);
59 Если (Id.IsValidId())
61   Вызывает FLevelEditorViewportClient::RemoveHoverEffect(InHoverTarget)
62   Вызывает FLevelEditorViewportClient::HoveredObjects.Remove(Id)
```

<a id="sym-1032531"></a>

## UBoxSelectInteraction::UBoxSelectInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 68 · function

```
UBoxSelectInteraction::UBoxSelectInteraction()
```

AST · строки 68–80

```
70 Записывает в InteractionName значение UE::Editor::ViewportInteractions::BoxSelect
72 Если (UViewportClickDragBehavior* ClickDragBehavior = ClickDragInputBehavior.Get())
74   Вызывает ClickDragBehavior->SetBindings({ UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), // Optional since not required to activate the drag selection UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftShift).Required(false) })
```

<a id="sym-1032532"></a>

## UBoxSelectInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 82 · function

```
FInputRayHit UBoxSelectInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 82–93

```
84 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
86   Если (EditorViewportClient->IsOrtho())
88     Возвращает FInputRayHit(TNumericLimits<float>::Max())
92 Возвращает FInputRayHit()
```

<a id="sym-1032533"></a>

## UBoxSelectInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 95 · function

```
void UBoxSelectInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

AST · строки 95–145

```
97 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
99   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::Default)
102 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
103 Если (!EditorViewportClient)
105   Завершает вызов без значения
108 Объявляет — FViewport* Viewport = EditorViewportClient->Viewport;
109 Если (!Viewport)
111   Завершает вызов без значения
114 Вызывает OnActivateTool().Broadcast()
115 Записывает в bIsDragging значение true
117 Объявляет — const FVector2D MouseDownPosition = ClickDragInputBehavior->GetMouseDownPosition();
118 Записывает в Start значение FVector(MouseDownPosition.X, MouseDownPosition.Y, 0.0)
119 Записывает в End значение Start
121 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
124 Вызывает ModelsToCheck.Reset()
126 Если (EditorViewportClient->EngineShowFlags.BSP)
128   Объявляет — UWorld* World = EditorViewportClient->GetWorld();
129   Вызывает check(World)
131   Вызывает ModelsToCheck.Add(World->PersistentLevel->Model)
133   Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
136     Если (StreamingLevel && StreamingLevel->GetShouldBeVisibleInEditor())
138       Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
140         Вызывает ModelsToCheck.Add(Level->Model)
```

<a id="sym-1032534"></a>

## UBoxSelectInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 147 · function

```
void UBoxSelectInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 147–235

```
149 Если (!EditorViewportClientProxy)
151   Завершает вызов без значения
154 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
155 Если (!EditorViewportClient)
157   Завершает вызов без значения
160 Объявляет — FEditorModeTools* const ModeTools = EditorViewportClient->GetModeTools();
161 Если (!ModeTools)
163   Завершает вызов без значения
166 Объявляет — FIntPoint MousePos;
167 Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
169 Записывает в End значение FVector(MousePos)
171 Объявляет — const bool bUseHoverFeedback = GEditor && GetDefault<ULevelEditorViewportSettings>()->bEnableViewportHoverFeedback;
173 Если (bUseHoverFeedback)
175   Объявляет — const bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
177   Объявляет — UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
179   Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
180   Объявляет — const bool bGeometryMode = BrushSubsystem ? BrushSubsystem->IsGeometryEditorModeActive() : false;
182   Объявляет — FWorldSelectionElementArgs SelectionArgs{ SelectionSet, ETypedElementSelectionMethod::Primary, FTypedElementSelectionOptions(), &(EditorViewportClient->EngineShowFlags), bStrictDragSelection, bGeometryMode };
190   Объявляет — FBox SelBBox;
191   Вызывает CalculateBox(SelBBox)
195   Объявляет — UWorld* IteratorWorld = GWorld;
196   Цикл — for (FActorIterator It(IteratorWorld); It; ++It)
198     Объявляет — AActor& Actor = **It;
199     Объявляет — const bool bActorHitByBox = !UE::EditorDragTools::Private::GetElementsIntersectingBox( &Actor, SelBBox, EditorViewportClientProxy, SelectionArgs ) .IsEmpty();
204     Если (bActorHitByBox)
207       Вызывает AddHoverEffect(Actor)
209     Иначе
212       Вызывает RemoveHoverEffect(Actor)
217   Цикл — for (int32 ModelIndex = 0; ModelIndex < ModelsToCheck.Num(); ++ModelIndex)
219     Объявляет — UModel& Model = *ModelsToCheck[ModelIndex];
220     Цикл — for (int32 NodeIndex = 0; NodeIndex < Model.Nodes.Num(); NodeIndex++)
222       Если (IntersectsBox(Model, NodeIndex, SelBBox, bStrictDragSelection))
225         Вызывает AddHoverEffect(Model, Model.Nodes[NodeIndex].iSurf)
227       Иначе
230         Вызывает RemoveHoverEffect(Model, Model.Nodes[NodeIndex].iSurf)
```

<a id="sym-1032535"></a>

## UBoxSelectInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 237 · function

```
void UBoxSelectInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

AST · строки 237–407

```
239 Если (EditorViewportClientProxy)
241   Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
243     Объявляет — FEditorModeTools* const ModeTools = EditorViewportClient->GetModeTools();
244     Если (!ModeTools)
246       Завершает вызов без значения
258     Объявляет — UE::Math::TVector<double> Distance = End - Start;
259     Объявляет — const bool bForwardAsSimpleClick = FMath::IsNearlyZero(Distance.Length());
261     Если (bForwardAsSimpleClick)
263       Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( EditorViewportClient->Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags ) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()) );
269       Объявляет — FSceneView* View = EditorViewportClient->CalcSceneView(&ViewFamily);
271       Объявляет — FIntPoint MousePos;
272       Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
274       Объявляет — HHitProxy* const Proxy = EditorViewportClient->Viewport->GetHitProxy(MousePos.X, MousePos.Y);
276       Вызывает EditorViewportClient->ProcessClick( *View, Proxy, EKeys::LeftMouseButton, IE_Released, MousePos.X, MousePos.Y )
280       Завершает вызов без значения
284     Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
285     Объявляет — const bool bGeometryMode = BrushSubsystem ? BrushSubsystem->IsGeometryEditorModeActive() : false;
287     Объявляет — FScopedTransaction Transaction(NSLOCTEXT("ActorFrustumSelect", "MarqueeSelectTransaction", "Marquee Select"));
289     Объявляет — bool bShouldSelect = true;
290     Объявляет — FBox SelBBox;
291     Вызывает CalculateBox(SelBBox)
294     Объявляет — const bool bControlDown = FInputDeviceState::IsCtrlKeyDown(InputState);
295     Объявляет — const bool bShiftDown = FInputDeviceState::IsShiftKeyDown(InputState);
297     Если (bControlDown)
300       Записывает в bShouldSelect значение false
302     Иначе
302       Если (!bShiftDown)
305         Вызывает ModeTools->SelectNone()
308     Объявляет — constexpr bool bSelect = true;
310     Объявляет — const bool bEditorModeHandledBoxSelection = ModeTools->BoxSelect(SelBBox, bSelect);
313     Объявляет — const bool bComponentVisHandledSelection = !bEditorModeHandledBoxSelection && GUnrealEd->ComponentVisManager.HandleBoxSelect( SelBBox, EditorViewportClient, EditorViewportClient->Viewport );
319     Если (!bEditorModeHandledBoxSelection && !bComponentVisHandledSelection)
321       Объявляет — const bool bMustEncompassEntireElement = IsWindowSelection();
323       Объявляет — UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
324       Объявляет — FTypedElementSelectionOptions ElementSelectionOption;
325       Если (!bControlDown && !bShiftDown)
328         Вызывает SelectionSet->ClearSelection(ElementSelectionOption)
331       Объявляет — FWorldSelectionElementArgs SelectionArgs{ SelectionSet, ETypedElementSelectionMethod::Primary, ElementSelectionOption, &(EditorViewportClient->EngineShowFlags), bMustEncompassEntireElement, bGeometryMode };
338       Объявляет — bool bSelectionChanged = false;
339       Объявляет — UWorld* IteratorWorld = GWorld;
340       Объявляет — const TArray<FName>& HiddenLayers = EditorViewportClientProxy->GetHiddenLayers();
341       Объявляет — TArray<FTypedElementHandle> Handles;
343       Цикл — for (FActorIterator It(IteratorWorld); It; ++It)
345         Объявляет — AActor* Actor = *It;
347         Объявляет — bool bActorIsVisible = true;
348         Перебор — for (auto Layer : Actor->Layers)
351           Если (HiddenLayers.Contains(Layer))
353             Записывает в bActorIsVisible значение false
354             Выходит из ближайшего цикла или switch — break;
359         Если (bActorIsVisible)
361           Вызывает Handles.Append( UE::EditorDragTools::Private::GetElementsIntersectingBox( Actor, SelBBox, EditorViewportClientProxy, SelectionArgs ) )
369       Если (bShouldSelect)
371         Вызывает SelectionSet->SelectElements(Handles, ElementSelectionOption)
373       Иначе
375         Вызывает SelectionSet->DeselectElements(Handles, ElementSelectionOption)
379       Цикл — for (int32 ModelIndex = 0; ModelIndex < ModelsToCheck.Num(); ++ModelIndex)
381         Объявляет — UModel& Model = *ModelsToCheck[ModelIndex];
383         Цикл — for (int32 NodeIndex = 0; NodeIndex < Model.Nodes.Num(); NodeIndex++)
385           Если (IntersectsBox(Model, NodeIndex, SelBBox, bMustEncompassEntireElement))
388             Вызывает GEditor->SelectBSPSurf(&Model, Model.Nodes[NodeIndex].iSurf, bShouldSelect, false)
389             Записывает в bSelectionChanged значение true
394       Если (bSelectionChanged)
397         Вызывает GEditor->NoteSelectionChange()
402     Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
406 Вызывает UDragToolInteraction::OnDragEnd(InReleasePos)
```

<a id="sym-1032536"></a>

## UBoxSelectInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 409 · function

```
TArray<FEditorModeID> UBoxSelectInteraction::GetUnsupportedModes() const
```

AST · строки 409–413

```
411 Объявляет — const TArray<FEditorModeID> UnsupportedModes = { FBuiltinEditorModes::EM_Landscape, FBuiltinEditorModes::EM_Foliage };
412 Возвращает UnsupportedModes
```

<a id="sym-1032537"></a>

## UBoxSelectInteraction::CalculateBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 415 · function

```
void UBoxSelectInteraction::CalculateBox(FBox & OutBox) const
```

AST · строки 415–467

```
417 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
418 Если (!EditorViewportClient)
420   Завершает вызов без значения
423 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( EditorViewportClient->Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags ) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()) );
430 Объявляет — FSceneView* View = EditorViewportClient->CalcSceneView(&ViewFamily);
432 Объявляет — FVector3f StartFloat{ Start };
433 Объявляет — FVector3f EndFloat{ End };
435 Объявляет — FVector4 StartScreenPos = View->PixelToScreen(StartFloat.X, StartFloat.Y, 0);
436 Объявляет — FVector4 EndScreenPos = View->PixelToScreen(EndFloat.X, EndFloat.Y, 0);
438 Объявляет — FVector TransformedStart = View->ScreenToWorld(View->PixelToScreen(StartFloat.X, StartFloat.Y, 0.5f));
439 Объявляет — FVector TransformedEnd = View->ScreenToWorld(View->PixelToScreen(EndFloat.X, EndFloat.Y, 0.5f));
442 Вызывает OutBox.Init()
443 Обновляет OutBox операцией += с TransformedStart
444 Обновляет OutBox операцией += с TransformedEnd
446 Выбор ветви — switch (EditorViewportClient->ViewportType)
448   Ветка LVT_OrthoXY
449   Ветка LVT_OrthoNegativeXY
450     Записывает в OutBox.Min.Z значение -WORLD_MAX
451     Записывает в OutBox.Max.Z значение WORLD_MAX
452     Выходит из ближайшего цикла или switch — break;
453   Ветка LVT_OrthoXZ
454   Ветка LVT_OrthoNegativeXZ
455     Записывает в OutBox.Min.Y значение -WORLD_MAX
456     Записывает в OutBox.Max.Y значение WORLD_MAX
457     Выходит из ближайшего цикла или switch — break;
458   Ветка LVT_OrthoYZ
459   Ветка LVT_OrthoNegativeYZ
460     Записывает в OutBox.Min.X значение -WORLD_MAX
461     Записывает в OutBox.Max.X значение WORLD_MAX
462     Выходит из ближайшего цикла или switch — break;
463   Ветка LVT_OrthoFreelook
464   Ветка LVT_Perspective
465     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1032538"></a>

## UBoxSelectInteraction::IntersectsBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 469 · function

```
bool UBoxSelectInteraction::IntersectsBox(const UModel & InModel,int32 InNodeIndex,const FBox & InBox,bool bInUseStrictSelection)
```

AST · строки 469–486

```
471 Объявляет — FBox NodeBB;
472 Вызывает InModel.GetNodeBoundingBox(InModel.Nodes[InNodeIndex], NodeBB)
474 Объявляет — bool bFullyContained = false;
475 Объявляет — bool bIntersects = false;
476 Если (!bInUseStrictSelection)
478   Записывает в bIntersects значение InBox.Intersect(NodeBB)
480 Иначе
482   Записывает в bIntersects значение InBox.IsInside(NodeBB.Max) && InBox.IsInside(NodeBB.Min)
485 Возвращает bIntersects
```

<a id="sym-1032539"></a>

## UBoxSelectInteraction::AddHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 488 · function

```
void UBoxSelectInteraction::AddHoverEffect(AActor & InActor)
```

AST · строки 488–492

```
490 Объявляет — const FViewportHoverTarget HoverTarget(&InActor);
491 Вызывает UE::EditorDragTools::Private::AddHoverEffect(HoverTarget)
```

<a id="sym-1032540"></a>

## UBoxSelectInteraction::AddHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 494 · function

```
void UBoxSelectInteraction::AddHoverEffect(UModel & InModel,int32 InSurfIndex)
```

AST · строки 494–498

```
496 Объявляет — FViewportHoverTarget HoverTarget(&InModel, InSurfIndex);
497 Вызывает UE::EditorDragTools::Private::AddHoverEffect(HoverTarget)
```

<a id="sym-1032541"></a>

## UBoxSelectInteraction::RemoveHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 500 · function

```
void UBoxSelectInteraction::RemoveHoverEffect(AActor & InActor)
```

AST · строки 500–504

```
502 Объявляет — FViewportHoverTarget HoverTarget(&InActor);
503 Вызывает UE::EditorDragTools::Private::RemoveHoverEffect(HoverTarget)
```

<a id="sym-1032542"></a>

## UBoxSelectInteraction::RemoveHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/BoxSelectInteraction.cpp, строка 506 · function

```
void UBoxSelectInteraction::RemoveHoverEffect(UModel & InModel,int32 InSurfIndex)
```

AST · строки 506–510

```
508 Объявляет — FViewportHoverTarget HoverTarget(&InModel, InSurfIndex);
509 Вызывает UE::EditorDragTools::Private::RemoveHoverEffect(HoverTarget)
```

<a id="sym-1032543"></a>

## UE::Editor::DragTools::__anon675e47270102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 24 · function

```
UE::Editor::DragTools::__anon675e47270102(const IConsoleVariable* InVariable)
```

Лямбда AST · строки 24–33

```
23 Захват лямбды — []
25 Если (UseITFTools)
27   Вызывает OnEditorDragToolsActivated().Broadcast()
29 Иначе
31   Вызывает OnEditorDragToolsDeactivated().Broadcast()
```

<a id="sym-1032544"></a>

## UE::Editor::DragTools::__anon675e47270202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 48 · function

```
UE::Editor::DragTools::__anon675e47270202(const IConsoleVariable* InVariable)
```

Лямбда AST · строки 48–57

```
47 Захват лямбды — []
49 Если (UseViewportChangeTool)
51   Вызывает OnViewportChangeToolActivated().Broadcast()
53 Иначе
55   Вызывает OnViewportChangeToolDeactivated().Broadcast()
```

<a id="sym-1032545"></a>

## UE::Editor::DragTools::UseEditorDragTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 61 · function

```
bool UE::Editor::DragTools::UseEditorDragTools()
```

Результат определяет оператор == для левого операнда UseITFTools и правого операнда 1.

AST · строки 61–64

```
63 Возвращает UseITFTools == 1
```

<a id="sym-1032546"></a>

## UE::Editor::DragTools::OnEditorDragToolsActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 66 · function

```
FOnEditorDragToolsToggleDelegate & UE::Editor::DragTools::OnEditorDragToolsActivated()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FOnEditorDragToolsToggleDelegate OnDragToolsActivated;
69 Возвращает OnDragToolsActivated
```

<a id="sym-1032547"></a>

## UE::Editor::DragTools::OnEditorDragToolsDeactivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 72 · function

```
FOnEditorDragToolsToggleDelegate & UE::Editor::DragTools::OnEditorDragToolsDeactivated()
```

Границы Ctags · строки 72–76

```
74 Объявляет — static FOnEditorDragToolsToggleDelegate OnDragToolsDeactivated;
75 Возвращает OnDragToolsDeactivated
```

<a id="sym-1032548"></a>

## UE::Editor::DragTools::IsViewportChangeToolEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 79 · function

```
bool UE::Editor::DragTools::IsViewportChangeToolEnabled()
```

Результат определяет оператор == для левого операнда UE::Editor::DragTools::UseViewportChangeTool и правого операнда 1.

AST · строки 79–82

```
81 Возвращает UE::Editor::DragTools::UseViewportChangeTool == 1
```

<a id="sym-1032549"></a>

## UE::Editor::DragTools::OnViewportChangeToolActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 84 · function

```
FOnOnViewportChangeToolToggleDelegate & UE::Editor::DragTools::OnViewportChangeToolActivated()
```

Границы Ctags · строки 84–88

```
86 Объявляет — static FOnOnViewportChangeToolToggleDelegate OnViewportChangedToolActivated;
87 Возвращает OnViewportChangedToolActivated
```

<a id="sym-1032550"></a>

## UE::Editor::DragTools::OnViewportChangeToolDeactivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 90 · function

```
FOnOnViewportChangeToolToggleDelegate & UE::Editor::DragTools::OnViewportChangeToolDeactivated()
```

Границы Ctags · строки 90–94

```
92 Объявляет — static FOnOnViewportChangeToolToggleDelegate OnViewportChangedToolDeactivated;
93 Возвращает OnViewportChangedToolDeactivated
```

<a id="sym-1032551"></a>

## UDragToolInteraction::UDragToolInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 104 · function

```
UDragToolInteraction::UDragToolInteraction()
```

AST · строки 104–112

```
105 Инициализирует — : bConvertDelta(false) , Start() , End() , bUseSnapping(false) , bIsDragging(false) , EditorViewportClientProxy(nullptr)
111 Пустое тело функции.
```

<a id="sym-1032552"></a>

## UDragToolInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 114 · function

```
void UDragToolInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

AST · строки 114–122

```
116 Вызывает UViewportInteraction::Initialize(InViewportInteractionsBehaviorSource)
118 Если (const FEditorModeTools* const ModeTools = GetModeTools())
120   Записывает в EditorViewportClientProxy значение IEditorViewportClientProxy::CreateViewportClientProxy(ModeTools->GetInteractiveToolsContext())
```

<a id="sym-1032553"></a>

## UDragToolInteraction::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 124 · function

```
void UDragToolInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

Выполняет присваивание InputState из InInputDeviceState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в InputState значение InInputDeviceState
```

<a id="sym-1032554"></a>

## UDragToolInteraction::ShouldDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 129 · function

```
bool UDragToolInteraction::ShouldDraw(const EViewInteractionState InInteractionState)
```

AST · строки 129–132

```
131 Возвращает IsDragging() && EnumHasAllFlags(InInteractionState, EViewInteractionState::Focused)
```

<a id="sym-1032555"></a>

## UDragToolInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 134 · function

```
void UDragToolInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

AST · строки 134–143

```
136 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
138   Вызывает BehaviorSource->ClearMouseCursorOverride()
141 Записывает в Start значение End = FVector::ZeroVector
142 Записывает в bIsDragging значение false
```

<a id="sym-1032556"></a>

## UDragToolInteraction::OnEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/DragToolInteraction.cpp, строка 145 · function

```
void UDragToolInteraction::OnEndCapture(EEndCaptureReason InReason)
```

AST · строки 145–166

```
147 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
149   Вызывает BehaviorSource->ClearMouseCursorOverride()
152 Записывает в Start значение End = FVector::ZeroVector
153 Записывает в bIsDragging значение false
155 Записывает в InputState.bShiftKeyDown значение false
156 Записывает в InputState.bCtrlKeyDown значение false
157 Записывает в InputState.bAltKeyDown значение false
160 Вызывает OnDeactivateTool().Broadcast()
162 Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
164   Вызывает EditorViewportClient->Invalidate(true, false)
```

<a id="sym-1032557"></a>

## IEditorViewportClientProxy::CreateViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 10 · function

```
IEditorViewportClientProxy * IEditorViewportClientProxy::CreateViewportClientProxy(FEditorViewportClient * InViewportClient)
```

AST · строки 10–17

```
12 Если (FEditorModeTools* ModeTool = InViewportClient->GetModeTools())
14   Возвращает CreateViewportClientProxy(ModeTool->GetInteractiveToolsContext())
16 Возвращает nullptr
```

<a id="sym-1032558"></a>

## IEditorViewportClientProxy::CreateViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 19 · function

```
IEditorViewportClientProxy * IEditorViewportClientProxy::CreateViewportClientProxy(UModeManagerInteractiveToolsContext * InInteractiveToolsContext)
```

AST · строки 19–33

```
21 Если (InInteractiveToolsContext)
23   Если (FEditorViewportClient* EditorViewportClient = InInteractiveToolsContext->GetFocusedViewportClient())
25     Если (EditorViewportClient->IsLevelEditorClient())
27       Возвращает new FLevelEditorViewportClientProxy(InInteractiveToolsContext)
32 Возвращает new FEditorViewportClientProxy(InInteractiveToolsContext)
```

<a id="sym-1032559"></a>

## FEditorViewportClientProxy::FEditorViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 35 · function

```
FEditorViewportClientProxy::FEditorViewportClientProxy(UModeManagerInteractiveToolsContext * InInteractiveToolsContext)
```

AST · строки 35–38

```
36 Инициализирует — : InteractiveToolsContextWeak(InInteractiveToolsContext)
37 Пустое тело функции.
```

<a id="sym-1032560"></a>

## FEditorViewportClientProxy::IsActorVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 40 · function

```
bool FEditorViewportClientProxy::IsActorVisible(const AActor * InActor) const
```

AST · строки 40–48

```
42 Если (InActor)
44   Возвращает !InActor->IsA(AVolume::StaticClass())
47 Возвращает false
```

<a id="sym-1032561"></a>

## FEditorViewportClientProxy::GetHiddenLayers

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 50 · function

```
const TArray<FName> FEditorViewportClientProxy::GetHiddenLayers() const
```

AST · строки 50–53

```
52 Возвращает TArray<FName>()
```

<a id="sym-1032562"></a>

## FEditorViewportClientProxy::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 55 · function

```
FEditorViewportClient * FEditorViewportClientProxy::GetEditorViewportClient() const
```

AST · строки 55–63

```
57 Если (TStrongObjectPtr<UModeManagerInteractiveToolsContext> InteractiveToolsContext = InteractiveToolsContextWeak.Pin())
59   Возвращает InteractiveToolsContext->GetFocusedViewportClient()
62 Возвращает nullptr
```

<a id="sym-1032563"></a>

## FLevelEditorViewportClientProxy::FLevelEditorViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 65 · function

```
FLevelEditorViewportClientProxy::FLevelEditorViewportClientProxy(UModeManagerInteractiveToolsContext * InInteractiveToolsContext)
```

AST · строки 65–68

```
66 Инициализирует — : InteractiveToolsContextWeak(InInteractiveToolsContext)
67 Пустое тело функции.
```

<a id="sym-1032564"></a>

## FLevelEditorViewportClientProxy::IsActorVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 70 · function

```
bool FLevelEditorViewportClientProxy::IsActorVisible(const AActor * InActor) const
```

AST · строки 70–86

```
72 Если (InActor)
74   Если (!InActor->IsA(AVolume::StaticClass()))
76     Возвращает true
79   Если (FLevelEditorViewportClient* LevelEditorViewportClient = GetLevelEditorViewportClient())
81     Возвращает !LevelEditorViewportClient->IsVolumeVisibleInViewport(*InActor)
85 Возвращает false
```

<a id="sym-1032565"></a>

## FLevelEditorViewportClientProxy::GetHiddenLayers

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 88 · function

```
const TArray<FName> FLevelEditorViewportClientProxy::GetHiddenLayers() const
```

AST · строки 88–96

```
90 Если (FLevelEditorViewportClient* LevelEditorViewportClient = GetLevelEditorViewportClient())
92   Возвращает LevelEditorViewportClient->ViewHiddenLayers
95 Возвращает TArray<FName>()
```

<a id="sym-1032566"></a>

## FLevelEditorViewportClientProxy::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 98 · function

```
FEditorViewportClient * FLevelEditorViewportClientProxy::GetEditorViewportClient() const
```

AST · строки 98–106

```
100 Если (TStrongObjectPtr<UModeManagerInteractiveToolsContext> InteractiveToolsContext = InteractiveToolsContextWeak.Pin())
102   Возвращает InteractiveToolsContext->GetFocusedViewportClient()
105 Возвращает nullptr
```

<a id="sym-1032567"></a>

## FLevelEditorViewportClientProxy::GetLevelEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/EditorViewportClientProxy.cpp, строка 108 · function

```
FLevelEditorViewportClient * FLevelEditorViewportClientProxy::GetLevelEditorViewportClient() const
```

AST · строки 108–111

```
110 Возвращает static_cast<FLevelEditorViewportClient*>(GetEditorViewportClient())
```

<a id="sym-1032568"></a>

## UE::EditorDragTools::Private::GetElementsIntersectingFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 33 · function

```
TArray<FTypedElementHandle> UE::EditorDragTools::Private::GetElementsIntersectingFrustum(const AActor * Actor,const FConvexVolume & InFrustum,const IEditorViewportClientProxy * InEditorViewportClientProxy,const FWorldSelectionElementArgs & SelectionArgs)
```

AST · строки 33–53

```
40 Если (InEditorViewportClientProxy && InEditorViewportClientProxy->IsActorVisible(Actor))
42   Если (FTypedElementHandle ActorHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
44     Если (TTypedElement<ITypedElementWorldInterface> WorldElement = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementWorldInterface>(ActorHandle))
47       Возвращает WorldElement.GetSelectionElementsInConvexVolume(InFrustum, SelectionArgs)
52 Возвращает {}
```

<a id="sym-1032569"></a>

## UE::EditorDragTools::FViewportFrustum::FViewportFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 56 · function

```
UE::EditorDragTools::FViewportFrustum::FViewportFrustum(const FEditorViewportClient & InViewportClient,const FSceneView & InView,const FVector & InStart,const FVector & InEnd,const bool InUseBoxFrustum)
```

AST · строки 56–63

```
58 Инициализирует — : ViewportClient(InViewportClient) , View(InView) , Start(InStart) , End(InEnd) , bUseBoxFrustum(InUseBoxFrustum)
63 Пустое тело функции.
```

<a id="sym-1032570"></a>

## UE::EditorDragTools::FViewportFrustum::Calculate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 65 · function

```
void UE::EditorDragTools::FViewportFrustum::Calculate(FConvexVolume & OutFrustum) const
```

AST · строки 65–136

```
67 Если (bUseBoxFrustum)
69   Объявляет — const FVector& CamPoint = ViewportClient.GetViewLocation();
72   Объявляет — const double DX = Start.X == End.X ? 0.5 : 0.0;
73   Объявляет — const double Left = FMath::Min(Start.X, End.X) - DX;
74   Объявляет — const double Right = FMath::Max(Start.X, End.X) + DX;
75   Объявляет — const double DY = Start.Y == End.Y ? 0.5 : 0.0;
76   Объявляет — const double Bottom = FMath::Min(Start.Y, End.Y) - DY;
77   Объявляет — const double Top = FMath::Max(Start.Y, End.Y) + DY;
80   Объявляет — const FVector2D Point1(Left, Bottom);
81   Объявляет — const FVector2D Point2(Right, Bottom);
82   Объявляет — const FVector2D Point3(Right, Top);
83   Объявляет — const FVector2D Point4(Left, Top);
85   Объявляет — FVector BoxPoint1, BoxPoint2, BoxPoint3, BoxPoint4;
86   Объявляет — FVector WorldDir1, WorldDir2, WorldDir3, WorldDir4;
87   Вызывает View.DeprojectFVector2D(Point1, BoxPoint1, WorldDir1)
88   Вызывает View.DeprojectFVector2D(Point2, BoxPoint2, WorldDir2)
89   Вызывает View.DeprojectFVector2D(Point3, BoxPoint3, WorldDir3)
90   Вызывает View.DeprojectFVector2D(Point4, BoxPoint4, WorldDir4)
93   Объявляет — auto MakePlane = [](const FVector& A, const FVector& B, const FVector& C) { // the default tolerance used in GetSafeNormal (UE_SMALL_NUMBER) is not enough to handle low near plane values // see TPlane<T>::TPlane(TVector<T> A, TVector<T> B, TVector<T> C) static constexpr double SmallNumberCubed = UE_SMALL_NUMBER * UE_SMALL_NUMBER * UE_SMALL_NUMBER; const FVector Normal = (B - A ^ C - A).GetSafeNormal(SmallNumberCubed); const double W = A | Normal; FPlane Plane(Normal, W); return MoveTemp(Plane); };
104   Объявляет — FPlane TopPlane = MakePlane(BoxPoint1, BoxPoint2, CamPoint);
105   Объявляет — FPlane RightPlane = MakePlane(BoxPoint2, BoxPoint3, CamPoint);
106   Объявляет — FPlane BottomPlane = MakePlane(BoxPoint3, BoxPoint4, CamPoint);
107   Объявляет — FPlane LeftPlane = MakePlane(BoxPoint4, BoxPoint1, CamPoint);
111   Вызывает OutFrustum.Planes.Empty()
112   Вызывает OutFrustum.Planes.Emplace(MoveTemp(TopPlane))
113   Вызывает OutFrustum.Planes.Emplace(MoveTemp(RightPlane))
114   Вызывает OutFrustum.Planes.Emplace(MoveTemp(BottomPlane))
115   Вызывает OutFrustum.Planes.Emplace(MoveTemp(LeftPlane))
117   Объявляет — FPlane NearPlane;
118   Если ( View.ViewMatrices.GetWorldToClip().GetFrustumNearPlane(NearPlane) )
120     Вызывает OutFrustum.Planes.Emplace(MoveTemp(NearPlane))
123   Объявляет — FPlane FarPlane;
124   Если ( View.ViewMatrices.GetWorldToClip().GetFrustumFarPlane(FarPlane) )
126     Вызывает OutFrustum.Planes.Emplace(MoveTemp(FarPlane))
129   Вызывает OutFrustum.Init()
131 Иначе
133   Записывает в OutFrustum значение View.ViewFrustum
134   Вызывает OutFrustum.Init()
```

<a id="sym-1032571"></a>

## UE::EditorDragTools::FViewportFrustum::Calculate::__anonaee6b6210102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 94 · function

```
UE::EditorDragTools::FViewportFrustum::Calculate::__anonaee6b6210102(const FVector& A, const FVector& B, const FVector& C)
```

Лямбда AST · строки 94–102

```
93 Захват лямбды — []
97 Объявляет — static constexpr double SmallNumberCubed = UE_SMALL_NUMBER * UE_SMALL_NUMBER * UE_SMALL_NUMBER;
98 Объявляет — const FVector Normal = (B - A ^ C - A).GetSafeNormal(SmallNumberCubed);
99 Объявляет — const double W = A | Normal;
100 Объявляет — FPlane Plane(Normal, W);
101 Возвращает MoveTemp(Plane)
```

<a id="sym-1032572"></a>

## UFrustumSelectInteraction::UFrustumSelectInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 140 · function

```
UFrustumSelectInteraction::UFrustumSelectInteraction()
```

AST · строки 140–154

```
142 Записывает в InteractionName значение UE::Editor::ViewportInteractions::FrustumSelect
144 Если (UViewportClickDragBehavior* ClickDragBehavior = ClickDragInputBehavior.Get())
146   Вызывает ClickDragBehavior->SetBindings({ UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), EKeys::LeftControl, EKeys::LeftAlt, // Optional since not required to activate the drag selection UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftShift).Required(false) })
```

<a id="sym-1032573"></a>

## UFrustumSelectInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 156 · function

```
FInputRayHit UFrustumSelectInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 156–159

```
158 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-1032574"></a>

## UFrustumSelectInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 161 · function

```
void UFrustumSelectInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

AST · строки 161–179

```
163 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
165   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::Default)
168 Записывает в bIsDragging значение true
171 Вызывает OnActivateTool().Broadcast()
174 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
176 Объявляет — const FVector2D MouseDownPosition = ClickDragInputBehavior->GetMouseDownPosition();
177 Записывает в Start значение FVector(MouseDownPosition.X, MouseDownPosition.Y, 0)
178 Записывает в End значение Start
```

<a id="sym-1032575"></a>

## UFrustumSelectInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 181 · function

```
void UFrustumSelectInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 181–184

```
183 Записывает в End значение FVector(InDrag.Ray.ScreenPosition.X, InDrag.Ray.ScreenPosition.Y, 0)
```

<a id="sym-1032576"></a>

## UFrustumSelectInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 186 · function

```
void UFrustumSelectInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

AST · строки 186–407

```
188 Записывает в End значение FVector(InReleasePos.ScreenPosition.X, InReleasePos.ScreenPosition.Y, 0)
190 Если (!EditorViewportClientProxy)
192   Завершает вызов без значения
195 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
196 Если (!EditorViewportClient)
198   Завершает вызов без значения
201 Объявляет — FViewport* Viewport = EditorViewportClient->Viewport;
202 Если (!Viewport)
204   Завершает вызов без значения
207 Объявляет — FEditorModeTools* ModeTools = EditorViewportClient->GetModeTools();
208 Если (!ModeTools)
210   Завершает вызов без значения
213 Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
214 Объявляет — const bool bGeometryMode = BrushSubsystem ? BrushSubsystem->IsGeometryEditorModeActive() : false;
216 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags) );
219 Объявляет — FSceneView* SceneView = EditorViewportClient->CalcSceneView(&ViewFamily);
222 Объявляет — FConvexVolume Frustum;
223 Вызывает CalculateFrustum(SceneView, Frustum, true)
225 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("ActorFrustumSelect", "MarqueeSelectTransaction", "Marquee Select"));
227 Если (!FInputDeviceState::IsShiftKeyDown(InputState))
230   Вызывает ModeTools->SelectNone()
234 Объявляет — const bool bMustEncompassEntireElement = IsWindowSelection();
236 Объявляет — constexpr bool bShouldSelect = true;
238 Объявляет — const bool bEditorModeHandledSelection = ModeTools->FrustumSelect(Frustum, EditorViewportClient, bShouldSelect);
240 Если (bEditorModeHandledSelection)
242   Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "Mode tools handled frustum select")
246 Объявляет — const bool bComponentVisHandledSelection = !bEditorModeHandledSelection && GUnrealEd->ComponentVisManager.HandleFrustumSelect(Frustum, EditorViewportClient, Viewport);
250 Если (bComponentVisHandledSelection)
252   Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "Component visualizer handled frustum select")
255 Если (!bEditorModeHandledSelection && !bComponentVisHandledSelection)
257   Объявляет — UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
258   Вызывает SelectionSet->Modify()
260   Объявляет — FWorldSelectionElementArgs SeletionArgs{ SelectionSet, ETypedElementSelectionMethod::Primary, FTypedElementSelectionOptions(), &(EditorViewportClient->EngineShowFlags), bMustEncompassEntireElement, bGeometryMode };
267   Объявляет — const int32 ViewportSizeX = Viewport->GetSizeXY().X;
268   Объявляет — const int32 ViewportSizeY = Viewport->GetSizeXY().Y;
270   Объявляет — TArray<FTypedElementHandle> ElementsToSelect;
271   Объявляет — const bool bTransparentBoxSelection = GetDefault<ULevelEditorViewportSettings>()->bTransparentBoxSelection;
272   Если (bTransparentBoxSelection)
275     Цикл — for (FActorIterator It(EditorViewportClient->GetWorld()); It; ++It)
277       Объявляет — AActor* Actor = *It;
278       Вызывает ElementsToSelect.Append( UE::EditorDragTools::Private::GetElementsIntersectingFrustum( Actor, Frustum, EditorViewportClientProxy, SeletionArgs ) )
285   Иначе
289     Объявляет — const FVector MinVector = FVector::Min(Start, End);
290     Объявляет — const FVector MaxVector = FVector::Max(Start, End);
292     Объявляет — const int32 MinX = UE::LWC::FloatToIntCastChecked<int32>(FMath::Max<double>(0.0, MinVector.X));
293     Объявляет — const int32 MinY = UE::LWC::FloatToIntCastChecked<int32>(FMath::Max<double>(0.0, MinVector.Y));
294     Объявляет — const int32 MaxX = FMath::Min(ViewportSizeX, FMath::TruncToInt32(MaxVector.X + 1.0));
295     Объявляет — const int32 MaxY = FMath::Min(ViewportSizeY, FMath::TruncToInt32(MaxVector.Y + 1.0));
297     Объявляет — const FIntPoint Min{ MinX, MinY };
298     Объявляет — const FIntPoint Max{ MaxX, MaxY };
299     Объявляет — const FIntRect BoxRect{ Min, Max };
303     Объявляет — FTypedElementListRef ElementList = UTypedElementRegistry::GetInstance()->CreateElementList();
304     Вызывает Viewport->GetElementHandlesInRect(BoxRect, ElementList)
306     Если (bMustEncompassEntireElement)
308       Вызывает ElementList->ForEachElement<ITypedElementWorldInterface>( [bMustEncompassEntireElement, &Frustum, &SelectionSet, &ElementsToSelect]( const TTypedElement<ITypedElementWorldInterface>& InElement ) { if (InElement.IsElementInConvexVolume(Frustum, bMustEncompassEntireElement)) { ElementsToSelect.Add( SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary) ); } return true; } )
324     Иначе
327       Вызывает ElementList->ForEachElementHandle( [&SelectionSet, &ElementsToSelect](const FTypedElementHandle& InHandle) { ElementsToSelect.Add( SelectionSet->GetSelectionElement(InHandle, ETypedElementSelectionMethod::Primary) ); return true; } )
340     Объявляет — TSet<AActor*> BSPActors;
341     Объявляет — TSet<UModel*> HitModels;
342     Вызывает Viewport->GetActorsAndModelsInHitProxy(BoxRect, BSPActors, HitModels)
343     Вызывает BSPActors.Empty(HitModels.Num())
345     Если (HitModels.Num() > 0)
348       Цикл — for (auto It = HitModels.CreateConstIterator(); It; ++It)
350         Объявляет — UModel& Model = **It;
352         Цикл — for (int32 NodeIndex = 0; NodeIndex < Model.Nodes.Num(); NodeIndex++)
354           Если (IntersectsFrustum(Model, NodeIndex, Frustum, bMustEncompassEntireElement))
356             Объявляет — uint32 SurfaceIndex = Model.Nodes[NodeIndex].iSurf;
357             Объявляет — FBspSurf& Surf = Model.Surfs[SurfaceIndex];
358             Вызывает BSPActors.Add(Surf.Actor)
364     Если (BSPActors.Num() > 0)
366       Цикл — for (auto It = BSPActors.CreateConstIterator(); It; ++It)
368         Объявляет — AActor* Actor = *It;
369         Если (bMustEncompassEntireElement)
371           Вызывает ElementsToSelect.Append( UE::EditorDragTools::Private::GetElementsIntersectingFrustum( Actor, Frustum, EditorViewportClientProxy, SeletionArgs ) )
377         Иначе
379           Вызывает ElementsToSelect.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
385   Объявляет — FTypedElementSelectionOptions ElementSelectionOption;
387   Если (ElementsToSelect.Num() > 0)
389     Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "Hit %i things", ElementsToSelect.Num())
392   Если (!FInputDeviceState::IsShiftKeyDown(InputState))
395     Вызывает SelectionSet->SetSelection(MoveTemp(ElementsToSelect), ElementSelectionOption)
397   Иначе
399     Вызывает SelectionSet->SelectElements(MoveTemp(ElementsToSelect), ElementSelectionOption)
404 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
406 Вызывает UDragToolInteraction::OnDragEnd(InReleasePos)
```

<a id="sym-1032577"></a>

## UFrustumSelectInteraction::OnDragEnd::__anonaee6b6210202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 312 · function

```
UFrustumSelectInteraction::OnDragEnd::__anonaee6b6210202( const TTypedElement<ITypedElementWorldInterface>& InElement )
```

Лямбда AST · строки 312–321

```
309 Захват лямбды — [bMustEncompassEntireElement, &Frustum, &SelectionSet, &ElementsToSelect]
313 Если (InElement.IsElementInConvexVolume(Frustum, bMustEncompassEntireElement))
315   Вызывает ElementsToSelect.Add( SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary) )
320 Возвращает true
```

<a id="sym-1032578"></a>

## UFrustumSelectInteraction::OnDragEnd::__anonaee6b6210302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 329 · function

```
UFrustumSelectInteraction::OnDragEnd::__anonaee6b6210302(const FTypedElementHandle& InHandle)
```

Лямбда AST · строки 329–334

```
328 Захват лямбды — [&SelectionSet, &ElementsToSelect]
330 Вызывает ElementsToSelect.Add( SelectionSet->GetSelectionElement(InHandle, ETypedElementSelectionMethod::Primary) )
333 Возвращает true
```

<a id="sym-1032579"></a>

## UFrustumSelectInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 409 · function

```
TArray<FEditorModeID> UFrustumSelectInteraction::GetUnsupportedModes() const
```

AST · строки 409–421

```
412 Объявляет — const FEditorModeID EM_ControlRig(TEXT("EditMode.ControlRig"));
414 Объявляет — const TArray<FEditorModeID> UnsupportedModes = { FBuiltinEditorModes::EM_Landscape, FBuiltinEditorModes::EM_Foliage, EM_ControlRig };
420 Возвращает UnsupportedModes
```

<a id="sym-1032580"></a>

## UFrustumSelectInteraction::IntersectsFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 423 · function

```
bool UFrustumSelectInteraction::IntersectsFrustum(const UModel & InModel,int32 NodeIndex,const FConvexVolume & InFrustum,bool bUseStrictSelection)
```

AST · строки 423–437

```
427 Объявляет — FBox NodeBB;
429 Вызывает InModel.GetNodeBoundingBox(InModel.Nodes[NodeIndex], NodeBB)
431 Объявляет — bool bFullyContained = false;
434 Объявляет — bool bIntersects = InFrustum.IntersectBox(NodeBB.GetCenter(), NodeBB.GetExtent(), bFullyContained);
436 Возвращает bIntersects && (!bUseStrictSelection || (bUseStrictSelection && bFullyContained))
```

<a id="sym-1032581"></a>

## UFrustumSelectInteraction::CalculateFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/FrustumSelectInteraction.cpp, строка 439 · function

```
void UFrustumSelectInteraction::CalculateFrustum(const FSceneView * InView,FConvexVolume & OutFrustum,bool bUseBoxFrustum) const
```

AST · строки 439–454

```
441 Если (!InView || !EditorViewportClientProxy)
443   Завершает вызов без значения
446 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
447 Если (!EditorViewportClient)
449   Завершает вызов без значения
452 Объявляет — UE::EditorDragTools::FViewportFrustum ViewportFrustum(*EditorViewportClient, *InView, Start, End, bUseBoxFrustum);
453 Вызывает ViewportFrustum.Calculate(OutFrustum)
```

<a id="sym-1032582"></a>

## UMarqueeSelectInteraction::UMarqueeSelectInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MarqueeSelectInteraction.cpp, строка 10 · function

```
UMarqueeSelectInteraction::UMarqueeSelectInteraction()
```

AST · строки 10–19

```
12 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackageAsObject(), UViewportClickDragBehavior::StaticClass(), *FString::Printf(TEXT("%s_Behavior"), *GetClass()->GetName()));
13 Объявляет — UViewportClickDragBehavior* ClickDragBehavior = NewObject<UViewportClickDragBehavior>(GetTransientPackageAsObject(), UniqueName);
14 Вызывает ClickDragBehavior->Initialize(this)
16 Записывает в ClickDragInputBehavior значение ClickDragBehavior
18 Вызывает RegisterInputBehavior(ClickDragBehavior)
```

<a id="sym-1032583"></a>

## UMarqueeSelectInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MarqueeSelectInteraction.cpp, строка 21 · function

```
void UMarqueeSelectInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 21–70

```
23 Если (!ensure(InRenderAPI) || !ensure(InCanvas))
25   Завершает вызов без значения
28 Если (!ShouldDraw(InRenderAPI->GetViewInteractionState()))
30   Завершает вызов без значения
33 Если (IsWindowSelection())
35   Объявляет — FCanvasBoxItem BoxItem( FVector2D(Start.X, Start.Y) / InCanvas->GetDPIScale(), FVector2D(End.X - Start.X, End.Y - Start.Y) / InCanvas->GetDPIScale() );
40   Вызывает BoxItem.SetColor(FLinearColor::White)
41   Вызывает InCanvas->DrawItem(BoxItem)
43 Иначе
45   Объявляет — FVector LocalStart = Start;
46   Объявляет — FVector LocalEnd = End;
49   Если (LocalStart.X > LocalEnd.X)
51     Вызывает Swap(LocalStart.X, LocalEnd.X)
54   Если (LocalStart.Y > LocalEnd.Y)
56     Вызывает Swap(LocalStart.Y, LocalEnd.Y)
59   Объявляет — FCanvasDashedBoxItem BoxItem( FVector2D(LocalStart.X, LocalStart.Y) / InCanvas->GetDPIScale(), FVector2D(LocalEnd.X - LocalStart.X, LocalEnd.Y - LocalStart.Y) / InCanvas->GetDPIScale() );
64   Записывает в BoxItem.DashLength значение 12.0f
65   Записывает в BoxItem.DashGap значение 6.0f
66   Вызывает BoxItem.SetColor(FLinearColor::White)
68   Вызывает InCanvas->DrawItem(BoxItem)
```

<a id="sym-1032584"></a>

## UMarqueeSelectInteraction::IsWindowSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MarqueeSelectInteraction.cpp, строка 72 · function

```
bool UMarqueeSelectInteraction::IsWindowSelection() const
```

AST · строки 72–87

```
74 Выбор ветви — switch (GetDefault<ULevelEditorViewportSettings>()->MarqueeSelectionMode)
76   Ветка EMarqueeSelectionMode::Crossing
77     Возвращает false
78   Ветка EMarqueeSelectionMode::Window
79     Возвращает true
80   Ветка EMarqueeSelectionMode::CrossLeft
81     Возвращает Start.X < End.X
82   Ветка EMarqueeSelectionMode::CrossRight
83     Возвращает Start.X > End.X
84   Ветка default
85     Возвращает false
```

<a id="sym-1032585"></a>

## UMeasureToolInteraction::UMeasureToolInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MeasureToolInteraction.cpp, строка 17 · function

```
UMeasureToolInteraction::UMeasureToolInteraction()
```

AST · строки 17–33

```
18 Инициализирует — : PixelStart() , PixelEnd()
21 Записывает в InteractionName значение UE::Editor::ViewportInteractions::Measure
23 Записывает в bUseSnapping значение true
24 Записывает в bConvertDelta значение false
26 Объявляет — UViewportClickDragBehavior* MouseBehavior = NewObject<UViewportClickDragBehavior>();
27 Вызывает MouseBehavior->Initialize(this)
28 Вызывает MouseBehavior->SetBindings({ UE::Editor::ViewportInteractions::FButtonBinding(EKeys::MiddleMouseButton).TriggersStart() })
32 Вызывает RegisterInputBehavior(MouseBehavior)
```

<a id="sym-1032586"></a>

## UMeasureToolInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MeasureToolInteraction.cpp, строка 35 · function

```
void UMeasureToolInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 35–104

```
37 Если (!ensure(InRenderAPI) || !ensure(InCanvas))
39   Завершает вызов без значения
42 Если (!ShouldDraw(InRenderAPI->GetViewInteractionState()))
44   Завершает вызов без значения
47 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
48 Если (!EditorViewportClient)
50   Завершает вызов без значения
53 Если (!EditorViewportClient->Viewport)
55   Завершает вызов без значения
58 Объявляет — const float OrthoUnitsPerPixel = EditorViewportClient->GetOrthoUnitsPerPixel(EditorViewportClient->Viewport);
59 Объявляет — const float Length = FMath::RoundToFloat(FVector2f{ PixelEnd - PixelStart }.Size() * OrthoUnitsPerPixel * EditorViewportClient->GetDPIScale());
62 Если (InCanvas && Length >= 1.0f)
64   Объявляет — const FLinearColor ToolColor = GetDefault<UEditorStyleSettings>()->ViewportToolOverlayColor;
65   Объявляет — FCanvasLineItem LineItem(PixelStart, PixelEnd);
66   Вызывает LineItem.SetColor(ToolColor)
67   Вызывает InCanvas->DrawItem(LineItem)
69   Объявляет — const FVector2D PixelMid = FVector2D(PixelStart + ((PixelEnd - PixelStart) / 2));
72   Объявляет — float Divisor = 1.0f;
73   Объявляет — int32 DecimalPlaces = 0;
74   Объявляет — const float OrderOfMagnitude = FMath::LogX(10.0f, OrthoUnitsPerPixel);
76   Выбор ветви — switch (GetDefault<ULevelEditorViewportSettings>()->MeasuringToolUnits)
78     Ветка MeasureUnits_Meters
79       Записывает в Divisor значение 100.0f
81       Записывает в DecimalPlaces значение FMath::Clamp(FMath::FloorToInt(1.5f - OrderOfMagnitude), 0, 1)
82       Выходит из ближайшего цикла или switch — break;
84     Ветка MeasureUnits_Kilometers
85       Записывает в Divisor значение 100000.0f
87       Записывает в DecimalPlaces значение FMath::Clamp(FMath::FloorToInt(4.5f - OrderOfMagnitude), 0, 2)
88       Выходит из ближайшего цикла или switch — break;
91   Объявляет — FNumberFormattingOptions Options;
92   Записывает в Options.UseGrouping значение false
93   Записывает в Options.MinimumFractionalDigits значение DecimalPlaces
94   Записывает в Options.MaximumFractionalDigits значение DecimalPlaces
96   Объявляет — const FText LengthStr = FText::AsNumber(Length / Divisor, &Options);
98   Объявляет — FCanvasTextItem TextItem( FVector2D(FMath::FloorToFloat(PixelMid.X), FMath::FloorToFloat(PixelMid.Y)), LengthStr, GEngine->GetSmallFont(), ToolColor );
101   Записывает в TextItem.bCentreX значение true
102   Вызывает InCanvas->DrawItem(TextItem)
```

<a id="sym-1032587"></a>

## UMeasureToolInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MeasureToolInteraction.cpp, строка 106 · function

```
FInputRayHit UMeasureToolInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 106–118

```
108 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
111   Если (EditorViewportClient->IsOrtho())
113     Возвращает FInputRayHit(TNumericLimits<float>::Max())
117 Возвращает FInputRayHit()
```

<a id="sym-1032588"></a>

## UMeasureToolInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MeasureToolInteraction.cpp, строка 120 · function

```
void UMeasureToolInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

AST · строки 120–153

```
122 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
124   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::Default)
127 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
128 Если (EditorViewportClient && EditorViewportClient->Viewport)
130   Вызывает OnActivateTool().Broadcast()
132   Записывает в bIsDragging значение true
134   Объявляет — FIntPoint MousePos;
135   Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
138   Записывает в Start значение FVector(MousePos.X, MousePos.Y, 0) / EditorViewportClient->GetDPIScale()
141   Если (bUseSnapping)
143     Объявляет — const float GridSize = GEditor->GetGridSize();
144     Объявляет — const FVector GridBase(GridSize, GridSize, GridSize);
145     Вызывает FSnappingUtils::SnapPointToGrid(Start, GridBase)
148   Записывает в End значение Start
150   Записывает в PixelStart значение GetSnappedPixelPos(FVector2D(InPressPos.ScreenPosition))
151   Записывает в PixelEnd значение PixelStart
```

<a id="sym-1032589"></a>

## UMeasureToolInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MeasureToolInteraction.cpp, строка 155 · function

```
void UMeasureToolInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 155–166

```
157 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
159   Если (EditorViewportClient->Viewport)
161     Объявляет — FIntPoint MousePos;
162     Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
163     Записывает в PixelEnd значение GetSnappedPixelPos(FVector2D(MousePos))
```

<a id="sym-1032590"></a>

## UMeasureToolInteraction::GetSnappedPixelPos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/MeasureToolInteraction.cpp, строка 168 · function

```
FVector2D UMeasureToolInteraction::GetSnappedPixelPos(FVector2D InPixelPos) const
```

AST · строки 168–200

```
170 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
171 Если (!EditorViewportClient)
173   Возвращает FVector2D::Zero()
176 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(EditorViewportClient->Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()) );
181 Объявляет — FSceneView* View = EditorViewportClient->CalcSceneView(&ViewFamily);
184 Объявляет — FVector2f PixelPosFloat{ InPixelPos };
185 Объявляет — FVector WorldPos = View->ScreenToWorld(View->PixelToScreen(PixelPosFloat.X, PixelPosFloat.Y, 0.5f));
188 Объявляет — const float GridSize = GEditor->GetGridSize();
189 Объявляет — const FVector GridBase(GridSize, GridSize, GridSize);
190 Вызывает FSnappingUtils::SnapPointToGrid(WorldPos, GridBase)
193 Вызывает View->WorldToPixel(WorldPos, InPixelPos)
197 Обновляет InPixelPos операцией /= с EditorViewportClient->GetDPIScale()
199 Возвращает InPixelPos
```

<a id="sym-1032591"></a>

## UViewportChangeInteraction::UViewportChangeInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 11 · function

```
UViewportChangeInteraction::UViewportChangeInteraction()
```

AST · строки 11–30

```
13 Объявляет — using namespace UE::Editor::ViewportInteractions;
15 Записывает в InteractionName значение UE::Editor::ViewportInteractions::ViewportChange
17 Записывает в ViewOptionOffset значение FVector2D::ZeroVector
18 Записывает в bConvertDelta значение false
20 Объявляет — UViewportClickDragBehavior* MouseBehavior = NewObject<UViewportClickDragBehavior>();
21 Вызывает MouseBehavior->Initialize(this)
22 Вызывает MouseBehavior->SetBindings({ FButtonBinding(EKeys::LeftControl).RequiredToContinue(false), FButtonBinding(EKeys::LeftAlt).RequiredToContinue(false), FButtonBinding(EKeys::MiddleMouseButton).TriggersStart() } )
29 Вызывает RegisterInputBehavior(MouseBehavior)
```

<a id="sym-1032592"></a>

## UViewportChangeInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 32 · function

```
void UViewportChangeInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 32–56

```
34 Если (!ensure(InRenderAPI) || !ensure(InCanvas))
36   Завершает вызов без значения
39 Если (!ShouldDraw(InRenderAPI->GetViewInteractionState()))
41   Завершает вызов без значения
44 Объявляет — FCanvasLineItem LineItem(Start, End);
45 Вызывает InCanvas->DrawItem(LineItem)
47 Объявляет — const FLinearColor ToolColor = GetDefault<UEditorStyleSettings>()->ViewportToolOverlayColor;
48 Объявляет — FCanvasTextItem TextItem( FVector2D(FMath::FloorToFloat(End.X), FMath::FloorToFloat(End.Y) + 20), GetDesiredViewportTypeText(), GEngine->GetMediumFont(), ToolColor );
54 Записывает в TextItem.bCentreX значение true
55 Вызывает InCanvas->DrawItem(TextItem)
```

<a id="sym-1032593"></a>

## UViewportChangeInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 58 · function

```
FInputRayHit UViewportChangeInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 58–61

```
60 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-1032594"></a>

## UViewportChangeInteraction::OnBeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 63 · function

```
void UViewportChangeInteraction::OnBeginCapture(const FInputDeviceRay & InClickPressPos)
```

AST · строки 63–69

```
65 Если (UViewportInteractionsBehaviorSource* Source = GetViewportInteractionsBehaviorSource())
67   Вызывает Source->SetMouseCursorOverride(EMouseCursor::Default)
```

<a id="sym-1032595"></a>

## UViewportChangeInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 71 · function

```
void UViewportChangeInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

AST · строки 71–86

```
73 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
74 Если (EditorViewportClient && EditorViewportClient->Viewport)
76   Вызывает OnActivateTool().Broadcast()
78   Записывает в bIsDragging значение true
80   Объявляет — FIntPoint MousePos;
81   Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
84   Записывает в End значение Start = FVector(MousePos.X, MousePos.Y, 0) / EditorViewportClient->GetDPIScale()
```

<a id="sym-1032596"></a>

## UViewportChangeInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 88 · function

```
void UViewportChangeInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 88–101

```
90 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
92   Объявляет — FIntPoint MousePos;
93   Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
96   Записывает в End значение FVector(MousePos) / EditorViewportClient->GetDPIScale()
98   Записывает в ViewOptionOffset.X значение End.X - Start.X
99   Записывает в ViewOptionOffset.Y значение End.Y - Start.Y
```

<a id="sym-1032597"></a>

## UViewportChangeInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 103 · function

```
void UViewportChangeInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

AST · строки 103–111

```
105 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
107   Вызывает EditorViewportClient->SetViewportType(GetDesiredViewportType())
110 Вызывает UDragToolInteraction::OnDragEnd(InReleasePos)
```

<a id="sym-1032598"></a>

## UViewportChangeInteraction::GetDesiredViewportType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 113 · function

```
ELevelViewportType UViewportChangeInteraction::GetDesiredViewportType() const
```

AST · строки 113–178

```
115 Объявляет — ELevelViewportType ViewOption = LVT_Perspective;
117 Если (ViewOptionOffset.Y == 0)
119   Если (ViewOptionOffset.X == 0)
121     Записывает в ViewOption значение LVT_Perspective
123   Иначе
123     Если (ViewOptionOffset.X > 0)
125       Записывает в ViewOption значение LVT_OrthoRight
127     Иначе
129       Записывает в ViewOption значение LVT_OrthoLeft
132 Иначе
134   Объявляет — double OffsetRatio = ViewOptionOffset.X / ViewOptionOffset.Y;
135   Объявляет — double DragAngle = FMath::RadiansToDegrees(FMath::Atan(OffsetRatio));
137   Если (ViewOptionOffset.Y >= 0)
139     Если (DragAngle >= -15.f && DragAngle <= 15.f)
141       Записывает в ViewOption значение LVT_OrthoBottom
143     Иначе
143       Если (DragAngle > 75.f)
145         Записывает в ViewOption значение LVT_OrthoRight
147       Иначе
147         Если (DragAngle < -75.f)
149           Записывает в ViewOption значение LVT_OrthoLeft
152   Иначе
154     Если (DragAngle >= -15.f && DragAngle < 15.f)
156       Записывает в ViewOption значение LVT_OrthoTop
158     Иначе
158       Если (DragAngle >= 15.f && DragAngle < 75.f)
160         Записывает в ViewOption значение LVT_OrthoFront
162       Иначе
162         Если (DragAngle >= -75.f && DragAngle < -15.f)
164           Записывает в ViewOption значение LVT_OrthoBack
166         Иначе
166           Если (DragAngle >= 75.f)
168             Записывает в ViewOption значение LVT_OrthoLeft
170           Иначе
170             Если (DragAngle <= -75.f)
172               Записывает в ViewOption значение LVT_OrthoRight
177 Возвращает ViewOption
```

<a id="sym-1032599"></a>

## UViewportChangeInteraction::GetDesiredViewportTypeText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorDragTools/ViewportChangeInteraction.cpp, строка 180 · function

```
FText UViewportChangeInteraction::GetDesiredViewportTypeText() const
```

AST · строки 180–204

```
182 Выбор ветви — switch (GetDesiredViewportType())
184   Ветка LVT_Perspective
185     Возвращает FText::FromString("Perspective")
186   Ветка LVT_OrthoFreelook
187     Возвращает FText::FromString("Free Look")
188   Ветка LVT_OrthoTop
189     Возвращает FText::FromString("Top")
190   Ветка LVT_OrthoLeft
191     Возвращает FText::FromString("Left")
192   Ветка LVT_OrthoFront
193     Возвращает FText::FromString("Front")
194   Ветка LVT_OrthoBack
195     Возвращает FText::FromString("Back")
196   Ветка LVT_OrthoBottom
197     Возвращает FText::FromString("Bottom")
198   Ветка LVT_OrthoRight
199     Возвращает FText::FromString("Right")
200   Ветка default
200     Операция — ;
203 Возвращает FText()
```

<a id="sym-1032600"></a>

## UGizmoDebugBase::UGizmoDebugBase

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 9 · function

```
UGizmoDebugBase::UGizmoDebugBase()
```

AST · строки 9–18

```
11 Записывает в Material значение static_cast<UMaterialInterface*>(StaticLoadObject( UMaterialInterface::StaticClass(), nullptr, TEXT("/Engine/EditorMaterials/WidgetVertexColorMaterial.WidgetVertexColorMaterial"), nullptr, LOAD_None, nullptr))
```

<a id="sym-1032601"></a>

## UGizmoDebugBase::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 20 · function

```
void UGizmoDebugBase::Draw(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 20–24

```
23 Пустое тело функции.
```

<a id="sym-1032602"></a>

## UGizmoDebugBase::DrawCanvas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 26 · function

```
void UGizmoDebugBase::DrawCanvas(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 26–30

```
29 Пустое тело функции.
```

<a id="sym-1032603"></a>

## UGizmoElementDebugBase::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 32 · function

```
bool UGizmoElementDebugBase::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 32–42

```
34 Если (!ensure(InElement) || !ensure(InRenderAPI))
37   Возвращает false
40 Объявляет — constexpr FGizmoElementAccessor Accessor;
41 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementBase*>(InElement), InRenderAPI, InLocalCenter, InOutRenderState)
```

<a id="sym-1032604"></a>

## UGizmoElementDebugBase::GetElementColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 44 · function

```
FLinearColor UGizmoElementDebugBase::GetElementColor(const UGizmoElementBase * InElement) const
```

AST · строки 44–72

```
46 Если (!ensure(InElement))
48   Возвращает FLinearColor::White
51 Выбор ветви — switch (InElement->GetElementInteractionState())
53   Ветка EGizmoElementInteractionState::None
54     Возвращает InElement->GetVertexColor()
56   Ветка EGizmoElementInteractionState::Hovering
57     Возвращает InElement->GetHoverVertexColor()
59   Ветка EGizmoElementInteractionState::Interacting
60     Возвращает InElement->GetInteractVertexColor()
62   Ветка EGizmoElementInteractionState::Selected
63     Возвращает InElement->GetSelectVertexColor()
65   Ветка EGizmoElementInteractionState::Subdued
66     Возвращает InElement->GetSubdueVertexColor()
68   Ветка EGizmoElementInteractionState::Max
69   Ветка default
70     Возвращает FLinearColor::White
```

<a id="sym-1032605"></a>

## UGizmoDebugBase::GetMaterial

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 74 · function

```
TObjectPtr<const UMaterialInterface> UGizmoDebugBase::GetMaterial() const
```

AST · строки 74–77

```
76 Возвращает Material
```

<a id="sym-1032606"></a>

## UGizmoElementDebugBase::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 79 · function

```
void UGizmoElementDebugBase::Draw(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 79–90

```
83 Объявляет — const UGizmoElementBase* Element = UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmoElement<UGizmoElementBase>(InObject);
84 Если (!ensure(Element))
86   Завершает вызов без значения
89 Вызывает DrawElement(Element, InDebugProvider, InRenderAPI, InRenderState, InSettings)
```

<a id="sym-1032607"></a>

## UGizmoElementDebugBase::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 92 · function

```
void UGizmoElementDebugBase::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 92–103

```
96 Объявляет — const UGizmoElementBase* Element = UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmoElement<UGizmoElementBase>(InObject);
97 Если (!ensure(Element))
99   Завершает вызов без значения
102 Вызывает DrawElementHitGeometry(Element, InDebugProvider, InRenderAPI, InRenderState, InColor)
```

<a id="sym-1032608"></a>

## UGizmoElementDebugBase::DrawElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 105 · function

```
void UGizmoElementDebugBase::DrawElement(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 105–109

```
108 Пустое тело функции.
```

<a id="sym-1032609"></a>

## UGizmoElementGroupDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 111 · function

```
TSubclassOf<UObject> UGizmoElementGroupDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementGroupBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает UGizmoElementGroupBase::StaticClass()
```

<a id="sym-1032610"></a>

## UGizmoElementGroupDebug::DrawElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 116 · function

```
void UGizmoElementGroupDebug::DrawElement(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 116–145

```
120 Если (!ensure(InElement) || !ensure(InDebugProvider) || !ensure(InRenderAPI))
124   Завершает вызов без значения
127 Объявляет — const UGizmoElementGroupBase* GroupElement = Cast<UGizmoElementGroupBase>(InElement);
128 Если (!ensure(GroupElement))
130   Завершает вызов без значения
133 Объявляет — UGizmoElementBase::FRenderTraversalState CurrentRenderState(InRenderState);
134 Если (UpdateRenderState(GroupElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState))
136   Объявляет — constexpr FGizmoElementAccessor Accessor;
137   Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : Accessor.GetSubElements(*GroupElement))
139     Если (Element && Element->GetEnabled() && Element->GetHittableState())
141       Вызывает InDebugProvider->Draw(FGizmoDebugObjectVariant(TInPlaceType<const UGizmoElementBase*>(), Element), InRenderAPI, CurrentRenderState, InSettings)
```

<a id="sym-1032611"></a>

## UGizmoElementGroupDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 147 · function

```
void UGizmoElementGroupDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 147–174

```
149 Если (!ensure(InElement) || !ensure(InDebugProvider) || !ensure(InRenderAPI))
153   Завершает вызов без значения
156 Объявляет — const UGizmoElementGroupBase* GroupElement = Cast<UGizmoElementGroupBase>(InElement);
157 Если (!ensure(GroupElement))
159   Завершает вызов без значения
162 Объявляет — UGizmoElementBase::FRenderTraversalState CurrentRenderState(InRenderState);
163 Если (UpdateRenderState(GroupElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState))
165   Объявляет — constexpr FGizmoElementAccessor Accessor;
166   Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : Accessor.GetSubElements(*GroupElement))
168     Если (Element && Element->GetEnabled() && Element->GetHittableState())
170       Вызывает InDebugProvider->DrawHitGeometry(FGizmoDebugObjectVariant(TInPlaceType<const UGizmoElementBase*>(), Element), InRenderAPI, CurrentRenderState, InColor)
```

<a id="sym-1032612"></a>

## UGizmoElementGroupDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 176 · function

```
bool UGizmoElementGroupDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 176–201

```
178 Объявляет — const UGizmoElementGroupBase* GroupElement = Cast<UGizmoElementGroupBase>(InElement);
179 Если (!ensure(GroupElement))
181   Возвращает false
184 Объявляет — constexpr FGizmoElementAccessor Accessor;
185 Объявляет — const bool bResult = Accessor.UpdateRenderState(*const_cast<UGizmoElementGroupBase*>(GroupElement), InRenderAPI, InLocalCenter, InOutRenderState);
188 Объявляет — auto ScaleTransform = [](double PixelToWorldScale, bool bConstantScale, FTransform& InOutLocalToWorldTransform) { double Scale = InOutLocalToWorldTransform.GetScale3D().X; if (bConstantScale) { Scale *= PixelToWorldScale; } InOutLocalToWorldTransform.SetScale3D(FVector(Scale, Scale, Scale)); };
198 Вызывает ScaleTransform(InOutRenderState.PixelToWorldScale, GroupElement->GetConstantScale(), InOutRenderState.LocalToWorldTransform)
200 Возвращает bResult
```

<a id="sym-1032613"></a>

## UGizmoElementGroupDebug::UpdateRenderState::__anon27f4e7930102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.cpp, строка 189 · function

```
UGizmoElementGroupDebug::UpdateRenderState::__anon27f4e7930102(double PixelToWorldScale, bool bConstantScale, FTransform& InOutLocalToWorldTransform)
```

Лямбда AST · строки 189–196

```
188 Захват лямбды — []
190 Объявляет — double Scale = InOutLocalToWorldTransform.GetScale3D().X;
191 Если (bConstantScale)
193   Обновляет Scale операцией *= с PixelToWorldScale
195 Вызывает InOutLocalToWorldTransform.SetScale3D(FVector(Scale, Scale, Scale))
```

<a id="sym-1032614"></a>

## UE::Editor::InteractiveToolsFramework::Private::GetVariantAs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 33 · function

```
const DerivedType * UE::Editor::InteractiveToolsFramework::Private::GetVariantAs(const FGizmoDebugObjectVariant & InObject)
```

AST · строки 33–53

```
35 Операция — using DecayedStoredType = std::decay_t<StoredType>;
36 Операция — using DecayedDerivedType = std::decay_t<DerivedType>;
38 Объявляет — auto StoredValue = InObject.TryGet<const DecayedStoredType*>();
39 Если (!StoredValue || !*StoredValue)
41   Вызывает UE_LOGF(LogTemp, Error, "GizmoDebugObjectVariant is not a %ls", *DecayedStoredType::StaticClass()->GetName())
42   Возвращает nullptr
45 Объявляет — auto TypedValue = Cast<DecayedDerivedType>(*StoredValue);
46 Если (!TypedValue)
48   Вызывает UE_LOGF(LogTemp, Error, "GizmoDebugObjectVariant is not a %ls", *DecayedDerivedType::StaticClass()->GetName())
49   Возвращает nullptr
52 Возвращает TypedValue
```

<a id="sym-1032615"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmoElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 60 · function

```
const GizmoElementType * UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmoElement(const FGizmoDebugObjectVariant & InObject)
```

AST · строки 60–63

```
62 Возвращает Private::GetVariantAs<UGizmoElementBase, GizmoElementType>(InObject)
```

<a id="sym-1032616"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 67 · function

```
const GizmoType * UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmo(const FGizmoDebugObjectVariant & InObject)
```

AST · строки 67–70

```
69 Возвращает Private::GetVariantAs<UInteractiveGizmo, GizmoType>(InObject)
```

<a id="sym-1032617"></a>

## UGizmoDebugBase::UGizmoDebugBase

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 83 · prototype

```
UGizmoDebugBase::UGizmoDebugBase()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032600)

<a id="sym-1032618"></a>

## UGizmoDebugBase::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 86 · prototype

```
TSubclassOf<UObject> UGizmoDebugBase::GetSupportedClass() const
```

Явное объявление · строки 86–86

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1032619"></a>

## UGizmoDebugBase::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 89 · prototype

```
void UGizmoDebugBase::Draw(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032601)

Комментарий исходника

```
General Draw functionality. Override specialized functions where present (ie. DrawHitGeometry).
```

<a id="sym-1032620"></a>

## UGizmoDebugBase::DrawCanvas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 92 · prototype

```
void UGizmoDebugBase::DrawCanvas(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032602)

Комментарий исходника

```
General Draw functionality. Override specialized functions where present (ie. DrawHitGeometry).
```

<a id="sym-1032621"></a>

## UGizmoDebugBase::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 95 · prototype

```
void UGizmoDebugBase::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

Явное объявление · строки 95–95

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1032622"></a>

## UGizmoDebugBase::GetMaterial

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 99 · prototype

```
TObjectPtr<const UMaterialInterface> UGizmoDebugBase::GetMaterial() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032605)

Комментарий исходника

```
Returns the translucent material used for debug geometry rendering.
```

<a id="sym-1032623"></a>

## UGizmoElementDebugBase::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 115 · prototype

```
void UGizmoElementDebugBase::Draw(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032606)

Комментарий исходника

```
General Draw functionality. Iterates element-specific debug drawing for this gizmo element.
```

<a id="sym-1032624"></a>

## UGizmoElementDebugBase::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 118 · prototype

```
void UGizmoElementDebugBase::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032607)

Комментарий исходника

```
Draws hit-testing geometry for this gizmo element.
```

<a id="sym-1032625"></a>

## UGizmoElementDebugBase::DrawElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 122 · prototype

```
void UGizmoElementDebugBase::DrawElement(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032608)

Комментарий исходника

```
Draws debug visualization for a single gizmo element.
```

<a id="sym-1032626"></a>

## UGizmoElementDebugBase::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 125 · prototype

```
void UGizmoElementDebugBase::DrawElementHitGeometry(const UGizmoElementBase * InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

Явное объявление · строки 125–125

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1032627"></a>

## UGizmoElementDebugBase::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 128 · prototype

```
bool UGizmoElementDebugBase::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032603)

Комментарий исходника

```
Updates the render traversal state for the given element, applying its local transform. Returns true if the element should be rendered.
```

<a id="sym-1032628"></a>

## UGizmoElementDebugBase::GetElementColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 131 · prototype

```
FLinearColor UGizmoElementDebugBase::GetElementColor(const UGizmoElementBase * InElement) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032604)

Комментарий исходника

```
Returns the color for the element, based on its current state.
```

<a id="sym-1032629"></a>

## UGizmoElementGroupDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 143 · prototype

```
TSubclassOf<UObject> UGizmoElementGroupDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032609)

Комментарий исходника

```
Returns UGizmoElementGroupBase as the supported class for this debug visualizer.
```

<a id="sym-1032630"></a>

## UGizmoElementGroupDebug::DrawElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 147 · prototype

```
void UGizmoElementGroupDebug::DrawElement(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032610)

Комментарий исходника

```
Draws debug visualization for a single gizmo element. Iterates child elements and delegates to their debug objects.
```

<a id="sym-1032631"></a>

## UGizmoElementGroupDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 150 · prototype

```
void UGizmoElementGroupDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032611)

Комментарий исходника

```
Draws hit-testing geometry for a single gizmo element. Iterates child elements and delegates to their debug objects.
```

<a id="sym-1032632"></a>

## UGizmoElementGroupDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugBase.h, строка 153 · prototype

```
bool UGizmoElementGroupDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032612)

Комментарий исходника

```
Updates the render traversal state for the given group element. Applies group-level transform before child rendering.
```

<a id="sym-1032633"></a>

## UGizmoDebugProvider::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 9 · function

```
void UGizmoDebugProvider::Setup()
```

AST · строки 9–28

```
11 Перебор — for (const UClass* const Class : TObjectRange<UClass>())
13   Если (!Class->IsChildOf(UGizmoDebugBase::StaticClass()) || Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
16     Переходит к следующей итерации — continue;
19   Если (const UGizmoDebugBase* DebugObject = Class->GetDefaultObject<UGizmoDebugBase>())
21     Объявляет — const TSubclassOf<UObject> SupportedClassForDebugObject = DebugObject->GetSupportedClass();
22     Если (ensure(SupportedClassForDebugObject))
24       Вызывает DebugObjects.Emplace(SupportedClassForDebugObject, DebugObject)
```

<a id="sym-1032634"></a>

## UGizmoDebugProvider::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 30 · function

```
void UGizmoDebugProvider::Draw(const FGizmoDebugObjectVariant & InObject,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 30–42

```
32 Объявляет — TObjectPtr<const UGizmoDebugBase> DebugObject;
33 Если (GetDebugObjectFor(InObject, DebugObject))
35   Вызывает DebugObject->Draw(InObject, this, InRenderAPI, InRenderState, InSettings)
38 Если (InSettings.bDrawHitTarget)
40   Вызывает DrawHitGeometry(InObject, InRenderAPI, InRenderState)
```

<a id="sym-1032635"></a>

## UGizmoDebugProvider::DrawCanvas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 44 · function

```
void UGizmoDebugProvider::DrawCanvas(const FGizmoDebugObjectVariant & InObject,FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 44–53

```
48 Объявляет — TObjectPtr<const UGizmoDebugBase> DebugObject;
49 Если (GetDebugObjectFor(InObject, DebugObject))
51   Вызывает DebugObject->DrawCanvas(InObject, this, InCanvas, InRenderAPI, InRenderState, InSettings)
```

<a id="sym-1032636"></a>

## UGizmoDebugProvider::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 55 · function

```
void UGizmoDebugProvider::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 55–64

```
57 Объявляет — TObjectPtr<const UGizmoDebugBase> DebugObject;
58 Если (GetDebugObjectFor(InObject, DebugObject))
60   Объявляет — FLinearColor Color = FLinearColor::White;
61   Записывает в Color.A значение HitGeometryOpacity
62   Вызывает DebugObject->DrawHitGeometry(InObject, this, InRenderAPI, InRenderState, Color)
```

<a id="sym-1032637"></a>

## UGizmoDebugProvider::GetDebugObjectSuperClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 66 · function

```
TSubclassOf<UObject> UGizmoDebugProvider::GetDebugObjectSuperClass(const FGizmoDebugObjectVariant & InObject) const
```

AST · строки 66–78

```
68 Если (InObject.IsType<const UGizmoElementBase*>())
70   Возвращает UGizmoElementBase::StaticClass()
72 Иначе
72   Если (InObject.IsType<const UInteractiveGizmo*>())
74     Возвращает UInteractiveGizmo::StaticClass()
77 Возвращает nullptr
```

<a id="sym-1032638"></a>

## UGizmoDebugProvider::GetDebugObjectClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 80 · function

```
TSubclassOf<UObject> UGizmoDebugProvider::GetDebugObjectClass(const FGizmoDebugObjectVariant & InObject) const
```

AST · строки 80–100

```
82 Если (InObject.IsType<const UGizmoElementBase*>())
84   Если (const UGizmoElementBase* const* GizmoElement = InObject.TryGet<const UGizmoElementBase*>(); GizmoElement && *GizmoElement)
87     Возвращает (*GizmoElement)->GetClass()
90 Иначе
90   Если (InObject.IsType<const UInteractiveGizmo*>())
92     Если (const UInteractiveGizmo* const* Gizmo = InObject.TryGet<const UInteractiveGizmo*>(); Gizmo && *Gizmo)
95       Возвращает (*Gizmo)->GetClass()
99 Возвращает nullptr
```

<a id="sym-1032639"></a>

## UGizmoDebugProvider::GetDebugObjectFor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.cpp, строка 102 · function

```
bool UGizmoDebugProvider::GetDebugObjectFor(const FGizmoDebugObjectVariant & InObject,TObjectPtr<const UGizmoDebugBase> & OutDebugObject) const
```

AST · строки 102–167

```
104 Объявляет — UClass* ObjectClass = GetDebugObjectClass(InObject);
105 Если (!ensure(ObjectClass))
107   Возвращает false
110 Если (const TObjectPtr<const UGizmoDebugBase>* FoundDebugObject = DebugObjects.Find(ObjectClass))
112   Записывает в OutDebugObject значение *FoundDebugObject
113   Возвращает true
116 Объявляет — TArray<TObjectPtr<const UGizmoDebugBase>> CandidateDebugObjects;
117 Вызывает CandidateDebugObjects.Reserve(DebugObjects.Num())
120 Перебор — for (const TPair<TSubclassOf<UObject>, TObjectPtr<const UGizmoDebugBase>>& DebugObjectPair : DebugObjects)
122   Если (ObjectClass->IsChildOf(DebugObjectPair.Key))
124     Вызывает CandidateDebugObjects.Emplace(DebugObjectPair.Value)
128 Если (CandidateDebugObjects.IsEmpty())
130   Возвращает false
133 Объявляет — const UClass* SuperClass = GetDebugObjectSuperClass(InObject);
134 Если (!ensure(SuperClass))
136   Возвращает false
140 Объявляет — TObjectPtr<const UGizmoDebugBase> BestCandidate = nullptr;
141 Объявляет — const UClass* ParentClass = ObjectClass->GetSuperClass();
142 Цикл с условием — while (BestCandidate == nullptr && ParentClass && ParentClass->IsChildOf(SuperClass))
144   Перебор — for (const TObjectPtr<const UGizmoDebugBase>& CandidateDebugObject : CandidateDebugObjects)
146     Если (CandidateDebugObject->GetSupportedClass() == ParentClass)
148       Записывает в BestCandidate значение CandidateDebugObject
149       Выходит из ближайшего цикла или switch — break;
153   Записывает в ParentClass значение ParentClass->GetSuperClass()
156 Если (ParentClass && BestCandidate)
158   Вызывает UE_LOGF(LogTemp, Warning, "No debug object found for Class %ls, using %ls instead", *ObjectClass->GetName(), *BestCandidate->GetClass()->GetName())
160   Вызывает DebugObjects.Emplace(ObjectClass, BestCandidate)
161   Записывает в OutDebugObject значение BestCandidate
163   Возвращает true
166 Возвращает false
```

<a id="sym-1032640"></a>

## UGizmoDebugProvider::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 28 · prototype

```
void UGizmoDebugProvider::Setup()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032633)

Комментарий исходника

```
Discovers and registers all available UGizmoDebugBase subclasses. Must be called before any Draw methods.
```

<a id="sym-1032641"></a>

## UGizmoDebugProvider::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 31 · prototype

```
void UGizmoDebugProvider::Draw(const FGizmoDebugObjectVariant & InObject,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032634)

Комментарий исходника

```
Draws debug visualizations for the given gizmo object using the appropriate registered debug handler.
```

<a id="sym-1032642"></a>

## UGizmoDebugProvider::DrawCanvas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 34 · prototype

```
void UGizmoDebugProvider::DrawCanvas(const FGizmoDebugObjectVariant & InObject,FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032635)

Комментарий исходника

```
Draws canvas-based (2D) debug visualizations for the given gizmo object.
```

<a id="sym-1032643"></a>

## UGizmoDebugProvider::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 37 · prototype

```
void UGizmoDebugProvider::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032636)

Комментарий исходника

```
Draws hit-testing geometry visualization for the given gizmo object.
```

<a id="sym-1032644"></a>

## UGizmoDebugProvider::GetDebugObjectSuperClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 41 · prototype

```
TSubclassOf<UObject> UGizmoDebugProvider::GetDebugObjectSuperClass(const FGizmoDebugObjectVariant & InObject) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032637)

Комментарий исходника

```
Returns the base UObject class stored in the variant (UGizmoElementBase or UInteractiveGizmo).
```

<a id="sym-1032645"></a>

## UGizmoDebugProvider::GetDebugObjectClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 44 · prototype

```
TSubclassOf<UObject> UGizmoDebugProvider::GetDebugObjectClass(const FGizmoDebugObjectVariant & InObject) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032638)

Комментарий исходника

```
Returns the actual UObject class of the object stored in the variant.
```

<a id="sym-1032646"></a>

## UGizmoDebugProvider::GetDebugObjectFor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoDebugProvider.h, строка 47 · prototype

```
bool UGizmoDebugProvider::GetDebugObjectFor(const FGizmoDebugObjectVariant & InObject,TObjectPtr<const UGizmoDebugBase> & OutDebugObject) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032639)

Комментарий исходника

```
Looks up or creates the appropriate debug handler for the given variant. Returns true if found.
```

<a id="sym-1032647"></a>

## UGizmoElementArrowDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowDebug.cpp, строка 7 · function

```
TSubclassOf<UObject> UGizmoElementArrowDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementArrow::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает UGizmoElementArrow::StaticClass()
```

<a id="sym-1032648"></a>

## UGizmoElementArrowDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowDebug.cpp, строка 12 · function

```
void UGizmoElementArrowDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 12–41

```
14 Если (!ensure(InRenderAPI) || !ensure(InElement))
17   Завершает вызов без значения
20 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
22   Завершает вызов без значения
25 Объявляет — const UGizmoElementArrow* ArrowElement = Cast<UGizmoElementArrow>(InElement);
26 Если (!ensure(ArrowElement))
28   Завершает вызов без значения
31 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
32 Если (!ensure(Mtl))
34   Завершает вызов без значения
37 Объявляет — UGizmoElementBase::FRenderTraversalState CurrentRenderState(InRenderState);
38 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
40 Вызывает Super::DrawElementHitGeometry(InElement, InDebugProvider, InRenderAPI, CurrentRenderState, InColor)
```

<a id="sym-1032649"></a>

## UGizmoElementArrowDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowDebug.cpp, строка 43 · function

```
bool UGizmoElementArrowDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 43–54

```
45 Объявляет — const UGizmoElementArrow* ArrowElement = Cast<UGizmoElementArrow>(InElement);
46 Если (!ensure(ArrowElement))
48   Возвращает false
51 Объявляет — const FVector LocalCenter = ArrowElement->GetBase();
53 Возвращает Super::UpdateRenderState(ArrowElement, InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032650"></a>

## UGizmoElementArrowDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowDebug.h, строка 26 · prototype

```
TSubclassOf<UObject> UGizmoElementArrowDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032647)

<a id="sym-1032651"></a>

## UGizmoElementArrowDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowDebug.h, строка 29 · prototype

```
void UGizmoElementArrowDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032648)

<a id="sym-1032652"></a>

## UGizmoElementArrowDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowDebug.h, строка 30 · prototype

```
bool UGizmoElementArrowDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032649)

<a id="sym-1032653"></a>

## UGizmoElementArrowHeadDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowHeadDebug.cpp, строка 7 · function

```
TSubclassOf<UObject> UGizmoElementArrowHeadDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementArrowHead::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает UGizmoElementArrowHead::StaticClass()
```

<a id="sym-1032654"></a>

## UGizmoElementArrowHeadDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowHeadDebug.cpp, строка 12 · function

```
void UGizmoElementArrowHeadDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 12–41

```
14 Если (!ensure(InRenderAPI) || !ensure(InElement))
17   Завершает вызов без значения
20 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
22   Завершает вызов без значения
25 Объявляет — const UGizmoElementArrowHead* ArrowHeadElement = Cast<UGizmoElementArrowHead>(InElement);
26 Если (!ensure(ArrowHeadElement))
28   Завершает вызов без значения
31 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
32 Если (!ensure(Mtl))
34   Завершает вызов без значения
37 Объявляет — UGizmoElementBase::FRenderTraversalState CurrentRenderState(InRenderState);
38 Вызывает UpdateRenderState(ArrowHeadElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
40 Вызывает Super::DrawElementHitGeometry(InElement, InDebugProvider, InRenderAPI, CurrentRenderState, InColor)
```

<a id="sym-1032655"></a>

## UGizmoElementArrowHeadDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowHeadDebug.cpp, строка 43 · function

```
bool UGizmoElementArrowHeadDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 43–53

```
45 Объявляет — const UGizmoElementArrowHead* ArrowHeadElement = Cast<UGizmoElementArrowHead>(InElement);
46 Если (!ensure(ArrowHeadElement))
48   Возвращает false
51 Объявляет — const FVector LocalCenter = ArrowHeadElement->GetCenter();
52 Возвращает Super::UpdateRenderState(InElement, InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032656"></a>

## UGizmoElementArrowHeadDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowHeadDebug.h, строка 26 · prototype

```
TSubclassOf<UObject> UGizmoElementArrowHeadDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032653)

<a id="sym-1032657"></a>

## UGizmoElementArrowHeadDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowHeadDebug.h, строка 27 · prototype

```
void UGizmoElementArrowHeadDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032654)

<a id="sym-1032658"></a>

## UGizmoElementArrowHeadDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementArrowHeadDebug.h, строка 28 · prototype

```
bool UGizmoElementArrowHeadDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032655)

<a id="sym-1032659"></a>

## UGizmoElementBoxDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementBoxDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementBoxDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementBox::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementBox::StaticClass()
```

<a id="sym-1032660"></a>

## UGizmoElementBoxDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementBoxDebug.cpp, строка 15 · function

```
void UGizmoElementBoxDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–73

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement))
20   Завершает вызов без значения
23 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
25   Завершает вызов без значения
28 Объявляет — const UGizmoElementBox* BoxElement = Cast<UGizmoElementBox>(InElement);
29 Если (!ensure(BoxElement))
31   Завершает вызов без значения
34 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
35 Если (!ensure(Mtl))
37   Завершает вызов без значения
40 Объявляет — UGizmoElementBase:: FRenderTraversalState CurrentRenderState(InRenderState);
41 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
43 Объявляет — const float PixelHitDistanceThreshold = BoxElement->GetPixelHitDistanceThreshold();
44 Объявляет — const FVector YAxis = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(BoxElement->GetSideDirection());
45 Объявляет — const FVector ZAxis = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(BoxElement->GetUpDirection());
46 Объявляет — const FVector XAxis = FVector::CrossProduct(YAxis, ZAxis);
47 Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
48 Объявляет — const double Scale = CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
49 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * PixelHitDistanceThreshold;
50 Объявляет — const FVector WorldExtent = BoxElement->GetDimensions() * Scale * 0.5 + FVector(PixelHitThresholdAdjust);
52 Объявляет — FQuat LocalRotation = FRotationMatrix::MakeFromYZ(BoxElement->GetSideDirection(), BoxElement->GetUpDirection()).ToQuat();
53 Объявляет — FTransform RenderLocalToWorldTransform = FTransform(LocalRotation) * CurrentRenderState.LocalToWorldTransform;
55 Объявляет — const FLinearColor Color = GetElementColor(BoxElement).CopyWithNewOpacity(InColor.A);
57 Объявляет — const FBox Box(-WorldExtent, WorldExtent);
59 Вызывает DrawWireBox( InRenderAPI->GetPrimitiveDrawInterface(), RenderLocalToWorldTransform.ToMatrixNoScale(), Box, Color, SDPG_Foreground, 0)
```

<a id="sym-1032661"></a>

## UGizmoElementBoxDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementBoxDebug.cpp, строка 75 · function

```
bool UGizmoElementBoxDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 75–87

```
77 Объявляет — const UGizmoElementBox* BoxElement = Cast<UGizmoElementBox>(InElement);
78 Если (!ensure(BoxElement))
80   Возвращает false
83 Объявляет — const FVector LocalCenter = BoxElement->GetCenter();
85 Объявляет — constexpr FGizmoElementAccessor Accessor;
86 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementBox*>(BoxElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032662"></a>

## UGizmoElementBoxDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementBoxDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementBoxDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032659)

<a id="sym-1032663"></a>

## UGizmoElementBoxDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementBoxDebug.h, строка 25 · prototype

```
void UGizmoElementBoxDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032660)

<a id="sym-1032664"></a>

## UGizmoElementBoxDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementBoxDebug.h, строка 26 · prototype

```
bool UGizmoElementBoxDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032661)

<a id="sym-1032665"></a>

## UGizmoElementCircleDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCircleDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementCircleDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementCircle::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementCircle::StaticClass()
```

<a id="sym-1032666"></a>

## UGizmoElementCircleDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCircleDebug.cpp, строка 15 · function

```
void UGizmoElementCircleDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–95

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement))
20   Завершает вызов без значения
23 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
25   Завершает вызов без значения
28 Объявляет — const UGizmoElementCircle* CircleElement = Cast<UGizmoElementCircle>(InElement);
29 Если (!ensure(CircleElement))
31   Завершает вызов без значения
34 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
35 Если (!ensure(Mtl))
37   Завершает вызов без значения
40 Объявляет — UGizmoElementBase:: FRenderTraversalState CurrentRenderState(InRenderState);
41 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
43 Объявляет — const float PixelHitDistanceThreshold = CircleElement->GetPixelHitDistanceThreshold();
44 Объявляет — const double Radius = CircleElement->GetRadius();
45 Объявляет — const FVector Axis0 = CircleElement->GetAxisBitangent();
46 Объявляет — const FVector Axis1 = CircleElement->GetAxisTangent();
48 Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.GetLocation();
49 Объявляет — const FVector WorldAxis0 = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Axis0);
50 Объявляет — const FVector WorldAxis1 = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Axis1);
51 Объявляет — const FVector WorldUp = WorldAxis1 ^ WorldAxis0;
52 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * PixelHitDistanceThreshold;
53 Объявляет — double WorldRadius = CurrentRenderState.LocalToWorldTransform.GetScale3D().X * Radius;
55 Объявляет — const FColor Color = GetElementColor(CircleElement).CopyWithNewOpacity(InColor.A).ToFColor(true);
57 Если (CircleElement->GetHitMesh())
69   Вызывает DrawWireChoppedCone( InRenderAPI->GetPrimitiveDrawInterface(), WorldCenter, WorldAxis0, WorldAxis1, WorldUp, Color, WorldRadius + PixelHitThresholdAdjust, 0.0, 1.0, CircleElement->GetNumSegments(), SDPG_Foreground)
82 Иначе
82   Если (CircleElement->GetHitLine())
```

<a id="sym-1032667"></a>

## UGizmoElementCircleDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCircleDebug.cpp, строка 97 · function

```
bool UGizmoElementCircleDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 97–109

```
99 Объявляет — const UGizmoElementCircle* CircleElement = Cast<UGizmoElementCircle>(InElement);
100 Если (!ensure(CircleElement))
102   Возвращает false
105 Объявляет — const FVector LocalCenter = CircleElement->GetCenter();
107 Объявляет — constexpr FGizmoElementAccessor Accessor;
108 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementCircle*>(CircleElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032668"></a>

## UGizmoElementCircleDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCircleDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementCircleDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032665)

<a id="sym-1032669"></a>

## UGizmoElementCircleDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCircleDebug.h, строка 25 · prototype

```
void UGizmoElementCircleDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032666)

<a id="sym-1032670"></a>

## UGizmoElementCircleDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCircleDebug.h, строка 26 · prototype

```
bool UGizmoElementCircleDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032667)

<a id="sym-1032671"></a>

## UGizmoElementConeDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementConeDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementConeDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementCone::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementCone::StaticClass()
```

<a id="sym-1032672"></a>

## UGizmoElementConeDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementConeDebug.cpp, строка 15 · function

```
void UGizmoElementConeDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–83

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement))
20   Завершает вызов без значения
23 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
25   Завершает вызов без значения
28 Объявляет — const UGizmoElementCone* ConeElement = Cast<UGizmoElementCone>(InElement);
29 Если (!ensure(ConeElement))
31   Завершает вызов без значения
35 Если (FMath::IsNearlyZero(ConeElement->GetRadius()) || FMath::IsNearlyZero(ConeElement->GetHeight()))
38   Завершает вызов без значения
41 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
42 Если (!ensure(Mtl))
44   Завершает вызов без значения
47 Объявляет — UGizmoElementBase:: FRenderTraversalState CurrentRenderState(InRenderState);
48 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
51 Вызывает CurrentRenderState.LocalToWorldTransform.SetRotation(CurrentRenderState.LocalToWorldTransform.GetRotation() * FQuat(ConeElement->GetDirection().GetSafeNormal(), UE_PI))
53 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * InElement->GetPixelHitDistanceThreshold();
54 Объявляет — const double ConeSide = FMath::Sqrt(ConeElement->GetHeight() * ConeElement->GetHeight() + ConeElement->GetRadius() * ConeElement->GetRadius());
55 Объявляет — const double CosAngle = ConeElement->GetHeight() / ConeSide;
56 Объявляет — const FVector WorldDirection = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(ConeElement->GetDirection());
57 Объявляет — const FVector WorldOrigin = CurrentRenderState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector) - WorldDirection * PixelHitThresholdAdjust;
58 Объявляет — const FVector XAxis = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(FVector::RightVector);
59 Объявляет — const FVector YAxis = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(FVector::UpVector);
61 Объявляет — const FLinearColor Color = GetElementColor(ConeElement).CopyWithNewOpacity(InColor.A);
```

<a id="sym-1032673"></a>

## UGizmoElementConeDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementConeDebug.cpp, строка 85 · function

```
bool UGizmoElementConeDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 85–97

```
87 Объявляет — const UGizmoElementCone* ConeElement = Cast<UGizmoElementCone>(InElement);
88 Если (!ensure(ConeElement))
90   Возвращает false
93 Объявляет — const FVector LocalCenter = ConeElement->GetOrigin();
95 Объявляет — constexpr FGizmoElementAccessor Accessor;
96 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementCone*>(ConeElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032674"></a>

## UGizmoElementConeDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementConeDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementConeDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032671)

<a id="sym-1032675"></a>

## UGizmoElementConeDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementConeDebug.h, строка 25 · prototype

```
void UGizmoElementConeDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032672)

<a id="sym-1032676"></a>

## UGizmoElementConeDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementConeDebug.h, строка 26 · prototype

```
bool UGizmoElementConeDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032673)

<a id="sym-1032677"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementCylinderDebugLocals::DrawCylinder

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.cpp, строка 17 · function

```
void UE::Editor::InteractiveToolsFramework::Private::GizmoElementCylinderDebugLocals::DrawCylinder(class FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority,const FColor & InColor)
```

AST · строки 17–48

```
22 Объявляет — FVector Dir = End - Start;
23 Объявляет — double Length = Dir.Size();
25 Если (Length > UE_SMALL_NUMBER)
27   Объявляет — FVector Z = Dir.GetUnsafeNormal();
28   Объявляет — FVector X, Y;
29   Вызывает Z.GetUnsafeNormal().FindBestAxisVectors(X, Y)
31   Объявляет — FVector Base = Z * Length*0.5 + Start;
33   Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
34   Объявляет — TArray<uint32> MeshIndices;
35   Вызывает BuildCylinderVerts(Base, X, Y, Z, Radius, Length * 0.5f, Sides, MeshVerts, MeshIndices)
37   Вызывает Algo::ForEach(MeshVerts, [InColor](FDynamicMeshVertex& InVertex) { InVertex.Color = InColor; })
42   Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
43   Вызывает MeshBuilder.AddVertices(MeshVerts)
44   Вызывает MeshBuilder.AddTriangles(MeshIndices)
46   Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialInstance, DepthPriority,0.f)
```

<a id="sym-1032678"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementCylinderDebugLocals::DrawCylinder::__anon9eaf901c0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.cpp, строка 38 · function

```
UE::Editor::InteractiveToolsFramework::Private::GizmoElementCylinderDebugLocals::DrawCylinder::__anon9eaf901c0102(FDynamicMeshVertex& InVertex)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [InColor]
39 Записывает в InVertex.Color значение InColor
```

<a id="sym-1032679"></a>

## UGizmoElementCylinderDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.cpp, строка 52 · function

```
TSubclassOf<UObject> UGizmoElementCylinderDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementCylinder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UGizmoElementCylinder::StaticClass()
```

<a id="sym-1032680"></a>

## UGizmoElementCylinderDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.cpp, строка 57 · function

```
void UGizmoElementCylinderDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 57–126

```
59 Если (!ensure(InRenderAPI) || !ensure(InElement))
62   Завершает вызов без значения
65 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
67   Завершает вызов без значения
70 Объявляет — const UGizmoElementCylinder* CylinderElement = Cast<UGizmoElementCylinder>(InElement);
71 Если (!ensure(CylinderElement))
73   Завершает вызов без значения
76 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
77 Если (!ensure(Mtl))
79   Завершает вызов без значения
82 Объявляет — UGizmoElementBase:: FRenderTraversalState CurrentRenderState(InRenderState);
83 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
85 Объявляет — const float PixelHitDistanceThreshold = CylinderElement->GetPixelHitDistanceThreshold();
86 Объявляет — const FVector Direction = CylinderElement->GetDirection();
87 Объявляет — const float Height = CylinderElement->GetHeight();
88 Объявляет — const float Radius = CylinderElement->GetRadius();
90 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * PixelHitDistanceThreshold;
91 Объявляет — const double WorldHeight = Height * CurrentRenderState.LocalToWorldTransform.GetScale3D().X + PixelHitThresholdAdjust * 2.0;
92 Объявляет — const double HalfWorldHeight = WorldHeight * 0.5;
93 Объявляет — const double WorldRadius = Radius * CurrentRenderState.LocalToWorldTransform.GetScale3D().X + PixelHitThresholdAdjust;
94 Объявляет — const FVector WorldDirection = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Direction);
95 Объявляет — const FVector LocalCenter = Direction * Height * 0.5;
96 Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.TransformPosition(LocalCenter);
98 Объявляет — FVector Z = WorldDirection;
99 Объявляет — FVector X, Y;
100 Вызывает Z.GetUnsafeNormal().FindBestAxisVectors(X, Y)
102 Объявляет — const FLinearColor ColorL = GetElementColor(CylinderElement).CopyWithNewOpacity(InColor.A);
103 Объявляет — const FColor Color = ColorL.ToFColor(true);
105 Вызывает DrawWireCylinder( InRenderAPI->GetPrimitiveDrawInterface(), WorldCenter, X, Y, Z, ColorL, WorldRadius, HalfWorldHeight, 8, SDPG_Foreground)
```

<a id="sym-1032681"></a>

## UGizmoElementCylinderDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.cpp, строка 128 · function

```
bool UGizmoElementCylinderDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 128–140

```
130 Объявляет — const UGizmoElementCylinder* CylinderElement = Cast<UGizmoElementCylinder>(InElement);
131 Если (!ensure(CylinderElement))
133   Возвращает false
136 Объявляет — const FVector LocalCenter = CylinderElement->GetBase();
138 Объявляет — constexpr FGizmoElementAccessor Accessor;
139 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementCylinder*>(CylinderElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032682"></a>

## UGizmoElementCylinderDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementCylinderDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032679)

<a id="sym-1032683"></a>

## UGizmoElementCylinderDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.h, строка 25 · prototype

```
void UGizmoElementCylinderDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032680)

<a id="sym-1032684"></a>

## UGizmoElementCylinderDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementCylinderDebug.h, строка 26 · prototype

```
bool UGizmoElementCylinderDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032681)

<a id="sym-1032685"></a>

## UGizmoElementGimbalDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementGimbalDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementGimbalDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementGimbal::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementGimbal::StaticClass()
```

<a id="sym-1032686"></a>

## UGizmoElementGimbalDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementGimbalDebug.cpp, строка 15 · function

```
void UGizmoElementGimbalDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–61

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement) || !ensure(InDebugProvider))
21   Завершает вызов без значения
24 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
26   Завершает вызов без значения
29 Объявляет — const UGizmoElementGimbal* GimbalElement = Cast<UGizmoElementGimbal>(InElement);
30 Если (!ensure(GimbalElement))
32   Завершает вызов без значения
35 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
36 Если (!ensure(Mtl))
38   Завершает вызов без значения
41 Объявляет — UGizmoElementBase::FRenderTraversalState CurrentRenderState(InRenderState);
42 Если (Super::UpdateRenderState(GimbalElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState))
44   Объявляет — using namespace UE::GizmoRotationUtil;
47   Объявляет — FRotationDecomposition Decomposition;
48   Вызывает DecomposeRotations(CurrentRenderState.LocalToWorldTransform, GimbalElement->RotationContext, Decomposition)
50   Объявляет — constexpr FGizmoElementAccessor Accessor;
51   Объявляет — int32 Index = 0;
52   Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : Accessor.GetSubElements(*InElement))
54     Если (Element && Element->GetEnabled() && Element->GetHittableState() && Index < UE_ARRAY_COUNT(Decomposition.R))
56       Вызывает CurrentRenderState.LocalToWorldTransform.SetRotation(Decomposition.R[Index++])
57       Вызывает InDebugProvider->DrawHitGeometry(FGizmoDebugObjectVariant(TInPlaceType<const UGizmoElementBase*>(), Element), InRenderAPI, CurrentRenderState, InColor)
```

<a id="sym-1032687"></a>

## UGizmoElementGimbalDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementGimbalDebug.h, строка 26 · prototype

```
TSubclassOf<UObject> UGizmoElementGimbalDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032685)

<a id="sym-1032688"></a>

## UGizmoElementGimbalDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementGimbalDebug.h, строка 29 · prototype

```
void UGizmoElementGimbalDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032686)

<a id="sym-1032689"></a>

## UGizmoElementRectangleDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementRectangleDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementRectangleDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementRectangle::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementRectangle::StaticClass()
```

<a id="sym-1032690"></a>

## UGizmoElementRectangleDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementRectangleDebug.cpp, строка 15 · function

```
void UGizmoElementRectangleDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–97

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement))
20   Завершает вызов без значения
23 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
25   Завершает вызов без значения
28 Объявляет — const UGizmoElementRectangle* RectangleElement = Cast<UGizmoElementRectangle>(InElement);
29 Если (!ensure(RectangleElement))
31   Завершает вызов без значения
34 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
35 Если (!ensure(Mtl))
37   Завершает вызов без значения
40 Объявляет — UGizmoElementBase:: FRenderTraversalState CurrentRenderState(InRenderState);
41 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
43 Объявляет — const float PixelHitDistanceThreshold = RectangleElement->GetPixelHitDistanceThreshold();
44 Объявляет — const double Width = RectangleElement->GetWidth();
45 Объявляет — const double Height = RectangleElement->GetHeight();
46 Объявляет — const FVector Up = RectangleElement->GetUpDirection();
47 Объявляет — const FVector Side = RectangleElement->GetSideDirection();
48 Объявляет — const FVector Forward = FVector::CrossProduct(Up, Side);
50 Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
51 Объявляет — const FVector WorldUp = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Up);
52 Объявляет — const FVector WorldSide = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Side);
53 Объявляет — const FVector WorldForward = FVector::CrossProduct(WorldUp, WorldSide);
54 Объявляет — const double Scale = CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
55 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * PixelHitDistanceThreshold;
56 Объявляет — const float WorldWidth = static_cast<float>(Scale * Width + PixelHitThresholdAdjust * 2.0);
57 Объявляет — const float WorldHeight = static_cast<float>(Scale * Height + PixelHitThresholdAdjust * 2.0);
58 Объявляет — const FVector Base = WorldCenter - WorldUp * WorldHeight * 0.5 - WorldSide * WorldWidth * 0.5;
60 Объявляет — const FColor Color = GetElementColor(RectangleElement).CopyWithNewOpacity(InColor.A).ToFColor(true);
62 Если (RectangleElement->GetHitMesh())
64   Вызывает DrawRectangle( InRenderAPI->GetPrimitiveDrawInterface(), WorldCenter, WorldUp, WorldSide, Color, WorldWidth, WorldHeight, SDPG_Foreground)
84 Иначе
84   Если (RectangleElement->GetHitLine())
```

<a id="sym-1032691"></a>

## UGizmoElementRectangleDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementRectangleDebug.cpp, строка 99 · function

```
bool UGizmoElementRectangleDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 99–111

```
101 Объявляет — const UGizmoElementRectangle* RectangleElement = Cast<UGizmoElementRectangle>(InElement);
102 Если (!ensure(RectangleElement))
104   Возвращает false
107 Объявляет — const FVector LocalCenter = RectangleElement->GetCenter();
109 Объявляет — constexpr FGizmoElementAccessor Accessor;
110 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementRectangle*>(RectangleElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032692"></a>

## UGizmoElementRectangleDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementRectangleDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementRectangleDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032689)

<a id="sym-1032693"></a>

## UGizmoElementRectangleDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementRectangleDebug.h, строка 25 · prototype

```
void UGizmoElementRectangleDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032690)

<a id="sym-1032694"></a>

## UGizmoElementRectangleDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementRectangleDebug.h, строка 26 · prototype

```
bool UGizmoElementRectangleDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032691)

<a id="sym-1032695"></a>

## UGizmoElementSphereDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementSphereDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementSphereDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementSphere::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementSphere::StaticClass()
```

<a id="sym-1032696"></a>

## UGizmoElementSphereDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementSphereDebug.cpp, строка 15 · function

```
void UGizmoElementSphereDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–57

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement))
20   Завершает вызов без значения
23 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
25   Завершает вызов без значения
28 Объявляет — const UGizmoElementSphere* SphereElement = Cast<UGizmoElementSphere>(InElement);
29 Если (!ensure(SphereElement))
31   Завершает вызов без значения
34 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
35 Если (!ensure(Mtl))
37   Завершает вызов без значения
40 Объявляет — UGizmoElementBase:: FRenderTraversalState CurrentRenderState(InRenderState);
41 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
43 Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.GetTranslation();
44 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * SphereElement->GetPixelHitDistanceThreshold();
45 Объявляет — const double Scale = CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
46 Объявляет — const double WorldExtent = Scale * SphereElement->GetRadius() + PixelHitThresholdAdjust;
48 Вызывает DrawSphere( InRenderAPI->GetPrimitiveDrawInterface(), WorldCenter, CurrentRenderState.LocalToWorldTransform.Rotator(), FVector(WorldExtent), SphereElement->GetNumSides(), SphereElement->GetNumSides(), Mtl->GetRenderProxy(), SDPG_World)
```

<a id="sym-1032697"></a>

## UGizmoElementSphereDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementSphereDebug.cpp, строка 59 · function

```
bool UGizmoElementSphereDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 59–71

```
61 Объявляет — const UGizmoElementSphere* SphereElement = Cast<UGizmoElementSphere>(InElement);
62 Если (!ensure(SphereElement))
64   Возвращает false
67 Объявляет — const FVector LocalCenter = SphereElement->GetCenter();
69 Объявляет — constexpr FGizmoElementAccessor Accessor;
70 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementSphere*>(SphereElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032698"></a>

## UGizmoElementSphereDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementSphereDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementSphereDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032695)

<a id="sym-1032699"></a>

## UGizmoElementSphereDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementSphereDebug.h, строка 25 · prototype

```
void UGizmoElementSphereDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032696)

<a id="sym-1032700"></a>

## UGizmoElementSphereDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementSphereDebug.h, строка 26 · prototype

```
bool UGizmoElementSphereDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032697)

<a id="sym-1032701"></a>

## UGizmoElementTorusDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementTorusDebug.cpp, строка 10 · function

```
TSubclassOf<UObject> UGizmoElementTorusDebug::GetSupportedClass() const
```

Возвращает результат UGizmoElementTorus::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UGizmoElementTorus::StaticClass()
```

<a id="sym-1032702"></a>

## UGizmoElementTorusDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementTorusDebug.cpp, строка 15 · function

```
void UGizmoElementTorusDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 15–89

```
17 Если (!ensure(InRenderAPI) || !ensure(InElement))
20   Завершает вызов без значения
23 Если (!InElement->GetHittableState() || !InElement->GetEnabled())
25   Завершает вызов без значения
28 Объявляет — const UGizmoElementTorus* TorusElement = Cast<UGizmoElementTorus>(InElement);
29 Если (!ensure(TorusElement))
31   Завершает вызов без значения
34 Объявляет — const UMaterialInterface* Mtl = GetMaterial();
35 Если (!ensure(Mtl))
37   Завершает вызов без значения
40 Объявляет — UGizmoElementBase::FRenderTraversalState CurrentRenderState(InRenderState);
41 Вызывает UpdateRenderState(InElement, InRenderAPI, FVector::ZeroVector, CurrentRenderState)
43 Объявляет — const double Radius = TorusElement->GetRadius() * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
44 Объявляет — const double InnerRadius = TorusElement->GetInnerRadius() * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
45 Объявляет — const FVector Axis0 = TorusElement->GetAxisBitangent();
46 Объявляет — const FVector Axis1 = TorusElement->GetAxisTangent();
47 Объявляет — const FVector Normal = Axis0 ^ Axis1;
48 Объявляет — const double PartialStartAngle = TorusElement->GetPartialStartAngle();
49 Объявляет — const double PartialEndAngle = TorusElement->GetPartialEndAngle();
51 Объявляет — constexpr FGizmoElementAccessor Accessor;
52 Объявляет — const bool bIsPartial = Accessor.IsPartial( *const_cast<UGizmoElementTorus*>(TorusElement), CurrentRenderState.LocalToWorldTransform.GetLocation(), CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Normal), InRenderAPI->GetCameraState().Position, InRenderAPI->GetCameraState().Forward(), InRenderAPI->GetSceneView()->IsPerspectiveProjection());
60 Объявляет — const FVector BeginAxis = bIsPartial ? Axis0.RotateAngleAxis(PartialStartAngle, Normal).GetSafeNormal() : Axis0;
62 Объявляет — float PartialAngle = static_cast<float>(PartialEndAngle - PartialStartAngle);
63 Если (PartialAngle <= 0.0f)
65   Завершает вызов без значения
68 Объявляет — const FVector SideAxis = (Normal ^ BeginAxis).GetSafeNormal();
70 Объявляет — const double PixelHitThresholdAdjust = CurrentRenderState.PixelToWorldScale * TorusElement->GetPixelHitDistanceThreshold();
72 Объявляет — const FColor Color = CurrentRenderState.GetCurrentVertexColor().CopyWithNewOpacity(InColor.A).ToFColor(true);
74 Вызывает DrawTorus( InRenderAPI->GetPrimitiveDrawInterface(), CurrentRenderState.LocalToWorldTransform.ToMatrixNoScale(), BeginAxis, SideAxis, Color, Radius, InnerRadius + PixelHitThresholdAdjust, TorusElement->GetNumSegments(), TorusElement->GetNumInnerSlices(), Mtl->GetRenderProxy(), SDPG_Foreground, bIsPartial, PartialAngle, true)
```

<a id="sym-1032703"></a>

## UGizmoElementTorusDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementTorusDebug.cpp, строка 91 · function

```
bool UGizmoElementTorusDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 91–103

```
93 Объявляет — const UGizmoElementTorus* TorusElement = Cast<UGizmoElementTorus>(InElement);
94 Если (!ensure(TorusElement))
96   Возвращает false
99 Объявляет — const FVector LocalCenter = TorusElement->GetCenter();
101 Объявляет — constexpr FGizmoElementAccessor Accessor;
102 Возвращает Accessor.UpdateRenderState(*const_cast<UGizmoElementTorus*>(TorusElement), InRenderAPI, LocalCenter, InOutRenderState)
```

<a id="sym-1032704"></a>

## UGizmoElementTorusDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementTorusDebug.h, строка 22 · prototype

```
TSubclassOf<UObject> UGizmoElementTorusDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032701)

<a id="sym-1032705"></a>

## UGizmoElementTorusDebug::DrawElementHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementTorusDebug.h, строка 25 · prototype

```
void UGizmoElementTorusDebug::DrawElementHitGeometry(const UGizmoElementBase * InElement,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5f)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032702)

<a id="sym-1032706"></a>

## UGizmoElementTorusDebug::UpdateRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/GizmoElementTorusDebug.h, строка 26 · prototype

```
bool UGizmoElementTorusDebug::UpdateRenderState(const UGizmoElementBase * InElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032703)

<a id="sym-1032707"></a>

## UTransformGizmoDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.cpp, строка 25 · function

```
TSubclassOf<UObject> UTransformGizmoDebug::GetSupportedClass() const
```

Возвращает результат UTransformGizmo::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UTransformGizmo::StaticClass()
```

<a id="sym-1032708"></a>

## UTransformGizmoDebug::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.cpp, строка 30 · function

```
void UTransformGizmoDebug::Draw(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 30–438

```
34 Объявляет — const UEditorTRSGizmo* TransformGizmo = UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmo<UEditorTRSGizmo>(InObject);
35 Если (!ensure(TransformGizmo) || !ensure(InDebugProvider) || !ensure(InRenderAPI))
39   Завершает вызов без значения
42 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::ToolDataVisualizer;
44 Объявляет — static constexpr float ScreenSpaceHandleRadius = 5.0f;
46 Объявляет — const FVector CameraFacingNormal = -InRenderAPI->GetSceneView()->GetViewDirection();
48 Объявляет — static const FLinearColor ActorStartColor = FLinearColor::Blue.CopyWithNewOpacity(0.5f);
49 Объявляет — static const FLinearColor ActorCurrentColor = FLinearColor(0.0f, 1.0f, 1.0f).CopyWithNewOpacity(0.5f);
51 Объявляет — static const FLinearColor InteractionStartColor = FLinearColor::Red.CopyWithNewOpacity(0.5f);
52 Объявляет — static const FLinearColor InteractionCurrentColor = FLinearColor::Yellow.CopyWithNewOpacity(0.5f);
54 Если (InRenderAPI)
56   Объявляет — const uint32 HitPart = static_cast<uint32>(TransformGizmo->LastHitPart);
57   Объявляет — ETransformGizmoPartIdentifier ModeHitPartId = TransformGizmo->GetCurrentModeLastHitPart();
59   Выбор ветви — switch (TransformGizmo->CurrentMode)
61     Ветка EGizmoTransformMode::Translate
63       Если (TransformGizmo->TranslateGroupElement)
65         Вызывает TransformGizmo->TranslateGroupElement->DrawDebug(InRenderAPI, InSettings, HitPart)
68       Выходит из ближайшего цикла или switch — break;
70     Ветка EGizmoTransformMode::Rotate
72       Если (TransformGizmo->RotateAxisSetElement)
74         Вызывает TransformGizmo->RotateAxisSetElement->DrawDebug(InRenderAPI, InSettings, HitPart)
77       Если (TransformGizmo->RotateGimbalElement && TransformGizmo->bGimbalRotationMode)
79         Вызывает TransformGizmo->RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::X)->DrawDebug(InRenderAPI, InSettings)
80         Вызывает TransformGizmo->RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::Y)->DrawDebug(InRenderAPI, InSettings)
81         Вызывает TransformGizmo->RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::Z)->DrawDebug(InRenderAPI, InSettings)
84       Если (TransformGizmo->RotateScreenSpaceElement2 && ModeHitPartId == ETransformGizmoPartIdentifier::RotateScreenSpace)
86         Вызывает TransformGizmo->RotateScreenSpaceElement2->DrawDebug(InRenderAPI, InSettings)
89       Выходит из ближайшего цикла или switch — break;
91     Ветка EGizmoTransformMode::Scale
93       Если (TransformGizmo->ScaleGroupElement)
95         Вызывает TransformGizmo->ScaleGroupElement->DrawDebug(InRenderAPI, InSettings, HitPart)
98       Выходит из ближайшего цикла или switch — break;
100     Ветка EGizmoTransformMode::Max
101     Ветка EGizmoTransformMode::None
102     Ветка default
103       Выходит из ближайшего цикла или switch — break;
113   Объявляет — FToolDataVisualizer Draw;
114   Вызывает Draw.BeginFrame(InRenderAPI)
115   Записывает в Draw.bDepthTested значение false
116   Записывает в Draw.PointSize значение 8.0f
119   Ветка препроцессора — #if (0)
121     Объявляет — const double Length = 100.0;
122     Объявляет — const FVector PlanePointBottomLeft = TransformGizmo->AlignedInteractionPlane.Origin;
123     Объявляет — const FVector PlanePointBottomRight = TransformGizmo->AlignedInteractionPlane.Origin + TransformGizmo->AlignedInteractionPlane.GetAxis(1) * Length;
124     Объявляет — const FVector PlanePointTopLeft = TransformGizmo->AlignedInteractionPlane.Origin + TransformGizmo->AlignedInteractionPlane.GetAxis(2) * Length;
125     Объявляет — const FVector PlanePointTopRight = TransformGizmo->AlignedInteractionPlane.Origin + TransformGizmo->AlignedInteractionPlane.GetAxis(1) * Length + TransformGizmo->AlignedInteractionPlane.GetAxis(2) * Length;
127     Вызывает Draw.DrawPoint(PlanePointBottomLeft, FLinearColor::White)
128     Вызывает Draw.DrawPoint(PlanePointTopLeft, FLinearColor::Red)
129     Вызывает Draw.DrawPoint(PlanePointTopRight, FLinearColor::Green)
130     Вызывает Draw.DrawPoint(PlanePointBottomRight, FLinearColor::Blue)
134   Если (InSettings.bDrawCursorRay)
139   Объявляет — auto DrawAxis = [&](const FVector& InDirection, const FLinearColor& InColor) { Draw.DrawDirectionalArrow( TransformGizmo->InteractionPlanarOrigin, TransformGizmo->InteractionPlanarOrigin + (InDirection * 100), InDirection, InColor, 25.0f, 0.0f, false); };
152   Объявляет — const double OriginCursorDistance = FVector::Distance(TransformGizmo->InteractionPlanarOrigin, TransformGizmo->InteractionPlanarCurrPoint);
155   Если (InSettings.bDrawScreenPlane)
157     Объявляет — FVector Normal = TransformGizmo->ScreenPlane.GetAxis(0);
158     Объявляет — FVector Side = TransformGizmo->ScreenPlane.GetAxis(1);
159     Объявляет — FVector Up = TransformGizmo->ScreenPlane.GetAxis(2);
162     Вызывает DrawAxis(Normal, FLinearColor::Red)
165     Вызывает DrawAxis(Side, FLinearColor::Green)
168     Вызывает DrawAxis(Up, FLinearColor::Blue)
170     Вызывает Draw.DrawGrid( TransformGizmo->InteractionPlanarOrigin, Normal, Side, Up, FVector::OneVector * 2.5 * OriginCursorDistance, FLinearColor::Green, 1, false)
181   Если (InSettings.bDrawInteractionPlane)
184     Вызывает DrawAxis(TransformGizmo->InteractionPlanarNormal, FLinearColor::Red)
187     Вызывает DrawAxis(TransformGizmo->InteractionPlanarAxisX, FLinearColor::Green)
190     Вызывает DrawAxis(TransformGizmo->InteractionPlanarAxisY, FLinearColor::Blue)
192     Вызывает Draw.DrawGrid( TransformGizmo->InteractionPlanarOrigin, TransformGizmo->InteractionPlanarNormal, TransformGizmo->InteractionPlanarAxisX, TransformGizmo->InteractionPlanarAxisY, FVector::OneVector * 2.5 * OriginCursorDistance, TransformGizmo->Style.InteractColor, 1, false)
203   Если (InSettings.bDrawAlignedInteractionPlane)
205     Объявляет — FVector Normal = TransformGizmo->AlignedInteractionPlane.GetAxis(0);
206     Объявляет — FVector Side = TransformGizmo->AlignedInteractionPlane.GetAxis(1);
207     Объявляет — FVector Up = TransformGizmo->AlignedInteractionPlane.GetAxis(2);
210     Вызывает DrawAxis(Normal, FLinearColor::Red)
213     Вызывает DrawAxis(Side, FLinearColor::Green)
216     Вызывает DrawAxis(Up, FLinearColor::Blue)
218     Вызывает Draw.DrawGrid( TransformGizmo->InteractionPlanarOrigin, Normal, Side, Up, FVector::OneVector * 2.5 * OriginCursorDistance, FLinearColor::Gray, 1, false)
229   Если (InSettings.bDrawLocalTransform)
231     Вызывает DrawAxis(TransformGizmo->CurrentTransform.GetUnitAxis(EAxis::X), FLinearColor::Red)
232     Вызывает DrawAxis(TransformGizmo->CurrentTransform.GetUnitAxis(EAxis::Y), FLinearColor::Green)
233     Вызывает DrawAxis(TransformGizmo->CurrentTransform.GetUnitAxis(EAxis::Z), FLinearColor::Blue)
237   Ветка препроцессора — #if (0)
239     Вызывает DrawAxis(TransformGizmo->AlignedInteractionPlane.GetAxis(0), FLinearColor::Red)
240     Вызывает DrawAxis(TransformGizmo->AlignedInteractionPlane.GetAxis(1), FLinearColor::Green)
241     Вызывает DrawAxis(TransformGizmo->AlignedInteractionPlane.GetAxis(2), FLinearColor::Blue)
246   Если (InSettings.bDrawCursor)
248     Вызывает Draw.DrawPoint(TransformGizmo->DebugData.Test3, FLinearColor::Blue, 8.0f, false)
252   Если (InSettings.bDrawCursorRay)
254     Вызывает Draw.DrawPoint(TransformGizmo->InteractionPlanarCurrPoint, InteractionCurrentColor, 8.0f, false)
255     Вызывает Draw.DrawCircle(TransformGizmo->DebugData.InteractionStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionStartColor, 0.0f, false)
260   Выбор ветви — switch (TransformGizmo->CurrentMode)
262     Ветка EGizmoTransformMode::Translate
265       Если (InSettings.bDrawCursor)
267         Вызывает Draw.DrawCircle(TransformGizmo->DebugData.InteractionStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionStartColor, 0.0f, false)
268         Вызывает Draw.DrawCircle(TransformGizmo->DebugData.InteractionCurrent.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionCurrentColor, 0.0f, false)
269         Вызывает Draw.DrawLine(TransformGizmo->DebugData.InteractionStart.GetLocation(), TransformGizmo->DebugData.InteractionCurrent.GetLocation(), InteractionCurrentColor, 0.0f, false)
273       Если (InSettings.bDrawInputDelta)
275         Вызывает Draw.DrawCircle(TransformGizmo->DebugData.TransformStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, ActorStartColor, 0.0f, false)
276         Вызывает Draw.DrawCircle(TransformGizmo->CurrentTransform.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, ActorCurrentColor, 0.0f, false)
277         Вызывает Draw.DrawLine(TransformGizmo->DebugData.TransformStart.GetLocation(), TransformGizmo->CurrentTransform.GetLocation(), ActorCurrentColor, 0.0f, false)
281       Если (InSettings.bDrawSnapping)
283         Объявляет — const FToolContextSnappingConfiguration SnappingSettings = TransformGizmo->GetGizmoManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
284         Если (SnappingSettings.IsRotationGridSnappingActive())
286           Объявляет — FVector Normal = TransformGizmo->InteractionPlanarNormal;
287           Объявляет — FVector Side = TransformGizmo->InteractionPlanarAxisX;
288           Объявляет — FVector Up = TransformGizmo->InteractionPlanarAxisY;
290           Если (TransformGizmo->GetCurrentPartCoordinateSystem() == EToolContextCoordinateSystem::Screen)
292             Записывает в Normal значение -TransformGizmo->GizmoViewContext->GetViewDirection()
293             Записывает в Side значение TransformGizmo->GizmoViewContext->GetViewRight()
294             Записывает в Up значение TransformGizmo->GizmoViewContext->GetViewUp()
297           Объявляет — const double StartAngleRad = TransformGizmo->InteractionStartAngle;
298           Объявляет — const double RadialSpacingRad = FMath::DegreesToRadians(SnappingSettings.RotationGridAngles.Pitch);
299           Объявляет — const double Radius = InRenderState.PixelToWorldScale * TransformGizmo->Style.RotateStyle.AxisStyle.Radius * TransformGizmo->Style.RotateStyle.AxisStyle.RadiusMultiplier * TransformGizmo->GetSizeCoefficient();
299           Операция — ;
301           Объявляет — const int32 NumSpokePoints = FMath::FloorToInt32(UE_DOUBLE_TWO_PI / RadialSpacingRad) + 1;
303           Объявляет — TArray<FVector> SpokePoints;
304           Вызывает SpokePoints.Reserve(NumSpokePoints)
306           Цикл — for (int32 SpokeIndex = 0; SpokeIndex < NumSpokePoints; ++SpokeIndex)
308             Объявляет — const FVector SpokeOffset = (Side * FMath::Cos(StartAngleRad + (RadialSpacingRad * SpokeIndex)) + Up * FMath::Sin(StartAngleRad + (RadialSpacingRad * SpokeIndex)));
312             Объявляет — const FVector SpokeStartPoint = TransformGizmo->InteractionPlanarOrigin + (SpokeOffset * Radius * 0.75f);
313             Объявляет — const FVector SpokeEndPoint = TransformGizmo->InteractionPlanarOrigin + SpokeOffset * Radius;
315             Вызывает Draw.DrawLine( SpokeStartPoint, SpokeEndPoint, FLinearColor::White, 0.0f, false)
325       Выходит из ближайшего цикла или switch — break;
327     Ветка EGizmoTransformMode::Scale
329       Объявляет — const FVector TransformStartLocation = TransformGizmo->DebugData.TransformStart.GetLocation();
332       Объявляет — const float InteractionRadius = static_cast<float>(FVector::Distance(TransformStartLocation, TransformGizmo->DebugData.InteractionCurrent.GetLocation()));
334       Объявляет — const float StartRadius = static_cast<float>(FMath::Max( UE_DOUBLE_KINDA_SMALL_NUMBER, FVector::Distance(TransformGizmo->InteractionPlanarStartPoint, TransformGizmo->InteractionPlanarOrigin)));
338       Объявляет — const float CurrentRadius = static_cast<float>(FMath::Max( UE_DOUBLE_KINDA_SMALL_NUMBER, FVector::Distance(TransformGizmo->InteractionPlanarCurrPoint, TransformGizmo->InteractionPlanarOrigin)));
342       Объявляет — FVector StartNormal = (TransformGizmo->DebugData.InteractionStart.GetLocation() - TransformStartLocation).GetSafeNormal();
343       Объявляет — FVector InteractionStartOvershoot = TransformStartLocation + (StartNormal * InteractionRadius);
348       Если (InSettings.bDrawCursor)
350         Вызывает Draw.DrawCircle(TransformGizmo->DebugData.InteractionStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionStartColor, 0.0f, false)
352         Вызывает Draw.DrawCircle(TransformGizmo->DebugData.InteractionCurrent.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionCurrentColor, 0.0f, false)
354         Вызывает Draw.DrawPoint(TransformGizmo->DebugData.Test, FLinearColor::Green, 40.0f, false)
357       Если (InSettings.bDrawInputDelta)
360         Вызывает Draw.DrawCircle(TransformStartLocation, TransformGizmo->DebugData.InteractionPlaneNormal, StartRadius, 128, InteractionStartColor, 0.0f, false)
361         Вызывает Draw.DrawCircle(TransformStartLocation, TransformGizmo->DebugData.InteractionPlaneNormal, CurrentRadius, 128, InteractionCurrentColor, 0.0f, false)
366         Вызывает Draw.DrawLine(TransformStartLocation, TransformStartLocation + (TransformGizmo->InteractionBidirection * StartRadius), FLinearColor::Green, 2.0f, false)
368         Если (TransformGizmo->Interaction.ScaleInteraction.DistanceType == EGizmoElementScaleDistanceType::Directional)
374         Иначе
383       Если (InSettings.bDrawInputCorrespondence)
386         Вызывает Draw.DrawCircle(TransformStartLocation, TransformGizmo->DebugData.InteractionPlaneNormal, StartRadius * 0.5f, 128, FLinearColor::White, 0.0f, false)
387         Вызывает Draw.DrawCircle(TransformStartLocation, TransformGizmo->DebugData.InteractionPlaneNormal, CurrentRadius * 2.0f, 128, FLinearColor::White, 0.0f, false)
389         Вызывает Draw.DrawPoint(TransformGizmo->InteractionPlanarStartPoint, FLinearColor::Blue, 20.0f, false)
390         Вызывает Draw.DrawPoint(TransformGizmo->DebugData.ReferencePoint, FLinearColor::Green, 20.0f, false)
394       Если (InSettings.bDrawSnapping)
396         Объявляет — const FToolContextSnappingConfiguration SnappingSettings = TransformGizmo->GetGizmoManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
397         Если (SnappingSettings.IsPositionGridSnappingActive())
399           Объявляет — FVector Normal = TransformGizmo->InteractionPlanarNormal;
400           Объявляет — FVector Side = TransformGizmo->InteractionPlanarAxisX;
401           Объявляет — FVector Up = TransformGizmo->InteractionPlanarAxisY;
403           Если (TransformGizmo->GetCurrentPartCoordinateSystem() == EToolContextCoordinateSystem::Screen)
405             Записывает в Normal значение -TransformGizmo->GizmoViewContext->GetViewDirection()
406             Записывает в Side значение TransformGizmo->GizmoViewContext->GetViewRight()
407             Записывает в Up значение TransformGizmo->GizmoViewContext->GetViewUp()
410           Объявляет — constexpr int32 GridDivisions = 16;
411           Объявляет — const FVector ObjectSize = TransformGizmo->StartTransform.GetScale3D();
412           Объявляет — const double NormalizeLength = TransformGizmo->InteractionDeltaDivisor;
413           Объявляет — const double GizmoSize = InRenderState.PixelToWorldScale;
414           Объявляет — const FVector GridSize = GizmoSize * NormalizeLength * ObjectSize * static_cast<double>(SnappingSettings.ScaleGridSize) * GridDivisions;
416           Вызывает Draw.DrawGrid( TransformGizmo->InteractionPlanarStartPoint, Normal, Up, Side, GridSize, FLinearColor::White, 1, false)
428       Выходит из ближайшего цикла или switch — break;
430     Ветка EGizmoTransformMode::Max
431     Ветка EGizmoTransformMode::None
432     Ветка default
433       Выходит из ближайшего цикла или switch — break;
436   Вызывает Draw.EndFrame()
```

<a id="sym-1032709"></a>

## UTransformGizmoDebug::Draw::__anon83a952b40102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.cpp, строка 140 · function

```
UTransformGizmoDebug::Draw::__anon83a952b40102(const FVector& InDirection, const FLinearColor& InColor)
```

Лямбда AST · строки 140–149

```
139 Захват лямбды — [&]
141 Вызывает Draw.DrawDirectionalArrow( TransformGizmo->InteractionPlanarOrigin, TransformGizmo->InteractionPlanarOrigin + (InDirection * 100), InDirection, InColor, 25.0f, 0.0f, false)
```

<a id="sym-1032710"></a>

## UTransformGizmoDebug::DrawCanvas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.cpp, строка 440 · function

```
void UTransformGizmoDebug::DrawCanvas(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

AST · строки 440–689

```
444 Объявляет — const UEditorTRSGizmo* TransformGizmo = UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmo<UEditorTRSGizmo>(InObject);
445 Если (!ensure(TransformGizmo) || !ensure(InCanvas) || !ensure(InDebugProvider) || !ensure(InRenderAPI))
450   Завершает вызов без значения
453 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::ToolDataVisualizer;
455 Объявляет — static const FLinearColor InteractionStartColor = FLinearColor::Red.CopyWithNewOpacity(0.5f);
456 Объявляет — static const FLinearColor InteractionCurrentColor = FLinearColor::Yellow.CopyWithNewOpacity(0.5f);
458 Объявляет — FIntRect ViewRectI = InCanvas->GetViewRect();
459 Объявляет — FBox2D ViewRect = FBox2D(FVector2D(ViewRectI.Min), FVector2D(ViewRectI.Max));
460 Объявляет — FVector2D ViewSize = ViewRect.Max - ViewRect.Min;
462 Объявляет — constexpr float LabelPadding = 8.0f;
463 Объявляет — constexpr float LabelFontHeight = 20.0f;
465 Объявляет — int32 RowCount = 1;
466 Если (InSettings.bDrawTiming)
468   Обновляет RowCount операцией += с 10
471 Объявляет — auto DrawText = [&ViewSize, InCanvas](const FString& InString, const int32 RowOffset = 0, const FLinearColor& InColor = FLinearColor::Yellow) { FCanvasTextItem TextItem( FVector2D(LabelPadding * 2.0f, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(RowOffset + 1))), FText::FromString(InString), GEngine->GetMediumFont(), InColor); TextItem.EnableShadow(FLinearColor::Black, FVector2D(1.0f, 1.0f)); TextItem.Draw(InCanvas); };
483 Объявляет — constexpr float TextBackgroundBoxWidth = 300.0f;
484 Объявляет — const float TextBackgroundBoxHeight = (LabelFontHeight + LabelPadding) * (LabelPadding + static_cast<float>(RowCount));
486 Объявляет — FCanvasTileItem TextBackgroundBox( FVector2D(LabelPadding, ViewSize.Y - TextBackgroundBoxHeight - LabelPadding), GWhiteTexture, FVector2D(TextBackgroundBoxWidth, TextBackgroundBoxHeight), FLinearColor::Black.CopyWithNewOpacity(0.3f));
492 Записывает в TextBackgroundBox.BlendMode значение SE_BLEND_Translucent
493 Вызывает TextBackgroundBox.Draw(InCanvas)
495 Если (!TransformGizmo->DebugData.DebugString.IsEmpty())
497   Вызывает DrawText(TransformGizmo->DebugData.DebugString, 0)
500 Если (InSettings.bDrawCursor)
502   Объявляет — constexpr bool bDrawCursorCrosshairs = false;
503   Если (bDrawCursorCrosshairs)
507     Объявляет — FVector2D Start(TransformGizmo->DebugData.InteractionScreenPos.X, 0.0f);
508     Объявляет — FVector2D End(TransformGizmo->DebugData.InteractionScreenPos.X, 1.0f * ViewSize.Y);
510     Объявляет — FCanvasLineItem LineItem(Start, End);
511     Вызывает LineItem.SetColor(InteractionCurrentColor)
512     Записывает в LineItem.LineThickness значение 1.0f
514     Вызывает InCanvas->DrawItem(LineItem)
519     Объявляет — FVector2D Start(0.0f, TransformGizmo->DebugData.InteractionScreenPos.Y);
520     Объявляет — FVector2D End(1.0f * ViewSize.X,TransformGizmo->DebugData.InteractionScreenPos.Y);
522     Объявляет — FCanvasLineItem LineItem(Start, End);
523     Вызывает LineItem.SetColor(InteractionCurrentColor)
524     Записывает в LineItem.LineThickness значение 1.0f
526     Вызывает InCanvas->DrawItem(LineItem)
531   Объявляет — constexpr bool bDrawRotationDirection = true;
532   Если (bDrawRotationDirection)
534     Объявляет — FVector2D Start(TransformGizmo->DebugData.InteractionScreenPos);
535     Объявляет — FVector2D End = TransformGizmo->DebugData.InteractionScreenPos + TransformGizmo->DebugData.CursorDirectionSS * 50.0f;
537     Объявляет — FCanvasLineItem LineItem(Start, End);
538     Вызывает LineItem.SetColor(FLinearColor::Red)
539     Записывает в LineItem.LineThickness значение 1.0f
541     Вызывает InCanvas->DrawItem(LineItem)
545 Если (InSettings.bDrawInputCorrespondence)
547   Объявляет — constexpr float CircleRadius = 100.0f;
548   Объявляет — const FVector2D CircleCenter = FVector2D(LabelPadding + CircleRadius, LabelPadding + CircleRadius);
551   Объявляет — FCanvasNGonItem CircleBackground( CircleCenter, FVector2D(CircleRadius, CircleRadius), 128, FLinearColor::Black.CopyWithNewOpacity(0.3f));
557   Записывает в CircleBackground.BlendMode значение SE_BLEND_Translucent
558   Вызывает CircleBackground.Draw(InCanvas)
564   Объявляет — FCanvasLineItem LineItem(CircleCenter, CircleCenter + TransformGizmo->InteractionScreenAxisDirection * CircleRadius);
565   Вызывает LineItem.SetColor(FLinearColor::Yellow)
567   Вызывает LineItem.Draw(InCanvas)
571   Объявляет — FCanvasLineItem LineItem = FCanvasLineItem(CircleCenter, CircleCenter + TransformGizmo->NormalProjectionToRemove * CircleRadius);
572   Вызывает LineItem.SetColor(FLinearColor::Green)
574   Вызывает LineItem.Draw(InCanvas)
579 Выбор ветви — switch (TransformGizmo->CurrentMode)
581   Ветка EGizmoTransformMode::Translate
582     Выходит из ближайшего цикла или switch — break;
584   Ветка EGizmoTransformMode::Rotate
586     Объявляет — constexpr float Size = 8.0f;
587     Объявляет — FCanvasNGonItem Pt1(TransformGizmo->DebugData.Test2D1, FVector2D::One() * Size, 5, FLinearColor::White);
588     Объявляет — FCanvasNGonItem Pt2(TransformGizmo->DebugData.Test2D2, FVector2D::One() * Size, 5, FLinearColor::Red);
589     Объявляет — FCanvasNGonItem Pt3(TransformGizmo->DebugData.Test2D3, FVector2D::One() * Size, 5, FLinearColor::Green);
591     Вызывает Pt1.Draw(InCanvas)
592     Вызывает Pt2.Draw(InCanvas)
593     Вызывает Pt3.Draw(InCanvas)
595     Выходит из ближайшего цикла или switch — break;
597   Ветка EGizmoTransformMode::Scale
599     Объявляет — FVector BidirectionStartPoint;
600     Объявляет — FVector BidirectionEndPoint;
602     Если (InSettings.bDrawCursorRay || InSettings.bDrawInputDelta)
607       Объявляет — constexpr double AxisLength = 500.0;
608       Объявляет — const bool bDraw = InSettings.bDrawCursorRay;
610       Объявляет — FVector2D Start = TransformGizmo->Interaction.ScaleInteraction.DistanceSource == EGizmoElementScaleDistanceSource::FromStart ? TransformGizmo->InteractionPlanarStartPoint2D : TransformGizmo->InteractionScreenObjectPos2D;
615       Обновляет Start операцией += с TransformGizmo->InteractionScreenAxisDirection * (TransformGizmo->InteractionReferencePointOffsetDistance * TransformGizmo->InteractionStartSign)
617       Объявляет — FVector2D End = Start + (TransformGizmo->InteractionScreenAxisDirection * AxisLength);
619       Если (bDraw)
621         Объявляет — FCanvasLineItem LineItem(Start, End);
622         Вызывает LineItem.SetColor(InteractionStartColor)
623         Записывает в LineItem.LineThickness значение 1.0f
625         Вызывает InCanvas->DrawItem(LineItem)
629       Объявляет — const FVector2D Bidirection(-TransformGizmo->InteractionScreenAxisDirection.Y, TransformGizmo->InteractionScreenAxisDirection.X);
630       Записывает в End значение Start + (Bidirection * AxisLength)
631       Обновляет Start операцией -= с (Bidirection * AxisLength)
633       Записывает в BidirectionStartPoint значение FVector(Start, 0.0)
634       Записывает в BidirectionEndPoint значение FVector(End, 0.0)
636       Если (bDraw)
638         Объявляет — FCanvasLineItem LineItem = FCanvasLineItem(Start, End);
639         Вызывает LineItem.SetColor(InteractionCurrentColor)
640         Записывает в LineItem.LineThickness значение 1.5f
642         Вызывает InCanvas->DrawItem(LineItem)
646     Если (InSettings.bDrawInputDelta)
648       Объявляет — const FVector ScreenPos3D = FVector(TransformGizmo->InteractionScreenCurrPos, 0.0);
650       Если (TransformGizmo->Interaction.ScaleInteraction.DistanceType == EGizmoElementScaleDistanceType::Directional)
652         Объявляет — const FVector MirrorLineDirection = (BidirectionEndPoint - BidirectionStartPoint).GetSafeNormal();
653         Если (!MirrorLineDirection.IsNearlyZero())
655           Объявляет — FVector NearestPoint;
656           Объявляет — float DistanceToNearestPoint;
657           Вызывает GizmoMath::NearestPointOnLine(BidirectionStartPoint, MirrorLineDirection, ScreenPos3D, NearestPoint, DistanceToNearestPoint)
659           Объявляет — FVector2D NearestPoint2D = FVector2D(NearestPoint.X, NearestPoint.Y);
661           Объявляет — FCanvasDashedLineItem LineItem(NearestPoint2D, TransformGizmo->InteractionScreenCurrPos);
662           Вызывает LineItem.SetColor(InteractionStartColor)
663           Записывает в LineItem.LineThickness значение 1.5f
664           Записывает в LineItem.DashLength значение 3.0f
665           Записывает в LineItem.DashGap значение 3.0f
667           Вызывает InCanvas->DrawItem(LineItem)
670       Иначе
672         Объявляет — FCanvasDashedLineItem LineItem( TransformGizmo->InteractionScreenObjectPos2D, TransformGizmo->InteractionScreenCurrPos);
673         Вызывает LineItem.SetColor(InteractionStartColor)
674         Записывает в LineItem.LineThickness значение 1.5f
675         Записывает в LineItem.DashLength значение 3.0f
676         Записывает в LineItem.DashGap значение 3.0f
678         Вызывает InCanvas->DrawItem(LineItem)
682     Выходит из ближайшего цикла или switch — break;
684   Ветка EGizmoTransformMode::Max
685   Ветка EGizmoTransformMode::None
686   Ветка default
687     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1032711"></a>

## UTransformGizmoDebug::DrawCanvas::__anon83a952b40202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.cpp, строка 472 · function

```
UTransformGizmoDebug::DrawCanvas::__anon83a952b40202(const FString& InString, const int32 RowOffset = 0, const FLinearColor& InColor = FLinearColor::Yellow)
```

Лямбда AST · строки 472–481

```
471 Захват лямбды — [&ViewSize, InCanvas]
473 Объявляет — FCanvasTextItem TextItem( FVector2D(LabelPadding * 2.0f, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(RowOffset + 1))), FText::FromString(InString), GEngine->GetMediumFont(), InColor);
479 Вызывает TextItem.EnableShadow(FLinearColor::Black, FVector2D(1.0f, 1.0f))
480 Вызывает TextItem.Draw(InCanvas)
```

<a id="sym-1032712"></a>

## UTransformGizmoDebug::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.cpp, строка 691 · function

```
void UTransformGizmoDebug::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor) const
```

AST · строки 691–704

```
695 Объявляет — const UEditorTRSGizmo* TransformGizmo = UE::Editor::InteractiveToolsFramework::Internal::GetVariantAsGizmo<UEditorTRSGizmo>(InObject);
696 Если (!ensure(TransformGizmo) || !ensure(InDebugProvider) || !ensure(InRenderAPI))
700   Завершает вызов без значения
703 Вызывает InDebugProvider->DrawHitGeometry(FGizmoDebugObjectVariant(TInPlaceType<const UGizmoElementBase*>(), TransformGizmo->GizmoElementRoot), InRenderAPI, InRenderState, InColor)
```

<a id="sym-1032713"></a>

## UTransformGizmoDebug::GetSupportedClass

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.h, строка 24 · prototype

```
TSubclassOf<UObject> UTransformGizmoDebug::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032707)

<a id="sym-1032714"></a>

## UTransformGizmoDebug::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.h, строка 25 · prototype

```
void UTransformGizmoDebug::Draw(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032708)

<a id="sym-1032715"></a>

## UTransformGizmoDebug::DrawCanvas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.h, строка 26 · prototype

```
void UTransformGizmoDebug::DrawCanvas(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FGizmoDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032710)

<a id="sym-1032716"></a>

## UTransformGizmoDebug::DrawHitGeometry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Debug/TransformGizmoDebug.h, строка 27 · prototype

```
void UTransformGizmoDebug::DrawHitGeometry(const FGizmoDebugObjectVariant & InObject,const UGizmoDebugProvider * InDebugProvider,IToolsContextRenderAPI * InRenderAPI,const UGizmoElementBase::FRenderTraversalState & InRenderState,const FLinearColor & InColor=FLinearColor::Yellow.CopyWithNewOpacity (0.5)) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032712)

<a id="sym-1032717"></a>

## UEditorGizmoElementHitMultiTarget::UEditorGizmoElementHitMultiTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 9 · function

```
UEditorGizmoElementHitMultiTarget::UEditorGizmoElementHitMultiTarget()
```

AST · строки 9–78

```
12 Записывает в StateRules значение { FStateRule { EGizmoElementInteractionState::None, false, 0, { EGizmoElementInteractionState::Hovering, EGizmoElementInteractionState::Subdued, EGizmoElementInteractionState::Selected, // When switching modes, we can immediately select the "default parts" for that mode } }, FStateRule { EGizmoElementInteractionState::Hovering, true, 3, { EGizmoElementInteractionState::None, EGizmoElementInteractionState::Interacting, EGizmoElementInteractionState::Selected } }, FStateRule { EGizmoElementInteractionState::Interacting, true, 4, { EGizmoElementInteractionState::None, EGizmoElementInteractionState::Hovering, EGizmoElementInteractionState::Selected }, { }, { EGizmoElementInteractionState::Selected }, false }, FStateRule { EGizmoElementInteractionState::Selected, true, 2, { EGizmoElementInteractionState::None, EGizmoElementInteractionState::Hovering, EGizmoElementInteractionState::Interacting } }, FStateRule { EGizmoElementInteractionState::Subdued, false, 1, { EGizmoElementInteractionState::None }, { // A Subdued part should never be selected EGizmoElementInteractionState::Selected }, }, }
```

<a id="sym-1032718"></a>

## UEditorGizmoElementHitMultiTarget::IsHit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 80 · function

```
FInputRayHit UEditorGizmoElementHitMultiTarget::IsHit(const FInputDeviceRay & ClickPos) const
```

AST · строки 80–104

```
83 Если (GizmoElement && GizmoViewContext && GizmoTransformProxy && (!Condition || Condition(ClickPos)))
85   Объявляет — const FTransform LineTraceTransform = TransformAdjuster.IsValid() ? TransformAdjuster->GetAdjustedComponentToWorld(*GizmoViewContext, GizmoTransformProxy->GetTransform()) : GizmoTransformProxy->GetTransform();
90   Объявляет — UGizmoElementBase::FLineTraceTraversalState LineTraceState;
91   Вызывает LineTraceState.Initialize(GizmoViewContext, LineTraceTransform)
92   Записывает в LineTraceState.HitSortType значение EGizmoElementHitSortType::PriorityThenSurfaceThenClosest
94   Объявляет — UGizmoElementBase::FLineTraceOutput LineTraceOutput;
95   Возвращает GizmoElement->LineTrace( GizmoViewContext, LineTraceState, ClickPos.WorldRay.Origin, ClickPos.WorldRay.Direction, LineTraceOutput)
103 Возвращает FInputRayHit()
```

<a id="sym-1032719"></a>

## UEditorGizmoElementHitMultiTarget::UpdateHoverState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 106 · function

```
void UEditorGizmoElementHitMultiTarget::UpdateHoverState(bool bInIsHovering,uint32 PartIdentifier)
```

AST · строки 106–131

```
108 Если (!GizmoElement)
110   Завершает вызов без значения
113 Если (bInIsHovering)
115   Вызывает GizmoElement->UpdatePartInteractionState(EGizmoElementInteractionState::Hovering, PartIdentifier, bAllowMultiElementParts)
117 Иначе
119   Объявляет — TOptional<EGizmoElementInteractionState> CurrentState = GizmoElement->GetPartInteractionState(PartIdentifier);
120   Если (CurrentState.IsSet() && CurrentState.GetValue() == EGizmoElementInteractionState::Interacting)
123     Завершает вызов без значения
126   Объявляет — const bool bPartIsSelected = IsPartSelected(PartIdentifier);
127   Объявляет — const EGizmoElementInteractionState NextState = bPartIsSelected ? EGizmoElementInteractionState::Selected : EGizmoElementInteractionState::None;
129   Вызывает GizmoElement->UpdatePartInteractionState(NextState, PartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1032720"></a>

## UEditorGizmoElementHitMultiTarget::UpdateInteractingState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 133 · function

```
void UEditorGizmoElementHitMultiTarget::UpdateInteractingState(bool bInteracting,uint32 InPartIdentifier)
```

AST · строки 133–150

```
135 Если (!GizmoElement)
137   Завершает вызов без значения
140 Если (bInteracting)
142   Вызывает GizmoElement->UpdatePartInteractionState(EGizmoElementInteractionState::Interacting, InPartIdentifier, bAllowMultiElementParts)
144 Иначе
146   Объявляет — const bool bPartIsSelected = IsPartSelected(InPartIdentifier);
147   Объявляет — const EGizmoElementInteractionState NextState = bPartIsSelected ? EGizmoElementInteractionState::Selected : EGizmoElementInteractionState::None;
148   Вызывает GizmoElement->UpdatePartInteractionState(NextState, InPartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1032721"></a>

## UEditorGizmoElementHitMultiTarget::UpdateSelectedState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 152 · function

```
void UEditorGizmoElementHitMultiTarget::UpdateSelectedState(bool bSelected,uint32 InPartIdentifier)
```

AST · строки 152–179

```
154 Если (!GizmoElement)
156   Завершает вызов без значения
159 Объявляет — const EGizmoElementInteractionState NextState = bSelected ? EGizmoElementInteractionState::Selected : EGizmoElementInteractionState::None;
160 Вызывает SetPartSelected(InPartIdentifier, bSelected)
162 Если (bSelected)
165   Объявляет — TOptional<EGizmoElementInteractionState> CurrentState = GizmoElement->GetPartInteractionState(InPartIdentifier);
166   Если (CurrentState.IsSet())
168     Объявляет — const uint32 CurrentStatePriority = StateRules[static_cast<uint32>(CurrentState.GetValue())].Priority;
169     Объявляет — const uint32 SelectedStatePriority = StateRules[static_cast<uint32>(EGizmoElementInteractionState::Selected)].Priority;
171     Если (CurrentStatePriority > SelectedStatePriority)
173       Завершает вызов без значения
178 Вызывает GizmoElement->UpdatePartInteractionState(NextState, InPartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1032722"></a>

## UEditorGizmoElementHitMultiTarget::UpdateSubdueState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 181 · function

```
void UEditorGizmoElementHitMultiTarget::UpdateSubdueState(bool bSubdued,uint32 InPartIdentifier)
```

AST · строки 181–197

```
183 Если (!GizmoElement)
185   Завершает вызов без значения
188 Объявляет — const EGizmoElementInteractionState NextState = bSubdued ? EGizmoElementInteractionState::Subdued : EGizmoElementInteractionState::None;
191 Если (bSubdued)
193   Вызывает SetPartSelected(InPartIdentifier, false)
196 Вызывает GizmoElement->UpdatePartInteractionState(NextState, InPartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1032723"></a>

## UEditorGizmoElementHitMultiTarget::SetUsePriorityHitTesting

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 199 · function

```
void UEditorGizmoElementHitMultiTarget::SetUsePriorityHitTesting(const bool bInUsePriorityHitTesting)
```

Выполняет присваивание bUsePriorityHitTesting из bInUsePriorityHitTesting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bUsePriorityHitTesting значение bInUsePriorityHitTesting
```

<a id="sym-1032724"></a>

## UEditorGizmoElementHitMultiTarget::GetUsePriorityHitTesting

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 204 · function

```
bool UEditorGizmoElementHitMultiTarget::GetUsePriorityHitTesting() const
```

AST · строки 204–207

```
206 Возвращает bUsePriorityHitTesting
```

<a id="sym-1032725"></a>

## UEditorGizmoElementHitMultiTarget::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 209 · function

```
UEditorGizmoElementHitMultiTarget * UEditorGizmoElementHitMultiTarget::Construct(UGizmoElementBase * InGizmoElement,UGizmoViewContext * InGizmoViewContext,UObject * Outer)
```

AST · строки 209–215

```
211 Объявляет — UEditorGizmoElementHitMultiTarget* NewHitTarget = NewObject<UEditorGizmoElementHitMultiTarget>(Outer);
212 Записывает в NewHitTarget->GizmoElement значение InGizmoElement
213 Записывает в NewHitTarget->GizmoViewContext значение InGizmoViewContext
214 Возвращает NewHitTarget
```

<a id="sym-1032726"></a>

## UEditorGizmoElementHitMultiTarget::IsPartSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 217 · function

```
bool UEditorGizmoElementHitMultiTarget::IsPartSelected(uint32 InPartIdentifier) const
```

AST · строки 217–220

```
219 Возвращает PartSelectionState.IsValidIndex(InPartIdentifier) && PartSelectionState[InPartIdentifier]
```

<a id="sym-1032727"></a>

## UEditorGizmoElementHitMultiTarget::SetPartSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.cpp, строка 222 · function

```
void UEditorGizmoElementHitMultiTarget::SetPartSelected(uint32 InPartIdentifier,const bool bInSelected)
```

AST · строки 222–230

```
224 Если (!PartSelectionState.IsValidIndex(InPartIdentifier))
226   Вызывает PartSelectionState.SetNum(InPartIdentifier + 1, false)
229 Записывает в PartSelectionState[InPartIdentifier] значение bInSelected
```

<a id="sym-1032728"></a>

## UEditorGizmoElementHitMultiTarget::UEditorGizmoElementHitMultiTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 20 · prototype

```
UEditorGizmoElementHitMultiTarget::UEditorGizmoElementHitMultiTarget()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032717)

<a id="sym-1032729"></a>

## UEditorGizmoElementHitMultiTarget::IsHit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 23 · prototype

```
FInputRayHit UEditorGizmoElementHitMultiTarget::IsHit(const FInputDeviceRay & ClickPos) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032718)

Комментарий исходника

```
Performs a ray hit test against the gizmo element hierarchy, respecting priority hit testing when enabled.
```

<a id="sym-1032730"></a>

## UEditorGizmoElementHitMultiTarget::UpdateHoverState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 26 · prototype

```
void UEditorGizmoElementHitMultiTarget::UpdateHoverState(bool bHovering,uint32 InPartIdentifier)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032719)

Комментарий исходника

```
Updates the hover state for the given part, applying state transition rules.
```

<a id="sym-1032731"></a>

## UEditorGizmoElementHitMultiTarget::UpdateInteractingState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 29 · prototype

```
void UEditorGizmoElementHitMultiTarget::UpdateInteractingState(bool bInteracting,uint32 InPartIdentifier)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032720)

Комментарий исходника

```
Updates the interacting (active drag) state for the given part, applying state transition rules.
```

<a id="sym-1032732"></a>

## UEditorGizmoElementHitMultiTarget::UpdateSelectedState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 32 · prototype

```
void UEditorGizmoElementHitMultiTarget::UpdateSelectedState(bool bSelected,uint32 InPartIdentifier)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032721)

Комментарий исходника

```
Updates the selected state for the given part, applying state transition rules.
```

<a id="sym-1032733"></a>

## UEditorGizmoElementHitMultiTarget::UpdateSubdueState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 35 · prototype

```
void UEditorGizmoElementHitMultiTarget::UpdateSubdueState(bool bSubdued,uint32 InPartIdentifier)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032722)

Комментарий исходника

```
Updates the subdued (dimmed) state for the given part, applying state transition rules.
```

<a id="sym-1032734"></a>

## UEditorGizmoElementHitMultiTarget::SetUsePriorityHitTesting

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 38 · prototype

```
void UEditorGizmoElementHitMultiTarget::SetUsePriorityHitTesting(const bool bInUsePriorityHitTesting)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032723)

Комментарий исходника

```
Sets whether priority-based hit testing is used (closer/more specific elements take precedence).
```

<a id="sym-1032735"></a>

## UEditorGizmoElementHitMultiTarget::GetUsePriorityHitTesting

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 41 · prototype

```
bool UEditorGizmoElementHitMultiTarget::GetUsePriorityHitTesting() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032724)

Комментарий исходника

```
Returns whether priority-based hit testing is enabled.
```

<a id="sym-1032736"></a>

## UEditorGizmoElementHitMultiTarget::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 50 · prototype

```
UEditorGizmoElementHitMultiTarget * UEditorGizmoElementHitMultiTarget::Construct(UGizmoElementBase * InGizmoElement,UGizmoViewContext * InGizmoViewContext,UObject * Outer=(UObject *)GetTransientPackage ())
```

[Разбор связанной реализации](symbols-1033.md#sym-1032725)

Комментарий исходника

```
Factory method to create and initialize a hit multi-target for the given gizmo element.
@param InGizmoElement The root gizmo element to test hits against.
@param InGizmoViewContext The view context providing camera/viewport information.
@param Outer The outer object for the new instance.
```

<a id="sym-1032737"></a>

## UEditorGizmoElementHitMultiTarget::IsPartSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 57 · prototype

```
bool UEditorGizmoElementHitMultiTarget::IsPartSelected(uint32 InPartIdentifier) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032726)

Комментарий исходника

```
Returns whether the given part is currently in the selected state.
```

<a id="sym-1032738"></a>

## UEditorGizmoElementHitMultiTarget::SetPartSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementHitMultiTarget.h, строка 60 · prototype

```
void UEditorGizmoElementHitMultiTarget::SetPartSelected(uint32 InPartIdentifier,const bool bInSelected)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032727)

Комментарий исходника

```
Sets the selected state for the given part, updating the PartSelectionState bit array.
```

<a id="sym-1032739"></a>

## UE::Editor::InteractiveToolsFramework::IPlaneProvider::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementInterfaces.cpp, строка 7 · function

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::IPlaneProvider::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const FRotationContext & InRotationContext,const EAxisList::Type InAxisList) const
```

Возвращает результат MakePlane с аргументами InTransform, InViewContext, InCoordinateSystem, InAxisList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–16

```
15 Возвращает MakePlane(InTransform, InViewContext, InCoordinateSystem, InAxisList)
```

<a id="sym-1032740"></a>

## UE::Editor::InteractiveToolsFramework::IPlaneProvider::~IPlaneProvider

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementInterfaces.h, строка 20 · prototype

```
UE::Editor::InteractiveToolsFramework::IPlaneProvider::~IPlaneProvider()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1032741"></a>

## UE::Editor::InteractiveToolsFramework::IPlaneProvider::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementInterfaces.h, строка 26 · prototype

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::IPlaneProvider::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList=EAxisList::None) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1032742"></a>

## UE::Editor::InteractiveToolsFramework::IPlaneProvider::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementInterfaces.h, строка 32 · prototype

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::IPlaneProvider::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const FRotationContext & InRotationContext,const EAxisList::Type InAxisList=EAxisList::None) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032739)

Комментарий исходника

```
Creates a plane from the given parameters, transformed into the provided coordinate space using the rotation context.
The implementer *may* dictate and thus ignore the given AxisList. Implementers that require it should handle cases where an invalid value is passed to it.
```

<a id="sym-1032743"></a>

## UE::Editor::InteractiveToolsFramework::Private::EditorGizmoElementSharedLocals::GetValueForState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 14 · function

```
const ValueType & UE::Editor::InteractiveToolsFramework::Private::EditorGizmoElementSharedLocals::GetValueForState(const StructType & InPerStateValue,const EGizmoElementInteractionState InState)
```

Границы Ctags · строки 14–34

```
16 Выбор ветви — switch (InState)
18   Ветка EGizmoElementInteractionState::Hovering
19     Возвращает InPerStateValue.GetHoverValue()
21   Ветка EGizmoElementInteractionState::Interacting
22     Возвращает InPerStateValue.GetInteractValue()
24   Ветка EGizmoElementInteractionState::Selected
25     Возвращает InPerStateValue.GetSelectValue()
27   Ветка EGizmoElementInteractionState::Subdued
28     Возвращает InPerStateValue.GetSubdueValue()
30   Ветка EGizmoElementInteractionState::None
31   Ветка default
32     Возвращает InPerStateValue.GetDefaultValue()
```

<a id="sym-1032744"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 37 · function

```
void UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(UGizmoElementBase * InElement,const FGizmoPerStateValueMaterialVariant & InMaterials)
```

AST · строки 37–84

```
39 Если (!ensure(InElement))
41   Завершает вызов без значения
45 Объявляет — auto GetFirstValidMaterial = [&](const FGizmoMaterialVariant& InMaterialVariants) -> UMaterialInterface* { if (InMaterialVariants.Solid) { return InMaterialVariants.Solid.Get(); } if (InMaterialVariants.Translucent) { return InMaterialVariants.Translucent.Get(); } return nullptr; };
60 Если (InMaterials.Default.IsSet())
62   Вызывает InElement->SetMaterial(GetFirstValidMaterial(InMaterials.Default.GetValue()))
65 Если (InMaterials.Hover.IsSet())
67   Вызывает InElement->SetHoverMaterial(GetFirstValidMaterial(InMaterials.Hover.GetValue()))
70 Если (InMaterials.Select.IsSet())
72   Вызывает InElement->SetSelectMaterial(GetFirstValidMaterial(InMaterials.Select.GetValue()))
75 Если (InMaterials.Interact.IsSet())
77   Вызывает InElement->SetInteractMaterial(GetFirstValidMaterial(InMaterials.Interact.GetValue()))
80 Если (InMaterials.Subdue.IsSet())
82   Вызывает InElement->SetSubdueMaterial(GetFirstValidMaterial(InMaterials.Subdue.GetValue()))
```

<a id="sym-1032745"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement::__anon49633c030102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 46 · function

```
UMaterialInterface * UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement::__anon49633c030102(const FGizmoMaterialVariant& InMaterialVariants)
```

Лямбда AST · строки 46–58

```
45 Захват лямбды — [&]
47 Если (InMaterialVariants.Solid)
49   Возвращает InMaterialVariants.Solid.Get()
52 Если (InMaterialVariants.Translucent)
54   Возвращает InMaterialVariants.Translucent.Get()
57 Возвращает nullptr
```

<a id="sym-1032746"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 86 · function

```
void UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides(FGizmoMaterialVariant & InMaterialToOverride,const FGizmoMaterialVariant & InMaterialToOverrideFrom)
```

AST · строки 86–90

```
88 Записывает в InMaterialToOverride.Solid значение InMaterialToOverrideFrom.Solid ? InMaterialToOverrideFrom.Solid : InMaterialToOverride.Solid
89 Записывает в InMaterialToOverride.Translucent значение InMaterialToOverrideFrom.Translucent ? InMaterialToOverrideFrom.Translucent : InMaterialToOverride.Translucent
```

<a id="sym-1032747"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 92 · function

```
void UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides(FGizmoPerStateValueMaterialVariant & InMaterialsToOverride,const FGizmoPerStateValueMaterialVariant & InMaterialsToOverrideFrom)
```

AST · строки 92–112

```
94 Объявляет — auto ApplyOverride = [&](TOptional<FGizmoMaterialVariant>& InMaterialToOverride, const TOptional<FGizmoMaterialVariant>& InMaterialToOverrideFrom) { if (InMaterialToOverrideFrom.IsSet()) { if (!InMaterialToOverride.IsSet()) { InMaterialToOverride.Emplace(); } ApplyMaterialOverrides(InMaterialToOverride.GetValue(), InMaterialToOverrideFrom.GetValue()); } };
107 Вызывает ApplyOverride(InMaterialsToOverride.Default, InMaterialsToOverrideFrom.Default)
108 Вызывает ApplyOverride(InMaterialsToOverride.Hover, InMaterialsToOverrideFrom.Hover)
109 Вызывает ApplyOverride(InMaterialsToOverride.Select, InMaterialsToOverrideFrom.Select)
110 Вызывает ApplyOverride(InMaterialsToOverride.Interact, InMaterialsToOverrideFrom.Interact)
111 Вызывает ApplyOverride(InMaterialsToOverride.Subdue, InMaterialsToOverrideFrom.Subdue)
```

<a id="sym-1032748"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides::__anon49633c030202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 95 · function

```
UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides::__anon49633c030202(TOptional<FGizmoMaterialVariant>& InMaterialToOverride, const TOptional<FGizmoMaterialVariant>& InMaterialToOverrideFrom)
```

Лямбда AST · строки 95–105

```
94 Захват лямбды — [&]
96 Если (InMaterialToOverrideFrom.IsSet())
98   Если (!InMaterialToOverride.IsSet())
100     Вызывает InMaterialToOverride.Emplace()
103   Вызывает ApplyMaterialOverrides(InMaterialToOverride.GetValue(), InMaterialToOverrideFrom.GetValue())
```

<a id="sym-1032749"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorsToElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 114 · function

```
void UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(UGizmoElementBase * InElement,const FGizmoPerStateValueLinearColor & InColors)
```

AST · строки 114–145

```
116 Если (!ensure(InElement))
118   Завершает вызов без значения
121 Если (InColors.Default.IsSet())
123   Вызывает InElement->SetVertexColor(InColors.Default.GetValue())
126 Если (InColors.Hover.IsSet())
128   Вызывает InElement->SetHoverVertexColor(InColors.Hover.GetValue())
131 Если (InColors.Select.IsSet())
133   Вызывает InElement->SetSelectVertexColor(InColors.Select.GetValue())
136 Если (InColors.Interact.IsSet())
138   Вызывает InElement->SetInteractVertexColor(InColors.Interact.GetValue())
141 Если (InColors.Subdue.IsSet())
143   Вызывает InElement->SetSubdueVertexColor(InColors.Subdue.GetValue())
```

<a id="sym-1032750"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorsToElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 147 · function

```
void UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(UGizmoElementLineBase * InElement,const FGizmoPerStateValueLinearColor & InColors)
```

AST · строки 147–178

```
149 Если (!ensure(InElement))
151   Завершает вызов без значения
154 Если (InColors.Default.IsSet())
156   Вызывает InElement->SetLineColor(InColors.Default.GetValue())
159 Если (InColors.Hover.IsSet())
161   Вызывает InElement->SetHoverLineColor(InColors.Hover.GetValue())
164 Если (InColors.Select.IsSet())
166   Вызывает InElement->SetSelectLineColor(InColors.Select.GetValue())
169 Если (InColors.Interact.IsSet())
171   Вызывает InElement->SetInteractLineColor(InColors.Interact.GetValue())
174 Если (InColors.Subdue.IsSet())
176   Вызывает InElement->SetSubdueLineColor(InColors.Subdue.GetValue())
```

<a id="sym-1032751"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorOverrides

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 180 · function

```
void UE::Editor::InteractiveToolsFramework::ApplyColorOverrides(FGizmoPerStateValueLinearColor & InColorsToOverride,const FGizmoPerStateValueLinearColor & InColorsToOverrideFrom)
```

AST · строки 180–200

```
182 Объявляет — auto ApplyOverride = [&](TOptional<FLinearColor>& InColorToOverride, const TOptional<FLinearColor>& InColorToOverrideFrom) { if (InColorToOverrideFrom.IsSet()) { if (!InColorToOverride.IsSet()) { InColorToOverride.Emplace(); } InColorToOverride.Emplace(InColorToOverrideFrom.GetValue()); } };
195 Вызывает ApplyOverride(InColorsToOverride.Default, InColorsToOverrideFrom.Default)
196 Вызывает ApplyOverride(InColorsToOverride.Hover, InColorsToOverrideFrom.Hover)
197 Вызывает ApplyOverride(InColorsToOverride.Select, InColorsToOverrideFrom.Select)
198 Вызывает ApplyOverride(InColorsToOverride.Interact, InColorsToOverrideFrom.Interact)
199 Вызывает ApplyOverride(InColorsToOverride.Subdue, InColorsToOverrideFrom.Subdue)
```

<a id="sym-1032752"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorOverrides::__anon49633c030302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 183 · function

```
UE::Editor::InteractiveToolsFramework::ApplyColorOverrides::__anon49633c030302(TOptional<FLinearColor>& InColorToOverride, const TOptional<FLinearColor>& InColorToOverrideFrom)
```

Лямбда AST · строки 183–193

```
182 Захват лямбды — [&]
184 Если (InColorToOverrideFrom.IsSet())
186   Если (!InColorToOverride.IsSet())
188     Вызывает InColorToOverride.Emplace()
191   Вызывает InColorToOverride.Emplace(InColorToOverrideFrom.GetValue())
```

<a id="sym-1032753"></a>

## FGizmoPerStateValueMaterialVariant::GetValueForState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 208 · function

```
const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetValueForState(const EGizmoElementInteractionState InState) const
```

Границы Ctags · строки 208–211

```
210 Возвращает UE::Editor::InteractiveToolsFramework::Private::EditorGizmoElementSharedLocals::GetValueForState<FGizmoPerStateValueMaterialVariant, const FGizmoMaterialVariant&>(*this, InState)
```

<a id="sym-1032754"></a>

## FGizmoPerStateValueMaterialVariant::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementShared.cpp, строка 213 · function

```
const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetDefaultValue() const
```

Границы Ctags · строки 213–217

```
215 Объявляет — static FGizmoMaterialVariant DefaultValue;
216 Возвращает Default.Get(DefaultValue)
```

<a id="sym-1032755"></a>

## UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::FTransformGizmoScaleAdjuster

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 13 · function

```
UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::FTransformGizmoScaleAdjuster(const IToolsContextQueriesAPI * InQueriesAPI,const TWeakInterfacePtr<ITransformGizmoSource> & InTransformGizmoSource)
```

AST · строки 13–22

```
16 Инициализирует — : QueriesAPI(InQueriesAPI) , TransformGizmoSource(InTransformGizmoSource)
19 Вызывает ensureAlways(InQueriesAPI)
```

<a id="sym-1032756"></a>

## UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::GetAdjustedComponentToWorld

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 24 · function

```
FTransform UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::GetAdjustedComponentToWorld(const GizmoRenderingUtil::ISceneViewInterface & InView,const FTransform & InCurrentComponentToWorld)
```

AST · строки 24–50

```
26 Объявляет — const float Scale = TransformGizmoSource.IsValid() ? TransformGizmoSource->GetGizmoScale() : 1.0f;
28 Объявляет — auto GetCoordinateSystem = [&]() { if (TransformGizmoSource.IsValid()) { return TransformGizmoSource->GetGizmoCoordSystemSpace(); } return QueriesAPI ? QueriesAPI->GetCurrentCoordinateSystem() : EToolContextCoordinateSystem::World; };
38 Объявляет — const bool bIsLocalCoordinateSpace = GetCoordinateSystem() == EToolContextCoordinateSystem::Local;
41 Объявляет — FTransform AdjustedTransform(InCurrentComponentToWorld.GetTranslation());
42 Если (bIsLocalCoordinateSpace)
44   Вызывает AdjustedTransform.SetRotation(InCurrentComponentToWorld.GetRotation())
47 Вызывает AdjustedTransform.SetScale3D(FVector(Scale))
49 Возвращает AdjustedTransform
```

<a id="sym-1032757"></a>

## UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::GetAdjustedComponentToWorld::__anonaaa52b800102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 29 · function

```
UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster::GetAdjustedComponentToWorld::__anonaaa52b800102()
```

Лямбда AST · строки 29–36

```
28 Захват лямбды — [&]
30 Если (TransformGizmoSource.IsValid())
32   Возвращает TransformGizmoSource->GetGizmoCoordSystemSpace()
35 Возвращает QueriesAPI ? QueriesAPI->GetCurrentCoordinateSystem() : EToolContextCoordinateSystem::World
```

<a id="sym-1032758"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetAxisIndex

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 52 · function

```
int32 UE::Editor::InteractiveToolsFramework::Internal::GetAxisIndex(const EAxisList::Type InAxisList)
```

AST · строки 52–71

```
54 Выбор ветви — switch (InAxisList)
56   Ветка EAxisList::X
57   Ветка EAxisList::Left
58     Возвращает 0
60   Ветка EAxisList::Y
61   Ветка EAxisList::Up
62     Возвращает 1
64   Ветка EAxisList::Z
65   Ветка EAxisList::Forward
66     Возвращает 2
68   Ветка default
69     Возвращает INDEX_NONE
```

<a id="sym-1032759"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeScreenAlignedPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 73 · function

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::MakeScreenAlignedPlane(const FVector & InPlaneOrigin,const UGizmoViewContext * InViewContext)
```

AST · строки 73–83

```
77 Объявляет — const FVector PlaneNormal = -InViewContext->GetViewDirection();
78 Объявляет — const FVector PlaneUp = InViewContext->GetViewUp();
79 Объявляет — const FVector PlaneSide = -InViewContext->GetViewRight();
81 Объявляет — using namespace UE::InteractiveToolsFramework;
82 Возвращает MakePlaneFrame(InPlaneOrigin, PlaneNormal, PlaneUp, PlaneSide)
```

<a id="sym-1032760"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 85 · function

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlane(const FTransform & InTransform,const EToolContextCoordinateSystem InCoordinateSystem,const FVector & InForwardDirection,const FVector & InUpDirection,const FVector & InSideDirection)
```

AST · строки 85–103

```
87 Объявляет — const FVector PlaneOrigin = InTransform.GetLocation();
89 Объявляет — FVector PlaneNormal = InForwardDirection;
90 Объявляет — FVector PlaneUp = InUpDirection;
91 Объявляет — FVector PlaneSide = InSideDirection;
93 Объявляет — const bool bIsLocal = InCoordinateSystem == EToolContextCoordinateSystem::Local;
94 Если (bIsLocal)
96   Записывает в PlaneNormal значение InTransform.TransformVectorNoScale(PlaneNormal)
97   Записывает в PlaneUp значение InTransform.TransformVectorNoScale(PlaneUp)
98   Записывает в PlaneSide значение InTransform.TransformVectorNoScale(PlaneSide)
101 Объявляет — using namespace UE::InteractiveToolsFramework;
102 Возвращает MakePlaneFrame(PlaneOrigin, PlaneNormal, PlaneUp, PlaneSide)
```

<a id="sym-1032761"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlaneForAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 105 · function

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlaneForAxisList(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList,const TFunctionRef<const UGizmoElementBox * (const EAxisList::Type InAxisList)> & InGetPlanarElementFunc,const TFunctionRef<const UE::Editor::InteractiveToolsFramework::IPlaneProvider * (const EAxisList::Type InAxisList)> & InGetAxisPlaneProvider)
```

AST · строки 105–164

```
113 Если (!InViewContext)
115   Возвращает Geometry::FFrame3d()
118 Объявляет — using namespace UE::InteractiveToolsFramework;
119 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
121 Объявляет — const FVector PlaneOrigin = InTransform.GetLocation();
123 Объявляет — FVector PlaneNormal = FVector::ForwardVector;
124 Объявляет — FVector PlaneUp = FVector::UpVector;
125 Объявляет — FVector PlaneSide = FVector::RightVector;
127 Объявляет — const bool bIsLocal = InCoordinateSystem == EToolContextCoordinateSystem::Local;
128 Объявляет — auto TransformAxis = [&](const FVector& InAxis) { if (bIsLocal) { return InTransform.TransformVectorNoScale(InAxis); } return InAxis; };
138 Если (IsAxisPlanar(InAxisList))
140   Если (const UGizmoElementBox* PlanarElement = InGetPlanarElementFunc(InAxisList))
142     Записывает в PlaneNormal значение PlanarElement->GetViewDependentAxis()
143     Записывает в PlaneUp значение PlanarElement->GetUpDirection()
144     Записывает в PlaneSide значение PlanarElement->GetSideDirection()
146     Записывает в PlaneNormal значение TransformAxis(PlaneNormal)
147     Записывает в PlaneUp значение TransformAxis(PlaneUp)
148     Записывает в PlaneSide значение TransformAxis(PlaneSide)
151 Иначе
151   Если (IsAxisSingular(InAxisList))
153     Если (const IPlaneProvider* AxisPlaneProvider = InGetAxisPlaneProvider(InAxisList))
155       Возвращает AxisPlaneProvider->MakePlane(InTransform, InViewContext, InCoordinateSystem, InAxisList)
158   Иначе
160     Возвращает MakeScreenAlignedPlane(PlaneOrigin, InViewContext)
163 Возвращает MakePlaneFrame(PlaneOrigin, PlaneNormal, PlaneUp, PlaneSide)
```

<a id="sym-1032762"></a>

## UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlaneForAxisList::__anonaaa52b800202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 129 · function

```
UE::Editor::InteractiveToolsFramework::Internal::MakeTransformedPlaneForAxisList::__anonaaa52b800202(const FVector& InAxis)
```

Лямбда AST · строки 129–136

```
128 Захват лямбды — [&]
130 Если (bIsLocal)
132   Возвращает InTransform.TransformVectorNoScale(InAxis)
135 Возвращает InAxis
```

<a id="sym-1032763"></a>

## UE::Editor::InteractiveToolsFramework::Internal::ModifyPlaneForView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 166 · function

```
Geometry::FFrame3d UE::Editor::InteractiveToolsFramework::Internal::ModifyPlaneForView(const Geometry::FFrame3d & InPlane,const UGizmoViewContext * InViewContext,FVector & OutDirectionToRemove)
```

AST · строки 166–194

```
171 Если (!InViewContext)
173   Возвращает InPlane
176 Объявляет — using namespace UE::InteractiveToolsFramework;
178 Объявляет — FVector PlaneNormal = FVector::ForwardVector;
179 Объявляет — FVector PlaneUp = FVector::UpVector;
180 Объявляет — FVector PlaneSide = FVector::RightVector;
181 Вызывает BreakPlaneFrame(InPlane, PlaneNormal, PlaneUp, PlaneSide)
183 Объявляет — const FVector ViewDirection = InViewContext->GetViewDirection();
184 Объявляет — const FVector::FReal UpDot = FMath::Abs(FVector::DotProduct(ViewDirection, PlaneUp));
185 Объявляет — const FVector::FReal SideDot = FMath::Abs(FVector::DotProduct(ViewDirection, PlaneSide));
187 Объявляет — const FVector PrimaryDirection = (UpDot > SideDot) ? PlaneUp : PlaneSide;
188 Записывает в OutDirectionToRemove значение (UpDot > SideDot) ? PlaneSide : PlaneUp
190 Объявляет — Geometry::FFrame3d ModifiedPlane = InPlane;
191 Вызывает ModifiedPlane.AlignAxis(0, PrimaryDirection)
193 Возвращает ModifiedPlane
```

<a id="sym-1032764"></a>

## UE::Editor::InteractiveToolsFramework::Internal::GetClockwiseAngleSignForAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoElementSharedInternal.cpp, строка 196 · function

```
int8 UE::Editor::InteractiveToolsFramework::Internal::GetClockwiseAngleSignForAxis(const EAxis::Type InAxis)
```

AST · строки 196–200

```
199 Возвращает InAxis == EAxis::Z ? 1 : -1
```

<a id="sym-1032765"></a>

## UE::Editor::GizmoMath::PlaceRectOutsideCircle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 13 · function

```
FBox2d UE::Editor::GizmoMath::PlaceRectOutsideCircle(const Geometry::FCircle2d & InCircle,const FBox2d & InRect)
```

AST · строки 13–37

```
15 Объявляет — const FVector2d RectCenter = InRect.GetCenter();
16 Объявляет — FVector2d CircleToRect = RectCenter - InCircle.Center;
18 Если (CircleToRect.IsNearlyZero())
21   Возвращает InRect
24 Записывает в CircleToRect значение CircleToRect.GetSafeNormal()
26 Объявляет — const FVector2d RectExtent = InRect.GetExtent();
27 Объявляет — const FVector2d NewRectCenter( FMath::Sign(CircleToRect.X) * RectExtent.X, FMath::Sign(CircleToRect.Y) * RectExtent.Y);
31 Объявляет — const FVector2d ClosestPointOnRect = RectCenter - NewRectCenter;
32 Объявляет — const FVector2d::FReal NewDistance = (ClosestPointOnRect - InCircle.Center).Size();
34 Объявляет — const FVector2d::FReal Delta = InCircle.Radius - NewDistance;
36 Возвращает InRect.ShiftBy(CircleToRect * Delta)
```

<a id="sym-1032766"></a>

## UE::Editor::GizmoMath::ClipLineToBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 39 · function

```
bool UE::Editor::GizmoMath::ClipLineToBox(const FVector2d & InLineStart,const FVector2d & InLineEnd,const FBox2d & InBox,FVector::FReal & OutClippedStart,FVector::FReal & OutClippedEnd)
```

AST · строки 39–112

```
41 Записывает в OutClippedStart значение 0.0
42 Записывает в OutClippedEnd значение 1.0
44 Объявляет — const FVector2d LineDelta = InLineEnd - InLineStart;
46 Объявляет — FVector2d::FReal ClippedStart = 0.0;
47 Объявляет — FVector2d::FReal ClippedEnd = 1.0;
49 Объявляет — auto Clip = [](const FVector2d::FReal& InDelta, const FVector2d::FReal& InOrigin, FVector2d::FReal& InOutStart, FVector2d::FReal& InOutEnd) -> bool { if (FMath::Abs(InDelta) <= UE_DOUBLE_SMALL_NUMBER) { // Parallel case, so accept if origin is inside return InOrigin >= 0.0; } const FVector2d::FReal CandidateParameter = InOrigin / InDelta; // Entering boundary, do we go beyond it?? if (InDelta < 0.0) { // Nope if (CandidateParameter > InOutEnd) { return false; } // Inside boundary/box, continue if (CandidateParameter > InOutStart) { InOutStart = CandidateParameter; } } // We're leaving the boundary, but did we start before it? else { // Nope if (CandidateParameter < InOutStart) { return false; } // Inside boundary/box, continue if (CandidateParameter < InOutEnd) { InOutEnd = CandidateParameter; } } // One or more intersections found return true; };
94 Если (Clip(-LineDelta.X, InLineStart.X - InBox.Min.X, ClippedStart, ClippedEnd) && Clip(+LineDelta.X, InBox.Max.X - InLineStart.X, ClippedStart, ClippedEnd) && Clip(-LineDelta.Y, InLineStart.Y - InBox.Min.Y, ClippedStart, ClippedEnd) && Clip(+LineDelta.Y, InBox.Max.Y - InLineStart.Y, ClippedStart, ClippedEnd))
100   Если (ClippedStart > ClippedEnd)
102     Возвращает false
105   Записывает в OutClippedStart значение ClippedStart
106   Записывает в OutClippedEnd значение ClippedEnd
108   Возвращает true
111 Возвращает false
```

<a id="sym-1032767"></a>

## UE::Editor::GizmoMath::ClipLineToBox::__anonb774d6ec0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 50 · function

```
bool UE::Editor::GizmoMath::ClipLineToBox::__anonb774d6ec0102(const FVector2d::FReal& InDelta, const FVector2d::FReal& InOrigin, FVector2d::FReal& InOutStart, FVector2d::FReal& InOutEnd)
```

Лямбда AST · строки 50–92

```
49 Захват лямбды — []
51 Если (FMath::Abs(InDelta) <= UE_DOUBLE_SMALL_NUMBER)
54   Возвращает InOrigin >= 0.0
57 Объявляет — const FVector2d::FReal CandidateParameter = InOrigin / InDelta;
60 Если (InDelta < 0.0)
63   Если (CandidateParameter > InOutEnd)
65     Возвращает false
69   Если (CandidateParameter > InOutStart)
71     Записывает в InOutStart значение CandidateParameter
75 Иначе
78   Если (CandidateParameter < InOutStart)
80     Возвращает false
84   Если (CandidateParameter < InOutEnd)
86     Записывает в InOutEnd значение CandidateParameter
91 Возвращает true
```

<a id="sym-1032768"></a>

## UE::Editor::GizmoMath::ComputePlaneToScreenMatrix

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 115 · function

```
bool UE::Editor::GizmoMath::ComputePlaneToScreenMatrix(const UGizmoViewContext * InView,const UE::Geometry::FFrame3d & InPlane,Geometry::FMatrix3d & OutPlaneToScreen)
```

AST · строки 115–190

```
120 Объявляет — using namespace UE::Geometry;
122 Объявляет — const FVector PlaneOrigin = InPlane.Origin;
123 Объявляет — FVector UnusedPlaneNormal;
124 Объявляет — FVector PlaneUp;
125 Объявляет — FVector PlaneSide;
126 Вызывает UE::InteractiveToolsFramework::BreakPlaneFrame(InPlane, UnusedPlaneNormal, PlaneUp, PlaneSide)
129 Объявляет — const FVector PlanePointBottomLeft = PlaneOrigin;
130 Объявляет — const FVector PlanePointBottomRight = PlaneOrigin + PlaneSide;
131 Объявляет — const FVector PlanePointTopLeft = PlaneOrigin + PlaneUp;
132 Объявляет — const FVector PlanePointTopRight = PlaneOrigin + PlaneSide + PlaneUp;
134 Объявляет — FVector2d PlanePointBottomLeft2D;
135 Объявляет — FVector2d PlanePointBottomRight2D;
136 Объявляет — FVector2d PlanePointTopLeft2D;
137 Объявляет — FVector2d PlanePointTopRight2D;
139 Объявляет — auto ProjectCorner = [InView](const FVector& InWorldPoint, FVector2d& OutPixel) { // ScreenToPixel reports invalid W, unlike WorldToPixel's (-1, -1) sentinel; a corner very // close to the camera plane can also project to a non-finite pixel coordinate. return InView->ScreenToPixel(InView->WorldToScreen(InWorldPoint), OutPixel) && !OutPixel.ContainsNaN(); };
146 Если (!ProjectCorner(PlanePointBottomLeft, PlanePointBottomLeft2D) || !ProjectCorner(PlanePointBottomRight, PlanePointBottomRight2D) || !ProjectCorner(PlanePointTopLeft, PlanePointTopLeft2D) || !ProjectCorner(PlanePointTopRight, PlanePointTopRight2D))
151   Возвращает false
157 Объявляет — const FVector2d RightEdgeAxis2D = PlanePointBottomRight2D - PlanePointTopRight2D;
158 Объявляет — const FVector2d TopEdgeAxis2D = PlanePointTopLeft2D - PlanePointTopRight2D;
161 Объявляет — const FVector2d DiagonalDifference2D = PlanePointBottomLeft2D - PlanePointBottomRight2D - PlanePointTopLeft2D + PlanePointTopRight2D;
163 Объявляет — FVector2d PerspectiveWarp2D = FVector2d::ZeroVector;
164 Объявляет — const double Denominator = FVector2d::DotProduct(RightEdgeAxis2D, TopEdgeAxis2D);
165 Если (!FMath::IsNearlyZero(Denominator))
167   Записывает в PerspectiveWarp2D.X значение FVector2d::DotProduct(DiagonalDifference2D, TopEdgeAxis2D) / Denominator
168   Записывает в PerspectiveWarp2D.Y значение FVector2d::DotProduct(RightEdgeAxis2D, DiagonalDifference2D) / Denominator
171 Объявляет — const FVector2d BottomRightToBottomLeft2D = (PlanePointBottomRight2D - PlanePointBottomLeft2D) + PerspectiveWarp2D.X * PlanePointBottomRight2D;
172 Объявляет — const FVector2d TopLeftToBottomLeft2D = (PlanePointTopLeft2D - PlanePointBottomLeft2D) + PerspectiveWarp2D.Y * PlanePointTopLeft2D;
175 Объявляет — const double SignedArea = BottomRightToBottomLeft2D.X * TopLeftToBottomLeft2D.Y - BottomRightToBottomLeft2D.Y * TopLeftToBottomLeft2D.X;
178 Если (!FMath::IsFinite(SignedArea) || FMath::IsNearlyZero(SignedArea) || BottomRightToBottomLeft2D.IsNearlyZero() || TopLeftToBottomLeft2D.IsNearlyZero())
180   Возвращает false
183 Записывает в OutPlaneToScreen значение FMatrix3d( BottomRightToBottomLeft2D.X, TopLeftToBottomLeft2D.X, PlanePointBottomLeft2D.X, BottomRightToBottomLeft2D.Y, TopLeftToBottomLeft2D.Y, PlanePointBottomLeft2D.Y, PerspectiveWarp2D.X, PerspectiveWarp2D.Y, 1.0)
189 Возвращает true
```

<a id="sym-1032769"></a>

## UE::Editor::GizmoMath::ComputePlaneToScreenMatrix::__anonb774d6ec0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 140 · function

```
UE::Editor::GizmoMath::ComputePlaneToScreenMatrix::__anonb774d6ec0202(const FVector& InWorldPoint, FVector2d& OutPixel)
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — [InView]
143 Возвращает InView->ScreenToPixel(InView->WorldToScreen(InWorldPoint), OutPixel) && !OutPixel.ContainsNaN()
```

<a id="sym-1032770"></a>

## UE::Editor::GizmoMath::ComputeScreenPointToPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 203 · function

```
bool UE::Editor::GizmoMath::ComputeScreenPointToPlane(const UGizmoViewContext * InView,const FVector2D & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FScreenToPlaneLocalResult & OutResult)
```

AST · строки 203–238

```
209 Объявляет — using namespace UE::Geometry;
211 Объявляет — FMatrix3d PlaneToScreen;
212 Если (!ComputePlaneToScreenMatrix(InView, InPlane, PlaneToScreen))
214   Возвращает false
220 Объявляет — const FVector PointOnPlane = PlaneToScreen.Inverse() * FVector(InScreenPoint.X, InScreenPoint.Y, 1.0);
221 Если (PointOnPlane.ContainsNaN() || PointOnPlane.IsNearlyZero())
223   Возвращает false
226 Записывает в OutResult.PlaneOrigin значение InPlane.Origin
228 Объявляет — FVector UnusedPlaneNormal;
229 Вызывает UE::InteractiveToolsFramework::BreakPlaneFrame(InPlane, UnusedPlaneNormal, OutResult.PlaneUp, OutResult.PlaneSide)
231 Записывает в OutResult.DirectionToProjectedPoint значение (PointOnPlane.X * OutResult.PlaneSide) + (PointOnPlane.Y * OutResult.PlaneUp)
232 Если (OutResult.DirectionToProjectedPoint.ContainsNaN() || OutResult.DirectionToProjectedPoint.IsNearlyZero())
234   Возвращает false
237 Возвращает true
```

<a id="sym-1032771"></a>

## UE::Editor::GizmoMath::ComputeProjectedPointOnPlaneFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 240 · function

```
bool UE::Editor::GizmoMath::ComputeProjectedPointOnPlaneFromScreen(const UGizmoViewContext * InView,const FVector2d & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FVector & OutPoint)
```

AST · строки 240–256

```
246 Объявляет — FScreenToPlaneLocalResult ScreenToPlaneResult;
247 Если (!ComputeScreenPointToPlane(InView, InScreenPoint, InPlane, ScreenToPlaneResult))
249   Возвращает false
253 Записывает в OutPoint значение ScreenToPlaneResult.DirectionToProjectedPoint + ScreenToPlaneResult.PlaneOrigin
255 Возвращает true
```

<a id="sym-1032772"></a>

## UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 258 · function

```
bool UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen(const UGizmoViewContext * InView,const FVector2d & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FVector & OutPoint,double & OutAngle)
```

AST · строки 258–283

```
265 Объявляет — FScreenToPlaneLocalResult ScreenToPlaneResult;
266 Если (!ComputeScreenPointToPlane(InView, InScreenPoint, InPlane, ScreenToPlaneResult))
268   Возвращает false
271 Записывает в OutPoint значение ScreenToPlaneResult.DirectionToProjectedPoint
273 Объявляет — const FVector::FReal PointUp = FVector::DotProduct(OutPoint, ScreenToPlaneResult.PlaneUp);
274 Объявляет — const FVector::FReal PointSide = FVector::DotProduct(OutPoint, ScreenToPlaneResult.PlaneSide);
277 Записывает в OutAngle значение FMath::Atan2(-PointSide, PointUp)
280 Обновляет OutPoint операцией += с ScreenToPlaneResult.PlaneOrigin
282 Возвращает true
```

<a id="sym-1032773"></a>

## UE::Editor::GizmoMath::ComputePointOnPlaneFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 285 · function

```
bool UE::Editor::GizmoMath::ComputePointOnPlaneFromScreen(const UGizmoViewContext * InView,const FRay & InRay,const FVector2d & InScreenPoint,const UE::Geometry::FFrame3d & InPlane,FVector & OutPoint)
```

AST · строки 285–324

```
292 Объявляет — FScreenToPlaneLocalResult ScreenToPlaneResult;
293 Если (!ComputeScreenPointToPlane(InView, InScreenPoint, InPlane, ScreenToPlaneResult))
295   Возвращает false
298 Записывает в OutPoint значение ScreenToPlaneResult.DirectionToProjectedPoint
300 Объявляет — FVector HitPoint = OutPoint;
301 Если (InPlane.RayPlaneIntersection(InRay.Origin, InRay.Direction, 0, HitPoint))
303   Записывает в OutPoint значение HitPoint
305 Иначе
310   Объявляет — constexpr bool bUseHorizon = true;
311   Если (bUseHorizon)
313     Объявляет — constexpr double HorizonDistance = UE_OLD_HALF_WORLD_MAX1;
314     Записывает в OutPoint значение ScreenToPlaneResult.PlaneOrigin + (ScreenToPlaneResult.DirectionToProjectedPoint.GetSafeNormal() * HorizonDistance)
316   Иначе
319     Обновляет OutPoint операцией += с ScreenToPlaneResult.PlaneOrigin
323 Возвращает true
```

<a id="sym-1032774"></a>

## UE::Editor::GizmoMath::ComputePointOnCircleFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 326 · function

```
bool UE::Editor::GizmoMath::ComputePointOnCircleFromScreen(const UGizmoViewContext * InView,const FVector2d & InScreenPoint,const double & InCircleRadius,const UE::Geometry::FFrame3d & InPlane,FVector & OutPointOnCircle)
```

AST · строки 326–370

```
333 Объявляет — using namespace UE::Geometry;
335 Объявляет — FMatrix3d PlaneToScreen;
336 Если (!ComputePlaneToScreenMatrix(InView, InPlane, PlaneToScreen))
338   Возвращает false
341 Объявляет — const FVector PointOnPlane = PlaneToScreen.Inverse() * FVector(InScreenPoint.X, InScreenPoint.Y, 1.0f);
342 Если (PointOnPlane.ContainsNaN() || PointOnPlane.IsNearlyZero())
344   Возвращает false
347 Объявляет — const FVector2d::FReal PointU = PointOnPlane.Y;
348 Объявляет — const FVector2d::FReal PointV = PointOnPlane.X;
350 Объявляет — const double DistanceToPoint = FMath::Sqrt(PointU * PointU + PointV * PointV);
351 Если (FMath::IsNearlyZero(DistanceToPoint))
353   Возвращает false
356 Объявляет — const double DistanceU = PointU / DistanceToPoint;
357 Объявляет — const double DistanceV = PointV / DistanceToPoint;
359 Объявляет — const FVector PlaneOrigin = InPlane.Origin;
360 Объявляет — FVector UnusedPlaneNormal;
361 Объявляет — FVector PlaneUp;
362 Объявляет — FVector PlaneSide;
363 Вызывает UE::InteractiveToolsFramework::BreakPlaneFrame(InPlane, UnusedPlaneNormal, PlaneUp, PlaneSide)
367 Записывает в OutPointOnCircle значение PlaneOrigin + (InCircleRadius * DistanceV) * PlaneSide + (InCircleRadius * DistanceU) * PlaneUp
369 Возвращает true
```

<a id="sym-1032775"></a>

## UE::Editor::GizmoMath::ComputePositivePlaneSignForView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 372 · function

```
float UE::Editor::GizmoMath::ComputePositivePlaneSignForView(const UGizmoViewContext * InView,const UE::Geometry::FFrame3d & InPlane,const float InDefaultSign)
```

AST · строки 372–411

```
376 Объявляет — constexpr double SampleAngleRad = FMath::DegreesToRadians(5.0);
378 Объявляет — const FVector PlaneOrigin = InPlane.Origin;
379 Объявляет — FVector PlaneNormal;
380 Объявляет — FVector PlaneUp;
381 Объявляет — FVector PlaneSide;
382 Вызывает UE::InteractiveToolsFramework::BreakPlaneFrame(InPlane, PlaneNormal, PlaneUp, PlaneSide)
385 Объявляет — const double SampleLength = FVector::Distance(InView->GetViewLocation(), PlaneOrigin) * 0.1;
388 Объявляет — const FVector SamplePoint1 = PlaneOrigin + PlaneUp * SampleLength;
389 Объявляет — const FQuat Theta = FQuat(PlaneNormal, SampleAngleRad);
390 Объявляет — const FVector SamplePoint2 = PlaneOrigin + Theta.RotateVector(PlaneUp) * SampleLength;
393 Объявляет — const FVector2d PlaneOrigin2D = InView->WorldToPixel(PlaneOrigin);
394 Объявляет — const FVector2d SamplePoint2D1 = InView->WorldToPixel(SamplePoint1);
395 Объявляет — const FVector2d SamplePoint2D2 = InView->WorldToPixel(SamplePoint2);
397 Объявляет — const FVector2d OriginToSample1 = SamplePoint2D1 - PlaneOrigin2D;
398 Объявляет — const FVector2d OriginToSample2 = SamplePoint2D2 - PlaneOrigin2D;
400 Объявляет — const double SignedArea = (OriginToSample1.X * OriginToSample2.Y) - (OriginToSample1.Y * OriginToSample2.X);
402 Если (OriginToSample1.SquaredLength() < UE_DOUBLE_KINDA_SMALL_NUMBER || OriginToSample2.SquaredLength() < UE_DOUBLE_KINDA_SMALL_NUMBER)
406   Возвращает InDefaultSign
410 Возвращает (SignedArea > 0.0) ? +1.0f : -1.0f
```

<a id="sym-1032776"></a>

## UE::Editor::GizmoMath::GetAxisListFromBools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 413 · function

```
EAxisList::Type UE::Editor::GizmoMath::GetAxisListFromBools(const bool bInEnableX,const bool bInEnableY,const bool bInEnableZ)
```

AST · строки 413–433

```
415 Объявляет — EAxisList::Type Result = EAxisList::None;
417 Если (bInEnableX)
419   Вызывает EnumAddFlags(Result, EAxisList::X)
422 Если (bInEnableY)
424   Вызывает EnumAddFlags(Result, EAxisList::Y)
427 Если (bInEnableZ)
429   Вызывает EnumAddFlags(Result, EAxisList::Z)
432 Возвращает Result
```

<a id="sym-1032777"></a>

## UE::Editor::GizmoMath::GetBoolsFromAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 435 · function

```
bool UE::Editor::GizmoMath::GetBoolsFromAxisList(const EAxisList::Type InAxisList,bool bOutActiveAxis[3])
```

AST · строки 435–450

```
438 Записывает в bOutActiveAxis[0] значение bOutActiveAxis[1] = bOutActiveAxis[2] = false
440 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisList) & static_cast<uint8>(EAxisList::X);
441 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisList) & static_cast<uint8>(EAxisList::Y);
442 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisList) & static_cast<uint8>(EAxisList::Z);
443 Объявляет — const bool bEnableAll = bEnableX && bEnableY && bEnableZ;
445 Записывает в bOutActiveAxis[0] значение bEnableX
446 Записывает в bOutActiveAxis[1] значение bEnableY
447 Записывает в bOutActiveAxis[2] значение bEnableZ
449 Возвращает bEnableAll
```

<a id="sym-1032778"></a>

## UE::Editor::GizmoMath::GetAxisMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 452 · function

```
FVector UE::Editor::GizmoMath::GetAxisMultiplier(const EAxisList::Type InAxisList,const FVector & InScreenSpaceMultiplier)
```

AST · строки 452–463

```
454 Если (InAxisList == EAxisList::Screen)
456   Возвращает InScreenSpaceMultiplier
459 Возвращает FVector( (InAxisList & EAxisList::X) || (InAxisList & EAxisList::Left) ? 1.0f : 0.0f, (InAxisList & EAxisList::Y) || (InAxisList & EAxisList::Up) ? 1.0f : 0.0f, (InAxisList & EAxisList::Z) || (InAxisList & EAxisList::Forward) ? 1.0f : 0.0f)
```

<a id="sym-1032779"></a>

## UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 465 · function

```
FVector UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier(const EAxisList::Type InAxisCoordinateSystem)
```

AST · строки 465–470

```
467 Возвращает (InAxisCoordinateSystem == EAxisList::LeftUpForward ? FVector(1, -1, 1) : FVector::OneVector)
```

<a id="sym-1032780"></a>

## UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoMath.cpp, строка 472 · function

```
FVector UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier()
```

AST · строки 472–475

```
474 Возвращает GetAxisCoordinateSystemMultiplier(AxisDisplayInfo::GetAxisDisplayCoordinateSystem())
```

<a id="sym-1032781"></a>

## UEditorGizmoStateTarget::BeginUpdate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoStateTarget.cpp, строка 11 · function

```
void UEditorGizmoStateTarget::BeginUpdate()
```

AST · строки 11–25

```
13 Объявляет — const TSharedPtr<FEditorModeTools> ModeTools = WeakModeTools.IsValid() ? WeakModeTools.Pin() : nullptr;
14 Если (ensure(ModeTools.IsValid()))
16   Если (TransactionManager)
18     Вызывает TransactionManager->BeginUndoTransaction(TransactionDescription)
21   Объявляет — FGizmoState State;
22   Записывает в State.TransformMode значение GetTransformMode()
23   Операция — (void)ModeTools->BeginTransform(State)
```

<a id="sym-1032782"></a>

## UEditorGizmoStateTarget::EndUpdate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoStateTarget.cpp, строка 27 · function

```
void UEditorGizmoStateTarget::EndUpdate()
```

AST · строки 27–47

```
31 Объявляет — constexpr bool bClearImmediately = true;
32 Вызывает FSnappingUtils::ClearSnappingHelpers(bClearImmediately)
35 Объявляет — const TSharedPtr<FEditorModeTools> ModeTools = WeakModeTools.IsValid() ? WeakModeTools.Pin() : nullptr;
36 Если (ensure(ModeTools))
38   Объявляет — FGizmoState State;
39   Записывает в State.TransformMode значение GetTransformMode()
40   Операция — (void)ModeTools->EndTransform(State)
42   Если (TransactionManager)
44     Вызывает TransactionManager->EndUndoTransaction()
```

<a id="sym-1032783"></a>

## UEditorGizmoStateTarget::CancelUpdate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoStateTarget.cpp, строка 49 · function

```
void UEditorGizmoStateTarget::CancelUpdate()
```

AST · строки 49–71

```
53 Объявляет — constexpr bool bClearImmediately = true;
54 Вызывает FSnappingUtils::ClearSnappingHelpers(bClearImmediately)
57 Объявляет — const TSharedPtr<FEditorModeTools> ModeTools = WeakModeTools.IsValid() ? WeakModeTools.Pin() : nullptr;
58 Если (ensure(ModeTools))
60   Объявляет — FGizmoState State;
61   Записывает в State.TransformMode значение GetTransformMode()
62   Операция — (void)ModeTools->EndTransform(State)
64   Если (TransactionManager)
66     Вызывает TransactionManager->CancelUndoTransaction()
69   Операция — (void)ModeTools->OnTransformCanceled(State)
```

<a id="sym-1032784"></a>

## UEditorGizmoStateTarget::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoStateTarget.cpp, строка 73 · function

```
UEditorGizmoStateTarget * UEditorGizmoStateTarget::Construct(FEditorModeTools * InModeManager,const FText & InDescription,IToolContextTransactionProvider * TransactionManagerIn,UObject * Outer)
```

AST · строки 73–88

```
79 Объявляет — UEditorGizmoStateTarget* NewTarget = NewObject<UEditorGizmoStateTarget>(Outer);
80 Записывает в NewTarget->WeakModeTools значение InModeManager->AsShared()
81 Записывает в NewTarget->TransactionDescription значение InDescription
84 Вызывает NewTarget->TransactionManager.SetInterface(TransactionManagerIn)
85 Вызывает NewTarget->TransactionManager.SetObject(CastChecked<UObject>(TransactionManagerIn))
87 Возвращает NewTarget
```

<a id="sym-1032785"></a>

## UEditorGizmoStateTarget::SetTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoStateTarget.cpp, строка 90 · function

```
void UEditorGizmoStateTarget::SetTransformGizmo(UTransformGizmo * InGizmo)
```

Выполняет присваивание TransformGizmo из InGizmo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в TransformGizmo значение InGizmo
```

<a id="sym-1032786"></a>

## UEditorGizmoStateTarget::GetTransformMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorGizmoStateTarget.cpp, строка 95 · function

```
EGizmoTransformMode UEditorGizmoStateTarget::GetTransformMode() const
```

AST · строки 95–104

```
97 Объявляет — EGizmoTransformMode TransformMode = EGizmoTransformMode::None;
98 Если (TransformGizmo.IsValid() && TransformGizmo->TransformGizmoSource)
100   Записывает в TransformMode значение TransformGizmo->TransformGizmoSource->GetGizmoMode()
103 Возвращает TransformMode
```

<a id="sym-1032787"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 61 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorTRSGizmo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1032788"></a>

## GizmoLocals::DoDebugDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 69 · function

```
bool GizmoLocals::DoDebugDraw()
```

AST · строки 69–78

```
71 Объявляет — constexpr const TCHAR* CVarName = TEXT("Gizmos.DebugDraw");
72 Если (IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false))
74   Возвращает DebugDrawCVar->GetBool()
77 Возвращает false
```

<a id="sym-1032789"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetEffectiveSignForAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 139 · function

```
bool UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetEffectiveSignForAxisList(const EAxisList::Type InAxisList,const FVector & InVector,int8 & OutUniformSign)
```

AST · строки 139–176

```
142 Объявляет — const FVector SignedVector = GizmoMath::GetAxisCoordinateSystemMultiplier();
144 Объявляет — bool bEnabledAxes[3];
145 Вызывает GizmoMath::GetBoolsFromAxisList(InAxisList, bEnabledAxes)
147 Объявляет — int32 NumEnabledAxis = 0;
148 Объявляет — bool bFirstSignIsPositive = true;
149 Объявляет — bool bHasUniformSign = true;
151 Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
153   Если (bEnabledAxes[AxisIndex])
155     Объявляет — bool bIsZero = FMath::IsNearlyZero(InVector[AxisIndex]);
156     Объявляет — bool bIsPositive = bIsZero ? true : InVector[AxisIndex] * SignedVector[AxisIndex] > 0.0f;
157     Если (NumEnabledAxis == 0)
159       Записывает в bFirstSignIsPositive значение bIsPositive
161     Иначе
163       Если (bFirstSignIsPositive != bIsPositive)
165         Записывает в bHasUniformSign значение false
169     Записывает в OutUniformSign значение bIsPositive ? 1 : -1
171     Операция — NumEnabledAxis++
175 Возвращает bHasUniformSign
```

<a id="sym-1032790"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetInteractionStateName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 178 · function

```
const FString & UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetInteractionStateName(const EGizmoElementInteractionState InState)
```

Границы Ctags · строки 178–189

```
180 Объявляет — static TArray<FString> ValueNames = { TEXT("None"), TEXT("Hovering"), TEXT("Interacting"), TEXT("Selected"), TEXT("Subdued") };
188 Возвращает ValueNames[static_cast<int32>(InState)]
```

<a id="sym-1032791"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetTransformPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 191 · function

```
FName UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetTransformPartName(const ETransformGizmoPartIdentifier InPart)
```

AST · строки 191–213

```
193 Объявляет — static TArray<FName> ValueNames;
196 Если (ValueNames.IsEmpty())
198   Вызывает ValueNames.Reserve(static_cast<int32>(ETransformGizmoPartIdentifier::Max))
200   Объявляет — UEnum* Enum = StaticEnum<ETransformGizmoPartIdentifier>();
201   Если (Enum)
204     Вызывает ValueNames.Emplace(NAME_None)
205     Цикл — for (int32 ValueIdx = 1; ValueIdx < static_cast<int32>(ETransformGizmoPartIdentifier::Max); ++ValueIdx)
207       Вызывает ValueNames.Emplace(FName(Enum->GetDisplayNameTextByIndex(ValueIdx).ToString()))
212 Возвращает ValueNames[static_cast<int32>(InPart)]
```

<a id="sym-1032792"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 216 · function

```
FLinearColor UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisColor(const EAxisList::Type InAxis,const FTransformGizmoStyle & InStyle)
```

AST · строки 216–225

```
218 Объявляет — EAxisList::Type SingleAxis = InAxis;
219 Если (Internal::IsAxisPlanar(InAxis))
221   Записывает в SingleAxis значение Internal::GetPlaneNormalAxis(InAxis)
224 Возвращает AxisDisplayInfo::GetAxisColor(SingleAxis)
```

<a id="sym-1032793"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::ScreenPointToWorldRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 228 · function

```
FRay3d UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::ScreenPointToWorldRay(const FVector2D & InScreenPoint,const UGizmoViewContext * InGizmoViewContext)
```

AST · строки 228–243

```
230 Если (!InGizmoViewContext)
232   Возвращает FRay3d()
235 Объявляет — FVector WorldPos;
236 Объявляет — FVector WorldDirection;
237 Вызывает FSceneView::DeprojectScreenToWorld( InScreenPoint, InGizmoViewContext->GetUnscaledViewRect(), InGizmoViewContext->ViewMatrices.GetInvViewProjectionMatrix(), WorldPos, WorldDirection)
242 Возвращает FRay3d(WorldPos, WorldDirection)
```

<a id="sym-1032794"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::ScreenPointToWorldPoint

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 245 · function

```
FVector UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::ScreenPointToWorldPoint(const FVector2D & InScreenPoint,const UGizmoViewContext * InGizmoViewContext)
```

AST · строки 245–254

```
247 Если (!InGizmoViewContext)
249   Возвращает FVector()
252 Объявляет — const FRay WorldRay = ScreenPointToWorldRay(InScreenPoint, InGizmoViewContext);
253 Возвращает WorldRay.Origin
```

<a id="sym-1032795"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::NearestPointOnLine2D

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 257 · function

```
FVector2D UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::NearestPointOnLine2D(const FVector2D & InLineOrigin,const FVector2D & InLineDirection,const FVector2D & InQueryPoint,float & OutLineParameter)
```

AST · строки 257–267

```
263 Объявляет — const double LineParameter = FVector2D::DotProduct((InQueryPoint - InLineOrigin), InLineDirection);
264 Объявляет — const FVector2D NearestPoint = InLineOrigin + LineParameter * InLineDirection;
265 Записывает в OutLineParameter значение static_cast<float>(LineParameter)
266 Возвращает NearestPoint
```

<a id="sym-1032796"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::NearestPointOnLineFromScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 274 · function

```
void UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::NearestPointOnLineFromScreen(const FVector2D & InScreenPoint,const UGizmoViewContext * InGizmoViewContext,const FVector2D & InLineOrigin2D,const FVector2D & InLineDirection2D,const FVector & InLineOrigin3D,const FVector & InLineDirection3D,FVector & OutNearestPointOnLine)
```

AST · строки 274–292

```
281 Объявляет — float DistanceToNearestPoint = 0.0f;
282 Объявляет — FVector2D NearestPoint2D = NearestPointOnLine2D(InLineOrigin2D, InLineDirection2D, InScreenPoint, DistanceToNearestPoint);
284 Объявляет — const FRay3d RayFromScreenPoint = ScreenPointToWorldRay(NearestPoint2D, InGizmoViewContext);
285 Объявляет — FVector UnusedNearestPointOnRay = FVector::ZeroVector;
286 Объявляет — float UnusedLineParameter, UnusedRayParameter = 0.0f;
287 Вызывает ::GizmoMath::NearestPointOnLineToRay( InLineOrigin3D, InLineDirection3D, RayFromScreenPoint.Origin, RayFromScreenPoint.Direction, OutNearestPointOnLine, UnusedLineParameter, UnusedNearestPointOnRay, UnusedRayParameter)
```

<a id="sym-1032797"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::LogStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 294 · function

```
void UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::LogStateChanged(const FName InStateName,const bool bInStateToggle)
```

AST · строки 294–303

```
296 Если (bLogStateChanges)
298   Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "[%lli] %ls: %ls", GFrameCounter, *InStateName.ToString(), bInStateToggle ? TEXT("On") : TEXT("Off"))
```

<a id="sym-1032798"></a>

## UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::ApplyTransformStyleTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 308 · function

```
void UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::ApplyTransformStyleTo(const FTransformGizmoStyle & InFrom,ToType & InTo)
```

AST · строки 308–313

```
310 Записывает в InTo.MinLineThickness значение InTo.MinLineThickness == InTo.DefaultMinLineThickness ? InFrom.MinLineThickness : InTo.MinLineThickness
311 Записывает в InTo.LineThicknessMultiplier значение InTo.LineThicknessMultiplier == InTo.DefaultLineThicknessMultiplier ? InFrom.LineThicknessMultiplier : InTo.LineThicknessMultiplier
312 Записывает в InTo.HoverLineThicknessMultiplier значение InTo.HoverLineThicknessMultiplier == InTo.DefaultHoverLineThicknessMultiplier ? InFrom.HoverLineThicknessMultiplier : InTo.HoverLineThicknessMultiplier
```

<a id="sym-1032799"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::SetCorrespondingFlag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 319 · function

```
void UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::SetCorrespondingFlag(const FromEnum InSourceValue,const FromEnum InSourceFlag,ToEnum & OutTargetValue,const ToEnum InTargetFlag)
```

AST · строки 319–327

```
321 Если (EnumHasAnyFlags(InSourceValue, InSourceFlag))
323   Вызывает EnumAddFlags(OutTargetValue, InTargetFlag)
```

<a id="sym-1032800"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisStyleOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 330 · function

```
FGizmoElementTranslateAxisStyleOverride UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisStyleOverride(UEditorTRSGizmo & InGizmo,const EAxis::Type InAxis)
```

AST · строки 330–339

```
332 Объявляет — FGizmoElementTranslateAxisStyleOverride StyleOverride;
333 Записывает в StyleOverride.Colors значение InGizmo.GetAxisColors(InAxis)
334 Записывает в StyleOverride.Materials значение InGizmo.GetAxisMaterials(InAxis)
335 Записывает в StyleOverride.DeltaMaterial значение InGizmo.GetAxisMaterialTranslucent(InAxis)
336 Записывает в StyleOverride.VertexColorMaterial значение InGizmo.TransparentVertexColorMaterial
338 Возвращает StyleOverride
```

<a id="sym-1032801"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 341 · function

```
UGizmoElementTranslateGroup::FAxisParameters UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisParameters(UEditorTRSGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis)
```

AST · строки 341–348

```
343 Возвращает UGizmoElementTranslateGroup::FAxisParameters{ static_cast<uint32>(InPartId), EAxisList::FromAxis(InAxis), MakeTranslateAxisStyleOverride(InGizmo, InAxis) }
```

<a id="sym-1032802"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyleOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 350 · function

```
FGizmoElementTranslatePlanarStyleOverride UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyleOverride(UEditorTRSGizmo & InGizmo,const EAxisList::Type InAxis,const EAxis::Type InNormalAxis)
```

AST · строки 350–358

```
352 Объявляет — FGizmoElementTranslatePlanarStyleOverride StyleOverride;
353 Записывает в StyleOverride.Colors значение InGizmo.GetAxisColors(InAxis)
354 Записывает в StyleOverride.Materials значение InGizmo.GetAxisMaterials(InNormalAxis)
355 Записывает в StyleOverride.VertexColorMaterial значение InGizmo.TransparentVertexColorMaterial
357 Возвращает StyleOverride
```

<a id="sym-1032803"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 360 · function

```
UGizmoElementTranslateGroup::FPlanarParameters UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarParameters(UEditorTRSGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId,const EAxisList::Type InAxis,const EAxis::Type InNormalAxis)
```

AST · строки 360–367

```
362 Возвращает UGizmoElementTranslateGroup::FPlanarParameters{ static_cast<uint32>(InPartId), InAxis, MakeTranslatePlanarStyleOverride(InGizmo, InAxis, InNormalAxis) }
```

<a id="sym-1032804"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::GizmoShowFlagsToTranslateShowFlags

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 369 · function

```
EGizmoElementTranslateShowFlags UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::GizmoShowFlagsToTranslateShowFlags(const ETransformGizmoShowFlags InShowFlags)
```

AST · строки 369–392

```
371 Объявляет — EGizmoElementTranslateShowFlags TranslateShowFlags = EGizmoElementTranslateShowFlags::None;
373 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementTranslateShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaLabel, TranslateShowFlags, EGizmoElementTranslateShowFlags::DeltaLabel)
379 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementTranslateShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaLine, TranslateShowFlags, EGizmoElementTranslateShowFlags::DeltaLine)
385 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementTranslateShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaOrigin, TranslateShowFlags, EGizmoElementTranslateShowFlags::DeltaOrigin)
391 Возвращает TranslateShowFlags
```

<a id="sym-1032805"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 394 · function

```
FGizmoElementTranslateAxisStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisStyle(const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 394–406

```
396 Объявляет — FGizmoElementTranslateAxisStyle ElementStyle = InParentStyle.TranslateStyle.AxisStyle;
397 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
398 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
399 Записывает в ElementStyle.AxisLengthMultiplier значение InParentStyle.GetModifiedAxisSizeMultiplier()
400 Записывает в ElementStyle.HandleSizeMultiplier значение InParentStyle.HandleSizeMultiplier
401 Записывает в ElementStyle.VertexColorMaterial значение InVertexColorMaterial
402 Записывает в ElementStyle.ShowFlags значение GizmoShowFlagsToTranslateShowFlags(static_cast<ETransformGizmoShowFlags>(InParentStyle.ShowFlags))
403 Записывает в ElementStyle.DeltaTextBackgroundColor значение InParentStyle.DeltaTextBackgroundColor
405 Возвращает ElementStyle
```

<a id="sym-1032806"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 408 · function

```
FGizmoElementTranslateAxisStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateAxisStyle(const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 408–415

```
410 Объявляет — FGizmoElementTranslateAxisStyle ElementStyle = MakeTranslateAxisStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient);
411 Записывает в ElementStyle.Materials значение InMaterials
412 Записывает в ElementStyle.Colors значение InColors
414 Возвращает ElementStyle
```

<a id="sym-1032807"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 417 · function

```
FGizmoElementTranslatePlanarStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyle(const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 417–427

```
419 Объявляет — FGizmoElementTranslatePlanarStyle ElementStyle = InParentStyle.TranslateStyle.PlanarStyle;
420 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
421 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
422 Записывает в ElementStyle.VertexColorMaterial значение InVertexColorMaterial
423 Записывает в ElementStyle.OffsetFromOrigin значение InParentStyle.PlanarAxisOffsetFromOrigin
424 Записывает в ElementStyle.SizeMultiplier значение InParentStyle.HandleSizeMultiplier
426 Возвращает ElementStyle
```

<a id="sym-1032808"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 429 · function

```
FGizmoElementTranslatePlanarStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyle(const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 429–436

```
431 Объявляет — FGizmoElementTranslatePlanarStyle ElementStyle = MakeTranslatePlanarStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient);
432 Записывает в ElementStyle.Materials значение InMaterials
433 Записывает в ElementStyle.Colors значение InColors
435 Возвращает ElementStyle
```

<a id="sym-1032809"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 438 · function

```
FGizmoElementTranslateStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateStyle(const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 438–452

```
440 Объявляет — FGizmoElementTranslateStyle ElementStyle = InParentStyle.TranslateStyle;
441 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
442 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
443 Записывает в ElementStyle.AxisStyle значение MakeTranslateAxisStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient)
444 Записывает в ElementStyle.PlanarStyle значение MakeTranslatePlanarStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient)
445 Записывает в ElementStyle.UniformStyle.SizeMultiplier значение InParentStyle.HandleSizeMultiplier
446 Записывает в ElementStyle.UniformStyle.LineColors.Default значение InParentStyle.GreyColor
447 Записывает в ElementStyle.UniformStyle.Materials.Default значение FGizmoMaterialVariant{ InVertexColorMaterial, { } }
448 Записывает в ElementStyle.UniformStyle.Materials.Subdue значение ElementStyle.UniformStyle.Materials.Default
449 Записывает в ElementStyle.ShowFlags значение GizmoShowFlagsToTranslateShowFlags(static_cast<ETransformGizmoShowFlags>(InParentStyle.ShowFlags))
451 Возвращает ElementStyle
```

<a id="sym-1032810"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 454 · function

```
FGizmoElementTranslateStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeTranslateStyle(const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 454–461

```
456 Объявляет — FGizmoElementTranslateStyle ElementStyle = MakeTranslateStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient);
457 Записывает в ElementStyle.AxisStyle значение MakeTranslateAxisStyle(InParentStyle, InMaterials, InColors, InVertexColorMaterial, InSizeCoefficient)
458 Записывает в ElementStyle.PlanarStyle значение MakeTranslatePlanarStyle(InParentStyle, InMaterials, InColors, InVertexColorMaterial, InSizeCoefficient)
460 Возвращает ElementStyle
```

<a id="sym-1032811"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyleOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 465 · function

```
FGizmoElementRotateAxisStyleOverride UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyleOverride(UEditorTRSGizmo & InGizmo,const EAxis::Type InAxis)
```

AST · строки 465–474

```
467 Объявляет — FGizmoElementRotateAxisStyleOverride StyleOverride;
468 Записывает в StyleOverride.Colors значение InGizmo.GetAxisColors(InAxis)
469 Записывает в StyleOverride.Materials значение InGizmo.GetAxisMaterials(InAxis)
470 Записывает в StyleOverride.DeltaMaterial значение InGizmo.GetAxisMaterialTranslucent(InAxis)
471 Записывает в StyleOverride.VertexColorMaterial значение InGizmo.TransparentVertexColorMaterial
473 Возвращает StyleOverride
```

<a id="sym-1032812"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 476 · function

```
UGizmoElementRotateAxisSet::FAxisParameters UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisParameters(UEditorTRSGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis)
```

AST · строки 476–483

```
478 Возвращает UGizmoElementRotateAxisSet::FAxisParameters{ static_cast<uint32>(InPartId), EAxisList::FromAxis(InAxis), MakeRotateAxisStyleOverride(InGizmo, InAxis) }
```

<a id="sym-1032813"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::GizmoShowFlagsToRotateShowFlags

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 485 · function

```
EGizmoElementRotateShowFlags UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::GizmoShowFlagsToRotateShowFlags(const ETransformGizmoShowFlags InShowFlags)
```

AST · строки 485–502

```
487 Объявляет — EGizmoElementRotateShowFlags RotateShowFlags = EGizmoElementRotateShowFlags::None;
489 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementRotateShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaLabel, RotateShowFlags, EGizmoElementRotateShowFlags::DeltaLabel)
495 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementRotateShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaArc, RotateShowFlags, EGizmoElementRotateShowFlags::DeltaArc)
501 Возвращает RotateShowFlags
```

<a id="sym-1032814"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 504 · function

```
FGizmoElementRotateAxisStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyle(const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 504–516

```
506 Объявляет — FGizmoElementRotateAxisStyle ElementStyle = InParentStyle.RotateStyle.AxisStyle;
507 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
508 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
509 Записывает в ElementStyle.RadiusMultiplier значение InParentStyle.GetModifiedAxisSizeMultiplier()
510 Записывает в ElementStyle.CursorColor значение FLinearColor::Black
511 Записывает в ElementStyle.VertexColorMaterial значение InVertexColorMaterial
512 Записывает в ElementStyle.ShowFlags значение GizmoShowFlagsToRotateShowFlags(static_cast<ETransformGizmoShowFlags>(InParentStyle.ShowFlags))
513 Записывает в ElementStyle.DeltaTextBackgroundColor значение InParentStyle.DeltaTextBackgroundColor
515 Возвращает ElementStyle
```

<a id="sym-1032815"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 518 · function

```
FGizmoElementRotateAxisStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyle(const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InDeltaMaterial,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 518–526

```
520 Объявляет — FGizmoElementRotateAxisStyle ElementStyle = MakeRotateAxisStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient);
521 Записывает в ElementStyle.Materials значение InMaterials
522 Записывает в ElementStyle.Colors значение InColors
523 Записывает в ElementStyle.DeltaMaterial значение InDeltaMaterial
525 Возвращает ElementStyle
```

<a id="sym-1032816"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisStyleOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 530 · function

```
FGizmoElementScaleAxisStyleOverride UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisStyleOverride(UEditorTRSGizmo & InGizmo,const EAxis::Type InAxis)
```

AST · строки 530–538

```
532 Объявляет — FGizmoElementScaleAxisStyleOverride StyleOverride;
533 Записывает в StyleOverride.Colors значение InGizmo.GetAxisColors(InAxis)
534 Записывает в StyleOverride.Materials значение InGizmo.GetAxisMaterials(InAxis)
535 Записывает в StyleOverride.VertexColorMaterial значение InGizmo.TransparentVertexColorMaterial
537 Возвращает StyleOverride
```

<a id="sym-1032817"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 540 · function

```
UGizmoElementScaleGroup::FAxisParameters UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisParameters(UEditorTRSGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis)
```

AST · строки 540–547

```
542 Возвращает UGizmoElementScaleGroup::FAxisParameters{ static_cast<uint32>(InPartId), EAxisList::FromAxis(InAxis), MakeScaleAxisStyleOverride(InGizmo, InAxis) }
```

<a id="sym-1032818"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::GizmoShowFlagsToScaleShowFlags

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 549 · function

```
EGizmoElementScaleShowFlags UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::GizmoShowFlagsToScaleShowFlags(const ETransformGizmoShowFlags InShowFlags)
```

AST · строки 549–566

```
551 Объявляет — EGizmoElementScaleShowFlags ScaleShowFlags = EGizmoElementScaleShowFlags::None;
553 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementScaleShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaLabel, ScaleShowFlags, EGizmoElementScaleShowFlags::DeltaLabel)
559 Вызывает SetCorrespondingFlag<ETransformGizmoShowFlags, EGizmoElementScaleShowFlags>( InShowFlags, ETransformGizmoShowFlags::DeltaLine, ScaleShowFlags, EGizmoElementScaleShowFlags::DeltaLine)
565 Возвращает ScaleShowFlags
```

<a id="sym-1032819"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 568 · function

```
FGizmoElementScaleAxisStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisStyle(const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 568–580

```
570 Объявляет — FGizmoElementScaleAxisStyle ElementStyle = InParentStyle.ScaleStyle.AxisStyle;
571 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
572 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
573 Записывает в ElementStyle.AxisLengthMultiplier значение InParentStyle.GetModifiedAxisSizeMultiplier()
574 Записывает в ElementStyle.HandleSizeMultiplier значение InParentStyle.HandleSizeMultiplier
575 Записывает в ElementStyle.VertexColorMaterial значение InVertexColorMaterial
576 Записывает в ElementStyle.ShowFlags значение GizmoShowFlagsToScaleShowFlags(static_cast<ETransformGizmoShowFlags>(InParentStyle.ShowFlags))
577 Записывает в ElementStyle.DeltaTextBackgroundColor значение InParentStyle.DeltaTextBackgroundColor
579 Возвращает ElementStyle
```

<a id="sym-1032820"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 582 · function

```
FGizmoElementScaleAxisStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleAxisStyle(const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 582–589

```
584 Объявляет — FGizmoElementScaleAxisStyle ElementStyle = MakeScaleAxisStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient);
585 Записывает в ElementStyle.Materials значение InMaterials
586 Записывает в ElementStyle.Colors значение InColors
588 Возвращает ElementStyle
```

<a id="sym-1032821"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarStyleOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 591 · function

```
FGizmoElementScalePlanarStyleOverride UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarStyleOverride(UEditorTRSGizmo & InGizmo,const EAxisList::Type InAxis,const EAxis::Type InNormalAxis)
```

AST · строки 591–599

```
593 Объявляет — FGizmoElementScalePlanarStyleOverride StyleOverride;
594 Записывает в StyleOverride.Colors значение InGizmo.GetAxisColors(InAxis)
595 Записывает в StyleOverride.Materials значение InGizmo.GetAxisMaterials(InNormalAxis)
596 Записывает в StyleOverride.VertexColorMaterial значение InGizmo.TransparentVertexColorMaterial
598 Возвращает StyleOverride
```

<a id="sym-1032822"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 601 · function

```
UGizmoElementScaleGroup::FPlanarParameters UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarParameters(UEditorTRSGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId,const EAxisList::Type InAxis,const EAxis::Type InNormalAxis)
```

AST · строки 601–608

```
603 Возвращает UGizmoElementScaleGroup::FPlanarParameters{ static_cast<uint32>(InPartId), InAxis, MakeScalePlanarStyleOverride(InGizmo, InAxis, InNormalAxis) }
```

<a id="sym-1032823"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 610 · function

```
FGizmoElementScalePlanarStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarStyle(const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 610–620

```
612 Объявляет — FGizmoElementScalePlanarStyle ElementStyle = InParentStyle.ScaleStyle.PlanarStyle;
613 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
614 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
615 Записывает в ElementStyle.VertexColorMaterial значение InVertexColorMaterial
616 Записывает в ElementStyle.OffsetFromOrigin значение InParentStyle.PlanarAxisOffsetFromOrigin
617 Записывает в ElementStyle.SizeMultiplier значение InParentStyle.HandleSizeMultiplier
619 Возвращает ElementStyle
```

<a id="sym-1032824"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 622 · function

```
FGizmoElementScalePlanarStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScalePlanarStyle(const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 622–629

```
624 Объявляет — FGizmoElementScalePlanarStyle ElementStyle = MakeScalePlanarStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient);
625 Записывает в ElementStyle.Materials значение InMaterials
626 Записывает в ElementStyle.Colors значение InColors
628 Возвращает ElementStyle
```

<a id="sym-1032825"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 631 · function

```
FGizmoElementScaleStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleStyle(const UEditorTRSGizmo & InGizmo,const FTransformGizmoStyle & InParentStyle,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 631–643

```
633 Объявляет — FGizmoElementScaleStyle ElementStyle = InParentStyle.ScaleStyle;
634 Вызывает TransformGizmoLocals::ApplyTransformStyleTo(InParentStyle, ElementStyle)
635 Записывает в ElementStyle.SizeCoefficient значение InSizeCoefficient
636 Записывает в ElementStyle.AxisStyle значение MakeScaleAxisStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient)
637 Записывает в ElementStyle.PlanarStyle значение MakeScalePlanarStyle(InParentStyle, InVertexColorMaterial, InSizeCoefficient)
638 Записывает в ElementStyle.UniformStyle.SizeMultiplier значение InParentStyle.HandleSizeMultiplier
639 Записывает в ElementStyle.UniformStyle.Materials.Default значение FGizmoMaterialVariant{ InGizmo.UniformScaleMaterial, { } }
640 Записывает в ElementStyle.ShowFlags значение GizmoShowFlagsToScaleShowFlags(static_cast<ETransformGizmoShowFlags>(InParentStyle.ShowFlags))
642 Возвращает ElementStyle
```

<a id="sym-1032826"></a>

## UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 645 · function

```
FGizmoElementScaleStyle UE::Editor::InteractiveToolsFramework::Private::FTransformGizmoAccessorPrivate::MakeScaleStyle(const UEditorTRSGizmo & InGizmo,const FTransformGizmoStyle & InParentStyle,const FGizmoPerStateValueMaterialVariant & InMaterials,const FGizmoPerStateValueLinearColor & InColors,UMaterialInterface * InVertexColorMaterial,const float InSizeCoefficient)
```

AST · строки 645–652

```
647 Объявляет — FGizmoElementScaleStyle ElementStyle = MakeScaleStyle(InGizmo, InParentStyle, InVertexColorMaterial, InSizeCoefficient);
648 Записывает в ElementStyle.AxisStyle значение MakeScaleAxisStyle(InParentStyle, InMaterials, InColors, InVertexColorMaterial, InSizeCoefficient)
649 Записывает в ElementStyle.PlanarStyle значение MakeScalePlanarStyle(InParentStyle, InMaterials, InColors, InVertexColorMaterial, InSizeCoefficient)
651 Возвращает ElementStyle
```

<a id="sym-1032827"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::FTimer

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 663 · function

```
UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::FTimer(const FName InName)
```

AST · строки 663–667

```
664 Инициализирует — : Name(InName)
665 Пустое тело функции.
```

<a id="sym-1032828"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::Begin

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 669 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::Begin()
```

AST · строки 669–677

```
671 Записывает в ExecutionTimeStart значение FPlatformTime::Cycles64()
673 Записывает в FrameCountStart значение GFrameCounter
674 Записывает в FrameRateStart значение GAverageFPS
676 Записывает в bIsTiming значение true
```

<a id="sym-1032829"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::End

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 679 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::End()
```

AST · строки 679–692

```
681 Объявляет — const double ExecutionTime = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - ExecutionTimeStart);
683 Обновляет TotalExecutionTime операцией += с ExecutionTime
684 Операция — ExecutionCount++
686 Записывает в AverageExecutionTime значение TotalExecutionTime / static_cast<double>(ExecutionCount)
688 Записывает в FrameCountDelta значение GFrameCounter - FrameCountStart
689 Записывает в FrameRateDelta значение GAverageFPS - FrameRateStart
691 Записывает в bIsTiming значение false
```

<a id="sym-1032830"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 695 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::Reset()
```

AST · строки 695–701

```
697 Записывает в bIsTiming значение false
698 Записывает в TotalExecutionTime значение 0
699 Записывает в ExecutionCount значение 0
700 Записывает в AverageExecutionTime значение 0.0
```

<a id="sym-1032831"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::GetName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 703 · function

```
FName UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::GetName() const
```

AST · строки 703–706

```
705 Возвращает Name
```

<a id="sym-1032832"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::GetAverageExecutionTimeStr

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 708 · function

```
FString UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::GetAverageExecutionTimeStr() const
```

AST · строки 708–716

```
710 Объявляет — FNumericUnit<double> DisplayUnit = FUnitConversion::QuantizeUnitsToBestFit<double>(GetAverageExecutionTime(), EUnit::Milliseconds);
712 Возвращает FString::Format(TEXT("{0}{1}"), FStringFormatOrderedArguments({ FString::Printf(TEXT("%.2f"), DisplayUnit.Value), FUnitConversion::GetUnitDisplayString(DisplayUnit.Units) }))
```

<a id="sym-1032833"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::GetAverageExecutionTime

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 718 · function

```
double UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FTimer::GetAverageExecutionTime() const
```

AST · строки 718–721

```
720 Возвращает AverageExecutionTime
```

<a id="sym-1032834"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FScopedTimer::FScopedTimer

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 740 · function

```
UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FScopedTimer::FScopedTimer(const TSharedPtr<FTimer> & InTimer)
```

AST · строки 740–747

```
741 Инициализирует — : Timer(InTimer)
743 Если (Private::TransformGizmoLocals::bEnableProfiling && Timer.IsValid())
745   Вызывает Timer->Begin()
```

<a id="sym-1032835"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FScopedTimer::~FScopedTimer

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 749 · function

```
UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FScopedTimer::~FScopedTimer()
```

AST · строки 749–755

```
751 Если (Private::TransformGizmoLocals::bEnableProfiling && Timer.IsValid())
753   Вызывает Timer->End()
```

<a id="sym-1032836"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::BeginScoped

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 762 · function

```
FScopedTimer UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::BeginScoped(const FName InTimerName)
```

AST · строки 762–770

```
764 Если (!Private::TransformGizmoLocals::bEnableProfiling)
766   Возвращает FScopedTimer(nullptr)
769 Возвращает FScopedTimer(FindOrAddTimer(InTimerName))
```

<a id="sym-1032837"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::Begin

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 772 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::Begin(const FName InTimerName)
```

AST · строки 772–781

```
774 Если (!Private::TransformGizmoLocals::bEnableProfiling)
776   Завершает вызов без значения
779 Объявляет — const TSharedPtr<FTimer> Timer = FindOrAddTimer(InTimerName);
780 Вызывает Timer->Begin()
```

<a id="sym-1032838"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::End

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 783 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::End(const FName InTimerName)
```

AST · строки 783–805

```
785 Если (!Private::TransformGizmoLocals::bEnableProfiling)
787   Завершает вызов без значения
790 Если (const TSharedPtr<FTimer>* FoundTimer = Timers.Find(InTimerName))
792   Если ((*FoundTimer)->bIsTiming)
794     Вызывает (*FoundTimer)->End()
796   Иначе
798     Вызывает ensureAlwaysMsgf(false, TEXT("FGizmoProfiler::End: Timer with name '%s' was not started. Call Begin before you call End."), *InTimerName.ToString())
801 Иначе
803   Вызывает ensureAlwaysMsgf(false, TEXT("FGizmoProfiler::End: No timer found with name '%s'"), *InTimerName.ToString())
```

<a id="sym-1032839"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 808 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::Reset(const FName InTimerName)
```

AST · строки 808–820

```
810 Если (!Private::TransformGizmoLocals::bEnableProfiling)
812   Завершает вызов без значения
815 Если (const TSharedPtr<FTimer>* FoundTimer = Timers.Find(InTimerName))
817   Вызывает (*FoundTimer)->Reset()
818   Вызывает (*FoundTimer)->Begin()
```

<a id="sym-1032840"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::GetAverageExecutionTimeStr

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 822 · function

```
FString UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::GetAverageExecutionTimeStr(const FName InTimerName) const
```

AST · строки 822–835

```
824 Если (!Private::TransformGizmoLocals::bEnableProfiling)
826   Возвращает FString()
829 Если (const TSharedPtr<FTimer>* FoundTimer = Timers.Find(InTimerName))
831   Возвращает (*FoundTimer)->GetAverageExecutionTimeStr()
834 Возвращает FString()
```

<a id="sym-1032841"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::GetAverageExecutionTime

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 837 · function

```
double UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::GetAverageExecutionTime(const FName InTimerName) const
```

AST · строки 837–850

```
839 Если (!Private::TransformGizmoLocals::bEnableProfiling)
841   Возвращает 0.0
844 Если (const TSharedPtr<FTimer>* FoundTimer = Timers.Find(InTimerName))
846   Возвращает (*FoundTimer)->GetAverageExecutionTime()
849 Возвращает 0.0
```

<a id="sym-1032842"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FindOrAddTimer

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 853 · function

```
TSharedPtr<FTimer> UE::Editor::InteractiveToolsFramework::FTransformGizmoProfiler::FindOrAddTimer(const FName InTimerName)
```

AST · строки 853–861

```
855 Если (const TSharedPtr<FTimer>* FoundTimer = Timers.Find(InTimerName))
857   Возвращает *FoundTimer
860 Возвращает Timers.Emplace(InTimerName, MakeShared<FTimer>(InTimerName))
```

<a id="sym-1032843"></a>

## UE::Editor::InteractiveToolsFramework::GetInteractionWorldDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 872 · function

```
FVector UE::Editor::InteractiveToolsFramework::GetInteractionWorldDirection(const UGizmoViewContext * InGizmoViewContext,const FKey & InDirection,EGizmoTransformMode InTransformMode)
```

AST · строки 872–898

```
874 Если (!InGizmoViewContext)
876   Возвращает FVector::ZeroVector
879 Объявляет — float VerticalComponent = InDirection == EKeys::Up ? -1.0f : InDirection == EKeys::Down ? 1.0f : 0.0f;
880 Объявляет — float HorizontalComponent = InDirection == EKeys::Left ? -1.0f : InDirection == EKeys::Right ? 1.0f : 0.0f;
883 Если (InTransformMode == EGizmoTransformMode::Rotate)
885   Вызывает Swap(VerticalComponent, HorizontalComponent)
886   Обновляет HorizontalComponent операцией *= с -1.0f
890 Объявляет — const FVector4 ScreenTransformedEnd = InGizmoViewContext->PixelToScreen(FVector2D(HorizontalComponent, VerticalComponent), false);
891 Объявляет — const FVector4 ScreenTransformedStart = InGizmoViewContext->PixelToScreen(FVector2D::ZeroVector);
894 Объявляет — const FVector TransformedEnd = InGizmoViewContext->ViewMatrices.GetInvViewProjectionMatrix().TransformFVector4(ScreenTransformedEnd);
895 Объявляет — const FVector TransformedStart = InGizmoViewContext->ViewMatrices.GetInvViewProjectionMatrix().TransformFVector4(ScreenTransformedStart);
897 Возвращает (TransformedEnd - TransformedStart).GetSafeNormal()
```

<a id="sym-1032844"></a>

## UE::Editor::InteractiveToolsFramework::GetScreenSpaceNudgeTransformAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 900 · function

```
TNudgeDelta<FVector> UE::Editor::InteractiveToolsFramework::GetScreenSpaceNudgeTransformAxis(const UGizmoViewContext * InGizmoViewContext,const FTransform & InTargetTransform,UEditorTRSGizmo::ENudgeDirection InNudgeDirection,const FKey & InNudgeKey)
```

AST · строки 900–949

```
902 Объявляет — FVector WorldDirection = FVector::ZeroVector;
903 Если (InNudgeDirection == UEditorTRSGizmo::ENudgeDirection::Secondary)
906   Записывает в WorldDirection значение InGizmoViewContext->GetViewDirection()
908   Если (InNudgeKey == EKeys::Down)
910     Обновляет WorldDirection операцией *= с -1.0f
913 Иначе
915   Записывает в WorldDirection значение GetInteractionWorldDirection(InGizmoViewContext, InNudgeKey, EGizmoTransformMode::Translate)
918 Объявляет — const FVector XAxis = InTargetTransform.GetUnitAxis(EAxis::X);
919 Объявляет — const FVector YAxis = InTargetTransform.GetUnitAxis(EAxis::Y);
920 Объявляет — const FVector ZAxis = InTargetTransform.GetUnitAxis(EAxis::Z);
922 Объявляет — FVector DotProducts;
923 Записывает в DotProducts.X значение FVector::DotProduct(XAxis, WorldDirection)
924 Записывает в DotProducts.Y значение FVector::DotProduct(YAxis, WorldDirection)
925 Записывает в DotProducts.Z значение FVector::DotProduct(ZAxis, WorldDirection)
928 Объявляет — const int32 MaxIndex = FMath::Max3Index(FMath::Abs(DotProducts.X), FMath::Abs(DotProducts.Y), FMath::Abs(DotProducts.Z));
930 Объявляет — FVector TransformAxis = FVector::ZeroVector;
931 Записывает в TransformAxis[MaxIndex] значение DotProducts[MaxIndex] > 0.0f ? 1.0f : -1.0f
933 Объявляет — const EAxisList::Type Axis = [MaxIndex] { switch (MaxIndex) { case 0: return EAxisList::X; case 1: return EAxisList::Y; case 2: return EAxisList::Z; default: return EAxisList::None; } }();
948 Возвращает { TransformAxis, Axis }
```

<a id="sym-1032845"></a>

## UE::Editor::InteractiveToolsFramework::GetScreenSpaceNudgeTransformAxis::__anon539ebcbb0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 934 · function

```
UE::Editor::InteractiveToolsFramework::GetScreenSpaceNudgeTransformAxis::__anon539ebcbb0102
```

Лямбда AST · строки 934–946

```
933 Захват лямбды — [MaxIndex]
935 Выбор ветви — switch (MaxIndex)
937   Ветка 0
938     Возвращает EAxisList::X
939   Ветка 1
940     Возвращает EAxisList::Y
941   Ветка 2
942     Возвращает EAxisList::Z
943   Ветка default
944     Возвращает EAxisList::None
```

<a id="sym-1032846"></a>

## UE::Editor::InteractiveToolsFramework::GetAbsoluteNudgeTransformAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 951 · function

```
TNudgeDelta<FVector> UE::Editor::InteractiveToolsFramework::GetAbsoluteNudgeTransformAxis(UEditorTRSGizmo::ENudgeDirection InNudgeDirection,const FKey & InNudgeKey)
```

AST · строки 951–976

```
953 Объявляет — FVector TransformAxis = FVector::ZeroVector;
954 Объявляет — EAxisList::Type Axis = EAxisList::None;
955 Если (InNudgeDirection == UEditorTRSGizmo::Horizontal)
957   Записывает в TransformAxis.X значение InNudgeKey == EKeys::Right ? 1.0f : InNudgeKey == EKeys::Left ? -1.0f : 0.0f
958   Записывает в Axis значение EAxisList::X
960 Иначе
962   Объявляет — const float Direction = InNudgeKey == EKeys::Up ? 1.0f : InNudgeKey == EKeys::Down ? -1.0f : 0.0f;
963   Если (InNudgeDirection == UEditorTRSGizmo::Vertical)
965     Записывает в TransformAxis.Y значение Direction
966     Записывает в Axis значение EAxisList::Y
968   Иначе
968     Если (InNudgeDirection == UEditorTRSGizmo::Secondary)
970       Записывает в TransformAxis.Z значение Direction
971       Записывает в Axis значение EAxisList::Z
975 Возвращает { TransformAxis, Axis }
```

<a id="sym-1032847"></a>

## UEditorTRSGizmo::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1360 · function

```
void UEditorTRSGizmo::Setup()
```

AST · строки 1360–1417

```
1362 Если (IsValid(GizmoElementRoot))
1364   Завершает вызов без значения
1367 Вызывает CacheSnappingStates()
1369 Вызывает UInteractiveGizmo::Setup()
1371 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
1373 Записывает в Profiler значение MakeShared<FTransformGizmoProfiler>()
1375 Вызывает SAssignNew(DirectionalCursorWidget, SGizmoCursor) .Image(UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::Get().GetBrush("Cursor.ArrowLeftRight")) .ColorAndOpacity(FLinearColor::Black) .Rotation_UObject(this, &UEditorTRSGizmo::GetCursorRotation)
1380 Вызывает SetupBehaviors()
1381 Вызывает SetupIndirectBehaviors()
1382 Вызывает SetupMaterials()
1383 Вызывает SetupOnHoverFunctions()
1384 Вызывает SetupOnClickFunctions()
1386 Записывает в DebugProvider значение NewObject<UGizmoDebugProvider>()
1387 Вызывает DebugProvider->Setup()
1391 Записывает в GizmoElementRoot значение NewObject<UGizmoElementGroup>()
1392 Вызывает GizmoElementRoot->SetConstantScale(true)
1393 Вызывает GizmoElementRoot->SetHoverMaterial(HoverAxisMaterial)
1394 Вызывает GizmoElementRoot->SetSelectMaterial(SelectAxisMaterial)
1395 Вызывает GizmoElementRoot->SetInteractMaterial(InteractAxisMaterial)
1396 Вызывает GizmoElementRoot->SetHoverLineColor(Style.HoverColor)
1397 Вызывает GizmoElementRoot->SetSelectVertexColor(Style.SelectColor)
1398 Вызывает GizmoElementRoot->SetInteractLineColor(Style.InteractColor)
1401 Записывает в RotateGimbalElement значение NewObject<UGizmoElementGimbal>()
1402 Вызывает RotateGimbalElement->SetHoverMaterial(HoverAxisMaterial)
1403 Вызывает RotateGimbalElement->SetSelectMaterial(SelectAxisMaterial)
1404 Вызывает RotateGimbalElement->SetInteractMaterial(InteractAxisMaterial)
1405 Вызывает RotateGimbalElement->SetHoverLineColor(Style.HoverColor)
1406 Вызывает RotateGimbalElement->SetInteractLineColor(Style.InteractColor)
1407 Вызывает GizmoElementRoot->Add(RotateGimbalElement)
1409 Вызывает UpdateElements()
1411 Записывает в bInInteraction значение false
1413 Вызывает SetModeLastHitPart(EGizmoTransformMode::None, ETransformGizmoPartIdentifier::Default)
1414 Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, ETransformGizmoPartIdentifier::TranslateScreenSpace)
1415 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, ETransformGizmoPartIdentifier::RotateArcball)
1416 Вызывает SetModeLastHitPart(EGizmoTransformMode::Scale, ETransformGizmoPartIdentifier::ScaleUniform)
```

<a id="sym-1032848"></a>

## UEditorTRSGizmo::SetupBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1419 · function

```
void UEditorTRSGizmo::SetupBehaviors()
```

AST · строки 1419–1554

```
1422 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
1423 Вызывает HoverBehavior->Initialize(this)
1424 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
1425 Записывает в HoverBehavior->HoverModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { // Filter out Alt unless we need it for duplication if (FInputDeviceState::IsAltKeyDown(InputDeviceState)) { return AllowsDragDuplicate(EDragDuplicateContext::Capture); } return true; }
1435 Вызывает AddInputBehavior(HoverBehavior)
1438 Объявляет — USingleClickAndDragBehavior* MouseBehavior = NewObject<USingleClickAndDragBehavior>();
1439 Записывает в MouseBehavior->bBeginDragIfClickTargetNotHit значение false
1440 Вызывает MouseBehavior->Initialize(this)
1441 Вызывает MouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
1442 Вызывает MouseBehavior->SetUsesUnboundedCursor( TAttribute<bool>::CreateLambda( [this]() { return CameraFollowsMovement() || IsRotationPrecisionMode(); } ) )
1451 Записывает в MouseBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { // Filter out Alt unless we need it for duplication if (FInputDeviceState::IsAltKeyDown(InputDeviceState)) { return AllowsDragDuplicate(EDragDuplicateContext::Capture); } return true; }
1461 Вызывает AddInputBehavior(MouseBehavior)
1462 Записывает в ClickAndDragBehaviorWeak значение MouseBehavior
1465 Если (const UInteractiveGizmoManager* const GizmoManager = GetGizmoManager())
1467   Если (const UContextObjectStore* const ContextObjectStore = GizmoManager->GetContextObjectStore())
1469     Если (IAssetEditorContextInterface* AssetEditorContext = ContextObjectStore->FindContext<IAssetEditorContextInterface>())
1471       Если (UTypedElementSelectionSet* SelectionSet = AssetEditorContext->GetMutableSelectionSet())
1473         Вызывает SelectionSet->OnChanged().AddUObject(this, &UEditorTRSGizmo::OnSelectionChanged)
1480 Объявляет — ULocalSingleClickAndDragBehavior* AltMiddleMouseBehavior = NewObject<ULocalSingleClickAndDragBehavior>();
1481 Вызывает AltMiddleMouseBehavior->SetUseMiddleMouseButton()
1482 Записывает в AltMiddleMouseBehavior->bBeginDragIfClickTargetNotHit значение false
1483 Записывает в AltMiddleMouseBehavior->CanBeginSingleClickAndDragSequenceFunc значение [this](const FInputDeviceRay& InDeviceRay) { // Only the translation controls are supported FInputRayHit RayHit; switch (GetHitPartInternal(InDeviceRay, RayHit)) { case ETransformGizmoPartIdentifier::TranslateAll: case ETransformGizmoPartIdentifier::TranslateXAxis: case ETransformGizmoPartIdentifier::TranslateYAxis: case ETransformGizmoPartIdentifier::TranslateZAxis: case ETransformGizmoPartIdentifier::TranslateXYPlanar: case ETransformGizmoPartIdentifier::TranslateXZPlanar: case ETransformGizmoPartIdentifier::TranslateYZPlanar: case ETransformGizmoPartIdentifier::TranslateScreenSpace: return RayHit; default: return FInputRayHit(); } }
1502 Записывает в AltMiddleMouseBehavior->ModifierCheckFunc значение [](const FInputDeviceState& InInputDeviceState) { return InInputDeviceState.bAltKeyDown; }
1506 Записывает в AltMiddleMouseBehavior->OnClickPressFunc значение [this](const FInputDeviceRay& InDragPos) { bOnlyUpdatePivot = true; OnClickPress(InDragPos); }
1511 Вызывает AltMiddleMouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY).MakeHigher())
1512 Вызывает AltMiddleMouseBehavior->Initialize(this)
1513 Вызывает AddInputBehavior(AltMiddleMouseBehavior)
1518 Объявляет — const TArray<FKey> NudgeKeys = {EKeys::Up, EKeys::Down, EKeys::Right, EKeys::Left};
1520 Объявляет — TArray<FKey> KeyInputBehaviorKeys;
1521 Вызывает KeyInputBehaviorKeys.Append(NudgeKeys)
1522 Вызывает KeyInputBehaviorKeys.Add(EKeys::Escape)
1524 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
1525 Вызывает KeyInputBehavior->Initialize(this, KeyInputBehaviorKeys)
1526 Записывает в KeyInputBehavior->bRequireAllKeys значение false
1527 Вызывает KeyInputBehavior->Modifiers.RegisterModifier(UE::Editor::ViewportInteractions::ShiftKeyMod, FInputDeviceState::IsShiftKeyDown)
1528 Вызывает KeyInputBehavior->Modifiers.RegisterModifier(UE::Editor::ViewportInteractions::AltKeyMod, FInputDeviceState::IsAltKeyDown)
1529 Вызывает KeyInputBehavior->Modifiers.RegisterModifier(UE::Editor::ViewportInteractions::CtrlKeyMod, FInputDeviceState::IsCtrlKeyDown)
1530 Записывает в KeyInputBehavior->bAlwaysUpdateModifiers значение true
1531 Записывает в KeyInputBehavior->ModifierCheckFunc значение [this, NudgeKeys](const FInputDeviceState& InputDeviceState) { const FKey& ActiveButton = InputDeviceState.Keyboard.ActiveKey.Button; if (bInInteraction) { return ActiveButton == EKeys::Escape; } if (FInputDeviceState::IsAltKeyDown(InputDeviceState)) { for (const FKey& Key : NudgeKeys) { if (Key == ActiveButton) { return true; } } } return false; }
1553 Вызывает AddInputBehavior(KeyInputBehavior)
```

<a id="sym-1032849"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1426 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0202(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 1426–1434

```
1425 Захват лямбды — [this]
1428 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState))
1430   Возвращает AllowsDragDuplicate(EDragDuplicateContext::Capture)
1433 Возвращает true
```

<a id="sym-1032850"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1445 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0302()
```

Лямбда AST · строки 1445–1447

```
1444 Захват лямбды — [this]
1446 Возвращает CameraFollowsMovement() || IsRotationPrecisionMode()
```

<a id="sym-1032851"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1452 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0402(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 1452–1460

```
1451 Захват лямбды — [this]
1454 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState))
1456   Возвращает AllowsDragDuplicate(EDragDuplicateContext::Capture)
1459 Возвращает true
```

<a id="sym-1032852"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1484 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0502(const FInputDeviceRay& InDeviceRay)
```

Лямбда AST · строки 1484–1501

```
1483 Захват лямбды — [this]
1486 Объявляет — FInputRayHit RayHit;
1487 Выбор ветви — switch (GetHitPartInternal(InDeviceRay, RayHit))
1489   Ветка ETransformGizmoPartIdentifier::TranslateAll
1490   Ветка ETransformGizmoPartIdentifier::TranslateXAxis
1491   Ветка ETransformGizmoPartIdentifier::TranslateYAxis
1492   Ветка ETransformGizmoPartIdentifier::TranslateZAxis
1493   Ветка ETransformGizmoPartIdentifier::TranslateXYPlanar
1494   Ветка ETransformGizmoPartIdentifier::TranslateXZPlanar
1495   Ветка ETransformGizmoPartIdentifier::TranslateYZPlanar
1496   Ветка ETransformGizmoPartIdentifier::TranslateScreenSpace
1497     Возвращает RayHit
1498   Ветка default
1499     Возвращает FInputRayHit()
```

<a id="sym-1032853"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1503 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0602(const FInputDeviceState& InInputDeviceState)
```

Лямбда AST · строки 1503–1505

```
1502 Захват лямбды — []
1504 Возвращает InInputDeviceState.bAltKeyDown
```

<a id="sym-1032854"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1507 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0702(const FInputDeviceRay& InDragPos)
```

Лямбда AST · строки 1507–1510

```
1506 Захват лямбды — [this]
1508 Записывает в bOnlyUpdatePivot значение true
1509 Вызывает OnClickPress(InDragPos)
```

<a id="sym-1032855"></a>

## UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1532 · function

```
UEditorTRSGizmo::SetupBehaviors::__anon539ebcbb0802(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 1532–1551

```
1531 Захват лямбды — [this, NudgeKeys]
1533 Объявляет — const FKey& ActiveButton = InputDeviceState.Keyboard.ActiveKey.Button;
1534 Если (bInInteraction)
1536   Возвращает ActiveButton == EKeys::Escape
1539 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState))
1541   Перебор — for (const FKey& Key : NudgeKeys)
1543     Если (Key == ActiveButton)
1545       Возвращает true
1550 Возвращает false
```

<a id="sym-1032856"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1556 · function

```
void UEditorTRSGizmo::SetupIndirectBehaviors()
```

AST · строки 1556–1853

```
1558 Объявляет — using namespace UE::Editor::ViewportInteractions;
1561 Объявляет — ULocalViewportClickDragBehavior* MiddleClickDragBehavior = NewObject<ULocalViewportClickDragBehavior>();
1562 Вызывает MiddleClickDragBehavior->Initialize()
1563 Вызывает MiddleClickDragBehavior->SetUsesUnboundedCursor(true)
1564 Вызывает MiddleClickDragBehavior->SetBindings({ FButtonBinding(EKeys::MiddleMouseButton).TriggersStart() })
1568 Записывает в MiddleClickDragBehavior->CanBeginClickDragFunc значение [this](const FInputDeviceRay& PressPos) { if (OnPreCanInteractDelegate.IsBound()) { FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true}); OnPreCanInteractDelegate.Broadcast(Desc); } static const FInputRayHit InvalidRayHit; // HACK: This lets this behavior win as a tiebreaker vs viewport interactions with the same binding priorities static const FInputRayHit ValidRayHit(UE_LARGE_WORLD_MAX); return (CanInteract() && Interaction.bPersistHandleSelection) ? ValidRayHit : InvalidRayHit; }
1581 Записывает в MiddleClickDragBehavior->OnDragStartFunc значение [this](const FInputDeviceRay& InDragStartPos) { bIndirectManipulation = true; // Check if scaling should always be uniform if (CurrentMode == EGizmoTransformMode::Scale && bUniformIndirectScale) { LastHitPart = ETransformGizmoPartIdentifier::ScaleUniform; } else if (LastHitPart == ETransformGizmoPartIdentifier::Default) { LastHitPart = GetCurrentModeLastHitPart(); } OnClickPress(InDragStartPos); OnDragStart(InDragStartPos); }
1596 Записывает в MiddleClickDragBehavior->OnDragFunc значение [this](const IViewportClickDragBehaviorTarget::FDragArgs& InDrag) { bIndirectManipulation = true; return OnClickDrag(InDrag.Ray); }
1601 Записывает в MiddleClickDragBehavior->OnDragEndFunc значение [this](const FInputDeviceRay& InDragEndPos) { bIndirectManipulation = false; return OnClickRelease(InDragEndPos, true); }
1606 Записывает в MiddleClickDragBehavior->OnEndCaptureFunc значение [this](IViewportClickDragBehaviorTarget::EEndCaptureReason Reason) { bIndirectManipulation = false; if (Reason == IViewportClickDragBehaviorTarget::EEndCaptureReason::Forced) { OnTerminateSingleClickAndDragSequence(); } }
1615 Вызывает AddInputBehavior(MiddleClickDragBehavior)
1618 Записывает в IndirectClickDragBehavior значение NewObject<ULocalViewportClickDragBehavior>()
1619 Вызывает IndirectClickDragBehavior->Initialize()
1620 Вызывает IndirectClickDragBehavior->SetUsesUnboundedCursor(true)
1622 Вызывает IndirectClickDragBehavior->SetBindings({ FButtonBinding(EKeys::LeftControl), FButtonBinding(EKeys::LeftMouseButton).Required(false).TriggersStart(), FButtonBinding(EKeys::RightMouseButton).Required(false).TriggersStart(), FButtonBinding(EKeys::MiddleMouseButton).Required(false).TriggersStart(), })
1629 Записывает в IndirectClickDragBehavior->CanBeginClickDragFunc значение [this](const FInputDeviceRay& PressPos) { if (OnPreCanInteractDelegate.IsBound()) { FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true}); OnPreCanInteractDelegate.Broadcast(Desc); } static const FInputRayHit InvalidRayHit; static const FInputRayHit ValidRayHit(TNumericLimits<double>::Max()); return CanInteract() ? ValidRayHit : InvalidRayHit; }
1642 Записывает в IndirectClickDragBehavior->OnDragStartFunc значение [this](const FInputDeviceRay& InDragStartPos) { bIndirectManipulation = true; // Check if scaling should always be uniform if (CurrentMode == EGizmoTransformMode::Scale && bUniformIndirectScale) { LastHitPart = ETransformGizmoPartIdentifier::ScaleUniform; } else if (LastHitPart == ETransformGizmoPartIdentifier::Default) { LastHitPart = GetCurrentModeLastHitPart(); } OnClickPress(InDragStartPos); OnDragStart(InDragStartPos); }
1657 Записывает в IndirectClickDragBehavior->OnDragFunc значение [this](const IViewportClickDragBehaviorTarget::FDragArgs& InDrag) { bIndirectManipulation = true; return OnClickDrag(InDrag.Ray); }
1662 Записывает в IndirectClickDragBehavior->OnDragEndFunc значение [this](const FInputDeviceRay& InDragEndPos) { bIndirectManipulation = false; return OnClickRelease(InDragEndPos, true); }
1667 Записывает в IndirectClickDragBehavior->OnEndCaptureFunc значение [this](IViewportClickDragBehaviorTarget::EEndCaptureReason Reason) { UE_CLOGF(ModeAxisOverride.IsSet(), LogEditorTRSGizmo, Log, "Dropping Mode axis override"); ModeAxisOverride.Reset(); bIndirectManipulation = false; if (Reason == IViewportClickDragBehaviorTarget::EEndCaptureReason::Forced) { OnTerminateSingleClickAndDragSequence(); } }
1679 Записывает в IndirectClickDragBehavior->OnStateUpdatedFunc значение [this](const FInputDeviceState& Input) { struct FSimpleButtonState { bool bDown = false; bool bPressed = false; FSimpleButtonState() = default; FSimpleButtonState(const FDeviceButtonState& InState) : bDown(InState.bDown), bPressed(InState.bPressed) { } static FSimpleButtonState Or(const FSimpleButtonState& A, const FSimpleButtonState& B) { FSimpleButtonState Result; Result.bDown = A.bDown || B.bDown; Result.bPressed = A.bPressed || B.bPressed; return Result; } static FSimpleButtonState And(const FSimpleButtonState& A, const FSimpleButtonState& B) { FSimpleButtonState Result; Result.bDown = A.bDown && B.bDown; Result.bPressed = Result.bDown && (A.bPressed || B.bPressed); return Result; } }; struct FSimpleBinding { FSimpleButtonState Button; EAxisList::Type Axis; }; const FMouseInputDeviceState& Mouse = Input.Mouse; // The binding list determines which axis has precedence. FSimpleBinding Bindings[3]; if (bSequentialIndirectAxesButtons) { Bindings[0] = { Mouse.Left, EAxisList::X }; Bindings[1] = { Mouse.Middle, EAxisList::Y }; Bindings[2] = { Mouse.Right, EAxisList::Z }; } else { // The middle button binding should be first here as it is potentially the LMB+RMB instead. // With additive axes off, the combination of LMB & RMB is equivalent to the MMB const FSimpleButtonState MiddleButton = bAdditiveIndirectAxes ? Mouse.Middle : FSimpleButtonState::Or(Mouse.Middle, FSimpleButtonState::And(Mouse.Left, Mouse.Right)); Bindings[0] = { MiddleButton, EAxisList::Z }; Bindings[1] = { Mouse.Left, EAxisList::X }; Bindings[2] = { Mouse.Right, EAxisList::Y }; } EAxisList::Type TargetAxes = EAxisList::None; if (bScreenSpaceIndirectOrthographicManipulation && GizmoViewContext && !GizmoViewContext->IsPerspectiveProjection()) { if (Input.Mouse.Right.bDown) { ModeAxisOverride = FModeAxisOverride { .Mode = EGizmoTransformMode::Rotate, .AxisToDraw = EAxisList::All, }; UpdateMode(); TargetAxes = EAxisList::Screen; } else if (Input.Mouse.Left.bDown) { TargetAxes = EAxisList::Screen; } } else if (bAdditiveIndirectAxes) { for (const FSimpleBinding& Binding : Bindings) { if (Binding.Button.bDown) { TargetAxes = static_cast<EAxisList::Type>(TargetAxes | Binding.Axis); } } } else { auto GetAxis = [&Bindings](bool bUsePressed) { for (const FSimpleBinding& Binding : Bindings) { if ((bUsePressed && Binding.Button.bPressed) || (!bUsePressed && Binding.Button.bDown)) { return Binding.Axis; } } return EAxisList::None; }; // Attempt to pull from bPressed so that the most recent mouse button gets priority TargetAxes = GetAxis(true); if (TargetAxes == EAxisList::None) { // Fall back to just bDown TargetAxes = GetAxis(false); } } // Disable indirect if the current axis is none if (TargetAxes == EAxisList::None) { if (bInInteraction) { // Otherwise, the EndDrag handler will call the click release if (!IndirectClickDragBehavior->IsDragging()) { UE_LOGF(LogEditorTRSGizmo, Verbose, "Calling OnClickRelease() from non-dragging indirect interaction"); OnClickRelease(Input, true); } } else { // Reset interaction visuals UpdateInteractingState(false, LastHitPart); } bIndirectManipulation = false; return; } // Switch to uniform scaling based on preferences (bUniformIndirectScale) or LMB + RMB being down const bool bUniformScaling = CurrentMode == EGizmoTransformMode::Scale && (bUniformIndirectScale || (!bAdditiveIndirectAxes && Input.Mouse.Left.bDown && Input.Mouse.Right.bDown)); // If "forcing" uniform scaling, we swap the actual axis with ScaleUniform const ETransformGizmoPartIdentifier HitPart = bUniformScaling ? ETransformGizmoPartIdentifier::ScaleUniform : GetPartForAxisList(TargetAxes); const ETransformGizmoPartIdentifier ModeLastHitPart = GetCurrentModeLastHitPart(); if (HitPart != ModeLastHitPart) { UE_LOGF(LogEditorTRSGizmo, Verbose, "Changing indirect target to %i", EnumToUnderlyingType(HitPart)); // When changing target hit parts in the middle of an interaction: // 1. Stop the current edit action // 2. Prepare to start a new edit action // Resetting drag accomplishes both: the current edit action is stopped and a new one // will be started when a new drag begins. if (bInInteraction) { if (!IndirectClickDragBehavior->IsDragging()) { // If the behavior is in a drag, the ResetDrag and OnDragEnd will handle this // Otherwise it would not be called OnClickRelease(Input, true); } // Resetting the drag means that the mouse movement threshold is reset // This helps prevent small errors when a user release two mouse buttons at once. IndirectClickDragBehavior->ResetDrag(Input); } LastHitPart = HitPart; SetModeLastHitPart(CurrentMode, HitPart); // Immediately change selection & interaction visualization // This prevents a UI flicker that would be caused while waiting // in the interstitial period between resetting the drag and starting a new drag. UpdateInteractingState(false, ModeLastHitPart); UpdateInteractingState(true, LastHitPart); } bIndirectManipulation = true; }
1852 Вызывает AddInputBehavior(IndirectClickDragBehavior)
```

<a id="sym-1032857"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1569 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0902(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 1569–1580

```
1568 Захват лямбды — [this]
1570 Если (OnPreCanInteractDelegate.IsBound())
1572   Объявляет — FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true});
1573   Вызывает OnPreCanInteractDelegate.Broadcast(Desc)
1576 Объявляет — static const FInputRayHit InvalidRayHit;
1578 Объявляет — static const FInputRayHit ValidRayHit(UE_LARGE_WORLD_MAX);
1579 Возвращает (CanInteract() && Interaction.bPersistHandleSelection) ? ValidRayHit : InvalidRayHit
```

<a id="sym-1032858"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1582 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0a02(const FInputDeviceRay& InDragStartPos)
```

Лямбда AST · строки 1582–1595

```
1581 Захват лямбды — [this]
1583 Записывает в bIndirectManipulation значение true
1585 Если (CurrentMode == EGizmoTransformMode::Scale && bUniformIndirectScale)
1587   Записывает в LastHitPart значение ETransformGizmoPartIdentifier::ScaleUniform
1589 Иначе
1589   Если (LastHitPart == ETransformGizmoPartIdentifier::Default)
1591     Записывает в LastHitPart значение GetCurrentModeLastHitPart()
1593 Вызывает OnClickPress(InDragStartPos)
1594 Вызывает OnDragStart(InDragStartPos)
```

<a id="sym-1032859"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1597 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0b02(const IViewportClickDragBehaviorTarget::FDragArgs& InDrag)
```

Лямбда AST · строки 1597–1600

```
1596 Захват лямбды — [this]
1598 Записывает в bIndirectManipulation значение true
1599 Возвращает OnClickDrag(InDrag.Ray)
```

<a id="sym-1032860"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1602 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0c02(const FInputDeviceRay& InDragEndPos)
```

Лямбда AST · строки 1602–1605

```
1601 Захват лямбды — [this]
1603 Записывает в bIndirectManipulation значение false
1604 Возвращает OnClickRelease(InDragEndPos, true)
```

<a id="sym-1032861"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1607 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0d02(IViewportClickDragBehaviorTarget::EEndCaptureReason Reason)
```

Лямбда AST · строки 1607–1613

```
1606 Захват лямбды — [this]
1608 Записывает в bIndirectManipulation значение false
1609 Если (Reason == IViewportClickDragBehaviorTarget::EEndCaptureReason::Forced)
1611   Вызывает OnTerminateSingleClickAndDragSequence()
```

<a id="sym-1032862"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1630 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0e02(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 1630–1641

```
1629 Захват лямбды — [this]
1631 Если (OnPreCanInteractDelegate.IsBound())
1633   Объявляет — FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true});
1634   Вызывает OnPreCanInteractDelegate.Broadcast(Desc)
1637 Объявляет — static const FInputRayHit InvalidRayHit;
1638 Объявляет — static const FInputRayHit ValidRayHit(TNumericLimits<double>::Max());
1640 Возвращает CanInteract() ? ValidRayHit : InvalidRayHit
```

<a id="sym-1032863"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1643 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb0f02(const FInputDeviceRay& InDragStartPos)
```

Лямбда AST · строки 1643–1656

```
1642 Захват лямбды — [this]
1644 Записывает в bIndirectManipulation значение true
1646 Если (CurrentMode == EGizmoTransformMode::Scale && bUniformIndirectScale)
1648   Записывает в LastHitPart значение ETransformGizmoPartIdentifier::ScaleUniform
1650 Иначе
1650   Если (LastHitPart == ETransformGizmoPartIdentifier::Default)
1652     Записывает в LastHitPart значение GetCurrentModeLastHitPart()
1654 Вызывает OnClickPress(InDragStartPos)
1655 Вызывает OnDragStart(InDragStartPos)
```

<a id="sym-1032864"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1658 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1002(const IViewportClickDragBehaviorTarget::FDragArgs& InDrag)
```

Лямбда AST · строки 1658–1661

```
1657 Захват лямбды — [this]
1659 Записывает в bIndirectManipulation значение true
1660 Возвращает OnClickDrag(InDrag.Ray)
```

<a id="sym-1032865"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1663 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1102(const FInputDeviceRay& InDragEndPos)
```

Лямбда AST · строки 1663–1666

```
1662 Захват лямбды — [this]
1664 Записывает в bIndirectManipulation значение false
1665 Возвращает OnClickRelease(InDragEndPos, true)
```

<a id="sym-1032866"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1668 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1202(IViewportClickDragBehaviorTarget::EEndCaptureReason Reason)
```

Лямбда AST · строки 1668–1677

```
1667 Захват лямбды — [this]
1669 Вызывает UE_CLOGF(ModeAxisOverride.IsSet(), LogEditorTRSGizmo, Log, "Dropping Mode axis override")
1670 Вызывает ModeAxisOverride.Reset()
1672 Записывает в bIndirectManipulation значение false
1673 Если (Reason == IViewportClickDragBehaviorTarget::EEndCaptureReason::Forced)
1675   Вызывает OnTerminateSingleClickAndDragSequence()
```

<a id="sym-1032867"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1680 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302(const FInputDeviceState& Input)
```

Лямбда AST · строки 1680–1851

```
1679 Захват лямбды — [this]
1681 Операция — struct FSimpleButtonState { bool bDown = false; bool bPressed = false; FSimpleButtonState() = default; FSimpleButtonState(const FDeviceButtonState& InState) : bDown(InState.bDown), bPressed(InState.bPressed) { } static FSimpleButtonState Or(const FSimpleButtonState& A, const FSimpleButtonState& B) { FSimpleButtonState Result; Result.bDown = A.bDown || B.bDown; Result.bPressed = A.bPressed || B.bPressed; return Result; } static FSimpleButtonState And(const FSimpleButtonState& A, const FSimpleButtonState& B) { FSimpleButtonState Result; Result.bDown = A.bDown && B.bDown; Result.bPressed = Result.bDown && (A.bPressed || B.bPressed); return Result; } }
1710 Операция — struct FSimpleBinding { FSimpleButtonState Button; EAxisList::Type Axis; }
1716 Объявляет — const FMouseInputDeviceState& Mouse = Input.Mouse;
1719 Объявляет — FSimpleBinding Bindings[3];
1720 Если (bSequentialIndirectAxesButtons)
1722   Записывает в Bindings[0] значение { Mouse.Left, EAxisList::X }
1723   Записывает в Bindings[1] значение { Mouse.Middle, EAxisList::Y }
1724   Записывает в Bindings[2] значение { Mouse.Right, EAxisList::Z }
1726 Иначе
1730   Объявляет — const FSimpleButtonState MiddleButton = bAdditiveIndirectAxes ? Mouse.Middle : FSimpleButtonState::Or(Mouse.Middle, FSimpleButtonState::And(Mouse.Left, Mouse.Right));
1732   Записывает в Bindings[0] значение { MiddleButton, EAxisList::Z }
1733   Записывает в Bindings[1] значение { Mouse.Left, EAxisList::X }
1734   Записывает в Bindings[2] значение { Mouse.Right, EAxisList::Y }
1737 Объявляет — EAxisList::Type TargetAxes = EAxisList::None;
1738 Если (bScreenSpaceIndirectOrthographicManipulation && GizmoViewContext && !GizmoViewContext->IsPerspectiveProjection())
1740   Если (Input.Mouse.Right.bDown)
1742     Записывает в ModeAxisOverride значение FModeAxisOverride { .Mode = EGizmoTransformMode::Rotate, .AxisToDraw = EAxisList::All, }
1747     Вызывает UpdateMode()
1749     Записывает в TargetAxes значение EAxisList::Screen
1751   Иначе
1751     Если (Input.Mouse.Left.bDown)
1753       Записывает в TargetAxes значение EAxisList::Screen
1756 Иначе
1756   Если (bAdditiveIndirectAxes)
1758     Перебор — for (const FSimpleBinding& Binding : Bindings)
1760       Если (Binding.Button.bDown)
1762         Записывает в TargetAxes значение static_cast<EAxisList::Type>(TargetAxes | Binding.Axis)
1766   Иначе
1768     Объявляет — auto GetAxis = [&Bindings](bool bUsePressed) { for (const FSimpleBinding& Binding : Bindings) { if ((bUsePressed && Binding.Button.bPressed) || (!bUsePressed && Binding.Button.bDown)) { return Binding.Axis; } } return EAxisList::None; };
1781     Записывает в TargetAxes значение GetAxis(true)
1783     Если (TargetAxes == EAxisList::None)
1786       Записывает в TargetAxes значение GetAxis(false)
1791 Если (TargetAxes == EAxisList::None)
1793   Если (bInInteraction)
1796     Если (!IndirectClickDragBehavior->IsDragging())
1798       Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "Calling OnClickRelease() from non-dragging indirect interaction")
1799       Вызывает OnClickRelease(Input, true)
1802   Иначе
1805     Вызывает UpdateInteractingState(false, LastHitPart)
1807   Записывает в bIndirectManipulation значение false
1808   Завершает вызов без значения
1812 Объявляет — const bool bUniformScaling = CurrentMode == EGizmoTransformMode::Scale && (bUniformIndirectScale || (!bAdditiveIndirectAxes && Input.Mouse.Left.bDown && Input.Mouse.Right.bDown));
1815 Объявляет — const ETransformGizmoPartIdentifier HitPart = bUniformScaling ? ETransformGizmoPartIdentifier::ScaleUniform : GetPartForAxisList(TargetAxes);
1817 Объявляет — const ETransformGizmoPartIdentifier ModeLastHitPart = GetCurrentModeLastHitPart();
1818 Если (HitPart != ModeLastHitPart)
1820   Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "Changing indirect target to %i", EnumToUnderlyingType(HitPart))
1826   Если (bInInteraction)
1828     Если (!IndirectClickDragBehavior->IsDragging())
1832       Вызывает OnClickRelease(Input, true)
1837     Вызывает IndirectClickDragBehavior->ResetDrag(Input)
1840   Записывает в LastHitPart значение HitPart
1841   Вызывает SetModeLastHitPart(CurrentMode, HitPart)
1846   Вызывает UpdateInteractingState(false, ModeLastHitPart)
1847   Вызывает UpdateInteractingState(true, LastHitPart)
1850 Записывает в bIndirectManipulation значение true
```

<a id="sym-1032868"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::FSimpleButtonState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1686 · prototype

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::FSimpleButtonState()
```

Явное объявление · строки 1686–1686

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1032869"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::FSimpleButtonState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1688 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::FSimpleButtonState(const FDeviceButtonState & InState)
```

AST · строки 1688–1691

```
1689 Инициализирует — : bDown(InState.bDown), bPressed(InState.bPressed)
1690 Пустое тело функции.
```

<a id="sym-1032870"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::Or

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1693 · function

```
FSimpleButtonState UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::Or(const FSimpleButtonState & A,const FSimpleButtonState & B)
```

AST · строки 1693–1699

```
1695 Объявляет — FSimpleButtonState Result;
1696 Записывает в Result.bDown значение A.bDown || B.bDown
1697 Записывает в Result.bPressed значение A.bPressed || B.bPressed
1698 Возвращает Result
```

<a id="sym-1032871"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::And

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1701 · function

```
FSimpleButtonState UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::FSimpleButtonState::And(const FSimpleButtonState & A,const FSimpleButtonState & B)
```

AST · строки 1701–1707

```
1703 Объявляет — FSimpleButtonState Result;
1704 Записывает в Result.bDown значение A.bDown && B.bDown
1705 Записывает в Result.bPressed значение Result.bDown && (A.bPressed || B.bPressed)
1706 Возвращает Result
```

<a id="sym-1032872"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::__anon539ebcbb1402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1769 · function

```
UEditorTRSGizmo::SetupIndirectBehaviors::__anon539ebcbb1302::__anon539ebcbb1402(bool bUsePressed)
```

Лямбда AST · строки 1769–1778

```
1768 Захват лямбды — [&Bindings]
1770 Перебор — for (const FSimpleBinding& Binding : Bindings)
1772   Если ((bUsePressed && Binding.Button.bPressed) || (!bUsePressed && Binding.Button.bDown))
1774     Возвращает Binding.Axis
1777 Возвращает EAxisList::None
```

<a id="sym-1032873"></a>

## UEditorTRSGizmo::SetupMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1855 · function

```
void UEditorTRSGizmo::SetupMaterials()
```

Передаёт управление UpdateMaterials без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1855–1858

```
1857 Вызывает UpdateMaterials()
```

<a id="sym-1032874"></a>

## UEditorTRSGizmo::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1860 · function

```
void UEditorTRSGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1860–1881

```
1862 Если (CanRender(RenderAPI))
1864   Объявляет — UGizmoElementBase::FRenderTraversalState RenderState;
1865   Вызывает RenderState.Initialize(UE::GizmoRenderingUtil::FSceneViewWrapper(*RenderAPI->GetSceneView()), GetGizmoTransform(), RenderAPI->GetCameraState().DPIScale)
1867   Объявляет — bool bRenderGizmos = IsVisible();
1868   Если (GizmoLocals::DoDebugDraw())
1870     Обновляет bRenderGizmos операцией &= с GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bDrawGizmos
1873   Если (bRenderGizmos)
1875     Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::RenderName)
1876     Вызывает GizmoElementRoot->Render(RenderAPI, RenderState)
1879   Вызывает DrawDebug(nullptr, RenderAPI, RenderState.PixelToWorldScale)
```

<a id="sym-1032875"></a>

## UEditorTRSGizmo::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1883 · function

```
void UEditorTRSGizmo::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1883–1904

```
1885 Если (CanRender(RenderAPI))
1887   Объявляет — UGizmoElementBase::FRenderTraversalState RenderState;
1888   Вызывает RenderState.Initialize(UE::GizmoRenderingUtil::FSceneViewWrapper(*RenderAPI->GetSceneView()), GetGizmoTransform())
1890   Объявляет — bool bRenderGizmos = true;
1891   Если (GizmoLocals::DoDebugDraw())
1893     Записывает в bRenderGizmos значение GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bDrawGizmos
1896   Если (bRenderGizmos)
1898     Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DrawHUDName)
1899     Вызывает GizmoElementRoot->DrawHUD(Canvas, RenderAPI, RenderState)
1902   Вызывает DrawDebug(Canvas, RenderAPI, RenderState.PixelToWorldScale)
```

<a id="sym-1032876"></a>

## UEditorTRSGizmo::GetCursorWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1906 · function

```
TSharedPtr<SWidget> UEditorTRSGizmo::GetCursorWidget(const ETransformGizmoPartIdentifier InHitPartId) const
```

AST · строки 1906–1939

```
1909 Если (!bInInteraction)
1911   Возвращает nullptr
1914 Выбор ветви — switch (CurrentMode)
1916   Ветка EGizmoTransformMode::Translate
1917     Выходит из ближайшего цикла или switch — break;
1919   Ветка EGizmoTransformMode::Rotate
1921     Если (InHitPartId != ETransformGizmoPartIdentifier::RotateArcball && !bIndirectManipulation && (RotateMode == EAxisRotateMode::Arc || RotateMode == EAxisRotateMode::ScreenArc))
1925       Возвращает DirectionalCursorWidget
1928     Выходит из ближайшего цикла или switch — break;
1930   Ветка EGizmoTransformMode::Scale
1931     Выходит из ближайшего цикла или switch — break;
1933   Ветка EGizmoTransformMode::None
1934   Ветка default
1935     Выходит из ближайшего цикла или switch — break;
1938 Возвращает nullptr
```

<a id="sym-1032877"></a>

## UEditorTRSGizmo::GetCursorRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1941 · function

```
float UEditorTRSGizmo::GetCursorRotation() const
```

AST · строки 1941–1944

```
1943 Возвращает CursorRotation
```

<a id="sym-1032878"></a>

## UEditorTRSGizmo::UpdateCursorRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1946 · function

```
void UEditorTRSGizmo::UpdateCursorRotation(const FInputDeviceRay & InPressPos)
```

AST · строки 1946–2028

```
1948 Объявляет — auto GetCursorRotation3D = [&](const FVector& InPointOnPlane, const double InAngleOffsetRad = 0.0) -> float // ie. add 90deg to the result { const FVector OriginToCursor = (InPointOnPlane - InteractionPlanarOrigin).GetSafeNormal(); const FVector CursorDirection = OriginToCursor ^ InteractionPlanarNormal; const FVector CursorDirectionScreenSpace = GizmoViewContext->ViewMatrices.GetViewMatrix().TransformVector(CursorDirection); const double SignedAngle = FMath::Atan2(-CursorDirectionScreenSpace.Y, CursorDirectionScreenSpace.X) + InAngleOffsetRad; // Update Debug { DebugData.CursorDirectionWS = CursorDirection; DebugData.CursorDirectionSS = FVector2D(CursorDirectionScreenSpace.X, -CursorDirectionScreenSpace.Y); } return static_cast<float>(SignedAngle); };
1966 Объявляет — auto GetCursorRotation2D = [&](const FVector2D& InCursorPosition, const double InAngleOffsetRad = 0.0) -> float // ie. add 90deg to the result { const FVector2D OriginToCursor = (InCursorPosition - InteractionScreenObjectPos2D).GetSafeNormal(); const double SignedAngle = FMath::Atan2(OriginToCursor.Y, OriginToCursor.X) + InAngleOffsetRad; // Update Debug { DebugData.CursorDirectionWS = FVector::ZeroVector; DebugData.CursorDirectionSS = FVector2D(OriginToCursor.X, -OriginToCursor.Y); } return static_cast<float>(SignedAngle); };
1981 Объявляет — using namespace UE::Editor::GizmoMath;
1983 Выбор ветви — switch (CurrentMode)
1985   Ветка EGizmoTransformMode::Translate
1986     Выходит из ближайшего цикла или switch — break;
1988   Ветка EGizmoTransformMode::Rotate
1990     Объявляет — FVector HitPoint;
1991     Если (ComputeProjectedPointOnPlaneFromScreen(GizmoViewContext, InPressPos.ScreenPosition, InteractionPlane, HitPoint))
1993       Записывает в CursorRotation значение GetCursorRotation3D(HitPoint)
1995     Иначе
1999       Записывает в CursorRotation значение GetCursorRotation2D(InPressPos.ScreenPosition)
2002     Выходит из ближайшего цикла или switch — break;
2004   Ветка EGizmoTransformMode::Scale
2006     Объявляет — constexpr double CursorAngleOffset = UE_DOUBLE_HALF_PI;
2007     Если (UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bUseScreenspaceScaling)
2009       Записывает в CursorRotation значение GetCursorRotation2D(InPressPos.ScreenPosition)
2011     Иначе
2013       Объявляет — FVector HitPoint;
2014       Если (!ComputeProjectedPointOnPlaneFromScreen(GizmoViewContext, InPressPos.ScreenPosition, InteractionPlane, HitPoint))
2016         Завершает вызов без значения
2019       Записывает в CursorRotation значение GetCursorRotation3D(HitPoint, CursorAngleOffset)
2022     Выходит из ближайшего цикла или switch — break;
2024   Ветка EGizmoTransformMode::None
2025   Ветка default
2026     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1032879"></a>

## UEditorTRSGizmo::UpdateCursorRotation::__anon539ebcbb1502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1949 · function

```
float UEditorTRSGizmo::UpdateCursorRotation::__anon539ebcbb1502(const FVector& InPointOnPlane, const double InAngleOffsetRad = 0.0)
```

Лямбда AST · строки 1949–1964

```
1948 Захват лямбды — [&]
1950 Объявляет — const FVector OriginToCursor = (InPointOnPlane - InteractionPlanarOrigin).GetSafeNormal();
1951 Объявляет — const FVector CursorDirection = OriginToCursor ^ InteractionPlanarNormal;
1953 Объявляет — const FVector CursorDirectionScreenSpace = GizmoViewContext->ViewMatrices.GetViewMatrix().TransformVector(CursorDirection);
1955 Объявляет — const double SignedAngle = FMath::Atan2(-CursorDirectionScreenSpace.Y, CursorDirectionScreenSpace.X) + InAngleOffsetRad;
1959 Записывает в DebugData.CursorDirectionWS значение CursorDirection
1960 Записывает в DebugData.CursorDirectionSS значение FVector2D(CursorDirectionScreenSpace.X, -CursorDirectionScreenSpace.Y)
1963 Возвращает static_cast<float>(SignedAngle)
```

<a id="sym-1032880"></a>

## UEditorTRSGizmo::UpdateCursorRotation::__anon539ebcbb1602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 1967 · function

```
float UEditorTRSGizmo::UpdateCursorRotation::__anon539ebcbb1602(const FVector2D& InCursorPosition, const double InAngleOffsetRad = 0.0)
```

Лямбда AST · строки 1967–1979

```
1966 Захват лямбды — [&]
1968 Объявляет — const FVector2D OriginToCursor = (InCursorPosition - InteractionScreenObjectPos2D).GetSafeNormal();
1970 Объявляет — const double SignedAngle = FMath::Atan2(OriginToCursor.Y, OriginToCursor.X) + InAngleOffsetRad;
1974 Записывает в DebugData.CursorDirectionWS значение FVector::ZeroVector
1975 Записывает в DebugData.CursorDirectionSS значение FVector2D(OriginToCursor.X, -OriginToCursor.Y)
1978 Возвращает static_cast<float>(SignedAngle)
```

<a id="sym-1032881"></a>

## UEditorTRSGizmo::UpdateCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2030 · function

```
void UEditorTRSGizmo::UpdateCursor(const EGizmoElementInteractionState InState,const ETransformGizmoPartIdentifier InHitPartId,const bool bIsExitingState)
```

AST · строки 2030–2089

```
2033 Если (UToolsContextCursorAPI* CursorAPI = GetGizmoManager()->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>())
2035   Если (bIsExitingState && (InState == EGizmoElementInteractionState::Hovering && !bInInteraction))
2039     Вызывает CursorAPI->ClearCursorOverride()
2041   Иначе
2043     Если (CameraFollowsMovement() || IsRotationPrecisionMode())
2045       Вызывает CursorAPI->SetCursorOverride(EMouseCursor::None)
2047     Иначе
2047       Если (const TSharedPtr<SWidget> CursorWidget = GetCursorWidget(InHitPartId); CursorWidget.IsValid())
2050         Если (CurrentMode == EGizmoTransformMode::Rotate)
2052           Вызывает CursorAPI->SetUseSoftwareCursor(true)
2055         Вызывает CursorAPI->SetCursorOverrideWidget(CursorWidget.ToSharedRef())
2057       Иначе
2057         Если (!CanInteractWithPart(InHitPartId))
2060           Вызывает CursorAPI->ClearCursorOverride()
2062         Иначе
2064           Объявляет — constexpr EMouseCursor::Type DefaultHoverCursor = EMouseCursor::CardinalCross;
2065           Объявляет — constexpr EMouseCursor::Type DefaultInteractionCursor = EMouseCursor::GrabHandClosed;
2067           Объявляет — EMouseCursor::Type CursorType = bInInteraction ? DefaultInteractionCursor : DefaultHoverCursor;
2069           Выбор ветви — switch (CurrentMode)
2071             Ветка EGizmoTransformMode::Translate
2072               Выходит из ближайшего цикла или switch — break;
2074             Ветка EGizmoTransformMode::Rotate
2075               Выходит из ближайшего цикла или switch — break;
2077             Ветка EGizmoTransformMode::Scale
2078               Выходит из ближайшего цикла или switch — break;
2080             Ветка EGizmoTransformMode::None
2081             Ветка default
2082               Выходит из ближайшего цикла или switch — break;
2085           Вызывает CursorAPI->SetCursorOverride(CursorType)
```

<a id="sym-1032882"></a>

## UEditorTRSGizmo::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2091 · function

```
void UEditorTRSGizmo::DrawDebug(FCanvas * InCanvas,IToolsContextRenderAPI * RenderAPI,const double InPixelToWorldScale)
```

AST · строки 2091–2263

```
2093 Если (!GizmoLocals::DoDebugDraw() || !EnumHasAnyFlags(RenderAPI->GetViewInteractionState(), EViewInteractionState::Focused))
2096   Завершает вызов без значения
2099 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DrawDebugName)
2101 Если (DebugProvider && GizmoElementRoot && RenderAPI->GetSceneView())
2103   Объявляет — const FGizmoDebugSettings& DebugSettings = GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug;
2105   Объявляет — UGizmoElementBase::FRenderTraversalState RenderState;
2106   Вызывает RenderState.Initialize(UE::GizmoRenderingUtil::FSceneViewWrapper(*RenderAPI->GetSceneView()), GetGizmoTransform())
2108   Если (InCanvas)
2110     Вызывает DebugProvider->DrawCanvas(FGizmoDebugObjectVariant(TInPlaceType<const UInteractiveGizmo*>(), this), InCanvas, RenderAPI, RenderState, DebugSettings)
2113     Если (DebugSettings.bDrawTiming)
2115       Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
2117       Объявляет — FIntRect ViewRectI = InCanvas->GetViewRect();
2118       Объявляет — FBox2D ViewRect = FBox2D(FVector2D(ViewRectI.Min), FVector2D(ViewRectI.Max));
2119       Объявляет — FVector2D ViewSize = ViewRect.Max - ViewRect.Min;
2121       Объявляет — constexpr float LabelPadding = 8.0f;
2122       Объявляет — constexpr float LabelFontHeight = 20.0f;
2124       Объявляет — auto DrawText = [&ViewSize, InCanvas](const FString& InString, const int32 RowOffset = 0, const FLinearColor& InColor = FLinearColor::Yellow) { FCanvasTextItem TextItem( FVector2D(LabelPadding * 2.0f, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(RowOffset + 1))), FText::FromString(InString), GEngine->GetMediumFont(), InColor); TextItem.EnableShadow(FLinearColor::Black, FVector2D(1.0f, 1.0f)); TextItem.Draw(InCanvas); };
2136       Объявляет — auto DrawTimer = [Profiler = Profiler, DrawText](const FName InTimerName, const int32 InRowOffset = 0, const FLinearColor& InColor = FLinearColor::Yellow) { const FString ExecutionTime = Profiler->GetAverageExecutionTimeStr(InTimerName); DrawText(FString::Printf(TEXT("%s Avg. Time: %s"), *InTimerName.ToString(), *ExecutionTime), InRowOffset, InColor); };
2145       Объявляет — constexpr float TextBackgroundBoxWidth = 300.0f;
2147       Объявляет — auto DrawSeparator = [ViewSize, InCanvas](const int32 InRowOffset = 0) { FCanvasLineItem LineItem( FVector2D(LabelPadding, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(InRowOffset + 1)) + LabelFontHeight * 0.5f), FVector2D(LabelPadding + TextBackgroundBoxWidth, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(InRowOffset + 1)) + LabelFontHeight * 0.5f)); LineItem.SetColor(FLinearColor::White.CopyWithNewOpacity(0.5f)); LineItem.LineThickness = 1.0f; LineItem.Draw(InCanvas); };
2157       Объявляет — int32 RowCounter = 1;
2158       Вызывает DrawTimer(PendingFunctionExecutionName, RowCounter++)
2159       Вызывает DrawTimer(GetActiveTransformName, RowCounter++)
2160       Вызывает DrawSeparator(RowCounter++)
2161       Вызывает DrawTimer(RenderName, RowCounter++)
2162       Вызывает DrawTimer(DrawHUDName, RowCounter++)
2163       Вызывает DrawTimer(DrawDebugName, RowCounter++)
2164       Вызывает DrawSeparator(RowCounter++)
2166       Объявляет — const FLinearColor ModeTimerColor = FLinearColor::White;
2167       Объявляет — const FLinearColor ActiveTimerColor = FLinearColor::Green;
2169       Операция — using FPartSet = FGizmoElementInteraction::FPartSet;
2170       Операция — using FPartRange = FPartSet::FPartRange;
2171       Объявляет — auto GetModeTimerColor = [this, ActiveTimerColor, ModeTimerColor](FPartSet&& InParts) { bool bIsAnyPartActive = false; InParts.ForEachPart([this, &bIsAnyPartActive](ETransformGizmoPartIdentifier PartId) { if (PartId == GetCurrentModeLastHitPart()) { bIsAnyPartActive = true; } }); return bIsAnyPartActive ? ActiveTimerColor : ModeTimerColor; };
2185       Выбор ветви — switch (CurrentMode)
2187         Ветка EGizmoTransformMode::Translate
2188           Вызывает DrawTimer( DragTranslateAxisName, RowCounter++, GetModeTimerColor(FPartSet(FPartRange{ ETransformGizmoPartIdentifier::TranslateXAxis, ETransformGizmoPartIdentifier::TranslateZAxis})))
2195           Вызывает DrawTimer( DragTranslatePlanarName, RowCounter++, GetModeTimerColor(FPartSet(FPartRange{ ETransformGizmoPartIdentifier::TranslateXYPlanar, ETransformGizmoPartIdentifier::TranslateXZPlanar})))
2202           Вызывает DrawTimer( DragTranslateUniformName, RowCounter++, GetModeTimerColor(FPartSet({ ETransformGizmoPartIdentifier::TranslateScreenSpace })))
2207           Выходит из ближайшего цикла или switch — break;
2209         Ветка EGizmoTransformMode::Rotate
2210           Вызывает DrawTimer( DragRotateAxisName, RowCounter++, GetModeTimerColor(FPartSet(FPartRange{ ETransformGizmoPartIdentifier::RotateXAxis, ETransformGizmoPartIdentifier::RotateZAxis})))
2217           Вызывает DrawTimer( DragRotateArcBallName, RowCounter++, GetModeTimerColor(FPartSet({ ETransformGizmoPartIdentifier::RotateArcball })))
2222           Вызывает DrawTimer( DragRotateScreenName, RowCounter++, GetModeTimerColor(FPartSet({ ETransformGizmoPartIdentifier::RotateScreenSpace })))
2227           Выходит из ближайшего цикла или switch — break;
2229         Ветка EGizmoTransformMode::Scale
2230           Вызывает DrawTimer( DragScaleAxisName, RowCounter++, GetModeTimerColor(FPartSet(FPartRange{ ETransformGizmoPartIdentifier::ScaleXAxis, ETransformGizmoPartIdentifier::ScaleZAxis})))
2237           Вызывает DrawTimer( DragScalePlanarName, RowCounter++, GetModeTimerColor(FPartSet(FPartRange({ ETransformGizmoPartIdentifier::ScaleXYPlanar, ETransformGizmoPartIdentifier::ScaleXZPlanar}))))
2244           Вызывает DrawTimer( DragScaleUniformName, RowCounter++, GetModeTimerColor(FPartSet({ ETransformGizmoPartIdentifier::ScaleUniform })))
2249           Выходит из ближайшего цикла или switch — break;
2251         Ветка EGizmoTransformMode::None
2252         Ветка EGizmoTransformMode::Max
2253         Ветка default
2254           Выходит из ближайшего цикла или switch — break;
2258   Иначе
2260     Вызывает DebugProvider->Draw(FGizmoDebugObjectVariant(TInPlaceType<const UInteractiveGizmo*>(), this), RenderAPI, RenderState, DebugSettings)
```

<a id="sym-1032883"></a>

## UEditorTRSGizmo::DrawDebug::__anon539ebcbb1702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2125 · function

```
UEditorTRSGizmo::DrawDebug::__anon539ebcbb1702(const FString& InString, const int32 RowOffset = 0, const FLinearColor& InColor = FLinearColor::Yellow)
```

Лямбда AST · строки 2125–2134

```
2124 Захват лямбды — [&ViewSize, InCanvas]
2126 Объявляет — FCanvasTextItem TextItem( FVector2D(LabelPadding * 2.0f, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(RowOffset + 1))), FText::FromString(InString), GEngine->GetMediumFont(), InColor);
2132 Вызывает TextItem.EnableShadow(FLinearColor::Black, FVector2D(1.0f, 1.0f))
2133 Вызывает TextItem.Draw(InCanvas)
```

<a id="sym-1032884"></a>

## UEditorTRSGizmo::DrawDebug::__anon539ebcbb1802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2137 · function

```
UEditorTRSGizmo::DrawDebug::__anon539ebcbb1802(const FName InTimerName, const int32 InRowOffset = 0, const FLinearColor& InColor = FLinearColor::Yellow)
```

Лямбда AST · строки 2137–2143

```
2136 Захват лямбды — [Profiler = Profiler, DrawText]
2138 Объявляет — const FString ExecutionTime = Profiler->GetAverageExecutionTimeStr(InTimerName);
2140 Вызывает DrawText(FString::Printf(TEXT("%s Avg. Time: %s"), *InTimerName.ToString(), *ExecutionTime), InRowOffset, InColor)
```

<a id="sym-1032885"></a>

## UEditorTRSGizmo::DrawDebug::__anon539ebcbb1902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2148 · function

```
UEditorTRSGizmo::DrawDebug::__anon539ebcbb1902(const int32 InRowOffset = 0)
```

Лямбда AST · строки 2148–2155

```
2147 Захват лямбды — [ViewSize, InCanvas]
2149 Объявляет — FCanvasLineItem LineItem( FVector2D(LabelPadding, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(InRowOffset + 1)) + LabelFontHeight * 0.5f), FVector2D(LabelPadding + TextBackgroundBoxWidth, ViewSize.Y - ((LabelPadding + LabelFontHeight) * static_cast<float>(InRowOffset + 1)) + LabelFontHeight * 0.5f));
2152 Вызывает LineItem.SetColor(FLinearColor::White.CopyWithNewOpacity(0.5f))
2153 Записывает в LineItem.LineThickness значение 1.0f
2154 Вызывает LineItem.Draw(InCanvas)
```

<a id="sym-1032886"></a>

## UEditorTRSGizmo::DrawDebug::__anon539ebcbb1a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2172 · function

```
UEditorTRSGizmo::DrawDebug::__anon539ebcbb1a02(FPartSet&& InParts)
```

Лямбда AST · строки 2172–2183

```
2171 Захват лямбды — [this, ActiveTimerColor, ModeTimerColor]
2173 Объявляет — bool bIsAnyPartActive = false;
2174 Вызывает InParts.ForEachPart([this, &bIsAnyPartActive](ETransformGizmoPartIdentifier PartId) { if (PartId == GetCurrentModeLastHitPart()) { bIsAnyPartActive = true; } })
2182 Возвращает bIsAnyPartActive ? ActiveTimerColor : ModeTimerColor
```

<a id="sym-1032887"></a>

## UEditorTRSGizmo::DrawDebug::__anon539ebcbb1a02::__anon539ebcbb1b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2175 · function

```
UEditorTRSGizmo::DrawDebug::__anon539ebcbb1a02::__anon539ebcbb1b02(ETransformGizmoPartIdentifier PartId)
```

Лямбда AST · строки 2175–2180

```
2174 Захват лямбды — [this, &bIsAnyPartActive]
2176 Если (PartId == GetCurrentModeLastHitPart())
2178   Записывает в bIsAnyPartActive значение true
```

<a id="sym-1032888"></a>

## UEditorTRSGizmo::BeginHoverSequenceHitTest

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2265 · function

```
FInputRayHit UEditorTRSGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 2265–2277

```
2267 Объявляет — const ETransformGizmoPartIdentifier PreviousHitPart = LastHitPart;
2268 Объявляет — const FInputRayHit RayHit = UpdateHoveredPart(PressPos);
2270 Если (RayHit.bHit && PreviousHitPart != LastHitPart)
2273   Вызывает UpdateCursor(EGizmoElementInteractionState::Hovering, LastHitPart, false)
2276 Возвращает RayHit
```

<a id="sym-1032889"></a>

## UEditorTRSGizmo::OnBeginHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2279 · function

```
void UEditorTRSGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 2279–2287

```
2281 Объявляет — const FInputRayHit RayHit = UpdateHoveredPart(DevicePos);
2283 Если (RayHit.bHit)
2285   Вызывает UpdateCursor(EGizmoElementInteractionState::Hovering, LastHitPart, false)
```

<a id="sym-1032890"></a>

## UEditorTRSGizmo::OnUpdateHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2289 · function

```
bool UEditorTRSGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 2289–2299

```
2291 Объявляет — const FInputRayHit RayHit = UpdateHoveredPart(DevicePos);
2293 Если (RayHit.bHit)
2295   Вызывает UpdateCursorRotation(DevicePos)
2298 Возвращает RayHit.bHit
```

<a id="sym-1032891"></a>

## UEditorTRSGizmo::OnEndHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2301 · function

```
void UEditorTRSGizmo::OnEndHover()
```

AST · строки 2301–2312

```
2303 Если (HitTarget)
2305   Если (LastHitPart != ETransformGizmoPartIdentifier::Default)
2307     Вызывает UpdateHoverState(false, LastHitPart)
2310   Вызывает UpdateCursor(EGizmoElementInteractionState::Hovering, LastHitPart, true)
```

<a id="sym-1032892"></a>

## UEditorTRSGizmo::UpdateHoveredPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2314 · function

```
FInputRayHit UEditorTRSGizmo::UpdateHoveredPart(const FInputDeviceRay & PressPos)
```

AST · строки 2314–2342

```
2316 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
2318 Если (!HitTarget)
2320   Возвращает FInputRayHit()
2323 Объявляет — FInputRayHit RayHit;
2324 Объявляет — const ETransformGizmoPartIdentifier HitPart = GetHitPartInternal(PressPos, RayHit);
2326 Если (HitPart != LastHitPart)
2328   Если (LastHitPart != ETransformGizmoPartIdentifier::Default)
2330     Вызывает UpdateHoverState(false, LastHitPart)
2333   Если (HitPart != ETransformGizmoPartIdentifier::Default)
2335     Вызывает UpdateHoverState(true, HitPart)
2338   Записывает в LastHitPart значение HitPart
2341 Возвращает RayHit
```

<a id="sym-1032893"></a>

## UEditorTRSGizmo::UpdateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2344 · function

```
void UEditorTRSGizmo::UpdateMode()
```

AST · строки 2344–2409

```
2346 Объявляет — auto GetTransformMode = [&]() { if (const FModeAxisOverride* Override = ModeAxisOverride.GetPtrOrNull()) { return Override->Mode; } if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoMode(); } const EToolContextTransformGizmoMode ActiveGizmoMode = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode(); switch (ActiveGizmoMode) { case EToolContextTransformGizmoMode::Translation: return EGizmoTransformMode::Translate; case EToolContextTransformGizmoMode::Rotation: return EGizmoTransformMode::Rotate; case EToolContextTransformGizmoMode::Scale: return EGizmoTransformMode::Scale; } return EGizmoTransformMode::None; };
2368 Объявляет — auto GetAxisToDraw = [&]() { if (const FModeAxisOverride* Override = ModeAxisOverride.GetPtrOrNull()) { return Override->AxisToDraw; } if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoAxisToDraw(TransformGizmoSource->GetGizmoMode()); } return EAxisList::Type::All; };
2382 Объявляет — const EGizmoTransformMode NewMode = GetTransformMode();
2383 Объявляет — const EAxisList::Type NewAxisToDraw = GetAxisToDraw();
2385 Если (NewMode != CurrentMode)
2387   Вызывает EnableMode(CurrentMode, EAxisList::None)
2388   Вызывает EnableMode(NewMode, NewAxisToDraw)
2390   Записывает в CurrentMode значение NewMode
2391   Записывает в CurrentAxisToDraw значение NewAxisToDraw
2393   Записывает в bTRSSnapDirty значение true
2396   Вызывает Profiler->Reset(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::RenderName)
2397   Вызывает Profiler->Reset(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DrawHUDName)
2398   Вызывает Profiler->Reset(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DrawDebugName)
2400 Иначе
2400   Если (NewAxisToDraw != CurrentAxisToDraw)
2402     Вызывает EnableMode(CurrentMode, NewAxisToDraw)
2403     Записывает в CurrentAxisToDraw значение NewAxisToDraw
2405   Иначе
2405     Если (CurrentMode == EGizmoTransformMode::Rotate && bGimbalRotationMode != GetRotationContext().bUseExplicitRotator)
2407       Вызывает UpdateRotationMode()
```

<a id="sym-1032894"></a>

## UEditorTRSGizmo::UpdateMode::__anon539ebcbb1c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2347 · function

```
UEditorTRSGizmo::UpdateMode::__anon539ebcbb1c02()
```

Лямбда AST · строки 2347–2366

```
2346 Захват лямбды — [&]
2348 Если (const FModeAxisOverride* Override = ModeAxisOverride.GetPtrOrNull())
2350   Возвращает Override->Mode
2353 Если (TransformGizmoSource)
2355   Возвращает TransformGizmoSource->GetGizmoMode()
2358 Объявляет — const EToolContextTransformGizmoMode ActiveGizmoMode = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode();
2359 Выбор ветви — switch (ActiveGizmoMode)
2361   Ветка EToolContextTransformGizmoMode::Translation
2361     Возвращает EGizmoTransformMode::Translate
2362   Ветка EToolContextTransformGizmoMode::Rotation
2362     Возвращает EGizmoTransformMode::Rotate
2363   Ветка EToolContextTransformGizmoMode::Scale
2363     Возвращает EGizmoTransformMode::Scale
2365 Возвращает EGizmoTransformMode::None
```

<a id="sym-1032895"></a>

## UEditorTRSGizmo::UpdateMode::__anon539ebcbb1d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2369 · function

```
UEditorTRSGizmo::UpdateMode::__anon539ebcbb1d02()
```

Лямбда AST · строки 2369–2380

```
2368 Захват лямбды — [&]
2370 Если (const FModeAxisOverride* Override = ModeAxisOverride.GetPtrOrNull())
2372   Возвращает Override->AxisToDraw
2375 Если (TransformGizmoSource)
2377   Возвращает TransformGizmoSource->GetGizmoAxisToDraw(TransformGizmoSource->GetGizmoMode())
2379 Возвращает EAxisList::Type::All
```

<a id="sym-1032896"></a>

## UEditorTRSGizmo::UpdateRotationMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2411 · function

```
void UEditorTRSGizmo::UpdateRotationMode()
```

AST · строки 2411–2469

```
2413 Вызывает EnableMode(EGizmoTransformMode::Rotate, CurrentAxisToDraw)
2415 Если (GetCurrentModeLastHitPart() != ETransformGizmoPartIdentifier::Default)
2417   Объявляет — const ETransformGizmoPartIdentifier PreviousHitPart = GetCurrentModeLastHitPart();
2419   Вызывает UpdateInteractingState(false, PreviousHitPart, true)
2421   Объявляет — ETransformGizmoPartIdentifier NewHitPart = ETransformGizmoPartIdentifier::RotateArcball;
2423   Объявляет — constexpr uint8 RotateId = static_cast<uint8>(EGizmoTransformMode::Rotate);
2424   Если (bGimbalRotationMode)
2426     Выбор ветви — switch (LastHitPartPerMode[RotateId])
2428       Ветка ETransformGizmoPartIdentifier::RotateXAxis
2429         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateXGimbal
2430         Выходит из ближайшего цикла или switch — break;
2431       Ветка ETransformGizmoPartIdentifier::RotateYAxis
2432         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateYGimbal
2433         Выходит из ближайшего цикла или switch — break;
2434       Ветка ETransformGizmoPartIdentifier::RotateZAxis
2435         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateZGimbal
2436         Выходит из ближайшего цикла или switch — break;
2437       Ветка ETransformGizmoPartIdentifier::RotateScreenSpace
2438         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateArcball
2439         Выходит из ближайшего цикла или switch — break;
2440       Ветка default
2441         Выходит из ближайшего цикла или switch — break;
2444   Иначе
2446     Выбор ветви — switch (LastHitPartPerMode[RotateId])
2448       Ветка ETransformGizmoPartIdentifier::RotateXGimbal
2449         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateXAxis
2450         Выходит из ближайшего цикла или switch — break;
2451       Ветка ETransformGizmoPartIdentifier::RotateYGimbal
2452         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateYAxis
2453         Выходит из ближайшего цикла или switch — break;
2454       Ветка ETransformGizmoPartIdentifier::RotateZGimbal
2455         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateZAxis
2456         Выходит из ближайшего цикла или switch — break;
2457       Ветка default
2458         Выходит из ближайшего цикла или switch — break;
2462   Вызывает SetModeLastHitPart(CurrentMode, NewHitPart)
2464   Вызывает UpdateSelectedState(true, NewHitPart)
2466   Объявляет — constexpr bool bInInteracting = true, bIdOnly = true;
2467   Вызывает UpdateInteractingState(bInInteracting, NewHitPart, bIdOnly)
```

<a id="sym-1032897"></a>

## UEditorTRSGizmo::EnableMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2471 · function

```
void UEditorTRSGizmo::EnableMode(EGizmoTransformMode InMode,EAxisList::Type InAxisListToDraw)
```

AST · строки 2471–2485

```
2473 Если (InMode == EGizmoTransformMode::Translate)
2475   Вызывает EnableTranslate(InAxisListToDraw)
2477 Иначе
2477   Если (InMode == EGizmoTransformMode::Rotate)
2479     Вызывает EnableRotate(InAxisListToDraw)
2481   Иначе
2481     Если (InMode == EGizmoTransformMode::Scale)
2483       Вызывает EnableScale(InAxisListToDraw)
```

<a id="sym-1032898"></a>

## UEditorTRSGizmo::EnableTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2487 · function

```
void UEditorTRSGizmo::EnableTranslate(EAxisList::Type InAxisListToDraw)
```

AST · строки 2487–2508

```
2489 Вызывает check(GizmoElementRoot)
2491 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::X);
2492 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Y);
2493 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Z);
2494 Объявляет — const bool bEnableAny = bEnableX || bEnableY || bEnableZ;
2496 Если (!TranslateGroupElement)
2498   Записывает в TranslateGroupElement значение MakeTranslateGroup(EAxisList::XYZ)
2499   Вызывает GizmoElementRoot->Add(TranslateGroupElement)
2502 Если (TranslateGroupElement)
2504   Вызывает TranslateGroupElement->SetAxisEnabled(InAxisListToDraw)
2505   Вызывает TranslateGroupElement->SetPlanarEnabled(UE::Editor::GizmoMath::GetAxisListFromBools(bEnableX, bEnableY, bEnableZ))
2506   Вызывает TranslateGroupElement->SetUniformEnabled(bEnableAny)
```

<a id="sym-1032899"></a>

## UEditorTRSGizmo::EnableRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2510 · function

```
void UEditorTRSGizmo::EnableRotate(EAxisList::Type InAxisListToDraw)
```

AST · строки 2510–2589

```
2512 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::X);
2513 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Y);
2514 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Z);
2515 Объявляет — const bool bEnableAll = bEnableX && bEnableY && bEnableZ;
2517 Записывает в bGimbalRotationMode значение (bEnableX || bEnableY || bEnableZ) && GetRotationContext().bUseExplicitRotator
2521 Если (!RotateAxisSetElement)
2523   Записывает в RotateAxisSetElement значение MakeRotateAxisSet(EAxisList::XYZ)
2524   Вызывает GizmoElementRoot->Add(RotateAxisSetElement)
2527 Если (RotateAxisSetElement)
2529   Вызывает RotateAxisSetElement->SetAxisEnabled(bGimbalRotationMode ? EAxisList::None : InAxisListToDraw)
2535 Объявляет — auto EnableRotateElement = [&](TObjectPtr<UGizmoElementRotateAxis>& InOutElement, const ETransformGizmoPartIdentifier InPartId, const EAxis::Type InAxis, const bool bEnableAxis, UGizmoElementGroup* InElementGroup) { if (bEnableAxis) { if (!InOutElement) { InOutElement = MakeRotateAxis(InPartId, InAxis); InElementGroup->Add(InOutElement); } } if (InOutElement) { const bool bEnableElement = bEnableAxis && bGimbalRotationMode; InOutElement->SetEnabled(bEnableElement); } };
2553 Вызывает EnableRotateElement(RotateXGimbalElement2, ETransformGizmoPartIdentifier::RotateXGimbal, EAxis::X, bEnableX, RotateGimbalElement)
2554 Вызывает EnableRotateElement(RotateYGimbalElement2, ETransformGizmoPartIdentifier::RotateYGimbal, EAxis::Y, bEnableY, RotateGimbalElement)
2555 Вызывает EnableRotateElement(RotateZGimbalElement2, ETransformGizmoPartIdentifier::RotateZGimbal, EAxis::Z, bEnableZ, RotateGimbalElement)
2557 Если (RotateGimbalElement && !RotateGimbalElement->GetSubElements().IsEmpty())
2559   Вызывает RotateGimbalElement->SetEnabled(bEnableAll && bGimbalRotationMode)
2564 Если (bEnableAll)
2566   Если (!RotateScreenSpaceElement2)
2568     Записывает в RotateScreenSpaceElement2 значение MakeRotateScreenSpaceHandle()
2569     Вызывает GizmoElementRoot->Add(RotateScreenSpaceElement2)
2572   Если (!RotateArcballElement)
2575     Записывает в RotateArcballElement значение MakeArcballCircleHandle(ETransformGizmoPartIdentifier::RotateArcball, 50.0f, FLinearColor::White)
2576     Вызывает GizmoElementRoot->Add(RotateArcballElement)
2580 Если (RotateScreenSpaceElement2)
2582   Вызывает RotateScreenSpaceElement2->SetEnabled(bEnableAll && !bGimbalRotationMode)
2585 Если (RotateArcballElement)
2587   Вызывает RotateArcballElement->SetEnabled(bEnableAll)
```

<a id="sym-1032900"></a>

## UEditorTRSGizmo::EnableRotate::__anon539ebcbb1e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2536 · function

```
UEditorTRSGizmo::EnableRotate::__anon539ebcbb1e02(TObjectPtr<UGizmoElementRotateAxis>& InOutElement, const ETransformGizmoPartIdentifier InPartId, const EAxis::Type InAxis, const bool bEnableAxis, UGizmoElementGroup* InElementGroup)
```

Лямбда AST · строки 2536–2551

```
2535 Захват лямбды — [&]
2537 Если (bEnableAxis)
2539   Если (!InOutElement)
2541     Записывает в InOutElement значение MakeRotateAxis(InPartId, InAxis)
2542     Вызывает InElementGroup->Add(InOutElement)
2546 Если (InOutElement)
2548   Объявляет — const bool bEnableElement = bEnableAxis && bGimbalRotationMode;
2549   Вызывает InOutElement->SetEnabled(bEnableElement)
```

<a id="sym-1032901"></a>

## UEditorTRSGizmo::EnableScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2591 · function

```
void UEditorTRSGizmo::EnableScale(EAxisList::Type InAxisListToDraw)
```

AST · строки 2591–2613

```
2593 Вызывает check(GizmoElementRoot)
2595 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
2597 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::X);
2598 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Y);
2599 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Z);
2601 Если (!ScaleGroupElement)
2603   Записывает в ScaleGroupElement значение MakeScaleGroup(EAxisList::XYZ)
2604   Вызывает GizmoElementRoot->Add(ScaleGroupElement)
2607 Если (ScaleGroupElement)
2609   Вызывает ScaleGroupElement->SetAxisEnabled(InAxisListToDraw)
2610   Вызывает ScaleGroupElement->SetPlanarEnabled(UE::Editor::GizmoMath::GetAxisListFromBools(bEnableX, bEnableY, bEnableZ))
2611   Вызывает ScaleGroupElement->SetUniformEnabled(bEnableX || bEnableY || bEnableZ)
```

<a id="sym-1032902"></a>

## UEditorTRSGizmo::GetCoordinateSystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2615 · function

```
EToolContextCoordinateSystem UEditorTRSGizmo::GetCoordinateSystem() const
```

AST · строки 2615–2623

```
2617 Если (TransformGizmoSource)
2619   Возвращает TransformGizmoSource->GetGizmoCoordSystemSpace()
2622 Возвращает GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem()
```

<a id="sym-1032903"></a>

## UEditorTRSGizmo::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2625 · function

```
EGizmoTransformScaleType UEditorTRSGizmo::GetScaleType() const
```

AST · строки 2625–2632

```
2627 Если (TransformGizmoSource)
2629   Возвращает TransformGizmoSource->GetScaleType()
2631 Возвращает FGizmoElementScaleInteraction::GetDefaultScaleType()
```

<a id="sym-1032904"></a>

## UEditorTRSGizmo::GetAxisMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2634 · function

```
FGizmoPerStateValueMaterialVariant UEditorTRSGizmo::GetAxisMaterials(const EAxis::Type InAxis)
```

AST · строки 2634–2644

```
2636 Объявляет — FGizmoPerStateValueMaterialVariant GizmoMaterials;
2637 Записывает в GizmoMaterials.Default значение FGizmoMaterialVariant{ GetAxisMaterialSolid(InAxis), { } }
2638 Записывает в GizmoMaterials.Hover значение FGizmoMaterialVariant{ HoverAxisMaterial, { } }
2639 Записывает в GizmoMaterials.Select значение FGizmoMaterialVariant{ SelectAxisMaterial, { } }
2640 Записывает в GizmoMaterials.Interact значение FGizmoMaterialVariant{ InteractAxisMaterial, { } }
2641 Записывает в GizmoMaterials.Subdue значение FGizmoMaterialVariant{ { }, GetAxisMaterialTranslucent(InAxis, true) }
2643 Возвращает GizmoMaterials
```

<a id="sym-1032905"></a>

## UEditorTRSGizmo::GetAxisColors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2646 · function

```
FGizmoPerStateValueLinearColor UEditorTRSGizmo::GetAxisColors(const EAxis::Type InAxis) const
```

AST · строки 2646–2649

```
2648 Возвращает GetAxisColors(EAxisList::FromAxis(InAxis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem()))
```

<a id="sym-1032906"></a>

## UEditorTRSGizmo::GetAxisColors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2651 · function

```
FGizmoPerStateValueLinearColor UEditorTRSGizmo::GetAxisColors(const EAxisList::Type InAxis) const
```

AST · строки 2651–2663

```
2653 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
2655 Объявляет — FGizmoPerStateValueLinearColor GizmoColors;
2656 Записывает в GizmoColors.Default значение GetAxisColor(InAxis, Style)
2657 Записывает в GizmoColors.Hover значение Style.HoverColor
2658 Записывает в GizmoColors.Select значение Style.SelectColor
2659 Записывает в GizmoColors.Interact значение Style.InteractColor
2660 Записывает в GizmoColors.Subdue значение Style.SubdueColor
2662 Возвращает GizmoColors
```

<a id="sym-1032907"></a>

## UEditorTRSGizmo::GetAxisMaterialSolid

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2665 · function

```
UMaterialInterface * UEditorTRSGizmo::GetAxisMaterialSolid(const EAxis::Type InAxis)
```

AST · строки 2665–2682

```
2667 Выбор ветви — switch (InAxis)
2669   Ветка EAxis::X
2670     Возвращает AxisMaterialX
2672   Ветка EAxis::Y
2673     Возвращает AxisMaterialY
2675   Ветка EAxis::Z
2676     Возвращает AxisMaterialZ
2678   Ветка EAxis::None
2679   Ветка default
2680     Возвращает nullptr
```

<a id="sym-1032908"></a>

## UEditorTRSGizmo::GetAxisMaterialTranslucent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2684 · function

```
UMaterialInterface * UEditorTRSGizmo::GetAxisMaterialTranslucent(const EAxis::Type InAxis,const bool bInSubdued)
```

AST · строки 2684–2701

```
2686 Выбор ветви — switch (InAxis)
2688   Ветка EAxis::X
2689     Возвращает bInSubdued ? AxisMaterialXSubdued : AxisMaterialXTranslucent
2691   Ветка EAxis::Y
2692     Возвращает bInSubdued ? AxisMaterialYSubdued : AxisMaterialYTranslucent
2694   Ветка EAxis::Z
2695     Возвращает bInSubdued ? AxisMaterialZSubdued : AxisMaterialZTranslucent
2697   Ветка EAxis::None
2698   Ветка default
2699     Возвращает nullptr
```

<a id="sym-1032909"></a>

## UEditorTRSGizmo::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2703 · function

```
void UEditorTRSGizmo::Tick(float DeltaTime)
```

AST · строки 2703–2775

```
2705 Если (bInInteraction && !bIndirectManipulation && !CameraFollowsMovement())
2707   Объявляет — const FVector NewViewLocation = GizmoViewContext->GetViewLocation();
2708   Если (NewViewLocation != CachedViewLocation)
2710     Объявляет — const FVector RawDelta = NewViewLocation - CachedViewLocation;
2712     Выбор ветви — switch (LastHitPart)
2714       Ветка ETransformGizmoPartIdentifier::TranslateScreenSpace
2715       Ветка ETransformGizmoPartIdentifier::TranslateXYPlanar
2716       Ветка ETransformGizmoPartIdentifier::TranslateXZPlanar
2717       Ветка ETransformGizmoPartIdentifier::TranslateYZPlanar
2719         Объявляет — const FVector ProjectedDelta = FVector::VectorPlaneProject(RawDelta, InteractionPlanarNormal);
2720         Обновляет InteractionPlanarCurrPoint операцией += с ProjectedDelta
2722         Выходит из ближайшего цикла или switch — break;
2723       Ветка ETransformGizmoPartIdentifier::TranslateXAxis
2724       Ветка ETransformGizmoPartIdentifier::TranslateYAxis
2725       Ветка ETransformGizmoPartIdentifier::TranslateZAxis
2727         Объявляет — const FVector LocalAxisDirection = UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(EAxis::FromAxisList(GetInteractionAxisList()));
2728         Обновляет InteractionAxisCurrParam операцией += с RawDelta.Dot(LocalAxisDirection)
2730         Выходит из ближайшего цикла или switch — break;
2731       Ветка default
2732         Выходит из ближайшего цикла или switch — break;
2735     Записывает в CachedViewLocation значение NewViewLocation
2739 Если (PendingDragFunction)
2741   Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::PendingFunctionExecutionName)
2743   Вызывает PendingDragFunction()
2744   Вызывает PendingDragFunction.Reset()
2747 Вызывает UpdateMode()
2749 Вызывает UpdateCameraAxisSource()
2752 Если (RotateGimbalElement && !RotateGimbalElement->GetSubElements().IsEmpty())
2754   Записывает в RotateGimbalElement->RotationContext значение GetRotationContext()
2757 Если (ActiveTarget)
2759   Записывает в CurrentTransform значение GetActiveTransform()
2762 Если (!bInInteraction && NudgeData.GetCurrentKey() != EKeys::AnyKey)
2764   Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
2766   Обновляет NudgeData.TimeSinceLastNudge операцией += с DeltaTime
2767   Если (NudgeData.TimeSinceLastNudge > NudgeInitialRepeatDelay)
2769     Если (FMath::Fmod(NudgeData.TimeSinceLastNudge - NudgeInitialRepeatDelay, NudgeRepeatInterval) < DeltaTime)
2771       Вызывает NudgeSelection(NudgeData.GetCurrentKey())
```

<a id="sym-1032910"></a>

## UEditorTRSGizmo::HandleWidgetModeChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2777 · function

```
void UEditorTRSGizmo::HandleWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 2777–2827

```
2779 Объявляет — auto GetTransformMode = [InWidgetMode]() { switch (InWidgetMode) { case UE::Widget::EWidgetMode::WM_Translate: return EGizmoTransformMode::Translate; case UE::Widget::EWidgetMode::WM_Rotate: return EGizmoTransformMode::Rotate; case UE::Widget::EWidgetMode::WM_Scale: return EGizmoTransformMode::Scale; default: return EGizmoTransformMode::None; } };
2789 Объявляет — const EGizmoTransformMode NewMode = GetTransformMode();
2791 Если (CurrentMode != EGizmoTransformMode::None && NewMode == CurrentMode)
2793   Объявляет — const ETransformGizmoPartIdentifier CurrentModeLastHitPart = GetCurrentModeLastHitPart();
2794   Объявляет — auto GetModeDefaultHitPart = [NewMode, CurrentModeLastHitPart, bGimbal = bGimbalRotationMode]() { const bool bIsRotateArcBall = (CurrentModeLastHitPart == ETransformGizmoPartIdentifier::RotateArcball); switch (NewMode) { case EGizmoTransformMode::Translate: return ETransformGizmoPartIdentifier::TranslateScreenSpace; case EGizmoTransformMode::Rotate: return bGimbal ? ETransformGizmoPartIdentifier::RotateArcball : bIsRotateArcBall ? ETransformGizmoPartIdentifier::RotateScreenSpace : ETransformGizmoPartIdentifier::RotateArcball; case EGizmoTransformMode::Scale: return ETransformGizmoPartIdentifier::ScaleUniform; default: return ETransformGizmoPartIdentifier::Default; } };
2810   Объявляет — const ETransformGizmoPartIdentifier DefaultHitPart = GetModeDefaultHitPart();
2811   Если (DefaultHitPart != CurrentModeLastHitPart)
2813     Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
2816     Вызывает ResetSelectedStates(CurrentMode)
2817     Вызывает ResetInteractingStates(CurrentMode)
2818     Вызывает ResetHoverStates(CurrentMode)
2820     Вызывает UpdateSelectedState(true, DefaultHitPart, true)
2821     Вызывает UpdateInteractingState(true, DefaultHitPart, true)
2822     Вызывает SetModeLastHitPart(CurrentMode, DefaultHitPart)
2826 Записывает в LastHitPart значение ETransformGizmoPartIdentifier::Default
```

<a id="sym-1032911"></a>

## UEditorTRSGizmo::HandleWidgetModeChanged::__anon539ebcbb1f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2780 · function

```
UEditorTRSGizmo::HandleWidgetModeChanged::__anon539ebcbb1f02()
```

Лямбда AST · строки 2780–2788

```
2779 Захват лямбды — [InWidgetMode]
2781 Выбор ветви — switch (InWidgetMode)
2783   Ветка UE::Widget::EWidgetMode::WM_Translate
2783     Возвращает EGizmoTransformMode::Translate
2784   Ветка UE::Widget::EWidgetMode::WM_Rotate
2784     Возвращает EGizmoTransformMode::Rotate
2785   Ветка UE::Widget::EWidgetMode::WM_Scale
2785     Возвращает EGizmoTransformMode::Scale
2786   Ветка default
2786     Возвращает EGizmoTransformMode::None
```

<a id="sym-1032912"></a>

## UEditorTRSGizmo::HandleWidgetModeChanged::__anon539ebcbb2002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2795 · function

```
UEditorTRSGizmo::HandleWidgetModeChanged::__anon539ebcbb2002()
```

Лямбда AST · строки 2795–2808

```
2794 Захват лямбды — [NewMode, CurrentModeLastHitPart, bGimbal = bGimbalRotationMode]
2796 Объявляет — const bool bIsRotateArcBall = (CurrentModeLastHitPart == ETransformGizmoPartIdentifier::RotateArcball);
2797 Выбор ветви — switch (NewMode)
2799   Ветка EGizmoTransformMode::Translate
2800     Возвращает ETransformGizmoPartIdentifier::TranslateScreenSpace
2801   Ветка EGizmoTransformMode::Rotate
2802     Возвращает bGimbal ? ETransformGizmoPartIdentifier::RotateArcball : bIsRotateArcBall ? ETransformGizmoPartIdentifier::RotateScreenSpace : ETransformGizmoPartIdentifier::RotateArcball
2803   Ветка EGizmoTransformMode::Scale
2804     Возвращает ETransformGizmoPartIdentifier::ScaleUniform
2805   Ветка default
2806     Возвращает ETransformGizmoPartIdentifier::Default
```

<a id="sym-1032913"></a>

## UEditorTRSGizmo::OnParametersChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2829 · function

```
void UEditorTRSGizmo::OnParametersChanged(const FGizmosParameters & InParameters)
```

AST · строки 2829–2885

```
2831 Если (InParameters.bSequentialIndirectAxesButtons != bSequentialIndirectAxesButtons)
2833   Записывает в bSequentialIndirectAxesButtons значение InParameters.bSequentialIndirectAxesButtons
2836 Если (InParameters.bAdditiveIndirectAxes != bAdditiveIndirectAxes)
2838   Записывает в bAdditiveIndirectAxes значение InParameters.bAdditiveIndirectAxes
2841 Если (InParameters.bScreenSpaceIndirectOrthographicManipulation != bScreenSpaceIndirectOrthographicManipulation)
2843   Записывает в bScreenSpaceIndirectOrthographicManipulation значение InParameters.bScreenSpaceIndirectOrthographicManipulation
2846 Если (InParameters.bUniformIndirectScale != bUniformIndirectScale)
2848   Записывает в bUniformIndirectScale значение InParameters.bUniformIndirectScale
2851 Записывает в DefaultRotateMode значение InParameters.RotateMode
2853 Если (const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>())
2855   Вызывает SetStyle(Settings->GizmosParameters.Style)
2857   Записывает в Interaction значение Settings->GizmosParameters.Interaction
2859   Если (GizmoLocals::DoDebugDraw() && !Settings->GizmosParameters.Debug.bFreezeDelta)
2863     Вызывает EndDeltas()
2865     Вызывает ResetInteractingStates(CurrentMode)
2869 Записывает в Interaction.bPersistHandleSelection значение InParameters.bPersistHandleSelection
2872 Если (!Interaction.bPersistHandleSelection)
2875   Записывает в Interaction.bPersistHandleSelection значение true
2877   Вызывает ResetSelectedStates(EGizmoTransformMode::None)
2880   Записывает в Interaction.bPersistHandleSelection значение false
2883 Вызывает UpdateMaterials()
2884 Вызывает UpdateElements()
```

<a id="sym-1032914"></a>

## UEditorTRSGizmo::MakeTranslateGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2887 · function

```
UGizmoElementTranslateGroup * UEditorTRSGizmo::MakeTranslateGroup(const EAxisList::Type InAxisList)
```

AST · строки 2887–2926

```
2889 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
2891 Объявляет — UGizmoElementTranslateGroup* Element = NewObject<UGizmoElementTranslateGroup>();
2893 Вызывает Element->Setup( static_cast<uint32>(ETransformGizmoPartIdentifier::TranslateAll), InAxisList, FTransformGizmoAccessorPrivate::MakeTranslateStyle(Style, TransparentVertexColorMaterial, GetSizeCoefficient()), FTransformGizmoAccessorPrivate::MakeTranslateAxisParameters(*this, ETransformGizmoPartIdentifier::TranslateXAxis, EAxis::X), FTransformGizmoAccessorPrivate::MakeTranslateAxisParameters(*this, ETransformGizmoPartIdentifier::TranslateYAxis, EAxis::Y), FTransformGizmoAccessorPrivate::MakeTranslateAxisParameters(*this, ETransformGizmoPartIdentifier::TranslateZAxis, EAxis::Z), FTransformGizmoAccessorPrivate::MakeTranslatePlanarParameters(*this, ETransformGizmoPartIdentifier::TranslateXYPlanar, EAxisList::XY, EAxis::Z), FTransformGizmoAccessorPrivate::MakeTranslatePlanarParameters(*this, ETransformGizmoPartIdentifier::TranslateYZPlanar, EAxisList::YZ, EAxis::X), FTransformGizmoAccessorPrivate::MakeTranslatePlanarParameters(*this, ETransformGizmoPartIdentifier::TranslateXZPlanar, EAxisList::XZ, EAxis::Y), static_cast<uint32>(ETransformGizmoPartIdentifier::TranslateScreenSpace))
2905 Вызывает Element->SetGetCurrentSnappingSettingsFunction([QueriesAPI = GetGizmoManager()->GetContextQueriesAPI()]() -> FToolContextSnappingConfiguration { if (QueriesAPI) { return QueriesAPI->GetCurrentSnappingSettings(); } return { }; })
2915 Если (IAssetEditorContextInterface* AssetEditorContext = GetGizmoManager()->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>())
2917   Если (IToolkitHost* ToolkitHost = AssetEditorContext->GetMutableToolkitHost())
2919     Вызывает Element->SetWidgetHost(ToolkitHost)
2923 Вызывает UpdateTranslateGroup(Element)
2925 Возвращает Element
```

<a id="sym-1032915"></a>

## UEditorTRSGizmo::MakeTranslateGroup::__anon539ebcbb2102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2906 · function

```
FToolContextSnappingConfiguration UEditorTRSGizmo::MakeTranslateGroup::__anon539ebcbb2102()
```

Лямбда AST · строки 2906–2913

```
2905 Захват лямбды — [QueriesAPI = GetGizmoManager()->GetContextQueriesAPI()]
2907 Если (QueriesAPI)
2909   Возвращает QueriesAPI->GetCurrentSnappingSettings()
2912 Возвращает { }
```

<a id="sym-1032916"></a>

## UEditorTRSGizmo::UpdateTranslateGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2928 · function

```
void UEditorTRSGizmo::UpdateTranslateGroup(UGizmoElementTranslateGroup * InElement)
```

AST · строки 2928–2947

```
2930 Если (!InElement)
2932   Завершает вызов без значения
2935 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
2937 Вызывает InElement->SetStyle( FTransformGizmoAccessorPrivate::MakeTranslateStyle(Style, TransparentVertexColorMaterial, GetSizeCoefficient()), FTransformGizmoAccessorPrivate::MakeTranslateAxisStyleOverride(*this, EAxis::X), FTransformGizmoAccessorPrivate::MakeTranslateAxisStyleOverride(*this, EAxis::Y), FTransformGizmoAccessorPrivate::MakeTranslateAxisStyleOverride(*this, EAxis::Z), FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyleOverride(*this, EAxisList::XY, EAxis::Z), FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyleOverride(*this, EAxisList::YZ, EAxis::X), FTransformGizmoAccessorPrivate::MakeTranslatePlanarStyleOverride(*this, EAxisList::XZ, EAxis::Y))
2946 Вызывает InElement->UpdateElements()
```

<a id="sym-1032917"></a>

## UEditorTRSGizmo::MakeScaleGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2949 · function

```
UGizmoElementScaleGroup * UEditorTRSGizmo::MakeScaleGroup(const EAxisList::Type InAxisList)
```

AST · строки 2949–2987

```
2951 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
2953 Объявляет — UGizmoElementScaleGroup* Element = NewObject<UGizmoElementScaleGroup>();
2955 Вызывает Element->Setup( static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleAll), FTransformGizmoAccessorPrivate::MakeScaleStyle(*this, Style, TransparentVertexColorMaterial, GetSizeCoefficient()), FTransformGizmoAccessorPrivate::MakeScaleAxisParameters(*this, ETransformGizmoPartIdentifier::ScaleXAxis, EAxis::X), FTransformGizmoAccessorPrivate::MakeScaleAxisParameters(*this, ETransformGizmoPartIdentifier::ScaleYAxis, EAxis::Y), FTransformGizmoAccessorPrivate::MakeScaleAxisParameters(*this, ETransformGizmoPartIdentifier::ScaleZAxis, EAxis::Z), FTransformGizmoAccessorPrivate::MakeScalePlanarParameters(*this, ETransformGizmoPartIdentifier::ScaleXYPlanar, EAxisList::XY, EAxis::Z), FTransformGizmoAccessorPrivate::MakeScalePlanarParameters(*this, ETransformGizmoPartIdentifier::ScaleYZPlanar, EAxisList::YZ, EAxis::X), FTransformGizmoAccessorPrivate::MakeScalePlanarParameters(*this, ETransformGizmoPartIdentifier::ScaleXZPlanar, EAxisList::XZ, EAxis::Y), static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleUniform))
2966 Вызывает Element->SetGetCurrentSnappingSettingsFunction([QueriesAPI = GetGizmoManager()->GetContextQueriesAPI()]() -> FToolContextSnappingConfiguration { if (QueriesAPI) { return QueriesAPI->GetCurrentSnappingSettings(); } return { }; })
2976 Если (IAssetEditorContextInterface* AssetEditorContext = GetGizmoManager()->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>())
2978   Если (IToolkitHost* ToolkitHost = AssetEditorContext->GetMutableToolkitHost())
2980     Вызывает Element->SetWidgetHost(ToolkitHost)
2984 Вызывает UpdateScaleGroup(Element)
2986 Возвращает Element
```

<a id="sym-1032918"></a>

## UEditorTRSGizmo::MakeScaleGroup::__anon539ebcbb2202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2967 · function

```
FToolContextSnappingConfiguration UEditorTRSGizmo::MakeScaleGroup::__anon539ebcbb2202()
```

Лямбда AST · строки 2967–2974

```
2966 Захват лямбды — [QueriesAPI = GetGizmoManager()->GetContextQueriesAPI()]
2968 Если (QueriesAPI)
2970   Возвращает QueriesAPI->GetCurrentSnappingSettings()
2973 Возвращает { }
```

<a id="sym-1032919"></a>

## UEditorTRSGizmo::UpdateScaleGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 2989 · function

```
void UEditorTRSGizmo::UpdateScaleGroup(UGizmoElementScaleGroup * InElement)
```

AST · строки 2989–3010

```
2991 Если (!InElement)
2993   Завершает вызов без значения
2996 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
2998 Вызывает InElement->SetStyle( FTransformGizmoAccessorPrivate::MakeScaleStyle(*this, Style, TransparentVertexColorMaterial, GetSizeCoefficient()), FTransformGizmoAccessorPrivate::MakeScaleAxisStyleOverride(*this, EAxis::X), FTransformGizmoAccessorPrivate::MakeScaleAxisStyleOverride(*this, EAxis::Y), FTransformGizmoAccessorPrivate::MakeScaleAxisStyleOverride(*this, EAxis::Z), FTransformGizmoAccessorPrivate::MakeScalePlanarStyleOverride(*this, EAxisList::XY, EAxis::Z), FTransformGizmoAccessorPrivate::MakeScalePlanarStyleOverride(*this, EAxisList::YZ, EAxis::X), FTransformGizmoAccessorPrivate::MakeScalePlanarStyleOverride(*this, EAxisList::XZ, EAxis::Y))
3007 Вызывает InElement->SetInteraction(Interaction.ScaleInteraction)
3009 Вызывает InElement->UpdateElements()
```

<a id="sym-1032920"></a>

## UEditorTRSGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3012 · function

```
UGizmoElementTorus * UEditorTRSGizmo::MakeRotateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & TorusAxis0,const FVector & TorusAxis1,UMaterialInterface * InMaterial)
```

AST · строки 3012–3037

```
3014 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
3016 Объявляет — UGizmoElementTorus* RotateAxisElement = NewObject<UGizmoElementTorus>();
3017 Вызывает RotateAxisElement->SetPartIdentifier(static_cast<uint32>(InPartId), true)
3018 Вызывает RotateAxisElement->SetCenter(FVector::ZeroVector)
3019 Вызывает RotateAxisElement->SetNumSegments(Style.RotateStyle.AxisStyle.NumSegments)
3020 Вызывает RotateAxisElement->SetNumInnerSlices(Style.RotateStyle.AxisStyle.NumInnerSlices)
3021 Вызывает RotateAxisElement->SetAxisBitangent(TorusAxis0)
3022 Вызывает RotateAxisElement->SetAxisTangent(TorusAxis1)
3023 Объявляет — const FVector TorusNormal = RotateAxisElement->GetAxisTangent() ^ RotateAxisElement->GetAxisBitangent();
3024 Вызывает RotateAxisElement->SetPartialType(EGizmoElementPartialType::PartialViewDependent)
3025 Вызывает RotateAxisElement->SetPartialStartAngle(0.0f)
3026 Вызывает RotateAxisElement->SetPartialEndAngle(UE_PI)
3027 Вызывает RotateAxisElement->SetViewDependentAxis(TorusNormal)
3028 Вызывает RotateAxisElement->SetViewAlignType(EGizmoElementViewAlignType::Axial)
3029 Вызывает RotateAxisElement->SetViewAlignAxialAngleTol(static_cast<float>(UE_DOUBLE_SMALL_NUMBER))
3030 Вызывает RotateAxisElement->SetViewAlignAxis(TorusNormal)
3031 Вызывает RotateAxisElement->SetViewAlignNormal(TorusAxis1)
3032 Вызывает RotateAxisElement->SetMaterial(InMaterial)
3033 Вызывает RotateAxisElement->SetSubdueMaterial(InMaterial)
3034 Вызывает UpdateRotateAxis(RotateAxisElement)
3036 Возвращает RotateAxisElement
```

<a id="sym-1032921"></a>

## UEditorTRSGizmo::UpdateRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3039 · function

```
void UEditorTRSGizmo::UpdateRotateAxis(UGizmoElementTorus * InElement)
```

AST · строки 3039–3057

```
3041 Если (!InElement)
3043   Завершает вызов без значения
3046 Объявляет — const float SizeCoeff = GetSizeCoefficient();
3048 Вызывает InElement->SetRadius(((Style.RotateStyle.AxisStyle.Radius * Style.GetModifiedAxisSizeMultiplier())) * SizeCoeff)
3049 Вызывает InElement->SetInnerRadius(FMath::Max(Style.MinLineThickness * 0.5f, Style.RotateStyle.AxisStyle.LineThickness * Style.LineThicknessMultiplier) * SizeCoeff)
3051 Вызывает InElement->SetHoverLineColor(Style.HoverColor)
3052 Вызывает InElement->SetHoverVertexColor(Style.HoverColor)
3053 Вызывает InElement->SetInteractLineColor(Style.InteractColor)
3054 Вызывает InElement->SetInteractVertexColor(Style.InteractColor)
3056 Вызывает UpdateElement(InElement, Style.RotateStyle.AxisStyle)
```

<a id="sym-1032922"></a>

## UEditorTRSGizmo::MakeRotateAxisSet

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3059 · function

```
UGizmoElementRotateAxisSet * UEditorTRSGizmo::MakeRotateAxisSet(const EAxisList::Type InAxisList)
```

AST · строки 3059–3083

```
3061 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
3063 Объявляет — UGizmoElementRotateAxisSet* Element = NewObject<UGizmoElementRotateAxisSet>();
3065 Вызывает Element->Setup( InAxisList, FTransformGizmoAccessorPrivate::MakeRotateAxisStyle(Style, TransparentVertexColorMaterial, GetSizeCoefficient()), FTransformGizmoAccessorPrivate::MakeRotateAxisParameters(*this, ETransformGizmoPartIdentifier::RotateXAxis, EAxis::X), FTransformGizmoAccessorPrivate::MakeRotateAxisParameters(*this, ETransformGizmoPartIdentifier::RotateYAxis, EAxis::Y), FTransformGizmoAccessorPrivate::MakeRotateAxisParameters(*this, ETransformGizmoPartIdentifier::RotateZAxis, EAxis::Z))
3072 Если (IAssetEditorContextInterface* AssetEditorContext = GetGizmoManager()->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>())
3074   Если (IToolkitHost* ToolkitHost = AssetEditorContext->GetMutableToolkitHost())
3076     Вызывает Element->SetWidgetHost(ToolkitHost)
3080 Вызывает UpdateRotateAxisSet(Element)
3082 Возвращает Element
```

<a id="sym-1032923"></a>

## UEditorTRSGizmo::UpdateRotateAxisSet

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3085 · function

```
void UEditorTRSGizmo::UpdateRotateAxisSet(UGizmoElementRotateAxisSet * InElement)
```

AST · строки 3085–3101

```
3087 Если (!InElement)
3089   Завершает вызов без значения
3092 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
3094 Вызывает InElement->SetStyle( FTransformGizmoAccessorPrivate::MakeRotateAxisStyle(Style, TransparentVertexColorMaterial, GetSizeCoefficient()), FTransformGizmoAccessorPrivate::MakeRotateAxisStyleOverride(*this, EAxis::X), FTransformGizmoAccessorPrivate::MakeRotateAxisStyleOverride(*this, EAxis::Y), FTransformGizmoAccessorPrivate::MakeRotateAxisStyleOverride(*this, EAxis::Z))
3100 Вызывает InElement->UpdateElements()
```

<a id="sym-1032924"></a>

## UEditorTRSGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3103 · function

```
UGizmoElementRotateAxis * UEditorTRSGizmo::MakeRotateAxis(const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis)
```

AST · строки 3103–3136

```
3105 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
3107 Объявляет — UGizmoElementRotateAxis* Element = NewObject<UGizmoElementRotateAxis>();
3109 Вызывает Element->SetGizmoViewContext(GizmoViewContext)
3111 Объявляет — const FGizmoPerStateValueMaterialVariant GizmoMaterials = GetAxisMaterials(InAxis);
3112 Объявляет — const FGizmoPerStateValueLinearColor GizmoColors = GetAxisColors(InAxis);
3114 Вызывает Element->Setup( static_cast<uint32>(InPartId), EAxisList::FromAxis(InAxis), FTransformGizmoAccessorPrivate::MakeRotateAxisStyle( Style, GizmoMaterials, GizmoColors, GetAxisMaterialTranslucent(InAxis), TransparentVertexColorMaterial, GetSizeCoefficient()))
3125 Если (IAssetEditorContextInterface* AssetEditorContext = GetGizmoManager()->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>())
3127   Если (IToolkitHost* ToolkitHost = AssetEditorContext->GetMutableToolkitHost())
3129     Вызывает Element->SetWidgetHost(ToolkitHost)
3133 Вызывает UpdateRotateAxis(Element, InAxis)
3135 Возвращает Element
```

<a id="sym-1032925"></a>

## UEditorTRSGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3138 · function

```
UGizmoElementTorus * UEditorTRSGizmo::MakeRotateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & TorusAxis0,const FVector & TorusAxis1,UMaterialInterface * InMaterial,UMaterialInterface * InCurrentMaterial)
```

Возвращает результат UTransformGizmo::MakeRotateAxis с аргументами InPartId, TorusAxis0, TorusAxis1, InMaterial, InCurrentMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3138–3141

```
3140 Возвращает UTransformGizmo::MakeRotateAxis(InPartId, TorusAxis0, TorusAxis1, InMaterial, InCurrentMaterial)
```

<a id="sym-1032926"></a>

## UEditorTRSGizmo::UpdateRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3143 · function

```
void UEditorTRSGizmo::UpdateRotateAxis(UGizmoElementRotateAxis * InElement,const EAxis::Type InAxis)
```

AST · строки 3143–3159

```
3145 Если (!InElement)
3147   Завершает вызов без значения
3150 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
3152 Объявляет — const FGizmoPerStateValueMaterialVariant GizmoMaterials = GetAxisMaterials(InAxis);
3153 Объявляет — const FGizmoPerStateValueLinearColor GizmoColors = GetAxisColors(InAxis);
3155 Вызывает InElement->SetStyle( FTransformGizmoAccessorPrivate::MakeRotateAxisStyle(Style, GizmoMaterials, GizmoColors, GetAxisMaterialTranslucent(InAxis), TransparentVertexColorMaterial, GetSizeCoefficient()))
3158 Вызывает InElement->UpdateElements()
```

<a id="sym-1032927"></a>

## UEditorTRSGizmo::MakeRotateAxisArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3161 · function

```
UGizmoElementArc * UEditorTRSGizmo::MakeRotateAxisArc(ETransformGizmoPartIdentifier InPartId,const FVector & InAxis0,const FVector & InAxis1,UMaterialInterface * InMaterial)
```

AST · строки 3161–3182

```
3163 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
3165 Объявляет — UGizmoElementArc* RotateArcElement = NewObject<UGizmoElementArc>();
3166 Вызывает RotateArcElement->SetPartIdentifier(static_cast<uint32>(InPartId), true)
3167 Вызывает RotateArcElement->SetCenter(FVector::ZeroVector)
3168 Вызывает RotateArcElement->SetNumSegments(Style.RotateStyle.AxisStyle.NumSegments)
3169 Вызывает RotateArcElement->SetAxisBitangent(InAxis0)
3170 Вызывает RotateArcElement->SetAxisTangent(InAxis1)
3171 Вызывает RotateArcElement->SetPartialType(EGizmoElementPartialType::Partial)
3172 Вызывает RotateArcElement->SetViewAlignType(EGizmoElementViewAlignType::None)
3174 Вызывает RotateArcElement->SetHittableState(false)
3175 Вызывает RotateArcElement->SetEnabledForDefaultState(true)
3176 Вызывает RotateArcElement->SetEnabledForHoveringState(true)
3177 Вызывает RotateArcElement->SetEnabledForInteractingState(true)
3179 Вызывает UpdateRotateAxisArc(RotateArcElement, InMaterial)
3181 Возвращает RotateArcElement
```

<a id="sym-1032928"></a>

## UEditorTRSGizmo::UpdateRotateAxisArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3184 · function

```
void UEditorTRSGizmo::UpdateRotateAxisArc(UGizmoElementArc * InElement,UMaterialInterface * InMaterial)
```

AST · строки 3184–3208

```
3186 Если (!InElement)
3188   Завершает вызов без значения
3191 Объявляет — const float SizeCoeff = GetSizeCoefficient();
3193 Вызывает InElement->SetRadius(((Style.RotateStyle.AxisStyle.Radius * Style.GetModifiedAxisSizeMultiplier())) * SizeCoeff)
3194 Вызывает InElement->SetInnerRadius(0.0f)
3196 Вызывает InElement->SetPartialStartAngle(0.0)
3197 Вызывает InElement->SetPartialEndAngle(UE_DOUBLE_TWO_PI)
3199 Вызывает InElement->SetMaterial(InMaterial)
3200 Вызывает InElement->SetSubdueMaterial(InMaterial)
3202 Вызывает InElement->SetHoverLineColor(Style.HoverColor)
3203 Вызывает InElement->SetHoverVertexColor(Style.HoverColor)
3204 Вызывает InElement->SetInteractLineColor(Style.InteractColor)
3205 Вызывает InElement->SetInteractVertexColor(Style.InteractColor)
3207 Вызывает UpdateElement(InElement, Style.RotateStyle.AxisStyle)
```

<a id="sym-1032929"></a>

## UEditorTRSGizmo::MakeArcballCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3210 · function

```
UGizmoElementCircle * UEditorTRSGizmo::MakeArcballCircleHandle(ETransformGizmoPartIdentifier InPartId,float InRadius,const FLinearColor & InColor)
```

AST · строки 3210–3234

```
3212 Объявляет — UGizmoElementCircle* Element = NewObject<UGizmoElementCircle>();
3213 Вызывает Element->SetPartIdentifier(static_cast<uint32>(InPartId), true)
3214 Вызывает Element->SetHitPriority(-10)
3215 Вызывает Element->SetCenter(FVector::ZeroVector)
3216 Вызывает Element->SetAxisBitangent(FVector::UpVector)
3217 Вызывает Element->SetAxisTangent(-FVector::RightVector)
3218 Вызывает Element->SetViewAlignType(EGizmoElementViewAlignType::PointOnly)
3219 Вызывает Element->SetViewAlignNormal(-FVector::ForwardVector)
3222 Вызывает Element->SetDrawMesh(false)
3223 Вызывает Element->SetHitMesh(false)
3224 Вызывает Element->SetDrawLine(false)
3225 Вызывает Element->SetHitLine(false)
3227 Вызывает Element->SetEnabledForDefaultState(true)
3228 Вызывает Element->SetEnabledForHoveringState(true)
3229 Вызывает Element->SetEnabledForInteractingState(true)
3231 Вызывает UpdateArcballCircleHandle(Element)
3233 Возвращает Element
```

<a id="sym-1032930"></a>

## UEditorTRSGizmo::UpdateArcballCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3236 · function

```
void UEditorTRSGizmo::UpdateArcballCircleHandle(UGizmoElementCircle * InElement)
```

AST · строки 3236–3290

```
3238 Если (!InElement)
3240   Завершает вызов без значения
3243 Объявляет — const float SizeCoeff = GetSizeCoefficient();
3245 Объявляет — const FLinearColor FillColor = Style.RotateStyle.ArcballStyle.Colors.Default.Get(FLinearColor::White);
3246 Объявляет — const FLinearColor LineColor = Style.RotateStyle.ArcballStyle.LineColors.Default.Get(FLinearColor::White);
3248 Вызывает InElement->SetViewDepthOffset(100.0f)
3252 Вызывает InElement->SetDrawMesh(true)
3253 Вызывает InElement->SetHitMesh(true)
3255 Вызывает InElement->SetVertexColor(FLinearColor::Transparent)
3256 Вызывает InElement->SetMaterial(TransparentVertexColorMaterial)
3258 Вызывает InElement->SetHoverVertexColor(FillColor)
3259 Вызывает InElement->SetHoverMaterial(TransparentVertexColorMaterial)
3261 Вызывает InElement->SetInteractVertexColor(FillColor)
3262 Вызывает InElement->SetInteractMaterial(TransparentVertexColorMaterial)
3264 Вызывает InElement->SetSubdueVertexColor(FLinearColor::Transparent)
3265 Вызывает InElement->SetSubdueMaterial(TransparentVertexColorMaterial)
3267 Вызывает InElement->SetSelectVertexColor(FillColor)
3268 Вызывает InElement->SetSelectMaterial(TransparentVertexColorMaterial)
3273 Вызывает InElement->SetDrawLine(true)
3274 Вызывает InElement->SetHitLine(true)
3276 Вызывает InElement->SetLineColor(LineColor)
3277 Вызывает InElement->SetHoverLineColor(LineColor)
3278 Вызывает InElement->SetInteractLineColor(LineColor)
3279 Вызывает InElement->SetSubdueLineColor(LineColor)
3280 Вызывает InElement->SetSelectLineColor(LineColor)
3283 Вызывает InElement->SetRadius((Style.RotateStyle.ArcballStyle.Radius * Style.GetModifiedAxisSizeMultiplier()) * SizeCoeff)
3284 Вызывает InElement->SetLineThickness(FMath::Max(Style.MinLineThickness, Style.RotateStyle.AxisStyle.LineThickness * Style.LineThicknessMultiplier))
3285 Вызывает InElement->SetHoverLineThicknessMultiplier(Style.HoverLineThicknessMultiplier)
3286 Вызывает InElement->SetInteractLineThicknessMultiplier(1.0f)
3287 Вызывает InElement->SetSelectLineThicknessMultiplier(1.0f)
3289 Вызывает UpdateElement(InElement, Style.RotateStyle.ArcballStyle)
```

<a id="sym-1032931"></a>

## UEditorTRSGizmo::MakeRotateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3292 · function

```
UGizmoElementRotateAxis * UEditorTRSGizmo::MakeRotateScreenSpaceHandle()
```

AST · строки 3292–3339

```
3294 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
3296 Объявляет — UGizmoElementRotateAxis* Element = NewObject<UGizmoElementRotateAxis>();
3298 Объявляет — FGizmoPerStateValueMaterialVariant GizmoMaterials;
3299 Вызывает GizmoMaterials.Default.Emplace(FGizmoMaterialVariant({ }, TransparentVertexColorMaterial))
3301 Объявляет — FGizmoPerStateValueLinearColor GizmoColors;
3302 Записывает в GizmoColors.Default значение Style.RotateStyle.ScreenSpaceCircleColor
3304 Объявляет — FGizmoElementRotateAxisStyle ElementStyle = FTransformGizmoAccessorPrivate::MakeRotateAxisStyle( Style, GizmoMaterials, GizmoColors, AxisMaterialScreenSpaceTranslucent, TransparentVertexColorMaterial, GetSizeCoefficient());
3313 Записывает в ElementStyle.Radius значение Style.RotateStyle.AxisStyle.Radius + Style.RotateStyle.ScreenSpaceRadiusOffset
3314 Записывает в ElementStyle.LineThickness значение Style.RotateStyle.ScreenSpaceLineThickness
3315 Записывает в ElementStyle.LineThicknessMultiplier значение Style.LineThicknessMultiplier
3316 Записывает в ElementStyle.DeltaFillHSVModifier значение FLinearColor(0.0f, 1.0f, 1.0f)
3318 Вызывает Element->Setup( static_cast<uint32>(ETransformGizmoPartIdentifier::RotateScreenSpace), EAxisList::Screen, ElementStyle)
3323 Вызывает UpdateRotateScreenSpaceHandle(Element)
3325 Вызывает Element->SetGizmoViewContext(GizmoViewContext)
3326 Вызывает Element->SetViewAlignType(EGizmoElementViewAlignType::PointEye)
3327 Вызывает Element->SetViewAlignNormal(-FVector::ForwardVector)
3328 Вызывает Element->SetViewAlignAxis(FVector::UpVector)
3330 Если (IAssetEditorContextInterface* AssetEditorContext = GetGizmoManager()->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>())
3332   Если (IToolkitHost* ToolkitHost = AssetEditorContext->GetMutableToolkitHost())
3334     Вызывает Element->SetWidgetHost(ToolkitHost)
3338 Возвращает Element
```

<a id="sym-1032932"></a>

## UEditorTRSGizmo::UpdateRotateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3341 · function

```
void UEditorTRSGizmo::UpdateRotateScreenSpaceHandle(UGizmoElementRotateAxis * InElement)
```

AST · строки 3341–3377

```
3343 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
3345 Если (!InElement)
3347   Завершает вызов без значения
3350 Объявляет — FGizmoPerStateValueMaterialVariant GizmoMaterials;
3351 Вызывает GizmoMaterials.Default.Emplace(FGizmoMaterialVariant({ }, TransparentVertexColorMaterial))
3353 Объявляет — FGizmoPerStateValueLinearColor GizmoColors;
3354 Записывает в GizmoColors.Default значение Style.RotateStyle.ScreenSpaceCircleColor
3356 Объявляет — FGizmoElementRotateAxisStyle ElementStyle = Private::FTransformGizmoAccessorPrivate::MakeRotateAxisStyle( Style, GizmoMaterials, GizmoColors, AxisMaterialScreenSpaceTranslucent, TransparentVertexColorMaterial, GetSizeCoefficient());
3364 Записывает в ElementStyle.Radius значение Style.RotateStyle.AxisStyle.Radius + Style.RotateStyle.ScreenSpaceRadiusOffset
3365 Записывает в ElementStyle.LineThickness значение Style.RotateStyle.ScreenSpaceLineThickness
3366 Записывает в ElementStyle.LineThicknessMultiplier значение Style.LineThicknessMultiplier
3367 Записывает в ElementStyle.DeltaFillHSVModifier значение FLinearColor(0.0f, 1.0f, 1.0f)
3369 Вызывает InElement->SetStyle(ElementStyle)
3370 Вызывает InElement->UpdateElements()
3372 Вызывает InElement->SetViewAlignType(EGizmoElementViewAlignType::PointEye)
3373 Вызывает InElement->SetViewAlignNormal(-FVector::ForwardVector)
3374 Вызывает InElement->SetViewAlignAxis(FVector::UpVector)
3376 Вызывает UpdateElement(InElement, Style.RotateStyle.AxisStyle)
```

<a id="sym-1032933"></a>

## UEditorTRSGizmo::UpdateElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3379 · function

```
void UEditorTRSGizmo::UpdateElement(UGizmoElementBase * InElement,const TOptional<FGizmoStyleBase> & InStyle)
```

AST · строки 3379–3388

```
3381 Если (!ensure(InElement))
3383   Завершает вызов без значения
3386 Вызывает InElement->SetPixelHitDistanceThreshold(InStyle.IsSet() ? InStyle->PixelHitDistanceThreshold : Style.PixelHitDistanceThreshold)
3387 Вызывает InElement->SetMinimumPixelHitDistanceThreshold(InStyle.IsSet() ? InStyle->MinimumPixelHitDistanceThreshold : Style.MinimumPixelHitDistanceThreshold)
```

<a id="sym-1032934"></a>

## UEditorTRSGizmo::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3390 · function

```
void UEditorTRSGizmo::UpdateElements()
```

AST · строки 3390–3436

```
3392 Объявляет — const FVector XAxis = FVector::XAxisVector;
3393 Объявляет — const FVector YAxis = FVector::YAxisVector;
3394 Объявляет — const FVector ZAxis = FVector::ZAxisVector;
3396 Если (GizmoElementRoot)
3398   Вызывает GizmoElementRoot->SetHoverMaterial(HoverAxisMaterial)
3399   Вызывает GizmoElementRoot->SetInteractMaterial(InteractAxisMaterial)
3400   Вызывает GizmoElementRoot->SetSelectMaterial(SelectAxisMaterial)
3401   Вызывает GizmoElementRoot->SetSubdueMaterial(SubdueAxisMaterial)
3403   Вызывает GizmoElementRoot->SetHoverLineColor(Style.HoverColor)
3404   Вызывает GizmoElementRoot->SetHoverVertexColor(Style.HoverColor)
3405   Вызывает GizmoElementRoot->SetInteractLineColor(Style.InteractColor)
3406   Вызывает GizmoElementRoot->SetInteractVertexColor(Style.InteractColor)
3407   Вызывает GizmoElementRoot->SetSelectLineColor(Style.SelectColor)
3408   Вызывает GizmoElementRoot->SetSelectVertexColor(Style.SelectColor)
3411 Если (RotateGimbalElement && !RotateGimbalElement->GetSubElements().IsEmpty())
3413   Вызывает RotateGimbalElement->SetHoverMaterial(HoverAxisMaterial)
3414   Вызывает RotateGimbalElement->SetInteractMaterial(InteractAxisMaterial)
3415   Вызывает RotateGimbalElement->SetSelectMaterial(SelectAxisMaterial)
3416   Вызывает RotateGimbalElement->SetSubdueMaterial(SubdueAxisMaterial)
3418   Вызывает RotateGimbalElement->SetHoverLineColor(Style.HoverColor)
3419   Вызывает RotateGimbalElement->SetHoverVertexColor(Style.HoverColor)
3420   Вызывает RotateGimbalElement->SetInteractLineColor(Style.InteractColor)
3421   Вызывает RotateGimbalElement->SetInteractVertexColor(Style.InteractColor)
3422   Вызывает RotateGimbalElement->SetSelectLineColor(Style.SelectColor)
3423   Вызывает RotateGimbalElement->SetSelectVertexColor(Style.SelectColor)
3425   Вызывает UpdateRotateAxis(RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::X), EAxis::X)
3426   Вызывает UpdateRotateAxis(RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::Y), EAxis::Y)
3427   Вызывает UpdateRotateAxis(RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::Z), EAxis::Z)
3430 Вызывает UpdateTranslateGroup(TranslateGroupElement)
3431 Вызывает UpdateRotateAxisSet(RotateAxisSetElement)
3432 Вызывает UpdateScaleGroup(ScaleGroupElement)
3434 Вызывает UpdateArcballCircleHandle(RotateArcballElement)
3435 Вызывает UpdateRotateScreenSpaceHandle(RotateScreenSpaceElement2)
```

<a id="sym-1032935"></a>

## UEditorTRSGizmo::GetGizmoTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3438 · function

```
FTransform UEditorTRSGizmo::GetGizmoTransform() const
```

AST · строки 3438–3446

```
3440 Если (TransformAdjuster.IsValid() && GizmoViewContext)
3442   Возвращает TransformAdjuster->GetAdjustedComponentToWorld(*GizmoViewContext, ActiveTarget ? GetActiveTransform() : CurrentTransform)
3445 Возвращает CurrentTransform
```

<a id="sym-1032936"></a>

## UEditorTRSGizmo::UpdateMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3448 · function

```
void UEditorTRSGizmo::UpdateMaterials()
```

AST с фрагментами · строки 3448–3589

```
3450 Объявляет — const FName GizmoColorParameterName = "GizmoColor";
3452 Объявляет — auto SetCommonParametersWithColor = [&, GizmoColorParameterName](UMaterialInstanceDynamic* InMaterialInstance, const FLinearColor& InColor) { using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals; InMaterialInstance->SetVectorParameterValue(GizmoColorParameterName, InColor); };
3458 Объявляет — auto SetCommonParameters = [&](UMaterialInstanceDynamic* InMaterialInstance, const EAxisList::Type InAxis, const float InOpacity = 1.0f) { using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals; SetCommonParametersWithColor(InMaterialInstance, GetAxisColor(InAxis, Style).CopyWithNewOpacity(InOpacity)); };
3464 Объявляет — auto SetShadingParameters = [&](UMaterialInstanceDynamic* InMaterialInstance) { if (Style.bUseShading) { InMaterialInstance->SetScalarParameterValue("Ambient", Style.ShadingAmbient); InMaterialInstance->SetScalarParameterValue("SpecularGlossiness", Style.ShadingSpecularGlossiness); } };
3473 Объявляет — UMaterialInterface* AxisMaterialSolid = GetMaterialPermutation(Style.bUseShading, false, false);
3474 Объявляет — UMaterialInterface* AxisMaterialTranslucent = GetMaterialPermutation(Style.bUseShading, true, false);
3477 Объявляет — bool bInstantiateMaterials = AxisMaterialX == nullptr || (AxisMaterialX && AxisMaterialX->GetBaseMaterial() != AxisMaterialSolid);
3480 Если (bInstantiateMaterials)
3482   Записывает в AxisMaterialX значение UMaterialInstanceDynamic::Create(AxisMaterialSolid, nullptr)
3483   Записывает в AxisMaterialY значение UMaterialInstanceDynamic::Create(AxisMaterialSolid, nullptr)
3484   Записывает в AxisMaterialZ значение UMaterialInstanceDynamic::Create(AxisMaterialSolid, nullptr)
3487 Вызывает SetCommonParameters(AxisMaterialX, EAxisList::X)
3488 Вызывает SetCommonParameters(AxisMaterialY, EAxisList::Y)
3489 Вызывает SetCommonParameters(AxisMaterialZ, EAxisList::Z)
3491 Вызывает SetShadingParameters(AxisMaterialX)
3492 Вызывает SetShadingParameters(AxisMaterialY)
3493 Вызывает SetShadingParameters(AxisMaterialZ)
3495 Объявляет — const float AxisOpacity = Style.RotateStyle.AxisStyle.DeltaFillOpacity;
3496 Объявляет — const float SubduedOpacity = Style.SubdueColor.A;
3498 Если (bInstantiateMaterials)
3500   Записывает в AxisMaterialScreenSpaceTranslucent значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3502   Записывает в AxisMaterialXTranslucent значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3503   Записывает в AxisMaterialYTranslucent значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3504   Записывает в AxisMaterialZTranslucent значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3506   Записывает в AxisMaterialXSubdued значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3507   Записывает в AxisMaterialYSubdued значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3508   Записывает в AxisMaterialZSubdued значение UMaterialInstanceDynamic::Create(AxisMaterialTranslucent, nullptr)
3511 Вызывает AxisMaterialScreenSpaceTranslucent->SetVectorParameterValue(GizmoColorParameterName, Style.RotateStyle.ScreenSpaceCircleColor.CopyWithNewOpacity(AxisOpacity))
3513 Вызывает SetCommonParameters(AxisMaterialXTranslucent, EAxisList::X, AxisOpacity)
3514 Вызывает SetCommonParameters(AxisMaterialYTranslucent, EAxisList::Y, AxisOpacity)
3515 Вызывает SetCommonParameters(AxisMaterialZTranslucent, EAxisList::Z, AxisOpacity)
3517 Вызывает SetCommonParameters(AxisMaterialXSubdued, EAxisList::X, SubduedOpacity)
3518 Вызывает SetCommonParameters(AxisMaterialYSubdued, EAxisList::Y, SubduedOpacity)
3519 Вызывает SetCommonParameters(AxisMaterialZSubdued, EAxisList::Z, SubduedOpacity)
3521 Объявляет — auto CreateMIDIfNeeded = [bInstantiateMaterials](TObjectPtr<UMaterialInstanceDynamic>& InOutMaterialInstance, UMaterialInterface* InBaseMaterial) { if (!InOutMaterialInstance || bInstantiateMaterials) { InOutMaterialInstance = UMaterialInstanceDynamic::Create(InBaseMaterial, nullptr); } };
3529 Вызывает CreateMIDIfNeeded(GreyMaterial, AxisMaterialSolid)
3530 Вызывает CreateMIDIfNeeded(WhiteMaterial, AxisMaterialSolid)
3532 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CreateMIDIfNeeded(CurrentAxisMaterial, AxisMaterialSolid);
3534 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CreateMIDIfNeeded(HoverAxisMaterial, AxisMaterialSolid);
3537 Вызывает CreateMIDIfNeeded(InteractAxisMaterial, AxisMaterialSolid)
3538 Вызывает CreateMIDIfNeeded(SelectAxisMaterial, AxisMaterialSolid)
3539 Вызывает CreateMIDIfNeeded(SubdueAxisMaterial, AxisMaterialTranslucent)
3541 Вызывает CreateMIDIfNeeded(OpaquePlaneMaterialXY, AxisMaterialSolid)
3542 Вызывает CreateMIDIfNeeded(UniformScaleMaterial, AxisMaterialSolid)
3544 Вызывает SetShadingParameters(GreyMaterial)
3545 Вызывает SetShadingParameters(WhiteMaterial)
3546 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetShadingParameters(CurrentAxisMaterial);
3548 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetShadingParameters(OpaquePlaneMaterialXY);
3550 Вызывает SetShadingParameters(UniformScaleMaterial)
3552 Вызывает GreyMaterial->SetVectorParameterValue(GizmoColorParameterName, Style.GreyColor)
3553 Вызывает WhiteMaterial->SetVectorParameterValue(GizmoColorParameterName, Style.WhiteColor)
3554 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurrentAxisMaterial->SetVectorParameterValue(GizmoColorParameterName, Style.CurrentColor);
3556 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UniformScaleMaterial->SetVectorParameterValue(GizmoColorParameterName, Style.ScaleStyle.UniformStyle.Colors.GetDefaultValue());
3559 Вызывает SetCommonParametersWithColor(HoverAxisMaterial, Style.HoverColor)
3560 Вызывает SetCommonParametersWithColor(InteractAxisMaterial, Style.InteractColor)
3561 Вызывает SetCommonParametersWithColor(SelectAxisMaterial, Style.SelectColor)
3562 Вызывает SetCommonParametersWithColor(SubdueAxisMaterial, Style.SubdueColor)
3564 Вызывает SetShadingParameters(HoverAxisMaterial)
3565 Вызывает SetShadingParameters(InteractAxisMaterial)
3566 Вызывает SetShadingParameters(SelectAxisMaterial)
3567 Вызывает SetShadingParameters(SubdueAxisMaterial)
3568 Вызывает SetShadingParameters(UniformScaleMaterial)
3570 Вызывает OpaquePlaneMaterialXY->SetVectorParameterValue(GizmoColorParameterName, FLinearColor::White)
3572 Если (!TransparentVertexColorMaterial)
3574   Записывает в TransparentVertexColorMaterial значение GetMaterialPermutation(false, false, true)
3577 Если (!GridMaterial)
3579   Записывает в GridMaterial значение (UMaterial*)StaticLoadObject( UMaterial::StaticClass(), nullptr, TEXT("/Engine/EditorMaterials/WidgetGridVertexColorMaterial_Ma.WidgetGridVertexColorMaterial_Ma"), nullptr, LOAD_None, nullptr)
3584   Если (!GridMaterial)
3586     Записывает в GridMaterial значение TransparentVertexColorMaterial
```

<a id="sym-1032937"></a>

## UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3453 · function

```
UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2302(UMaterialInstanceDynamic* InMaterialInstance, const FLinearColor& InColor)
```

Лямбда AST · строки 3453–3456

```
3452 Захват лямбды — [&, GizmoColorParameterName]
3454 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
3455 Вызывает InMaterialInstance->SetVectorParameterValue(GizmoColorParameterName, InColor)
```

<a id="sym-1032938"></a>

## UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3459 · function

```
UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2402(UMaterialInstanceDynamic* InMaterialInstance, const EAxisList::Type InAxis, const float InOpacity = 1.0f)
```

Лямбда AST · строки 3459–3462

```
3458 Захват лямбды — [&]
3460 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
3461 Вызывает SetCommonParametersWithColor(InMaterialInstance, GetAxisColor(InAxis, Style).CopyWithNewOpacity(InOpacity))
```

<a id="sym-1032939"></a>

## UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3465 · function

```
UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2502(UMaterialInstanceDynamic* InMaterialInstance)
```

Лямбда AST · строки 3465–3471

```
3464 Захват лямбды — [&]
3466 Если (Style.bUseShading)
3468   Вызывает InMaterialInstance->SetScalarParameterValue("Ambient", Style.ShadingAmbient)
3469   Вызывает InMaterialInstance->SetScalarParameterValue("SpecularGlossiness", Style.ShadingSpecularGlossiness)
```

<a id="sym-1032940"></a>

## UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3522 · function

```
UEditorTRSGizmo::UpdateMaterials::__anon539ebcbb2602(TObjectPtr<UMaterialInstanceDynamic>& InOutMaterialInstance, UMaterialInterface* InBaseMaterial)
```

Лямбда AST · строки 3522–3527

```
3521 Захват лямбды — [bInstantiateMaterials]
3523 Если (!InOutMaterialInstance || bInstantiateMaterials)
3525   Записывает в InOutMaterialInstance значение UMaterialInstanceDynamic::Create(InBaseMaterial, nullptr)
```

<a id="sym-1032941"></a>

## UEditorTRSGizmo::SetGizmoViewContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3591 · function

```
void UEditorTRSGizmo::SetGizmoViewContext(UGizmoViewContext * InGizmoViewContext)
```

Выполняет присваивание GizmoViewContext из InGizmoViewContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3591–3594

```
3593 Записывает в GizmoViewContext значение InGizmoViewContext
```

<a id="sym-1032942"></a>

## UEditorTRSGizmo::SetupOnHoverFunctions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3596 · function

```
void UEditorTRSGizmo::SetupOnHoverFunctions()
```

AST · строки 3596–3600

```
3598 Объявляет — constexpr int32 NumParts = static_cast<int>(ETransformGizmoPartIdentifier::Max);
3599 Вызывает HoverElements.SetNum(NumParts)
```

<a id="sym-1032943"></a>

## UEditorTRSGizmo::GetMaterialPermutation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3602 · function

```
UMaterialInterface * UEditorTRSGizmo::GetMaterialPermutation(const bool bInUseShading,const bool bInTranslucent,const bool bInVertexColored) const
```

AST · строки 3602–3647

```
3604 Объявляет — constexpr const TCHAR* BaseMaterialPath_SolidShaded = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_PseudoLitMasked.TransformGizmoMaterial_PseudoLitMasked");
3605 Объявляет — constexpr const TCHAR* BaseMaterialPath_SolidUnshaded = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_UnlitMasked.TransformGizmoMaterial_UnlitMasked");
3606 Объявляет — constexpr const TCHAR* BaseMaterialPath_UnlitMasked = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_UnlitMasked.TransformGizmoMaterial_UnlitMasked");
3607 Объявляет — constexpr const TCHAR* BaseMaterialPath_VertexColor_SolidShaded = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_VertexColor_PseudoLitMasked.TransformGizmoMaterial_VertexColor_PseudoLitMasked");
3608 Объявляет — constexpr const TCHAR* BaseMaterialPath_VertexColor_SolidUnshaded = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_VertexColor_UnlitMasked.TransformGizmoMaterial_VertexColor_UnlitMasked");
3610 Объявляет — auto GetCustomOrBaseMaterial = [this](const FString& InMaterialName) -> UMaterialInterface* { if (CustomizationFunction) { const FGizmoCustomization& GizmoCustomization = CustomizationFunction(); if (IsValid(GizmoCustomization.Material)) { return GizmoCustomization.Material.Get(); } } UMaterialInterface* Material = FindObject<UMaterialInterface>(nullptr, *InMaterialName); if (!Material) { Material = LoadObject<UMaterialInterface>(nullptr, *InMaterialName, nullptr, LOAD_None, nullptr); } return Material ? Material : GEngine->ArrowMaterial.Get(); };
3630 Если (bInTranslucent)
3632   Возвращает GetCustomOrBaseMaterial(BaseMaterialPath_UnlitMasked)
3635 Если (bInVertexColored)
3637   Возвращает GetCustomOrBaseMaterial( bInUseShading ? BaseMaterialPath_VertexColor_SolidShaded : BaseMaterialPath_VertexColor_SolidUnshaded)
3643 Возвращает GetCustomOrBaseMaterial( bInUseShading ? BaseMaterialPath_SolidShaded : BaseMaterialPath_SolidUnshaded)
```

<a id="sym-1032944"></a>

## UEditorTRSGizmo::GetMaterialPermutation::__anon539ebcbb2702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3611 · function

```
UMaterialInterface * UEditorTRSGizmo::GetMaterialPermutation::__anon539ebcbb2702(const FString& InMaterialName)
```

Лямбда AST · строки 3611–3628

```
3610 Захват лямбды — [this]
3612 Если (CustomizationFunction)
3614   Объявляет — const FGizmoCustomization& GizmoCustomization = CustomizationFunction();
3615   Если (IsValid(GizmoCustomization.Material))
3617     Возвращает GizmoCustomization.Material.Get()
3621 Объявляет — UMaterialInterface* Material = FindObject<UMaterialInterface>(nullptr, *InMaterialName);
3622 Если (!Material)
3624   Записывает в Material значение LoadObject<UMaterialInterface>(nullptr, *InMaterialName, nullptr, LOAD_None, nullptr)
3627 Возвращает Material ? Material : GEngine->ArrowMaterial.Get()
```

<a id="sym-1032945"></a>

## UEditorTRSGizmo::CanInteractWithPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3649 · function

```
bool UEditorTRSGizmo::CanInteractWithPart(const ETransformGizmoPartIdentifier InPartId) const
```

AST · строки 3649–3661

```
3651 Объявляет — bool bCanInteractWithPart = true;
3653 Если (bGimbalRotationMode && InPartId == ETransformGizmoPartIdentifier::RotateArcball)
3657   Записывает в bCanInteractWithPart значение false
3660 Возвращает bCanInteractWithPart
```

<a id="sym-1032946"></a>

## UEditorTRSGizmo::GetHitPartInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3663 · function

```
ETransformGizmoPartIdentifier UEditorTRSGizmo::GetHitPartInternal(const FInputDeviceRay & InDeviceRay,FInputRayHit & OutRayHit) const
```

AST · строки 3663–3687

```
3665 Объявляет — ETransformGizmoPartIdentifier HitPart = ETransformGizmoPartIdentifier::Default;
3666 Если (IsVisible(EViewportContext::Hovered) && CanInteract() && HitTarget)
3668   Записывает в OutRayHit значение HitTarget->IsHit(InDeviceRay)
3669   Если (OutRayHit.bHit && VerifyPartIdentifier(OutRayHit.HitIdentifier))
3672     Если (GizmoLocals::DoDebugDraw())
3674       Записывает в DebugData.LastDeviceRay значение InDeviceRay
3675       Записывает в DebugData.LastRayHit значение OutRayHit
3678     Записывает в HitPart значение static_cast<ETransformGizmoPartIdentifier>(OutRayHit.HitIdentifier)
3680   Иначе
3682     Записывает в HitPart значение ETransformGizmoPartIdentifier::Default
3686 Возвращает HitPart
```

<a id="sym-1032947"></a>

## UEditorTRSGizmo::InitializeInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3689 · function

```
void UEditorTRSGizmo::InitializeInteractionPlane(const EAxisList::Type InAxisList)
```

AST · строки 3689–3721

```
3691 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
3694 Объявляет — const FVector PlaneOrigin = CurrentTransform.GetLocation();
3696 Объявляет — FVector PlaneNormal;
3697 Объявляет — FVector PlaneAxisX;
3698 Объявляет — FVector PlaneAxisY;
3700 Если (InAxisList == EAxisList::Screen)
3702   Записывает в InteractionPlane значение MakeScreenAlignedPlane(PlaneOrigin, GizmoViewContext)
3704 Иначе
3706   Объявляет — const EAxisList::Type AxisListForAxisBasis = IsAxisPlanar(InAxisList) ? GetPlaneNormalAxis(InAxisList) : InAxisList;
3711   Вызывает GetAxisBasis(AxisListForAxisBasis, PlaneNormal, PlaneAxisY, PlaneAxisX)
3713   Записывает в PlaneNormal значение GetWorldAxis(PlaneNormal)
3714   Записывает в PlaneAxisX значение GetWorldAxis(PlaneAxisX)
3715   Записывает в PlaneAxisY значение GetWorldAxis(PlaneAxisY)
3717   Записывает в InteractionPlane значение UE::InteractiveToolsFramework::MakePlaneFrame(PlaneOrigin, PlaneNormal, PlaneAxisX, PlaneAxisY)
3720 Вызывает InitializeInteractionPlane(InteractionPlane)
```

<a id="sym-1032948"></a>

## UEditorTRSGizmo::InitializeInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3723 · function

```
void UEditorTRSGizmo::InitializeInteractionPlane(const UE::Geometry::FFrame3d & InFrame)
```

AST · строки 3723–3732

```
3725 Записывает в InteractionPlane значение InFrame
3726 Вызывает UE::InteractiveToolsFramework::BreakPlaneFrame( InFrame, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY)
```

<a id="sym-1032949"></a>

## UEditorTRSGizmo::InitializeInteractionPlanes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3734 · function

```
void UEditorTRSGizmo::InitializeInteractionPlanes(const UE::Geometry::FFrame3d & InFrame)
```

AST · строки 3734–3740

```
3736 Вызывает InitializeInteractionPlane(InFrame)
3738 Записывает в AlignedInteractionPlane значение InteractionPlane
3739 Записывает в AlignedInteractionPlanarNormal значение InteractionPlanarNormal
```

<a id="sym-1032950"></a>

## UEditorTRSGizmo::InitializeScreenInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3742 · function

```
void UEditorTRSGizmo::InitializeScreenInteraction(const FInputDeviceRay & InDeviceRay)
```

AST · строки 3742–3748

```
3744 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
3747 Записывает в ScreenPlane значение MakeScreenAlignedPlane(CurrentTransform.GetLocation(), GizmoViewContext)
```

<a id="sym-1032951"></a>

## UEditorTRSGizmo::InitializeInteractionSign

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3750 · function

```
void UEditorTRSGizmo::InitializeInteractionSign()
```

AST · строки 3750–3768

```
3753 Если (FVector::DotProduct(-GizmoViewContext->GetViewDirection(), AlignedInteractionPlanarNormal) < 0.0)
3755   Записывает в ViewToAlignedSign.X значение static_cast<int8>( UE::Editor::GizmoMath::ComputePositivePlaneSignForView( GizmoViewContext, AlignedInteractionPlane, static_cast<float>(ViewToAlignedSign.X)))
3760 Иначе
3762   Записывает в ViewToAlignedSign значение UE::Math::TIntVector3<int8>(1)
3765 Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "InteractionToAlignedSign: %ls", *ViewToAlignedSign.ToString())
```

<a id="sym-1032952"></a>

## UEditorTRSGizmo::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3770 · function

```
void UEditorTRSGizmo::ApplyStyle()
```

AST · строки 3770–3784

```
3772 Если (DirectionalCursorWidget.IsValid())
3774   Объявляет — float CursorSize = Style.CursorSize;
3775   Если (Style.bUsePlatformCursorSize)
3777     Записывает в CursorSize значение FSlateApplication::Get().GetCursorSize().GetMax()
3780   Вызывает DirectionalCursorWidget->SetSize(FVector2f(CursorSize, CursorSize))
3783 Вызывает UpdateElements()
```

<a id="sym-1032953"></a>

## UEditorTRSGizmo::GetAxisForIndex

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3786 · function

```
EAxis::Type UEditorTRSGizmo::GetAxisForIndex(const int32 InIndex) const
```

AST · строки 3786–3795

```
3788 Если (!ensure(InIndex != INDEX_NONE && InIndex < 3))
3790   Возвращает EAxis::None
3793 Объявляет — static TArray<EAxis::Type> Axis = { EAxis::X, EAxis::Y, EAxis::Z };
3794 Возвращает Axis[InIndex]
```

<a id="sym-1032954"></a>

## UEditorTRSGizmo::GetAxisForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3797 · function

```
EAxis::Type UEditorTRSGizmo::GetAxisForPart(const ETransformGizmoPartIdentifier InPartId) const
```

AST · строки 3797–3820

```
3799 Объявляет — int32 AxisIndex = INDEX_NONE;
3801 Если (InPartId >= ETransformGizmoPartIdentifier::TranslateAll && InPartId <= ETransformGizmoPartIdentifier::TranslateScreenSpace)
3803   Записывает в AxisIndex значение GetTranslateAxisIndexForPart(InPartId)
3805 Иначе
3805   Если (InPartId >= ETransformGizmoPartIdentifier::RotateAll && InPartId <= ETransformGizmoPartIdentifier::RotateZGimbal)
3807     Записывает в AxisIndex значение GetRotateAxisIndexForPart(InPartId)
3809   Иначе
3809     Если (InPartId >= ETransformGizmoPartIdentifier::ScaleAll && InPartId <= ETransformGizmoPartIdentifier::ScaleUniform)
3811       Записывает в AxisIndex значение GetScaleAxisIndexForPart(InPartId)
3814 Если (!ensure(AxisIndex != INDEX_NONE))
3816   Возвращает EAxis::None
3819 Возвращает GetAxisForIndex(AxisIndex)
```

<a id="sym-1032955"></a>

## UEditorTRSGizmo::GetAxisListForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3822 · function

```
EAxisList::Type UEditorTRSGizmo::GetAxisListForPart(const ETransformGizmoPartIdentifier InPartId) const
```

AST · строки 3822–3831

```
3824 Объявляет — const EAxis::Type Axis = GetAxisForPart(InPartId);
3825 Если (!ensure(Axis != EAxis::None))
3827   Возвращает EAxisList::None
3830 Возвращает EAxisList::FromAxis(Axis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem())
```

<a id="sym-1032956"></a>

## UEditorTRSGizmo::GetPartForAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3833 · function

```
ETransformGizmoPartIdentifier UEditorTRSGizmo::GetPartForAxisList(const EAxisList::Type InAxisList) const
```

AST · строки 3833–3913

```
3835 Выбор ветви — switch (CurrentMode)
3837   Ветка EGizmoTransformMode::Translate
3838     Выбор ветви — switch (InAxisList)
3840       Ветка EAxisList::X
3841         Возвращает ETransformGizmoPartIdentifier::TranslateXAxis
3842       Ветка EAxisList::Y
3843         Возвращает ETransformGizmoPartIdentifier::TranslateYAxis
3844       Ветка EAxisList::Z
3845         Возвращает ETransformGizmoPartIdentifier::TranslateZAxis
3847       Ветка EAxisList::XY
3848         Возвращает ETransformGizmoPartIdentifier::TranslateXYPlanar
3849       Ветка EAxisList::XZ
3850         Возвращает ETransformGizmoPartIdentifier::TranslateXZPlanar
3851       Ветка EAxisList::YZ
3852         Возвращает ETransformGizmoPartIdentifier::TranslateYZPlanar
3854       Ветка EAxisList::XYZ
3855       Ветка EAxisList::Screen
3856         Возвращает ETransformGizmoPartIdentifier::TranslateScreenSpace
3858       Ветка default
3858         Выходит из ближайшего цикла или switch — break;
3860     Выходит из ближайшего цикла или switch — break;
3861   Ветка EGizmoTransformMode::Rotate
3862     Выбор ветви — switch (InAxisList)
3864       Ветка EAxisList::X
3865         Возвращает bGimbalRotationMode ? ETransformGizmoPartIdentifier::RotateXGimbal : ETransformGizmoPartIdentifier::RotateXAxis
3866       Ветка EAxisList::Y
3867         Возвращает bGimbalRotationMode ? ETransformGizmoPartIdentifier::RotateYGimbal : ETransformGizmoPartIdentifier::RotateYAxis
3868       Ветка EAxisList::Z
3869         Возвращает bGimbalRotationMode ? ETransformGizmoPartIdentifier::RotateZGimbal : ETransformGizmoPartIdentifier::RotateZAxis
3872       Ветка EAxisList::XY
3873       Ветка EAxisList::XZ
3874       Ветка EAxisList::YZ
3875       Ветка EAxisList::XYZ
3876         Возвращает ETransformGizmoPartIdentifier::RotateArcball
3878       Ветка EAxisList::Screen
3879         Возвращает ETransformGizmoPartIdentifier::RotateScreenSpace
3881       Ветка default
3881         Выходит из ближайшего цикла или switch — break;
3883     Выходит из ближайшего цикла или switch — break;
3884   Ветка EGizmoTransformMode::Scale
3885     Выбор ветви — switch (InAxisList)
3887       Ветка EAxisList::X
3888         Возвращает ETransformGizmoPartIdentifier::ScaleXAxis
3889       Ветка EAxisList::Y
3890         Возвращает ETransformGizmoPartIdentifier::ScaleYAxis
3891       Ветка EAxisList::Z
3892         Возвращает ETransformGizmoPartIdentifier::ScaleZAxis
3894       Ветка EAxisList::XY
3895         Возвращает ETransformGizmoPartIdentifier::ScaleXYPlanar
3896       Ветка EAxisList::XZ
3897         Возвращает ETransformGizmoPartIdentifier::ScaleXZPlanar
3898       Ветка EAxisList::YZ
3899         Возвращает ETransformGizmoPartIdentifier::ScaleYZPlanar
3901       Ветка EAxisList::XYZ
3902       Ветка EAxisList::Screen
3903         Возвращает ETransformGizmoPartIdentifier::ScaleUniform
3905       Ветка default
3905         Выходит из ближайшего цикла или switch — break;
3907     Выходит из ближайшего цикла или switch — break;
3909   Ветка default
3909     Выходит из ближайшего цикла или switch — break;
3912 Возвращает ETransformGizmoPartIdentifier::Default
```

<a id="sym-1032957"></a>

## UEditorTRSGizmo::InitializeScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3915 · function

```
void UEditorTRSGizmo::InitializeScreenSpaceTranslate(const FInputDeviceRay & InPressPos)
```

AST · строки 3915–3921

```
3917 Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
3918 Записывает в StartRotation значение CurrentRotation = GetActiveTransform().GetRotation()
3919 Записывает в bInInteraction значение true
3920 Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, LastHitPart)
```

<a id="sym-1032958"></a>

## UEditorTRSGizmo::ResetDragTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3923 · function

```
void UEditorTRSGizmo::ResetDragTranslate(const FInputDeviceRay & DragPos)
```

AST · строки 3923–3949

```
3925 Если (CameraFollowsMovement())
3928   Вызывает InitializeScreenSpaceTranslate(DragPos)
3929   Записывает в bIndirectManipulation значение true
3931 Иначе
3933   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
3935   Если (IsAxisPlanar(GetInteractionAxisList()) || LastHitPart == ETransformGizmoPartIdentifier::TranslateScreenSpace)
3938     Вызывает OnClickReleaseTranslatePlanar(DragPos)
3939     Вызывает OnClickPressTranslatePlanar(DragPos)
3941   Иначе
3941     Если (IsAxisSingular(GetInteractionAxisList()))
3944       Вызывает OnClickReleaseTranslateAxis(DragPos)
3945       Вызывает OnClickPressAxis(DragPos)
3946       Вызывает OnDragStartTranslateAxis(DragPos)
```

<a id="sym-1032959"></a>

## UEditorTRSGizmo::CameraFollowsMovement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3951 · function

```
bool UEditorTRSGizmo::CameraFollowsMovement() const
```

AST · строки 3951–3954

```
3953 Возвращает bCameraFollowsMovement && bInInteraction && CurrentMode == EGizmoTransformMode::Translate
```

<a id="sym-1032960"></a>

## UEditorTRSGizmo::DuplicateSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 3956 · function

```
void UEditorTRSGizmo::DuplicateSelection(bool bDroppingDuplicate) const
```

AST · строки 3956–4047

```
3958 Объявляет — IAssetEditorContextInterface* AssetEditorContext = nullptr;
3959 Объявляет — UWorld* World = nullptr;
3961 Если (const UInteractiveGizmoManager* const GizmoManager = GetGizmoManager())
3963   Если (const UContextObjectStore* const ContextObjectStore = GizmoManager->GetContextObjectStore())
3965     Записывает в AssetEditorContext значение ContextObjectStore->FindContext<IAssetEditorContextInterface>()
3966     Записывает в World значение ContextObjectStore->GetWorld()
3970 Если (!AssetEditorContext || !World)
3972   Завершает вызов без значения
3975 Объявляет — FEditorModeTools* ModeTools = nullptr;
3976 Если (const IToolkitHost* const ToolkitHost = AssetEditorContext->GetToolkitHost())
3978   Записывает в ModeTools значение &ToolkitHost->GetEditorModeManager()
3981 Если (!ModeTools)
3983   Завершает вызов без значения
3986 Объявляет — UTypedElementCommonActions* CommonActions = AssetEditorContext->GetCommonActions();
3987 Объявляет — UTypedElementSelectionSet* ModeToolsSelectionSet = AssetEditorContext->GetMutableSelectionSet();
3989 Если (!CommonActions || !CommonActions->CanDuplicateSelectedElements(ModeToolsSelectionSet))
3991   Завершает вызов без значения
3994 Объявляет — const bool bIsGlobalModeTools = &GLevelEditorModeTools() == ModeTools;
3996 Если ((bIsGlobalModeTools && GUnrealEd->ComponentVisManager.IsActive()) || ModeTools->GetActionDragDuplicate() != EEditAction::Skip)
3998   Завершает вызов без значения
4001 Вызывает StateTarget->EndUpdate()
4004 Если (bDroppingDuplicate)
4006   Вызывает GetGizmoManager()->BeginUndoTransaction(LOCTEXT("DropDuplicateTransactionName", "Drop Duplicate"))
4008 Иначе
4010   Вызывает GetGizmoManager()->BeginUndoTransaction(LOCTEXT("DuplicateAndTransformTransactionName", "Duplicate and Transform"))
4013 Операция — (void)ModeTools->BeginTransform(FGizmoState())
4016 Объявляет — const TArray<FTypedElementHandle> DuplicatedElements = CommonActions->DuplicateSelectedElements( ModeToolsSelectionSet, World, FVector::ZeroVector);
4019 Если (!DuplicatedElements.IsEmpty())
4027   Если (!bDroppingDuplicate)
4030     Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowLegacyNotifications(false) // Old drag duplicate code didn't use to notify about this selection change .SetNameForTEDSIntegration(ModeToolsSelectionSet->GetNameForTedsIntegration());
4035     Вызывает ModeToolsSelectionSet->SetSelection(DuplicatedElements, SelectionOptions)
4036     Вызывает ModeToolsSelectionSet->NotifyPendingChanges()
4039   Если (bIsGlobalModeTools)
4042     Объявляет — TArray<AActor*> SelectedActors = ModeToolsSelectionSet->GetSelectedObjects<AActor>();
4043     Объявляет — constexpr bool bDidOffsetDuplicate = false;
4044     Вызывает ModeTools->ActorsDuplicatedNotify(SelectedActors, SelectedActors, bDidOffsetDuplicate)
```

<a id="sym-1032961"></a>

## UEditorTRSGizmo::AllowsDragDuplicate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4049 · function

```
bool UEditorTRSGizmo::AllowsDragDuplicate(EDragDuplicateContext Context) const
```

AST · строки 4049–4132

```
4051 Объявляет — const bool bDuplicateInCurrentMode = CurrentMode == EGizmoTransformMode::Translate || (CurrentMode == EGizmoTransformMode::Rotate && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.bDragDuplicateOnRotation);
4052 Если (!bDuplicateInCurrentMode)
4054   Возвращает false
4057 Если (CurrentMode == EGizmoTransformMode::Scale)
4059   Возвращает false
4062 Если (CurrentMode == EGizmoTransformMode::Rotate && !GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.bDragDuplicateOnRotation)
4064   Возвращает false
4067 Если (bOnlyUpdatePivot)
4069   Возвращает false
4072 Если (ActiveTarget && ActiveTarget->bSetPivotMode)
4074   Возвращает false
4078 Объявляет — IAssetEditorContextInterface* AssetEditorContext = nullptr;
4080 Если (const UInteractiveGizmoManager* const GizmoManager = GetGizmoManager())
4082   Если (const UContextObjectStore* const ContextObjectStore = GizmoManager->GetContextObjectStore())
4084     Записывает в AssetEditorContext значение ContextObjectStore->FindContext<IAssetEditorContextInterface>()
4088 Если (!AssetEditorContext)
4090   Возвращает false
4093 Объявляет — UTypedElementCommonActions* CommonActions = AssetEditorContext->GetCommonActions();
4094 Объявляет — UTypedElementSelectionSet* ModeToolsSelectionSet = AssetEditorContext->GetMutableSelectionSet();
4096 Если (!CommonActions || !CommonActions->CanDuplicateSelectedElements(ModeToolsSelectionSet))
4098   Возвращает false
4101 Объявляет — FEditorModeTools* ModeTools = nullptr;
4102 Если (const IToolkitHost* const ToolkitHost = AssetEditorContext->GetToolkitHost())
4104   Записывает в ModeTools значение &ToolkitHost->GetEditorModeManager()
4107 Если (!ModeTools)
4109   Возвращает false
4113 Объявляет — const bool bIsGlobalModeTools = &GLevelEditorModeTools() == ModeTools;
4114 Если (bIsGlobalModeTools && GUnrealEd->ComponentVisManager.IsActive())
4117   Возвращает Context == EDragDuplicateContext::Capture
4120 Выбор ветви — switch (ModeTools->GetActionDragDuplicate())
4122   Ветка EEditAction::Skip
4123     Возвращает true
4124   Ветка EEditAction::Process
4126     Возвращает Context == EDragDuplicateContext::Capture
4127   Ветка EEditAction::Halt
4128     Возвращает false
4131 Возвращает true
```

<a id="sym-1032962"></a>

## UEditorTRSGizmo::IsRotationPrecisionMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4134 · function

```
bool UEditorTRSGizmo::IsRotationPrecisionMode() const
```

AST · строки 4134–4137

```
4136 Возвращает bCtrlKeyDown && bInInteraction && !bIndirectManipulation && CurrentMode == EGizmoTransformMode::Rotate
```

<a id="sym-1032963"></a>

## UEditorTRSGizmo::GetRotationPrecisionModeMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4139 · function

```
double UEditorTRSGizmo::GetRotationPrecisionModeMultiplier() const
```

AST · строки 4139–4169

```
4141 Объявляет — double Multiplier = 1.0;
4143 Если (IsRotationPrecisionMode())
4145   Если (LastHitPart == ETransformGizmoPartIdentifier::RotateScreenSpace)
4147     Записывает в Multiplier значение bShiftKeyDown ? Interaction.RotateInteraction.ScreenSpaceRotationPrecisionBoost : Interaction.RotateInteraction.ScreenSpaceRotationPrecisionDamping
4149   Иначе
4149     Если (LastHitPart == ETransformGizmoPartIdentifier::RotateArcball)
4151       Записывает в Multiplier значение bShiftKeyDown ? Interaction.RotateInteraction.ArcballRotationPrecisionBoost : Interaction.RotateInteraction.ArcballRotationPrecisionDamping
4153       Если (FMath::IsNearlyZero(Multiplier))
4155         Записывает в Multiplier значение 1.0
4157       Иначе
4159         Записывает в Multiplier значение 1.0/Multiplier
4162     Иначе
4162       Если (UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(GetInteractionAxisList()))
4164         Записывает в Multiplier значение bShiftKeyDown ? Interaction.RotateInteraction.AxisRotationPrecisionBoost : Interaction.RotateInteraction.AxisRotationPrecisionDamping
4168 Возвращает Multiplier
```

<a id="sym-1032964"></a>

## UEditorTRSGizmo::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4171 · function

```
FEditorViewportClient * UEditorTRSGizmo::GetEditorViewportClient() const
```

AST · строки 4171–4187

```
4173 Если (const UInteractiveGizmoManager* const GizmoManager = GetGizmoManager())
4175   Если (const UContextObjectStore* const ContextObjectStore = GizmoManager->GetContextObjectStore())
4177     Если (const UEditorInteractiveToolsContext* const InteractiveToolsContext = ContextObjectStore->GetTypedOuter<UEditorInteractiveToolsContext>())
4179       Если (const FEditorModeTools* const ModeManager = InteractiveToolsContext->GetParentEditorModeManager())
4181         Возвращает ModeManager->GetFocusedViewportClient()
4186 Возвращает nullptr
```

<a id="sym-1032965"></a>

## UEditorTRSGizmo::GetTranslateAxisIndexForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4189 · function

```
int32 UEditorTRSGizmo::GetTranslateAxisIndexForPart(const ETransformGizmoPartIdentifier InPartId)
```

AST · строки 4189–4198

```
4191 Объявляет — static const TArray TranslateIDs({ ETransformGizmoPartIdentifier::TranslateXAxis, ETransformGizmoPartIdentifier::TranslateYAxis, ETransformGizmoPartIdentifier::TranslateZAxis });
4197 Возвращает TranslateIDs.IndexOfByKey(InPartId)
```

<a id="sym-1032966"></a>

## UEditorTRSGizmo::BeginTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4200 · function

```
void UEditorTRSGizmo::BeginTranslateDelta() const
```

AST · строки 4200–4216

```
4202 Если (!TranslateGroupElement)
4204   Завершает вызов без значения
4207 Объявляет — UGizmoElementTranslateGroup::FDeltaParameters DeltaParameters;
4208 Записывает в DeltaParameters.Transform значение CurrentTransform
4209 Записывает в DeltaParameters.TransformLocation2D значение InteractionScreenObjectPos2D
4210 Записывает в DeltaParameters.AxisList значение GetInteractionAxisList() == EAxisList::Screen ? EAxisList::XYZ : GetInteractionAxisList()
4211 Записывает в DeltaParameters.bIsIndirectInteraction значение bIndirectManipulation
4212 Записывает в DeltaParameters.PlaneNormal значение InteractionPlanarNormal
4213 Записывает в DeltaParameters.CoordinateSystem значение GetCoordinateSystem()
4215 Вызывает TranslateGroupElement->BeginDelta(DeltaParameters)
```

<a id="sym-1032967"></a>

## UEditorTRSGizmo::UpdateTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4218 · function

```
void UEditorTRSGizmo::UpdateTranslateDelta() const
```

AST · строки 4218–4234

```
4220 Если (!TranslateGroupElement)
4222   Завершает вызов без значения
4225 Объявляет — UGizmoElementTranslateGroup::FDeltaParameters DeltaParameters;
4226 Записывает в DeltaParameters.Transform значение GetActiveTransform()
4227 Записывает в DeltaParameters.TransformLocation2D значение InteractionScreenCurrPos
4228 Записывает в DeltaParameters.AxisList значение GetInteractionAxisList() == EAxisList::Screen ? EAxisList::XYZ : GetInteractionAxisList()
4229 Записывает в DeltaParameters.bIsIndirectInteraction значение bIndirectManipulation
4230 Записывает в DeltaParameters.PlaneNormal значение InteractionPlanarNormal
4231 Записывает в DeltaParameters.CoordinateSystem значение GetCoordinateSystem()
4233 Вызывает TranslateGroupElement->UpdateDelta(DeltaParameters)
```

<a id="sym-1032968"></a>

## UEditorTRSGizmo::SetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4236 · function

```
void UEditorTRSGizmo::SetRotateMode(const TEnumAsByte<EAxisRotateMode::Type> InRotateMode)
```

AST · строки 4236–4266

```
4238 Записывает в RotateMode значение InRotateMode
4241 Если (GizmoLocals::DoDebugDraw())
4243   Объявляет — FString RotateModeString;
4245   Выбор ветви — switch (RotateMode)
4247     Ветка EAxisRotateMode::Pull
4248       Записывает в RotateModeString значение TEXT("Pull")
4249       Выходит из ближайшего цикла или switch — break;
4251     Ветка EAxisRotateMode::Arc
4252       Записывает в RotateModeString значение TEXT("Arc")
4253       Выходит из ближайшего цикла или switch — break;
4255     Ветка EAxisRotateMode::ScreenArc
4256       Записывает в RotateModeString значение TEXT("ScreenArc")
4257       Выходит из ближайшего цикла или switch — break;
4259     Ветка default
4260       Записывает в RotateModeString значение TEXT("(Invalid)")
4261       Выходит из ближайшего цикла или switch — break;
4264   Записывает в DebugData.DebugString значение TEXT("Rotate Mode: ") + RotateModeString
```

<a id="sym-1032969"></a>

## UEditorTRSGizmo::OnClickDragRotateAxisInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4269 · function

```
void UEditorTRSGizmo::OnClickDragRotateAxisInternal(const FInputDeviceRay & InDragPos,UGizmoElementRotateAxis * InElement,MakePullQuatFunc && InMakePullQuat,MakeArcQuatFunc && InMakeArcQuat)
```

AST · строки 4269–4443

```
4275 Объявляет — using namespace UE::Geometry;
4276 Объявляет — using namespace UE::Editor::GizmoMath;
4279 Если (IsRotationPrecisionMode() && RotateMode != EAxisRotateMode::Pull)
4281   Вызывает SetRotateMode(EAxisRotateMode::Pull)
4284 Если (bRotationPrecisionModeDirty)
4286   Если (!IsRotationPrecisionMode() && !FMath::IsNearlyZero(InteractionCurrAngle))
4288     Записывает в InteractionScreenCurrPos значение InDragPos.ScreenPosition
4291   Записывает в bRotationPrecisionModeDirty значение false
4295 Объявляет — bool bHitPlane = false;
4296 Объявляет — FVector HitPoint = FVector::ZeroVector;
4297 Если (ComputePointOnPlaneFromScreen(GizmoViewContext, InDragPos.WorldRay, InDragPos.ScreenPosition, InteractionPlane, HitPoint))
4299   Записывает в bHitPlane значение true
4302 Объявляет — const double PreviousAngle = InteractionCurrAngle;
4303 Объявляет — const FVector2D PreviousScreenPos = InteractionScreenCurrPos;
4306 Объявляет — double AngleSign = RotateMode == EAxisRotateMode::Arc ? 1.0 : ViewToAlignedSign.X;
4310 Выбор ветви — switch (RotateMode)
4312   Ветка EAxisRotateMode::Pull
4314     Объявляет — double Angle = PreviousAngle;
4316     Объявляет — double DeltaAngle = FMath::DegreesToRadians(ComputeAxisRotateDeltaAngle(PreviousScreenPos, InDragPos));
4319     Обновляет Angle операцией -= с DeltaAngle
4322     Записывает в Angle значение PreviousAngle + FMath::FindDeltaAngleRadians(FMath::UnwindRadians(PreviousAngle), Angle)
4324     Записывает в DeltaAngle значение FMath::FindDeltaAngleRadians(PreviousAngle, Angle)
4326     Если (IsRotationPrecisionMode())
4328       Обновляет DeltaAngle операцией *= с GetRotationPrecisionModeMultiplier()
4331     Вызывает SnapRotateAngleDelta(DeltaAngle, GetInteractionAxisList())
4334     Объявляет — const double AppliedDeltaAngle = DeltaAngle * ClockwiseCorrectionSignForAxis;
4337     Записывает в Angle значение PreviousAngle + DeltaAngle
4339     Объявляет — const FQuat Delta = std::forward<MakePullQuatFunc>(InMakePullQuat)(AppliedDeltaAngle, AngleSign, PreviousScreenPos, InDragPos.ScreenPosition);
4340     Вызывает ApplyRotateDelta(Delta)
4342     Записывает в CumulativeRotationDelta значение Delta * CumulativeRotationDelta
4344     Обновляет InteractionDelta.X операцией += с (DeltaAngle * AngleSign)
4345     Записывает в InteractionCurrAngle значение Angle
4346     Записывает в InteractionScreenCurrPos значение FMath::IsNearlyZero(DeltaAngle) ? PreviousScreenPos : InDragPos.ScreenPosition
4349     Если (GizmoLocals::DoDebugDraw())
4351       Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
4353       Объявляет — const double HitAngle = InteractionCurrAngle + DeltaAngle;
4354       Обновляет DebugData.InteractionAngleCurrent операцией += с FMath::FindDeltaAngleRadians(DebugData.InteractionAngleCurrent, HitAngle)
4355       Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
4356       Записывает в DebugData.InteractionPlaneNormal значение Delta.GetRotationAxis()
4359     Выходит из ближайшего цикла или switch — break;
4361   Ветка EAxisRotateMode::Arc
4362   Ветка EAxisRotateMode::ScreenArc
4364     Если (bHitPlane)
4366       Объявляет — double HitAngle = 0.0;
4367       Записывает в bHitPlane значение UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen(GizmoViewContext, InDragPos.ScreenPosition, InteractionPlane, HitPoint, HitAngle)
4369       Записывает в InteractionScreenCurrPos значение InDragPos.ScreenPosition
4371       Объявляет — const FVector2D HitCoord = GizmoMath::ComputeCoordinatesInPlane( HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY);
4378       Записывает в InteractionPlanarCurrPoint2D значение HitCoord
4381       Записывает в HitAngle значение PreviousAngle + FMath::FindDeltaAngleRadians(FMath::UnwindRadians(PreviousAngle), HitAngle)
4383       Объявляет — double HitAngleDelta = FMath::FindDeltaAngleRadians(PreviousAngle, HitAngle);
4384       Вызывает SnapRotateAngleDelta(HitAngleDelta, GetInteractionAxisList())
4387       Записывает в HitAngle значение PreviousAngle + HitAngleDelta
4389       Объявляет — const FQuat Delta = std::forward<MakeArcQuatFunc>(InMakeArcQuat)(HitAngleDelta, AngleSign);
4390       Вызывает ApplyRotateDelta(Delta)
4392       Записывает в CumulativeRotationDelta значение CumulativeRotationDelta * Delta
4394       Обновляет InteractionDelta.X операцией += с (HitAngleDelta * AngleSign)
4395       Записывает в InteractionCurrAngle значение HitAngle
4398       Если (GizmoLocals::DoDebugDraw())
4400         Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
4401         Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
4402         Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
4405     Выходит из ближайшего цикла или switch — break;
4407   Ветка default
4408     Вызывает ensure(false)
4409     Выходит из ближайшего цикла или switch — break;
4412 Если (GizmoLocals::DoDebugDraw())
4414   Вызывает UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen( GizmoViewContext, InteractionScreenCurrPos, AlignedInteractionPlane, DebugData.Test, DebugData.InteractionAngleCurrent)
4421   Вызывает UE::Editor::GizmoMath::ComputePointOnCircleFromScreen( GizmoViewContext, InteractionScreenCurrPos, 1.0f, AlignedInteractionPlane, DebugData.PointOnCircleDirection)
4428   Обновляет DebugData.PointOnCircleDirection операцией -= с AlignedInteractionPlane.Origin
4429   Вызывает DebugData.PointOnCircleDirection.Normalize()
4433 Если (ensure(InElement))
4436   Если (ComputePointOnPlaneFromScreen(GizmoViewContext, InDragPos.WorldRay, InDragPos.ScreenPosition, ScreenPlane, HitPoint))
4438     Записывает в InteractionPlanarCurrPoint значение HitPoint
4441   Вызывает UpdateRotateAxisDelta(InElement)
```

<a id="sym-1032970"></a>

## UEditorTRSGizmo::GetRotateAxisVectorForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4445 · function

```
bool UEditorTRSGizmo::GetRotateAxisVectorForPart(const ETransformGizmoPartIdentifier InPartId,FVector & OutAxisVector) const
```

AST · строки 4445–4459

```
4447 Объявляет — const int32 RotateID = GetRotateAxisIndexForPart(InPartId);
4448 Если (RotateID == INDEX_NONE)
4450   Записывает в OutAxisVector значение GizmoViewContext->GetViewDirection()
4451   Возвращает false
4454 Объявляет — const EAxis::Type PartAxis = GetAxisForPart(InPartId);
4455 Записывает в OutAxisVector значение UE::Editor::InteractiveToolsFramework::Internal::GetAxisVector(PartAxis)
4456 Записывает в OutAxisVector значение GetWorldAxis(OutAxisVector)
4458 Возвращает PartAxis != EAxis::None
```

<a id="sym-1032971"></a>

## UEditorTRSGizmo::GetRotateAxisIndexForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4461 · function

```
int32 UEditorTRSGizmo::GetRotateAxisIndexForPart(const ETransformGizmoPartIdentifier InPartId)
```

AST · строки 4461–4475

```
4464 Объявляет — static const TArray RotateIDs({ ETransformGizmoPartIdentifier::RotateXAxis, ETransformGizmoPartIdentifier::RotateYAxis, ETransformGizmoPartIdentifier::RotateZAxis, ETransformGizmoPartIdentifier::RotateXGimbal, ETransformGizmoPartIdentifier::RotateYGimbal, ETransformGizmoPartIdentifier::RotateZGimbal });
4474 Возвращает RotateIDs.IndexOfByKey(InPartId) % 3
```

<a id="sym-1032972"></a>

## UEditorTRSGizmo::BeginRotateAxisDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4477 · function

```
void UEditorTRSGizmo::BeginRotateAxisDelta(UGizmoElementRotateAxis * InElement) const
```

AST · строки 4477–4497

```
4479 Если (!InElement)
4481   Завершает вызов без значения
4484 Объявляет — UGizmoElementRotateAxis::FDeltaParameters DeltaParameters;
4485 Записывает в DeltaParameters.bIsIndirectManipulation значение bIndirectManipulation
4486 Записывает в DeltaParameters.Transform значение CurrentTransform
4487 Записывает в DeltaParameters.RotationContext значение GetRotationContext()
4488 Записывает в DeltaParameters.Angle значение InteractionStartAngle - AlignedInteractionAngleOffset
4489 Записывает в DeltaParameters.DisplaySign значение ClockwiseCorrectionSignForAxis
4490 Записывает в DeltaParameters.PlaneNormal значение InteractionPlanarNormal
4491 Записывает в DeltaParameters.CoordinateSystem значение GetCoordinateSystem()
4492 Записывает в DeltaParameters.CursorLocation значение InteractionPlanarStartPoint
4493 Записывает в DeltaParameters.CursorLocation2D значение InteractionPlanarStartPoint2D
4494 Записывает в DeltaParameters.RotateMode значение RotateMode
4496 Вызывает InElement->BeginDelta(DeltaParameters)
```

<a id="sym-1032973"></a>

## UEditorTRSGizmo::UpdateRotateAxisDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4499 · function

```
void UEditorTRSGizmo::UpdateRotateAxisDelta(UGizmoElementRotateAxis * InElement) const
```

AST · строки 4499–4519

```
4501 Если (!InElement)
4503   Завершает вызов без значения
4506 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
4508 Объявляет — UGizmoElementRotateAxis::FDeltaParameters DeltaParameters;
4509 Записывает в DeltaParameters.bIsIndirectManipulation значение bIndirectManipulation
4510 Записывает в DeltaParameters.Transform значение GetActiveTransform()
4511 Записывает в DeltaParameters.Angle значение (InteractionStartAngle + InteractionDelta.X) - AlignedInteractionAngleOffset
4512 Записывает в DeltaParameters.CursorLocation значение InteractionPlanarCurrPoint
4513 Записывает в DeltaParameters.CursorLocation2D значение InteractionPlanarCurrPoint2D
4514 Записывает в DeltaParameters.RotateMode значение RotateMode
4516 Вызывает UE_CLOGF(bLogRotation, LogEditorTRSGizmo, Verbose, "InteractionDelta: %.1f", FMath::RadiansToDegrees(InteractionDelta.X))
4518 Вызывает InElement->UpdateDelta(DeltaParameters)
```

<a id="sym-1032974"></a>

## UEditorTRSGizmo::GetScaleAxisIndexForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4521 · function

```
int32 UEditorTRSGizmo::GetScaleAxisIndexForPart(const ETransformGizmoPartIdentifier InPartId)
```

AST · строки 4521–4530

```
4523 Объявляет — static const TArray ScaleIDs({ ETransformGizmoPartIdentifier::ScaleXAxis, ETransformGizmoPartIdentifier::ScaleYAxis, ETransformGizmoPartIdentifier::ScaleZAxis });
4529 Возвращает ScaleIDs.IndexOfByKey(InPartId)
```

<a id="sym-1032975"></a>

## UEditorTRSGizmo::GetScreenSign

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4532 · function

```
double UEditorTRSGizmo::GetScreenSign(const FVector2D & InScreenPosition)
```

Возвращает результат GetScreenSign с аргументами InScreenPosition, InteractionScreenObjectPos2D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4532–4535

```
4534 Возвращает GetScreenSign(InScreenPosition, InteractionScreenObjectPos2D)
```

<a id="sym-1032976"></a>

## UEditorTRSGizmo::GetScreenSign

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4537 · function

```
double UEditorTRSGizmo::GetScreenSign(const FVector2D & InScreenPosition,const FVector2D & InSignAxisOrigin)
```

AST · строки 4537–4540

```
4539 Возвращает FMath::Sign(-FVector2D::DotProduct((InSignAxisOrigin - InScreenPosition).GetSafeNormal(), InteractionScreenAxisDirection))
```

<a id="sym-1032977"></a>

## UEditorTRSGizmo::BeginScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4542 · function

```
void UEditorTRSGizmo::BeginScaleDelta() const
```

AST · строки 4542–4561

```
4544 Если (!ScaleGroupElement)
4546   Завершает вызов без значения
4549 Объявляет — UGizmoElementScaleGroup::FDeltaParameters DeltaParameters;
4550 Записывает в DeltaParameters.Transform значение CurrentTransform
4551 Записывает в DeltaParameters.TransformLocation2D значение InteractionScreenObjectPos2D
4552 Записывает в DeltaParameters.DeltaScale значение InteractionDelta
4553 Записывает в DeltaParameters.AxisList значение GetInteractionAxisList() == EAxisList::Screen ? EAxisList::XYZ : GetInteractionAxisList()
4554 Записывает в DeltaParameters.bIsIndirectInteraction значение bIndirectManipulation
4555 Записывает в DeltaParameters.PlaneNormal значение InteractionPlanarNormal
4556 Записывает в DeltaParameters.CoordinateSystem значение GetCoordinateSystem()
4557 Записывает в DeltaParameters.ScaleType значение GetScaleType()
4558 Записывает в DeltaParameters.PlaneIntersectionPoint значение InteractionPlanarCurrPoint
4560 Вызывает ScaleGroupElement->BeginDelta(DeltaParameters)
```

<a id="sym-1032978"></a>

## UEditorTRSGizmo::UpdateScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4563 · function

```
void UEditorTRSGizmo::UpdateScaleDelta() const
```

Передаёт управление UpdateScaleDelta с аргументами InteractionDelta * InteractionDeltaDivisor. Сам вызов записан как отдельная инструкция.

AST · строки 4563–4566

```
4565 Вызывает UpdateScaleDelta(InteractionDelta * InteractionDeltaDivisor)
```

<a id="sym-1032979"></a>

## UEditorTRSGizmo::UpdateScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4568 · function

```
void UEditorTRSGizmo::UpdateScaleDelta(const FVector & InDeltaScale) const
```

AST · строки 4568–4588

```
4570 Если (!ScaleGroupElement)
4572   Завершает вызов без значения
4575 Объявляет — UGizmoElementScaleGroup::FDeltaParameters DeltaParameters;
4576 Записывает в DeltaParameters.Transform значение GetActiveTransform()
4577 Записывает в DeltaParameters.TransformLocation2D значение InteractionScreenObjectPos2D
4578 Записывает в DeltaParameters.DeltaScale значение InDeltaScale
4579 Записывает в DeltaParameters.AxisList значение GetInteractionAxisList() == EAxisList::Screen ? EAxisList::XYZ : GetInteractionAxisList()
4580 Записывает в DeltaParameters.bIsIndirectInteraction значение bIndirectManipulation
4581 Записывает в DeltaParameters.PlaneNormal значение InteractionPlanarNormal
4582 Записывает в DeltaParameters.CoordinateSystem значение GetCoordinateSystem()
4583 Записывает в DeltaParameters.ScaleType значение GetScaleType()
4584 Записывает в DeltaParameters.PlaneIntersectionPoint значение InteractionPlanarCurrPoint
4585 Записывает в DeltaParameters.bIsTrustworthy значение !bDetectedNonStandardScaling
4587 Вызывает ScaleGroupElement->UpdateDelta(DeltaParameters)
```

<a id="sym-1032980"></a>

## UEditorTRSGizmo::SetupOnClickFunctions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4590 · function

```
void UEditorTRSGizmo::SetupOnClickFunctions()
```

AST · строки 4590–4671

```
4592 Объявляет — constexpr int32 NumParts = static_cast<int>(ETransformGizmoPartIdentifier::Max);
4593 Вызывает ClickDragElements.Init(nullptr, NumParts)
4594 Вызывает OnClickPressFunctions.Init(nullptr, NumParts)
4595 Вызывает OnDragStartFunctions.Init(nullptr, NumParts)
4596 Вызывает OnClickDragFunctions.Init(nullptr, NumParts)
4597 Вызывает OnClickReleaseFunctions.Init(nullptr, NumParts)
4599 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение { &UEditorTRSGizmo::OnClickPressTranslateXAxis }
4600 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение { &UEditorTRSGizmo::OnClickPressTranslateYAxis }
4601 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение { &UEditorTRSGizmo::OnClickPressTranslateZAxis }
4602 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXYPlanar)] значение { &UEditorTRSGizmo::OnClickPressTranslateXYPlanar }
4603 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYZPlanar)] значение { &UEditorTRSGizmo::OnClickPressTranslateYZPlanar }
4604 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXZPlanar)] значение { &UEditorTRSGizmo::OnClickPressTranslateXZPlanar }
4605 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateScreenSpace)] значение { &UEditorTRSGizmo::OnClickPressScreenSpaceTranslate }
4606 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXAxis)] значение { &UEditorTRSGizmo::OnClickPressScaleXAxis }
4607 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYAxis)] значение { &UEditorTRSGizmo::OnClickPressScaleYAxis }
4608 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleZAxis)] значение { &UEditorTRSGizmo::OnClickPressScaleZAxis }
4609 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXYPlanar)] значение { &UEditorTRSGizmo::OnClickPressScaleXYPlanar }
4610 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYZPlanar)] значение { &UEditorTRSGizmo::OnClickPressScaleYZPlanar }
4611 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXZPlanar)] значение { &UEditorTRSGizmo::OnClickPressScaleXZPlanar }
4612 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleUniform)] значение { &UEditorTRSGizmo::OnClickPressScaleXYZ }
4613 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXAxis)] значение { &UEditorTRSGizmo::OnClickPressRotateXAxis }
4614 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYAxis)] значение { &UEditorTRSGizmo::OnClickPressRotateYAxis }
4615 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZAxis)] значение { &UEditorTRSGizmo::OnClickPressRotateZAxis }
4616 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateScreenSpace)] значение { &UEditorTRSGizmo::OnClickPressScreenSpaceRotate }
4617 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateArcball)] значение { &UEditorTRSGizmo::OnClickPressArcBallRotate }
4618 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXGimbal)] значение { &UEditorTRSGizmo::OnClickPressGimbalRotateAxis }
4619 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYGimbal)] значение { &UEditorTRSGizmo::OnClickPressGimbalRotateAxis }
4620 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZGimbal)] значение { &UEditorTRSGizmo::OnClickPressGimbalRotateAxis }
4622 Записывает в OnDragStartFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение { &UEditorTRSGizmo::OnDragStartTranslateAxis }
4623 Записывает в OnDragStartFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение { &UEditorTRSGizmo::OnDragStartTranslateAxis }
4624 Записывает в OnDragStartFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение { &UEditorTRSGizmo::OnDragStartTranslateAxis }
4626 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение { &UEditorTRSGizmo::OnClickDragTranslateAxis }
4627 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение { &UEditorTRSGizmo::OnClickDragTranslateAxis }
4628 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение { &UEditorTRSGizmo::OnClickDragTranslateAxis }
4629 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXYPlanar)] значение { &UEditorTRSGizmo::OnClickDragTranslatePlanar }
4630 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYZPlanar)] значение { &UEditorTRSGizmo::OnClickDragTranslatePlanar }
4631 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXZPlanar)] значение { &UEditorTRSGizmo::OnClickDragTranslatePlanar }
4632 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateScreenSpace)] значение { &UEditorTRSGizmo::OnClickDragScreenSpaceTranslate }
4633 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXAxis)] значение { &UEditorTRSGizmo::OnClickDragScaleAxis }
4634 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYAxis)] значение { &UEditorTRSGizmo::OnClickDragScaleAxis }
4635 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleZAxis)] значение { &UEditorTRSGizmo::OnClickDragScaleAxis }
4636 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXYPlanar)] значение { &UEditorTRSGizmo::OnClickDragScalePlanar }
4637 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYZPlanar)] значение { &UEditorTRSGizmo::OnClickDragScalePlanar }
4638 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXZPlanar)] значение { &UEditorTRSGizmo::OnClickDragScalePlanar }
4639 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleUniform)] значение { &UEditorTRSGizmo::OnClickDragScaleXYZ }
4640 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXAxis)] значение { &UEditorTRSGizmo::OnClickDragRotateAxis }
4641 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYAxis)] значение { &UEditorTRSGizmo::OnClickDragRotateAxis }
4642 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZAxis)] значение { &UEditorTRSGizmo::OnClickDragRotateAxis }
4643 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateScreenSpace)] значение { &UEditorTRSGizmo::OnClickDragScreenSpaceRotate }
4644 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateArcball)] значение { &UEditorTRSGizmo::OnClickDragArcBallRotate }
4645 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXGimbal)] значение { &UEditorTRSGizmo::OnClickDragGimbalRotateAxis }
4646 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYGimbal)] значение { &UEditorTRSGizmo::OnClickDragGimbalRotateAxis }
4647 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZGimbal)] значение { &UEditorTRSGizmo::OnClickDragGimbalRotateAxis }
4649 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение { &UEditorTRSGizmo::OnClickReleaseTranslateAxis }
4650 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение { &UEditorTRSGizmo::OnClickReleaseTranslateAxis }
4651 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение { &UEditorTRSGizmo::OnClickReleaseTranslateAxis }
4652 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXYPlanar)] значение { &UEditorTRSGizmo::OnClickReleaseTranslatePlanar }
4653 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYZPlanar)] значение { &UEditorTRSGizmo::OnClickReleaseTranslatePlanar }
4654 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXZPlanar)] значение { &UEditorTRSGizmo::OnClickReleaseTranslatePlanar }
4655 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateScreenSpace)] значение { &UEditorTRSGizmo::OnClickReleaseScreenSpaceTranslate }
4656 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXAxis)] значение { &UEditorTRSGizmo::OnClickReleaseScaleAxis }
4657 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYAxis)] значение { &UEditorTRSGizmo::OnClickReleaseScaleAxis }
4658 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleZAxis)] значение { &UEditorTRSGizmo::OnClickReleaseScaleAxis }
4659 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXYPlanar)] значение { &UEditorTRSGizmo::OnClickReleaseScalePlanar }
4660 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYZPlanar)] значение { &UEditorTRSGizmo::OnClickReleaseScalePlanar }
4661 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXZPlanar)] значение { &UEditorTRSGizmo::OnClickReleaseScalePlanar }
4662 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleUniform)] значение { &UEditorTRSGizmo::OnClickReleaseScaleXYZ }
4663 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXAxis)] значение { &UEditorTRSGizmo::OnClickReleaseRotateAxis }
4664 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYAxis)] значение { &UEditorTRSGizmo::OnClickReleaseRotateAxis }
4665 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZAxis)] значение { &UEditorTRSGizmo::OnClickReleaseRotateAxis }
4666 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateScreenSpace)] значение { &UEditorTRSGizmo::OnClickReleaseScreenSpaceRotate }
4667 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateArcball)] значение { &UEditorTRSGizmo::OnClickReleaseArcBallRotate }
4668 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXGimbal)] значение { &UEditorTRSGizmo::OnClickReleaseRotateAxis }
4669 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYGimbal)] значение { &UEditorTRSGizmo::OnClickReleaseRotateAxis }
4670 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZGimbal)] значение { &UEditorTRSGizmo::OnClickReleaseRotateAxis }
```

<a id="sym-1032981"></a>

## UEditorTRSGizmo::GetRayParamIntersectionWithInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4673 · function

```
bool UEditorTRSGizmo::GetRayParamIntersectionWithInteractionPlane(const FInputDeviceRay & InRay,FVector::FReal & OutHitParam)
```

Возвращает результат GetRayParamIntersectionWithPlane с аргументами InRay.WorldRay, InteractionPlanarOrigin, InteractionPlanarNormal, OutHitParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4673–4676

```
4675 Возвращает GetRayParamIntersectionWithPlane(InRay.WorldRay, InteractionPlanarOrigin, InteractionPlanarNormal, OutHitParam)
```

<a id="sym-1032982"></a>

## UEditorTRSGizmo::GetRayParamIntersectionWithPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4678 · function

```
bool UEditorTRSGizmo::GetRayParamIntersectionWithPlane(const FRay & InRay,const FVector & InPlaneOrigin,const FVector & InPlaneNormal,FVector::FReal & OutHitParam)
```

AST · строки 4678–4694

```
4681 Если (FMath::IsNearlyZero(FVector::DotProduct(InPlaneNormal, InRay.Direction)))
4683   Возвращает false
4686 Объявляет — FPlane Plane(InPlaneOrigin, InPlaneNormal);
4687 Записывает в OutHitParam значение FMath::RayPlaneIntersectionParam(InRay.Origin, InRay.Direction, Plane)
4688 Если (OutHitParam < 0)
4690   Возвращает false
4693 Возвращает true
```

<a id="sym-1032983"></a>

## UEditorTRSGizmo::UpdateHoverState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4696 · function

```
void UEditorTRSGizmo::UpdateHoverState(const bool bInHover,const ETransformGizmoPartIdentifier InHitPartId)
```

AST · строки 4696–4708

```
4698 Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
4701   Завершает вызов без значения
4704 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
4705 Вызывает LogStateChanged("UpdateHoverState", bInHover)
4707 Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(InHitPartId))
```

<a id="sym-1032984"></a>

## UEditorTRSGizmo::UpdateInteractingState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4710 · function

```
void UEditorTRSGizmo::UpdateInteractingState(const bool bInInteracting,const ETransformGizmoPartIdentifier InHitPartId,const bool bIdOnly)
```

AST · строки 4710–4753

```
4712 Если (!bInInteracting && GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
4716   Завершает вызов без значения
4719 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
4720 Вызывает LogStateChanged("UpdateInteractingState", bInInteracting)
4722 Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(InHitPartId))
4724 Если (!bIdOnly)
4727   Если (FGizmoElementInteraction::FPartSet* PartsToHide = GizmoElementInteraction.HideOnInteractParts.Find(InHitPartId))
4729     Вызывает PartsToHide->ForEachPart([&](const ETransformGizmoPartIdentifier& PartId) { GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(PartId)); })
4736   Если (FGizmoElementInteraction::FPartSet* OtherPartsToInteract = GizmoElementInteraction.InteractGroupParts.Find(InHitPartId))
4738     Вызывает OtherPartsToInteract->ForEachPart([&](const ETransformGizmoPartIdentifier& PartId) { UpdateInteractingState(bInInteracting, PartId, true); })
4745   Если (FGizmoElementInteraction::FPartSet* PartsToSubdue = GizmoElementInteraction.SubdueOnInteractParts.Find(InHitPartId))
4747     Вызывает PartsToSubdue->ForEachPart([&](const ETransformGizmoPartIdentifier& PartId) { UpdateSubdueState(bInInteracting, PartId, true); })
```

<a id="sym-1032985"></a>

## UEditorTRSGizmo::UpdateInteractingState::__anon539ebcbb2802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4730 · function

```
UEditorTRSGizmo::UpdateInteractingState::__anon539ebcbb2802(const ETransformGizmoPartIdentifier& PartId)
```

Лямбда AST · строки 4730–4732

```
4729 Захват лямбды — [&]
4731 Вызывает GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(PartId))
```

<a id="sym-1032986"></a>

## UEditorTRSGizmo::UpdateInteractingState::__anon539ebcbb2902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4739 · function

```
UEditorTRSGizmo::UpdateInteractingState::__anon539ebcbb2902(const ETransformGizmoPartIdentifier& PartId)
```

Лямбда AST · строки 4739–4741

```
4738 Захват лямбды — [&]
4740 Вызывает UpdateInteractingState(bInInteracting, PartId, true)
```

<a id="sym-1032987"></a>

## UEditorTRSGizmo::UpdateInteractingState::__anon539ebcbb2a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4748 · function

```
UEditorTRSGizmo::UpdateInteractingState::__anon539ebcbb2a02(const ETransformGizmoPartIdentifier& PartId)
```

Лямбда AST · строки 4748–4750

```
4747 Захват лямбды — [&]
4749 Вызывает UpdateSubdueState(bInInteracting, PartId, true)
```

<a id="sym-1032988"></a>

## UEditorTRSGizmo::ResetInteractingStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4755 · function

```
void UEditorTRSGizmo::ResetInteractingStates(const EGizmoTransformMode InMode)
```

AST · строки 4755–4799

```
4757 Если (UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bLogStateChanges)
4759   Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "ResetInteractingStates")
4762 Объявляет — ETransformGizmoPartIdentifier IdBegin = ETransformGizmoPartIdentifier::Default;
4763 Объявляет — ETransformGizmoPartIdentifier IdEnd = ETransformGizmoPartIdentifier::Max;
4764 Объявляет — bool bIdOnly = true;
4766 Выбор ветви — switch (InMode)
4768   Ветка EGizmoTransformMode::Translate
4769     Записывает в IdBegin значение ETransformGizmoPartIdentifier::TranslateAll
4770     Записывает в IdEnd значение ETransformGizmoPartIdentifier::RotateAll
4771     Выходит из ближайшего цикла или switch — break;
4772   Ветка EGizmoTransformMode::Rotate
4773     Записывает в IdBegin значение ETransformGizmoPartIdentifier::RotateAll
4774     Записывает в IdEnd значение ETransformGizmoPartIdentifier::ScaleAll
4775     Выходит из ближайшего цикла или switch — break;
4776   Ветка EGizmoTransformMode::Scale
4777     Записывает в IdBegin значение ETransformGizmoPartIdentifier::ScaleAll
4778     Записывает в IdEnd значение ETransformGizmoPartIdentifier::Max
4779     Записывает в bIdOnly значение false
4780     Выходит из ближайшего цикла или switch — break;
4781   Ветка default
4782     Выходит из ближайшего цикла или switch — break;
4785 Объявляет — static constexpr bool bInInteracting = false;
4786 Цикл — for (uint32 Id = static_cast<uint32>(IdBegin); Id < static_cast<uint32>(IdEnd); ++Id)
4788   Вызывает UpdateInteractingState(bInInteracting, static_cast<ETransformGizmoPartIdentifier>(Id), bIdOnly)
4791   Если (FGizmoElementInteraction::FPartSet* PartsToHide = GizmoElementInteraction.HideOnInteractParts.Find(static_cast<ETransformGizmoPartIdentifier>(Id)))
4793     Вызывает PartsToHide->ForEachPart([&](const ETransformGizmoPartIdentifier& PartId) { GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(PartId)); })
```

<a id="sym-1032989"></a>

## UEditorTRSGizmo::ResetInteractingStates::__anon539ebcbb2b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4794 · function

```
UEditorTRSGizmo::ResetInteractingStates::__anon539ebcbb2b02(const ETransformGizmoPartIdentifier& PartId)
```

Лямбда AST · строки 4794–4796

```
4793 Захват лямбды — [&]
4795 Вызывает GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(PartId))
```

<a id="sym-1032990"></a>

## UEditorTRSGizmo::UpdateSelectedState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4801 · function

```
void UEditorTRSGizmo::UpdateSelectedState(const bool bInSelected,const ETransformGizmoPartIdentifier InPartId,const bool bIdOnly)
```

AST · строки 4801–4813

```
4803 Если (!Interaction.bPersistHandleSelection)
4806   Завершает вызов без значения
4809 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
4810 Вызывает LogStateChanged("UpdateSelectedState", bInSelected)
4812 Вызывает HitTarget->UpdateSelectedState(bInSelected, static_cast<uint32>(InPartId))
```

<a id="sym-1032991"></a>

## UEditorTRSGizmo::ResetSelectedStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4815 · function

```
void UEditorTRSGizmo::ResetSelectedStates(const EGizmoTransformMode InMode)
```

AST · строки 4815–4856

```
4817 Если (UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bLogStateChanges)
4819   Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "ResetSelectedStates")
4822 Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
4825   Завершает вызов без значения
4828 Объявляет — ETransformGizmoPartIdentifier IdBegin = ETransformGizmoPartIdentifier::Default;
4829 Объявляет — ETransformGizmoPartIdentifier IdEnd = ETransformGizmoPartIdentifier::Max;
4830 Объявляет — bool bIdOnly = true;
4832 Выбор ветви — switch (InMode)
4834   Ветка EGizmoTransformMode::Translate
4835     Записывает в IdBegin значение ETransformGizmoPartIdentifier::TranslateAll
4836     Записывает в IdEnd значение ETransformGizmoPartIdentifier::RotateAll
4837     Выходит из ближайшего цикла или switch — break;
4838   Ветка EGizmoTransformMode::Rotate
4839     Записывает в IdBegin значение ETransformGizmoPartIdentifier::RotateAll
4840     Записывает в IdEnd значение ETransformGizmoPartIdentifier::ScaleAll
4841     Выходит из ближайшего цикла или switch — break;
4842   Ветка EGizmoTransformMode::Scale
4843     Записывает в IdBegin значение ETransformGizmoPartIdentifier::ScaleAll
4844     Записывает в IdEnd значение ETransformGizmoPartIdentifier::Max
4845     Записывает в bIdOnly значение false
4846     Выходит из ближайшего цикла или switch — break;
4847   Ветка default
4848     Выходит из ближайшего цикла или switch — break;
4851 Объявляет — constexpr bool bSelected = false;
4852 Цикл — for (uint32 Id = static_cast<uint32>(IdBegin); Id < static_cast<uint32>(IdEnd); ++Id)
4854   Вызывает UpdateSelectedState(bSelected, static_cast<ETransformGizmoPartIdentifier>(Id), bIdOnly)
```

<a id="sym-1032992"></a>

## UEditorTRSGizmo::UpdateSubdueState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4858 · function

```
void UEditorTRSGizmo::UpdateSubdueState(const bool bInSubdued,const ETransformGizmoPartIdentifier InPartId,const bool bIdOnly)
```

AST · строки 4858–4864

```
4860 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
4861 Вызывает LogStateChanged("UpdateSubdueState", bInSubdued)
4863 Вызывает HitTarget->UpdateSubdueState(bInSubdued, static_cast<uint32>(InPartId))
```

<a id="sym-1032993"></a>

## UEditorTRSGizmo::ResetSubdueStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4866 · function

```
void UEditorTRSGizmo::ResetSubdueStates(const EGizmoTransformMode InMode)
```

AST · строки 4866–4901

```
4868 Если (UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bLogStateChanges)
4870   Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "ResetSubdueStates")
4873 Объявляет — ETransformGizmoPartIdentifier IdBegin = ETransformGizmoPartIdentifier::Default;
4874 Объявляет — ETransformGizmoPartIdentifier IdEnd = ETransformGizmoPartIdentifier::Max;
4875 Объявляет — bool bIdOnly = true;
4877 Выбор ветви — switch (InMode)
4879   Ветка EGizmoTransformMode::Translate
4880     Записывает в IdBegin значение ETransformGizmoPartIdentifier::TranslateAll
4881     Записывает в IdEnd значение ETransformGizmoPartIdentifier::RotateAll
4882     Выходит из ближайшего цикла или switch — break;
4883   Ветка EGizmoTransformMode::Rotate
4884     Записывает в IdBegin значение ETransformGizmoPartIdentifier::RotateAll
4885     Записывает в IdEnd значение ETransformGizmoPartIdentifier::ScaleAll
4886     Выходит из ближайшего цикла или switch — break;
4887   Ветка EGizmoTransformMode::Scale
4888     Записывает в IdBegin значение ETransformGizmoPartIdentifier::ScaleAll
4889     Записывает в IdEnd значение ETransformGizmoPartIdentifier::Max
4890     Записывает в bIdOnly значение false
4891     Выходит из ближайшего цикла или switch — break;
4892   Ветка default
4893     Выходит из ближайшего цикла или switch — break;
4896 Объявляет — constexpr bool bSubdued = false;
4897 Цикл — for (uint32 Id = static_cast<uint32>(IdBegin); Id < static_cast<uint32>(IdEnd); ++Id)
4899   Вызывает UpdateSubdueState(bSubdued, static_cast<ETransformGizmoPartIdentifier>(Id), bIdOnly)
```

<a id="sym-1032994"></a>

## UEditorTRSGizmo::EndDeltas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4903 · function

```
void UEditorTRSGizmo::EndDeltas()
```

AST · строки 4903–4936

```
4905 Если (!GizmoLocals::DoDebugDraw() || !GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
4908   Если (TranslateGroupElement)
4910     Вызывает TranslateGroupElement->EndDelta()
4913   Если (RotateAxisSetElement)
4915     Вызывает RotateAxisSetElement->GetAxisElement(EAxis::X)->EndDelta()
4916     Вызывает RotateAxisSetElement->GetAxisElement(EAxis::Y)->EndDelta()
4917     Вызывает RotateAxisSetElement->GetAxisElement(EAxis::Z)->EndDelta()
4920   Если (RotateGimbalElement)
4922     Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : RotateGimbalElement->GetSubElements())
4924       Если (UGizmoElementRotateAxis* Axis = Cast<UGizmoElementRotateAxis>(Element))
4926         Вызывает Axis->EndDelta()
4931   Если (ScaleGroupElement)
4933     Вызывает ScaleGroupElement->EndDelta()
```

<a id="sym-1032995"></a>

## UEditorTRSGizmo::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 4938 · function

```
void UEditorTRSGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 4938–5001

```
4940 Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "[%lli] OnClickPress", GFrameCounter)
4942 Вызывает PendingDragFunction.Reset()
4944 Вызывает check(OnClickPressFunctions.Num() == static_cast<int>(ETransformGizmoPartIdentifier::Max))
4946 Объявляет — const ETransformGizmoPartIdentifier ModeLastHitPart = GetCurrentModeLastHitPart();
4948 Если (GizmoLocals::CVarScreenspaceOrtho.GetValueOnAnyThread() && !GizmoViewContext->IsPerspectiveProjection())
4951   Записывает в bIndirectManipulation значение true
4954 Если (ActiveTarget)
4956   Записывает в CurrentTransform значение GetActiveTransform()
4959 Если (OnClickPressFunctions[static_cast<int>(LastHitPart)])
4961   Вызывает Invoke(OnClickPressFunctions[static_cast<int>(LastHitPart)], this, PressPos)
4964 Записывает в bDetectedNonStandardScaling значение false
4966 Записывает в CachedViewLocation значение GizmoViewContext->GetViewLocation()
4968 Если (bInInteraction)
4970   Если (HitTarget && LastHitPart != ETransformGizmoPartIdentifier::Default)
4972     Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
4974     Вызывает ResetSelectedStates(CurrentMode)
4976     Если (LastHitPart != ModeLastHitPart)
4979       Вызывает UpdateInteractingState(false, ModeLastHitPart, true)
4982     Вызывает UpdateInteractingState(true, LastHitPart)
4985   Вызывает BeginTransformEditSequence()
4987   Вызывает UpdateCursor(EGizmoElementInteractionState::Interacting, LastHitPart, false)
4990   Вызывает UpdateCursorRotation(PressPos)
4993 Если (bCtrlKeyDown)
4995   Записывает в bRotationPrecisionModeDirty значение true
4998 Вызывает CacheSnappingStates()
5000 Записывает в CumulativeRotationDelta значение FQuat::Identity
```

<a id="sym-1032996"></a>

## UEditorTRSGizmo::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5003 · function

```
void UEditorTRSGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 5003–5039

```
5006 Если (!bInInteraction)
5008   Завершает вызов без значения
5011 Вызывает HandleSnappingChanges(DragPos)
5015 Записывает в DebugData.InteractionRay значение DragPos.WorldRay
5016 Записывает в DebugData.InteractionScreenPos значение DragPos.ScreenPosition
5019 Вызывает UpdateCursorRotation(DragPos)
5021 Объявляет — int HitPartIndex = static_cast<int>(LastHitPart);
5022 Вызывает check(HitPartIndex < OnClickDragFunctions.Num())
5024 Если (OnClickDragFunctions[HitPartIndex])
5026   Если (bDeferDrag)
5029     Записывает в PendingDragFunction значение [this, DragPos, HitPartIndex]() { Invoke(OnClickDragFunctions[HitPartIndex], this, DragPos); }
5034   Иначе
5036     Вызывает Invoke(OnClickDragFunctions[HitPartIndex], this, DragPos)
```

<a id="sym-1032997"></a>

## UEditorTRSGizmo::OnClickDrag::__anon539ebcbb2c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5030 · function

```
UEditorTRSGizmo::OnClickDrag::__anon539ebcbb2c02()
```

Лямбда AST · строки 5030–5032

```
5029 Захват лямбды — [this, DragPos, HitPartIndex]
5031 Вызывает Invoke(OnClickDragFunctions[HitPartIndex], this, DragPos)
```

<a id="sym-1032998"></a>

## UEditorTRSGizmo::CanBeginSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5041 · function

```
FInputRayHit UEditorTRSGizmo::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 5041–5060

```
5043 Объявляет — FInputRayHit RayHit;
5044 Объявляет — ETransformGizmoPartIdentifier HitPart = GetHitPartInternal(InPressPos, RayHit);
5046 Если (USingleClickAndDragBehavior* ClickAndDragBehavior = ClickAndDragBehaviorWeak.Get())
5048   Если (HitPart == ETransformGizmoPartIdentifier::RotateArcball)
5050     Объявляет — using namespace UE::Editor::ViewportInteractions;
5051     Вызывает ClickAndDragBehavior->SetPendingDragPriority(FInputCapturePriority(DRAG_PRIORITY - FInputCapturePriority::BINDING_COMPLEXITY_PRIORITY_STEP))
5053   Иначе
5055     Вызывает ClickAndDragBehavior->SetPendingDragPriority(TOptional<FInputCapturePriority>())
5059 Возвращает RayHit
```

<a id="sym-1032999"></a>

## UEditorTRSGizmo::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5062 · function

```
void UEditorTRSGizmo::OnDragStart(const FInputDeviceRay & InDragPos)
```

AST · строки 5062–5075

```
5064 Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "[%lli] OnDragStart", GFrameCounter)
5066 Вызывает UpdateCursorRotation(InDragPos)
5068 Объявляет — const int32 HitPartIndex = static_cast<int32>(LastHitPart);
5069 Вызывает check(HitPartIndex < OnClickDragFunctions.Num())
5071 Если (OnDragStartFunctions[HitPartIndex])
5073   Вызывает Invoke(OnDragStartFunctions[HitPartIndex], this, InDragPos)
```

<a id="sym-1033000"></a>

## UEditorTRSGizmo::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5077 · function

```
void UEditorTRSGizmo::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

AST · строки 5077–5119

```
5080 Если (CameraFollowsMovement() || IsRotationPrecisionMode())
5082   Вызывает RestoreCursorPosition()
5085 Объявляет — const int HitPartIndex = static_cast<int>(LastHitPart);
5086 Вызывает check(HitPartIndex < OnClickReleaseFunctions.Num())
5088 Если (OnClickReleaseFunctions[HitPartIndex])
5090   Вызывает Invoke(OnClickReleaseFunctions[HitPartIndex], this, InReleasePos)
5093 Вызывает EndTransformEditSequence()
5095 Записывает в bIndirectManipulation значение false
5096 Записывает в bInInteraction значение false
5097 Записывает в bOnlyUpdatePivot значение false
5099 Вызывает UpdateCursor(EGizmoElementInteractionState::Interacting, LastHitPart, true)
5101 Если (HitTarget && LastHitPart != ETransformGizmoPartIdentifier::Default)
5103   Вызывает ResetSelectedStates(CurrentMode)
5105   Вызывает UpdateSelectedState(true, LastHitPart)
5106   Вызывает UpdateInteractingState(false, LastHitPart)
5108   Вызывает UpdateSelectedState(true, GetCurrentModeLastHitPart(), true)
5111 Вызывает PendingDragFunction.Reset()
5112 Вызывает EndDeltas()
5114 Если (OnPostInteractionDelegate.IsBound())
5116   Объявляет — FGizmoInteractionDescription Desc({.Ray=InReleasePos, .bIndirect=bIndirectManipulation});
5117   Вызывает OnPostInteractionDelegate.Broadcast(Desc)
```

