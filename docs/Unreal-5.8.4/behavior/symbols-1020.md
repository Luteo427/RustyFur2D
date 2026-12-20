# Записи 1019001–1020000

[По модулям](README.md) · [Предыдущий том](symbols-1019.md) · [Следующий том](symbols-1021.md)

<a id="sym-1019001"></a>

## IContentBrowserViewExtender::GetViewDisplayName

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 61 · prototype

```
FText IContentBrowserViewExtender::GetViewDisplayName()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019002"></a>

## IContentBrowserViewExtender::GetViewTooltipText

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 64 · prototype

```
FText IContentBrowserViewExtender::GetViewTooltipText()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019003"></a>

## FFrontendFilterCategory::FFrontendFilterCategory

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 16 · function

```
FFrontendFilterCategory::FFrontendFilterCategory(const FText & InTitle,const FText & InTooltip)
```

AST · строки 16–16

```
16 Инициализирует — : FFilterCategory(InTitle,InTooltip)
16 Пустое тело функции.
```

<a id="sym-1019004"></a>

## FFrontendFilter::FFrontendFilter

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 22 · function

```
FFrontendFilter::FFrontendFilter(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 22–22

```
22 Инициализирует — : FFilterBase<FAssetFilterType>(MoveTemp(InCategory))
22 Пустое тело функции.
```

<a id="sym-1019005"></a>

## FFrontendFilter::SetCurrentFilter

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 25 · function

```
void FFrontendFilter::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1019006"></a>

## FFrontendFilter::GetAsCustomTextFilter

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 28 · function

```
TOptional<FText> FFrontendFilter::GetAsCustomTextFilter()
```

AST · строки 28–28

```
28 Возвращает TOptional<FText>()
```

<a id="sym-1019007"></a>

## FFrontendFilter::GetColor

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 33 · function

```
FLinearColor FFrontendFilter::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 0.6f, 0.6f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FLinearColor(0.6f, 0.6f, 0.6f, 1)
```

<a id="sym-1019008"></a>

## FFrontendFilter::GetIconName

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 36 · function

```
FName FFrontendFilter::GetIconName() const
```

AST · строки 36–36

```
36 Возвращает NAME_None
```

<a id="sym-1019009"></a>

## FFrontendFilter::IsInverseFilter

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 39 · function

```
bool FFrontendFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1019010"></a>

## FFrontendFilter::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 42 · function

```
void FFrontendFilter::ActiveStateChanged(bool bActive)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1019011"></a>

## FFrontendFilter::ModifyContextMenu

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 45 · function

```
void FFrontendFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1019012"></a>

## FFrontendFilter::SaveSettings

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 48 · function

```
void FFrontendFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1019013"></a>

## FFrontendFilter::LoadSettings

Source/Editor/ContentBrowser/Public/FrontendFilterBase.h, строка 51 · function

```
void FFrontendFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1019014"></a>

## FFrontendFilter_Text::FFrontendFilter_Text

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 45 · prototype

```
UE_API FFrontendFilter_Text::FFrontendFilter_Text()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016422)

<a id="sym-1019015"></a>

## FFrontendFilter_Text::~FFrontendFilter_Text

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 46 · prototype

```
UE_API FFrontendFilter_Text::~FFrontendFilter_Text()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016423)

<a id="sym-1019016"></a>

## FFrontendFilter_Text::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 49 · function

```
FString FFrontendFilter_Text::GetName() const
```

Возвращает результат TEXT с аргументами "TextFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("TextFilter")
```

<a id="sym-1019017"></a>

## FFrontendFilter_Text::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 50 · function

```
FText FFrontendFilter_Text::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_Text", "Text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает LOCTEXT("FrontendFilter_Text", "Text")
```

<a id="sym-1019018"></a>

## FFrontendFilter_Text::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 51 · function

```
FText FFrontendFilter_Text::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_TextTooltip", "Show only assets that match the input text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает LOCTEXT("FrontendFilter_TextTooltip", "Show only assets that match the input text")
```

<a id="sym-1019019"></a>

## FFrontendFilter_Text::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 54 · prototype

```
UE_API bool FFrontendFilter_Text::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016424)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019020"></a>

## FFrontendFilter_Text::GetRawFilterText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 58 · prototype

```
UE_API FText FFrontendFilter_Text::GetRawFilterText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016425)

Комментарий исходника

```
Returns the unsanitized and unsplit filter terms
```

<a id="sym-1019021"></a>

## FFrontendFilter_Text::SetRawFilterText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 61 · prototype

```
UE_API void FFrontendFilter_Text::SetRawFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016426)

Комментарий исходника

```
Set the Text to be used as the Filter's restrictions
```

<a id="sym-1019022"></a>

## FFrontendFilter_Text::GetFilterErrorText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 64 · prototype

```
UE_API FText FFrontendFilter_Text::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016427)

Комментарий исходника

```
Get the last error returned from lexing or compiling the current filter text
```

<a id="sym-1019023"></a>

## FFrontendFilter_Text::SetIncludeClassName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 67 · prototype

```
UE_API void FFrontendFilter_Text::SetIncludeClassName(const bool InIncludeClassName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016428)

Комментарий исходника

```
If bIncludeClassName is true, the text filter will include an asset's class name in the search
```

<a id="sym-1019024"></a>

## FFrontendFilter_Text::SetIncludeAssetPath

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 70 · prototype

```
UE_API void FFrontendFilter_Text::SetIncludeAssetPath(const bool InIncludeAssetPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016429)

Комментарий исходника

```
If bIncludeAssetPath is true, the text filter will match against full Asset path
```

<a id="sym-1019025"></a>

## FFrontendFilter_Text::GetIncludeAssetPath

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 72 · prototype

```
UE_API bool FFrontendFilter_Text::GetIncludeAssetPath() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016430)

<a id="sym-1019026"></a>

## FFrontendFilter_Text::SetIncludeCollectionNames

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 75 · prototype

```
UE_API void FFrontendFilter_Text::SetIncludeCollectionNames(const bool InIncludeCollectionNames)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016431)

Комментарий исходника

```
If bIncludeCollectionNames is true, the text filter will match against collection names as well
```

<a id="sym-1019027"></a>

## FFrontendFilter_Text::GetIncludeCollectionNames

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 77 · prototype

```
UE_API bool FFrontendFilter_Text::GetIncludeCollectionNames() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016432)

<a id="sym-1019028"></a>

## FFrontendFilter_Text::HandleCollectionContainerCreated

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 80 · prototype

```
UE_API void FFrontendFilter_Text::HandleCollectionContainerCreated(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016433)

Комментарий исходника

```
Handles an on collection container created event
```

<a id="sym-1019029"></a>

## FFrontendFilter_Text::HandleCollectionContainerDestroyed

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 83 · prototype

```
UE_API void FFrontendFilter_Text::HandleCollectionContainerDestroyed(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016434)

Комментарий исходника

```
Handles an on collection container destroyed event
```

<a id="sym-1019030"></a>

## FFrontendFilter_Text::HandleIsHiddenChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 86 · prototype

```
UE_API void FFrontendFilter_Text::HandleIsHiddenChanged(ICollectionContainer & CollectionContainer,bool bIsHidden)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016436)

Комментарий исходника

```
Handles an on collection container is hidden changed event
```

<a id="sym-1019031"></a>

## FFrontendFilter_Text::HandleCollectionCreated

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 89 · prototype

```
UE_API void FFrontendFilter_Text::HandleCollectionCreated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016438)

Комментарий исходника

```
Handles an on collection created event
```

<a id="sym-1019032"></a>

## FFrontendFilter_Text::HandleCollectionDestroyed

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 92 · prototype

```
UE_API void FFrontendFilter_Text::HandleCollectionDestroyed(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016439)

Комментарий исходника

```
Handles an on collection destroyed event
```

<a id="sym-1019033"></a>

## FFrontendFilter_Text::HandleCollectionRenamed

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 95 · prototype

```
UE_API void FFrontendFilter_Text::HandleCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016441)

Комментарий исходника

```
Handles an on collection renamed event
```

<a id="sym-1019034"></a>

## FFrontendFilter_Text::HandleCollectionUpdated

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 98 · prototype

```
UE_API void FFrontendFilter_Text::HandleCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016442)

Комментарий исходника

```
Handles an on collection updated event
```

<a id="sym-1019035"></a>

## FFrontendFilter_Text::RebuildReferencedDynamicCollections

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 101 · prototype

```
UE_API void FFrontendFilter_Text::RebuildReferencedDynamicCollections()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016443)

Комментарий исходника

```
Rebuild the array of dynamic collections that are being referenced by the current query
```

<a id="sym-1019036"></a>

## FFrontendFilter_CheckedOut::FFrontendFilter_CheckedOut

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 134 · prototype

```
UE_API FFrontendFilter_CheckedOut::FFrontendFilter_CheckedOut(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016444)

<a id="sym-1019037"></a>

## FFrontendFilter_CheckedOut::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 137 · function

```
FString FFrontendFilter_CheckedOut::GetName() const
```

Возвращает результат TEXT с аргументами "CheckedOut". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает TEXT("CheckedOut")
```

<a id="sym-1019038"></a>

## FFrontendFilter_CheckedOut::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 138 · function

```
FText FFrontendFilter_CheckedOut::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_CheckedOut", "Checked Out". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает LOCTEXT("FrontendFilter_CheckedOut", "Checked Out")
```

<a id="sym-1019039"></a>

## FFrontendFilter_CheckedOut::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 139 · function

```
FText FFrontendFilter_CheckedOut::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_CheckedOutTooltip", "Show only assets that you have checked out or pending for add.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает LOCTEXT("FrontendFilter_CheckedOutTooltip", "Show only assets that you have checked out or pending for add.")
```

<a id="sym-1019040"></a>

## FFrontendFilter_CheckedOut::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 140 · prototype

```
UE_API void FFrontendFilter_CheckedOut::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016445)

<a id="sym-1019041"></a>

## FFrontendFilter_CheckedOut::SetCurrentFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 141 · prototype

```
UE_API void FFrontendFilter_CheckedOut::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016446)

<a id="sym-1019042"></a>

## FFrontendFilter_CheckedOut::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 144 · prototype

```
UE_API bool FFrontendFilter_CheckedOut::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016447)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019043"></a>

## FFrontendFilter_CheckedOut::RequestStatus

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 149 · prototype

```
UE_API void FFrontendFilter_CheckedOut::RequestStatus()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016448)

Комментарий исходника

```
Request the source control status for this filter
```

<a id="sym-1019044"></a>

## FFrontendFilter_CheckedOut::SourceControlOperationComplete

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 152 · prototype

```
UE_API void FFrontendFilter_CheckedOut::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016449)

Комментарий исходника

```
Callback when source control operation has completed
```

<a id="sym-1019045"></a>

## FFrontendFilter_NotSourceControlled::FFrontendFilter_NotSourceControlled

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 161 · prototype

```
UE_API FFrontendFilter_NotSourceControlled::FFrontendFilter_NotSourceControlled(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016450)

<a id="sym-1019046"></a>

## FFrontendFilter_NotSourceControlled::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 164 · function

```
FString FFrontendFilter_NotSourceControlled::GetName() const
```

Возвращает результат TEXT с аргументами "NotSourceControlled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает TEXT("NotSourceControlled")
```

<a id="sym-1019047"></a>

## FFrontendFilter_NotSourceControlled::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 165 · function

```
FText FFrontendFilter_NotSourceControlled::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_NotSourceControlled", "Not Revision Controlled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает LOCTEXT("FrontendFilter_NotSourceControlled", "Not Revision Controlled")
```

<a id="sym-1019048"></a>

## FFrontendFilter_NotSourceControlled::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 166 · function

```
FText FFrontendFilter_NotSourceControlled::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_NotSourceControlledTooltip", "Show only assets that are not tracked by revision control.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает LOCTEXT("FrontendFilter_NotSourceControlledTooltip", "Show only assets that are not tracked by revision control.")
```

<a id="sym-1019049"></a>

## FFrontendFilter_NotSourceControlled::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 167 · prototype

```
UE_API void FFrontendFilter_NotSourceControlled::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016451)

<a id="sym-1019050"></a>

## FFrontendFilter_NotSourceControlled::SetCurrentFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 168 · prototype

```
UE_API void FFrontendFilter_NotSourceControlled::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016452)

<a id="sym-1019051"></a>

## FFrontendFilter_NotSourceControlled::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 171 · prototype

```
UE_API bool FFrontendFilter_NotSourceControlled::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016453)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019052"></a>

## FFrontendFilter_NotSourceControlled::RequestStatus

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 176 · prototype

```
UE_API void FFrontendFilter_NotSourceControlled::RequestStatus()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016454)

Комментарий исходника

```
Request the source control status for this filter
```

<a id="sym-1019053"></a>

## FFrontendFilter_NotSourceControlled::SourceControlOperationComplete

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 179 · prototype

```
UE_API void FFrontendFilter_NotSourceControlled::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016455)

Комментарий исходника

```
Callback when source control operation has completed
```

<a id="sym-1019054"></a>

## FFrontendFilter_Modified::FFrontendFilter_Modified

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 190 · prototype

```
UE_API FFrontendFilter_Modified::FFrontendFilter_Modified(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016456)

<a id="sym-1019055"></a>

## FFrontendFilter_Modified::~FFrontendFilter_Modified

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 191 · prototype

```
UE_API FFrontendFilter_Modified::~FFrontendFilter_Modified()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016457)

<a id="sym-1019056"></a>

## FFrontendFilter_Modified::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 194 · function

```
FString FFrontendFilter_Modified::GetName() const
```

Возвращает результат TEXT с аргументами "Modified". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает TEXT("Modified")
```

<a id="sym-1019057"></a>

## FFrontendFilter_Modified::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 195 · function

```
FText FFrontendFilter_Modified::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_Modified", "Modified". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает LOCTEXT("FrontendFilter_Modified", "Modified")
```

<a id="sym-1019058"></a>

## FFrontendFilter_Modified::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 196 · function

```
FText FFrontendFilter_Modified::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ModifiedTooltip", "Show only assets that have been modified and not yet saved.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает LOCTEXT("FrontendFilter_ModifiedTooltip", "Show only assets that have been modified and not yet saved.")
```

<a id="sym-1019059"></a>

## FFrontendFilter_Modified::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 197 · prototype

```
UE_API void FFrontendFilter_Modified::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016458)

<a id="sym-1019060"></a>

## FFrontendFilter_Modified::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 200 · prototype

```
UE_API bool FFrontendFilter_Modified::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016459)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019061"></a>

## FFrontendFilter_Modified::OnPackageDirtyStateUpdated

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 205 · prototype

```
UE_API void FFrontendFilter_Modified::OnPackageDirtyStateUpdated(UPackage * Package)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016460)

Комментарий исходника

```
Handler for when a package's dirty state has changed
```

<a id="sym-1019062"></a>

## FFrontendFilter_ReplicatedBlueprint::FFrontendFilter_ReplicatedBlueprint

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 214 · function

```
FFrontendFilter_ReplicatedBlueprint::FFrontendFilter_ReplicatedBlueprint(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 214–214

```
214 Инициализирует — : FFrontendFilter(InCategory)
214 Пустое тело функции.
```

<a id="sym-1019063"></a>

## FFrontendFilter_ReplicatedBlueprint::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 217 · function

```
FString FFrontendFilter_ReplicatedBlueprint::GetName() const
```

Возвращает результат TEXT с аргументами "ReplicatedBlueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает TEXT("ReplicatedBlueprint")
```

<a id="sym-1019064"></a>

## FFrontendFilter_ReplicatedBlueprint::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 218 · function

```
FText FFrontendFilter_ReplicatedBlueprint::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_ReplicatedBlueprint", "Replicated Blueprints". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает LOCTEXT("FFrontendFilter_ReplicatedBlueprint", "Replicated Blueprints")
```

<a id="sym-1019065"></a>

## FFrontendFilter_ReplicatedBlueprint::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 219 · function

```
FText FFrontendFilter_ReplicatedBlueprint::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_ReplicatedBlueprintToolTip", "Show only blueprints with replicated properties.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает LOCTEXT("FFrontendFilter_ReplicatedBlueprintToolTip", "Show only blueprints with replicated properties.")
```

<a id="sym-1019066"></a>

## FFrontendFilter_ReplicatedBlueprint::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 222 · prototype

```
UE_API bool FFrontendFilter_ReplicatedBlueprint::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016461)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019067"></a>

## FFrontendFilter_ArbitraryComparisonOperation::FFrontendFilter_ArbitraryComparisonOperation

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 229 · prototype

```
UE_API FFrontendFilter_ArbitraryComparisonOperation::FFrontendFilter_ArbitraryComparisonOperation(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016462)

<a id="sym-1019068"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 232 · prototype

```
UE_API FString FFrontendFilter_ArbitraryComparisonOperation::GetName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016463)

Комментарий исходника

```
FFrontendFilter implementation
```

<a id="sym-1019069"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 233 · prototype

```
UE_API FText FFrontendFilter_ArbitraryComparisonOperation::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016464)

<a id="sym-1019070"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 234 · prototype

```
UE_API FText FFrontendFilter_ArbitraryComparisonOperation::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016465)

<a id="sym-1019071"></a>

## FFrontendFilter_ArbitraryComparisonOperation::ModifyContextMenu

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 235 · prototype

```
UE_API void FFrontendFilter_ArbitraryComparisonOperation::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016467)

<a id="sym-1019072"></a>

## FFrontendFilter_ArbitraryComparisonOperation::SaveSettings

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 236 · prototype

```
UE_API void FFrontendFilter_ArbitraryComparisonOperation::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016468)

<a id="sym-1019073"></a>

## FFrontendFilter_ArbitraryComparisonOperation::LoadSettings

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 237 · prototype

```
UE_API void FFrontendFilter_ArbitraryComparisonOperation::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016469)

<a id="sym-1019074"></a>

## FFrontendFilter_ArbitraryComparisonOperation::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 240 · prototype

```
UE_API bool FFrontendFilter_ArbitraryComparisonOperation::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016466)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019075"></a>

## FFrontendFilter_ArbitraryComparisonOperation::ConvertOperationToString

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 243 · prototype

```
UE_API FString FFrontendFilter_ArbitraryComparisonOperation::ConvertOperationToString(ETextFilterComparisonOperation Op)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016476)

<a id="sym-1019076"></a>

## FFrontendFilter_ArbitraryComparisonOperation::SetComparisonOperation

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 245 · prototype

```
UE_API void FFrontendFilter_ArbitraryComparisonOperation::SetComparisonOperation(ETextFilterComparisonOperation NewOp)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016470)

<a id="sym-1019077"></a>

## FFrontendFilter_ArbitraryComparisonOperation::IsComparisonOperationEqualTo

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 246 · prototype

```
UE_API bool FFrontendFilter_ArbitraryComparisonOperation::IsComparisonOperationEqualTo(ETextFilterComparisonOperation TestOp) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016471)

<a id="sym-1019078"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetKeyValueAsText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 248 · prototype

```
UE_API FText FFrontendFilter_ArbitraryComparisonOperation::GetKeyValueAsText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016472)

<a id="sym-1019079"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetTargetValueAsText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 249 · prototype

```
UE_API FText FFrontendFilter_ArbitraryComparisonOperation::GetTargetValueAsText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016473)

<a id="sym-1019080"></a>

## FFrontendFilter_ArbitraryComparisonOperation::OnKeyValueTextCommitted

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 250 · prototype

```
UE_API void FFrontendFilter_ArbitraryComparisonOperation::OnKeyValueTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016474)

<a id="sym-1019081"></a>

## FFrontendFilter_ArbitraryComparisonOperation::OnTargetValueTextCommitted

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 251 · prototype

```
UE_API void FFrontendFilter_ArbitraryComparisonOperation::OnTargetValueTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016475)

<a id="sym-1019082"></a>

## FFrontendFilter_ShowOtherDevelopers::FFrontendFilter_ShowOtherDevelopers

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 265 · prototype

```
FFrontendFilter_ShowOtherDevelopers::FFrontendFilter_ShowOtherDevelopers(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016477)

Комментарий исходника

```
Constructor
```

<a id="sym-1019083"></a>

## FFrontendFilter_ShowOtherDevelopers::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 268 · function

```
FString FFrontendFilter_ShowOtherDevelopers::GetName() const
```

Возвращает результат TEXT с аргументами "ShowOtherDevelopers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает TEXT("ShowOtherDevelopers")
```

<a id="sym-1019084"></a>

## FFrontendFilter_ShowOtherDevelopers::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 269 · function

```
FText FFrontendFilter_ShowOtherDevelopers::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ShowOtherDevelopers", "Other Developers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает LOCTEXT("FrontendFilter_ShowOtherDevelopers", "Other Developers")
```

<a id="sym-1019085"></a>

## FFrontendFilter_ShowOtherDevelopers::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 270 · function

```
FText FFrontendFilter_ShowOtherDevelopers::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ShowOtherDevelopersTooltip", "Allow display of assets in developer folders that aren't yours.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает LOCTEXT("FrontendFilter_ShowOtherDevelopersTooltip", "Allow display of assets in developer folders that aren't yours.")
```

<a id="sym-1019086"></a>

## FFrontendFilter_ShowOtherDevelopers::IsInverseFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 271 · function

```
bool FFrontendFilter_ShowOtherDevelopers::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–271

```
271 Возвращает true
```

<a id="sym-1019087"></a>

## FFrontendFilter_ShowOtherDevelopers::SetCurrentFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 272 · prototype

```
void FFrontendFilter_ShowOtherDevelopers::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016478)

<a id="sym-1019088"></a>

## FFrontendFilter_ShowOtherDevelopers::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 275 · prototype

```
bool FFrontendFilter_ShowOtherDevelopers::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016479)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019089"></a>

## FFrontendFilter_ShowOtherDevelopers::SetShowOtherDeveloperAssets

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 279 · prototype

```
void FFrontendFilter_ShowOtherDevelopers::SetShowOtherDeveloperAssets(bool bValue)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016480)

Комментарий исходника

```
Sets if we should filter out assets from other developers
```

<a id="sym-1019090"></a>

## FFrontendFilter_ShowOtherDevelopers::GetShowOtherDeveloperAssets

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 282 · prototype

```
bool FFrontendFilter_ShowOtherDevelopers::GetShowOtherDeveloperAssets() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016481)

Комментарий исходника

```
Gets if we should filter out assets from other developers
```

<a id="sym-1019091"></a>

## FFrontendFilter_ShowRedirectors::FFrontendFilter_ShowRedirectors

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 298 · prototype

```
FFrontendFilter_ShowRedirectors::FFrontendFilter_ShowRedirectors(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016482)

Комментарий исходника

```
Constructor
```

<a id="sym-1019092"></a>

## FFrontendFilter_ShowRedirectors::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 301 · function

```
FString FFrontendFilter_ShowRedirectors::GetName() const
```

Возвращает результат TEXT с аргументами "ShowRedirectors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает TEXT("ShowRedirectors")
```

<a id="sym-1019093"></a>

## FFrontendFilter_ShowRedirectors::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 302 · function

```
FText FFrontendFilter_ShowRedirectors::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ShowRedirectors", "Show Redirectors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает LOCTEXT("FrontendFilter_ShowRedirectors", "Show Redirectors")
```

<a id="sym-1019094"></a>

## FFrontendFilter_ShowRedirectors::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 303 · function

```
FText FFrontendFilter_ShowRedirectors::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ShowRedirectorsToolTip", "Allow display of Redirectors.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает LOCTEXT("FrontendFilter_ShowRedirectorsToolTip", "Allow display of Redirectors.")
```

<a id="sym-1019095"></a>

## FFrontendFilter_ShowRedirectors::IsInverseFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 304 · function

```
bool FFrontendFilter_ShowRedirectors::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 304–304

```
304 Возвращает true
```

<a id="sym-1019096"></a>

## FFrontendFilter_ShowRedirectors::SetCurrentFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 305 · prototype

```
void FFrontendFilter_ShowRedirectors::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016483)

<a id="sym-1019097"></a>

## FFrontendFilter_ShowRedirectors::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 308 · prototype

```
bool FFrontendFilter_ShowRedirectors::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016484)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019098"></a>

## FFrontendFilter_InUseByLoadedLevels::FFrontendFilter_InUseByLoadedLevels

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 320 · prototype

```
UE_API FFrontendFilter_InUseByLoadedLevels::FFrontendFilter_InUseByLoadedLevels(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016485)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1019099"></a>

## FFrontendFilter_InUseByLoadedLevels::~FFrontendFilter_InUseByLoadedLevels

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 321 · prototype

```
UE_API FFrontendFilter_InUseByLoadedLevels::~FFrontendFilter_InUseByLoadedLevels()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016486)

<a id="sym-1019100"></a>

## FFrontendFilter_InUseByLoadedLevels::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 324 · function

```
FString FFrontendFilter_InUseByLoadedLevels::GetName() const
```

Возвращает результат TEXT с аргументами "InUseByLoadedLevels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает TEXT("InUseByLoadedLevels")
```

<a id="sym-1019101"></a>

## FFrontendFilter_InUseByLoadedLevels::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 325 · function

```
FText FFrontendFilter_InUseByLoadedLevels::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_InUseByLoadedLevels", "In Use By Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает LOCTEXT("FrontendFilter_InUseByLoadedLevels", "In Use By Level")
```

<a id="sym-1019102"></a>

## FFrontendFilter_InUseByLoadedLevels::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 326 · function

```
FText FFrontendFilter_InUseByLoadedLevels::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_InUseByLoadedLevelsToolTip", "Show only assets that are currently in use by any loaded level.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает LOCTEXT("FrontendFilter_InUseByLoadedLevelsToolTip", "Show only assets that are currently in use by any loaded level.")
```

<a id="sym-1019103"></a>

## FFrontendFilter_InUseByLoadedLevels::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 327 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016487)

<a id="sym-1019104"></a>

## FFrontendFilter_InUseByLoadedLevels::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 330 · prototype

```
UE_API bool FFrontendFilter_InUseByLoadedLevels::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016494)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019105"></a>

## FFrontendFilter_InUseByLoadedLevels::OnEditorMapChange

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 333 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::OnEditorMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016495)

Комментарий исходника

```
Handler for when maps change in the editor
```

<a id="sym-1019106"></a>

## FFrontendFilter_InUseByLoadedLevels::OnAssetPostRename

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 336 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::OnAssetPostRename(const TArray<FAssetRenameData> & AssetsAndNames)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016493)

Комментарий исходника

```
Handler for when an asset is renamed
```

<a id="sym-1019107"></a>

## FFrontendFilter_InUseByLoadedLevels::OnAssetPostCompile

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 339 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016492)

Комментарий исходника

```
Handler for when assets are finished compiling
```

<a id="sym-1019108"></a>

## FFrontendFilter_InUseByLoadedLevels::Refresh

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 342 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::Refresh()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016491)

<a id="sym-1019109"></a>

## FFrontendFilter_InUseByLoadedLevels::RegisterDelayedRefresh

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 343 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::RegisterDelayedRefresh(float DelayInSeconds)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016488)

<a id="sym-1019110"></a>

## FFrontendFilter_InUseByLoadedLevels::UnregisterDelayedRefresh

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 344 · prototype

```
UE_API void FFrontendFilter_InUseByLoadedLevels::UnregisterDelayedRefresh()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016490)

<a id="sym-1019111"></a>

## FFrontendFilter_UsedInAnyLevel::FFrontendFilter_UsedInAnyLevel

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 355 · prototype

```
UE_API FFrontendFilter_UsedInAnyLevel::FFrontendFilter_UsedInAnyLevel(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016496)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1019112"></a>

## FFrontendFilter_UsedInAnyLevel::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 358 · function

```
FString FFrontendFilter_UsedInAnyLevel::GetName() const
```

Возвращает результат TEXT с аргументами "UsedInAnyLevel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает TEXT("UsedInAnyLevel")
```

<a id="sym-1019113"></a>

## FFrontendFilter_UsedInAnyLevel::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 359 · function

```
FText FFrontendFilter_UsedInAnyLevel::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_UsedInAnyLevel", "Used In Any Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает LOCTEXT("FFrontendFilter_UsedInAnyLevel", "Used In Any Level")
```

<a id="sym-1019114"></a>

## FFrontendFilter_UsedInAnyLevel::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 360 · function

```
FText FFrontendFilter_UsedInAnyLevel::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_UsedInAnyLevelTooltip", "Show only assets that are used in any level.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает LOCTEXT("FFrontendFilter_UsedInAnyLevelTooltip", "Show only assets that are used in any level.")
```

<a id="sym-1019115"></a>

## FFrontendFilter_UsedInAnyLevel::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 361 · prototype

```
UE_API void FFrontendFilter_UsedInAnyLevel::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016497)

<a id="sym-1019116"></a>

## FFrontendFilter_UsedInAnyLevel::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 364 · prototype

```
UE_API bool FFrontendFilter_UsedInAnyLevel::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016498)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019117"></a>

## FFrontendFilter_NotUsedInAnyLevel::FFrontendFilter_NotUsedInAnyLevel

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 376 · prototype

```
UE_API FFrontendFilter_NotUsedInAnyLevel::FFrontendFilter_NotUsedInAnyLevel(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016499)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1019118"></a>

## FFrontendFilter_NotUsedInAnyLevel::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 379 · function

```
FString FFrontendFilter_NotUsedInAnyLevel::GetName() const
```

Возвращает результат TEXT с аргументами "NotUsedInAnyLevel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает TEXT("NotUsedInAnyLevel")
```

<a id="sym-1019119"></a>

## FFrontendFilter_NotUsedInAnyLevel::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 380 · function

```
FText FFrontendFilter_NotUsedInAnyLevel::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_NotUsedInAnyLevel", "Not Used In Any Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает LOCTEXT("FFrontendFilter_NotUsedInAnyLevel", "Not Used In Any Level")
```

<a id="sym-1019120"></a>

## FFrontendFilter_NotUsedInAnyLevel::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 381 · function

```
FText FFrontendFilter_NotUsedInAnyLevel::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_NotUsedInAnyLevelTooltip", "Show only assets that are not used in any level.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает LOCTEXT("FFrontendFilter_NotUsedInAnyLevelTooltip", "Show only assets that are not used in any level.")
```

<a id="sym-1019121"></a>

## FFrontendFilter_NotUsedInAnyLevel::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 382 · prototype

```
UE_API void FFrontendFilter_NotUsedInAnyLevel::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016500)

<a id="sym-1019122"></a>

## FFrontendFilter_NotUsedInAnyLevel::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 385 · prototype

```
UE_API bool FFrontendFilter_NotUsedInAnyLevel::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016501)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019123"></a>

## FFrontendFilter_NotUsedInAnyAsset::FFrontendFilter_NotUsedInAnyAsset

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 397 · prototype

```
UE_API FFrontendFilter_NotUsedInAnyAsset::FFrontendFilter_NotUsedInAnyAsset(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016502)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1019124"></a>

## FFrontendFilter_NotUsedInAnyAsset::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 400 · function

```
FString FFrontendFilter_NotUsedInAnyAsset::GetName() const
```

Возвращает результат TEXT с аргументами "NotUsedInAnyAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–400

```
400 Возвращает TEXT("NotUsedInAnyAsset")
```

<a id="sym-1019125"></a>

## FFrontendFilter_NotUsedInAnyAsset::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 401 · function

```
FText FFrontendFilter_NotUsedInAnyAsset::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_NotUsedInAnyAsset", "Not Used In Any Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает LOCTEXT("FFrontendFilter_NotUsedInAnyAsset", "Not Used In Any Asset")
```

<a id="sym-1019126"></a>

## FFrontendFilter_NotUsedInAnyAsset::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 402 · function

```
FText FFrontendFilter_NotUsedInAnyAsset::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_NotUsedInAnyAssetTooltip", "Show only the assets that aren't used by another asset.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает LOCTEXT("FFrontendFilter_NotUsedInAnyAssetTooltip", "Show only the assets that aren't used by another asset.")
```

<a id="sym-1019127"></a>

## FFrontendFilter_NotUsedInAnyAsset::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 405 · prototype

```
UE_API bool FFrontendFilter_NotUsedInAnyAsset::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016503)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019128"></a>

## FFrontendFilter_Recent::FFrontendFilter_Recent

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 415 · prototype

```
UE_API FFrontendFilter_Recent::FFrontendFilter_Recent(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016504)

<a id="sym-1019129"></a>

## FFrontendFilter_Recent::~FFrontendFilter_Recent

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 416 · prototype

```
UE_API FFrontendFilter_Recent::~FFrontendFilter_Recent()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016505)

<a id="sym-1019130"></a>

## FFrontendFilter_Recent::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 419 · function

```
FString FFrontendFilter_Recent::GetName() const
```

Возвращает результат TEXT с аргументами "RecentlyOpened". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–419

```
419 Возвращает TEXT("RecentlyOpened")
```

<a id="sym-1019131"></a>

## FFrontendFilter_Recent::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 420 · function

```
FText FFrontendFilter_Recent::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_Recent", "Recently Opened". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает LOCTEXT("FrontendFilter_Recent", "Recently Opened")
```

<a id="sym-1019132"></a>

## FFrontendFilter_Recent::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 421 · function

```
FText FFrontendFilter_Recent::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_RecentTooltip", "Show only recently opened assets.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает LOCTEXT("FrontendFilter_RecentTooltip", "Show only recently opened assets.")
```

<a id="sym-1019133"></a>

## FFrontendFilter_Recent::ActiveStateChanged

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 422 · prototype

```
UE_API void FFrontendFilter_Recent::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016506)

<a id="sym-1019134"></a>

## FFrontendFilter_Recent::SetCurrentFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 423 · prototype

```
UE_API void FFrontendFilter_Recent::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016508)

<a id="sym-1019135"></a>

## FFrontendFilter_Recent::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 426 · prototype

```
UE_API bool FFrontendFilter_Recent::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016507)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019136"></a>

## FFrontendFilter_Recent::ResetFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 428 · prototype

```
UE_API void FFrontendFilter_Recent::ResetFilter(FName InName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016510)

<a id="sym-1019137"></a>

## FFrontendFilter_Recent::RefreshRecentPackagePaths

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 431 · prototype

```
UE_API void FFrontendFilter_Recent::RefreshRecentPackagePaths()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016509)

<a id="sym-1019138"></a>

## FFrontendFilter_Writable::FFrontendFilter_Writable

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 441 · prototype

```
UE_API FFrontendFilter_Writable::FFrontendFilter_Writable(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016511)

<a id="sym-1019139"></a>

## FFrontendFilter_Writable::~FFrontendFilter_Writable

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 442 · prototype

```
UE_API FFrontendFilter_Writable::~FFrontendFilter_Writable()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016512)

<a id="sym-1019140"></a>

## FFrontendFilter_Writable::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 445 · function

```
FString FFrontendFilter_Writable::GetName() const
```

Возвращает результат TEXT с аргументами "Writable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает TEXT("Writable")
```

<a id="sym-1019141"></a>

## FFrontendFilter_Writable::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 446 · function

```
FText FFrontendFilter_Writable::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_Writable", "Writable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает LOCTEXT("FrontendFilter_Writable", "Writable")
```

<a id="sym-1019142"></a>

## FFrontendFilter_Writable::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 447 · function

```
FText FFrontendFilter_Writable::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_WritableTooltip", "Show only assets that are not read only.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает LOCTEXT("FrontendFilter_WritableTooltip", "Show only assets that are not read only.")
```

<a id="sym-1019143"></a>

## FFrontendFilter_Writable::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 450 · prototype

```
UE_API bool FFrontendFilter_Writable::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016513)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019144"></a>

## FFrontendFilter_VirtualizedData::FFrontendFilter_VirtualizedData

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 459 · prototype

```
UE_API FFrontendFilter_VirtualizedData::FFrontendFilter_VirtualizedData(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016514)

<a id="sym-1019145"></a>

## FFrontendFilter_VirtualizedData::~FFrontendFilter_VirtualizedData

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 460 · prototype

```
FFrontendFilter_VirtualizedData::~FFrontendFilter_VirtualizedData()
```

Явное объявление · строки 460–460

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019146"></a>

## FFrontendFilter_VirtualizedData::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 464 · function

```
FString FFrontendFilter_VirtualizedData::GetName() const
```

Возвращает результат TEXT с аргументами "VirtualizedData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает TEXT("VirtualizedData")
```

<a id="sym-1019147"></a>

## FFrontendFilter_VirtualizedData::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 465 · function

```
FText FFrontendFilter_VirtualizedData::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_VirtualizedData", "Virtualized Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает LOCTEXT("FrontendFilter_VirtualizedData", "Virtualized Data")
```

<a id="sym-1019148"></a>

## FFrontendFilter_VirtualizedData::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 466 · function

```
FText FFrontendFilter_VirtualizedData::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_VirtualizedDataTooltip", "Show only package that contain virtualized data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает LOCTEXT("FrontendFilter_VirtualizedDataTooltip", "Show only package that contain virtualized data.")
```

<a id="sym-1019149"></a>

## FFrontendFilter_VirtualizedData::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 469 · prototype

```
UE_API bool FFrontendFilter_VirtualizedData::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016515)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019150"></a>

## FFrontendFilter_Unsupported::FFrontendFilter_Unsupported

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 476 · prototype

```
UE_API FFrontendFilter_Unsupported::FFrontendFilter_Unsupported(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016516)

<a id="sym-1019151"></a>

## FFrontendFilter_Unsupported::~FFrontendFilter_Unsupported

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 477 · prototype

```
FFrontendFilter_Unsupported::~FFrontendFilter_Unsupported()
```

Явное объявление · строки 477–477

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019152"></a>

## FFrontendFilter_Unsupported::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 480 · function

```
FString FFrontendFilter_Unsupported::GetName() const
```

Возвращает результат TEXT с аргументами "Unsupported". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает TEXT("Unsupported")
```

<a id="sym-1019153"></a>

## FFrontendFilter_Unsupported::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 481 · function

```
FText FFrontendFilter_Unsupported::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_Unsupported", "Unsupported". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает LOCTEXT("FrontendFilter_Unsupported", "Unsupported")
```

<a id="sym-1019154"></a>

## FFrontendFilter_Unsupported::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 482 · function

```
FText FFrontendFilter_Unsupported::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_UnsupportedTooltip", "Show only assets that are not supported by this project.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает LOCTEXT("FrontendFilter_UnsupportedTooltip", "Show only assets that are not supported by this project.")
```

<a id="sym-1019155"></a>

## FFrontendFilter_Unsupported::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 485 · prototype

```
UE_API bool FFrontendFilter_Unsupported::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016517)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019156"></a>

## FFrontendFilter_Favorites::FFrontendFilter_Favorites

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 492 · prototype

```
UE_API FFrontendFilter_Favorites::FFrontendFilter_Favorites(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016518)

<a id="sym-1019157"></a>

## FFrontendFilter_Favorites::~FFrontendFilter_Favorites

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 493 · prototype

```
FFrontendFilter_Favorites::~FFrontendFilter_Favorites()
```

Явное объявление · строки 493–493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019158"></a>

## FFrontendFilter_Favorites::GetName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 496 · function

```
FString FFrontendFilter_Favorites::GetName() const
```

AST · строки 496–496

```
496 Возвращает "Favorites"
```

<a id="sym-1019159"></a>

## FFrontendFilter_Favorites::GetDisplayName

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 497 · function

```
FText FFrontendFilter_Favorites::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_Favorite", "Favorites". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–497

```
497 Возвращает LOCTEXT("FrontendFilter_Favorite", "Favorites")
```

<a id="sym-1019160"></a>

## FFrontendFilter_Favorites::GetToolTipText

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 498 · function

```
FText FFrontendFilter_Favorites::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_FavoriteTooltip", "Filter by favorite assets.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает LOCTEXT("FrontendFilter_FavoriteTooltip", "Filter by favorite assets.")
```

<a id="sym-1019161"></a>

## FFrontendFilter_Favorites::GetColor

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 499 · function

```
FLinearColor FFrontendFilter_Favorites::GetColor() const
```

Возвращает результат FStyleColors::AccentYellow.GetSpecifiedColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает FStyleColors::AccentYellow.GetSpecifiedColor()
```

<a id="sym-1019162"></a>

## FFrontendFilter_Favorites::PassesFilter

Source/Editor/ContentBrowser/Public/FrontendFilters.h, строка 502 · prototype

```
UE_API bool FFrontendFilter_Favorites::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016519)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1019163"></a>

## FSelectionData::Num

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 23 · function

```
int32 FSelectionData::Num() const
```

Возвращает результат SelectedVirtualPaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SelectedVirtualPaths.Num()
```

<a id="sym-1019164"></a>

## FSelectionData::Reset

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 28 · function

```
void FSelectionData::Reset()
```

Передаёт управление SelectedVirtualPaths.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает SelectedVirtualPaths.Reset()
```

<a id="sym-1019165"></a>

## FSelectionData::Empty

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 33 · function

```
void FSelectionData::Empty()
```

Передаёт управление SelectedVirtualPaths.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает SelectedVirtualPaths.Empty()
```

<a id="sym-1019166"></a>

## FSelectionData::AddMissingVirtualPaths

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 38 · function

```
void FSelectionData::AddMissingVirtualPaths(const FSelectionData & SelectionData)
```

AST · строки 38–44

```
40 Перебор — for (const FName& SelectedVirtualPath : SelectionData.SelectedVirtualPaths)
42   Вызывает SelectedVirtualPaths.Add(SelectedVirtualPath)
```

<a id="sym-1019167"></a>

## FHistoryData::FHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 50 · prototype

```
FHistoryData::FHistoryData()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019168"></a>

## FHistoryData::FHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 54 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FHistoryData::FHistoryData(const FHistoryData &)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019169"></a>

## FHistoryData::FHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 55 · prototype

```
FHistoryData::FHistoryData(FHistoryData &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019170"></a>

## FHistoryData::operator =

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 57 · prototype

```
FHistoryData & FHistoryData::operator =(const FHistoryData &)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019171"></a>

## FHistoryData::operator =

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 58 · prototype

```
FHistoryData & FHistoryData::operator =(FHistoryData &&)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019172"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 76 · prototype

```
DECLARE_DELEGATE_OneParam(FOnApplyHistoryData,const FHistoryData &)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApplyHistoryData,const FHistoryData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1019173"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 79 · prototype

```
DECLARE_DELEGATE_OneParam(FOnUpdateHistoryData,FHistoryData &)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateHistoryData,FHistoryData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1019174"></a>

## FHistoryManager::FHistoryManager

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 86 · prototype

```
FHistoryManager::FHistoryManager()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016520)

Комментарий исходника

```
Constructor
```

<a id="sym-1019175"></a>

## FHistoryManager::SetOnApplyHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 89 · prototype

```
void FHistoryManager::SetOnApplyHistoryData(const FOnApplyHistoryData & InOnApplyHistoryData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016521)

Комментарий исходника

```
Set the delegate for applying history data
```

<a id="sym-1019176"></a>

## FHistoryManager::SetOnUpdateHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 92 · prototype

```
void FHistoryManager::SetOnUpdateHistoryData(const FOnUpdateHistoryData & InOnUpdateHistoryData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016522)

Комментарий исходника

```
Set the delegate for updating history data
```

<a id="sym-1019177"></a>

## FHistoryManager::GoBack

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 95 · prototype

```
bool FHistoryManager::GoBack()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016523)

Комментарий исходника

```
Goes back one history snapshot and returns the history data at that snapshot
```

<a id="sym-1019178"></a>

## FHistoryManager::GoForward

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 98 · prototype

```
bool FHistoryManager::GoForward()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016524)

Комментарий исходника

```
Goes forward one history snapshot and returns the history data at that snapshot
```

<a id="sym-1019179"></a>

## FHistoryManager::AddHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 101 · prototype

```
void FHistoryManager::AddHistoryData()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016525)

Комментарий исходника

```
Stores new history data.  Called when creating a history snapshot
```

<a id="sym-1019180"></a>

## FHistoryManager::UpdateHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 104 · prototype

```
void FHistoryManager::UpdateHistoryData()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016526)

Комментарий исходника

```
Triggers an update for the current history data. This is typically done right before changing the history.
```

<a id="sym-1019181"></a>

## FHistoryManager::CanGoForward

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 107 · prototype

```
bool FHistoryManager::CanGoForward() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016527)

Комментарий исходника

```
Determines if a user can go forward in history
```

<a id="sym-1019182"></a>

## FHistoryManager::CanGoBack

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 110 · prototype

```
bool FHistoryManager::CanGoBack() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016528)

Комментарий исходника

```
Determines if a user can go back in history
```

<a id="sym-1019183"></a>

## FHistoryManager::GetBackDesc

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 113 · prototype

```
FText FHistoryManager::GetBackDesc() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016529)

Комментарий исходника

```
Gets the description of the previous history entry
```

<a id="sym-1019184"></a>

## FHistoryManager::GetForwardDesc

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 116 · prototype

```
FText FHistoryManager::GetForwardDesc() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016530)

Комментарий исходника

```
Gets the description of the next history entry
```

<a id="sym-1019185"></a>

## FHistoryManager::GetAvailableHistoryMenuItems

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 125 · prototype

```
void FHistoryManager::GetAvailableHistoryMenuItems(bool bGetPrior,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016531)

Комментарий исходника

```
Populates a list of menu items that can be added to a context menu
to allow a user to jump to different history snapshots instead of using the back and forward buttons

@param bGetPrior If true gets history snapshots prior to the current history index(for navigating back). If false get history snapshots after the current history index (for navigating forward).
@param MenuBuilder The menubuilder to populate with menu items
```

<a id="sym-1019186"></a>

## FHistoryManager::RewriteHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 129 · function

```
void FHistoryManager::RewriteHistoryData(const PREDICATE_CLASS & Predicate)
```

AST · строки 129–135

```
131 Перебор — for (FHistoryData& HistoryDataEntry : HistoryData)
133   Вызывает Predicate(HistoryDataEntry)
```

<a id="sym-1019187"></a>

## FHistoryManager::RemoveHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 139 · function

```
void FHistoryManager::RemoveHistoryData(const PREDICATE_CLASS & Predicate)
```

AST · строки 139–154

```
141 Цикл — for (int32 HistoryIndex = 0; HistoryIndex < HistoryData.Num(); HistoryIndex++)
143   Если (Predicate(HistoryData[HistoryIndex]))
145     Вызывает HistoryData.RemoveAt(HistoryIndex)
146     Если (CurrentHistoryIndex >= HistoryIndex)
149       Записывает в CurrentHistoryIndex значение FMath::Max(0, CurrentHistoryIndex - 1)
151     Операция — HistoryIndex--
```

<a id="sym-1019188"></a>

## FHistoryManager::ApplyCurrentHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 158 · prototype

```
void FHistoryManager::ApplyCurrentHistoryData()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016532)

Комментарий исходника

```
Notifies the owner to update to the state described by the current history data
```

<a id="sym-1019189"></a>

## FHistoryManager::UpdateCurrentHistoryData

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 161 · prototype

```
void FHistoryManager::UpdateCurrentHistoryData()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016533)

Комментарий исходника

```
Notifies the owner to update the current history data
```

<a id="sym-1019190"></a>

## FHistoryManager::ExecuteJumpToHistory

Source/Editor/ContentBrowser/Public/HistoryManager.h, строка 164 · prototype

```
void FHistoryManager::ExecuteJumpToHistory(int32 HistoryIndex)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016534)

Комментарий исходника

```
Handler for when a history item is chosen in the GetAvailableHistroyMenuItems list
```

<a id="sym-1019191"></a>

## FContentBrowserSelection::IsLegacy

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 67 · function

```
bool FContentBrowserSelection::IsLegacy() const
```

AST · строки 67–70

```
69 Возвращает SelectedAssets.Num() > 0 || SelectedFolders.Num() > 0
```

<a id="sym-1019192"></a>

## FContentBrowserSelection::Num

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 72 · function

```
int32 FContentBrowserSelection::Num() const
```

AST · строки 72–75

```
74 Возвращает SelectedItems.Num() + SelectedAssets.Num() + SelectedFolders.Num()
```

<a id="sym-1019193"></a>

## FContentBrowserSelection::Reset

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 77 · function

```
void FContentBrowserSelection::Reset()
```

AST · строки 77–82

```
79 Вызывает SelectedItems.Reset()
80 Вызывает SelectedAssets.Reset()
81 Вызывает SelectedFolders.Reset()
```

<a id="sym-1019194"></a>

## FContentBrowserSelection::Empty

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 84 · function

```
void FContentBrowserSelection::Empty()
```

AST · строки 84–89

```
86 Вызывает SelectedItems.Reset()
87 Вызывает SelectedAssets.Empty()
88 Вызывает SelectedFolders.Empty()
```

<a id="sym-1019195"></a>

## FContentBrowserConfig::FContentBrowserConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 147 · function

```
FContentBrowserConfig::FContentBrowserConfig()
```

AST · строки 147–167

```
148 Инициализирует — : ThumbnailLabel( EThumbnailLabel::ClassName ) , ThumbnailScale(0.1f) , InitialAssetViewType(EAssetViewType::Tile) , SelectedCollection(nullptr, NAME_None, ECollectionShareType::CST_Local) PRAGMA_DISABLE_DEPRECATION_WARNINGS , SelectedCollectionName( NAME_None, ECollectionShareType::CST_Local ) PRAGMA_ENABLE_DEPRECATION_WARNINGS , bShowBottomToolbar(true) , bCanShowClasses(true) , bUseSourcesView(true) , bExpandSourcesView(true) , bUsePathPicker(true) , bCanShowFilters(true) , bCanShowAssetSearch(true) , bCanShowFolders(true) , bCanShowRealTimeThumbnails(true) , bCanShowDevelopersFolder(true) , bCanShowLockButton(true) , bCanSetAsPrimaryBrowser(true)
167 Пустое тело функции.
```

<a id="sym-1019196"></a>

## FContentBrowserConfig::operator =

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 170 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FContentBrowserConfig & FContentBrowserConfig::operator =(const FContentBrowserConfig &)
```

Явное объявление · строки 170–170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019197"></a>

## FAssetPickerConfig::FAssetPickerConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 379 · function

```
FAssetPickerConfig::FAssetPickerConfig()
```

AST · строки 379–411

```
380 Инициализирует — : SelectionMode( ESelectionMode::Multi ) , ListHiddenColumnNames( { TEXT("Class") } ) , ThumbnailLabel( EThumbnailLabel::ClassName ) , ThumbnailScale(0.1f) , InitialThumbnailSize(EThumbnailSize::Medium) , InitialAssetViewType(EAssetViewType::Tile) , bFocusSearchBoxWhenOpened(true) , bAllowNullSelection(false) , bShowBottomToolbar(true) , bAutohideSearchBar(false) , bAllowDragging(true) , bAllowRename(true) , bCanShowClasses(true) , bCanShowFolders(false) , bCanShowReadOnlyFolders(true) , bCanShowRealTimeThumbnails(false) , bCanShowDevelopersFolder(true) , bForceShowEngineContent(false) , bForceShowPluginContent(false) , bAddFilterUI(false) , bShowPathInColumnView(false) , bShowTypeInColumnView(true) , bSortByPathInColumnView(false) , DefaultFilterMenuExpansion(EAssetTypeCategories::Basic) , bUseSectionsForCustomFilterCategories(false)
406 Если (IsNewStyleEnabled())
409   Записывает в InitialThumbnailSize значение EThumbnailSize::Large
```

<a id="sym-1019198"></a>

## FAssetPickerConfig::FAssetPickerConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 415 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAssetPickerConfig::FAssetPickerConfig(const FAssetPickerConfig &)
```

Явное объявление · строки 415–415

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019199"></a>

## FAssetPickerConfig::FAssetPickerConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 416 · prototype

```
FAssetPickerConfig::FAssetPickerConfig(FAssetPickerConfig &&)
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019200"></a>

## FAssetPickerConfig::operator =

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 418 · prototype

```
FAssetPickerConfig & FAssetPickerConfig::operator =(const FAssetPickerConfig &)
```

Явное объявление · строки 418–418

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019201"></a>

## FAssetPickerConfig::operator =

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 419 · prototype

```
FAssetPickerConfig & FAssetPickerConfig::operator =(FAssetPickerConfig &&)
```

Явное объявление · строки 419–419

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019202"></a>

## FAssetPickerConfig::IsNewStyleEnabled

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 424 · function

```
bool FAssetPickerConfig::IsNewStyleEnabled()
```

AST · строки 424–437

```
426 Объявляет — static bool bIsNewStyleEnabled = [&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"))) { ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration.")); return CVar->GetBool(); } return false; }();
436 Возвращает bIsNewStyleEnabled
```

<a id="sym-1019203"></a>

## FAssetPickerConfig::IsNewStyleEnabled::__anon292dbe680102

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 427 · function

```
FAssetPickerConfig::IsNewStyleEnabled::__anon292dbe680102()
```

Лямбда AST · строки 427–434

```
426 Захват лямбды — [&]
428 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")))
430   Вызывает ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration."))
431   Возвращает CVar->GetBool()
433 Возвращает false
```

<a id="sym-1019204"></a>

## FPathPickerConfig::FPathPickerConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 497 · function

```
FPathPickerConfig::FPathPickerConfig()
```

AST · строки 497–510

```
498 Инициализирует — : bFocusSearchBoxWhenOpened(true) , bAllowContextMenu(true) , bAllowClassesFolder(false) , bAllowReadOnlyFolders(true) , bAddDefaultPath(false) , bOnPathSelectedPassesVirtualPaths(false) , bShowFavorites(true) , bNotifyDefaultPathSelected(false) , bCanShowDevelopersFolder(true) , bForceShowEngineContent(false) , bForceShowPluginContent(false) , bShowViewOptions(false)
510 Пустое тело функции.
```

<a id="sym-1019205"></a>

## FCollectionPickerConfig::FCollectionPickerConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 528 · function

```
FCollectionPickerConfig::FCollectionPickerConfig()
```

AST · строки 528–533

```
529 Инициализирует — : AllowCollectionButtons(true) , AllowRightClickMenu(true) , CollectionContainer(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer()) , OnCollectionSelected()
533 Пустое тело функции.
```

<a id="sym-1019206"></a>

## FSharedAssetDialogConfig::GetDialogType

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 556 · prototype

```
EAssetDialogType::Type FSharedAssetDialogConfig::GetDialogType() const
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019207"></a>

## FSharedAssetDialogConfig::FSharedAssetDialogConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 558 · function

```
FSharedAssetDialogConfig::FSharedAssetDialogConfig()
```

AST · строки 558–560

```
559 Инициализирует — : WindowSizeOverride(ForceInitToZero)
560 Пустое тело функции.
```

<a id="sym-1019208"></a>

## FSharedAssetDialogConfig::~FSharedAssetDialogConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 562 · prototype

```
FSharedAssetDialogConfig::~FSharedAssetDialogConfig()
```

Явное объявление · строки 562–562

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019209"></a>

## FOpenAssetDialogConfig::GetDialogType

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 570 · function

```
EAssetDialogType::Type FOpenAssetDialogConfig::GetDialogType() const
```

AST · строки 570–570

```
570 Возвращает EAssetDialogType::Open
```

<a id="sym-1019210"></a>

## FOpenAssetDialogConfig::FOpenAssetDialogConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 572 · function

```
FOpenAssetDialogConfig::FOpenAssetDialogConfig()
```

AST · строки 572–575

```
573 Инициализирует — : FSharedAssetDialogConfig() , bAllowMultipleSelection(false)
575 Пустое тело функции.
```

<a id="sym-1019211"></a>

## FSaveAssetDialogConfig::GetDialogType

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 597 · function

```
EAssetDialogType::Type FSaveAssetDialogConfig::GetDialogType() const
```

AST · строки 597–597

```
597 Возвращает EAssetDialogType::Save
```

<a id="sym-1019212"></a>

## FSaveAssetDialogConfig::FSaveAssetDialogConfig

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 599 · function

```
FSaveAssetDialogConfig::FSaveAssetDialogConfig()
```

AST · строки 599–602

```
600 Инициализирует — : FSharedAssetDialogConfig() , ExistingAssetPolicy(ESaveAssetDialogExistingAssetPolicy::Disallow)
602 Пустое тело функции.
```

<a id="sym-1019213"></a>

## IContentBrowserSingleton::Get

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 611 · prototype

```
IContentBrowserSingleton & IContentBrowserSingleton::Get()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015918)

<a id="sym-1019214"></a>

## IContentBrowserSingleton::~IContentBrowserSingleton

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 614 · prototype

```
IContentBrowserSingleton::~IContentBrowserSingleton()
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019215"></a>

## IContentBrowserSingleton::CreateContentBrowser

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 625 · prototype

```
TSharedRef<SWidget> IContentBrowserSingleton::CreateContentBrowser(const FName InstanceName,TSharedPtr<SDockTab> ContainingTab,const FContentBrowserConfig * ContentBrowserConfig)
```

Явное объявление · строки 625–625

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019216"></a>

## IContentBrowserSingleton::CreateAssetPicker

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 633 · prototype

```
TSharedRef<SWidget> IContentBrowserSingleton::CreateAssetPicker(const FAssetPickerConfig & AssetPickerConfig)
```

Явное объявление · строки 633–633

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019217"></a>

## IContentBrowserSingleton::GetAssetPickerSearchBox

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 636 · prototype

```
TSharedPtr<SWidget> IContentBrowserSingleton::GetAssetPickerSearchBox(const TSharedRef<SWidget> & AssetPickerWidget)
```

Явное объявление · строки 636–636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019218"></a>

## IContentBrowserSingleton::CreatePathPicker

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 644 · prototype

```
TSharedRef<SWidget> IContentBrowserSingleton::CreatePathPicker(const FPathPickerConfig & PathPickerConfig)
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019219"></a>

## IContentBrowserSingleton::CreateCollectionPicker

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 652 · prototype

```
TSharedRef<SWidget> IContentBrowserSingleton::CreateCollectionPicker(const FCollectionPickerConfig & CollectionPickerConfig)
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019220"></a>

## IContentBrowserSingleton::CreateContentBrowserDrawer

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 661 · prototype

```
TSharedRef<SWidget> IContentBrowserSingleton::CreateContentBrowserDrawer(const FContentBrowserConfig & ContentBrowserConfig,TFunction<TSharedPtr<SDockTab> ()> InOnGetTabForDrawer)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019221"></a>

## IContentBrowserSingleton::CreateOpenAssetDialog

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 670 · prototype

```
void IContentBrowserSingleton::CreateOpenAssetDialog(const FOpenAssetDialogConfig & OpenAssetConfig,const FOnAssetsChosenForOpen & OnAssetsChosenForOpen,const FOnAssetDialogCancelled & OnAssetDialogCancelled)
```

Явное объявление · строки 670–670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019222"></a>

## IContentBrowserSingleton::CreateModalOpenAssetDialog

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 678 · prototype

```
TArray<FAssetData> IContentBrowserSingleton::CreateModalOpenAssetDialog(const FOpenAssetDialogConfig & InConfig)
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019223"></a>

## IContentBrowserSingleton::CreateSaveAssetDialog

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 687 · prototype

```
void IContentBrowserSingleton::CreateSaveAssetDialog(const FSaveAssetDialogConfig & SaveAssetConfig,const FOnObjectPathChosenForSave & OnAssetNameChosenForSave,const FOnAssetDialogCancelled & OnAssetDialogCancelled)
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019224"></a>

## IContentBrowserSingleton::CreateModalSaveAssetDialog

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 695 · prototype

```
FString IContentBrowserSingleton::CreateModalSaveAssetDialog(const FSaveAssetDialogConfig & SaveAssetConfig)
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019225"></a>

## IContentBrowserSingleton::HasPrimaryContentBrowser

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 698 · prototype

```
bool IContentBrowserSingleton::HasPrimaryContentBrowser() const
```

Явное объявление · строки 698–698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019226"></a>

## IContentBrowserSingleton::SetPrimaryContentBrowser

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 703 · prototype

```
bool IContentBrowserSingleton::SetPrimaryContentBrowser(FName InstanceName)
```

Явное объявление · строки 703–703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019227"></a>

## IContentBrowserSingleton::FocusPrimaryContentBrowser

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 706 · prototype

```
void IContentBrowserSingleton::FocusPrimaryContentBrowser(bool bFocusSearch)
```

Явное объявление · строки 706–706

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019228"></a>

## IContentBrowserSingleton::FocusContentBrowserSearchField

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 709 · prototype

```
void IContentBrowserSingleton::FocusContentBrowserSearchField(TSharedPtr<SWidget> ContentBrowserWidget)
```

Явное объявление · строки 709–709

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019229"></a>

## IContentBrowserSingleton::CreateNewAsset

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 712 · prototype

```
void IContentBrowserSingleton::CreateNewAsset(const FString & DefaultAssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory)
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019230"></a>

## IContentBrowserSingleton::SyncBrowserToAssets

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 722 · prototype

```
void IContentBrowserSingleton::SyncBrowserToAssets(const TArray<struct FAssetData> & AssetDataList,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019231"></a>

## IContentBrowserSingleton::SyncBrowserToAssets

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 732 · prototype

```
void IContentBrowserSingleton::SyncBrowserToAssets(const TArray<UObject * > & AssetList,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019232"></a>

## IContentBrowserSingleton::SyncBrowserToFolders

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 743 · prototype

```
void IContentBrowserSingleton::SyncBrowserToFolders(const TArray<FString> & FolderList,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019233"></a>

## IContentBrowserSingleton::SyncBrowserToCollections

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 754 · prototype

```
void IContentBrowserSingleton::SyncBrowserToCollections(const TArray<FCollectionRef> & CollectionsToSync,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019234"></a>

## IContentBrowserSingleton::SyncBrowserToItems

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 765 · prototype

```
void IContentBrowserSingleton::SyncBrowserToItems(const TArray<FContentBrowserItem> & ItemsToSync,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

Явное объявление · строки 765–765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019235"></a>

## IContentBrowserSingleton::SyncBrowserTo

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 776 · prototype

```
void IContentBrowserSingleton::SyncBrowserTo(const FContentBrowserSelection & ItemSelection,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019236"></a>

## IContentBrowserSingleton::GetSelectedAssets

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 779 · prototype

```
void IContentBrowserSingleton::GetSelectedAssets(TArray<FAssetData> & SelectedAssets)
```

Явное объявление · строки 779–779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019237"></a>

## IContentBrowserSingleton::GetAllSelectedAssets

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 782 · prototype

```
void IContentBrowserSingleton::GetAllSelectedAssets(TArray<FAssetData> & SelectedAssets)
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019238"></a>

## IContentBrowserSingleton::GetSelectedFolders

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 785 · prototype

```
void IContentBrowserSingleton::GetSelectedFolders(TArray<FString> & SelectedFolders)
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019239"></a>

## IContentBrowserSingleton::GetSelectedPathViewFolders

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 788 · prototype

```
void IContentBrowserSingleton::GetSelectedPathViewFolders(TArray<FString> & SelectedFolders)
```

Явное объявление · строки 788–788

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019240"></a>

## IContentBrowserSingleton::GetCurrentPath

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 792 · prototype

```
FString IContentBrowserSingleton::GetCurrentPath(const EContentBrowserPathType PathType)
```

Явное объявление · строки 792–792

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019241"></a>

## IContentBrowserSingleton::GetCurrentPath

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 795 · prototype

```
FContentBrowserItemPath IContentBrowserSingleton::GetCurrentPath()
```

Явное объявление · строки 795–795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019242"></a>

## IContentBrowserSingleton::CaptureThumbnailFromViewport

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 803 · prototype

```
void IContentBrowserSingleton::CaptureThumbnailFromViewport(FViewport * InViewport,TArray<FAssetData> & SelectedAssets)
```

Явное объявление · строки 803–803

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019243"></a>

## IContentBrowserSingleton::SetSelectedPaths

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 808 · prototype

```
void IContentBrowserSingleton::SetSelectedPaths(const TArray<FString> & FolderPaths,bool bNeedsRefresh=false,bool bPathsAreVirtual=false)
```

Явное объявление · строки 808–808

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019244"></a>

## IContentBrowserSingleton::ForceShowPluginContent

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 815 · prototype

```
void IContentBrowserSingleton::ForceShowPluginContent(bool bEnginePlugin)
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019245"></a>

## IContentBrowserSingleton::SaveContentBrowserSettings

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 822 · prototype

```
void IContentBrowserSingleton::SaveContentBrowserSettings(TSharedPtr<SWidget> ContentBrowserWidget)
```

Явное объявление · строки 822–822

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019246"></a>

## IContentBrowserSingleton::ExecuteRename

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 829 · prototype

```
void IContentBrowserSingleton::ExecuteRename(TSharedPtr<SWidget> PickerWidget)
```

Явное объявление · строки 829–829

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019247"></a>

## IContentBrowserSingleton::ExecuteAddFolder

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 836 · prototype

```
void IContentBrowserSingleton::ExecuteAddFolder(TSharedPtr<SWidget> PathPickerWidget)
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019248"></a>

## IContentBrowserSingleton::RefreshPathView

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 843 · prototype

```
void IContentBrowserSingleton::RefreshPathView(TSharedPtr<SWidget> PathPickerWidget)
```

Явное объявление · строки 843–843

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019249"></a>

## IContentBrowserSingleton::GetInitialPathToSaveAsset

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 846 · prototype

```
FContentBrowserItemPath IContentBrowserSingleton::GetInitialPathToSaveAsset(const FContentBrowserItemPath & InPath)
```

Явное объявление · строки 846–846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019250"></a>

## IContentBrowserSingleton::IsShowingPrivateContent

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 849 · prototype

```
bool IContentBrowserSingleton::IsShowingPrivateContent(const FStringView VirtualFolderPath)
```

Явное объявление · строки 849–849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019251"></a>

## IContentBrowserSingleton::IsFolderShowPrivateContentToggleable

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 852 · prototype

```
bool IContentBrowserSingleton::IsFolderShowPrivateContentToggleable(const FStringView VirtualFolderPath)
```

Явное объявление · строки 852–852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019252"></a>

## IContentBrowserSingleton::GetShowPrivateContentPermissionList

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 855 · prototype

```
const TSharedPtr<FPathPermissionList> & IContentBrowserSingleton::GetShowPrivateContentPermissionList()
```

Явное объявление · строки 855–855

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019253"></a>

## IContentBrowserSingleton::GetShowEpicInternalContentPermissionList

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 858 · prototype

```
const TSharedPtr<FPathPermissionList> & IContentBrowserSingleton::GetShowEpicInternalContentPermissionList()
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019254"></a>

## IContentBrowserSingleton::SetPrivateContentPermissionListDirty

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 861 · prototype

```
void IContentBrowserSingleton::SetPrivateContentPermissionListDirty()
```

Явное объявление · строки 861–861

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019255"></a>

## IContentBrowserSingleton::RegisterIsFolderShowPrivateContentToggleableDelegate

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 864 · prototype

```
void IContentBrowserSingleton::RegisterIsFolderShowPrivateContentToggleableDelegate(FIsFolderShowPrivateContentToggleableDelegate InIsFolderShowPrivateContentToggleableDelegate)
```

Явное объявление · строки 864–864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019256"></a>

## IContentBrowserSingleton::UnregisterIsFolderShowPrivateContentToggleableDelegate

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 867 · prototype

```
void IContentBrowserSingleton::UnregisterIsFolderShowPrivateContentToggleableDelegate()
```

Явное объявление · строки 867–867

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019257"></a>

## IContentBrowserSingleton::RegisterOnFavoritesChangedHandler

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 870 · prototype

```
FDelegateHandle IContentBrowserSingleton::RegisterOnFavoritesChangedHandler(FOnFavoritesChanged::FDelegate InOnFavoritesChanged)
```

Явное объявление · строки 870–870

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019258"></a>

## IContentBrowserSingleton::UnregisterOnFavoritesChangedDelegate

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 873 · prototype

```
void IContentBrowserSingleton::UnregisterOnFavoritesChangedDelegate(FDelegateHandle Handle)
```

Явное объявление · строки 873–873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019259"></a>

## IContentBrowserSingleton::RefreshFavoritesPathView

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 877 · prototype

```
UE_EXPERIMENTAL (5.8,"Experimental way to refresh the content browser favorites, API may change in the future")void IContentBrowserSingleton::RefreshFavoritesPathView()
```

Явное объявление · строки 877–877

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019260"></a>

## IContentBrowserSingleton::GetAliasesForPath

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 885 · prototype

```
TArray<FString> IContentBrowserSingleton::GetAliasesForPath(const FSoftObjectPath & InPath) const
```

Явное объявление · строки 885–885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019261"></a>

## IContentBrowserSingleton::AddCustomTextFilter

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 888 · prototype

```
void IContentBrowserSingleton::AddCustomTextFilter(const FCustomTextFilterData & FilterData,bool bApplyFilter)
```

Явное объявление · строки 888–888

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019262"></a>

## IContentBrowserSingleton::DeleteCustomTextFilterByLabel

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 891 · prototype

```
void IContentBrowserSingleton::DeleteCustomTextFilterByLabel(const FText & FilterLabel)
```

Явное объявление · строки 891–891

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019263"></a>

## IContentBrowserSingleton::ModifyCustomTextFilterByLabel

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 894 · prototype

```
void IContentBrowserSingleton::ModifyCustomTextFilterByLabel(const FCustomTextFilterData & FilterData,const FText & FilterLabel)
```

Явное объявление · строки 894–894

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019264"></a>

## IContentBrowserSingleton::IsAssetViewDoneFiltering

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 897 · prototype

```
bool IContentBrowserSingleton::IsAssetViewDoneFiltering()
```

Явное объявление · строки 897–897

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019265"></a>

## IContentBrowserSingleton::SetSearchText

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 900 · prototype

```
void IContentBrowserSingleton::SetSearchText(const FText & NewText)
```

Явное объявление · строки 900–900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019266"></a>

## IContentBrowserSingleton::ToggleFolderFavorite

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 903 · prototype

```
void IContentBrowserSingleton::ToggleFolderFavorite(const TArray<FString> & FolderPaths)
```

Явное объявление · строки 903–903

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019267"></a>

## IContentBrowserSingleton::ForEachFavoriteFolder

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 906 · prototype

```
void IContentBrowserSingleton::ForEachFavoriteFolder(TFunctionRef<void (const FContentBrowserItemPath &)> InDelegate)
```

Явное объявление · строки 906–906

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019268"></a>

## IContentBrowserSingleton::SetFilterLayout

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 909 · prototype

```
void IContentBrowserSingleton::SetFilterLayout(EFilterBarLayout InFilterBarLayout)
```

Явное объявление · строки 909–909

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019269"></a>

## IContentBrowserSingleton::GetFilterLayout

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 912 · prototype

```
EFilterBarLayout IContentBrowserSingleton::GetFilterLayout()
```

Явное объявление · строки 912–912

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019270"></a>

## IContentBrowserSingleton::GetActiveFilterContainer

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 915 · prototype

```
TSharedPtr<SWidget> IContentBrowserSingleton::GetActiveFilterContainer()
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019271"></a>

## IContentBrowserSingleton::DockContentBrowserDrawer

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 918 · prototype

```
void IContentBrowserSingleton::DockContentBrowserDrawer()
```

Явное объявление · строки 918–918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019272"></a>

## IContentBrowserSingleton::DECLARE_DELEGATE_RetVal

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 921 · prototype

```
IContentBrowserSingleton::DECLARE_DELEGATE_RetVal(TSharedRef<UE::Editor::ContentBrowser::IContentSource>,FContentSourceFactory)
```

Явное объявление · строки 921–921

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<UE::Editor::ContentBrowser::IContentSource>,FContentSourceFactory). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1019273"></a>

## IContentBrowserSingleton::UnregisterContentSourceFactory

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 927 · prototype

```
void IContentBrowserSingleton::UnregisterContentSourceFactory(const FName & InContentSourceName)
```

Явное объявление · строки 927–927

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019274"></a>

## IContentBrowserSingleton::ForEachContentSourceFactory

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 930 · prototype

```
void IContentBrowserSingleton::ForEachContentSourceFactory(const TFunctionRef<void (const FName &,const FContentSourceFactory &)> & InFunction)
```

Явное объявление · строки 930–930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019275"></a>

## IContentBrowserSingleton::DECLARE_MULTICAST_DELEGATE

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 933 · prototype

```
IContentBrowserSingleton::DECLARE_MULTICAST_DELEGATE(FOnContentSourceFactoriesChanged)
```

Явное объявление · строки 933–933

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentSourceFactoriesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1019276"></a>

## IContentBrowserSingleton::RegisterOnFavoritesChangedHandler

Source/Editor/ContentBrowser/Public/IContentBrowserSingleton.h, строка 938 · prototype

```
FDelegateHandle IContentBrowserSingleton::RegisterOnFavoritesChangedHandler(FSimpleDelegate OnFavoritesChanged)
```

Явное объявление · строки 938–938

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019277"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 95 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetViewNewItemRequested,const FContentBrowserItem &)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetViewNewItemRequested,const FContentBrowserItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1019278"></a>

## DECLARE_DELEGATE

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 98 · prototype

```
DECLARE_DELEGATE(FOnSearchOptionChanged)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSearchOptionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1019279"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 101 · prototype

```
DECLARE_DELEGATE_OneParam(FOnExtendAssetViewOptionsMenuContext,FToolMenuContext &)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendAssetViewOptionsMenuContext,FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1019280"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 114 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-1019281"></a>

## SAssetView::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 124 · function

```
SAssetView::SLATE_BEGIN_ARGS(SAssetView)
```

AST · строки 124–158

```
125 Инициализирует — : _InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAll) , _AssetShowWarningTextJustification(ETextJustify::Center) , _AssetShowWarningTextSelectable(false) , _ThumbnailLabel( EThumbnailLabel::ClassName ) , _AllowThumbnailHintLabel(true) , _bShowPathViewFilters(false) , _InitialViewType(EAssetViewType::Tile) , _InitialThumbnailSize(EThumbnailSize::Medium) , _ShowBottomToolbar(true) , _ShowViewOptions(true) , _AllowThumbnailEditMode(false) , _CanShowClasses(true) , _CanShowFolders(false) , _CanShowReadOnlyFolders(true) , _FilterRecursivelyWithBackendFilter(true) , _CanShowRealTimeThumbnails(false) , _CanShowDevelopersFolder(false) , _CanShowFavorites(false) , _CanDockCollections(false) , _SelectionMode( ESelectionMode::Multi ) , _AllowDragging(true) , _AllowFocusOnSync(true) , _FillEmptySpaceInTileView(true) , _ShowPathInColumnView(false) , _ShowTypeInColumnView(true) , _ShowAssetAccessSpecifier(false) , _SortByPathInColumnView(false) , _ShowTypeInTileView(true) , _ForceShowEngineContent(false) , _ForceShowPluginContent(false) , _ForceHideScrollbar(false) , _ShowDisallowedAssetClassAsUnsupportedItems(false) , _AllowCustomView(false)
158 Пустое тело функции.
```

<a id="sym-1019282"></a>

## SAssetView::SLATE_EVENT

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 161 · prototype

```
SAssetView::SLATE_EVENT(FOnShouldFilterAsset,OnShouldFilterAsset)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called to check if an asset should be filtered out by external code
```

<a id="sym-1019283"></a>

## SAssetView::SAssetView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 356 · prototype

```
UE_API SAssetView::SAssetView()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016942)

<a id="sym-1019284"></a>

## SAssetView::~SAssetView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 357 · prototype

```
UE_API SAssetView::~SAssetView()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016943)

<a id="sym-1019285"></a>

## SAssetView::Construct

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 360 · prototype

```
UE_API void SAssetView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016944)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1019286"></a>

## SAssetView::SetContentSources

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 363 · prototype

```
UE_API void SAssetView::SetContentSources(const FAssetViewContentSources & InContentSources)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016948)

Комментарий исходника

```
Changes the base sources for this view
```

<a id="sym-1019287"></a>

## SAssetView::SetSourcesData

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 366 · prototype

```
UE_API void SAssetView::SetSourcesData(const FSourcesData & InSourcesData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016949)

<a id="sym-1019288"></a>

## SAssetView::GetContentSources

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 369 · prototype

```
UE_API const FAssetViewContentSources & SAssetView::GetContentSources() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016951)

Комментарий исходника

```
Returns the sources filter applied to this asset view
```

<a id="sym-1019289"></a>

## SAssetView::GetSourcesData

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 372 · prototype

```
UE_API FSourcesData SAssetView::GetSourcesData() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016952)

<a id="sym-1019290"></a>

## SAssetView::IsAssetPathSelected

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 375 · prototype

```
UE_API bool SAssetView::IsAssetPathSelected() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016955)

Комментарий исходника

```
Returns true if a real asset path is selected (i.e \Engine\* or \Game\*)
```

<a id="sym-1019291"></a>

## SAssetView::SetBackendFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 384 · prototype

```
UE_API void SAssetView::SetBackendFilter(const FARFilter & InBackendFilter,TArray<TSharedRef<const FPathPermissionList>> * InCustomPermissionLists=nullptr)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016956)

Комментарий исходника

```
@brief Provide a backend filter for the asset view and invalidate current source items.

@param InBackendFilter Asset registry filter for uassets
@param InCustomPermissionLists Optional permission lists to allow/deny specific folders.
	All folders will be allowed by default, so only denials will have any effect.
```

<a id="sym-1019292"></a>

## SAssetView::GetBackendFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 387 · function

```
const FARFilter & SAssetView::GetBackendFilter() const
```

Границы Ctags · строки 387–387

```
387 Возвращает BackendFilter
```

<a id="sym-1019293"></a>

## SAssetView::NewFolderItemRequested

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 390 · prototype

```
UE_API void SAssetView::NewFolderItemRequested(const FContentBrowserItemTemporaryContext & NewItemContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016958)

Комментарий исходника

```
Handler for when a data source requests folder item creation
```

<a id="sym-1019294"></a>

## SAssetView::NewFileItemRequested

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 393 · prototype

```
UE_API void SAssetView::NewFileItemRequested(const FContentBrowserItemDataTemporaryContext & NewItemContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016960)

Комментарий исходника

```
Handler for when a data source requests file item creation
```

<a id="sym-1019295"></a>

## SAssetView::CreateNewAsset

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 396 · prototype

```
UE_API void SAssetView::CreateNewAsset(const FString & DefaultAssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016964)

Комментарий исходника

```
Creates a new asset item designed to allocate a new object once it is named. Uses the supplied factory to create the asset
```

<a id="sym-1019296"></a>

## SAssetView::RenameItem

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 399 · prototype

```
UE_API void SAssetView::RenameItem(const FContentBrowserItem & ItemToRename)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016965)

Комментарий исходника

```
Sets up an inline rename for the specified item
```

<a id="sym-1019297"></a>

## SAssetView::SyncToItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 402 · prototype

```
UE_API void SAssetView::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bFocusOnSync=true)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016966)

Комментарий исходника

```
Selects the specified items.
```

<a id="sym-1019298"></a>

## SAssetView::SyncToVirtualPaths

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 406 · prototype

```
UE_API void SAssetView::SyncToVirtualPaths(TArrayView<const FName> VirtualPathsToSync,const bool bFocusOnSync=true)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016967)

Комментарий исходника

```
Selects the specified virtual paths.
```

<a id="sym-1019299"></a>

## SAssetView::SyncToLegacy

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 409 · prototype

```
UE_API void SAssetView::SyncToLegacy(TArrayView<const FAssetData> AssetDataList,TArrayView<const FString> FolderList,const bool bFocusOnSync=true)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016968)

Комментарий исходника

```
Selects the specified assets and paths.
```

<a id="sym-1019300"></a>

## SAssetView::InitDeferredPendingSyncItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 412 · prototype

```
UE_API void SAssetView::InitDeferredPendingSyncItems()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016969)

Комментарий исходника

```
Setup Deferred Pending Sync for recently added PendingSyncItems.
```

<a id="sym-1019301"></a>

## SAssetView::ApplyHistoryData

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 415 · prototype

```
UE_API void SAssetView::ApplyHistoryData(const FHistoryData & History)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016971)

Комментарий исходника

```
Sets the state of the asset view to the one described by the history data
```

<a id="sym-1019302"></a>

## SAssetView::GetSelectedViewItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 418 · prototype

```
UE_API TArray<TSharedPtr<FAssetViewItem>> SAssetView::GetSelectedViewItems() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016972)

Комментарий исходника

```
Returns all the items currently selected in the view
```

<a id="sym-1019303"></a>

## SAssetView::GetSelectedItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 421 · prototype

```
UE_API TArray<FContentBrowserItem> SAssetView::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016973)

Комментарий исходника

```
Returns all the items currently selected in the view
```

<a id="sym-1019304"></a>

## SAssetView::GetSelectedFolderItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 424 · prototype

```
UE_API TArray<FContentBrowserItem> SAssetView::GetSelectedFolderItems() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016974)

Комментарий исходника

```
Returns all the folder items currently selected in the view
```

<a id="sym-1019305"></a>

## SAssetView::GetSelectedFileItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 427 · prototype

```
UE_API TArray<FContentBrowserItem> SAssetView::GetSelectedFileItems() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016975)

Комментарий исходника

```
Returns all the file items currently selected in the view
```

<a id="sym-1019306"></a>

## SAssetView::GetSelectedAssets

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 430 · prototype

```
UE_API TArray<FAssetData> SAssetView::GetSelectedAssets() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016976)

Комментарий исходника

```
Returns all the asset data objects in items currently selected in the view
```

<a id="sym-1019307"></a>

## SAssetView::GetSelectedFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 433 · prototype

```
UE_API TArray<FString> SAssetView::GetSelectedFolders() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016977)

Комментарий исходника

```
Returns all the folders currently selected in the view
```

<a id="sym-1019308"></a>

## SAssetView::RequestSlowFullListRefresh

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 436 · prototype

```
UE_API void SAssetView::RequestSlowFullListRefresh()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016978)

Комментарий исходника

```
Requests that the asset view refreshes all it's source items. This is slow and should only be used if the source items change.
```

<a id="sym-1019309"></a>

## SAssetView::RequestQuickFrontendListRefresh

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 439 · prototype

```
UE_API void SAssetView::RequestQuickFrontendListRefresh()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016979)

Комментарий исходника

```
Requests that the asset view refreshes only items that are filtered through frontend sources. This should be used when possible.
```

<a id="sym-1019310"></a>

## SAssetView::SaveSettings

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 442 · prototype

```
UE_API void SAssetView::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016983)

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-1019311"></a>

## SAssetView::LoadSettings

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 445 · prototype

```
UE_API void SAssetView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016984)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-1019312"></a>

## SAssetView::AdjustActiveSelection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 448 · prototype

```
UE_API void SAssetView::AdjustActiveSelection(int32 SelectionDelta)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016985)

Комментарий исходника

```
Adjusts the selected asset by the selection delta, which should be +1 or -1)
```

<a id="sym-1019313"></a>

## SAssetView::IsRenamingAsset

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 451 · prototype

```
UE_API bool SAssetView::IsRenamingAsset() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017129)

Комментарий исходника

```
Returns true if an asset is currently in the process of being renamed
```

<a id="sym-1019314"></a>

## SAssetView::Tick

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 454 · prototype

```
UE_API void SAssetView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016986)

Комментарий исходника

```
SWidget inherited
```

<a id="sym-1019315"></a>

## SAssetView::OnDragLeave

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 455 · prototype

```
UE_API void SAssetView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016993)

<a id="sym-1019316"></a>

## SAssetView::OnDragOver

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 456 · prototype

```
UE_API FReply SAssetView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016994)

<a id="sym-1019317"></a>

## SAssetView::OnDrop

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 457 · prototype

```
UE_API FReply SAssetView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016995)

<a id="sym-1019318"></a>

## SAssetView::OnKeyChar

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 458 · prototype

```
UE_API FReply SAssetView::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016996)

<a id="sym-1019319"></a>

## SAssetView::OnKeyDown

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 459 · prototype

```
UE_API FReply SAssetView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016997)

<a id="sym-1019320"></a>

## SAssetView::OnMouseWheel

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 460 · prototype

```
UE_API FReply SAssetView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016998)

<a id="sym-1019321"></a>

## SAssetView::OnFocusChanging

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 461 · prototype

```
UE_API void SAssetView::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016999)

<a id="sym-1019322"></a>

## SAssetView::OnOpenAssetsOrFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 464 · prototype

```
UE_API void SAssetView::OnOpenAssetsOrFolders()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017109)

Комментарий исходника

```
Opens the selected assets or folders, depending on the selection
```

<a id="sym-1019323"></a>

## SAssetView::OnPreviewAssets

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 467 · prototype

```
UE_API void SAssetView::OnPreviewAssets()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017110)

Комментарий исходника

```
Loads the selected assets and previews them if possible
```

<a id="sym-1019324"></a>

## SAssetView::ClearSelection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 470 · prototype

```
UE_API void SAssetView::ClearSelection(bool bForceSilent=false)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017111)

Комментарий исходника

```
Clears the selection of all the lists in the view
```

<a id="sym-1019325"></a>

## SAssetView::IsThumbnailEditMode

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 473 · prototype

```
UE_API bool SAssetView::IsThumbnailEditMode() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017131)

Комментарий исходника

```
Returns true if the asset view is in thumbnail editing mode
```

<a id="sym-1019326"></a>

## SAssetView::HandleSettingChanged

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 476 · prototype

```
UE_API void SAssetView::HandleSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017168)

Комментарий исходника

```
Delegate called when an editor setting is changed
```

<a id="sym-1019327"></a>

## SAssetView::SetUserSearching

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 479 · prototype

```
UE_API void SAssetView::SetUserSearching(bool bInSearching)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017167)

Комментарий исходника

```
Set whether the user is currently searching or not
```

<a id="sym-1019328"></a>

## SAssetView::ForceShowPluginFolder

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 486 · prototype

```
UE_API void SAssetView::ForceShowPluginFolder(bool bEnginePlugin)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017182)

Комментарий исходника

```
Forces the plugin content folder to be shown.

@param bEnginePlugin		If true, also forces the engine folder to be shown.
```

<a id="sym-1019329"></a>

## SAssetView::OverrideShowEngineContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 489 · prototype

```
UE_API void SAssetView::OverrideShowEngineContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017183)

Комментарий исходника

```
Enables the Show Engine Content setting for the active Content Browser. The user can still toggle the setting manually.
```

<a id="sym-1019330"></a>

## SAssetView::OverrideShowDeveloperContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 492 · prototype

```
UE_API void SAssetView::OverrideShowDeveloperContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017184)

Комментарий исходника

```
Enables the Show Developer Content setting for the active Content Browser. The user can still toggle the setting manually.
```

<a id="sym-1019331"></a>

## SAssetView::OverrideShowPluginContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 495 · prototype

```
UE_API void SAssetView::OverrideShowPluginContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017185)

Комментарий исходника

```
Enables the Show Plugin Content setting for the active Content Browser. The user can still toggle the setting manually.
```

<a id="sym-1019332"></a>

## SAssetView::OverrideShowLocalizedContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 498 · prototype

```
UE_API void SAssetView::OverrideShowLocalizedContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017186)

Комментарий исходника

```
Enables the Show Localized Content setting for the active Content Browser. The user can still toggle the setting manually.
```

<a id="sym-1019333"></a>

## SAssetView::IsIncludingClassNames

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 501 · prototype

```
UE_API bool SAssetView::IsIncludingClassNames() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017089)

Комментарий исходника

```
@return true when we are including class names in search criteria
```

<a id="sym-1019334"></a>

## SAssetView::IsIncludingAssetPaths

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 504 · prototype

```
UE_API bool SAssetView::IsIncludingAssetPaths() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017092)

Комментарий исходника

```
@return true when we are including the entire asset path in search criteria
```

<a id="sym-1019335"></a>

## SAssetView::IsIncludingCollectionNames

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 507 · prototype

```
UE_API bool SAssetView::IsIncludingCollectionNames() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017095)

Комментарий исходника

```
@return true when we are including collection names in search criteria
```

<a id="sym-1019336"></a>

## SAssetView::GetViewButtonContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 510 · prototype

```
UE_API TSharedRef<SWidget> SAssetView::GetViewButtonContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017052)

Комментарий исходника

```
Handler for when the view combo button is clicked
```

<a id="sym-1019337"></a>

## SAssetView::SetCurrentViewType

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 513 · prototype

```
UE_API void SAssetView::SetCurrentViewType(EAssetViewType::Type NewType)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017096)

Комментарий исходника

```
Sets the view type and updates lists accordingly
```

<a id="sym-1019338"></a>

## SAssetView::SetCurrentThumbnailSize

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 516 · prototype

```
UE_API void SAssetView::SetCurrentThumbnailSize(EThumbnailSize NewThumbnailSize)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017097)

Комментарий исходника

```
Sets the thumbnail size and updates lists accordingly
```

<a id="sym-1019339"></a>

## SAssetView::GetAssetCountText

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 519 · prototype

```
UE_API FText SAssetView::GetAssetCountText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017134)

Комментарий исходника

```
Gets the text for the asset count label
```

<a id="sym-1019340"></a>

## SAssetView::GetMajorityAssetTypeTextVisibility

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 522 · prototype

```
EVisibility SAssetView::GetMajorityAssetTypeTextVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017135)

Комментарий исходника

```
Gets the visibility for the majority asset type label
```

<a id="sym-1019341"></a>

## SAssetView::GetMajorityAssetTypeText

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 525 · prototype

```
UE_API FText SAssetView::GetMajorityAssetTypeText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017136)

Комментарий исходника

```
Gets the text for the majority asset type label
```

<a id="sym-1019342"></a>

## SAssetView::GetMajorityAssetTypeToolTipText

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 528 · prototype

```
UE_API FText SAssetView::GetMajorityAssetTypeToolTipText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017137)

Комментарий исходника

```
Gets the tooltip text for the majority asset type label
```

<a id="sym-1019343"></a>

## SAssetView::ThumbnailSizeToDisplayName

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 531 · prototype

```
UE_API FText SAssetView::ThumbnailSizeToDisplayName(EThumbnailSize InSize)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016884)

Комментарий исходника

```
Gets text name for given thumbnail
```

<a id="sym-1019344"></a>

## SAssetView::SetFilterBar

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 534 · prototype

```
UE_API void SAssetView::SetFilterBar(TSharedPtr<SFilterList> InFilterBar)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017192)

Комментарий исходника

```
Set the filter list attached to this asset view - allows toggling of the the filter bar layout from the view options
```

<a id="sym-1019345"></a>

## SAssetView::SetShouldFilterItem

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 537 · prototype

```
UE_API void SAssetView::SetShouldFilterItem(FOnShouldFilterItem InCallback)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017193)

Комментарий исходника

```
Change the delegate bound via the widget argument OnShouldFilterAsset after construction.
```

<a id="sym-1019346"></a>

## SAssetView::SetAssetSearchOverride

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 545 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_API void SAssetView::SetAssetSearchOverride(TSharedPtr<UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance> InOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1019347"></a>

## SAssetView::HasItemsPendingFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 549 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_API bool SAssetView::HasItemsPendingFilter() const
```

Комментарий исходника

```
True if we have items pending that ProcessItemsPendingFilter still needs to process
```

<a id="sym-1019348"></a>

## SAssetView::HasThumbnailsPendingUpdate

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 552 · prototype

```
UE_API bool SAssetView::HasThumbnailsPendingUpdate() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016990)

Комментарий исходника

```
True if we have thumbnails that are pending update
```

<a id="sym-1019349"></a>

## SAssetView::HasDeferredItemToCreate

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 555 · prototype

```
UE_API bool SAssetView::HasDeferredItemToCreate() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016991)

Комментарий исходника

```
True if we have deferred item to create
```

<a id="sym-1019350"></a>

## SAssetView::GetSortManager

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 558 · prototype

```
UE_API TWeakPtr<FAssetViewSortManager> SAssetView::GetSortManager() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017195)

Комментарий исходника

```
Get the underlying sort manager
```

<a id="sym-1019351"></a>

## SAssetView::SetSortParameters

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 561 · prototype

```
UE_API void SAssetView::SetSortParameters(const TOptional<const EColumnSortPriority::Type> & InSortPriority,const TOptional<const FName> & InColumnId,const TOptional<const EColumnSortMode::Type> & InNewSortMode)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017163)

Комментарий исходника

```
Set's sorting based on the given parameters, using the current value if not specified
```

<a id="sym-1019352"></a>

## SAssetView::IsShowingFavorites

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 567 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingFavorites() const
```

Комментарий исходника

```
@return true when we are showing favorites
```

<a id="sym-1019353"></a>

## SAssetView::IsShowingCppContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 570 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingCppContent() const
```

Комментарий исходника

```
@return true when we are showing C++ content
```

<a id="sym-1019354"></a>

## SAssetView::IsShowingFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 573 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingFolders() const
```

Комментарий исходника

```
@return true when we are showing folders
```

<a id="sym-1019355"></a>

## SAssetView::IsShowingEmptyFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 576 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingEmptyFolders() const
```

Комментарий исходника

```
@return true when we are showing empty folders
```

<a id="sym-1019356"></a>

## SAssetView::IsShowingPluginContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 579 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingPluginContent() const
```

Комментарий исходника

```
@return true when we are showing plugin content
```

<a id="sym-1019357"></a>

## SAssetView::IsShowingEngineContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 582 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingEngineContent() const
```

Комментарий исходника

```
@return true when we are showing engine content
```

<a id="sym-1019358"></a>

## SAssetView::IsShowingDevelopersContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 585 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingDevelopersContent() const
```

Комментарий исходника

```
@return true when we are showing the developers content
```

<a id="sym-1019359"></a>

## SAssetView::IsShowingAllFolder

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 588 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsShowingAllFolder() const
```

Комментарий исходника

```
@return true when we are showing the all virtual folder
```

<a id="sym-1019360"></a>

## SAssetView::IsOrganizingFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 591 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsOrganizingFolders() const
```

Комментарий исходника

```
@return true when we are organizing folders into virtual locations
```

<a id="sym-1019361"></a>

## SAssetView::IsThumbnailSizeChecked

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 594 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsThumbnailSizeChecked(EThumbnailSize InThumbnailSize) const
```

Комментарий исходника

```
Is the current thumbnail size menu option checked
```

<a id="sym-1019362"></a>

## SAssetView::IsCurrentViewType

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 597 · prototype

```
UE_INTERNAL UE_API bool SAssetView::IsCurrentViewType(EAssetViewType::Type ViewType) const
```

Комментарий исходника

```
Returns true if ViewType is the current view type
```

<a id="sym-1019363"></a>

## SAssetView::SyncToSelection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 601 · prototype

```
UE_API void SAssetView::SyncToSelection(const bool bFocusOnSync=true)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016970)

Комментарий исходника

```
Sets the pending selection to the current selection (used when changing views or refreshing the view).
```

<a id="sym-1019364"></a>

## SAssetView::GetThumbnailScaleSettingPath

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 604 · prototype

```
UE_API FString SAssetView::GetThumbnailScaleSettingPath(const FString & SettingsString,const FString & InViewTypeString) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016980)

Комментарий исходника

```
@return the thumbnail scale setting path to use when looking up the setting in an ini.
```

<a id="sym-1019365"></a>

## SAssetView::LoadScaleSetting

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 607 · prototype

```
UE_API void SAssetView::LoadScaleSetting(const FString & IniFilename,const FString & IniSection,const FString & SettingsString,const FString & InViewTypeString,EThumbnailSize & OutThumbnailSize)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016981)

Комментарий исходника

```
Load the config for each AssetViewType size into their own container
```

<a id="sym-1019366"></a>

## SAssetView::GetCurrentViewTypeSettingPath

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 610 · prototype

```
UE_API FString SAssetView::GetCurrentViewTypeSettingPath(const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016982)

Комментарий исходника

```
@return the view type setting path to use when looking up the setting in an ini.
```

<a id="sym-1019367"></a>

## SAssetView::CalculateFillScale

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 613 · prototype

```
UE_API void SAssetView::CalculateFillScale(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016987)

Комментарий исходника

```
Calculates a new filler scale used to adjust the thumbnails to fill empty space.
```

<a id="sym-1019368"></a>

## SAssetView::CalculateThumbnailHintColorAndOpacity

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 616 · prototype

```
UE_API void SAssetView::CalculateThumbnailHintColorAndOpacity()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016988)

Комментарий исходника

```
Calculates the latest color and opacity for the hint on thumbnails
```

<a id="sym-1019369"></a>

## SAssetView::ProcessItemsPendingFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 619 · prototype

```
UE_API void SAssetView::ProcessItemsPendingFilter(const double TickStartTime)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016992)

Комментарий исходника

```
Handles amortizing the additional filters
```

<a id="sym-1019370"></a>

## SAssetView::CreateTileView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 622 · prototype

```
UE_API TSharedRef<SAssetTileView> SAssetView::CreateTileView()
```

[Разбор связанной реализации](symbols-1017.md#sym-1017000)

Комментарий исходника

```
Creates a new tile view
```

<a id="sym-1019371"></a>

## SAssetView::CreateListView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 625 · prototype

```
UE_API TSharedRef<SAssetListView> SAssetView::CreateListView()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017001)

Комментарий исходника

```
Creates a new list view
```

<a id="sym-1019372"></a>

## SAssetView::CreateColumnView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 628 · prototype

```
UE_API TSharedRef<SAssetColumnView> SAssetView::CreateColumnView()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017002)

Комментарий исходника

```
Creates a new column view
```

<a id="sym-1019373"></a>

## SAssetView::CreateCustomView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 631 · prototype

```
UE_API TSharedRef<SWidget> SAssetView::CreateCustomView()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017032)

Комментарий исходника

```
Creates a custom view (if specified to the content browser module)
```

<a id="sym-1019374"></a>

## SAssetView::GetRevisionControlColumnIconBadge

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 633 · prototype

```
UE_API const FSlateBrush * SAssetView::GetRevisionControlColumnIconBadge() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017003)

<a id="sym-1019375"></a>

## SAssetView::IsValidSearchToken

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 636 · prototype

```
UE_API bool SAssetView::IsValidSearchToken(const FString & Token) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017004)

Комментарий исходника

```
Returns true if the specified search token is allowed
```

<a id="sym-1019376"></a>

## SAssetView::RefreshSourceItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 639 · prototype

```
UE_API void SAssetView::RefreshSourceItems()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017010)

Комментарий исходника

```
Regenerates the AssetItems list from the AssetRegistry
```

<a id="sym-1019377"></a>

## SAssetView::RefreshFilteredItems

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 642 · prototype

```
UE_API void SAssetView::RefreshFilteredItems()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017021)

Комментарий исходника

```
Regenerates the FilteredAssetItems list from the AssetItems list
```

<a id="sym-1019378"></a>

## SAssetView::SetMajorityAssetType

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 645 · prototype

```
UE_API void SAssetView::SetMajorityAssetType(FName NewMajorityAssetType)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017037)

Комментарий исходника

```
Sets the asset type that represents the majority of the assets in view
```

<a id="sym-1019379"></a>

## SAssetView::OnAssetsAddedToCollection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 648 · prototype

```
UE_API void SAssetView::OnAssetsAddedToCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> ObjectPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017040)

Комментарий исходника

```
Handler for when an asset is added to a collection
```

<a id="sym-1019380"></a>

## SAssetView::OnAssetsRemovedFromCollection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 651 · prototype

```
UE_API void SAssetView::OnAssetsRemovedFromCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> ObjectPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017042)

Комментарий исходника

```
Handler for when an asset is removed from a collection
```

<a id="sym-1019381"></a>

## SAssetView::OnCollectionRenamed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 654 · prototype

```
UE_API void SAssetView::OnCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017044)

Комментарий исходника

```
Handler for when a collection is renamed
```

<a id="sym-1019382"></a>

## SAssetView::OnCollectionUpdated

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 657 · prototype

```
UE_API void SAssetView::OnCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017046)

Комментарий исходника

```
Handler for when a collection is updated
```

<a id="sym-1019383"></a>

## SAssetView::OnFrontendFiltersChanged

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 660 · prototype

```
UE_API void SAssetView::OnFrontendFiltersChanged()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017047)

Комментарий исходника

```
Handler for when any frontend filters have been changed
```

<a id="sym-1019384"></a>

## SAssetView::IsFrontendFilterActive

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 663 · prototype

```
UE_API bool SAssetView::IsFrontendFilterActive() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017048)

Комментарий исходника

```
Returns true if there is any frontend filter active
```

<a id="sym-1019385"></a>

## SAssetView::PassesCurrentFrontendFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 666 · prototype

```
UE_API bool SAssetView::PassesCurrentFrontendFilter(const FContentBrowserItem & Item) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017049)

Комментарий исходника

```
Returns true if the specified Content Browser item passes all applied frontend (non asset registry) filters
```

<a id="sym-1019386"></a>

## SAssetView::ShouldFilterRecursively

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 669 · prototype

```
UE_API bool SAssetView::ShouldFilterRecursively() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017020)

Комментарий исходника

```
Returns true if the current filters deem that the asset view should be filtered recursively (overriding folder view)
```

<a id="sym-1019387"></a>

## SAssetView::SortList

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 672 · prototype

```
UE_API void SAssetView::SortList(bool bSyncToSelection=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017050)

Комментарий исходника

```
Sorts the contents of the asset view alphabetically
```

<a id="sym-1019388"></a>

## SAssetView::GetThumbnailHintColorAndOpacity

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 675 · prototype

```
UE_API FLinearColor SAssetView::GetThumbnailHintColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017051)

Комментарий исходника

```
Returns the thumbnails hint color and opacity
```

<a id="sym-1019389"></a>

## SAssetView::PopulateFilterAdditionalParams

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 678 · prototype

```
UE_API void SAssetView::PopulateFilterAdditionalParams(FFiltersAdditionalParams & OutParams)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017053)

Комментарий исходника

```
Populate the given params for this AssetView
```

<a id="sym-1019390"></a>

## SAssetView::OnSetSortParameters

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 689 · prototype

```
UE_API void SAssetView::OnSetSortParameters(const FToolMenuContext & InMenuContext,const TOptional<const EColumnSortPriority::Type> InSortPriority,const TOptional<const FName> InColumnId,const TOptional<const EColumnSortMode::Type> InNewSortMode)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017054)

<a id="sym-1019391"></a>

## SAssetView::PopulateSortingButtonMenu

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 695 · prototype

```
UE_API void SAssetView::PopulateSortingButtonMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017055)

Комментарий исходника

```
Fill in menu content for when the sorting combo button is clicked
```

<a id="sym-1019392"></a>

## SAssetView::ToggleShowFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 698 · prototype

```
UE_API void SAssetView::ToggleShowFolders()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017059)

Комментарий исходника

```
Toggle whether folders should be shown or not
```

<a id="sym-1019393"></a>

## SAssetView::IsToggleShowFoldersAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 701 · prototype

```
UE_API bool SAssetView::IsToggleShowFoldersAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017060)

Комментарий исходника

```
Whether or not it's possible to show folders
```

<a id="sym-1019394"></a>

## SAssetView::IsShowingReadOnlyFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 704 · prototype

```
UE_API bool SAssetView::IsShowingReadOnlyFolders() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017062)

Комментарий исходника

```
@return true when we are showing read-only folders
```

<a id="sym-1019395"></a>

## SAssetView::ToggleShowEmptyFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 707 · prototype

```
UE_API void SAssetView::ToggleShowEmptyFolders()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017063)

Комментарий исходника

```
Toggle whether empty folders should be shown or not
```

<a id="sym-1019396"></a>

## SAssetView::IsToggleShowEmptyFoldersAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 710 · prototype

```
UE_API bool SAssetView::IsToggleShowEmptyFoldersAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017064)

Комментарий исходника

```
Whether or not it's possible to show empty folders
```

<a id="sym-1019397"></a>

## SAssetView::IsShowingRedirectors

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 713 · prototype

```
UE_API bool SAssetView::IsShowingRedirectors() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017066)

Комментарий исходника

```
@return true when the asset view is showing object redirectors
```

<a id="sym-1019398"></a>

## SAssetView::ToggleShowLocalizedContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 716 · prototype

```
UE_API void SAssetView::ToggleShowLocalizedContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017079)

Комментарий исходника

```
Toggle whether localized content should be shown or not
```

<a id="sym-1019399"></a>

## SAssetView::IsToggleShowLocalizedContentAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 719 · prototype

```
UE_API bool SAssetView::IsToggleShowLocalizedContentAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017080)

Комментарий исходника

```
Whether or not it's possible to show localized content
```

<a id="sym-1019400"></a>

## SAssetView::IsShowingLocalizedContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 722 · prototype

```
UE_API bool SAssetView::IsShowingLocalizedContent() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017081)

Комментарий исходника

```
@return true when we are showing folders
```

<a id="sym-1019401"></a>

## SAssetView::ToggleRealTimeThumbnails

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 725 · prototype

```
UE_API void SAssetView::ToggleRealTimeThumbnails()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017067)

Комментарий исходника

```
Toggle whether to show real-time thumbnails
```

<a id="sym-1019402"></a>

## SAssetView::CanShowRealTimeThumbnails

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 728 · prototype

```
UE_API bool SAssetView::CanShowRealTimeThumbnails() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017068)

Комментарий исходника

```
Whether it is possible to show real-time thumbnails
```

<a id="sym-1019403"></a>

## SAssetView::IsShowingRealTimeThumbnails

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 731 · prototype

```
UE_API bool SAssetView::IsShowingRealTimeThumbnails() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017069)

Комментарий исходника

```
@return true if we are showing real-time thumbnails
```

<a id="sym-1019404"></a>

## SAssetView::ToggleShowPluginContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 734 · prototype

```
UE_API void SAssetView::ToggleShowPluginContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017070)

Комментарий исходника

```
Toggle whether plugin content should be shown or not
```

<a id="sym-1019405"></a>

## SAssetView::ToggleShowEngineContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 737 · prototype

```
UE_API void SAssetView::ToggleShowEngineContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017072)

Комментарий исходника

```
Toggle whether engine content should be shown or not
```

<a id="sym-1019406"></a>

## SAssetView::ToggleShowDevelopersContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 740 · prototype

```
UE_API void SAssetView::ToggleShowDevelopersContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017074)

Комментарий исходника

```
Toggle whether developers content should be shown or not
```

<a id="sym-1019407"></a>

## SAssetView::IsToggleShowDevelopersContentAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 743 · prototype

```
UE_API bool SAssetView::IsToggleShowDevelopersContentAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017075)

Комментарий исходника

```
Whether or not it's possible to toggle developers content
```

<a id="sym-1019408"></a>

## SAssetView::IsToggleShowEngineContentAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 746 · prototype

```
UE_API bool SAssetView::IsToggleShowEngineContentAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017076)

Комментарий исходника

```
Whether or not it's possible to toggle engine content
```

<a id="sym-1019409"></a>

## SAssetView::IsToggleShowPluginContentAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 749 · prototype

```
UE_API bool SAssetView::IsToggleShowPluginContentAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017077)

Комментарий исходника

```
Whether or not it's possible to toggle plugin content
```

<a id="sym-1019410"></a>

## SAssetView::ToggleShowFavorites

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 752 · prototype

```
UE_API void SAssetView::ToggleShowFavorites()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017082)

Комментарий исходника

```
Toggle whether favorites should be shown or not
```

<a id="sym-1019411"></a>

## SAssetView::IsToggleShowFavoritesAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 755 · prototype

```
UE_API bool SAssetView::IsToggleShowFavoritesAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017083)

Комментарий исходника

```
Whether or not it's possible to toggle favorites
```

<a id="sym-1019412"></a>

## SAssetView::IsToggleShowCppContentAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 758 · prototype

```
UE_API bool SAssetView::IsToggleShowCppContentAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017085)

Комментарий исходника

```
Whether or not it's possible to show C++ content
```

<a id="sym-1019413"></a>

## SAssetView::ToggleIncludeClassNames

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 761 · prototype

```
UE_API void SAssetView::ToggleIncludeClassNames()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017087)

Комментарий исходника

```
Toggle whether class names should be included in search criteria
```

<a id="sym-1019414"></a>

## SAssetView::IsToggleIncludeClassNamesAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 764 · prototype

```
UE_API bool SAssetView::IsToggleIncludeClassNamesAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017088)

Комментарий исходника

```
Whether or not it's possible to include class names in search criteria
```

<a id="sym-1019415"></a>

## SAssetView::ToggleIncludeAssetPaths

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 767 · prototype

```
UE_API void SAssetView::ToggleIncludeAssetPaths()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017090)

Комментарий исходника

```
Toggle whether the entire asset path should be included in search criteria
```

<a id="sym-1019416"></a>

## SAssetView::IsToggleIncludeAssetPathsAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 770 · prototype

```
UE_API bool SAssetView::IsToggleIncludeAssetPathsAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017091)

Комментарий исходника

```
Whether or not it's possible to include the entire asset path in search criteria
```

<a id="sym-1019417"></a>

## SAssetView::ToggleIncludeCollectionNames

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 773 · prototype

```
UE_API void SAssetView::ToggleIncludeCollectionNames()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017093)

Комментарий исходника

```
Toggle whether collection names should be included in search criteria
```

<a id="sym-1019418"></a>

## SAssetView::IsToggleIncludeCollectionNamesAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 776 · prototype

```
UE_API bool SAssetView::IsToggleIncludeCollectionNamesAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017094)

Комментарий исходника

```
Whether or not it's possible to include collection names in search criteria
```

<a id="sym-1019419"></a>

## SAssetView::IsFilteringRecursively

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 779 · prototype

```
UE_API bool SAssetView::IsFilteringRecursively() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017017)

Комментарий исходника

```
@return true when we are filtering recursively when we have an asset path
```

<a id="sym-1019420"></a>

## SAssetView::IsToggleFilteringRecursivelyAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 782 · prototype

```
UE_API bool SAssetView::IsToggleFilteringRecursivelyAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017018)

Комментарий исходника

```
Whether or not it's possible to toggle how to filtering recursively
```

<a id="sym-1019421"></a>

## SAssetView::ToggleFilteringRecursively

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 785 · prototype

```
UE_API void SAssetView::ToggleFilteringRecursively()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017019)

Комментарий исходника

```
Toggle whether we're filtering recursively
```

<a id="sym-1019422"></a>

## SAssetView::ToggleShowAllFolder

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 788 · prototype

```
UE_API void SAssetView::ToggleShowAllFolder()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017033)

Комментарий исходника

```
Toggle whether we are showing the all virtual folder
```

<a id="sym-1019423"></a>

## SAssetView::ToggleOrganizeFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 791 · prototype

```
UE_API void SAssetView::ToggleOrganizeFolders()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017035)

Комментарий исходника

```
Toggle whether we are re-organizing folders into virtual locations
```

<a id="sym-1019424"></a>

## SAssetView::SetCurrentViewTypeFromMenu

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 794 · prototype

```
UE_API void SAssetView::SetCurrentViewTypeFromMenu(EAssetViewType::Type NewType)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017098)

Комментарий исходника

```
Sets the view type and forcibly dismisses all currently open context menus
```

<a id="sym-1019425"></a>

## SAssetView::CreateCurrentView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 797 · prototype

```
UE_API void SAssetView::CreateCurrentView()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017099)

Комментарий исходника

```
Clears the reference to the current view and creates a new one, based on CurrentViewType
```

<a id="sym-1019426"></a>

## SAssetView::GetCurrentViewType

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 800 · prototype

```
UE_API EAssetViewType::Type SAssetView::GetCurrentViewType() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017101)

Комментарий исходника

```
Gets the current view type (list or tile)
```

<a id="sym-1019427"></a>

## SAssetView::CreateShadowOverlay

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 802 · prototype

```
UE_API TSharedRef<SWidget> SAssetView::CreateShadowOverlay(TSharedRef<STableViewBase> Table)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017100)

<a id="sym-1019428"></a>

## SAssetView::FocusList

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 805 · prototype

```
UE_API void SAssetView::FocusList() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017103)

Комментарий исходника

```
Set the keyboard focus to the correct list view that should be active
```

<a id="sym-1019429"></a>

## SAssetView::IsPendingRefresh

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 808 · prototype

```
UE_API bool SAssetView::IsPendingRefresh()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017104)

Комментарий исходника

```
Return true if there is currently a refresh pending, false otherwise
```

<a id="sym-1019430"></a>

## SAssetView::RefreshList

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 811 · prototype

```
UE_API void SAssetView::RefreshList()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017105)

Комментарий исходника

```
Refreshes the list view to display any changes made to the non-filtered assets
```

<a id="sym-1019431"></a>

## SAssetView::SetSelection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 814 · prototype

```
UE_API void SAssetView::SetSelection(const TSharedPtr<FAssetViewItem> & Item)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017106)

Комментарий исходника

```
Sets the sole selection for all lists in the view
```

<a id="sym-1019432"></a>

## SAssetView::SetItemSelection

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 817 · prototype

```
UE_API void SAssetView::SetItemSelection(const TSharedPtr<FAssetViewItem> & Item,bool bSelected,const ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017107)

Комментарий исходника

```
Sets selection for an item in all lists in the view
```

<a id="sym-1019433"></a>

## SAssetView::RequestScrollIntoView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 820 · prototype

```
UE_API void SAssetView::RequestScrollIntoView(const TSharedPtr<FAssetViewItem> & Item)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017108)

Комментарий исходника

```
Scrolls the selected item into view for all lists in the view
```

<a id="sym-1019434"></a>

## SAssetView::MakeListViewWidget

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 823 · prototype

```
UE_API TSharedRef<ITableRow> SAssetView::MakeListViewWidget(TSharedPtr<FAssetViewItem> AssetItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017112)

Комментарий исходника

```
Handler for list view widget creation
```

<a id="sym-1019435"></a>

## SAssetView::MakeTileViewWidget

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 826 · prototype

```
UE_API TSharedRef<ITableRow> SAssetView::MakeTileViewWidget(TSharedPtr<FAssetViewItem> AssetItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017113)

Комментарий исходника

```
Handler for tile view widget creation
```

<a id="sym-1019436"></a>

## SAssetView::MakeColumnViewWidget

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 829 · prototype

```
UE_API TSharedRef<ITableRow> SAssetView::MakeColumnViewWidget(TSharedPtr<FAssetViewItem> AssetItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017114)

Комментарий исходника

```
Handler for column view widget creation
```

<a id="sym-1019437"></a>

## SAssetView::AssetItemWidgetDestroyed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 832 · prototype

```
UE_API void SAssetView::AssetItemWidgetDestroyed(const TSharedPtr<FAssetViewItem> & Item)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017115)

Комментарий исходника

```
Handler for when any asset item widget gets destroyed
```

<a id="sym-1019438"></a>

## SAssetView::UpdateThumbnails

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 835 · prototype

```
UE_API void SAssetView::UpdateThumbnails()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017116)

Комментарий исходника

```
Creates new thumbnails that are near the view area and deletes old thumbnails that are no longer relevant.
```

<a id="sym-1019439"></a>

## SAssetView::AddItemToNewThumbnailRelevancyMap

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 838 · prototype

```
UE_API TSharedPtr<FAssetThumbnail> SAssetView::AddItemToNewThumbnailRelevancyMap(const TSharedPtr<FAssetViewItem> & Item,TMap<TSharedPtr<FAssetViewItem>,TSharedPtr<FAssetThumbnail>> & NewRelevantThumbnails)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017117)

Комментарий исходника

```
Helper function for UpdateThumbnails. Adds the specified item to the new thumbnail relevancy map and creates any thumbnails for new items. Returns the thumbnail.
```

<a id="sym-1019440"></a>

## SAssetView::AssetSelectionChanged

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 841 · prototype

```
UE_API void SAssetView::AssetSelectionChanged(TSharedPtr<FAssetViewItem> AssetItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017118)

Комментарий исходника

```
Handler for tree view selection changes
```

<a id="sym-1019441"></a>

## SAssetView::ItemScrolledIntoView

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 844 · prototype

```
UE_API void SAssetView::ItemScrolledIntoView(TSharedPtr<FAssetViewItem> AssetItem,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017119)

Комментарий исходника

```
Handler for when an item has scrolled into view after having been requested to do so
```

<a id="sym-1019442"></a>

## SAssetView::OnGetContextMenuContent

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 847 · prototype

```
UE_API TSharedPtr<SWidget> SAssetView::OnGetContextMenuContent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017120)

Комментарий исходника

```
Handler for context menus
```

<a id="sym-1019443"></a>

## SAssetView::CanOpenContextMenu

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 850 · prototype

```
UE_API bool SAssetView::CanOpenContextMenu() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017121)

Комментарий исходника

```
Handler called when an asset context menu is about to open
```

<a id="sym-1019444"></a>

## SAssetView::OnListMouseButtonDoubleClick

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 853 · prototype

```
UE_API void SAssetView::OnListMouseButtonDoubleClick(TSharedPtr<FAssetViewItem> AssetItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017122)

Комментарий исходника

```
Handler for double clicking an item
```

<a id="sym-1019445"></a>

## SAssetView::OnDraggingAssetItem

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 856 · prototype

```
UE_API FReply SAssetView::OnDraggingAssetItem(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017123)

Комментарий исходника

```
Handle dragging an asset
```

<a id="sym-1019446"></a>

## SAssetView::AssetVerifyRenameCommit

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 859 · prototype

```
UE_API bool SAssetView::AssetVerifyRenameCommit(const TSharedPtr<FAssetViewItem> & Item,const FText & NewName,const FSlateRect & MessageAnchor,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017126)

Комментарий исходника

```
Checks if the asset name being committed is valid
```

<a id="sym-1019447"></a>

## SAssetView::AssetRenameBegin

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 862 · prototype

```
UE_API void SAssetView::AssetRenameBegin(const TSharedPtr<FAssetViewItem> & Item,const FString & NewName,const FSlateRect & MessageAnchor)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017127)

Комментарий исходника

```
An asset item has started to be renamed
```

<a id="sym-1019448"></a>

## SAssetView::AssetRenameCommit

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 865 · prototype

```
UE_API void SAssetView::AssetRenameCommit(const TSharedPtr<FAssetViewItem> & Item,const FString & NewName,const FSlateRect & MessageAnchor,const ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017128)

Комментарий исходника

```
An asset item that was prompting the user for a new name was committed. Return false to indicate that the user should enter a new name
```

<a id="sym-1019449"></a>

## SAssetView::GetAssetNameColorAndOpacity

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 868 · prototype

```
UE_API FLinearColor SAssetView::GetAssetNameColorAndOpacity() const
```

Комментарий исходника

```
Gets the color and opacity for all names of assets in the asset view
```

<a id="sym-1019450"></a>

## SAssetView::ShouldAllowToolTips

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 871 · prototype

```
UE_API bool SAssetView::ShouldAllowToolTips() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017130)

Комментарий исходника

```
Returns true if tooltips should be allowed right now. Tooltips are typically disabled while right click scrolling.
```

<a id="sym-1019451"></a>

## SAssetView::IsThumbnailEditModeAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 874 · prototype

```
UE_API bool SAssetView::IsThumbnailEditModeAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017132)

Комментарий исходника

```
Returns true if the asset view is currently allowing the user to edit thumbnails
```

<a id="sym-1019452"></a>

## SAssetView::EndThumbnailEditModeClicked

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 877 · prototype

```
UE_API FReply SAssetView::EndThumbnailEditModeClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017133)

Комментарий исходника

```
The "Done Editing" button was pressed in the thumbnail edit mode strip
```

<a id="sym-1019453"></a>

## SAssetView::GetEditModeLabelVisibility

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 880 · prototype

```
UE_API EVisibility SAssetView::GetEditModeLabelVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017138)

Комментарий исходника

```
Gets the visibility of the Thumbnail Edit Mode label
```

<a id="sym-1019454"></a>

## SAssetView::GetListViewVisibility

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 883 · prototype

```
UE_API EVisibility SAssetView::GetListViewVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017139)

Комментарий исходника

```
Gets the visibility of the list view
```

<a id="sym-1019455"></a>

## SAssetView::GetTileViewVisibility

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 886 · prototype

```
UE_API EVisibility SAssetView::GetTileViewVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017140)

Комментарий исходника

```
Gets the visibility of the tile view
```

<a id="sym-1019456"></a>

## SAssetView::GetColumnViewVisibility

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 889 · prototype

```
UE_API EVisibility SAssetView::GetColumnViewVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017141)

Комментарий исходника

```
Gets the visibility of the column view
```

<a id="sym-1019457"></a>

## SAssetView::ToggleTooltipExpandedState

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 892 · prototype

```
UE_API void SAssetView::ToggleTooltipExpandedState()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017142)

Комментарий исходника

```
Toggles tooltip expanded default state
```

<a id="sym-1019458"></a>

## SAssetView::IsTooltipExpandedByDefault

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 895 · prototype

```
UE_API bool SAssetView::IsTooltipExpandedByDefault()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017143)

Комментарий исходника

```
True if the default state of tooltip is expanded
```

<a id="sym-1019459"></a>

## SAssetView::ToggleThumbnailEditMode

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 898 · prototype

```
UE_API void SAssetView::ToggleThumbnailEditMode()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017144)

Комментарий исходника

```
Toggles thumbnail editing mode
```

<a id="sym-1019460"></a>

## SAssetView::OnThumbnailSizeChanged

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 901 · prototype

```
UE_API void SAssetView::OnThumbnailSizeChanged(EThumbnailSize NewThumbnailSize)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017145)

Комментарий исходника

```
Called when  thumbnail size is changed
```

<a id="sym-1019461"></a>

## SAssetView::IsThumbnailScalingAllowed

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 904 · prototype

```
UE_API bool SAssetView::IsThumbnailScalingAllowed() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017150)

Комментарий исходника

```
Are thumbnails allowed to be scaled by the user
```

<a id="sym-1019462"></a>

## SAssetView::GetThumbnailScale

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 907 · prototype

```
UE_API float SAssetView::GetThumbnailScale() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017147)

Комментарий исходника

```
Gets the current thumbnail scale
```

<a id="sym-1019463"></a>

## SAssetView::GetThumbnailSizeValue

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 910 · prototype

```
UE_API float SAssetView::GetThumbnailSizeValue() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017148)

Комментарий исходника

```
Gets the current thumbnail size
```

<a id="sym-1019464"></a>

## SAssetView::UpdateThumbnailSizeValue

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 913 · prototype

```
UE_API void SAssetView::UpdateThumbnailSizeValue()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017149)

Комментарий исходника

```
Set the Min/Max Thumbnail size based on the EThumbnailSize chosen
```

<a id="sym-1019465"></a>

## SAssetView::GetThumbnailSize

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 916 · function

```
EThumbnailSize SAssetView::GetThumbnailSize() const
```

AST · строки 916–916

```
916 Возвращает ThumbnailSizes.Contains(CurrentViewType) ? ThumbnailSizes[CurrentViewType] : EThumbnailSize::Medium
```

<a id="sym-1019466"></a>

## SAssetView::GetTileViewTypeNameHeight

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 919 · prototype

```
UE_API float SAssetView::GetTileViewTypeNameHeight() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017151)

Комментарий исходника

```
Gets the spacing dedicated to support type names
```

<a id="sym-1019467"></a>

## SAssetView::GetSourceControlIconHeight

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 922 · prototype

```
UE_API float SAssetView::GetSourceControlIconHeight() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017152)

Комментарий исходника

```
Gets the spacing needed to support source control icons. No scaling is required for this since the icon itself is not scaled by the thumbnail size.
```

<a id="sym-1019468"></a>

## SAssetView::GetListViewItemHeight

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 925 · prototype

```
UE_API float SAssetView::GetListViewItemHeight() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017153)

Комментарий исходника

```
Gets the scaled item height for the list view
```

<a id="sym-1019469"></a>

## SAssetView::GetListViewItemPadding

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 928 · prototype

```
UE_API FMargin SAssetView::GetListViewItemPadding() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017154)

Комментарий исходника

```
Gets the padding for the list view rows
```

<a id="sym-1019470"></a>

## SAssetView::GetTileViewItemHeight

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 931 · prototype

```
UE_API float SAssetView::GetTileViewItemHeight() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017155)

Комментарий исходника

```
Gets the final scaled item height for the tile view
```

<a id="sym-1019471"></a>

## SAssetView::GetTileViewThumbnailDimension

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 934 · prototype

```
UE_API float SAssetView::GetTileViewThumbnailDimension() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017158)

Комментарий исходника

```
Get the TileView Thumbnail dimension height and width are the same for the thumbnail itself
```

<a id="sym-1019472"></a>

## SAssetView::GetTileViewItemBaseHeight

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 937 · prototype

```
UE_API float SAssetView::GetTileViewItemBaseHeight() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017156)

Комментарий исходника

```
Gets the scaled item height for the tile view before the filler scale is applied
```

<a id="sym-1019473"></a>

## SAssetView::GetTileViewItemWidth

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 940 · prototype

```
UE_API float SAssetView::GetTileViewItemWidth() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017157)

Комментарий исходника

```
Gets the final scaled item width for the tile view
```

<a id="sym-1019474"></a>

## SAssetView::GetTileViewItemBaseWidth

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 943 · prototype

```
UE_API float SAssetView::GetTileViewItemBaseWidth() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017159)

Комментарий исходника

```
Gets the scaled item width for the tile view before the filler scale is applied
```

<a id="sym-1019475"></a>

## SAssetView::GetColumnSortMode

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 946 · prototype

```
UE_API EColumnSortMode::Type SAssetView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017160)

Комментарий исходника

```
Gets the sort mode for the supplied ColumnId
```

<a id="sym-1019476"></a>

## SAssetView::GetColumnSortPriority

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 949 · prototype

```
UE_API EColumnSortPriority::Type SAssetView::GetColumnSortPriority(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017161)

Комментарий исходника

```
Gets the sort order for the supplied ColumnId
```

<a id="sym-1019477"></a>

## SAssetView::OnSortColumnHeader

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 952 · prototype

```
UE_API void SAssetView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017162)

Комментарий исходника

```
Handler for when a column header is clicked
```

<a id="sym-1019478"></a>

## SAssetView::GetIsWorkingProgressBarState

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 955 · prototype

```
UE_API TOptional<float> SAssetView::GetIsWorkingProgressBarState() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016947)

Комментарий исходника

```
@return The state of the is working progress bar
```

<a id="sym-1019479"></a>

## SAssetView::IsAssetShowWarningTextVisible

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 958 · prototype

```
UE_API EVisibility SAssetView::IsAssetShowWarningTextVisible() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017164)

Комментарий исходника

```
Is the no assets to show warning visible?
```

<a id="sym-1019480"></a>

## SAssetView::GetAssetShowWarningText

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 961 · prototype

```
UE_API FText SAssetView::GetAssetShowWarningText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017165)

Комментарий исходника

```
Gets the warning text to show as heading (e.g. when there are no assets to show)
```

<a id="sym-1019481"></a>

## SAssetView::HasSingleCollectionSource

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 964 · prototype

```
UE_API bool SAssetView::HasSingleCollectionSource() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017166)

Комментарий исходника

```
Whether we have a single source collection selected
```

<a id="sym-1019482"></a>

## SAssetView::BeginCreateDeferredItem

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 967 · prototype

```
UE_API void SAssetView::BeginCreateDeferredItem()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016962)

Комментарий исходника

```
Starts the async flow of creating a file or folder item from deferred data
```

<a id="sym-1019483"></a>

## SAssetView::EndCreateDeferredItem

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 970 · prototype

```
UE_API FContentBrowserItem SAssetView::EndCreateDeferredItem(const TSharedPtr<FAssetViewItem> & InItem,const FString & InName,const bool bFinalize,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016963)

Комментарий исходника

```
Finishes the async flow of creating a file or folder item from deferred data
```

<a id="sym-1019484"></a>

## SAssetView::GetQuickJumpTerm

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 973 · prototype

```
UE_API FText SAssetView::GetQuickJumpTerm() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017169)

Комментарий исходника

```
@return The current quick-jump term
```

<a id="sym-1019485"></a>

## SAssetView::IsQuickJumpVisible

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 976 · prototype

```
UE_API EVisibility SAssetView::IsQuickJumpVisible() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017170)

Комментарий исходника

```
@return Whether the quick-jump term is currently visible?
```

<a id="sym-1019486"></a>

## SAssetView::GetQuickJumpColor

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 979 · prototype

```
UE_API FSlateColor SAssetView::GetQuickJumpColor() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017171)

Комментарий исходника

```
@return The color that should be used for the quick-jump term
```

<a id="sym-1019487"></a>

## SAssetView::ResetQuickJump

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 982 · prototype

```
UE_API void SAssetView::ResetQuickJump()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017172)

Комментарий исходника

```
Reset the quick-jump to its empty state
```

<a id="sym-1019488"></a>

## SAssetView::HandleQuickJumpKeyDown

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 992 · prototype

```
UE_API FReply SAssetView::HandleQuickJumpKeyDown(const TCHAR InCharacter,const bool bIsControlDown,const bool bIsAltDown,const bool bTestOnly)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017173)

Комментарий исходника

```
Called from OnKeyChar and OnKeyDown to handle quick-jump key presses
@param InCharacter		The character that was typed
@param bIsControlDown	Was the control key pressed?
@param bIsAltDown		Was the alt key pressed?
@param bTestOnly			True if we only want to test whether the key press would be handled, but not actually update the quick-jump term
@return FReply::Handled or FReply::Unhandled
```

<a id="sym-1019489"></a>

## SAssetView::PerformQuickJump

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 999 · prototype

```
UE_API bool SAssetView::PerformQuickJump(const bool bWasJumping)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017174)

Комментарий исходника

```
Perform a quick-jump to the next available asset in FilteredAssetItems that matches the current term
@param bWasJumping		True if we were performing an ongoing quick-jump last Tick
@return True if the quick-jump found a valid match, false otherwise
```

<a id="sym-1019490"></a>

## SAssetView::ResetColumns

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1002 · prototype

```
UE_API void SAssetView::ResetColumns()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017176)

Комментарий исходника

```
Resets the column filtering state to make them all visible
```

<a id="sym-1019491"></a>

## SAssetView::ExportColumns

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1005 · prototype

```
UE_API void SAssetView::ExportColumns()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017177)

Комментарий исходника

```
Export columns to CSV
```

<a id="sym-1019492"></a>

## SAssetView::OnHiddenColumnsChanged

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1008 · prototype

```
UE_API void SAssetView::OnHiddenColumnsChanged()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017178)

Комментарий исходника

```
Called when a column is shown/hidden in the column view
```

<a id="sym-1019493"></a>

## SAssetView::GetMaxRowSizeForColumn

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1011 · prototype

```
UE_API FVector2D SAssetView::GetMaxRowSizeForColumn(const FName & ColumnId)
```

Комментарий исходника

```
Will compute the max row size from all its children for the specified column id
```

<a id="sym-1019494"></a>

## SAssetView::AppendBackendFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1014 · prototype

```
UE_API void SAssetView::AppendBackendFilter(FARFilter & FilterToAppendTo) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016957)

Комментарий исходника

```
Append the current effective backend filter (intersection of BackendFilter and SupportedFilter) to the given filter.
```

<a id="sym-1019495"></a>

## SAssetView::DetermineItemCategoryFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1016 · prototype

```
UE_API EContentBrowserItemCategoryFilter SAssetView::DetermineItemCategoryFilter() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017005)

<a id="sym-1019496"></a>

## SAssetView::CreateBackendDataFilter

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1017 · prototype

```
UE_API FContentBrowserDataFilter SAssetView::CreateBackendDataFilter(bool bInvalidateCache) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017006)

<a id="sym-1019497"></a>

## SAssetView::HandleItemDataUpdated

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1020 · prototype

```
UE_API void SAssetView::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017187)

Комментарий исходника

```
Handles updating the view when content items are changed
```

<a id="sym-1019498"></a>

## SAssetView::HandleItemDataDiscoveryComplete

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1023 · prototype

```
UE_API void SAssetView::HandleItemDataDiscoveryComplete()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017191)

Комментарий исходника

```
Notification for when the content browser has completed it's initial search
```

<a id="sym-1019499"></a>

## SAssetView::GetContentBrowserConfig

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1026 · prototype

```
UE_API FContentBrowserInstanceConfig * SAssetView::GetContentBrowserConfig() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017022)

Комментарий исходника

```
Get the config struct for the owning Content Browser, if one exists.
```

<a id="sym-1019500"></a>

## SAssetView::GetAssetViewConfig

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1029 · prototype

```
UE_API FAssetViewInstanceConfig * SAssetView::GetAssetViewConfig() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017023)

Комментарий исходника

```
Get the config struct for this asset view, if one exists.
```

<a id="sym-1019501"></a>

## SAssetView::BindCommands

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1032 · prototype

```
UE_API void SAssetView::BindCommands()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017024)

Комментарий исходника

```
Bind our UI commands
```

<a id="sym-1019502"></a>

## SAssetView::PopulateSelectedFilesAndFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1035 · prototype

```
UE_API void SAssetView::PopulateSelectedFilesAndFolders(TArray<FContentBrowserItem> & OutSelectedFolders,TArray<FContentBrowserItem> & OutSelectedFiles) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017025)

Комментарий исходника

```
Populate the given parameters based on the current selection
```

<a id="sym-1019503"></a>

## SAssetView::ExecuteCopy

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1038 · prototype

```
UE_API void SAssetView::ExecuteCopy(EAssetViewCopyType InCopyType) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017026)

Комментарий исходника

```
Handler for the CopyReference CopyObjectPath and CopyPackageName
```

<a id="sym-1019504"></a>

## SAssetView::ExecuteCopyFolders

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1041 · prototype

```
UE_API void SAssetView::ExecuteCopyFolders(const TArray<FContentBrowserItem> & InSelectedFolders,FString & OutClipboardText) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017027)

Комментарий исходника

```
Append folders path to the given ClipboardText
```

<a id="sym-1019505"></a>

## SAssetView::ExecutePaste

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1044 · prototype

```
UE_API void SAssetView::ExecutePaste()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017030)

Комментарий исходника

```
Handler for Paste
```

<a id="sym-1019506"></a>

## SAssetView::IsCustomViewSet

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1047 · prototype

```
UE_API bool SAssetView::IsCustomViewSet() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017031)

Комментарий исходника

```
Check if the custom view view is available
```

<a id="sym-1019507"></a>

## SAssetView::CancelPendingRename

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1051 · prototype

```
void SAssetView::CancelPendingRename()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017199)

Комментарий исходника

```
Cancel the ongoing rename if there is one before starting another one.
```

<a id="sym-1019508"></a>

## SAssetView::FQuickJumpData::FQuickJumpData

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1400 · function

```
SAssetView::FQuickJumpData::FQuickJumpData()
```

AST · строки 1400–1406

```
1401 Инициализирует — : bIsJumping(false) , bHasChangedSinceLastTick(false) , bHasValidMatch(false) , LastJumpTime(0)
1405 Пустое тело функции.
```

<a id="sym-1019509"></a>

## SAssetView::OnCompleteFiltering

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1458 · prototype

```
UE_API void SAssetView::OnCompleteFiltering(double InAmortizeDuration)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017196)

Комментарий исходника

```
If there is in-progress filter telemetry, mark it as complete and send pending data
```

<a id="sym-1019510"></a>

## SAssetView::OnInterruptFiltering

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1460 · prototype

```
UE_API void SAssetView::OnInterruptFiltering()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017197)

Комментарий исходника

```
If there is in-progress filter telemetry, mark it as incomplete and send pending data
```

<a id="sym-1019511"></a>

## SAssetView::OnInteractDuringFiltering

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1462 · prototype

```
UE_API void SAssetView::OnInteractDuringFiltering()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017198)

Комментарий исходника

```
Update telemetry for user interaction during an incomplete filtering
```

<a id="sym-1019512"></a>

## SAssetView::ShouldColumnGenerateWidget

Source/Editor/ContentBrowser/Public/SAssetView.h, строка 1465 · prototype

```
UE_API bool SAssetView::ShouldColumnGenerateWidget(const FString ColumnName) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017181)

<a id="sym-1019513"></a>

## FSourcesData::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 14 · prototype

```
FSourcesData::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnEnumerateCustomSourceItemDatas,TFunctionRef<bool (class FContentBrowserItemData &&)>)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnEnumerateCustomSourceItemDatas,TFunctionRef<bool (class FContentBrowserItemData &&)>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1019514"></a>

## FSourcesData::FSourcesData

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 21 · prototype

```
FSourcesData::FSourcesData()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019515"></a>

## FSourcesData::FSourcesData

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 23 · function

```
FSourcesData::FSourcesData(FName InVirtualPath)
```

Передаёт управление VirtualPaths.Add с аргументами InVirtualPath. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает VirtualPaths.Add(InVirtualPath)
```

<a id="sym-1019516"></a>

## FSourcesData::FSourcesData

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 28 · function

```
FSourcesData::FSourcesData(FCollectionNameType InCollection)
```

Передаёт управление Collections.Add с аргументами InCollection. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Collections.Add(InCollection)
```

<a id="sym-1019517"></a>

## FSourcesData::FSourcesData

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 33 · function

```
FSourcesData::FSourcesData(TArray<FName> InVirtualPaths,TArray<FCollectionNameType> InCollections)
```

AST · строки 33–37

```
34 Инициализирует — : VirtualPaths(MoveTemp(InVirtualPaths)) , Collections(MoveTemp(InCollections))
36 Пустое тело функции.
```

<a id="sym-1019518"></a>

## FSourcesData::FSourcesData

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 39 · prototype

```
FSourcesData::FSourcesData(const FSourcesData & Other)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019519"></a>

## FSourcesData::FSourcesData

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 40 · prototype

```
FSourcesData::FSourcesData(FSourcesData && Other)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019520"></a>

## FSourcesData::operator =

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 42 · prototype

```
FSourcesData & FSourcesData::operator =(const FSourcesData & Other)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019521"></a>

## FSourcesData::operator =

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 43 · prototype

```
FSourcesData & FSourcesData::operator =(FSourcesData && Other)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019522"></a>

## FSourcesData::IsEmpty

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 45 · function

```
bool FSourcesData::IsEmpty() const
```

AST · строки 45–48

```
47 Возвращает VirtualPaths.Num() == 0 && Collections.Num() == 0
```

<a id="sym-1019523"></a>

## FSourcesData::HasVirtualPaths

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 50 · function

```
bool FSourcesData::HasVirtualPaths() const
```

AST · строки 50–53

```
52 Возвращает VirtualPaths.Num() > 0
```

<a id="sym-1019524"></a>

## FSourcesData::HasCollections

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 55 · function

```
bool FSourcesData::HasCollections() const
```

AST · строки 55–58

```
57 Возвращает Collections.Num() > 0
```

<a id="sym-1019525"></a>

## FSourcesData::IsIncludingVirtualPaths

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 60 · function

```
bool FSourcesData::IsIncludingVirtualPaths() const
```

AST · строки 60–63

```
62 Возвращает bIncludeVirtualPaths
```

<a id="sym-1019526"></a>

## FSourcesData::IsDynamicCollection

Source/Editor/ContentBrowser/Public/SourcesData.h, строка 65 · function

```
bool FSourcesData::IsDynamicCollection() const
```

AST · строки 65–78

```
67 Если ( Collections.Num() == 1 && FCollectionManagerModule::IsModuleAvailable() )
70   Объявляет — FCollectionManagerModule& CollectionManagerModule = FCollectionManagerModule::GetModule();
72   Объявляет — ECollectionStorageMode::Type StorageMode = ECollectionStorageMode::Static;
73   Возвращает (CollectionManagerModule.Get().GetProjectCollectionContainer()->GetCollectionStorageMode( Collections[0].Name, Collections[0].Type, StorageMode) && StorageMode == ECollectionStorageMode::Dynamic)
77 Возвращает false
```

<a id="sym-1019527"></a>

## UTextFilterKeyValueHandler::HandleTextFilterKeyValue

Source/Editor/ContentBrowser/Public/TextFilterKeyValueHandler.h, строка 16 · function

```
bool UTextFilterKeyValueHandler::HandleTextFilterKeyValue(const FContentBrowserItem & InContentBrowserItem,const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1019528"></a>

## UTextFilterValueHandler::HandleTextFilterValue

Source/Editor/ContentBrowser/Public/TextFilterValueHandler.h, строка 16 · function

```
bool UTextFilterValueHandler::HandleTextFilterValue(const FContentBrowserItem & InContentBrowserItem,const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1019529"></a>

## SAssetMenuIcon::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/Widgets/SAssetMenuIcon.h, строка 18 · function

```
SAssetMenuIcon::SLATE_BEGIN_ARGS(SAssetMenuIcon)
```

AST · строки 18–21

```
19 Инициализирует — : _IconContainerSize(32.0f, 32.0f) , _IconSize(28.0f, 28.0f)
21 Пустое тело функции.
```

<a id="sym-1019530"></a>

## SAssetMenuIcon::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Public/Widgets/SAssetMenuIcon.h, строка 22 · prototype

```
SAssetMenuIcon::SLATE_ARGUMENT(FVector2D,IconContainerSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1019531"></a>

## FContentBrowserDataDragDropOp::New

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 20 · function

```
TSharedRef<FContentBrowserDataDragDropOp> FContentBrowserDataDragDropOp::New(TArrayView<const FContentBrowserItem> InDraggedItems,FThumbnailOverrideParams InThumbnailOverrideParams)
```

AST · строки 20–40

```
22 Объявляет — TSharedRef<FContentBrowserDataDragDropOp> Operation = MakeShared<FContentBrowserDataDragDropOp>();
24 Вызывает Operation->Init(MoveTemp(InDraggedItems))
25 Записывает в Operation->FolderBrushName значение InThumbnailOverrideParams.FolderBrushName
26 Записывает в Operation->FolderShadowBrushName значение InThumbnailOverrideParams.FolderShadowBrushName
27 Записывает в Operation->FolderColorOverride значение InThumbnailOverrideParams.FolderColorOverride
29 Если (Operation->ShouldOverrideThumbnailWidget())
31   Объявляет — const TSharedPtr<SWidget> CustomThumbnailWidget = Operation->GetFolderWidgetDragAndDrop();
32   Если (CustomThumbnailWidget && CustomThumbnailWidget.IsValid())
34     Вызывает Operation->SetCustomThumbnailWidget(CustomThumbnailWidget.ToSharedRef())
38 Вызывает Operation->Construct()
39 Возвращает Operation
```

<a id="sym-1019532"></a>

## FContentBrowserDataDragDropOp::Legacy_New

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 42 · function

```
TSharedRef<FContentBrowserDataDragDropOp> FContentBrowserDataDragDropOp::Legacy_New(TArrayView<const FAssetData> InAssetData,TArrayView<const FString> InAssetPaths,UActorFactory * InActorFactory)
```

AST · строки 42–50

```
44 Объявляет — TSharedRef<FContentBrowserDataDragDropOp> Operation = MakeShared<FContentBrowserDataDragDropOp>();
46 Вызывает Operation->LegacyInit(InAssetData, InAssetPaths, InActorFactory)
48 Вызывает Operation->Construct()
49 Возвращает Operation
```

<a id="sym-1019533"></a>

## FContentBrowserDataDragDropOp::Init

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 52 · function

```
void FContentBrowserDataDragDropOp::Init(TArrayView<const FContentBrowserItem> InDraggedItems)
```

AST · строки 52–85

```
54 Вызывает DraggedItems.Append(InDraggedItems.GetData(), InDraggedItems.Num())
56 Объявляет — TArray<FAssetData> DraggedAssets;
57 Объявляет — TArray<FString> DraggedPackagePaths;
59 Перебор — for (const FContentBrowserItem& DraggedItem : DraggedItems)
61   Если (DraggedItem.IsFile())
63     Вызывает DraggedFiles.Add(DraggedItem)
65     Объявляет — FAssetData ItemAssetData;
66     Если (DraggedItem.Legacy_TryGetAssetData(ItemAssetData) && !ItemAssetData.IsRedirector())
68       Вызывает DraggedAssets.Add(MoveTemp(ItemAssetData))
72   Если (DraggedItem.IsFolder())
74     Вызывает DraggedFolders.Add(DraggedItem)
76     Объявляет — FName ItemPackagePath;
77     Если (DraggedItem.Legacy_TryGetPackagePath(ItemPackagePath))
79       Вызывает DraggedPackagePaths.Add(ItemPackagePath.ToString())
84 Вызывает FAssetDragDropOp::Init(MoveTemp(DraggedAssets), MoveTemp(DraggedPackagePaths), nullptr)
```

<a id="sym-1019534"></a>

## FContentBrowserDataDragDropOp::LegacyInit

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 87 · function

```
void FContentBrowserDataDragDropOp::LegacyInit(TArrayView<const FAssetData> InAssetData,TArrayView<const FString> InAssetPaths,UActorFactory * InActorFactory)
```

AST · строки 87–130

```
89 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = GEditor->GetEditorSubsystem<UContentBrowserDataSubsystem>();
91 Перебор — for (const FAssetData& Asset : InAssetData)
93   Объявляет — TArray<FName, TInlineAllocator<2>> VirtualAssetPaths;
94   Вызывает ContentBrowserData->Legacy_TryConvertAssetDataToVirtualPaths(Asset, /*bUseFolderPaths*/false, [&VirtualAssetPaths](FName InPath) { VirtualAssetPaths.Add(InPath); return true; })
100   Перебор — for (const FName& VirtualAssetPath : VirtualAssetPaths)
102     Объявляет — FContentBrowserItem AssetItem = ContentBrowserData->GetItemAtPath(VirtualAssetPath, EContentBrowserItemTypeFilter::IncludeFiles);
103     Если (AssetItem.IsValid())
105       Вызывает DraggedItems.Add(MoveTemp(AssetItem))
110 Перебор — for (const FString& Path : InAssetPaths)
112   Объявляет — TArray<FName, TInlineAllocator<2>> VirtualFolderPaths;
113   Вызывает ContentBrowserData->Legacy_TryConvertPackagePathToVirtualPaths(*Path, [&VirtualFolderPaths](FName InPath) { VirtualFolderPaths.Add(InPath); return true; })
119   Перебор — for (const FName& VirtualFolderPath : VirtualFolderPaths)
121     Объявляет — FContentBrowserItem FolderItem = ContentBrowserData->GetItemAtPath(VirtualFolderPath, EContentBrowserItemTypeFilter::IncludeFolders);
122     Если (FolderItem.IsValid())
124       Вызывает DraggedItems.Add(MoveTemp(FolderItem))
129 Вызывает FAssetDragDropOp::Init(TArray<FAssetData>(InAssetData), TArray<FString>(InAssetPaths), InActorFactory)
```

<a id="sym-1019535"></a>

## FContentBrowserDataDragDropOp::LegacyInit::__anon77a276a90102

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 95 · function

```
FContentBrowserDataDragDropOp::LegacyInit::__anon77a276a90102(FName InPath)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — [&VirtualAssetPaths]
96 Вызывает VirtualAssetPaths.Add(InPath)
97 Возвращает true
```

<a id="sym-1019536"></a>

## FContentBrowserDataDragDropOp::LegacyInit::__anon77a276a90202

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 114 · function

```
FContentBrowserDataDragDropOp::LegacyInit::__anon77a276a90202(FName InPath)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [&VirtualFolderPaths]
115 Вызывает VirtualFolderPaths.Add(InPath)
116 Возвращает true
```

<a id="sym-1019537"></a>

## FContentBrowserDataDragDropOp::InitThumbnail

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 132 · function

```
void FContentBrowserDataDragDropOp::InitThumbnail()
```

AST · строки 132–148

```
134 Если (DraggedFiles.Num() > 0 && ThumbnailSize > 0)
137   Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), ThumbnailSize, ThumbnailSize, UThumbnailManager::Get().GetSharedThumbnailPool())
138   Если (DraggedFiles[0].UpdateThumbnail(*AssetThumbnail))
141     Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
143   Иначе
145     Вызывает AssetThumbnail.Reset()
```

<a id="sym-1019538"></a>

## FContentBrowserDataDragDropOp::HasFiles

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 150 · function

```
bool FContentBrowserDataDragDropOp::HasFiles() const
```

AST · строки 150–153

```
152 Возвращает DraggedFiles.Num() > 0
```

<a id="sym-1019539"></a>

## FContentBrowserDataDragDropOp::HasFolders

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 155 · function

```
bool FContentBrowserDataDragDropOp::HasFolders() const
```

AST · строки 155–158

```
157 Возвращает DraggedFolders.Num() > 0
```

<a id="sym-1019540"></a>

## FContentBrowserDataDragDropOp::GetTotalCount

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 160 · function

```
int32 FContentBrowserDataDragDropOp::GetTotalCount() const
```

Возвращает результат DraggedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает DraggedItems.Num()
```

<a id="sym-1019541"></a>

## FContentBrowserDataDragDropOp::GetFirstItemText

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 165 · function

```
FText FContentBrowserDataDragDropOp::GetFirstItemText() const
```

AST · строки 165–179

```
167 Если (DraggedFiles.Num() > 0)
169   Возвращает DraggedFiles[0].GetDisplayName()
172 Если (DraggedFolders.Num() > 0)
174   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = GEditor->GetEditorSubsystem<UContentBrowserDataSubsystem>();
175   Возвращает ContentBrowserData->ConvertVirtualPathToDisplay(DraggedFolders[0])
178 Возвращает FText::GetEmpty()
```

<a id="sym-1019542"></a>

## FContentBrowserDataDragDropOp::ShouldOverrideThumbnailWidget

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 181 · function

```
bool FContentBrowserDataDragDropOp::ShouldOverrideThumbnailWidget() const
```

AST · строки 181–184

```
183 Возвращает HasFolders() && DraggedFiles.IsEmpty()
```

<a id="sym-1019543"></a>

## FContentBrowserDataDragDropOp::GetFolderWidget

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 186 · function

```
TSharedPtr<SWidget> FContentBrowserDataDragDropOp::GetFolderWidget() const
```

AST · строки 186–203

```
188 Объявляет — const FSlateBrush* FolderBrush = FAppStyle::GetOptionalBrush(FolderBrushName, nullptr, FAppStyle::GetBrush("ContentBrowser.ListViewFolderIcon"));
189 Объявляет — const FSlateBrush* FolderShadowBrush = FAppStyle::GetOptionalBrush(FolderShadowBrushName, nullptr , FAppStyle::GetBrush("ContentBrowser.FolderItem.DropShadow"));
191 Если (FolderBrush && FolderShadowBrush)
193   Возвращает SNew(SBorder) .BorderImage(FolderShadowBrush) .Padding(FMargin(0,0,2.0f,2.0f)) [ SNew(SImage) .Image(FAppStyle::GetBrush(FolderBrushName)) .ColorAndOpacity(FolderColorOverride) ]
202 Возвращает nullptr
```

<a id="sym-1019544"></a>

## FContentBrowserDataDragDropOp::GetFolderWidgetDragAndDrop

Source/Editor/ContentBrowserData/Private/ContentBrowserDataDragDropOp.cpp, строка 205 · function

```
TSharedPtr<SWidget> FContentBrowserDataDragDropOp::GetFolderWidgetDragAndDrop() const
```

AST · строки 205–231

```
207 Объявляет — const TSharedPtr<SWidget> FolderWidget = GetFolderWidget();
209 Если (!FolderWidget || !FolderWidget.IsValid())
211   Возвращает nullptr
214 Объявляет — static const FMargin FolderBoxPadding = FMargin(3.f, 4.f, 1.f, 0.f);
215 Объявляет — static constexpr float FolderSize = 60.f;
217 Возвращает SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.ThumbnailDragDropBackground")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(FolderSize) .HeightOverride(FolderSize) .Padding(FolderBoxPadding) [ FolderWidget.ToSharedRef() ] ]
```

<a id="sym-1019545"></a>

## FContentBrowserDataFilterList::FContentBrowserDataFilterList

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 10 · function

```
FContentBrowserDataFilterList::FContentBrowserDataFilterList(const FContentBrowserDataFilterList & InOther)
```

Передаёт управление SetTo с аргументами InOther. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает SetTo(InOther)
```

<a id="sym-1019546"></a>

## FContentBrowserDataFilterList::operator =

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 15 · function

```
FContentBrowserDataFilterList & FContentBrowserDataFilterList::operator =(const FContentBrowserDataFilterList & InOther)
```

Границы Ctags · строки 15–22

```
17 Если (this != &InOther)
19   Вызывает SetTo(InOther)
21 Возвращает *this
```

<a id="sym-1019547"></a>

## FContentBrowserDataFilterList::GetFilterTypes

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 24 · function

```
TArray<const UScriptStruct * > FContentBrowserDataFilterList::GetFilterTypes() const
```

AST · строки 24–33

```
26 Объявляет — TArray<const UScriptStruct*> Types;
27 Вызывает Types.Reserve(TypedFilters.Num())
28 Перебор — for (const FStructOnScope& Filter : TypedFilters)
30   Вызывает Types.Add(CastChecked<const UScriptStruct>(Filter.GetStruct()))
32 Возвращает Types
```

<a id="sym-1019548"></a>

## FContentBrowserDataFilterList::FindOrAddFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 35 · function

```
void * FContentBrowserDataFilterList::FindOrAddFilter(const UScriptStruct * InFilterType)
```

AST · строки 35–46

```
37 Вызывает check(InFilterType)
39 Если (void* FilterData = const_cast<void*>(FindFilter(InFilterType)))
41   Возвращает FilterData
44 Объявляет — FStructOnScope& Filter = TypedFilters.Emplace_GetRef(InFilterType);
45 Возвращает Filter.GetStructMemory()
```

<a id="sym-1019549"></a>

## FContentBrowserDataFilterList::SetFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 48 · function

```
void FContentBrowserDataFilterList::SetFilter(const UScriptStruct * InFilterType,const void * InFilterData)
```

AST · строки 48–53

```
50 Объявляет — void* FilterData = FindOrAddFilter(InFilterType);
51 Вызывает check(FilterData && InFilterData)
52 Вызывает InFilterType->CopyScriptStruct(FilterData, InFilterData)
```

<a id="sym-1019550"></a>

## FContentBrowserDataFilterList::FindFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 55 · function

```
const void * FContentBrowserDataFilterList::FindFilter(const UScriptStruct * InFilterType) const
```

AST · строки 55–68

```
57 Вызывает check(InFilterType)
59 Перебор — for (const FStructOnScope& Filter : TypedFilters)
61   Если (Filter.GetStruct() == InFilterType)
63     Возвращает Filter.GetStructMemory()
67 Возвращает nullptr
```

<a id="sym-1019551"></a>

## FContentBrowserDataFilterList::RemoveFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 70 · function

```
void FContentBrowserDataFilterList::RemoveFilter(const UScriptStruct * InFilterType)
```

AST · строки 70–82

```
72 Вызывает check(InFilterType)
74 Цикл — for (auto FilterIt = TypedFilters.CreateIterator(); FilterIt; ++FilterIt)
76   Если (FilterIt->GetStruct() == InFilterType)
78     Вызывает FilterIt.RemoveCurrent()
79     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1019552"></a>

## FContentBrowserDataFilterList::ClearFilters

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 84 · function

```
void FContentBrowserDataFilterList::ClearFilters()
```

Передаёт управление TypedFilters.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает TypedFilters.Reset()
```

<a id="sym-1019553"></a>

## FContentBrowserDataFilterList::SetTo

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 89 · function

```
void FContentBrowserDataFilterList::SetTo(const FContentBrowserDataFilterList & InOther)
```

AST · строки 89–99

```
91 Вызывает TypedFilters.Reset(InOther.TypedFilters.Num())
92 Перебор — for (const FStructOnScope& OtherFilter : InOther.TypedFilters)
94   Объявляет — const UScriptStruct* ScriptStructPtr = CastChecked<UScriptStruct>(OtherFilter.GetStruct());
96   Объявляет — FStructOnScope& Filter = TypedFilters.Emplace_GetRef(ScriptStructPtr);
97   Вызывает ScriptStructPtr->CopyScriptStruct(Filter.GetStructMemory(), OtherFilter.GetStructMemory())
```

<a id="sym-1019554"></a>

## FContentBrowserDataFilterCacheIDOwner::Initialaze

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 101 · function

```
void FContentBrowserDataFilterCacheIDOwner::Initialaze(UContentBrowserDataSubsystem * InContentBrowserDataSubsystem)
```

AST · строки 101–112

```
103 Если (DataSource != InContentBrowserDataSubsystem)
105   Вызывает ClearCachedData()
107   Если (InContentBrowserDataSubsystem)
109     Вызывает UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::InitializeCacheIDOwner(*InContentBrowserDataSubsystem, *this)
```

<a id="sym-1019555"></a>

## FContentBrowserDataFilterCacheIDOwner::RemoveUnusedCachedData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 114 · function

```
void FContentBrowserDataFilterCacheIDOwner::RemoveUnusedCachedData(TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter) const
```

AST · строки 114–123

```
116 Если (const UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = DataSource.Get())
118   Вызывает UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::RemoveUnusedCachedData(*ContentBrowserDataSubsystem, *this, InVirtualPathsInUse, DataFilter)
```

<a id="sym-1019556"></a>

## FContentBrowserDataFilterCacheIDOwner::ClearCachedData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 125 · function

```
void FContentBrowserDataFilterCacheIDOwner::ClearCachedData() const
```

AST · строки 125–131

```
127 Если (const UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = DataSource.Get())
129   Вызывает UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::ClearCachedData(*ContentBrowserDataSubsystem, *this)
```

<a id="sym-1019557"></a>

## FContentBrowserDataFilterCacheIDOwner::Reset

Source/Editor/ContentBrowserData/Private/ContentBrowserDataFilter.cpp, строка 133 · function

```
void FContentBrowserDataFilterCacheIDOwner::Reset()
```

AST · строки 133–138

```
135 Вызывает ClearCachedData()
136 Записывает в ID значение INDEX_NONE
137 Вызывает DataSource.Reset()
```

<a id="sym-1019558"></a>

## ContentBrowserDataLegacyBridge::OnCreateNewAsset

Source/Editor/ContentBrowserData/Private/ContentBrowserDataLegacyBridge.cpp, строка 10 · function

```
FOnCreateNewAsset & ContentBrowserDataLegacyBridge::OnCreateNewAsset()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FOnCreateNewAsset OnCreateNewAssetDelegate;
13 Возвращает OnCreateNewAssetDelegate
```

<a id="sym-1019559"></a>

## FContentBrowserDataModule::GetSubsystem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataModule.cpp, строка 12 · function

```
UContentBrowserDataSubsystem * FContentBrowserDataModule::GetSubsystem() const
```

AST · строки 12–15

```
14 Возвращает GEditor ? GEditor->GetEditorSubsystem<UContentBrowserDataSubsystem>() : nullptr
```

<a id="sym-1019560"></a>

## IMPLEMENT_MODULE

Source/Editor/ContentBrowserData/Private/ContentBrowserDataModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FContentBrowserDataModule,ContentBrowserData)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1019561"></a>

## UContentBrowserDataSource::GetModularFeatureTypeName

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 25 · function

```
FName UContentBrowserDataSource::GetModularFeatureTypeName()
```

AST · строки 25–29

```
27 Объявляет — static const FName ModularFeatureTypeName = "ContentBrowserDataSource";
28 Возвращает ModularFeatureTypeName
```

<a id="sym-1019562"></a>

## UContentBrowserDataSource::RegisterDataSource

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 31 · function

```
void UContentBrowserDataSource::RegisterDataSource()
```

AST · строки 31–34

```
33 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureTypeName(), this)
```

<a id="sym-1019563"></a>

## UContentBrowserDataSource::UnregisterDataSource

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 36 · function

```
void UContentBrowserDataSource::UnregisterDataSource()
```

AST · строки 36–39

```
38 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureTypeName(), this)
```

<a id="sym-1019564"></a>

## UContentBrowserDataSource::Initialize

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 41 · function

```
void UContentBrowserDataSource::Initialize(const bool InAutoRegister)
```

AST · строки 41–49

```
43 Записывает в bIsInitialized значение true
45 Если (InAutoRegister)
47   Вызывает RegisterDataSource()
```

<a id="sym-1019565"></a>

## UContentBrowserDataSource::Shutdown

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 51 · function

```
void UContentBrowserDataSource::Shutdown()
```

AST · строки 51–56

```
53 Вызывает UnregisterDataSource()
55 Записывает в bIsInitialized значение false
```

<a id="sym-1019566"></a>

## UContentBrowserDataSource::BeginDestroy

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 58 · function

```
void UContentBrowserDataSource::BeginDestroy()
```

AST · строки 58–63

```
60 Вызывает Shutdown()
62 Вызывает Super::BeginDestroy()
```

<a id="sym-1019567"></a>

## UContentBrowserDataSource::SetDataSink

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 65 · function

```
void UContentBrowserDataSource::SetDataSink(IContentBrowserItemDataSink * InDataSink)
```

AST · строки 65–75

```
67 Если (InDataSink && (InDataSink != DataSink))
69   Вызывает SetVirtualPathTreeNeedsRebuild()
72 Записывает в DataSink значение InDataSink
74 Вызывает RefreshVirtualPathTreeIfNeeded()
```

<a id="sym-1019568"></a>

## UContentBrowserDataSource::IsInitialized

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 77 · function

```
bool UContentBrowserDataSource::IsInitialized() const
```

AST · строки 77–80

```
79 Возвращает bIsInitialized
```

<a id="sym-1019569"></a>

## UContentBrowserDataSource::Tick

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 82 · function

```
void UContentBrowserDataSource::Tick(const float InDeltaTime)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1019570"></a>

## UContentBrowserDataSource::BuildRootPathVirtualTree

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 86 · function

```
void UContentBrowserDataSource::BuildRootPathVirtualTree()
```

AST · строки 86–92

```
88 Вызывает RootPathVirtualTree.Reset()
89 Записывает в VirtualPathTreeRulesCachedState.bShowAllFolder значение GetDefault<UContentBrowserSettings>()->bShowAllFolder
90 Записывает в VirtualPathTreeRulesCachedState.bOrganizeFolders значение GetDefault<UContentBrowserSettings>()->bOrganizeFolders
91 Записывает в bVirtualPathTreeNeedsRebuild значение false
```

<a id="sym-1019571"></a>

## UContentBrowserDataSource::SetVirtualPathTreeNeedsRebuild

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 94 · function

```
void UContentBrowserDataSource::SetVirtualPathTreeNeedsRebuild()
```

Выполняет присваивание bVirtualPathTreeNeedsRebuild из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в bVirtualPathTreeNeedsRebuild значение true
```

<a id="sym-1019572"></a>

## UContentBrowserDataSource::RefreshVirtualPathTreeIfNeeded

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 99 · function

```
void UContentBrowserDataSource::RefreshVirtualPathTreeIfNeeded()
```

AST · строки 99–107

```
101 Если (bVirtualPathTreeNeedsRebuild || GetDefault<UContentBrowserSettings>()->bShowAllFolder != VirtualPathTreeRulesCachedState.bShowAllFolder || GetDefault<UContentBrowserSettings>()->bOrganizeFolders != VirtualPathTreeRulesCachedState.bOrganizeFolders)
105   Вызывает BuildRootPathVirtualTree()
```

<a id="sym-1019573"></a>

## UContentBrowserDataSource::IsVirtualPathUnderMountRoot

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 109 · function

```
bool UContentBrowserDataSource::IsVirtualPathUnderMountRoot(const FName InPath) const
```

AST · строки 109–113

```
111 Объявляет — FName ConvertedPath;
112 Возвращает TryConvertVirtualPath(InPath, ConvertedPath) != EContentBrowserPathType::None
```

<a id="sym-1019574"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 115 · function

```
EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FStringView InPath,FStringBuilderBase & OutPath) const
```

Возвращает результат RootPathVirtualTree.TryConvertVirtualPathToInternal с аргументами InPath, OutPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает RootPathVirtualTree.TryConvertVirtualPathToInternal(InPath, OutPath)
```

<a id="sym-1019575"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 120 · function

```
EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FStringView InPath,FString & OutPath) const
```

Возвращает результат RootPathVirtualTree.TryConvertVirtualPathToInternal с аргументами InPath, OutPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает RootPathVirtualTree.TryConvertVirtualPathToInternal(InPath, OutPath)
```

<a id="sym-1019576"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 125 · function

```
EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FName InPath,FName & OutPath) const
```

Возвращает результат RootPathVirtualTree.TryConvertVirtualPathToInternal с аргументами InPath, OutPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает RootPathVirtualTree.TryConvertVirtualPathToInternal(InPath, OutPath)
```

<a id="sym-1019577"></a>

## UContentBrowserDataSource::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 130 · function

```
bool UContentBrowserDataSource::TryConvertVirtualPathToInternal(const FName InPath,FName & OutInternalPath)
```

AST · строки 130–139

```
132 Если (TryConvertVirtualPath(InPath, OutInternalPath) == EContentBrowserPathType::Internal)
134   Возвращает true
137 Записывает в OutInternalPath значение NAME_None
138 Возвращает false
```

<a id="sym-1019578"></a>

## UContentBrowserDataSource::TryConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 141 · function

```
bool UContentBrowserDataSource::TryConvertInternalPathToVirtual(const FName InInternalPath,FName & OutPath)
```

AST · строки 141–157

```
143 Объявляет — static const FName RootPath = "/";
146 Если (InInternalPath.IsNone() || InInternalPath == RootPath || !DataSink)
148   Записывает в OutPath значение InInternalPath
149   Возвращает true
152 Объявляет — FNameBuilder OutPathBuffer;
153 Вызывает DataSink->ConvertInternalPathToVirtual(FNameBuilder(InInternalPath), OutPathBuffer)
154 Записывает в OutPath значение FName(OutPathBuffer)
156 Возвращает true
```

<a id="sym-1019579"></a>

## UContentBrowserDataSource::RemoveUnusedCachedFilterData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 159 · function

```
void UContentBrowserDataSource::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-1019580"></a>

## UContentBrowserDataSource::ClearCachedFilterData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 163 · function

```
void UContentBrowserDataSource::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-1019581"></a>

## UContentBrowserDataSource::RootPathAdded

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 167 · function

```
void UContentBrowserDataSource::RootPathAdded(const FStringView InInternalPath)
```

AST · строки 167–199

```
170 Объявляет — FStringView Path(InInternalPath);
171 Если (Path.Len() > 1 && Path[Path.Len() - 1] == TEXT('/'))
173   Вызывает Path.LeftChopInline(1)
177 Объявляет — int32 SecondSlashIndex = INDEX_NONE;
178 Если (Path.Len() > 1 && Path.RightChop(1).FindChar(TEXT('/'), SecondSlashIndex))
180   Объявляет — const FStringView FirstPath = Path.Left(SecondSlashIndex + 1);
182   Объявляет — FName FirstParentVirtualPath;
183   Вызывает TryConvertInternalPathToVirtual(FName(FirstPath), FirstParentVirtualPath)
185   Объявляет — bool bIsFullyVirtual = false;
186   Если (RootPathVirtualTree.PathExists(FirstParentVirtualPath, bIsFullyVirtual))
188     Если (bIsFullyVirtual == false)
190       Завершает вызов без значения
195 Объявляет — FName VirtualPath;
196 Объявляет — FName PathFName(Path);
197 Вызывает TryConvertInternalPathToVirtual(PathFName, VirtualPath)
198 Вызывает RootPathVirtualTree.CachePath(VirtualPath, PathFName, [](FName AddedPath){})
```

<a id="sym-1019582"></a>

## UContentBrowserDataSource::RootPathAdded::__anon19d2ee480102

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 198 · function

```
UContentBrowserDataSource::RootPathAdded::__anon19d2ee480102(FName AddedPath)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Пустое тело функции.
```

<a id="sym-1019583"></a>

## UContentBrowserDataSource::RootPathRemoved

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 201 · function

```
void UContentBrowserDataSource::RootPathRemoved(const FStringView InInternalPath)
```

AST · строки 201–213

```
204 Объявляет — FStringView Path(InInternalPath);
205 Если (Path.Len() > 1 && Path[Path.Len() - 1] == TEXT('/'))
207   Вызывает Path.LeftChopInline(1)
210 Объявляет — FName VirtualPath;
211 Вызывает TryConvertInternalPathToVirtual(FName(Path), VirtualPath)
212 Вызывает RootPathVirtualTree.RemovePath(VirtualPath, [](FName RemovedPath){})
```

<a id="sym-1019584"></a>

## UContentBrowserDataSource::RootPathRemoved::__anon19d2ee480202

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 212 · function

```
UContentBrowserDataSource::RootPathRemoved::__anon19d2ee480202(FName RemovedPath)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Пустое тело функции.
```

<a id="sym-1019585"></a>

## UContentBrowserDataSource::CompileFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 215 · function

```
void UContentBrowserDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

AST · строки 215–217

```
216 Пустое тело функции.
```

<a id="sym-1019586"></a>

## UContentBrowserDataSource::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 219 · function

```
void UContentBrowserDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-1019587"></a>

## UContentBrowserDataSource::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 223 · function

```
void UContentBrowserDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

AST · строки 223–227

```
226 Вызывает EnumerateItemsMatchingFilter(InFilter, [&InSink](FContentBrowserItemData&& Item) { return InSink.ProduceItem(MoveTemp(Item)); })
```

<a id="sym-1019588"></a>

## UContentBrowserDataSource::EnumerateItemsMatchingFilter::__anon19d2ee480302

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 226 · function

```
UContentBrowserDataSource::EnumerateItemsMatchingFilter::__anon19d2ee480302(FContentBrowserItemData&& Item)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [&InSink]
226 Возвращает InSink.ProduceItem(MoveTemp(Item))
```

<a id="sym-1019589"></a>

## UContentBrowserDataSource::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 229 · function

```
void UContentBrowserDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-1019590"></a>

## UContentBrowserDataSource::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 233 · function

```
void UContentBrowserDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

AST · строки 233–236

```
235 Вызывает EnumerateItemsAtPath(InPath, InItemTypeFilter, [&InSink](FContentBrowserItemData&& Item) { return InSink.ProduceItem(MoveTemp(Item)); })
```

<a id="sym-1019591"></a>

## UContentBrowserDataSource::EnumerateItemsAtPath::__anon19d2ee480402

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 235 · function

```
UContentBrowserDataSource::EnumerateItemsAtPath::__anon19d2ee480402(FContentBrowserItemData&& Item)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [&InSink]
235 Возвращает InSink.ProduceItem(MoveTemp(Item))
```

<a id="sym-1019592"></a>

## UContentBrowserDataSource::EnumerateItemsAtPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 238 · function

```
bool UContentBrowserDataSource::EnumerateItemsAtPaths(const TArrayView<FContentBrowserItemPath> InPaths,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–241

```
240 Возвращает true
```

<a id="sym-1019593"></a>

## UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 243 · function

```
void UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 243–245

```
244 Пустое тело функции.
```

<a id="sym-1019594"></a>

## UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 247 · function

```
void UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

AST · строки 247–250

```
249 Вызывает EnumerateItemsAtUserProvidedPath(InPath, InItemTypeFilter, [&InSink](FContentBrowserItemData&& Item) { return InSink.ProduceItem(MoveTemp(Item)); })
```

<a id="sym-1019595"></a>

## UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath::__anon19d2ee480502

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 249 · function

```
UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath::__anon19d2ee480502(FContentBrowserItemData&& Item)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [&InSink]
249 Возвращает InSink.ProduceItem(MoveTemp(Item))
```

<a id="sym-1019596"></a>

## UContentBrowserDataSource::EnumerateItemsForObjects

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 252 · function

```
bool UContentBrowserDataSource::EnumerateItemsForObjects(const TArrayView<UObject * > InObjects,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–255

```
254 Возвращает true
```

<a id="sym-1019597"></a>

## UContentBrowserDataSource::GetAliasesForPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 257 · function

```
TArray<FContentBrowserItemPath> UContentBrowserDataSource::GetAliasesForPath(const FSoftObjectPath & InInternalPath) const
```

AST · строки 257–260

```
259 Возвращает TArray<FContentBrowserItemPath>()
```

<a id="sym-1019598"></a>

## UContentBrowserDataSource::GetItemAliasedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 262 · function

```
bool UContentBrowserDataSource::GetItemAliasedPath(const FContentBrowserItemData & InItemData,FSoftObjectPath & OutObjectPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–265

```
264 Возвращает false
```

<a id="sym-1019599"></a>

## UContentBrowserDataSource::GetAliasesForPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 267 · function

```
TArray<FContentBrowserItemPath> UContentBrowserDataSource::GetAliasesForPath(FName InInternalPath) const
```

AST · строки 267–270

```
269 Возвращает GetAliasesForPath(FSoftObjectPath(InInternalPath.ToString()))
```

<a id="sym-1019600"></a>

## UContentBrowserDataSource::IsDiscoveringItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 272 · function

```
bool UContentBrowserDataSource::IsDiscoveringItems(FText * OutStatus)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 272–275

```
274 Возвращает false
```

<a id="sym-1019601"></a>

## UContentBrowserDataSource::PrioritizeSearchPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 277 · function

```
bool UContentBrowserDataSource::PrioritizeSearchPath(const FName InPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 277–280

```
279 Возвращает false
```

<a id="sym-1019602"></a>

## UContentBrowserDataSource::IsFolderVisible

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 282 · function

```
bool UContentBrowserDataSource::IsFolderVisible(const FName Path,const EContentBrowserIsFolderVisibleFlags Flags,const FContentBrowserFolderContentsFilter & ContentsFilter)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 282–285

```
284 Возвращает true
```

<a id="sym-1019603"></a>

## UContentBrowserDataSource::CanCreateFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 287 · function

```
bool UContentBrowserDataSource::CanCreateFolder(const FName InPath,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–290

```
289 Возвращает false
```

<a id="sym-1019604"></a>

## UContentBrowserDataSource::CreateFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 292 · function

```
bool UContentBrowserDataSource::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 292–295

```
294 Возвращает false
```

<a id="sym-1019605"></a>

## UContentBrowserDataSource::DoesItemPassFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 297 · function

```
bool UContentBrowserDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 297–300

```
299 Возвращает false
```

<a id="sym-1019606"></a>

## UContentBrowserDataSource::ConvertItemForFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 302 · function

```
bool UContentBrowserDataSource::ConvertItemForFilter(FContentBrowserItemData & Item,const FContentBrowserDataCompiledFilter & InFilter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–305

```
304 Возвращает false
```

<a id="sym-1019607"></a>

## UContentBrowserDataSource::GetItemAttribute

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 307 · function

```
bool UContentBrowserDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 307–310

```
309 Возвращает false
```

<a id="sym-1019608"></a>

## UContentBrowserDataSource::GetItemAttributes

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 312 · function

```
bool UContentBrowserDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–315

```
314 Возвращает false
```

<a id="sym-1019609"></a>

## UContentBrowserDataSource::GetItemPhysicalPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 317 · function

```
bool UContentBrowserDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–320

```
319 Возвращает false
```

<a id="sym-1019610"></a>

## UContentBrowserDataSource::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 322 · function

```
bool UContentBrowserDataSource::GetItemAssetAccessSpecifier(const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 322–325

```
324 Возвращает false
```

<a id="sym-1019611"></a>

## UContentBrowserDataSource::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 327 · function

```
bool UContentBrowserDataSource::CanModifyItemAssetAccessSpecifier(const FContentBrowserItemData & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 327–330

```
329 Возвращает false
```

<a id="sym-1019612"></a>

## UContentBrowserDataSource::IsItemDirty

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 332 · function

```
bool UContentBrowserDataSource::IsItemDirty(const FContentBrowserItemData & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 332–335

```
334 Возвращает false
```

<a id="sym-1019613"></a>

## UContentBrowserDataSource::CanEditItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 337 · function

```
bool UContentBrowserDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 337–340

```
339 Возвращает false
```

<a id="sym-1019614"></a>

## UContentBrowserDataSource::EditItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 342 · function

```
bool UContentBrowserDataSource::EditItem(const FContentBrowserItemData & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–345

```
344 Возвращает false
```

<a id="sym-1019615"></a>

## UContentBrowserDataSource::BulkEditItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 347 · function

```
bool UContentBrowserDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 347–355

```
349 Объявляет — bool bSuccess = false;
350 Перебор — for (const FContentBrowserItemData& Item : InItems)
352   Обновляет bSuccess операцией |= с EditItem(Item)
354 Возвращает bSuccess
```

<a id="sym-1019616"></a>

## UContentBrowserDataSource::CanViewItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 357 · function

```
bool UContentBrowserDataSource::CanViewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 357–360

```
359 Возвращает false
```

<a id="sym-1019617"></a>

## UContentBrowserDataSource::ViewItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 362 · function

```
bool UContentBrowserDataSource::ViewItem(const FContentBrowserItemData & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 362–365

```
364 Возвращает false
```

<a id="sym-1019618"></a>

## UContentBrowserDataSource::BulkViewItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 367 · function

```
bool UContentBrowserDataSource::BulkViewItems(TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 367–375

```
369 Объявляет — bool bSuccess = false;
370 Перебор — for (const FContentBrowserItemData& Item : InItems)
372   Обновляет bSuccess операцией |= с ViewItem(Item)
374 Возвращает bSuccess
```

<a id="sym-1019619"></a>

## UContentBrowserDataSource::CanPreviewItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 377 · function

```
bool UContentBrowserDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 377–380

```
379 Возвращает false
```

<a id="sym-1019620"></a>

## UContentBrowserDataSource::PreviewItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 382 · function

```
bool UContentBrowserDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 382–385

```
384 Возвращает false
```

<a id="sym-1019621"></a>

## UContentBrowserDataSource::BulkPreviewItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 387 · function

```
bool UContentBrowserDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 387–395

```
389 Объявляет — bool bSuccess = false;
390 Перебор — for (const FContentBrowserItemData& Item : InItems)
392   Обновляет bSuccess операцией |= с PreviewItem(Item)
394 Возвращает bSuccess
```

<a id="sym-1019622"></a>

## UContentBrowserDataSource::CanDuplicateItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 397 · function

```
bool UContentBrowserDataSource::CanDuplicateItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 397–400

```
399 Возвращает false
```

<a id="sym-1019623"></a>

## UContentBrowserDataSource::DuplicateItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 402 · function

```
bool UContentBrowserDataSource::DuplicateItem(const FContentBrowserItemData & InItem,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 402–405

```
404 Возвращает false
```

<a id="sym-1019624"></a>

## UContentBrowserDataSource::BulkDuplicateItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 407 · function

```
bool UContentBrowserDataSource::BulkDuplicateItems(TArrayView<const FContentBrowserItemData> InItems,TArray<FContentBrowserItemData> & OutNewItems)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 407–410

```
409 Возвращает false
```

<a id="sym-1019625"></a>

## UContentBrowserDataSource::CanSaveItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 412 · function

```
bool UContentBrowserDataSource::CanSaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–415

```
414 Возвращает false
```

<a id="sym-1019626"></a>

## UContentBrowserDataSource::SaveItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 417 · function

```
bool UContentBrowserDataSource::SaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–420

```
419 Возвращает false
```

<a id="sym-1019627"></a>

## UContentBrowserDataSource::BulkSaveItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 422 · function

```
bool UContentBrowserDataSource::BulkSaveItems(TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

AST · строки 422–430

```
424 Объявляет — bool bSuccess = false;
425 Перебор — for (const FContentBrowserItemData& Item : InItems)
427   Обновляет bSuccess операцией |= с SaveItem(Item, InSaveFlags)
429 Возвращает bSuccess
```

<a id="sym-1019628"></a>

## UContentBrowserDataSource::CanDeleteItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 432 · function

```
bool UContentBrowserDataSource::CanDeleteItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 432–435

```
434 Возвращает false
```

<a id="sym-1019629"></a>

## UContentBrowserDataSource::DeleteItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 437 · function

```
bool UContentBrowserDataSource::DeleteItem(const FContentBrowserItemData & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 437–440

```
439 Возвращает false
```

<a id="sym-1019630"></a>

## UContentBrowserDataSource::BulkDeleteItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 442 · function

```
bool UContentBrowserDataSource::BulkDeleteItems(TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 442–450

```
444 Объявляет — bool bSuccess = false;
445 Перебор — for (const FContentBrowserItemData& Item : InItems)
447   Обновляет bSuccess операцией |= с DeleteItem(Item)
449 Возвращает bSuccess
```

<a id="sym-1019631"></a>

## UContentBrowserDataSource::CanPrivatizeItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 452 · function

```
bool UContentBrowserDataSource::CanPrivatizeItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 452–455

```
454 Возвращает false
```

<a id="sym-1019632"></a>

## UContentBrowserDataSource::PrivatizeItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 457 · function

```
bool UContentBrowserDataSource::PrivatizeItem(const FContentBrowserItemData & InItem,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 457–460

```
459 Возвращает false
```

<a id="sym-1019633"></a>

## UContentBrowserDataSource::BulkPrivatizeItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 462 · function

```
bool UContentBrowserDataSource::BulkPrivatizeItems(TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

AST · строки 462–470

```
464 Объявляет — bool bSuccess = false;
465 Перебор — for (const FContentBrowserItemData& Item : InItems)
467   Обновляет bSuccess операцией |= с PrivatizeItem(Item, InAssetAccessSpecifier)
469 Возвращает bSuccess
```

<a id="sym-1019634"></a>

## UContentBrowserDataSource::CanRenameItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 472 · function

```
bool UContentBrowserDataSource::CanRenameItem(const FContentBrowserItemData & InItem,const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 472–475

```
474 Возвращает false
```

<a id="sym-1019635"></a>

## UContentBrowserDataSource::RenameItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 477 · function

```
bool UContentBrowserDataSource::RenameItem(const FContentBrowserItemData & InItem,const FString & InNewName,FContentBrowserItemData & OutNewItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 477–480

```
479 Возвращает false
```

<a id="sym-1019636"></a>

## UContentBrowserDataSource::CanCopyItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 482 · function

```
bool UContentBrowserDataSource::CanCopyItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 482–485

```
484 Возвращает false
```

<a id="sym-1019637"></a>

## UContentBrowserDataSource::CopyItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 487 · function

```
bool UContentBrowserDataSource::CopyItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 487–490

```
489 Возвращает false
```

<a id="sym-1019638"></a>

## UContentBrowserDataSource::BulkCopyItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 492 · function

```
bool UContentBrowserDataSource::BulkCopyItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 492–500

```
494 Объявляет — bool bSuccess = false;
495 Перебор — for (const FContentBrowserItemData& Item : InItems)
497   Обновляет bSuccess операцией |= с CopyItem(Item, InDestPath)
499 Возвращает bSuccess
```

<a id="sym-1019639"></a>

## UContentBrowserDataSource::CanMoveItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 502 · function

```
bool UContentBrowserDataSource::CanMoveItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 502–505

```
504 Возвращает false
```

<a id="sym-1019640"></a>

## UContentBrowserDataSource::MoveItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 507 · function

```
bool UContentBrowserDataSource::MoveItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 507–510

```
509 Возвращает false
```

<a id="sym-1019641"></a>

## UContentBrowserDataSource::BulkMoveItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 512 · function

```
bool UContentBrowserDataSource::BulkMoveItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 512–520

```
514 Объявляет — bool bSuccess = false;
515 Перебор — for (const FContentBrowserItemData& Item : InItems)
517   Обновляет bSuccess операцией |= с MoveItem(Item, InDestPath)
519 Возвращает bSuccess
```

<a id="sym-1019642"></a>

## UContentBrowserDataSource::AppendItemReference

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 522 · function

```
bool UContentBrowserDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 522–525

```
524 Возвращает false
```

<a id="sym-1019643"></a>

## UContentBrowserDataSource::AppendItemObjectPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 527 · function

```
bool UContentBrowserDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 527–530

```
529 Возвращает false
```

<a id="sym-1019644"></a>

## UContentBrowserDataSource::AppendItemPackageName

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 532 · function

```
bool UContentBrowserDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 532–535

```
534 Возвращает false
```

<a id="sym-1019645"></a>

## UContentBrowserDataSource::UpdateThumbnail

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 537 · function

```
bool UContentBrowserDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 537–540

```
539 Возвращает false
```

<a id="sym-1019646"></a>

## UContentBrowserDataSource::CreateCustomDragOperation

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 542 · function

```
TSharedPtr<FDragDropOperation> UContentBrowserDataSource::CreateCustomDragOperation(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 542–545

```
544 Возвращает nullptr
```

<a id="sym-1019647"></a>

## UContentBrowserDataSource::HandleDragEnterItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 547 · function

```
bool UContentBrowserDataSource::HandleDragEnterItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 547–550

```
549 Возвращает false
```

<a id="sym-1019648"></a>

## UContentBrowserDataSource::HandleDragOverItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 552 · function

```
bool UContentBrowserDataSource::HandleDragOverItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 552–555

```
554 Возвращает false
```

<a id="sym-1019649"></a>

## UContentBrowserDataSource::HandleDragLeaveItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 557 · function

```
bool UContentBrowserDataSource::HandleDragLeaveItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 557–560

```
559 Возвращает false
```

<a id="sym-1019650"></a>

## UContentBrowserDataSource::HandleDragDropOnItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 562 · function

```
bool UContentBrowserDataSource::HandleDragDropOnItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 562–565

```
564 Возвращает false
```

<a id="sym-1019651"></a>

## UContentBrowserDataSource::TryGetCollectionId

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 567 · function

```
bool UContentBrowserDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 567–570

```
569 Возвращает false
```

<a id="sym-1019652"></a>

## UContentBrowserDataSource::Legacy_TryGetPackagePath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 572 · function

```
bool UContentBrowserDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 572–575

```
574 Возвращает false
```

<a id="sym-1019653"></a>

## UContentBrowserDataSource::Legacy_TryGetAssetData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 577 · function

```
bool UContentBrowserDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 577–580

```
579 Возвращает false
```

<a id="sym-1019654"></a>

## UContentBrowserDataSource::Legacy_TryConvertPackagePathToVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 582 · function

```
bool UContentBrowserDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 582–585

```
584 Возвращает false
```

<a id="sym-1019655"></a>

## UContentBrowserDataSource::Legacy_TryConvertAssetDataToVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 587 · function

```
bool UContentBrowserDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 587–590

```
589 Возвращает false
```

<a id="sym-1019656"></a>

## UContentBrowserDataSource::QueueItemDataUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 592 · function

```
void UContentBrowserDataSource::QueueItemDataUpdate(FContentBrowserItemDataUpdate && InUpdate)
```

AST · строки 592–598

```
594 Если (DataSink)
596   Вызывает DataSink->QueueItemDataUpdate(MoveTemp(InUpdate))
```

<a id="sym-1019657"></a>

## UContentBrowserDataSource::NotifyItemDataRefreshed

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 600 · function

```
void UContentBrowserDataSource::NotifyItemDataRefreshed()
```

AST с фрагментами · строки 600–608

```
602 Если (DataSink)
604   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DataSink->NotifyItemDataRefreshed();
606   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1019658"></a>

## UContentBrowserDataSource::CreateVirtualFolderItem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSource.cpp, строка 610 · function

```
FContentBrowserItemData UContentBrowserDataSource::CreateVirtualFolderItem(const FName InFolderPath)
```

AST · строки 610–638

```
612 Объявляет — const FString FolderItemName = FPackageName::GetShortName(InFolderPath);
614 Объявляет — static const FName AllRootPath = "/All";
616 Объявляет — FText FolderDisplayNameOverride;
617 Если (InFolderPath == AllRootPath)
619   Записывает в FolderDisplayNameOverride значение LOCTEXT("AllFolderDisplayName", "All")
621 Иначе
621   Если (FolderItemName == TEXT("GameData"))
623     Записывает в FolderDisplayNameOverride значение LOCTEXT("GameDataFolderDisplayName", "Game Data")
625   Иначе
625     Если (FolderItemName == TEXT("EngineData"))
627       Записывает в FolderDisplayNameOverride значение LOCTEXT("EngineDataFolderDisplayName", "Engine")
630 Возвращает FContentBrowserItemData(this, EContentBrowserItemFlags::Type_Folder, InFolderPath, *FolderItemName, MoveTemp(FolderDisplayNameOverride), nullptr, FName() // Virtual folders have no internal path )
```

<a id="sym-1019659"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogContentBrowserDataSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1019660"></a>

## ContentBrowserDataSubsystem::__anon662278c60102

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 52 · function

```
ContentBrowserDataSubsystem::__anon662278c60102(const TArray<FString>& Args)
```

Лямбда AST · строки 52–60

```
51 Захват лямбды — []
53 Если (Args.Num() > 0)
55   Объявляет — const FString& VirtualPath = Args[0];
56   Объявляет — FNameBuilder ConvertedPath;
57   Объявляет — EContentBrowserPathType PathType = IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(VirtualPath, ConvertedPath);
58   Вызывает UE_LOGF(LogContentBrowserDataSubsystem, Log, "InputVirtualPath: %ls, ConvertedPath: %ls, ConvertedPathType: %ls", *VirtualPath, *ConvertedPath, *UEnum::GetValueAsString(PathType))
```

<a id="sym-1019661"></a>

## ContentBrowserDataSubsystem::__anon662278c60202

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 67 · function

```
ContentBrowserDataSubsystem::__anon662278c60202(const TArray<FString>& Args)
```

Лямбда AST · строки 67–75

```
66 Захват лямбды — []
68 Если (Args.Num() > 0)
70   Объявляет — const FString& InternalPath = Args[0];
71   Объявляет — FNameBuilder ConvertedPath;
72   Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(InternalPath, ConvertedPath)
73   Вызывает UE_LOGF(LogContentBrowserDataSubsystem, Log, "InputInternalPath: %ls, ConvertedVirtualPath: %ls", *InternalPath, *ConvertedPath)
```

<a id="sym-1019662"></a>

## ContentBrowserDataSubsystem::FDefaultHideFolderIfEmptyFilter::FDefaultHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 81 · function

```
ContentBrowserDataSubsystem::FDefaultHideFolderIfEmptyFilter::FDefaultHideFolderIfEmptyFilter()
```

AST · строки 81–84

```
82 Инициализирует — : GameDevelopersPath(FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir()))
83 Пустое тело функции.
```

<a id="sym-1019663"></a>

## ContentBrowserDataSubsystem::FDefaultHideFolderIfEmptyFilter::HideFolderIfEmpty

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 86 · function

```
bool ContentBrowserDataSubsystem::FDefaultHideFolderIfEmptyFilter::HideFolderIfEmpty(FName Path,FStringView PathString) const
```

AST · строки 86–110

```
88 Объявляет — static const FName PublicCollectionsPath("/Game/Collections");
91 Если (Path == PublicCollectionsPath)
93   Возвращает true
97 Если (PathString.StartsWith(GameDevelopersPath))
99   Цикл — for (int32 Index = GameDevelopersPath.Len(); Index < PathString.Len(); ++Index)
102     Если (PathString[Index] == TEXT('/'))
104       Возвращает PathString.RightChop(Index + 1).Equals(TEXT("Collections"))
109 Возвращает false
```

<a id="sym-1019664"></a>

## ContentBrowserDataSubsystem::FMergedHideFolderIfEmptyFilter::FMergedHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 119 · function

```
ContentBrowserDataSubsystem::FMergedHideFolderIfEmptyFilter::FMergedHideFolderIfEmptyFilter(TArray<TSharedPtr<IContentBrowserHideFolderIfEmptyFilter>> && InHideFolderIfEmptyFilters)
```

AST · строки 119–122

```
120 Инициализирует — : HideFolderIfEmptyFilters(MoveTemp(InHideFolderIfEmptyFilters))
121 Пустое тело функции.
```

<a id="sym-1019665"></a>

## ContentBrowserDataSubsystem::FMergedHideFolderIfEmptyFilter::HideFolderIfEmpty

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 124 · function

```
bool ContentBrowserDataSubsystem::FMergedHideFolderIfEmptyFilter::HideFolderIfEmpty(FName Path,FStringView PathString) const
```

AST · строки 124–135

```
126 Перебор — for (const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter>& HideFolderIfEmptyFilter : HideFolderIfEmptyFilters)
128   Если (HideFolderIfEmptyFilter->HideFolderIfEmpty(Path, PathString))
130     Возвращает true
134 Возвращает false
```

<a id="sym-1019666"></a>

## UContentBrowserDataSubsystem::UContentBrowserDataSubsystem

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 142 · function

```
UContentBrowserDataSubsystem::UContentBrowserDataSubsystem()
```

AST · строки 142–146

```
143 Инициализирует — : EditableFolderPermissionList(MakeShared<FPathPermissionList>())
144 Пустое тело функции.
```

<a id="sym-1019667"></a>

## UContentBrowserDataSubsystem::Initialize

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 147 · function

```
void UContentBrowserDataSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 147–199

```
149 Записывает в AllFolderPrefix значение TEXT("/All")
151 Вызывает DefaultPathViewSpecialSortFolders.Reset()
152 Вызывает DefaultPathViewSpecialSortFolders.Add(TEXT("/Game"))
153 Вызывает DefaultPathViewSpecialSortFolders.Add(TEXT("/Plugins"))
154 Вызывает DefaultPathViewSpecialSortFolders.Add(TEXT("/Engine"))
155 Вызывает DefaultPathViewSpecialSortFolders.Add(TEXT("/EngineData"))
156 Вызывает SetPathViewSpecialSortFolders(GetDefaultPathViewSpecialSortFolders())
158 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
161 Объявляет — const FName DataSourceFeatureName = UContentBrowserDataSource::GetModularFeatureTypeName();
163 Объявляет — const int32 AvailableDataSourcesCount = ModularFeatures.GetModularFeatureImplementationCount(DataSourceFeatureName);
164 Цикл — for (int32 AvailableDataSourcesIndex = 0; AvailableDataSourcesIndex < AvailableDataSourcesCount; ++AvailableDataSourcesIndex)
166   Вызывает HandleDataSourceRegistered(DataSourceFeatureName, ModularFeatures.GetModularFeatureImplementation(DataSourceFeatureName, AvailableDataSourcesIndex))
173 Записывает в bPendingItemDataRefreshedNotification значение false
174 Вызывает ItemDataRefreshedDelegate.Broadcast()
177 Вызывает ModularFeatures.OnModularFeatureRegistered().AddUObject(this, &UContentBrowserDataSubsystem::HandleDataSourceRegistered)
178 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddUObject(this, &UContentBrowserDataSubsystem::HandleDataSourceUnregistered)
180 Записывает в DefaultHideFolderIfEmptyFilter значение MakeShared<ContentBrowserDataSubsystem::FDefaultHideFolderIfEmptyFilter>()
182 Вызывает FEditorDelegates::BeginPIE.AddUObject(this, &UContentBrowserDataSubsystem::OnBeginPIE)
183 Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UContentBrowserDataSubsystem::OnEndPIE)
185 Вызывает FPackageName::OnContentPathMounted().AddUObject(this, &UContentBrowserDataSubsystem::OnContentPathMounted)
188 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ContentBrowserData"), 0.1f, [this](const float InDeltaTime) { Tick(InDeltaTime); return true; })
195 Если (FSlateApplication::IsInitialized())
197   Вызывает FSlateApplication::Get().GetOnModalLoopTickEvent().AddUObject(this, &UContentBrowserDataSubsystem::Tick)
```

<a id="sym-1019668"></a>

## UContentBrowserDataSubsystem::Initialize::__anon662278c60302

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 189 · function

```
UContentBrowserDataSubsystem::Initialize::__anon662278c60302(const float InDeltaTime)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [this]
190 Вызывает Tick(InDeltaTime)
191 Возвращает true
```

<a id="sym-1019669"></a>

## UContentBrowserDataSubsystem::Deinitialize

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 201 · function

```
void UContentBrowserDataSubsystem::Deinitialize()
```

AST · строки 201–228

```
203 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
204 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
205 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
207 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
208 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
210 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
212 Вызывает DeactivateAllDataSources()
213 Вызывает ActiveDataSources.Reset()
214 Вызывает AvailableDataSources.Reset()
215 Вызывает ActiveDataSourcesDiscoveringContent.Reset()
216 Вызывает DefaultHideFolderIfEmptyFilter.Reset()
218 Если (TickHandle.IsValid())
220   Вызывает FTSTicker::RemoveTicker(TickHandle)
221   Вызывает TickHandle.Reset()
224 Если (FSlateApplication::IsInitialized())
226   Вызывает FSlateApplication::Get().GetOnModalLoopTickEvent().RemoveAll(this)
```

<a id="sym-1019670"></a>

## UContentBrowserDataSubsystem::ActivateDataSource

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 230 · function

```
bool UContentBrowserDataSubsystem::ActivateDataSource(const FName Name)
```

AST с фрагментами · строки 230–253

```
232 Вызывает EnabledDataSources.AddUnique(Name)
234 Если (!ActiveDataSources.Contains(Name))
236   Если (UContentBrowserDataSource* DataSource = AvailableDataSources.FindRef(Name))
238     Вызывает DataSource->SetDataSink(this)
239     Вызывает ActiveDataSources.Add(Name, DataSource)
240     Вызывает ActiveDataSourcesDiscoveringContent.Add(Name)
241     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NotifyItemDataRefreshed();
243     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
246   Иначе
252 Возвращает false
```

<a id="sym-1019671"></a>

## UContentBrowserDataSubsystem::DeactivateDataSource

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 255 · function

```
bool UContentBrowserDataSubsystem::DeactivateDataSource(const FName Name)
```

AST с фрагментами · строки 255–271

```
257 Вызывает EnabledDataSources.Remove(Name)
259 Если (UContentBrowserDataSource* DataSource = ActiveDataSources.FindRef(Name))
261   Вызывает DataSource->SetDataSink(nullptr)
262   Вызывает ActiveDataSources.Remove(Name)
263   Вызывает ActiveDataSourcesDiscoveringContent.Remove(Name)
264   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NotifyItemDataRefreshed();
266   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
270 Возвращает false
```

<a id="sym-1019672"></a>

## UContentBrowserDataSubsystem::ActivateAllDataSources

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 273 · function

```
void UContentBrowserDataSubsystem::ActivateAllDataSources()
```

AST с фрагментами · строки 273–293

```
275 Если (ActiveDataSources.Num() == AvailableDataSources.Num())
278   Завершает вызов без значения
281 Записывает в ActiveDataSources значение AvailableDataSources
282 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
284   Вызывает ActiveDataSourcePair.Value->SetDataSink(this)
285   Вызывает ActiveDataSourcesDiscoveringContent.Add(ActiveDataSourcePair.Key)
288   Вызывает EnabledDataSources.AddUnique(ActiveDataSourcePair.Key)
290 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NotifyItemDataRefreshed();
292 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1019673"></a>

## UContentBrowserDataSubsystem::DeactivateAllDataSources

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 295 · function

```
void UContentBrowserDataSubsystem::DeactivateAllDataSources()
```

AST с фрагментами · строки 295–314

```
297 Если (ActiveDataSources.Num() == 0)
300   Завершает вызов без значения
303 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
305   Вызывает ActiveDataSourcePair.Value->SetDataSink(nullptr)
307 Вызывает ActiveDataSources.Reset()
308 Вызывает EnabledDataSources.Reset()
309 Вызывает ActiveDataSourcesDiscoveringContent.Reset()
311 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NotifyItemDataRefreshed();
313 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1019674"></a>

## UContentBrowserDataSubsystem::GetAvailableDataSources

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 316 · function

```
TArray<FName> UContentBrowserDataSubsystem::GetAvailableDataSources() const
```

AST · строки 316–321

```
318 Объявляет — TArray<FName> AvailableDataSourceNames;
319 Вызывает AvailableDataSources.GenerateKeyArray(AvailableDataSourceNames)
320 Возвращает AvailableDataSourceNames
```

<a id="sym-1019675"></a>

## UContentBrowserDataSubsystem::GetActiveDataSources

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 323 · function

```
TArray<FName> UContentBrowserDataSubsystem::GetActiveDataSources() const
```

AST · строки 323–328

```
325 Объявляет — TArray<FName> ActiveDataSourceNames;
326 Вызывает ActiveDataSources.GenerateKeyArray(ActiveDataSourceNames)
327 Возвращает ActiveDataSourceNames
```

<a id="sym-1019676"></a>

## UContentBrowserDataSubsystem::OnItemDataUpdated

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 330 · function

```
FOnContentBrowserItemDataUpdated & UContentBrowserDataSubsystem::OnItemDataUpdated()
```

Границы Ctags · строки 330–333

```
332 Возвращает ItemDataUpdatedDelegate
```

<a id="sym-1019677"></a>

## UContentBrowserDataSubsystem::OnItemDataRefreshed

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 335 · function

```
FOnContentBrowserItemDataRefreshed & UContentBrowserDataSubsystem::OnItemDataRefreshed()
```

Границы Ctags · строки 335–338

```
337 Возвращает ItemDataRefreshedDelegate
```

<a id="sym-1019678"></a>

## UContentBrowserDataSubsystem::OnItemDataDiscoveryComplete

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 340 · function

```
FOnContentBrowserItemDataDiscoveryComplete & UContentBrowserDataSubsystem::OnItemDataDiscoveryComplete()
```

Границы Ctags · строки 340–343

```
342 Возвращает ItemDataDiscoveryCompleteDelegate
```

<a id="sym-1019679"></a>

## UContentBrowserDataSubsystem::CompileFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 345 · function

```
void UContentBrowserDataSubsystem::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter) const
```

AST · строки 345–362

```
347 Записывает в OutCompiledFilter.ItemTypeFilter значение InFilter.ItemTypeFilter
348 Записывает в OutCompiledFilter.ItemCategoryFilter значение InFilter.ItemCategoryFilter
349 Записывает в OutCompiledFilter.ItemAttributeFilter значение InFilter.ItemAttributeFilter
351 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
353   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
354   Объявляет — FName ConvertedPath;
355   Объявляет — const EContentBrowserPathType ConvertedPathType = DataSource->TryConvertVirtualPath(InPath, ConvertedPath);
356   Если (ConvertedPathType != EContentBrowserPathType::None)
359     Вызывает DataSource->CompileFilter(InPath, InFilter, OutCompiledFilter)
```

<a id="sym-1019680"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 364 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

AST · строки 364–371

```
366 Вызывает EnumerateItemsMatchingFilter(InFilter, [&InCallback](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); return InCallback(FContentBrowserItem(MoveTemp(InItemData))); })
```

<a id="sym-1019681"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter::__anon662278c60402

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 367 · function

```
UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter::__anon662278c60402(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 367–370

```
366 Захват лямбды — [&InCallback]
368 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
369 Возвращает InCallback(FContentBrowserItem(MoveTemp(InItemData)))
```

<a id="sym-1019682"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 373 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

AST · строки 373–376

```
375 Вызывает EnumerateItemsMatchingFilter(InFilter, TGetOrEnumerateSink<FContentBrowserItemData>(InCallback))
```

<a id="sym-1019683"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 378 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink) const
```

AST · строки 378–415

```
380 Перебор — for (const TPair<FName, UContentBrowserDataSource*>& ActiveDataSourcePair : ActiveDataSources)
382   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
384   Если (const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(DataSource))
387     Если (const FContentBrowserCompiledSubsystemFilter* SubsystemFilter = FilterList->FindFilter<FContentBrowserCompiledSubsystemFilter>())
389       Перебор — for (const FName& MountRootPart : SubsystemFilter->MountRootsToEnumerate)
391         Вызывает check(EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
393         Объявляет — const FString MountLeafName = FPackageName::GetShortName(MountRootPart);
394         Объявляет — FName InternalPath;
395         Вызывает InSink.ProduceItem(FContentBrowserItemData(DataSource, EContentBrowserItemFlags::Type_Folder, MountRootPart, *MountLeafName, FText(), nullptr, InternalPath))
400     Если (const FContentBrowserCompiledVirtualFolderFilter* VirtualFolderFilter = FilterList->FindFilter<FContentBrowserCompiledVirtualFolderFilter>())
402       Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
404         Перебор — for (const auto& It : VirtualFolderFilter->CachedSubPaths)
407           Вызывает InSink.ProduceItem(FContentBrowserItemData(It.Value))
413   Вызывает DataSource->EnumerateItemsMatchingFilter(InFilter, InSink)
```

<a id="sym-1019684"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 417 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

AST · строки 417–424

```
419 Вызывает EnumerateItemsUnderPath(InPath, InFilter, [&InCallback](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); return InCallback(FContentBrowserItem(MoveTemp(InItemData))); })
```

<a id="sym-1019685"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath::__anon662278c60502

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 420 · function

```
UContentBrowserDataSubsystem::EnumerateItemsUnderPath::__anon662278c60502(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 420–423

```
419 Захват лямбды — [&InCallback]
421 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
422 Возвращает InCallback(FContentBrowserItem(MoveTemp(InItemData)))
```

<a id="sym-1019686"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 426 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

AST · строки 426–431

```
428 Объявляет — FContentBrowserDataCompiledFilter CompiledFilter;
429 Вызывает CompileFilter(InPath, InFilter, CompiledFilter)
430 Вызывает EnumerateItemsMatchingFilter(CompiledFilter, MoveTemp(InCallback))
```

<a id="sym-1019687"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 433 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink) const
```

AST · строки 433–439

```
435 Объявляет — FContentBrowserDataCompiledFilter CompiledFilter;
436 Вызывает CompileFilter(InPath, InFilter, CompiledFilter)
438 Вызывает EnumerateItemsMatchingFilter(CompiledFilter, InSink)
```

<a id="sym-1019688"></a>

## UContentBrowserDataSubsystem::GetItemsUnderPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 441 · function

```
TArray<FContentBrowserItem> UContentBrowserDataSubsystem::GetItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter) const
```

AST · строки 441–468

```
443 Объявляет — TMap<FContentBrowserItemKey, FContentBrowserItem> FoundItems;
444 Вызывает EnumerateItemsUnderPath(InPath, InFilter, [&FoundItems](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); const FContentBrowserItemKey ItemKey(InItemData); if (FContentBrowserItem* FoundItem = FoundItems.Find(ItemKey)) { FoundItem->Append(InItemData); } else { FoundItems.Add(ItemKey, FContentBrowserItem(MoveTemp(InItemData))); } return true; })
461 Объявляет — TArray<FContentBrowserItem> FoundItemsArray;
462 Вызывает FoundItems.GenerateValueArray(FoundItemsArray)
463 Вызывает FoundItemsArray.Sort([](const FContentBrowserItem& ItemOne, const FContentBrowserItem& ItemTwo) { return ItemOne.GetPrimaryInternalItem()->GetVirtualPath().Compare(ItemTwo.GetPrimaryInternalItem()->GetVirtualPath()) < 0; })
467 Возвращает FoundItemsArray
```

<a id="sym-1019689"></a>

## UContentBrowserDataSubsystem::GetItemsUnderPath::__anon662278c60602

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 445 · function

```
UContentBrowserDataSubsystem::GetItemsUnderPath::__anon662278c60602(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 445–459

```
444 Захват лямбды — [&FoundItems]
446 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
448 Объявляет — const FContentBrowserItemKey ItemKey(InItemData);
449 Если (FContentBrowserItem* FoundItem = FoundItems.Find(ItemKey))
451   Вызывает FoundItem->Append(InItemData)
453 Иначе
455   Вызывает FoundItems.Add(ItemKey, FContentBrowserItem(MoveTemp(InItemData)))
458 Возвращает true
```

<a id="sym-1019690"></a>

## UContentBrowserDataSubsystem::GetItemsUnderPath::__anon662278c60702

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 464 · function

```
UContentBrowserDataSubsystem::GetItemsUnderPath::__anon662278c60702(const FContentBrowserItem& ItemOne, const FContentBrowserItem& ItemTwo)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — []
465 Возвращает ItemOne.GetPrimaryInternalItem()->GetVirtualPath().Compare(ItemTwo.GetPrimaryInternalItem()->GetVirtualPath()) < 0
```

<a id="sym-1019691"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 470 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

AST · строки 470–477

```
472 Вызывает EnumerateItemsAtPath(InPath, InItemTypeFilter, [&InCallback](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); return InCallback(FContentBrowserItem(MoveTemp(InItemData))); })
```

<a id="sym-1019692"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPath::__anon662278c60802

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 473 · function

```
UContentBrowserDataSubsystem::EnumerateItemsAtPath::__anon662278c60802(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 473–476

```
472 Захват лямбды — [&InCallback]
474 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
475 Возвращает InCallback(FContentBrowserItem(MoveTemp(InItemData)))
```

<a id="sym-1019693"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 479 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

AST · строки 479–500

```
481 Объявляет — bool bHandledVirtualFolder = false;
482 Перебор — for (const TPair<FName, UContentBrowserDataSource*>& ActiveDataSourcePair : ActiveDataSources)
484   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
485   Объявляет — FName InternalPath;
486   Объявляет — const EContentBrowserPathType ConvertedPathType = DataSource->TryConvertVirtualPath(InPath, InternalPath);
487   Если (ConvertedPathType == EContentBrowserPathType::Internal)
489     Вызывает DataSource->EnumerateItemsAtPath(InPath, InItemTypeFilter, InCallback)
491   Иначе
491     Если (ConvertedPathType == EContentBrowserPathType::Virtual)
493       Если (!bHandledVirtualFolder && EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
495         Вызывает InCallback(DataSource->CreateVirtualFolderItem(InPath))
496         Записывает в bHandledVirtualFolder значение true
```

<a id="sym-1019694"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 502 · function

```
bool UContentBrowserDataSubsystem::EnumerateItemsAtPaths(const TArrayView<struct FContentBrowserItemPath> InItemPaths,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

AST · строки 502–514

```
504 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
506   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
507   Если (!DataSource->EnumerateItemsAtPaths(InItemPaths, InItemTypeFilter, InCallback))
509     Возвращает false
513 Возвращает true
```

<a id="sym-1019695"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 516 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

AST · строки 516–523

```
518 Вызывает EnumerateItemsAtUserProvidedPath(InPath, InItemTypeFilter, [&InCallback](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); return InCallback(FContentBrowserItem(MoveTemp(InItemData))); })
```

<a id="sym-1019696"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath::__anon662278c60902

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 519 · function

```
UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath::__anon662278c60902(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 519–522

```
518 Захват лямбды — [&InCallback]
520 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
521 Возвращает InCallback(FContentBrowserItem(MoveTemp(InItemData)))
```

<a id="sym-1019697"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 525 · function

```
void UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

AST · строки 525–532

```
527 Перебор — for (const TPair<FName, UContentBrowserDataSource*>& ActiveDataSourcePair : ActiveDataSources)
529   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
530   Вызывает DataSource->EnumerateItemsAtUserProvidedPath(InPath, InItemTypeFilter, InCallback)
```

<a id="sym-1019698"></a>

## UContentBrowserDataSubsystem::EnumerateItemsForObjects

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 534 · function

```
bool UContentBrowserDataSubsystem::EnumerateItemsForObjects(TArrayView<UObject * > InObjects,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

AST · строки 534–546

```
536 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
538   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
539   Если (!DataSource->EnumerateItemsForObjects(InObjects, InCallback))
541     Возвращает false
545 Возвращает true
```

<a id="sym-1019699"></a>

## UContentBrowserDataSubsystem::GetItemsAtPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 548 · function

```
TArray<FContentBrowserItem> UContentBrowserDataSubsystem::GetItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter) const
```

AST · строки 548–564

```
550 Объявляет — TMap<FContentBrowserItemKey, FContentBrowserItem> FoundItems;
551 Вызывает EnumerateItemsAtPath(InPath, InItemTypeFilter, [&FoundItems](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); FContentBrowserItem& FoundItem = FoundItems.FindOrAdd(FContentBrowserItemKey(InItemData)); FoundItem.Append(InItemData); return true; })
561 Объявляет — TArray<FContentBrowserItem> FoundItemsArray;
562 Вызывает FoundItems.GenerateValueArray(FoundItemsArray)
563 Возвращает FoundItemsArray
```

<a id="sym-1019700"></a>

## UContentBrowserDataSubsystem::GetItemsAtPath::__anon662278c60a02

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 552 · function

```
UContentBrowserDataSubsystem::GetItemsAtPath::__anon662278c60a02(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 552–559

```
551 Захват лямбды — [&FoundItems]
553 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
555 Объявляет — FContentBrowserItem& FoundItem = FoundItems.FindOrAdd(FContentBrowserItemKey(InItemData));
556 Вызывает FoundItem.Append(InItemData)
558 Возвращает true
```

<a id="sym-1019701"></a>

## UContentBrowserDataSubsystem::GetItemAtPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 566 · function

```
FContentBrowserItem UContentBrowserDataSubsystem::GetItemAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter) const
```

AST · строки 566–588

```
568 Объявляет — FContentBrowserItem FoundItem;
569 Вызывает EnumerateItemsAtPath(InPath, InItemTypeFilter, [&FoundItem](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); if (FoundItem.IsValid()) { if (FContentBrowserItemKey(FoundItem) == FContentBrowserItemKey(InItemData)) { FoundItem.Append(InItemData); } } else { FoundItem = FContentBrowserItem(MoveTemp(InItemData)); } return true; })
587 Возвращает FoundItem
```

<a id="sym-1019702"></a>

## UContentBrowserDataSubsystem::GetItemAtPath::__anon662278c60b02

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 570 · function

```
UContentBrowserDataSubsystem::GetItemAtPath::__anon662278c60b02(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 570–586

```
569 Захват лямбды — [&FoundItem]
571 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
573 Если (FoundItem.IsValid())
575   Если (FContentBrowserItemKey(FoundItem) == FContentBrowserItemKey(InItemData))
577     Вызывает FoundItem.Append(InItemData)
580 Иначе
582   Записывает в FoundItem значение FContentBrowserItem(MoveTemp(InItemData))
585 Возвращает true
```

<a id="sym-1019703"></a>

## UContentBrowserDataSubsystem::GetItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 590 · function

```
TArray<FContentBrowserItem> UContentBrowserDataSubsystem::GetItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter) const
```

AST · строки 590–606

```
592 Объявляет — TMap<FContentBrowserItemKey, FContentBrowserItem> FoundItems;
593 Вызывает EnumerateItemsAtUserProvidedPath(InPath, InItemTypeFilter, [&FoundItems](FContentBrowserItemData&& InItemData) { checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!")); FContentBrowserItem& FoundItem = FoundItems.FindOrAdd(FContentBrowserItemKey(InItemData)); FoundItem.Append(InItemData); return true; })
603 Объявляет — TArray<FContentBrowserItem> FoundItemsArray;
604 Вызывает FoundItems.GenerateValueArray(FoundItemsArray)
605 Возвращает FoundItemsArray
```

<a id="sym-1019704"></a>

## UContentBrowserDataSubsystem::GetItemsAtUserProvidedPath::__anon662278c60c02

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 594 · function

```
UContentBrowserDataSubsystem::GetItemsAtUserProvidedPath::__anon662278c60c02(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 594–601

```
593 Захват лямбды — [&FoundItems]
595 Вызывает checkf(InItemData.IsValid(), TEXT("Enumerated items must be valid!"))
597 Объявляет — FContentBrowserItem& FoundItem = FoundItems.FindOrAdd(FContentBrowserItemKey(InItemData));
598 Вызывает FoundItem.Append(InItemData)
600 Возвращает true
```

<a id="sym-1019705"></a>

## UContentBrowserDataSubsystem::GetAliasesForPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 608 · function

```
TArray<FContentBrowserItemPath> UContentBrowserDataSubsystem::GetAliasesForPath(const FContentBrowserItemPath InPath) const
```

AST · строки 608–611

```
610 Возвращает GetAliasesForPath(InPath.GetInternalPathName())
```

<a id="sym-1019706"></a>

## UContentBrowserDataSubsystem::GetAliasesForPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 613 · function

```
TArray<FContentBrowserItemPath> UContentBrowserDataSubsystem::GetAliasesForPath(const FSoftObjectPath & InInternalPath) const
```

AST · строки 613–624

```
615 Объявляет — TArray<FContentBrowserItemPath> Aliases;
617 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
619   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
620   Вызывает Aliases.Append(DataSource->GetAliasesForPath(InInternalPath))
623 Возвращает Aliases
```

<a id="sym-1019707"></a>

## UContentBrowserDataSubsystem::GetAliasesForPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 627 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FContentBrowserItemPath> UContentBrowserDataSubsystem::GetAliasesForPath(const FName InInternalPath) const
```

AST · строки 627–638

```
629 Объявляет — TArray<FContentBrowserItemPath> Aliases;
631 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
633   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
634   Вызывает Aliases.Append(DataSource->GetAliasesForPath(InInternalPath))
637 Возвращает Aliases
```

<a id="sym-1019708"></a>

## UContentBrowserDataSubsystem::IsDiscoveringItems

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 641 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UContentBrowserDataSubsystem::IsDiscoveringItems(TArray<FText> * OutStatus) const
```

AST · строки 641–657

```
643 Объявляет — bool bIsDiscoveringItems = false;
644 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
646   Объявляет — FText DataSourceStatus;
647   Если (ActiveDataSourcePair.Value->IsDiscoveringItems(&DataSourceStatus))
649     Записывает в bIsDiscoveringItems значение true
650     Если (OutStatus && !DataSourceStatus.IsEmpty())
652       Вызывает OutStatus->Emplace(MoveTemp(DataSourceStatus))
656 Возвращает bIsDiscoveringItems
```

<a id="sym-1019709"></a>

## UContentBrowserDataSubsystem::PrioritizeSearchPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 659 · function

```
bool UContentBrowserDataSubsystem::PrioritizeSearchPath(const FName InPath)
```

AST · строки 659–671

```
661 Объявляет — bool bDidPrioritize = false;
662 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
664   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
665   Если (DataSource->IsVirtualPathUnderMountRoot(InPath))
667     Обновляет bDidPrioritize операцией |= с DataSource->PrioritizeSearchPath(InPath)
670 Возвращает bDidPrioritize
```

<a id="sym-1019710"></a>

## UContentBrowserDataSubsystem::IsFolderVisible

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 673 · function

```
bool UContentBrowserDataSubsystem::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags) const
```

AST · строки 673–679

```
675 Объявляет — FContentBrowserFolderContentsFilter ContentsFilter;
676 Записывает в ContentsFilter.HideFolderIfEmptyFilter значение CreateHideFolderIfEmptyFilter()
678 Возвращает IsFolderVisible(InPath, InFlags, ContentsFilter)
```

<a id="sym-1019711"></a>

## UContentBrowserDataSubsystem::IsFolderVisible

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 681 · function

```
bool UContentBrowserDataSubsystem::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & InContentsFilter) const
```

AST · строки 681–699

```
683 Объявляет — bool bIsKnownPath = false;
684 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
686   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
687   Если (DataSource->IsVirtualPathUnderMountRoot(InPath))
689     Записывает в bIsKnownPath значение true
690     Если (DataSource->IsFolderVisible(InPath, InFlags, InContentsFilter))
692       Возвращает true
698 Возвращает !bIsKnownPath
```

<a id="sym-1019712"></a>

## UContentBrowserDataSubsystem::IsFolderVisibleIfHidingEmpty

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 701 · function

```
bool UContentBrowserDataSubsystem::IsFolderVisibleIfHidingEmpty(const FName InPath) const
```

AST с фрагментами · строки 701–706

```
703 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsFolderVisible(InPath, EContentBrowserIsFolderVisibleFlags::Default | EContentBrowserIsFolderVisibleFlags::HideEmptyFolders);
705 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1019713"></a>

## UContentBrowserDataSubsystem::CanCreateFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 708 · function

```
bool UContentBrowserDataSubsystem::CanCreateFolder(const FName InPath,FText * OutErrorMsg) const
```

AST · строки 708–722

```
710 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
712   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
713   Если (DataSource->IsVirtualPathUnderMountRoot(InPath))
715     Если (DataSource->CanCreateFolder(InPath, OutErrorMsg))
717       Возвращает true
721 Возвращает false
```

<a id="sym-1019714"></a>

## UContentBrowserDataSubsystem::CreateFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 724 · function

```
FContentBrowserItemTemporaryContext UContentBrowserDataSubsystem::CreateFolder(const FName InPath) const
```

AST · строки 724–727

```
726 Возвращает CreateFolder(InPath, CreateHideFolderIfEmptyFilter())
```

<a id="sym-1019715"></a>

## UContentBrowserDataSubsystem::CreateFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 729 · function

```
FContentBrowserItemTemporaryContext UContentBrowserDataSubsystem::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter) const
```

AST · строки 729–745

```
731 Объявляет — FContentBrowserItemTemporaryContext NewItem;
732 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
734   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
735   Если (DataSource->IsVirtualPathUnderMountRoot(InPath))
737     Объявляет — FContentBrowserItemDataTemporaryContext NewItemData;
738     Если (DataSource->CreateFolder(InPath, HideFolderIfEmptyFilter, NewItemData))
740       Вызывает NewItem.AppendContext(MoveTemp(NewItemData))
744 Возвращает NewItem
```

<a id="sym-1019716"></a>

## UContentBrowserDataSubsystem::Legacy_TryConvertPackagePathToVirtualPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 747 · function

```
void UContentBrowserDataSubsystem::Legacy_TryConvertPackagePathToVirtualPaths(const FName InPackagePath,TFunctionRef<bool (FName)> InCallback)
```

AST · строки 747–762

```
749 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
751   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
753   Объявляет — FName VirtualPath;
754   Если (DataSource->Legacy_TryConvertPackagePathToVirtualPath(InPackagePath, VirtualPath))
756     Если (!InCallback(VirtualPath))
758       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1019717"></a>

## UContentBrowserDataSubsystem::Legacy_TryConvertAssetDataToVirtualPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 764 · function

```
void UContentBrowserDataSubsystem::Legacy_TryConvertAssetDataToVirtualPaths(const FAssetData & InAssetData,const bool InUseFolderPaths,TFunctionRef<bool (FName)> InCallback)
```

AST · строки 764–779

```
766 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
768   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
770   Объявляет — FName VirtualPath;
771   Если (DataSource->Legacy_TryConvertAssetDataToVirtualPath(InAssetData, InUseFolderPaths, VirtualPath))
773     Если (!InCallback(VirtualPath))
775       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1019718"></a>

## UContentBrowserDataSubsystem::RefreshVirtualPathTreeIfNeeded

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 781 · function

```
void UContentBrowserDataSubsystem::RefreshVirtualPathTreeIfNeeded()
```

AST · строки 781–788

```
783 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
785   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
786   Вызывает DataSource->RefreshVirtualPathTreeIfNeeded()
```

<a id="sym-1019719"></a>

## UContentBrowserDataSubsystem::SetVirtualPathTreeNeedsRebuild

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 790 · function

```
void UContentBrowserDataSubsystem::SetVirtualPathTreeNeedsRebuild()
```

AST · строки 790–797

```
792 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
794   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
795   Вызывает DataSource->SetVirtualPathTreeNeedsRebuild()
```

<a id="sym-1019720"></a>

## UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::InitializeCacheIDOwner

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 800 · function

```
void UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::InitializeCacheIDOwner(UContentBrowserDataSubsystem & Subsystem,FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

Передаёт управление Subsystem.InitializeCacheIDOwner с аргументами IDOwner. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 800–803

```
802 Вызывает Subsystem.InitializeCacheIDOwner(IDOwner)
```

<a id="sym-1019721"></a>

## UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::RemoveUnusedCachedData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 805 · function

```
void UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::RemoveUnusedCachedData(const UContentBrowserDataSubsystem & Subsystem,const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

Передаёт управление Subsystem.RemoveUnusedCachedFilterData с аргументами IDOwner, InVirtualPathsInUse, DataFilter. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 805–808

```
807 Вызывает Subsystem.RemoveUnusedCachedFilterData(IDOwner, InVirtualPathsInUse, DataFilter)
```

<a id="sym-1019722"></a>

## UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::ClearCachedData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 810 · function

```
void UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::ClearCachedData(const UContentBrowserDataSubsystem & Subsystem,const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

Передаёт управление Subsystem.ClearCachedFilterData с аргументами IDOwner. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 810–813

```
812 Вызывает Subsystem.ClearCachedFilterData(IDOwner)
```

<a id="sym-1019723"></a>

## UContentBrowserDataSubsystem::InitializeCacheIDOwner

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 816 · function

```
void UContentBrowserDataSubsystem::InitializeCacheIDOwner(FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

AST · строки 816–826

```
818 Операция — ++LastCacheIDForFilter
819 Если (LastCacheIDForFilter == INDEX_NONE)
821   Операция — ++LastCacheIDForFilter
824 Записывает в IDOwner.ID значение LastCacheIDForFilter
825 Записывает в IDOwner.DataSource значение this
```

<a id="sym-1019724"></a>

## UContentBrowserDataSubsystem::RemoveUnusedCachedFilterData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 828 · function

```
void UContentBrowserDataSubsystem::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter) const
```

AST · строки 828–834

```
830 Перебор — for (const TPair<FName, UContentBrowserDataSource*>& DataSource : AvailableDataSources)
832   Вызывает DataSource.Value->RemoveUnusedCachedFilterData(IDOwner, InVirtualPathsInUse, DataFilter)
```

<a id="sym-1019725"></a>

## UContentBrowserDataSubsystem::ClearCachedFilterData

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 836 · function

```
void UContentBrowserDataSubsystem::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner) const
```

AST · строки 836–842

```
838 Перебор — for (const TPair<FName, UContentBrowserDataSource*>& DataSource : AvailableDataSources)
840   Вызывает DataSource.Value->ClearCachedFilterData(IDOwner)
```

<a id="sym-1019726"></a>

## UContentBrowserDataSubsystem::HandleDataSourceRegistered

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 844 · function

```
void UContentBrowserDataSubsystem::HandleDataSourceRegistered(const FName & Type,IModularFeature * Feature)
```

AST · строки 844–859

```
846 Если (Type == UContentBrowserDataSource::GetModularFeatureTypeName())
848   Объявляет — UContentBrowserDataSource* DataSource = static_cast<UContentBrowserDataSource*>(Feature);
850   Вызывает checkf(DataSource->IsInitialized(), TEXT("Data source '%s' was uninitialized! Did you forget to call Initialize?"), *DataSource->GetName())
852   Вызывает AvailableDataSources.Add(DataSource->GetFName(), DataSource)
854   Если (EnabledDataSources.Contains(DataSource->GetFName()))
856     Вызывает ActivateDataSource(DataSource->GetFName())
```

<a id="sym-1019727"></a>

## UContentBrowserDataSubsystem::HandleDataSourceUnregistered

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 861 · function

```
void UContentBrowserDataSubsystem::HandleDataSourceUnregistered(const FName & Type,IModularFeature * Feature)
```

AST · строки 861–874

```
863 Если (Type == UContentBrowserDataSource::GetModularFeatureTypeName())
865   Объявляет — UContentBrowserDataSource* DataSource = static_cast<UContentBrowserDataSource*>(Feature);
867   Если (AvailableDataSources.Contains(DataSource->GetFName()))
869     Вызывает DeactivateDataSource(DataSource->GetFName())
872   Вызывает AvailableDataSources.Remove(DataSource->GetFName())
```

<a id="sym-1019728"></a>

## UContentBrowserDataSubsystem::Tick

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 876 · function

```
void UContentBrowserDataSubsystem::Tick(const float InDeltaTime)
```

AST · строки 876–949

```
878 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UContentBrowserDataSubsystem_Tick)
880 Если (UE::IsSavingPackage() || IsGarbageCollecting() || FUObjectThreadContext::Get().IsRoutingPostLoad)
883   Завершает вызов без значения
886 Если (TickSuppressionCount > 0)
889   Завершает вызов без значения
892 Если (bContentMountedThisFrame)
895   Записывает в bContentMountedThisFrame значение false
896   Завершает вызов без значения
899 Перебор — for (const auto& AvailableDataSourcePair : AvailableDataSources)
901   Вызывает AvailableDataSourcePair.Value->Tick(InDeltaTime)
904 Если (bPendingItemDataRefreshedNotification)
906   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserDataSubsystem::BroadcastItemDataRefreshed)
908   Записывает в bPendingItemDataRefreshedNotification значение false
909   Вызывает DelayedPendingUpdates.Empty()
910   Вызывает PendingUpdates.Empty()
911   Вызывает ItemDataRefreshedDelegate.Broadcast()
914 Если (PendingUpdates.Num() > 0)
916   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserDataSubsystem::BroadCastItemDataUpdate)
918   Объявляет — TArray<FContentBrowserItemDataUpdate> LocalPendingUpdates = MoveTemp(PendingUpdates);
919   Вызывает PendingUpdates.Empty()
920   Вызывает ItemDataUpdatedDelegate.Broadcast(MakeArrayView(LocalPendingUpdates))
923 Если (ActiveDataSourcesDiscoveringContent.Num() > 0)
925   Цикл — for (auto It = ActiveDataSourcesDiscoveringContent.CreateIterator(); It; ++It)
927     Если (UContentBrowserDataSource* DataSource = ActiveDataSources.FindRef(*It))
930       Если (!DataSource->IsDiscoveringItems())
932         Вызывает It.RemoveCurrent()
933         Переходит к следующей итерации — continue;
936     Иначе
939       Вызывает It.RemoveCurrent()
940       Переходит к следующей итерации — continue;
944   Если (ActiveDataSourcesDiscoveringContent.Num() == 0)
946     Вызывает ItemDataDiscoveryCompleteDelegate.Broadcast()
```

<a id="sym-1019729"></a>

## UContentBrowserDataSubsystem::OnContentPathMounted

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 951 · function

```
void UContentBrowserDataSubsystem::OnContentPathMounted(const FString & AssetPath,const FString & ContentPath)
```

Выполняет присваивание bContentMountedThisFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 951–954

```
953 Записывает в bContentMountedThisFrame значение true
```

<a id="sym-1019730"></a>

## UContentBrowserDataSubsystem::QueueItemDataUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 956 · function

```
void UContentBrowserDataSubsystem::QueueItemDataUpdate(FContentBrowserItemDataUpdate && InUpdate)
```

AST · строки 956–992

```
958 Если (!AllowModifiedItemDataUpdates())
960   Объявляет — const EContentBrowserItemUpdateType UpdateType = InUpdate.GetUpdateType();
963   Если (UpdateType == EContentBrowserItemUpdateType::Modified)
965     Объявляет — FContentBrowserItemKey ItemKey(InUpdate.GetItemData());
966     Вызывает DelayedPendingUpdates.Add(MoveTemp(ItemKey), MoveTemp(InUpdate))
968   Иначе
971     Если (UpdateType == EContentBrowserItemUpdateType::Moved)
973       Объявляет — const FContentBrowserItemData& ItemData = InUpdate.GetItemData();
974       Объявляет — FContentBrowserItemKey ItemKey(ItemData.GetItemType(), InUpdate.GetPreviousVirtualPath(), ItemData.GetOwnerDataSource());
975       Вызывает DelayedPendingUpdates.Remove(ItemKey)
977     Иначе
979       Объявляет — FContentBrowserItemKey ItemKey(InUpdate.GetItemData());
980       Вызывает DelayedPendingUpdates.Remove(ItemKey)
984     Вызывает PendingUpdates.Emplace(MoveTemp(InUpdate))
987 Иначе
990   Вызывает PendingUpdates.Emplace(MoveTemp(InUpdate))
```

<a id="sym-1019731"></a>

## UContentBrowserDataSubsystem::NotifyItemDataRefreshed

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 994 · function

```
void UContentBrowserDataSubsystem::NotifyItemDataRefreshed()
```

Выполняет присваивание bPendingItemDataRefreshedNotification из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 994–997

```
996 Записывает в bPendingItemDataRefreshedNotification значение true
```

<a id="sym-1019732"></a>

## UContentBrowserDataSubsystem::AllowModifiedItemDataUpdates

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 999 · function

```
bool UContentBrowserDataSubsystem::AllowModifiedItemDataUpdates() const
```

Возвращает результат применения оператора ! к bIsPIEActive.

AST · строки 999–1002

```
1001 Возвращает !bIsPIEActive
```

<a id="sym-1019733"></a>

## UContentBrowserDataSubsystem::OnBeginPIE

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1004 · function

```
void UContentBrowserDataSubsystem::OnBeginPIE(const bool bIsSimulating)
```

Выполняет присваивание bIsPIEActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1004–1007

```
1006 Записывает в bIsPIEActive значение true
```

<a id="sym-1019734"></a>

## UContentBrowserDataSubsystem::OnEndPIE

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1009 · function

```
void UContentBrowserDataSubsystem::OnEndPIE(const bool bIsSimulating)
```

AST · строки 1009–1025

```
1011 Записывает в bIsPIEActive значение false
1013 Если (!DelayedPendingUpdates.IsEmpty())
1016   Вызывает PendingUpdates.Reserve(DelayedPendingUpdates.Num() + PendingUpdates.Num())
1018   Перебор — for (TPair<FContentBrowserItemKey, FContentBrowserItemDataUpdate>& Pair : DelayedPendingUpdates)
1020     Вызывает PendingUpdates.Add(MoveTemp(Pair.Value))
1023   Вызывает DelayedPendingUpdates.Empty()
```

<a id="sym-1019735"></a>

## UContentBrowserDataSubsystem::SetPathViewSpecialSortFolders

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1027 · function

```
void UContentBrowserDataSubsystem::SetPathViewSpecialSortFolders(const TArray<FName> & InSpecialSortFolders)
```

Выполняет присваивание PathViewSpecialSortFolders из InSpecialSortFolders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1027–1030

```
1029 Записывает в PathViewSpecialSortFolders значение InSpecialSortFolders
```

<a id="sym-1019736"></a>

## UContentBrowserDataSubsystem::GetDefaultPathViewSpecialSortFolders

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1032 · function

```
const TArray<FName> & UContentBrowserDataSubsystem::GetDefaultPathViewSpecialSortFolders() const
```

Границы Ctags · строки 1032–1035

```
1034 Возвращает DefaultPathViewSpecialSortFolders
```

<a id="sym-1019737"></a>

## UContentBrowserDataSubsystem::GetPathViewSpecialSortFolders

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1037 · function

```
const TArray<FName> & UContentBrowserDataSubsystem::GetPathViewSpecialSortFolders() const
```

Границы Ctags · строки 1037–1040

```
1039 Возвращает PathViewSpecialSortFolders
```

<a id="sym-1019738"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1042 · function

```
void UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(const FStringView InPath,FStringBuilderBase & OutPath)
```

AST · строки 1042–1135

```
1044 Вызывает OutPath.Reset()
1046 Если (GetDefault<UContentBrowserSettings>()->bShowAllFolder)
1048   Вызывает OutPath.Append(AllFolderPrefix)
1049   Если (InPath.Len() == 1 && InPath.Equals(TEXT("/")))
1051     Завершает вызов без значения
1055 Объявляет — TOptional<FStringView> MountPointOptional;
1056 Объявляет — auto GetMountPoint = [&MountPointOptional, InPath]() { if (!MountPointOptional.IsSet()) { MountPointOptional = FPathViews::GetMountPointNameFromPath(InPath); } return MountPointOptional.GetValue(); };
1065 Объявляет — TOptional<TSharedPtr<IPlugin>> PluginOptional;
1066 Объявляет — auto GetPlugin = [&PluginOptional, GetMountPoint]() { if (!PluginOptional.IsSet()) { PluginOptional = IPluginManager::Get().FindPlugin(GetMountPoint()); } return PluginOptional.GetValue(); };
1075 Если (UsePluginVersePathDelegate.IsBound())
1077   Если (const TSharedPtr<IPlugin> Plugin = GetPlugin())
1079     Если (UsePluginVersePath(Plugin.ToSharedRef()))
1081       Вызывает OutPath.Append(FPathViews::GetPath(UE::String::RemoveFromEnd(FStringView(Plugin->GetVersePath()), TEXTVIEW("/"))))
1082       Вызывает OutPath.Append(InPath.GetData(), InPath.Len())
1083       Завершает вызов без значения
1088 Если (GetDefault<UContentBrowserSettings>()->bOrganizeFolders && InPath.Len() > 1)
1090   Если (GenerateVirtualPathPrefixDelegate.IsBound())
1092     Вызывает GenerateVirtualPathPrefixDelegate.Execute(InPath, OutPath)
1094   Иначе
1096     Если (TSharedPtr<IPlugin> Plugin = GetPlugin())
1098       Если (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Engine)
1100         Вызывает OutPath.Append(TEXT("/EngineData/Plugins"))
1102       Иначе
1104         Вызывает OutPath.Append(TEXT("/Plugins"))
1107       Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
1108       Если (!PluginDescriptor.EditorCustomVirtualPath.IsEmpty())
1110         Объявляет — int32 NumChars = PluginDescriptor.EditorCustomVirtualPath.Len();
1111         Если (PluginDescriptor.EditorCustomVirtualPath.EndsWith(TEXT("/")))
1113           Операция — --NumChars
1116         Если (NumChars > 0)
1118           Если (!PluginDescriptor.EditorCustomVirtualPath.StartsWith(TEXT("/")))
1120             Вызывает OutPath.Append(TEXT("/"))
1123           Вызывает OutPath.Append(*PluginDescriptor.EditorCustomVirtualPath, NumChars)
1127     Иначе
1127       Если (GetMountPoint().Equals(TEXT("Engine")))
1129         Вызывает OutPath.Append(TEXT("/EngineData"))
1134 Вызывает OutPath.Append(InPath.GetData(), InPath.Len())
```

<a id="sym-1019739"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual::__anon662278c60d02

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1057 · function

```
UContentBrowserDataSubsystem::ConvertInternalPathToVirtual::__anon662278c60d02()
```

Лямбда AST · строки 1057–1063

```
1056 Захват лямбды — [&MountPointOptional, InPath]
1058 Если (!MountPointOptional.IsSet())
1060   Записывает в MountPointOptional значение FPathViews::GetMountPointNameFromPath(InPath)
1062 Возвращает MountPointOptional.GetValue()
```

<a id="sym-1019740"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual::__anon662278c60e02

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1067 · function

```
UContentBrowserDataSubsystem::ConvertInternalPathToVirtual::__anon662278c60e02()
```

Лямбда AST · строки 1067–1073

```
1066 Захват лямбды — [&PluginOptional, GetMountPoint]
1068 Если (!PluginOptional.IsSet())
1070   Записывает в PluginOptional значение IPluginManager::Get().FindPlugin(GetMountPoint())
1072 Возвращает PluginOptional.GetValue()
```

<a id="sym-1019741"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1137 · function

```
void UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(const FStringView InPath,FName & OutPath)
```

AST · строки 1137–1142

```
1139 Объявляет — FNameBuilder PathBuffer;
1140 Вызывает ConvertInternalPathToVirtual(InPath, PathBuffer)
1141 Записывает в OutPath значение FName(PathBuffer)
```

<a id="sym-1019742"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1144 · function

```
void UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(FName InPath,FName & OutPath)
```

AST · строки 1144–1147

```
1146 Вызывает ConvertInternalPathToVirtual(FNameBuilder(InPath), OutPath)
```

<a id="sym-1019743"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1149 · function

```
FName UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(FName InPath)
```

AST · строки 1149–1154

```
1151 Объявляет — FName OutPath;
1152 Вызывает ConvertInternalPathToVirtual(InPath, OutPath)
1153 Возвращает OutPath
```

<a id="sym-1019744"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathsToVirtual

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1156 · function

```
TArray<FString> UContentBrowserDataSubsystem::ConvertInternalPathsToVirtual(const TArray<FString> & InPaths)
```

AST · строки 1156–1169

```
1158 Объявляет — TArray<FString> VirtualPaths;
1159 Вызывает VirtualPaths.Reserve(InPaths.Num())
1161 Объявляет — FNameBuilder Builder;
1162 Перебор — for (const FString& It : InPaths)
1164   Вызывает ConvertInternalPathToVirtual(It, Builder)
1165   Вызывает VirtualPaths.Add(FString(Builder))
1168 Возвращает VirtualPaths
```

<a id="sym-1019745"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1171 · function

```
FText UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay(const FStringView InVirtualPath,const EContentBrowserItemTypeFilter InLeafType) const
```

AST · строки 1171–1204

```
1173 Объявляет — FString DisplayPath;
1174 Вызывает DisplayPath.Reserve(InVirtualPath.Len())
1176 Объявляет — TArray<FStringView, TInlineAllocator<8>> Components;
1177 Вызывает FPathViews::IterateComponents(InVirtualPath, [&Components](FStringView Component) { if (!Component.IsEmpty()) { Components.Add(Component); } })
1185 Объявляет — FNameBuilder PathBuilder;
1186 Цикл — for (int32 Index = 0; Index < Components.Num(); ++Index)
1188   Вызывает PathBuilder.AppendChar(TEXT('/'))
1189   Вызывает PathBuilder.Append(Components[Index])
1191   Обновляет DisplayPath операцией += с TEXT('/')
1192   Объявляет — const FContentBrowserItem Item = GetItemAtPath(FName(PathBuilder), Index + 1 == Components.Num() ? InLeafType : EContentBrowserItemTypeFilter::IncludeFolders);
1193   Если (Item.IsValid())
1195     Обновляет DisplayPath операцией += с Item.GetDisplayName().ToString()
1197   Иначе
1199     Обновляет DisplayPath операцией += с Components[Index]
1203 Возвращает FText::FromString(MoveTemp(DisplayPath))
```

<a id="sym-1019746"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay::__anon662278c60f02

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1178 · function

```
UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay::__anon662278c60f02(FStringView Component)
```

Лямбда AST · строки 1178–1183

```
1177 Захват лямбды — [&Components]
1179 Если (!Component.IsEmpty())
1181   Вызывает Components.Add(Component)
```

<a id="sym-1019747"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1206 · function

```
FText UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay(FName InVirtualPath,const EContentBrowserItemTypeFilter InLeafType) const
```

AST · строки 1206–1211

```
1208 Объявляет — FNameBuilder VirtualPath;
1209 Вызывает InVirtualPath.AppendString(VirtualPath)
1210 Возвращает ConvertVirtualPathToDisplay(VirtualPath.ToView(), InLeafType)
```

<a id="sym-1019748"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1213 · function

```
FText UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay(const FContentBrowserItem & InItem) const
```

AST · строки 1213–1256

```
1215 Объявляет — FNameBuilder VirtualPath;
1216 Вызывает InItem.GetVirtualPath().AppendString(VirtualPath)
1218 Объявляет — FString DisplayPath;
1219 Вызывает DisplayPath.Reserve(VirtualPath.Len())
1221 Объявляет — TArray<FStringView, TInlineAllocator<8>> Components;
1222 Вызывает FPathViews::IterateComponents(VirtualPath, [&Components](FStringView Component) { if (!Component.IsEmpty()) { Components.Add(Component); } })
1230 Объявляет — FNameBuilder PathBuilder;
1231 Цикл — for (int32 Index = 0; Index < Components.Num(); ++Index)
1233   Вызывает PathBuilder.AppendChar(TEXT('/'))
1234   Вызывает PathBuilder.Append(Components[Index])
1236   Обновляет DisplayPath операцией += с TEXT('/')
1237   Если (Index + 1 == Components.Num())
1239     Обновляет DisplayPath операцией += с InItem.GetDisplayName().ToString()
1241   Иначе
1243     Объявляет — const FContentBrowserItem Item = GetItemAtPath(FName(PathBuilder), EContentBrowserItemTypeFilter::IncludeFolders);
1244     Если (Item.IsValid())
1246       Обновляет DisplayPath операцией += с Item.GetDisplayName().ToString()
1248     Иначе
1250       Обновляет DisplayPath операцией += с Components[Index]
1255 Возвращает FText::FromString(MoveTemp(DisplayPath))
```

<a id="sym-1019749"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay::__anon662278c61002

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1223 · function

```
UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay::__anon662278c61002(FStringView Component)
```

Лямбда AST · строки 1223–1228

```
1222 Захват лямбды — [&Components]
1224 Если (!Component.IsEmpty())
1226   Вызывает Components.Add(Component)
```

<a id="sym-1019750"></a>

## UContentBrowserDataSubsystem::SetGenerateVirtualPathPrefixDelegate

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1258 · function

```
void UContentBrowserDataSubsystem::SetGenerateVirtualPathPrefixDelegate(const FContentBrowserGenerateVirtualPathDelegate & InDelegate)
```

AST · строки 1258–1263

```
1260 Записывает в GenerateVirtualPathPrefixDelegate значение InDelegate
1261 Вызывает SetVirtualPathTreeNeedsRebuild()
1262 Вызывает RefreshVirtualPathTreeIfNeeded()
```

<a id="sym-1019751"></a>

## UContentBrowserDataSubsystem::OnGenerateVirtualPathPrefix

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1265 · function

```
FContentBrowserGenerateVirtualPathDelegate & UContentBrowserDataSubsystem::OnGenerateVirtualPathPrefix()
```

Границы Ctags · строки 1265–1268

```
1267 Возвращает GenerateVirtualPathPrefixDelegate
```

<a id="sym-1019752"></a>

## UContentBrowserDataSubsystem::UsePluginVersePath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1270 · function

```
bool UContentBrowserDataSubsystem::UsePluginVersePath(const TSharedRef<IPlugin> & Plugin)
```

AST · строки 1270–1277

```
1272 Если (UsePluginVersePathDelegate.IsBound() && !Plugin->GetVersePath().IsEmpty())
1274   Возвращает UsePluginVersePathDelegate.Execute(Plugin)
1276 Возвращает false
```

<a id="sym-1019753"></a>

## UContentBrowserDataSubsystem::SetUsePluginVersePathDelegate

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1279 · function

```
void UContentBrowserDataSubsystem::SetUsePluginVersePathDelegate(FContentBrowserUsePluginVersePathDelegate InDelegate)
```

AST · строки 1279–1284

```
1281 Записывает в UsePluginVersePathDelegate значение MoveTemp(InDelegate)
1282 Вызывает SetVirtualPathTreeNeedsRebuild()
1283 Вызывает RefreshVirtualPathTreeIfNeeded()
```

<a id="sym-1019754"></a>

## UContentBrowserDataSubsystem::GetUsePluginVersePathDelegate

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1286 · function

```
FContentBrowserUsePluginVersePathDelegate & UContentBrowserDataSubsystem::GetUsePluginVersePathDelegate()
```

Границы Ctags · строки 1286–1289

```
1288 Возвращает UsePluginVersePathDelegate
```

<a id="sym-1019755"></a>

## UContentBrowserDataSubsystem::CreateHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1291 · function

```
TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> UContentBrowserDataSubsystem::CreateHideFolderIfEmptyFilter() const
```

AST · строки 1291–1321

```
1293 Если (CreateHideFolderIfEmptyFilterDelegates.IsEmpty())
1295   Возвращает DefaultHideFolderIfEmptyFilter
1298 Объявляет — TArray<TSharedPtr<IContentBrowserHideFolderIfEmptyFilter>> HideFolderIfEmptyFilters;
1299 Вызывает HideFolderIfEmptyFilters.Reserve(1 + CreateHideFolderIfEmptyFilterDelegates.Num())
1301 Если (DefaultHideFolderIfEmptyFilter)
1303   Вызывает HideFolderIfEmptyFilters.Add(DefaultHideFolderIfEmptyFilter)
1306 Перебор — for (const FContentBrowserCreateHideFolderIfEmptyFilter& CreateHideFolderIfEmptyFilter : CreateHideFolderIfEmptyFilterDelegates)
1308   Объявляет — TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> HideFolderIfEmptyFilter = CreateHideFolderIfEmptyFilter.Execute();
1309   Если (HideFolderIfEmptyFilter.IsValid())
1311     Вызывает HideFolderIfEmptyFilters.Add(MoveTemp(HideFolderIfEmptyFilter))
1315 Если (HideFolderIfEmptyFilters.Num() == 1)
1317   Возвращает HideFolderIfEmptyFilters[0]
1320 Возвращает MakeShared<ContentBrowserDataSubsystem::FMergedHideFolderIfEmptyFilter>(MoveTemp(HideFolderIfEmptyFilters))
```

<a id="sym-1019756"></a>

## UContentBrowserDataSubsystem::RegisterCreateHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1323 · function

```
FDelegateHandle UContentBrowserDataSubsystem::RegisterCreateHideFolderIfEmptyFilter(FContentBrowserCreateHideFolderIfEmptyFilter Delegate)
```

AST · строки 1323–1326

```
1325 Возвращает CreateHideFolderIfEmptyFilterDelegates.Add_GetRef(MoveTemp(Delegate)).GetHandle()
```

<a id="sym-1019757"></a>

## UContentBrowserDataSubsystem::UnregisterCreateHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1328 · function

```
void UContentBrowserDataSubsystem::UnregisterCreateHideFolderIfEmptyFilter(FDelegateHandle DelegateHandle)
```

AST · строки 1328–1338

```
1330 Объявляет — int32 Index = CreateHideFolderIfEmptyFilterDelegates.IndexOfByPredicate([DelegateHandle](const FContentBrowserCreateHideFolderIfEmptyFilter& Delegate) { return DelegateHandle == Delegate.GetHandle(); });
1334 Если (Index != INDEX_NONE)
1336   Вызывает CreateHideFolderIfEmptyFilterDelegates.RemoveAtSwap(Index)
```

<a id="sym-1019758"></a>

## UContentBrowserDataSubsystem::UnregisterCreateHideFolderIfEmptyFilter::__anon662278c61102

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1331 · function

```
UContentBrowserDataSubsystem::UnregisterCreateHideFolderIfEmptyFilter::__anon662278c61102(const FContentBrowserCreateHideFolderIfEmptyFilter& Delegate)
```

Лямбда AST · строки 1331–1333

```
1330 Захват лямбды — [DelegateHandle]
1332 Возвращает DelegateHandle == Delegate.GetHandle()
```

<a id="sym-1019759"></a>

## UContentBrowserDataSubsystem::GetAllFolderPrefix

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1340 · function

```
const FString & UContentBrowserDataSubsystem::GetAllFolderPrefix() const
```

Границы Ctags · строки 1340–1343

```
1342 Возвращает AllFolderPrefix
```

<a id="sym-1019760"></a>

## UContentBrowserDataSubsystem::GetEditableFolderPermissionList

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1345 · function

```
TSharedRef<FPathPermissionList> & UContentBrowserDataSubsystem::GetEditableFolderPermissionList()
```

Границы Ctags · строки 1345–1348

```
1347 Возвращает EditableFolderPermissionList
```

<a id="sym-1019761"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1350 · function

```
EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(const FStringView InPath,FStringBuilderBase & OutPath) const
```

AST · строки 1350–1384

```
1352 Объявляет — FNameBuilder FoundVirtualPath;
1353 Перебор — for (const auto& ActiveDataSourcePair : ActiveDataSources)
1355   Объявляет — UContentBrowserDataSource* DataSource = ActiveDataSourcePair.Value;
1356   Объявляет — const EContentBrowserPathType PathType = DataSource->TryConvertVirtualPath(InPath, OutPath);
1357   Если (PathType != EContentBrowserPathType::None)
1359     Если (PathType == EContentBrowserPathType::Internal)
1361       Возвращает PathType
1363     Иначе
1363       Если (PathType == EContentBrowserPathType::Virtual)
1368         Вызывает FoundVirtualPath.Reset()
1369         Вызывает FoundVirtualPath.Append(OutPath)
1374 Если (FoundVirtualPath.Len() > 0)
1376   Вызывает OutPath.Reset()
1377   Вызывает OutPath.Append(FoundVirtualPath)
1378   Возвращает EContentBrowserPathType::Virtual
1380 Иначе
1382   Возвращает EContentBrowserPathType::None
```

<a id="sym-1019762"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1386 · function

```
EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(FStringView InPath,FString & OutPath) const
```

AST · строки 1386–1392

```
1388 Объявляет — FNameBuilder OutPathBuilder;
1389 Объявляет — const EContentBrowserPathType ConvertedType = TryConvertVirtualPath(InPath, OutPathBuilder);
1390 Записывает в OutPath значение FString(FStringView(OutPathBuilder))
1391 Возвращает ConvertedType
```

<a id="sym-1019763"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1394 · function

```
EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(FStringView InPath,FName & OutPath) const
```

AST · строки 1394–1400

```
1396 Объявляет — FNameBuilder OutPathBuilder;
1397 Объявляет — const EContentBrowserPathType ConvertedType = TryConvertVirtualPath(InPath, OutPathBuilder);
1398 Записывает в OutPath значение FName(FStringView(OutPathBuilder))
1399 Возвращает ConvertedType
```

<a id="sym-1019764"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1402 · function

```
EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(FName InPath,FName & OutPath) const
```

AST · строки 1402–1408

```
1404 Объявляет — FNameBuilder OutPathBuilder;
1405 Объявляет — const EContentBrowserPathType ConvertedType = TryConvertVirtualPath(FNameBuilder(InPath), OutPathBuilder);
1406 Записывает в OutPath значение FName(FStringView(OutPathBuilder))
1407 Возвращает ConvertedType
```

<a id="sym-1019765"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPathsToInternal

Source/Editor/ContentBrowserData/Private/ContentBrowserDataSubsystem.cpp, строка 1410 · function

```
TArray<FString> UContentBrowserDataSubsystem::TryConvertVirtualPathsToInternal(const TArray<FString> & InPaths) const
```

AST · строки 1410–1425

```
1412 Объявляет — TArray<FString> InternalPaths;
1413 Вызывает InternalPaths.Reserve(InPaths.Num())
1415 Перебор — for (const FString& VirtualPath : InPaths)
1417   Объявляет — FString ConvertedPath;
1418   Если (TryConvertVirtualPath(VirtualPath, ConvertedPath) == EContentBrowserPathType::Internal)
1420     Вызывает InternalPaths.Add(MoveTemp(ConvertedPath))
1424 Возвращает InternalPaths
```

<a id="sym-1019766"></a>

## ContentBrowserDataUtils::CalculateFolderDepthOfPath

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 26 · function

```
int32 ContentBrowserDataUtils::CalculateFolderDepthOfPath(const FStringView InPath)
```

AST · строки 26–46

```
28 Объявляет — int32 Depth = 0;
29 Если (InPath.Len() > 1)
31   Операция — ++Depth
34   Объявляет — const TCHAR* Current = InPath.GetData() + 1;
35   Объявляет — const TCHAR* End = InPath.GetData() + InPath.Len() - 1;
36   Цикл — for (; Current != End; ++Current)
38     Если (*Current == TEXT('/'))
40       Операция — ++Depth
45 Возвращает Depth
```

<a id="sym-1019767"></a>

## ContentBrowserDataUtils::IsTopLevelFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 48 · function

```
bool ContentBrowserDataUtils::IsTopLevelFolder(const FStringView InFolderPath)
```

AST · строки 48–63

```
50 Объявляет — int32 SlashCount = 0;
51 Перебор — for (const TCHAR PathChar : InFolderPath)
53   Если (PathChar == TEXT('/'))
55     Если (++SlashCount > 1)
57       Выходит из ближайшего цикла или switch — break;
62 Возвращает SlashCount == 1
```

<a id="sym-1019768"></a>

## ContentBrowserDataUtils::IsTopLevelFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 65 · function

```
bool ContentBrowserDataUtils::IsTopLevelFolder(const FName InFolderPath)
```

AST · строки 65–68

```
67 Возвращает IsTopLevelFolder(FNameBuilder(InFolderPath))
```

<a id="sym-1019769"></a>

## ContentBrowserDataUtils::GetMaxFolderDepthRequiredForAttributeFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 70 · function

```
int32 ContentBrowserDataUtils::GetMaxFolderDepthRequiredForAttributeFilter()
```

AST · строки 70–77

```
72 Объявляет — static const int32 MaxFolderDepthToCheck = FMath::Max( ContentBrowserDataUtils::CalculateFolderDepthOfPath(FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir()).LeftChop(1)) , 2);
76 Возвращает MaxFolderDepthToCheck
```

<a id="sym-1019770"></a>

## ContentBrowserDataUtils::PathPassesAttributeFilter

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 79 · function

```
bool ContentBrowserDataUtils::PathPassesAttributeFilter(const FStringView InPath,const int32 InAlreadyCheckedDepth,const EContentBrowserItemAttributeFilter InAttributeFilter)
```

AST · строки 79–205

```
83 Объявляет — static const FString ProjectContentRootName = TEXT("Game");
84 Объявляет — static const FString EngineContentRootName = TEXT("Engine");
85 Объявляет — static const FString LocalizationFolderName = TEXT("L10N");
86 Объявляет — static const FString ExternalActorsFolderName = FPackagePath::GetExternalActorsFolderName();
87 Объявляет — static const FString ExternalObjectsFolderName = FPackagePath::GetExternalObjectsFolderName();
88 Объявляет — static const FString DeveloperPathWithoutSlash = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir()).LeftChop(1);
89 Объявляет — static const int32 DevelopersFolderDepth = ContentBrowserDataUtils::CalculateFolderDepthOfPath(DeveloperPathWithoutSlash);
90 Объявляет — const int32 MaxFolderDepthToCheck = ContentBrowserDataUtils::GetMaxFolderDepthRequiredForAttributeFilter();
92 Объявляет — static auto GetRootFolderNameFromPath = [](const FStringView InFullPath) { FStringView Result(InFullPath); // Remove '/' from start if (Result.StartsWith(TEXT('/'))) { Result.RightChopInline(1); } // Return up until just before next '/' int32 FoundIndex = INDEX_NONE; if (Result.FindChar(TEXT('/'), FoundIndex)) { Result.LeftInline(FoundIndex); } return Result; };
112 Если (InAlreadyCheckedDepth < MaxFolderDepthToCheck)
114   Если (InAlreadyCheckedDepth < 2)
116     Объявляет — FStringView RootName = GetRootFolderNameFromPath(InPath);
117     Если (RootName.Len() == 0)
119       Возвращает true
123     Если (InAlreadyCheckedDepth < 1)
125       Объявляет — const bool bIncludeProject = EnumHasAnyFlags(InAttributeFilter, EContentBrowserItemAttributeFilter::IncludeProject);
126       Объявляет — const bool bIncludeEngine = EnumHasAnyFlags(InAttributeFilter, EContentBrowserItemAttributeFilter::IncludeEngine);
127       Объявляет — const bool bIncludePlugins = EnumHasAnyFlags(InAttributeFilter, EContentBrowserItemAttributeFilter::IncludePlugins);
128       Если (!bIncludePlugins || !bIncludeEngine || !bIncludeProject)
130         Если (RootName.Equals(ProjectContentRootName))
132           Если (!bIncludeProject)
134             Возвращает false
137         Иначе
137           Если (RootName.Equals(EngineContentRootName))
139             Если (!bIncludeEngine)
141               Возвращает false
144           Иначе
146             Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(RootName))
148               Если (Plugin->IsEnabled() && Plugin->CanContainContent())
150                 Если (!bIncludePlugins)
152                   Возвращает false
155                 Объявляет — const EPluginLoadedFrom PluginSource = Plugin->GetLoadedFrom();
156                 Если (PluginSource == EPluginLoadedFrom::Engine)
158                   Если (!bIncludeEngine)
160                     Возвращает false
163                 Иначе
163                   Если (PluginSource == EPluginLoadedFrom::Project)
165                     Если (!bIncludeProject)
167                       Возвращает false
176     Объявляет — const FStringView AfterFirstFolder = InPath.RightChop(RootName.Len() + 2);
177     Если (AfterFirstFolder.StartsWith(ExternalActorsFolderName) && (AfterFirstFolder.Len() == ExternalActorsFolderName.Len() || AfterFirstFolder[ExternalActorsFolderName.Len()] == TEXT('/')))
179       Возвращает false
181     Если (AfterFirstFolder.StartsWith(ExternalObjectsFolderName) && (AfterFirstFolder.Len() == ExternalObjectsFolderName.Len() || AfterFirstFolder[ExternalObjectsFolderName.Len()] == TEXT('/')))
183       Возвращает false
186     Если (!EnumHasAnyFlags(InAttributeFilter, EContentBrowserItemAttributeFilter::IncludeLocalized))
188       Если (AfterFirstFolder.StartsWith(LocalizationFolderName) && (AfterFirstFolder.Len() == LocalizationFolderName.Len() || AfterFirstFolder[LocalizationFolderName.Len()] == TEXT('/')))
190         Возвращает false
195   Если (InAlreadyCheckedDepth < DevelopersFolderDepth && !EnumHasAnyFlags(InAttributeFilter, EContentBrowserItemAttributeFilter::IncludeDeveloper))
197     Если (InPath.StartsWith(DeveloperPathWithoutSlash) && (InPath.Len() == DeveloperPathWithoutSlash.Len() || InPath[DeveloperPathWithoutSlash.Len()] == TEXT('/')))
199       Возвращает false
204 Возвращает true
```

<a id="sym-1019771"></a>

## ContentBrowserDataUtils::PathPassesAttributeFilter::__anonbf4d12c80102

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 93 · function

```
ContentBrowserDataUtils::PathPassesAttributeFilter::__anonbf4d12c80102(const FStringView InFullPath)
```

Лямбда AST · строки 93–110

```
92 Захват лямбды — []
94 Объявляет — FStringView Result(InFullPath);
97 Если (Result.StartsWith(TEXT('/')))
99   Вызывает Result.RightChopInline(1)
103 Объявляет — int32 FoundIndex = INDEX_NONE;
104 Если (Result.FindChar(TEXT('/'), FoundIndex))
106   Вызывает Result.LeftInline(FoundIndex)
109 Возвращает Result
```

<a id="sym-1019772"></a>

## ContentBrowserDataUtils::GetFolderItemDisplayNameOverride

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 207 · function

```
FText ContentBrowserDataUtils::GetFolderItemDisplayNameOverride(const FName InFolderPath,const FString & InFolderItemName,const bool bIsClassesFolder,const bool bIsCookedPath)
```

AST · строки 207–303

```
209 Если (InFolderItemName.IsEmpty())
211   Возвращает FText::GetEmpty()
214 Объявляет — FText FolderDisplayNameOverride;
216 Если (!bIsClassesFolder)
218   Объявляет — static const FName GameRootPath = "/Game";
219   Объявляет — static const FName EngineRootPath = "/Engine";
221   Если (InFolderPath == GameRootPath)
223     Записывает в FolderDisplayNameOverride значение LOCTEXT("GameFolderDisplayName", "Content")
225   Иначе
225     Если (InFolderPath == EngineRootPath)
227       Если (GetDefault<UContentBrowserSettings>()->bOrganizeFolders)
229         Записывает в FolderDisplayNameOverride значение LOCTEXT("EngineOrganizedFolderDisplayName", "Content")
231       Иначе
233         Записывает в FolderDisplayNameOverride значение LOCTEXT("EngineFolderDisplayName", "Engine Content")
238 Если (FolderDisplayNameOverride.IsEmpty())
240   Если (IsTopLevelFolder(FStringView(FNameBuilder(InFolderPath))))
242     Объявляет — FStringView TopLevelFolderName(InFolderItemName);
244     Если (bIsClassesFolder)
246       Объявляет — static const FString ClassesPrefix = TEXT("Classes_");
247       Если (TopLevelFolderName.StartsWith(ClassesPrefix))
249         Вызывает TopLevelFolderName.RightChopInline(ClassesPrefix.Len())
254     Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TopLevelFolderName);
255     Если (Plugin)
257       Объявляет — UContentBrowserDataSubsystem* ContentBrowser = IContentBrowserDataModule::Get().GetSubsystem();
258       Если (ContentBrowser && ContentBrowser->UsePluginVersePath(Plugin.ToSharedRef()))
260         Записывает в FolderDisplayNameOverride значение FText::FromString(FPaths::GetPathLeaf(Plugin->GetVersePath()))
264     Если (FolderDisplayNameOverride.IsEmpty())
266       Объявляет — FString OverrideName;
267       Если (GetDefault<UContentBrowserSettings>()->bDisplayFriendlyNameForPluginFolders && Plugin && Plugin->GetFriendlyName().Len() > 0)
269         Записывает в OverrideName значение Plugin->GetFriendlyName()
271       Если (OverrideName.IsEmpty())
273         Записывает в OverrideName значение TopLevelFolderName
276       Если (bIsClassesFolder)
278         Записывает в FolderDisplayNameOverride значение FText::Format(LOCTEXT("ClassFolderDisplayNameFmt", "{0} C++ Classes"), FText::AsCultureInvariant(OverrideName))
280       Иначе
282         Объявляет — bool bDisplayContentFolderSuffix = GetDefault<UContentBrowserSettings>()->bDisplayContentFolderSuffix;
283         Если (bDisplayContentFolderSuffix && Plugin && Plugin->GetDescriptor().Modules.Num() == 0 && bIsCookedPath)
286           Записывает в bDisplayContentFolderSuffix значение false
289         Если (bDisplayContentFolderSuffix)
291           Записывает в FolderDisplayNameOverride значение FText::Format(LOCTEXT("ContentFolderDisplayNameFmt", "{0} Content"), FText::AsCultureInvariant(OverrideName))
293         Иначе
295           Записывает в FolderDisplayNameOverride значение FText::AsCultureInvariant(OverrideName)
302 Возвращает FolderDisplayNameOverride
```

<a id="sym-1019773"></a>

## ContentBrowserDataUtils::IsPrimaryAsset

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 305 · function

```
bool ContentBrowserDataUtils::IsPrimaryAsset(const FAssetData & InAssetData)
```

AST · строки 305–336

```
307 Если (InAssetData.AssetClassPath == UVerseClass::VerseClassTopLevelAssetPath || InAssetData.AssetClassPath == UVerseStruct::VerseStructTopLevelAssetPath)
311   Возвращает false
315 Если (InAssetData.FindTag(Verse::InternalCodegenAssetRegistryTagName))
317   Возвращает false
324 Если (InAssetData.HasAnyPackageFlags(PKG_Cooked | PKG_FilterEditorOnly))
328   Возвращает !InAssetData.IsRedirector() || InAssetData.IsUAsset()
330 Иначе
333   Объявляет — bool bIsExternalAsset = !InAssetData.GetOptionalOuterPathName().IsNone();
334   Возвращает !bIsExternalAsset && InAssetData.IsUAsset()
```

<a id="sym-1019774"></a>

## ContentBrowserDataUtils::IsPrimaryAsset

Source/Editor/ContentBrowserData/Private/ContentBrowserDataUtils.cpp, строка 338 · function

```
bool ContentBrowserDataUtils::IsPrimaryAsset(UObject * InObject)
```

AST · строки 338–355

```
340 Если (const UVerseClass* VerseClass = Cast<UVerseClass>(InObject))
344   Возвращает false
346 Если (Verse::IsInternalCodegenAsset(*InObject))
348   Возвращает false
352 Объявляет — const bool bIsExternalAsset = InObject->IsPackageExternal();
354 Возвращает !bIsExternalAsset && FAssetData::IsUAsset(InObject)
```

<a id="sym-1019775"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 13 · function

```
FContentBrowserItem::FContentBrowserItem(FContentBrowserItemData && InItem)
```

AST · строки 13–17

```
15 Вызывает checkf(InItem.IsValid(), TEXT("Items must be valid!"))
16 Вызывает ItemDataArray.Emplace(MoveTemp(InItem))
```

<a id="sym-1019776"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 19 · function

```
FContentBrowserItem::FContentBrowserItem(const FContentBrowserItemData & InItem)
```

AST · строки 19–23

```
21 Вызывает checkf(InItem.IsValid(), TEXT("Items must be valid!"))
22 Вызывает ItemDataArray.Emplace(InItem)
```

<a id="sym-1019777"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 25 · function

```
FContentBrowserItem::FContentBrowserItem(TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 25–46

```
26 Инициализирует — : ItemDataArray(InItems.GetData(), InItems.Num())
28 Ветка препроцессора — #if DO_CHECK
29   Объявляет — FName PrimaryItemPath;
30   Объявляет — EContentBrowserItemFlags PrimaryItemType = EContentBrowserItemFlags::None;
31   Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
33     Вызывает checkf(ItemData.IsValid(), TEXT("Items must be valid!"))
35     Объявляет — const FName ItemPath = ItemData.GetVirtualPath();
36     Объявляет — const EContentBrowserItemFlags ItemType = ItemData.GetItemType();
38     Вызывает checkf(PrimaryItemPath.IsNone() || PrimaryItemPath == ItemPath, TEXT("All items must have the same path!"))
39     Вызывает checkf(PrimaryItemType == EContentBrowserItemFlags::None || PrimaryItemType == ItemType, TEXT("All items must be the same type!"))
41     Записывает в PrimaryItemPath значение ItemPath
42     Записывает в PrimaryItemType значение ItemType
44   Вызывает checkf(ItemDataArray.Num() <= 1 || PrimaryItemType == EContentBrowserItemFlags::Type_Folder, TEXT("Only folders can contain multiple items!"))
```

<a id="sym-1019778"></a>

## FContentBrowserItem::GetInternalItems

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 48 · function

```
FContentBrowserItem::FItemDataArrayView FContentBrowserItem::GetInternalItems() const
```

Возвращает результат MakeArrayView с аргументами ItemDataArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeArrayView(ItemDataArray)
```

<a id="sym-1019779"></a>

## FContentBrowserItem::GetPrimaryInternalItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 53 · function

```
const FContentBrowserItemData * FContentBrowserItem::GetPrimaryInternalItem() const
```

AST · строки 53–58

```
55 Возвращает ItemDataArray.Num() > 0 ? &ItemDataArray[0] : nullptr
```

<a id="sym-1019780"></a>

## FContentBrowserItem::IsValid

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 60 · function

```
bool FContentBrowserItem::IsValid() const
```

AST · строки 60–63

```
62 Возвращает ItemDataArray.Num() > 0
```

<a id="sym-1019781"></a>

## FContentBrowserItem::Append

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 65 · function

```
void FContentBrowserItem::Append(const FContentBrowserItem & InOther)
```

AST · строки 65–76

```
67 Ветка препроцессора — #if DO_CHECK
68   Объявляет — FText ErrorText;
69   Если (!TryAppend(InOther, &ErrorText))
71     Вызывает checkf(false, TEXT("Failed to append item '%s': %s"), *UContentBrowserItemLibrary::GetVirtualPath(InOther).ToString(), *ErrorText.ToString())
73   Ветка препроцессора — #else
74     Вызывает TryAppend(InOther)
```

<a id="sym-1019782"></a>

## FContentBrowserItem::TryAppend

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 78 · function

```
bool FContentBrowserItem::TryAppend(const FContentBrowserItem & InOther,FText * OutError)
```

AST · строки 78–115

```
80 Объявляет — const FContentBrowserItemData* OtherPrimaryItemData = InOther.GetPrimaryInternalItem();
81 Если (!OtherPrimaryItemData)
84   Возвращает true
88 Если (TryAppend(*OtherPrimaryItemData, OutError))
90   Если (OtherPrimaryItemData->IsFolder())
93     Перебор — for (const FContentBrowserItemData& OtherItemData : InOther.ItemDataArray)
96       Если (OtherPrimaryItemData != &OtherItemData)
98         Если (FContentBrowserItemData* FoundItem = ItemDataArray.FindByKey(OtherItemData))
101           Записывает в *FoundItem значение OtherItemData
103         Иначе
105           Вызывает ItemDataArray.Add(OtherItemData)
111   Возвращает true
114 Возвращает false
```

<a id="sym-1019783"></a>

## FContentBrowserItem::Append

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 117 · function

```
void FContentBrowserItem::Append(const FContentBrowserItemData & InOther)
```

AST · строки 117–128

```
119 Ветка препроцессора — #if DO_CHECK
120   Объявляет — FText ErrorText;
121   Если (!TryAppend(InOther, &ErrorText))
123     Вызывает checkf(false, TEXT("Failed to append item '%s': %s"), *InOther.GetVirtualPath().ToString(), *ErrorText.ToString())
125   Ветка препроцессора — #else
126     Вызывает TryAppend(InOther)
```

<a id="sym-1019784"></a>

## FContentBrowserItem::TryAppend

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 130 · function

```
bool FContentBrowserItem::TryAppend(const FContentBrowserItemData & InOther,FText * OutError)
```

AST · строки 130–198

```
132 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
133 Если (!PrimaryItemData)
136   Вызывает ItemDataArray.Add(InOther)
137   Возвращает true
140 Если (PrimaryItemData->GetVirtualPath() != InOther.GetVirtualPath())
142   Если (OutError)
144     Записывает в *OutError значение LOCTEXT("AppendError_DifferentPaths", "The items had different paths")
146   Возвращает false
149 Объявляет — const EContentBrowserItemFlags PrimaryItemType = PrimaryItemData->GetItemType();
150 Если (PrimaryItemType != InOther.GetItemType())
152   Если (OutError)
154     Записывает в *OutError значение LOCTEXT("AppendError_DifferentTypes", "The items had different types")
156   Возвращает false
159 Выбор ветви — switch (PrimaryItemType)
161   Ветка EContentBrowserItemFlags::Type_Folder
163     Если (FContentBrowserItemData* FoundItem = ItemDataArray.FindByKey(InOther))
166       Записывает в *FoundItem значение InOther
168     Иначе
170       Вызывает ItemDataArray.Add(InOther)
173     Выходит из ближайшего цикла или switch — break;
175   Ветка EContentBrowserItemFlags::Type_File
177     Если (ItemDataArray[0] == InOther)
180       Записывает в ItemDataArray[0] значение InOther
182     Иначе
184       Если (OutError)
186         Записывает в *OutError значение LOCTEXT("AppendError_FileSingleItem", "Files can only contain a single item")
188       Возвращает false
190     Выходит из ближайшего цикла или switch — break;
192   Ветка default
193     Вызывает checkf(false, TEXT("Unexpected EContentBrowserItemFlags::Type flag!"))
194     Выходит из ближайшего цикла или switch — break;
197 Возвращает true
```

<a id="sym-1019785"></a>

## FContentBrowserItem::Remove

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 200 · function

```
void FContentBrowserItem::Remove(const FContentBrowserItem & InOther)
```

AST · строки 200–211

```
202 Ветка препроцессора — #if DO_CHECK
203   Объявляет — FText ErrorText;
204   Если (!TryRemove(InOther, &ErrorText))
206     Вызывает checkf(false, TEXT("Failed to remove item '%s': %s"), *UContentBrowserItemLibrary::GetVirtualPath(InOther).ToString(), *ErrorText.ToString())
208   Ветка препроцессора — #else
209     Вызывает TryRemove(InOther)
```

<a id="sym-1019786"></a>

## FContentBrowserItem::TryRemove

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 213 · function

```
bool FContentBrowserItem::TryRemove(const FContentBrowserItem & InOther,FText * OutError)
```

AST · строки 213–237

```
215 Объявляет — const FContentBrowserItemData* OtherPrimaryItemData = InOther.GetPrimaryInternalItem();
216 Если (!OtherPrimaryItemData)
219   Возвращает true
223 Если (TryRemove(*OtherPrimaryItemData, OutError))
225   Если (OtherPrimaryItemData->IsFolder())
228     Вызывает ItemDataArray.RemoveAll([&InOther](const FContentBrowserItemData& InItemData) { return InOther.ItemDataArray.Contains(InItemData); })
233   Возвращает true
236 Возвращает false
```

<a id="sym-1019787"></a>

## FContentBrowserItem::TryRemove::__anonfc723a0c0102

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 229 · function

```
FContentBrowserItem::TryRemove::__anonfc723a0c0102(const FContentBrowserItemData& InItemData)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [&InOther]
230 Возвращает InOther.ItemDataArray.Contains(InItemData)
```

<a id="sym-1019788"></a>

## FContentBrowserItem::Remove

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 239 · function

```
void FContentBrowserItem::Remove(const FContentBrowserItemData & InOther)
```

AST · строки 239–250

```
241 Ветка препроцессора — #if DO_CHECK
242   Объявляет — FText ErrorText;
243   Если (!TryRemove(InOther, &ErrorText))
245     Вызывает checkf(false, TEXT("Failed to remove item '%s': %s"), *InOther.GetVirtualPath().ToString(), *ErrorText.ToString())
247   Ветка препроцессора — #else
248     Вызывает TryRemove(InOther)
```

<a id="sym-1019789"></a>

## FContentBrowserItem::TryRemove

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 252 · function

```
bool FContentBrowserItem::TryRemove(const FContentBrowserItemData & InOther,FText * OutError)
```

AST · строки 252–282

```
254 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
255 Если (!PrimaryItemData)
258   Возвращает true
261 Если (PrimaryItemData->GetVirtualPath() != InOther.GetVirtualPath())
263   Если (OutError)
265     Записывает в *OutError значение LOCTEXT("RemoveError_DifferentPaths", "The items had different paths")
267   Возвращает false
270 Если (PrimaryItemData->GetItemType() != InOther.GetItemType())
272   Если (OutError)
274     Записывает в *OutError значение LOCTEXT("RemoveError_DifferentTypes", "The items had different types")
276   Возвращает false
280 Вызывает ItemDataArray.Remove(InOther)
281 Возвращает true
```

<a id="sym-1019790"></a>

## FContentBrowserItem::TryRemove

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 284 · function

```
FContentBrowserItemData FContentBrowserItem::TryRemove(const FContentBrowserMinimalItemData & InKey,FText * OutError)
```

AST · строки 284–309

```
286 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
287 Если (!PrimaryItemData)
290   Возвращает FContentBrowserItemData()
294 Объявляет — int32 Index = ItemDataArray.IndexOfByPredicate([Key=InKey](const FContentBrowserItemData& Data) { return Key == FContentBrowserMinimalItemData(Data); });
295 Если (Index != INDEX_NONE)
297   Объявляет — FContentBrowserItemData Data = MoveTemp(ItemDataArray[Index]);
298   Вызывает ItemDataArray.RemoveAt(Index)
299   Возвращает MoveTemp(Data)
301 Иначе
303   Если (OutError)
305     Записывает в *OutError значение LOCTEXT("RemoveError_KeyMismatch", "No data matching given key")
307   Возвращает FContentBrowserItemData()
```

<a id="sym-1019791"></a>

## FContentBrowserItem::TryRemove::__anonfc723a0c0202

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 294 · function

```
FContentBrowserItem::TryRemove::__anonfc723a0c0202(const FContentBrowserItemData& Data)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [Key=InKey]
294 Возвращает Key == FContentBrowserMinimalItemData(Data)
```

<a id="sym-1019792"></a>

## FContentBrowserItem::IsFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 310 · function

```
bool FContentBrowserItem::IsFolder() const
```

AST · строки 310–314

```
312 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
313 Возвращает PrimaryItemData && PrimaryItemData->IsFolder()
```

<a id="sym-1019793"></a>

## FContentBrowserItem::IsFile

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 316 · function

```
bool FContentBrowserItem::IsFile() const
```

AST · строки 316–320

```
318 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
319 Возвращает PrimaryItemData && PrimaryItemData->IsFile()
```

<a id="sym-1019794"></a>

## FContentBrowserItem::IsInPlugin

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 322 · function

```
bool FContentBrowserItem::IsInPlugin() const
```

AST · строки 322–326

```
324 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
325 Возвращает PrimaryItemData && PrimaryItemData->IsPlugin()
```

<a id="sym-1019795"></a>

## FContentBrowserItem::IsSupported

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 328 · function

```
bool FContentBrowserItem::IsSupported() const
```

AST · строки 328–332

```
330 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
331 Возвращает PrimaryItemData && PrimaryItemData->IsSupported()
```

<a id="sym-1019796"></a>

## FContentBrowserItem::IsTemporary

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 334 · function

```
bool FContentBrowserItem::IsTemporary() const
```

AST · строки 334–338

```
336 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
337 Возвращает PrimaryItemData && PrimaryItemData->IsTemporary()
```

<a id="sym-1019797"></a>

## FContentBrowserItem::IsDisplayOnlyFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 340 · function

```
bool FContentBrowserItem::IsDisplayOnlyFolder() const
```

AST · строки 340–344

```
342 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
343 Возвращает PrimaryItemData && PrimaryItemData->IsDisplayOnlyFolder()
```

<a id="sym-1019798"></a>

## FContentBrowserItem::GetItemFlags

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 346 · function

```
EContentBrowserItemFlags FContentBrowserItem::GetItemFlags() const
```

AST · строки 346–352

```
348 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
349 Возвращает PrimaryItemData ? PrimaryItemData->GetItemFlags() : EContentBrowserItemFlags::None
```

<a id="sym-1019799"></a>

## FContentBrowserItem::GetItemType

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 354 · function

```
EContentBrowserItemFlags FContentBrowserItem::GetItemType() const
```

AST · строки 354–360

```
356 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
357 Возвращает PrimaryItemData ? PrimaryItemData->GetItemType() : EContentBrowserItemFlags::None
```

<a id="sym-1019800"></a>

## FContentBrowserItem::GetItemCategory

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 362 · function

```
EContentBrowserItemFlags FContentBrowserItem::GetItemCategory() const
```

AST · строки 362–368

```
364 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
365 Возвращает PrimaryItemData ? PrimaryItemData->GetItemCategory() : EContentBrowserItemFlags::None
```

<a id="sym-1019801"></a>

## FContentBrowserItem::GetItemTemporaryReason

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 370 · function

```
EContentBrowserItemFlags FContentBrowserItem::GetItemTemporaryReason() const
```

AST · строки 370–376

```
372 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
373 Возвращает PrimaryItemData ? PrimaryItemData->GetItemTemporaryReason() : EContentBrowserItemFlags::None
```

<a id="sym-1019802"></a>

## FContentBrowserItem::GetVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 378 · function

```
FName FContentBrowserItem::GetVirtualPath() const
```

AST · строки 378–384

```
380 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
381 Возвращает PrimaryItemData ? PrimaryItemData->GetVirtualPath() : FName()
```

<a id="sym-1019803"></a>

## FContentBrowserItem::GetInvariantPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 386 · function

```
FName FContentBrowserItem::GetInvariantPath() const
```

AST · строки 386–392

```
388 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
389 Возвращает PrimaryItemData ? PrimaryItemData->GetInvariantPath() : FName()
```

<a id="sym-1019804"></a>

## FContentBrowserItem::GetInternalPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 394 · function

```
FName FContentBrowserItem::GetInternalPath() const
```

AST · строки 394–400

```
396 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
397 Возвращает PrimaryItemData ? PrimaryItemData->GetInternalPath() : FName()
```

<a id="sym-1019805"></a>

## FContentBrowserItem::GetItemName

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 402 · function

```
FName FContentBrowserItem::GetItemName() const
```

AST · строки 402–408

```
404 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
405 Возвращает PrimaryItemData ? PrimaryItemData->GetItemName() : FName()
```

<a id="sym-1019806"></a>

## FContentBrowserItem::GetDisplayName

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 410 · function

```
FText FContentBrowserItem::GetDisplayName() const
```

AST · строки 410–416

```
412 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
413 Возвращает PrimaryItemData ? PrimaryItemData->GetDisplayName() : FText()
```

<a id="sym-1019807"></a>

## FContentBrowserItem::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 418 · function

```
bool FContentBrowserItem::GetItemAssetAccessSpecifier(EAssetAccessSpecifier & OutAssetAccessSpecifier) const
```

AST · строки 418–424

```
420 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
421 Возвращает PrimaryItemData ? PrimaryItemData->GetItemAssetAccessSpecifier(OutAssetAccessSpecifier) : false
```

<a id="sym-1019808"></a>

## FContentBrowserItem::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 426 · function

```
bool FContentBrowserItem::CanModifyItemAssetAccessSpecifier() const
```

AST · строки 426–432

```
428 Объявляет — const FContentBrowserItemData* PrimaryItemData = GetPrimaryInternalItem();
429 Возвращает PrimaryItemData ? PrimaryItemData->CanModifyItemAssetAccessSpecifier() : false
```

<a id="sym-1019809"></a>

## FContentBrowserItemHelper::CallDataSourceImpl

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 438 · function

```
bool FContentBrowserItemHelper::CallDataSourceImpl(const FContentBrowserItem & Item,FuncType Func,ArgTypes &&...Args)
```

AST · строки 438–460

```
440 Объявляет — bool bResult = false;
441 Объявляет — static const FName RootPath = "/";
443 Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = Item.GetInternalItems();
444 Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
446   Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
449     Если (/*ItemDataSource->IsVirtualPathUnderMountRoot(ItemData.GetVirtualPath()) && */(RootPath != ItemData.GetVirtualPath()))
451       Если (ObjectType* CastItemDataSource = Cast<ObjectType>(ItemDataSource))
453         Обновляет bResult операцией |= с Invoke(Func, CastItemDataSource, ItemData, Forward<ArgTypes>(Args)...)
459 Возвращает bResult
```

<a id="sym-1019810"></a>

## FContentBrowserItem::GetItemAttribute

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 463 · function

```
FContentBrowserItemDataAttributeValue FContentBrowserItem::GetItemAttribute(const FName InAttributeKey,const bool InIncludeMetaData) const
```

AST · строки 463–468

```
465 Объявляет — FContentBrowserItemDataAttributeValue AttributeValue;
466 Вызывает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, GetItemAttribute), InIncludeMetaData, InAttributeKey, AttributeValue)
467 Возвращает AttributeValue
```

<a id="sym-1019811"></a>

## FContentBrowserItem::GetItemAttributes

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 470 · function

```
FContentBrowserItemDataAttributeValues FContentBrowserItem::GetItemAttributes(const bool InIncludeMetaData) const
```

AST · строки 470–475

```
472 Объявляет — FContentBrowserItemDataAttributeValues AttributeValues;
473 Вызывает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, GetItemAttributes), InIncludeMetaData, AttributeValues)
474 Возвращает AttributeValues
```

<a id="sym-1019812"></a>

## FContentBrowserItem::GetItemPhysicalPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 477 · function

```
bool FContentBrowserItem::GetItemPhysicalPath(FString & OutDiskPath) const
```

AST · строки 477–480

```
479 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, GetItemPhysicalPath), OutDiskPath)
```

<a id="sym-1019813"></a>

## FContentBrowserItem::IsDirty

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 482 · function

```
bool FContentBrowserItem::IsDirty() const
```

AST · строки 482–485

```
484 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, IsItemDirty))
```

<a id="sym-1019814"></a>

## FContentBrowserItem::CanEdit

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 487 · function

```
bool FContentBrowserItem::CanEdit(FText * OutErrorMsg) const
```

AST · строки 487–490

```
489 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanEditItem), OutErrorMsg)
```

<a id="sym-1019815"></a>

## FContentBrowserItem::Edit

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 492 · function

```
bool FContentBrowserItem::Edit() const
```

AST · строки 492–495

```
494 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, EditItem))
```

<a id="sym-1019816"></a>

## FContentBrowserItem::CanPreview

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 497 · function

```
bool FContentBrowserItem::CanPreview(FText * OutErrorMsg) const
```

AST · строки 497–500

```
499 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanPreviewItem), OutErrorMsg)
```

<a id="sym-1019817"></a>

## FContentBrowserItem::CanView

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 502 · function

```
bool FContentBrowserItem::CanView(FText * OutErrorMsg) const
```

AST · строки 502–505

```
504 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanViewItem), OutErrorMsg)
```

<a id="sym-1019818"></a>

## FContentBrowserItem::Preview

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 507 · function

```
bool FContentBrowserItem::Preview() const
```

AST · строки 507–510

```
509 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, PreviewItem))
```

<a id="sym-1019819"></a>

## FContentBrowserItem::CanDuplicate

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 512 · function

```
bool FContentBrowserItem::CanDuplicate(FText * OutErrorMsg) const
```

AST · строки 512–515

```
514 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanDuplicateItem), OutErrorMsg)
```

<a id="sym-1019820"></a>

## FContentBrowserItem::Duplicate

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 517 · function

```
FContentBrowserItemDataTemporaryContext FContentBrowserItem::Duplicate() const
```

AST · строки 517–522

```
519 Объявляет — FContentBrowserItemDataTemporaryContext NewItem;
520 Вызывает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, DuplicateItem), NewItem)
521 Возвращает NewItem
```

<a id="sym-1019821"></a>

## FContentBrowserItem::CanSave

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 524 · function

```
bool FContentBrowserItem::CanSave(const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg) const
```

AST · строки 524–527

```
526 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanSaveItem), InSaveFlags, OutErrorMsg)
```

<a id="sym-1019822"></a>

## FContentBrowserItem::Save

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 529 · function

```
bool FContentBrowserItem::Save(const EContentBrowserItemSaveFlags InSaveFlags) const
```

AST · строки 529–532

```
531 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, SaveItem), InSaveFlags)
```

<a id="sym-1019823"></a>

## FContentBrowserItem::CanDelete

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 534 · function

```
bool FContentBrowserItem::CanDelete(FText * OutErrorMsg) const
```

AST · строки 534–537

```
536 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanDeleteItem), OutErrorMsg)
```

<a id="sym-1019824"></a>

## FContentBrowserItem::Delete

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 539 · function

```
bool FContentBrowserItem::Delete() const
```

AST · строки 539–542

```
541 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, DeleteItem))
```

<a id="sym-1019825"></a>

## FContentBrowserItem::CanRename

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 544 · function

```
bool FContentBrowserItem::CanRename(const FString * InNewName,FText * OutErrorMsg) const
```

AST · строки 544–555

```
546 Объявляет — TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> HideFolderIfEmptyFilter;
547 Если (InNewName != nullptr)
550   Объявляет — const UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
551   Записывает в HideFolderIfEmptyFilter значение ContentBrowserData->CreateHideFolderIfEmptyFilter()
554 Возвращает CanRename(InNewName, HideFolderIfEmptyFilter.Get(), OutErrorMsg)
```

<a id="sym-1019826"></a>

## FContentBrowserItem::CanRename

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 557 · function

```
bool FContentBrowserItem::CanRename(const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg) const
```

AST · строки 557–560

```
559 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanRenameItem), InNewName, HideFolderIfEmptyFilter, OutErrorMsg)
```

<a id="sym-1019827"></a>

## FContentBrowserItem::Rename

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 562 · function

```
bool FContentBrowserItem::Rename(const FString & InNewName,FContentBrowserItem * OutNewItem) const
```

AST · строки 562–594

```
564 Объявляет — static const FName RootPath = "/";
566 Объявляет — FContentBrowserItem NewItem;
568 Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
570   Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
573     Если (ItemDataSource->IsVirtualPathUnderMountRoot(ItemData.GetVirtualPath()) && (ItemData.GetVirtualPath() != RootPath))
575       Объявляет — FContentBrowserItemData NewItemData;
576       Если (ItemDataSource->RenameItem(ItemData, InNewName, NewItemData))
578         Вызывает NewItem.Append(MoveTemp(NewItemData))
584 Если (NewItem.IsValid())
586   Если (OutNewItem)
588     Записывает в *OutNewItem значение NewItem
590   Возвращает true
593 Возвращает false
```

<a id="sym-1019828"></a>

## FContentBrowserItem::CanCopy

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 596 · function

```
bool FContentBrowserItem::CanCopy(const FName InDestPath,FText * OutErrorMsg) const
```

AST · строки 596–599

```
598 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanCopyItem), InDestPath, OutErrorMsg)
```

<a id="sym-1019829"></a>

## FContentBrowserItem::Copy

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 601 · function

```
bool FContentBrowserItem::Copy(const FName InDestPath) const
```

AST · строки 601–604

```
603 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CopyItem), InDestPath)
```

<a id="sym-1019830"></a>

## FContentBrowserItem::CanMove

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 606 · function

```
bool FContentBrowserItem::CanMove(const FName InDestPath,FText * OutErrorMsg) const
```

AST · строки 606–609

```
608 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, CanMoveItem), InDestPath, OutErrorMsg)
```

<a id="sym-1019831"></a>

## FContentBrowserItem::Move

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 611 · function

```
bool FContentBrowserItem::Move(const FName InDestPath) const
```

AST · строки 611–614

```
613 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, MoveItem), InDestPath)
```

<a id="sym-1019832"></a>

## FContentBrowserItem::AppendItemReference

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 616 · function

```
bool FContentBrowserItem::AppendItemReference(FString & InOutStr) const
```

AST · строки 616–619

```
618 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, AppendItemReference), InOutStr)
```

<a id="sym-1019833"></a>

## FContentBrowserItem::AppendItemObjectPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 621 · function

```
bool FContentBrowserItem::AppendItemObjectPath(FString & InOutStr) const
```

AST · строки 621–624

```
623 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, AppendItemObjectPath), InOutStr)
```

<a id="sym-1019834"></a>

## FContentBrowserItem::AppendItemPackageName

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 626 · function

```
bool FContentBrowserItem::AppendItemPackageName(FString & InOutStr) const
```

AST · строки 626–629

```
628 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, AppendItemPackageName), InOutStr)
```

<a id="sym-1019835"></a>

## FContentBrowserItem::UpdateThumbnail

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 631 · function

```
bool FContentBrowserItem::UpdateThumbnail(FAssetThumbnail & InThumbnail) const
```

AST · строки 631–634

```
633 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, UpdateThumbnail), InThumbnail)
```

<a id="sym-1019836"></a>

## FContentBrowserItem::TryGetCollectionId

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 636 · function

```
bool FContentBrowserItem::TryGetCollectionId(FSoftObjectPath & OutCollectionId) const
```

AST · строки 636–639

```
638 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, TryGetCollectionId), OutCollectionId)
```

<a id="sym-1019837"></a>

## FContentBrowserItem::Legacy_TryGetPackagePath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 641 · function

```
bool FContentBrowserItem::Legacy_TryGetPackagePath(FName & OutPackagePath) const
```

AST · строки 641–644

```
643 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, Legacy_TryGetPackagePath), OutPackagePath)
```

<a id="sym-1019838"></a>

## FContentBrowserItem::Legacy_TryGetAssetData

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 646 · function

```
bool FContentBrowserItem::Legacy_TryGetAssetData(FAssetData & OutAssetData) const
```

AST · строки 646–649

```
648 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, Legacy_TryGetAssetData), OutAssetData)
```

<a id="sym-1019839"></a>

## FContentBrowserItem::GetItemAliasedPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 651 · function

```
bool FContentBrowserItem::GetItemAliasedPath(FSoftObjectPath & OutObjectPath) const
```

AST · строки 651–654

```
653 Возвращает FContentBrowserItemHelper::CallDataSourceImpl<UContentBrowserDataSource>(*this, UE_PROJECTION_MEMBER(UContentBrowserDataSource, GetItemAliasedPath), OutObjectPath)
```

<a id="sym-1019840"></a>

## FContentBrowserItem::GetItemPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 656 · function

```
FContentBrowserItemPath FContentBrowserItem::GetItemPath() const
```

AST · строки 656–677

```
658 Объявляет — const FName VirtualPath = GetVirtualPath();
659 Объявляет — const FName InternalPath = GetInternalPath();
661 Если (VirtualPath.IsNone() && InternalPath.IsNone())
663   Возвращает FContentBrowserItemPath()
666 Если (InternalPath.IsNone())
668   Возвращает FContentBrowserItemPath(VirtualPath, EContentBrowserPathType::Virtual)
671 Если (VirtualPath.IsNone())
673   Возвращает FContentBrowserItemPath(InternalPath, EContentBrowserPathType::Internal)
676 Возвращает FContentBrowserItemPath(VirtualPath, InternalPath)
```

<a id="sym-1019841"></a>

## UContentBrowserItemLibrary::IsFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 680 · function

```
bool UContentBrowserItemLibrary::IsFolder(const FContentBrowserItem & Item)
```

Возвращает результат Item.IsFolder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает Item.IsFolder()
```

<a id="sym-1019842"></a>

## UContentBrowserItemLibrary::IsFile

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 685 · function

```
bool UContentBrowserItemLibrary::IsFile(const FContentBrowserItem & Item)
```

Возвращает результат Item.IsFile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает Item.IsFile()
```

<a id="sym-1019843"></a>

## UContentBrowserItemLibrary::GetVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 690 · function

```
FName UContentBrowserItemLibrary::GetVirtualPath(const FContentBrowserItem & Item)
```

Возвращает результат Item.GetVirtualPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает Item.GetVirtualPath()
```

<a id="sym-1019844"></a>

## UContentBrowserItemLibrary::GetDisplayName

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 695 · function

```
FText UContentBrowserItemLibrary::GetDisplayName(const FContentBrowserItem & Item)
```

Возвращает результат Item.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает Item.GetDisplayName()
```

<a id="sym-1019845"></a>

## FContentBrowserItemTemporaryContext::IsValid

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 701 · function

```
bool FContentBrowserItemTemporaryContext::IsValid() const
```

AST · строки 701–704

```
703 Возвращает ItemDataContextArray.Num() > 0
```

<a id="sym-1019846"></a>

## FContentBrowserItemTemporaryContext::AppendContext

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 706 · function

```
void FContentBrowserItemTemporaryContext::AppendContext(FContentBrowserItemDataTemporaryContext && InContext)
```

AST · строки 706–711

```
708 Вызывает checkf(InContext.IsValid(), TEXT("FContentBrowserItemTemporaryContext should only be used with valid contexts!"))
709 Вызывает Item.Append(InContext.GetItemData())
710 Вызывает ItemDataContextArray.Emplace(MoveTemp(InContext))
```

<a id="sym-1019847"></a>

## FContentBrowserItemTemporaryContext::GetItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 713 · function

```
const FContentBrowserItem & FContentBrowserItemTemporaryContext::GetItem() const
```

Границы Ctags · строки 713–716

```
715 Возвращает Item
```

<a id="sym-1019848"></a>

## FContentBrowserItemTemporaryContext::ValidateItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 718 · function

```
bool FContentBrowserItemTemporaryContext::ValidateItem(const FString & InProposedName,FText * OutErrorMsg) const
```

AST · строки 718–729

```
720 Перебор — for (const FContentBrowserItemDataTemporaryContext& Context : ItemDataContextArray)
722   Если (!Context.ValidateItem(InProposedName, OutErrorMsg))
724     Возвращает false
728 Возвращает IsValid()
```

<a id="sym-1019849"></a>

## FContentBrowserItemTemporaryContext::FinalizeItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 731 · function

```
FContentBrowserItem FContentBrowserItemTemporaryContext::FinalizeItem(const FString & InProposedName,FText * OutErrorMsg) const
```

AST · строки 731–745

```
733 Объявляет — FContentBrowserItem NewItem;
735 Перебор — for (const FContentBrowserItemDataTemporaryContext& Context : ItemDataContextArray)
737   Объявляет — FContentBrowserItemData NewItemData = Context.FinalizeItem(InProposedName, OutErrorMsg);
738   Если (NewItemData.IsValid())
740     Вызывает NewItem.Append(MoveTemp(NewItemData))
744 Возвращает NewItem
```

<a id="sym-1019850"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 748 · function

```
FContentBrowserItemKey::FContentBrowserItemKey(const FContentBrowserItem & InItem)
```

AST · строки 748–754

```
750 Если (const FContentBrowserItemData* PrimaryItemData = InItem.GetPrimaryInternalItem())
752   Вызывает Initialize(*PrimaryItemData)
```

<a id="sym-1019851"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 756 · function

```
FContentBrowserItemKey::FContentBrowserItemKey(const FContentBrowserItemData & InItemData)
```

Передаёт управление Initialize с аргументами InItemData. Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает Initialize(InItemData)
```

<a id="sym-1019852"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 761 · function

```
FContentBrowserItemKey::FContentBrowserItemKey(EContentBrowserItemFlags InItemType,FName InPath,const UContentBrowserDataSource * InDataSource)
```

AST · строки 761–768

```
762 Инициализирует — : FContentBrowserItemDataKey(InItemType, InPath)
764 Если (ItemType == EContentBrowserItemFlags::Type_File)
766   Записывает в DataSource значение InDataSource
```

<a id="sym-1019853"></a>

## FContentBrowserItemKey::Initialize

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 770 · function

```
void FContentBrowserItemKey::Initialize(const FContentBrowserItemData & InItemData)
```

AST · строки 770–778

```
772 Записывает в ItemType значение InItemData.GetItemType()
773 Записывает в VirtualPath значение InItemData.GetVirtualPath()
774 Если (ItemType == EContentBrowserItemFlags::Type_File)
776   Записывает в DataSource значение InItemData.GetOwnerDataSource()
```

<a id="sym-1019854"></a>

## FContentBrowserItemUpdate::FContentBrowserItemUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 781 · function

```
FContentBrowserItemUpdate::FContentBrowserItemUpdate(const FContentBrowserItemDataUpdate & InItemDataUpdate)
```

AST · строки 781–789

```
782 Инициализирует — : UpdateType(InItemDataUpdate.GetUpdateType()) , PreviousVirtualPath(InItemDataUpdate.GetPreviousVirtualPath())
785 Если (InItemDataUpdate.GetItemData().IsValid())
787   Записывает в ItemData значение FContentBrowserItem(InItemDataUpdate.GetItemData())
```

<a id="sym-1019855"></a>

## FContentBrowserItemUpdate::GetUpdateType

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 791 · function

```
EContentBrowserItemUpdateType FContentBrowserItemUpdate::GetUpdateType() const
```

AST · строки 791–794

```
793 Возвращает UpdateType
```

<a id="sym-1019856"></a>

## FContentBrowserItemUpdate::GetItemData

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 796 · function

```
const FContentBrowserItem & FContentBrowserItemUpdate::GetItemData() const
```

Границы Ctags · строки 796–799

```
798 Возвращает ItemData
```

<a id="sym-1019857"></a>

## FContentBrowserItemUpdate::GetPreviousVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItem.cpp, строка 801 · function

```
FName FContentBrowserItemUpdate::GetPreviousVirtualPath() const
```

AST · строки 801–804

```
803 Возвращает PreviousVirtualPath
```

<a id="sym-1019858"></a>

## FContentBrowserItemData::FContentBrowserItemData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 12 · function

```
FContentBrowserItemData::FContentBrowserItemData(UContentBrowserDataSource * InOwnerDataSource,EContentBrowserItemFlags InItemFlags,FName InVirtualPath,FName InItemName,FText InDisplayNameOverride,TSharedPtr<const IContentBrowserItemDataPayload> InPayload,FName InInternalPath)
```

AST · строки 12–33

```
20 Инициализирует — : OwnerDataSource(InOwnerDataSource) , ItemFlags(InItemFlags) , VirtualPath(InVirtualPath) , ItemName(InItemName) , InternalPath(InInternalPath) , CachedDisplayName(MoveTemp(InDisplayNameOverride)) , Payload(MoveTemp(InPayload))
28 Вызывает checkf(IsFolder() != IsFile(), TEXT("Items must be either a folder or a file!"))
29 Если (CachedDisplayName.IsEmpty())
31   Записывает в CachedDisplayName значение FText::AsCultureInvariant(ItemName.ToString())
```

<a id="sym-1019859"></a>

## FContentBrowserItemData::operator ==

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 35 · function

```
bool FContentBrowserItemData::operator ==(const FContentBrowserItemData & InOther) const
```

AST · строки 35–41

```
38 Возвращает OwnerDataSource == InOther.OwnerDataSource && GetItemType() == InOther.GetItemType() && VirtualPath == InOther.VirtualPath
```

<a id="sym-1019860"></a>

## FContentBrowserItemData::operator !=

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 43 · function

```
bool FContentBrowserItemData::operator !=(const FContentBrowserItemData & InOther) const
```

AST · строки 43–46

```
45 Возвращает !(*this == InOther)
```

<a id="sym-1019861"></a>

## FContentBrowserItemData::IsValid

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 48 · function

```
bool FContentBrowserItemData::IsValid() const
```

AST · строки 48–51

```
50 Возвращает GetItemType() != EContentBrowserItemFlags::None
```

<a id="sym-1019862"></a>

## FContentBrowserItemData::IsFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 53 · function

```
bool FContentBrowserItemData::IsFolder() const
```

Возвращает результат EnumHasAnyFlags с аргументами ItemFlags, EContentBrowserItemFlags::Type_Folder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает EnumHasAnyFlags(ItemFlags, EContentBrowserItemFlags::Type_Folder)
```

<a id="sym-1019863"></a>

## FContentBrowserItemData::IsFile

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 58 · function

```
bool FContentBrowserItemData::IsFile() const
```

Возвращает результат EnumHasAnyFlags с аргументами ItemFlags, EContentBrowserItemFlags::Type_File. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает EnumHasAnyFlags(ItemFlags, EContentBrowserItemFlags::Type_File)
```

<a id="sym-1019864"></a>

## FContentBrowserItemData::IsPlugin

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 63 · function

```
bool FContentBrowserItemData::IsPlugin() const
```

Возвращает результат EnumHasAnyFlags с аргументами ItemFlags, EContentBrowserItemFlags::Category_Plugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает EnumHasAnyFlags(ItemFlags, EContentBrowserItemFlags::Category_Plugin)
```

<a id="sym-1019865"></a>

## FContentBrowserItemData::IsSupported

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 68 · function

```
bool FContentBrowserItemData::IsSupported() const
```

AST · строки 68–71

```
70 Возвращает !EnumHasAnyFlags(ItemFlags, EContentBrowserItemFlags::Misc_Unsupported)
```

<a id="sym-1019866"></a>

## FContentBrowserItemData::IsTemporary

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 73 · function

```
bool FContentBrowserItemData::IsTemporary() const
```

Возвращает результат EnumHasAnyFlags с аргументами ItemFlags, EContentBrowserItemFlags::Temporary_MASK. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает EnumHasAnyFlags(ItemFlags, EContentBrowserItemFlags::Temporary_MASK)
```

<a id="sym-1019867"></a>

## FContentBrowserItemData::IsDisplayOnlyFolder

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 78 · function

```
bool FContentBrowserItemData::IsDisplayOnlyFolder() const
```

AST · строки 78–81

```
80 Возвращает GetItemCategory() == EContentBrowserItemFlags::None
```

<a id="sym-1019868"></a>

## FContentBrowserItemData::GetOwnerDataSource

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 83 · function

```
UContentBrowserDataSource * FContentBrowserItemData::GetOwnerDataSource() const
```

Возвращает результат OwnerDataSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает OwnerDataSource.Get()
```

<a id="sym-1019869"></a>

## FContentBrowserItemData::GetItemFlags

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 88 · function

```
EContentBrowserItemFlags FContentBrowserItemData::GetItemFlags() const
```

AST · строки 88–91

```
90 Возвращает ItemFlags
```

<a id="sym-1019870"></a>

## FContentBrowserItemData::GetItemType

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 93 · function

```
EContentBrowserItemFlags FContentBrowserItemData::GetItemType() const
```

AST · строки 93–96

```
95 Возвращает ItemFlags & EContentBrowserItemFlags::Type_MASK
```

<a id="sym-1019871"></a>

## FContentBrowserItemData::GetItemCategory

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 98 · function

```
EContentBrowserItemFlags FContentBrowserItemData::GetItemCategory() const
```

AST · строки 98–101

```
100 Возвращает ItemFlags & EContentBrowserItemFlags::Category_MASK
```

<a id="sym-1019872"></a>

## FContentBrowserItemData::GetItemTemporaryReason

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 103 · function

```
EContentBrowserItemFlags FContentBrowserItemData::GetItemTemporaryReason() const
```

AST · строки 103–106

```
105 Возвращает ItemFlags & EContentBrowserItemFlags::Temporary_MASK
```

<a id="sym-1019873"></a>

## FContentBrowserItemData::GetVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 108 · function

```
FName FContentBrowserItemData::GetVirtualPath() const
```

AST · строки 108–111

```
110 Возвращает VirtualPath
```

<a id="sym-1019874"></a>

## FContentBrowserItemData::GetInvariantPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 113 · function

```
FName FContentBrowserItemData::GetInvariantPath() const
```

AST · строки 113–131

```
115 Объявляет — FName Internal = GetInternalPath();
116 Если (!Internal.IsNone())
118   Возвращает Internal
120 Иначе
120   Если (!VirtualPath.IsNone())
122     Если (UContentBrowserDataSource* DataSource = OwnerDataSource.Get())
124       Объявляет — FName ConvertedPath;
125       Вызывает DataSource->TryConvertVirtualPath(VirtualPath, ConvertedPath)
126       Возвращает ConvertedPath
130 Возвращает VirtualPath
```

<a id="sym-1019875"></a>

## FContentBrowserItemData::GetInternalPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 133 · function

```
FName FContentBrowserItemData::GetInternalPath() const
```

AST · строки 133–136

```
135 Возвращает InternalPath
```

<a id="sym-1019876"></a>

## FContentBrowserItemData::GetItemName

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 138 · function

```
FName FContentBrowserItemData::GetItemName() const
```

AST · строки 138–141

```
140 Возвращает ItemName
```

<a id="sym-1019877"></a>

## FContentBrowserItemData::GetDisplayName

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 143 · function

```
FText FContentBrowserItemData::GetDisplayName() const
```

AST · строки 143–146

```
145 Возвращает CachedDisplayName
```

<a id="sym-1019878"></a>

## FContentBrowserItemData::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 148 · function

```
bool FContentBrowserItemData::GetItemAssetAccessSpecifier(EAssetAccessSpecifier & OutAssetAccessSpecifier) const
```

AST · строки 148–156

```
150 Если (UContentBrowserDataSource* ItemDataSource = GetOwnerDataSource())
152   Возвращает ItemDataSource->GetItemAssetAccessSpecifier(*this, OutAssetAccessSpecifier)
155 Возвращает false
```

<a id="sym-1019879"></a>

## FContentBrowserItemData::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 158 · function

```
bool FContentBrowserItemData::CanModifyItemAssetAccessSpecifier() const
```

AST · строки 158–166

```
160 Если (UContentBrowserDataSource* ItemDataSource = GetOwnerDataSource())
162   Возвращает ItemDataSource->CanModifyItemAssetAccessSpecifier(*this)
165 Возвращает false
```

<a id="sym-1019880"></a>

## FContentBrowserItemData::GetPayload

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 168 · function

```
TSharedPtr<const IContentBrowserItemDataPayload> FContentBrowserItemData::GetPayload() const
```

AST · строки 168–171

```
170 Возвращает Payload
```

<a id="sym-1019881"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 174 · function

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const TCHAR * InStr)
```

AST · строки 174–178

```
175 Инициализирует — : ValueType(EContentBrowserItemDataAttributeValueType::String) , StrValue(InStr)
177 Пустое тело функции.
```

<a id="sym-1019882"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 180 · function

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const FString & InStr)
```

AST · строки 180–184

```
181 Инициализирует — : ValueType(EContentBrowserItemDataAttributeValueType::String) , StrValue(InStr)
183 Пустое тело функции.
```

<a id="sym-1019883"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 186 · function

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(FString && InStr)
```

AST · строки 186–190

```
187 Инициализирует — : ValueType(EContentBrowserItemDataAttributeValueType::String) , StrValue(MoveTemp(InStr))
189 Пустое тело функции.
```

<a id="sym-1019884"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 192 · function

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const FName InName)
```

AST · строки 192–196

```
193 Инициализирует — : ValueType(EContentBrowserItemDataAttributeValueType::Name) , NameValue(InName)
195 Пустое тело функции.
```

<a id="sym-1019885"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 198 · function

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(FText InText)
```

AST · строки 198–202

```
199 Инициализирует — : ValueType(EContentBrowserItemDataAttributeValueType::Text) , TextValue(MoveTemp(InText))
201 Пустое тело функции.
```

<a id="sym-1019886"></a>

## FContentBrowserItemDataAttributeValue::IsValid

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 204 · function

```
bool FContentBrowserItemDataAttributeValue::IsValid() const
```

Результат определяет оператор != для левого операнда ValueType и правого операнда EContentBrowserItemDataAttributeValueType::None.

AST · строки 204–207

```
206 Возвращает ValueType != EContentBrowserItemDataAttributeValueType::None
```

<a id="sym-1019887"></a>

## FContentBrowserItemDataAttributeValue::Reset

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 209 · function

```
void FContentBrowserItemDataAttributeValue::Reset()
```

AST · строки 209–228

```
211 Выбор ветви — switch (ValueType)
213   Ветка EContentBrowserItemDataAttributeValueType::String
214     Вызывает StrValue.Reset()
215     Выходит из ближайшего цикла или switch — break;
217   Ветка EContentBrowserItemDataAttributeValueType::Name
218     Записывает в NameValue значение FName()
219     Выходит из ближайшего цикла или switch — break;
221   Ветка EContentBrowserItemDataAttributeValueType::Text
222     Записывает в TextValue значение FText()
223     Выходит из ближайшего цикла или switch — break;
226 Записывает в ValueType значение EContentBrowserItemDataAttributeValueType::None
227 Вызывает MetaData.Reset()
```

<a id="sym-1019888"></a>

## FContentBrowserItemDataAttributeValue::GetValueType

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 230 · function

```
EContentBrowserItemDataAttributeValueType FContentBrowserItemDataAttributeValue::GetValueType() const
```

AST · строки 230–233

```
232 Возвращает ValueType
```

<a id="sym-1019889"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 235 · function

```
void FContentBrowserItemDataAttributeValue::SetValue(const TCHAR * InStr)
```

AST · строки 235–241

```
237 Вызывает Reset()
239 Записывает в ValueType значение EContentBrowserItemDataAttributeValueType::String
240 Записывает в StrValue значение InStr
```

<a id="sym-1019890"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 243 · function

```
void FContentBrowserItemDataAttributeValue::SetValue(const FString & InStr)
```

AST · строки 243–249

```
245 Вызывает Reset()
247 Записывает в ValueType значение EContentBrowserItemDataAttributeValueType::String
248 Записывает в StrValue значение InStr
```

<a id="sym-1019891"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 251 · function

```
void FContentBrowserItemDataAttributeValue::SetValue(FString && InStr)
```

AST · строки 251–257

```
253 Вызывает Reset()
255 Записывает в ValueType значение EContentBrowserItemDataAttributeValueType::String
256 Записывает в StrValue значение MoveTemp(InStr)
```

<a id="sym-1019892"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 259 · function

```
void FContentBrowserItemDataAttributeValue::SetValue(const FName InName)
```

AST · строки 259–265

```
261 Вызывает Reset()
263 Записывает в ValueType значение EContentBrowserItemDataAttributeValueType::Name
264 Записывает в NameValue значение InName
```

<a id="sym-1019893"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 267 · function

```
void FContentBrowserItemDataAttributeValue::SetValue(FText InText)
```

AST · строки 267–273

```
269 Вызывает Reset()
271 Записывает в ValueType значение EContentBrowserItemDataAttributeValueType::Text
272 Записывает в TextValue значение MoveTemp(InText)
```

<a id="sym-1019894"></a>

## FContentBrowserItemDataAttributeValue::GetValueStringView

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 275 · function

```
FStringView FContentBrowserItemDataAttributeValue::GetValueStringView(FStringBuilderBase & ScratchBuffer) const
```

AST · строки 275–291

```
277 Выбор ветви — switch (ValueType)
279   Ветка EContentBrowserItemDataAttributeValueType::String
280     Возвращает FStringView(StrValue)
282   Ветка EContentBrowserItemDataAttributeValueType::Name
283     Вызывает NameValue.ToString(ScratchBuffer)
284     Возвращает FStringView(ScratchBuffer)
286   Ветка EContentBrowserItemDataAttributeValueType::Text
287     Возвращает FStringView(TextValue.ToString())
290 Возвращает FStringView()
```

<a id="sym-1019895"></a>

## FContentBrowserItemDataAttributeValue::GetValueString

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 293 · function

```
const FString & FContentBrowserItemDataAttributeValue::GetValueString() const
```

Границы Ctags · строки 293–297

```
295 Вызывает check(ValueType == EContentBrowserItemDataAttributeValueType::String)
296 Возвращает StrValue
```

<a id="sym-1019896"></a>

## FContentBrowserItemDataAttributeValue::GetValueName

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 299 · function

```
FName FContentBrowserItemDataAttributeValue::GetValueName() const
```

AST · строки 299–303

```
301 Вызывает check(ValueType == EContentBrowserItemDataAttributeValueType::Name)
302 Возвращает NameValue
```

<a id="sym-1019897"></a>

## FContentBrowserItemDataAttributeValue::GetValueText

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 305 · function

```
FText FContentBrowserItemDataAttributeValue::GetValueText() const
```

AST · строки 305–309

```
307 Вызывает check(ValueType == EContentBrowserItemDataAttributeValueType::Text)
308 Возвращает TextValue
```

<a id="sym-1019898"></a>

## FContentBrowserItemDataAttributeValue::GetMetaData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 311 · function

```
const FContentBrowserItemDataAttributeMetaData & FContentBrowserItemDataAttributeValue::GetMetaData() const
```

Границы Ctags · строки 311–315

```
313 Объявляет — static const FContentBrowserItemDataAttributeMetaData EmptyMetaData = FContentBrowserItemDataAttributeMetaData();
314 Возвращает MetaData ? *MetaData : EmptyMetaData
```

<a id="sym-1019899"></a>

## FContentBrowserItemDataAttributeValue::SetMetaData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 317 · function

```
void FContentBrowserItemDataAttributeValue::SetMetaData(const FContentBrowserItemDataAttributeMetaData & InMetaData)
```

AST · строки 317–320

```
319 Записывает в MetaData значение MakeShared<FContentBrowserItemDataAttributeMetaData>(InMetaData)
```

<a id="sym-1019900"></a>

## FContentBrowserItemDataAttributeValue::SetMetaData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 322 · function

```
void FContentBrowserItemDataAttributeValue::SetMetaData(FContentBrowserItemDataAttributeMetaData && InMetaData)
```

AST · строки 322–325

```
324 Записывает в MetaData значение MakeShared<FContentBrowserItemDataAttributeMetaData>(MoveTemp(InMetaData))
```

<a id="sym-1019901"></a>

## FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 328 · function

```
FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext(FContentBrowserItemData && InItemData,FOnValidateItem InOnValidateItem,FOnFinalizeItem InOnFinalizeItem)
```

AST · строки 328–335

```
329 Инициализирует — : ItemData(MoveTemp(InItemData)) , OnValidateItem(InOnValidateItem) , OnFinalizeItem(InOnFinalizeItem)
333 Вызывает checkf(ItemData.IsTemporary(), TEXT("FContentBrowserItemDataTemporaryContext can only be used with temporary items!"))
334 Вызывает checkf(OnFinalizeItem.IsBound(), TEXT("FContentBrowserItemDataTemporaryContext must have a valid OnFinalizeItem!"))
```

<a id="sym-1019902"></a>

## FContentBrowserItemDataTemporaryContext::IsValid

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 337 · function

```
bool FContentBrowserItemDataTemporaryContext::IsValid() const
```

Возвращает результат ItemData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает ItemData.IsValid()
```

<a id="sym-1019903"></a>

## FContentBrowserItemDataTemporaryContext::GetItemData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 342 · function

```
const FContentBrowserItemData & FContentBrowserItemDataTemporaryContext::GetItemData() const
```

Границы Ctags · строки 342–345

```
344 Возвращает ItemData
```

<a id="sym-1019904"></a>

## FContentBrowserItemDataTemporaryContext::ValidateItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 347 · function

```
bool FContentBrowserItemDataTemporaryContext::ValidateItem(const FString & InProposedName,FText * OutErrorMsg) const
```

AST · строки 347–350

```
349 Возвращает !OnValidateItem.IsBound() || OnValidateItem.Execute(ItemData, InProposedName, OutErrorMsg)
```

<a id="sym-1019905"></a>

## FContentBrowserItemDataTemporaryContext::FinalizeItem

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 352 · function

```
FContentBrowserItemData FContentBrowserItemDataTemporaryContext::FinalizeItem(const FString & InProposedName,FText * OutErrorMsg) const
```

Возвращает результат OnFinalizeItem.Execute с аргументами ItemData, InProposedName, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает OnFinalizeItem.Execute(ItemData, InProposedName, OutErrorMsg)
```

<a id="sym-1019906"></a>

## FContentBrowserMinimalItemData::FContentBrowserMinimalItemData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 357 · function

```
FContentBrowserMinimalItemData::FContentBrowserMinimalItemData(const FContentBrowserItemData & InItemData)
```

AST · строки 357–361

```
358 Инициализирует — : FContentBrowserMinimalItemData(InItemData.GetItemType(), InItemData.GetVirtualPath(), InItemData.GetOwnerDataSource())
359 Пустое тело функции.
```

<a id="sym-1019907"></a>

## FContentBrowserMinimalItemData::FContentBrowserMinimalItemData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 363 · function

```
FContentBrowserMinimalItemData::FContentBrowserMinimalItemData(EContentBrowserItemFlags InItemType,FName InVirtualPath,const UContentBrowserDataSource * InSource)
```

AST · строки 363–369

```
364 Инициализирует — : ItemType(InItemType) , VirtualPath(InVirtualPath) , DataSource(InSource)
367 Пустое тело функции.
```

<a id="sym-1019908"></a>

## FContentBrowserMinimalItemData::ToString

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 371 · function

```
FString FContentBrowserMinimalItemData::ToString() const
```

AST · строки 371–378

```
373 Возвращает FString::Printf(TEXT("%s:%s:%s"), *VirtualPath.ToString(), EnumHasAllFlags(ItemType, EContentBrowserItemFlags::Type_File) ? TEXT("File") : TEXT("Folder"), DataSource ? *DataSource->GetName() : TEXT("null") )
```

<a id="sym-1019909"></a>

## FContentBrowserItemDataKey::FContentBrowserItemDataKey

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 380 · function

```
FContentBrowserItemDataKey::FContentBrowserItemDataKey(const FContentBrowserItemData & InItemData)
```

AST · строки 380–384

```
381 Инициализирует — : ItemType(InItemData.GetItemType()) , VirtualPath(InItemData.GetVirtualPath())
383 Пустое тело функции.
```

<a id="sym-1019910"></a>

## FContentBrowserItemDataKey::FContentBrowserItemDataKey

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 386 · function

```
FContentBrowserItemDataKey::FContentBrowserItemDataKey(EContentBrowserItemFlags InItemType,FName InVirtualPath)
```

AST · строки 386–391

```
387 Инициализирует — : ItemType(InItemType & EContentBrowserItemFlags::Type_MASK) , VirtualPath(InVirtualPath)
390 Вызывает checkf(EnumHasAnyFlags(ItemType, EContentBrowserItemFlags::Type_Folder) != EnumHasAnyFlags(ItemType, EContentBrowserItemFlags::Type_File), TEXT("Items must be either a folder or a file!"))
```

<a id="sym-1019911"></a>

## FContentBrowserItemDataUpdate::MakeItemAddedUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 394 · function

```
FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemAddedUpdate(FContentBrowserItemData InItemData)
```

AST · строки 394–400

```
396 Объявляет — FContentBrowserItemDataUpdate ItemUpdate;
397 Записывает в ItemUpdate.UpdateType значение EContentBrowserItemUpdateType::Added
398 Записывает в ItemUpdate.ItemData значение MoveTemp(InItemData)
399 Возвращает ItemUpdate
```

<a id="sym-1019912"></a>

## FContentBrowserItemDataUpdate::MakeItemModifiedUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 402 · function

```
FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(FContentBrowserItemData InItemData)
```

AST · строки 402–408

```
404 Объявляет — FContentBrowserItemDataUpdate ItemUpdate;
405 Записывает в ItemUpdate.UpdateType значение EContentBrowserItemUpdateType::Modified
406 Записывает в ItemUpdate.ItemData значение MoveTemp(InItemData)
407 Возвращает ItemUpdate
```

<a id="sym-1019913"></a>

## FContentBrowserItemDataUpdate::MakeItemMovedUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 410 · function

```
FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemMovedUpdate(FContentBrowserItemData InItemData,FName InPreviousVirtualPath)
```

AST · строки 410–417

```
412 Объявляет — FContentBrowserItemDataUpdate ItemUpdate;
413 Записывает в ItemUpdate.UpdateType значение EContentBrowserItemUpdateType::Moved
414 Записывает в ItemUpdate.ItemData значение MoveTemp(InItemData)
415 Записывает в ItemUpdate.PreviousVirtualPath значение InPreviousVirtualPath
416 Возвращает ItemUpdate
```

<a id="sym-1019914"></a>

## FContentBrowserItemDataUpdate::MakeItemRemovedUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 419 · function

```
FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(FContentBrowserItemData InItemData)
```

AST · строки 419–425

```
421 Объявляет — FContentBrowserItemDataUpdate ItemUpdate;
422 Записывает в ItemUpdate.UpdateType значение EContentBrowserItemUpdateType::Removed
423 Записывает в ItemUpdate.ItemData значение MoveTemp(InItemData)
424 Возвращает ItemUpdate
```

<a id="sym-1019915"></a>

## FContentBrowserItemDataUpdate::MakeItemUnmountedUpdate

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 427 · function

```
FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemUnmountedUpdate(FContentBrowserItemData InItemData)
```

AST · строки 427–433

```
429 Объявляет — FContentBrowserItemDataUpdate ItemUpdate;
430 Записывает в ItemUpdate.UpdateType значение EContentBrowserItemUpdateType::Unmounted
431 Записывает в ItemUpdate.ItemData значение MoveTemp(InItemData)
432 Возвращает ItemUpdate
```

<a id="sym-1019916"></a>

## FContentBrowserItemDataUpdate::GetUpdateType

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 435 · function

```
EContentBrowserItemUpdateType FContentBrowserItemDataUpdate::GetUpdateType() const
```

AST · строки 435–438

```
437 Возвращает UpdateType
```

<a id="sym-1019917"></a>

## FContentBrowserItemDataUpdate::GetItemData

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 440 · function

```
const FContentBrowserItemData & FContentBrowserItemDataUpdate::GetItemData() const
```

Границы Ctags · строки 440–443

```
442 Возвращает ItemData
```

<a id="sym-1019918"></a>

## FContentBrowserItemDataUpdate::GetPreviousVirtualPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemData.cpp, строка 445 · function

```
FName FContentBrowserItemDataUpdate::GetPreviousVirtualPath() const
```

AST · строки 445–448

```
447 Возвращает PreviousVirtualPath
```

<a id="sym-1019919"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 10 · function

```
FContentBrowserItemPath::FContentBrowserItemPath()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1019920"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 14 · function

```
FContentBrowserItemPath::FContentBrowserItemPath(const FStringView InPath,const EContentBrowserPathType InPathType)
```

Передаёт управление SetPathFromString с аргументами InPath, InPathType. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает SetPathFromString(InPath, InPathType)
```

<a id="sym-1019921"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 19 · function

```
FContentBrowserItemPath::FContentBrowserItemPath(const TCHAR * InPath,const EContentBrowserPathType InPathType)
```

AST · строки 19–22

```
21 Вызывает SetPathFromString(FStringView(InPath), InPathType)
```

<a id="sym-1019922"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 24 · function

```
FContentBrowserItemPath::FContentBrowserItemPath(const FName InPath,const EContentBrowserPathType InPathType)
```

Передаёт управление SetPathFromName с аргументами InPath, InPathType. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает SetPathFromName(InPath, InPathType)
```

<a id="sym-1019923"></a>

## FContentBrowserItemPath::GetVirtualPathName

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 29 · function

```
FName FContentBrowserItemPath::GetVirtualPathName() const
```

AST · строки 29–32

```
31 Возвращает VirtualPath
```

<a id="sym-1019924"></a>

## FContentBrowserItemPath::GetInternalPathName

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 34 · function

```
FName FContentBrowserItemPath::GetInternalPathName() const
```

AST · строки 34–38

```
36 Вызывает check(!InternalPath.IsNone())
37 Возвращает InternalPath
```

<a id="sym-1019925"></a>

## FContentBrowserItemPath::GetVirtualPathString

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 40 · function

```
FString FContentBrowserItemPath::GetVirtualPathString() const
```

Возвращает результат VirtualPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает VirtualPath.ToString()
```

<a id="sym-1019926"></a>

## FContentBrowserItemPath::GetInternalPathString

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 45 · function

```
FString FContentBrowserItemPath::GetInternalPathString() const
```

AST · строки 45–49

```
47 Вызывает check(!InternalPath.IsNone())
48 Возвращает InternalPath.ToString()
```

<a id="sym-1019927"></a>

## FContentBrowserItemPath::HasInternalPath

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 51 · function

```
bool FContentBrowserItemPath::HasInternalPath() const
```

AST · строки 51–54

```
53 Возвращает !InternalPath.IsNone()
```

<a id="sym-1019928"></a>

## FContentBrowserItemPath::SetPathFromString

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 56 · function

```
void FContentBrowserItemPath::SetPathFromString(const FStringView InPath,const EContentBrowserPathType InPathType)
```

AST · строки 56–59

```
58 Вызывает SetPathFromName(FName(InPath), InPathType)
```

<a id="sym-1019929"></a>

## FContentBrowserItemPath::SetPathFromName

Source/Editor/ContentBrowserData/Private/ContentBrowserItemPath.cpp, строка 61 · function

```
void FContentBrowserItemPath::SetPathFromName(const FName InPath,const EContentBrowserPathType InPathType)
```

AST · строки 61–82

```
63 Если (InPathType == EContentBrowserPathType::Virtual)
65   Записывает в VirtualPath значение InPath
66   Объявляет — const EContentBrowserPathType AssetPathType = IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(InPath, InternalPath);
67   Если (AssetPathType != EContentBrowserPathType::Internal)
69     Записывает в InternalPath значение NAME_None
72 Иначе
72   Если (InPathType == EContentBrowserPathType::Internal)
74     Записывает в InternalPath значение InPath
75     Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(InPath, VirtualPath)
77   Иначе
79     Записывает в InternalPath значение NAME_None
80     Записывает в VirtualPath значение NAME_None
```

<a id="sym-1019930"></a>

## FContentBrowserVirtualFolderItemDataPayload::FContentBrowserVirtualFolderItemDataPayload

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualFolderDataPayload.h, строка 10 · function

```
FContentBrowserVirtualFolderItemDataPayload::FContentBrowserVirtualFolderItemDataPayload(bool InIsCustomVirtual)
```

AST · строки 10–13

```
11 Инициализирует — : bIsCustomVirtualFolder(InIsCustomVirtual)
12 Пустое тело функции.
```

<a id="sym-1019931"></a>

## FContentBrowserVirtualPathTree::Reset

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 18 · function

```
void FContentBrowserVirtualPathTree::Reset()
```

AST · строки 18–23

```
20 Вызывает VirtualToInternalMounts.Reset()
21 Вызывает ParentPathToChildPaths.Reset()
22 Вызывает ChildPathToParentPath.Reset()
```

<a id="sym-1019932"></a>

## FContentBrowserVirtualPathTree::GetMountPointFromPath

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 25 · function

```
FStringView FContentBrowserVirtualPathTree::GetMountPointFromPath(const FStringView InPath,bool & bOutHadClassesPrefix)
```

Возвращает результат FPathViews::GetMountPointNameFromPath с аргументами InPath, &bOutHadClassesPrefix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FPathViews::GetMountPointNameFromPath(InPath, &bOutHadClassesPrefix)
```

<a id="sym-1019933"></a>

## FContentBrowserVirtualPathTree::CachePath

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 30 · function

```
bool FContentBrowserVirtualPathTree::CachePath(FName Path,FName InternalPath,TFunctionRef<void (FName)> OnPathAdded)
```

AST · строки 30–127

```
32 Если (Path.IsNone())
34   Возвращает false
37 Если (ParentPathToChildPaths.Contains(Path))
40   Возвращает false
43 Объявляет — FString PathStr = Path.ToString();
44 Вызывает check(PathStr.Len() >= 2)
45 Вызывает check(PathStr[0] == '/')
48 Если (PathStr[PathStr.Len() - 1] == '/')
50   Вызывает PathStr.RemoveAt(PathStr.Len() - 1, EAllowShrinking::No)
51   Записывает в Path значение *PathStr
53   Если (ParentPathToChildPaths.Contains(Path))
56     Возвращает false
60 Объявляет — FName LastPath;
64 Объявляет — static const FName PathRoot = "/";
66 Если (!ParentPathToChildPaths.Contains(PathRoot))
68   Вызывает ParentPathToChildPaths.Add(PathRoot)
71 Записывает в LastPath значение PathRoot
76 Объявляет — TCHAR* PathCharPtr = &PathStr[1];
77 Цикл — for (;;)
79   Объявляет — const TCHAR PathChar = *PathCharPtr;
80   Если (PathChar == '/' || PathChar == 0)
83     Записывает в (*PathCharPtr) значение 0
84     Объявляет — const FName CurrentPath = *PathStr;
85     Записывает в (*PathCharPtr) значение PathChar
87     Вызывает check(!CurrentPath.IsNone())
88     Вызывает check(*(PathCharPtr-1) != '/')
90     Объявляет — bool bAddedPath = false;
91     Если (!ParentPathToChildPaths.Contains(CurrentPath))
93       Вызывает ParentPathToChildPaths.Add(CurrentPath)
94       Записывает в bAddedPath значение true
97     Если (!LastPath.IsNone())
100       Объявляет — TSet<FName>& ChildPaths = ParentPathToChildPaths.FindChecked(LastPath);
101       Вызывает ChildPaths.Add(CurrentPath)
104       Вызывает ChildPathToParentPath.Add(CurrentPath, LastPath)
107     Если (bAddedPath)
109       Вызывает OnPathAdded(CurrentPath)
112     Записывает в LastPath значение CurrentPath
115   Если (PathChar == 0)
118     Выходит из ближайшего цикла или switch — break;
121   Операция — ++PathCharPtr
124 Вызывает VirtualToInternalMounts.Add(Path, InternalPath)
126 Возвращает true
```

<a id="sym-1019934"></a>

## FContentBrowserVirtualPathTree::RemovePath

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 129 · function

```
bool FContentBrowserVirtualPathTree::RemovePath(FName Path,TFunctionRef<void (FName)> OnPathRemoved)
```

AST · строки 129–193

```
131 Если (Path.IsNone())
133   Возвращает false
136 Если (!ParentPathToChildPaths.Contains(Path))
140   Объявляет — FString PathStr = Path.ToString();
141   Если (PathStr[PathStr.Len() - 1] == '/')
143     Вызывает PathStr.RemoveAt(PathStr.Len() - 1, EAllowShrinking::No)
144     Записывает в Path значение *PathStr
146     Если (!ParentPathToChildPaths.Contains(Path))
149       Возвращает false
152   Иначе
155     Возвращает false
160 Объявляет — TSet<FName> SubPathsToRemove;
161 Вызывает GetSubPaths(Path, SubPathsToRemove, /*bRecurse=*/true)
164 Вызывает SubPathsToRemove.Sort([](FName SubPathOne, FName SubPathTwo) { return SubPathOne.Compare(SubPathTwo) > 0; })
170 Перебор — for (const FName& SubPathToRemove : SubPathsToRemove)
172   Вызывает ParentPathToChildPaths.Remove(SubPathToRemove)
173   Вызывает ChildPathToParentPath.Remove(SubPathToRemove)
174   Вызывает OnPathRemoved(SubPathToRemove)
179 Объявляет — const FName* ParentPathPtr = ChildPathToParentPath.Find(Path);
180 Если (ParentPathPtr)
182   Объявляет — TSet<FName>& ChildPaths = ParentPathToChildPaths.FindChecked(*ParentPathPtr);
183   Вызывает ChildPaths.Remove(Path)
187 Вызывает VirtualToInternalMounts.Remove(Path)
188 Вызывает ParentPathToChildPaths.Remove(Path)
189 Вызывает ChildPathToParentPath.Remove(Path)
190 Вызывает OnPathRemoved(Path)
192 Возвращает true
```

<a id="sym-1019935"></a>

## FContentBrowserVirtualPathTree::RemovePath::__anonf02aa3610102

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 165 · function

```
FContentBrowserVirtualPathTree::RemovePath::__anonf02aa3610102(FName SubPathOne, FName SubPathTwo)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Возвращает SubPathOne.Compare(SubPathTwo) > 0
```

<a id="sym-1019936"></a>

## FContentBrowserVirtualPathTree::PathExists

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 195 · function

```
bool FContentBrowserVirtualPathTree::PathExists(FName Path,bool & bIsFullyVirtual) const
```

AST · строки 195–221

```
197 Если (Path.IsNone())
199   Записывает в bIsFullyVirtual значение false
200   Возвращает false
203 Объявляет — const TSet<FName>* ChildPathsPtr = ParentPathToChildPaths.Find(Path);
204 Если (!ChildPathsPtr)
208   Объявляет — FString PathStr = Path.ToString();
209   Если (PathStr[PathStr.Len() - 1] == '/')
211     Вызывает PathStr.RemoveAt(PathStr.Len() - 1, EAllowShrinking::No)
212     Записывает в Path значение *PathStr
214     Записывает в ChildPathsPtr значение ParentPathToChildPaths.Find(Path)
218 Записывает в bIsFullyVirtual значение ChildPathsPtr && ChildPathsPtr->Num() > 0
220 Возвращает ChildPathsPtr != nullptr
```

<a id="sym-1019937"></a>

## FContentBrowserVirtualPathTree::GetAllPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 223 · function

```
bool FContentBrowserVirtualPathTree::GetAllPaths(TSet<FName> & OutPaths) const
```

AST · строки 223–232

```
225 Вызывает OutPaths.Reset()
226 Вызывает EnumerateAllPaths([&OutPaths](FName Path) { OutPaths.Emplace(Path); return true; })
231 Возвращает OutPaths.Num() > 0
```

<a id="sym-1019938"></a>

## FContentBrowserVirtualPathTree::GetAllPaths::__anonf02aa3610202

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 227 · function

```
FContentBrowserVirtualPathTree::GetAllPaths::__anonf02aa3610202(FName Path)
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [&OutPaths]
228 Вызывает OutPaths.Emplace(Path)
229 Возвращает true
```

<a id="sym-1019939"></a>

## FContentBrowserVirtualPathTree::EnumerateAllPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 234 · function

```
void FContentBrowserVirtualPathTree::EnumerateAllPaths(TFunctionRef<bool (FName)> Callback) const
```

AST · строки 234–243

```
236 Перебор — for (const auto& PathPair : ParentPathToChildPaths)
238   Если (!Callback(PathPair.Key))
240     Завершает вызов без значения
```

<a id="sym-1019940"></a>

## FContentBrowserVirtualPathTree::GetSubPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 245 · function

```
bool FContentBrowserVirtualPathTree::GetSubPaths(FName BasePath,TSet<FName> & OutPaths,bool bRecurse) const
```

AST · строки 245–253

```
247 Объявляет — const int32 OutPathsOriginalNum = OutPaths.Num();
248 Возвращает EnumerateSubPaths(BasePath, [&OutPaths](FName Path, FName InternalPath) { OutPaths.Emplace(Path); return true; }, bRecurse) && OutPaths.Num() > OutPathsOriginalNum
```

<a id="sym-1019941"></a>

## FContentBrowserVirtualPathTree::GetSubPaths::__anonf02aa3610302

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 249 · function

```
FContentBrowserVirtualPathTree::GetSubPaths::__anonf02aa3610302(FName Path, FName InternalPath)
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [&OutPaths]
250 Вызывает OutPaths.Emplace(Path)
251 Возвращает true
```

<a id="sym-1019942"></a>

## FContentBrowserVirtualPathTree::EnumerateSubPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 255 · function

```
bool FContentBrowserVirtualPathTree::EnumerateSubPaths(FName BasePath,TFunctionRef<bool (FName,FName)> Callback,bool bRecurse) const
```

AST · строки 255–302

```
257 Если (BasePath.IsNone())
259   Возвращает false
262 Объявляет — const TSet<FName>* ChildPathsPtr = ParentPathToChildPaths.Find(BasePath);
263 Если (!ChildPathsPtr)
267   Объявляет — FString BasePathStr = BasePath.ToString();
268   Если (BasePathStr[BasePathStr.Len() - 1] == '/')
270     Вызывает BasePathStr.RemoveAt(BasePathStr.Len() - 1, EAllowShrinking::No)
271     Записывает в BasePath значение *BasePathStr
273     Записывает в ChildPathsPtr значение ParentPathToChildPaths.Find(BasePath)
274     Если (!ChildPathsPtr)
276       Возвращает false
279   Иначе
281     Возвращает false
285 Перебор — for (const FName& ChildPath : *ChildPathsPtr)
287   Вызывает check(ParentPathToChildPaths.Contains(ChildPath))
289   Объявляет — const FName* InternalPath = VirtualToInternalMounts.Find(ChildPath);
290   Если (!Callback(ChildPath, InternalPath ? *InternalPath : NAME_None))
292     Возвращает true
295   Если (bRecurse)
297     Вызывает EnumerateSubPaths(ChildPath, Callback, /*bRecurse=*/true)
301 Возвращает true
```

<a id="sym-1019943"></a>

## FContentBrowserVirtualPathTree::GetParentPath

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 304 · function

```
FName FContentBrowserVirtualPathTree::GetParentPath(FName Path) const
```

AST · строки 304–317

```
306 Если (Path.IsNone())
308   Возвращает NAME_None
311 Если (const FName* ParentPathPtr = ChildPathToParentPath.Find(Path))
313   Возвращает *ParentPathPtr
316 Возвращает NAME_None
```

<a id="sym-1019944"></a>

## FContentBrowserVirtualPathTree::NumPaths

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 319 · function

```
int32 FContentBrowserVirtualPathTree::NumPaths() const
```

Возвращает результат ParentPathToChildPaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает ParentPathToChildPaths.Num()
```

<a id="sym-1019945"></a>

## FContentBrowserVirtualPathTree::IsShowAllFolderEnabled

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 324 · function

```
bool FContentBrowserVirtualPathTree::IsShowAllFolderEnabled() const
```

AST · строки 324–327

```
326 Возвращает GetDefault<UContentBrowserSettings>()->bShowAllFolder
```

<a id="sym-1019946"></a>

## FContentBrowserVirtualPathTree::GetAllFolderPrefix

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 329 · function

```
const FString & FContentBrowserVirtualPathTree::GetAllFolderPrefix() const
```

Границы Ctags · строки 329–338

```
331 Если (UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem())
333   Возвращает ContentBrowserDataSubsystem->GetAllFolderPrefix()
336 Объявляет — static FString EmptyString;
337 Возвращает EmptyString
```

<a id="sym-1019947"></a>

## FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 340 · function

```
EContentBrowserPathType FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal(FStringView InPath,FStringBuilderBase & OutPath) const
```

AST · строки 340–447

```
342 Вызывает OutPath.Reset()
345 Объявляет — static const FStringView RootPath(TEXT("/"));
346 Если (InPath.Equals(RootPath))
348   Вызывает OutPath.Append(InPath)
349   Возвращает EContentBrowserPathType::Virtual
352 Если (InPath.Len() == 0)
354   Возвращает EContentBrowserPathType::None
358 Объявляет — bool bFailedPathExists = false;
359 Объявляет — int32 BestMountPointSplitIndex = INDEX_NONE;
360 Объявляет — int32 SplitIndex = 0;
361 Объявляет — const TCHAR* PathStr = InPath.GetData();
362 Объявляет — const TCHAR* PathStrEnd = PathStr + InPath.Len();
363 Объявляет — const TCHAR* PathCharPtr = PathStr + 1;
364 Цикл — for (;;)
366   Если (PathCharPtr >= PathStrEnd || *PathCharPtr == TEXT('/'))
368     Объявляет — const FName CheckPath(int32(PathCharPtr - PathStr), PathStr);
369     Объявляет — bool bCheckPathIsFullyVirtual = false;
370     Если (PathExists(CheckPath, bCheckPathIsFullyVirtual))
372       Если (!bCheckPathIsFullyVirtual)
374         Записывает в BestMountPointSplitIndex значение SplitIndex
375         Выходит из ближайшего цикла или switch — break;
377       Иначе
379         Если (VirtualToInternalMounts.Contains(CheckPath))
383           Записывает в BestMountPointSplitIndex значение SplitIndex
385         Записывает в SplitIndex значение (int32)(PathCharPtr - PathStr)
388     Иначе
390       Записывает в bFailedPathExists значение true
391       Выходит из ближайшего цикла или switch — break;
395   Если (PathCharPtr >= PathStrEnd)
398     Выходит из ближайшего цикла или switch — break;
401   Операция — ++PathCharPtr
404 Если (SplitIndex > 0)
406   Если (BestMountPointSplitIndex == INDEX_NONE)
408     Если (bFailedPathExists)
410       Возвращает EContentBrowserPathType::None
414     Если (IsShowAllFolderEnabled())
416       Объявляет — FStringView InvariantPathView(InPath);
417       Вызывает InvariantPathView.RightChopInline(GetAllFolderPrefix().Len())
418       Если (InvariantPathView.Len() == 0)
420         Вызывает OutPath.Append(TEXT("/"))
422       Иначе
424         Вызывает OutPath.Append(InvariantPathView)
427     Иначе
429       Вызывает OutPath.Append(InPath)
432     Возвращает EContentBrowserPathType::Virtual
435   Объявляет — FStringView InternalPathView(InPath);
436   Вызывает InternalPathView.RightChopInline(BestMountPointSplitIndex)
437   Вызывает OutPath.Append(InternalPathView)
438   Возвращает EContentBrowserPathType::Internal
440 Иначе
440   Если (BestMountPointSplitIndex != INDEX_NONE)
442     Вызывает OutPath.Append(InPath)
443     Возвращает EContentBrowserPathType::Internal
446 Возвращает EContentBrowserPathType::None
```

<a id="sym-1019948"></a>

## FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 449 · function

```
EContentBrowserPathType FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal(FStringView InPath,FString & OutPath) const
```

AST · строки 449–455

```
451 Объявляет — FNameBuilder OutPathBuilder;
452 Объявляет — const EContentBrowserPathType ConvertedType = TryConvertVirtualPathToInternal(InPath, OutPathBuilder);
453 Записывает в OutPath значение FString(FStringView(OutPathBuilder))
454 Возвращает ConvertedType
```

<a id="sym-1019949"></a>

## FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Private/ContentBrowserVirtualPathTree.cpp, строка 457 · function

```
EContentBrowserPathType FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal(FName InPath,FName & OutPath) const
```

AST · строки 457–463

```
459 Объявляет — FNameBuilder OutPathBuilder;
460 Объявляет — const EContentBrowserPathType ConvertedType = TryConvertVirtualPathToInternal(FNameBuilder(InPath), OutPathBuilder);
461 Записывает в OutPath значение FName(FStringView(OutPathBuilder))
462 Возвращает ConvertedType
```

<a id="sym-1019950"></a>

## FThumbnailOverrideParams::FThumbnailOverrideParams

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 26 · function

```
FThumbnailOverrideParams::FThumbnailOverrideParams()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1019951"></a>

## FContentBrowserDataDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 41 · prototype

```
FContentBrowserDataDragDropOp::DRAG_DROP_OPERATOR_TYPE(FContentBrowserDataDragDropOp,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1019952"></a>

## FContentBrowserDataDragDropOp::Legacy_New

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 45 · prototype

```
UE_API TSharedRef<FContentBrowserDataDragDropOp> FContentBrowserDataDragDropOp::Legacy_New(TArrayView<const FAssetData> InAssetData,TArrayView<const FString> InAssetPaths=TArrayView<const FString> (),UActorFactory * InActorFactory=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019532)

<a id="sym-1019953"></a>

## FContentBrowserDataDragDropOp::GetDraggedItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 47 · function

```
const TArray<FContentBrowserItem> & FContentBrowserDataDragDropOp::GetDraggedItems() const
```

Границы Ctags · строки 47–50

```
49 Возвращает DraggedItems
```

<a id="sym-1019954"></a>

## FContentBrowserDataDragDropOp::GetDraggedFiles

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 52 · function

```
const TArray<FContentBrowserItem> & FContentBrowserDataDragDropOp::GetDraggedFiles() const
```

Границы Ctags · строки 52–55

```
54 Возвращает DraggedFiles
```

<a id="sym-1019955"></a>

## FContentBrowserDataDragDropOp::GetDraggedFolders

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 57 · function

```
const TArray<FContentBrowserItem> & FContentBrowserDataDragDropOp::GetDraggedFolders() const
```

Границы Ctags · строки 57–60

```
59 Возвращает DraggedFolders
```

<a id="sym-1019956"></a>

## FContentBrowserDataDragDropOp::Init

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 63 · prototype

```
UE_API void FContentBrowserDataDragDropOp::Init(TArrayView<const FContentBrowserItem> InDraggedItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019533)

<a id="sym-1019957"></a>

## FContentBrowserDataDragDropOp::LegacyInit

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 64 · prototype

```
UE_API void FContentBrowserDataDragDropOp::LegacyInit(TArrayView<const FAssetData> InAssetData,TArrayView<const FString> InAssetPaths,UActorFactory * ActorFactory)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019534)

<a id="sym-1019958"></a>

## FContentBrowserDataDragDropOp::InitThumbnail

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 65 · prototype

```
UE_API void FContentBrowserDataDragDropOp::InitThumbnail()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019537)

<a id="sym-1019959"></a>

## FContentBrowserDataDragDropOp::HasFiles

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 67 · prototype

```
UE_API bool FContentBrowserDataDragDropOp::HasFiles() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019538)

<a id="sym-1019960"></a>

## FContentBrowserDataDragDropOp::HasFolders

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 68 · prototype

```
UE_API bool FContentBrowserDataDragDropOp::HasFolders() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019539)

<a id="sym-1019961"></a>

## FContentBrowserDataDragDropOp::GetTotalCount

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 70 · prototype

```
UE_API int32 FContentBrowserDataDragDropOp::GetTotalCount() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019540)

<a id="sym-1019962"></a>

## FContentBrowserDataDragDropOp::GetFirstItemText

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 71 · prototype

```
UE_API FText FContentBrowserDataDragDropOp::GetFirstItemText() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019541)

<a id="sym-1019963"></a>

## FContentBrowserDataDragDropOp::ShouldOverrideThumbnailWidget

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 74 · prototype

```
UE_API bool FContentBrowserDataDragDropOp::ShouldOverrideThumbnailWidget() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019542)

Комментарий исходника

```
Return whether or not it should override the thumbnail widget
```

<a id="sym-1019964"></a>

## FContentBrowserDataDragDropOp::GetFolderWidget

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 77 · prototype

```
UE_API TSharedPtr<SWidget> FContentBrowserDataDragDropOp::GetFolderWidget() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019543)

Комментарий исходника

```
Return the folder widget or nullptr if the BrushName is not valid
```

<a id="sym-1019965"></a>

## FContentBrowserDataDragDropOp::GetFolderWidgetDragAndDrop

Source/Editor/ContentBrowserData/Public/ContentBrowserDataDragDropOp.h, строка 80 · prototype

```
UE_API TSharedPtr<SWidget> FContentBrowserDataDragDropOp::GetFolderWidgetDragAndDrop() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019544)

Комментарий исходника

```
Return the folder widget for DragAndDrop or nullptr if there is no basic folder widget
```

<a id="sym-1019966"></a>

## ENUM_CLASS_FLAGS

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 42 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserItemTypeFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1019967"></a>

## ENUM_CLASS_FLAGS

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 59 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserItemCategoryFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1019968"></a>

## ENUM_CLASS_FLAGS

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 73 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserItemAttributeFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1019969"></a>

## IContentBrowserHideFolderIfEmptyFilter::IContentBrowserHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 82 · prototype

```
IContentBrowserHideFolderIfEmptyFilter::IContentBrowserHideFolderIfEmptyFilter()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019970"></a>

## IContentBrowserHideFolderIfEmptyFilter::~IContentBrowserHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 83 · prototype

```
IContentBrowserHideFolderIfEmptyFilter::~IContentBrowserHideFolderIfEmptyFilter()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019971"></a>

## IContentBrowserHideFolderIfEmptyFilter::HideFolderIfEmpty

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 85 · prototype

```
bool IContentBrowserHideFolderIfEmptyFilter::HideFolderIfEmpty(FName Path,FStringView PathString) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019972"></a>

## FContentBrowserDataFilterList::FContentBrowserDataFilterList

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 96 · prototype

```
FContentBrowserDataFilterList::FContentBrowserDataFilterList()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019973"></a>

## FContentBrowserDataFilterList::FContentBrowserDataFilterList

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 99 · prototype

```
UE_API FContentBrowserDataFilterList::FContentBrowserDataFilterList(const FContentBrowserDataFilterList & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019545)

Комментарий исходника

```
Copy support
```

<a id="sym-1019974"></a>

## FContentBrowserDataFilterList::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 100 · prototype

```
UE_API FContentBrowserDataFilterList & FContentBrowserDataFilterList::operator =(const FContentBrowserDataFilterList & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019546)

<a id="sym-1019975"></a>

## FContentBrowserDataFilterList::FContentBrowserDataFilterList

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 103 · prototype

```
FContentBrowserDataFilterList::FContentBrowserDataFilterList(FContentBrowserDataFilterList &&)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019976"></a>

## FContentBrowserDataFilterList::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 104 · prototype

```
FContentBrowserDataFilterList & FContentBrowserDataFilterList::operator =(FContentBrowserDataFilterList &&)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019977"></a>

## FContentBrowserDataFilterList::FindOrAddFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 108 · function

```
T & FContentBrowserDataFilterList::FindOrAddFilter()
```

Границы Ctags · строки 108–111

```
110 Возвращает *static_cast<T*>(FindOrAddFilter(TBaseStructure<T>::Get()))
```

<a id="sym-1019978"></a>

## FContentBrowserDataFilterList::FindOrAddFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 112 · prototype

```
UE_API void * FContentBrowserDataFilterList::FindOrAddFilter(const UScriptStruct * InFilterType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019548)

<a id="sym-1019979"></a>

## FContentBrowserDataFilterList::SetFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 116 · function

```
void FContentBrowserDataFilterList::SetFilter(const T & InFilter)
```

AST · строки 116–119

```
118 Вызывает SetFilter(TBaseStructure<T>::Get(), &InFilter)
```

<a id="sym-1019980"></a>

## FContentBrowserDataFilterList::SetFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 120 · prototype

```
UE_API void FContentBrowserDataFilterList::SetFilter(const UScriptStruct * InFilterType,const void * InFilterData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019549)

<a id="sym-1019981"></a>

## FContentBrowserDataFilterList::FindFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 124 · function

```
const T * FContentBrowserDataFilterList::FindFilter() const
```

AST · строки 124–127

```
126 Возвращает static_cast<const T*>(FindFilter(TBaseStructure<T>::Get()))
```

<a id="sym-1019982"></a>

## FContentBrowserDataFilterList::FindFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 128 · prototype

```
UE_API const void * FContentBrowserDataFilterList::FindFilter(const UScriptStruct * InFilterType) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019550)

<a id="sym-1019983"></a>

## FContentBrowserDataFilterList::FindMutableFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 132 · function

```
T * FContentBrowserDataFilterList::FindMutableFilter()
```

AST · строки 132–135

```
134 Возвращает const_cast<T*>(FindMutableFilter<T>())
```

<a id="sym-1019984"></a>

## FContentBrowserDataFilterList::GetFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 139 · function

```
const T & FContentBrowserDataFilterList::GetFilter() const
```

Границы Ctags · строки 139–144

```
141 Объявляет — const T* FilterData = FindFilter<T>();
142 Вызывает check(FilterData)
143 Возвращает *FilterData
```

<a id="sym-1019985"></a>

## FContentBrowserDataFilterList::GetMutableFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 148 · function

```
T & FContentBrowserDataFilterList::GetMutableFilter()
```

Границы Ctags · строки 148–151

```
150 Возвращает const_cast<T&>(GetFilter<T>())
```

<a id="sym-1019986"></a>

## FContentBrowserDataFilterList::RemoveFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 155 · function

```
void FContentBrowserDataFilterList::RemoveFilter()
```

AST · строки 155–158

```
157 Вызывает RemoveFilter(TBaseStructure<T>::Get())
```

<a id="sym-1019987"></a>

## FContentBrowserDataFilterList::RemoveFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 159 · prototype

```
UE_API void FContentBrowserDataFilterList::RemoveFilter(const UScriptStruct * InFilterType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019551)

<a id="sym-1019988"></a>

## FContentBrowserDataFilterList::ClearFilters

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 162 · prototype

```
UE_API void FContentBrowserDataFilterList::ClearFilters()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019552)

Комментарий исходника

```
Remove all filters in the list
```

<a id="sym-1019989"></a>

## FContentBrowserDataFilterList::GetFilterTypes

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 164 · prototype

```
UE_API TArray<const UScriptStruct * > FContentBrowserDataFilterList::GetFilterTypes() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019547)

<a id="sym-1019990"></a>

## FContentBrowserDataFilterList::SetTo

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 168 · prototype

```
UE_API void FContentBrowserDataFilterList::SetTo(const FContentBrowserDataFilterList & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019553)

Комментарий исходника

```
Set the contents of this list to be a deep copy of the contents of the other list
```

<a id="sym-1019991"></a>

## FContentBrowserDataFilterCacheID::operator bool

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 177 · function

```
FContentBrowserDataFilterCacheID::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–180

```
179 Возвращает IsSet()
```

<a id="sym-1019992"></a>

## FContentBrowserDataFilterCacheID::IsSet

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 182 · function

```
bool FContentBrowserDataFilterCacheID::IsSet() const
```

Результат определяет оператор != для левого операнда ID и правого операнда INDEX_NONE.

AST · строки 182–185

```
184 Возвращает ID != INDEX_NONE
```

<a id="sym-1019993"></a>

## GetTypeHash

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 192 · function

```
uint32 GetTypeHash(const FContentBrowserDataFilterCacheID & CacheID)
```

Возвращает результат GetTypeHash с аргументами CacheID.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает GetTypeHash(CacheID.ID)
```

<a id="sym-1019994"></a>

## FContentBrowserDataCollectionFilter::FContentBrowserDataCollectionFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 357 · prototype

```
FContentBrowserDataCollectionFilter::FContentBrowserDataCollectionFilter()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019995"></a>

## FContentBrowserDataCollectionFilter::FContentBrowserDataCollectionFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 361 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FContentBrowserDataCollectionFilter::FContentBrowserDataCollectionFilter(const FContentBrowserDataCollectionFilter &)
```

Явное объявление · строки 361–361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019996"></a>

## FContentBrowserDataCollectionFilter::FContentBrowserDataCollectionFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 362 · prototype

```
FContentBrowserDataCollectionFilter::FContentBrowserDataCollectionFilter(FContentBrowserDataCollectionFilter &&)
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1019997"></a>

## FContentBrowserDataCollectionFilter::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 364 · prototype

```
FContentBrowserDataCollectionFilter & FContentBrowserDataCollectionFilter::operator =(const FContentBrowserDataCollectionFilter &)
```

Явное объявление · строки 364–364

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019998"></a>

## FContentBrowserDataCollectionFilter::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 365 · prototype

```
FContentBrowserDataCollectionFilter & FContentBrowserDataCollectionFilter::operator =(FContentBrowserDataCollectionFilter &&)
```

Явное объявление · строки 365–365

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1019999"></a>

## FContentBrowserDataFilterCacheIDOwner::operator FContentBrowserDataFilterCacheID

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 424 · function

```
FContentBrowserDataFilterCacheIDOwner::operator FContentBrowserDataFilterCacheID() const
```

Границы Ctags · строки 424–429

```
426 Объявляет — FContentBrowserDataFilterCacheID CacheID;
427 Записывает в CacheID.ID значение ID
428 Возвращает CacheID
```

<a id="sym-1020000"></a>

## FContentBrowserDataFilterCacheIDOwner::FContentBrowserDataFilterCacheIDOwner

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 431 · prototype

```
FContentBrowserDataFilterCacheIDOwner::FContentBrowserDataFilterCacheIDOwner()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

