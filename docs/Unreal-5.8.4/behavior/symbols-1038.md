# Записи 1037001–1038000

[По модулям](README.md) · [Предыдущий том](symbols-1037.md) · [Следующий том](symbols-1039.md)

<a id="sym-1037001"></a>

## STypefaceEntryEditor::OnFontFaceAssetChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 267 · prototype

```
void STypefaceEntryEditor::OnFontFaceAssetChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036910)

Комментарий исходника

```
Update the font face asset used by this typeface entry
```

<a id="sym-1037002"></a>

## STypefaceEntryEditor::OnBrowseTypefaceEntryFontPath

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 270 · prototype

```
FReply STypefaceEntryEditor::OnBrowseTypefaceEntryFontPath()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036911)

Комментарий исходника

```
Open a file picker to let you pick a new font file
```

<a id="sym-1037003"></a>

## STypefaceEntryEditor::OnTypefaceEntryFontPathPicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 273 · prototype

```
void STypefaceEntryEditor::OnTypefaceEntryFontPathPicked(const FString & InNewFontFilename)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036912)

Комментарий исходника

```
Set the current font filename (and associated font data)
```

<a id="sym-1037004"></a>

## STypefaceEntryEditor::OnDeleteFontClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 276 · prototype

```
FReply STypefaceEntryEditor::OnDeleteFontClicked()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036913)

Комментарий исходника

```
Called in response to the "Delete Font" button being clicked"
```

<a id="sym-1037005"></a>

## STypefaceEntryEditor::CacheSubFaceData

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 279 · prototype

```
void STypefaceEntryEditor::CacheSubFaceData()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036914)

Комментарий исходника

```
Cache the current sub-face data for the selected font face
```

<a id="sym-1037006"></a>

## STypefaceEntryEditor::GetSubFaceVisibility

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 282 · prototype

```
EVisibility STypefaceEntryEditor::GetSubFaceVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036915)

Комментарий исходника

```
Should the sub-faces combo be visible?
```

<a id="sym-1037007"></a>

## STypefaceEntryEditor::GetCurrentSubFaceSelectionDisplayName

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 285 · prototype

```
FText STypefaceEntryEditor::GetCurrentSubFaceSelectionDisplayName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036916)

Комментарий исходника

```
Get the display name of the current sub-face selection
```

<a id="sym-1037008"></a>

## STypefaceEntryEditor::OnSubFaceSelectionChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 288 · prototype

```
void STypefaceEntryEditor::OnSubFaceSelectionChanged(TSharedPtr<FSubFaceInfo> InSubFace,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036917)

Комментарий исходника

```
Called when the selection of the sub-face selection combo is changed
```

<a id="sym-1037009"></a>

## STypefaceEntryEditor::MakeSubFaceSelectionWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 291 · prototype

```
TSharedRef<SWidget> STypefaceEntryEditor::MakeSubFaceSelectionWidget(TSharedPtr<FSubFaceInfo> InSubFace)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036918)

Комментарий исходника

```
Make the widget for an entry in the range selection combo
```

<a id="sym-1037010"></a>

## STypefaceEntryEditor::GetUpgradeDataVisibility

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 294 · prototype

```
EVisibility STypefaceEntryEditor::GetUpgradeDataVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036919)

Комментарий исходника

```
Should the "Upgrade Data" button be visible?
```

<a id="sym-1037011"></a>

## STypefaceEntryEditor::OnUpgradeDataClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 297 · prototype

```
FReply STypefaceEntryEditor::OnUpgradeDataClicked()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036920)

Комментарий исходника

```
Called in response to the "Upgrade Data" button being clicked"
```

<a id="sym-1037012"></a>

## STypefaceEntryEditor::SaveFontFaceAsAsset

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 300 · prototype

```
UFontFace * STypefaceEntryEditor::SaveFontFaceAsAsset(const UFontFace * InFontFace,const TCHAR * InDefaultNameOverride)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036921)

Комментарий исходника

```
Saves the given font face as a real asset, and returns the asset font face instance
```

<a id="sym-1037013"></a>

## STypefaceEntryEditor::GetPreviewFontStyle

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 303 · prototype

```
FSlateFontInfo STypefaceEntryEditor::GetPreviewFontStyle() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036922)

Комментарий исходника

```
Get the current font style to use for the preview text
```

<a id="sym-1037014"></a>

## SSubTypefaceEditor::DECLARE_DELEGATE_OneParam

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 331 · prototype

```
SSubTypefaceEditor::DECLARE_DELEGATE_OneParam(FOnDeleteSubFontFamily,const FSubTypefaceListViewEntryPtr &)
```

Явное объявление · строки 331–331

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteSubFontFamily,const FSubTypefaceListViewEntryPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1037015"></a>

## SSubTypefaceEditor::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 333 · function

```
SSubTypefaceEditor::SLATE_BEGIN_ARGS(SSubTypefaceEditor)
```

AST · строки 333–338

```
334 Инициализирует — : _CompositeFontEditor(nullptr) , _SubTypeface() , _ParentTypeface(nullptr) , _OnDeleteSubFontFamily()
338 Пустое тело функции.
```

<a id="sym-1037016"></a>

## SSubTypefaceEditor::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 341 · prototype

```
SSubTypefaceEditor::SLATE_ARGUMENT(SCompositeFontEditor *,CompositeFontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the composite font editor that owns us
```

<a id="sym-1037017"></a>

## SSubTypefaceEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 358 · prototype

```
void SSubTypefaceEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036924)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1037018"></a>

## SSubTypefaceEditor::Tick

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 359 · prototype

```
void SSubTypefaceEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036928)

<a id="sym-1037019"></a>

## SSubTypefaceEditor::GetTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 363 · prototype

```
FTypeface * SSubTypefaceEditor::GetTypeface() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036929)

Комментарий исходника

```
Get the typeface used by this sub-typeface
```

<a id="sym-1037020"></a>

## SSubTypefaceEditor::GetDisplayName

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 366 · prototype

```
FText SSubTypefaceEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036930)

Комментарий исходника

```
Get the display name of this sub-font family
```

<a id="sym-1037021"></a>

## SSubTypefaceEditor::OnDisplayNameCommitted

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 369 · prototype

```
void SSubTypefaceEditor::OnDisplayNameCommitted(const FText & InNewName,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036931)

Комментарий исходника

```
Set the display name of this sub-font family
```

<a id="sym-1037022"></a>

## SSubTypefaceEditor::OnDeleteSubFontFamilyClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 372 · prototype

```
FReply SSubTypefaceEditor::OnDeleteSubFontFamilyClicked()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036932)

Комментарий исходника

```
Called in response to the "Delete Sub-Font Family" button being clicked"
```

<a id="sym-1037023"></a>

## SSubTypefaceEditor::UpdateCharacterRangesList

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 375 · prototype

```
void SSubTypefaceEditor::UpdateCharacterRangesList()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036933)

Комментарий исходника

```
Update the list of character ranges for this sub-font
```

<a id="sym-1037024"></a>

## SSubTypefaceEditor::MakeCharacterRangesEntryWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 378 · prototype

```
TSharedRef<ITableRow> SSubTypefaceEditor::MakeCharacterRangesEntryWidget(FCharacterRangeTileViewEntryPtr InCharacterRangeEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036934)

Комментарий исходника

```
Make the widget for an entry in the character ranges tile view
```

<a id="sym-1037025"></a>

## SSubTypefaceEditor::OnAddCharacterRangeClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 381 · prototype

```
FReply SSubTypefaceEditor::OnAddCharacterRangeClicked()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036935)

Комментарий исходника

```
Called in response to the "Add Character Range" button being clicked"
```

<a id="sym-1037026"></a>

## SSubTypefaceEditor::OnDeleteCharacterRangeClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 384 · prototype

```
FReply SSubTypefaceEditor::OnDeleteCharacterRangeClicked(FCharacterRangeTileViewEntryPtr InCharacterRangeEntry)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036936)

Комментарий исходника

```
Called in response to the "Delete Character Range" button being clicked"
```

<a id="sym-1037027"></a>

## SSubTypefaceEditor::GetCultures

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 387 · prototype

```
FText SSubTypefaceEditor::GetCultures() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036937)

Комментарий исходника

```
Get the semi-colon separated cultures list
```

<a id="sym-1037028"></a>

## SSubTypefaceEditor::OnCulturesCommitted

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 390 · prototype

```
void SSubTypefaceEditor::OnCulturesCommitted(const FText & InCultures,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036938)

Комментарий исходника

```
Set the semi-colon separated cultures list
```

<a id="sym-1037029"></a>

## SCharacterRangeEditor::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 417 · function

```
SCharacterRangeEditor::SLATE_BEGIN_ARGS(SCharacterRangeEditor)
```

AST · строки 417–420

```
418 Инициализирует — : _CompositeFontEditor(nullptr) , _CharacterRange()
420 Пустое тело функции.
```

<a id="sym-1037030"></a>

## SCharacterRangeEditor::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 423 · prototype

```
SCharacterRangeEditor::SLATE_ARGUMENT(SCompositeFontEditor *,CompositeFontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the composite font editor that owns us
```

<a id="sym-1037031"></a>

## SCharacterRangeEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 434 · prototype

```
void SCharacterRangeEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036940)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1037032"></a>

## SCharacterRangeEditor::GetRangeComponentAsTCHAR

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 438 · prototype

```
FText SCharacterRangeEditor::GetRangeComponentAsTCHAR(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036941)

Комментарий исходника

```
Get the given range component in its TCHAR form (0 for min, 1 for max)
```

<a id="sym-1037033"></a>

## SCharacterRangeEditor::GetRangeComponentAsHexString

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 441 · prototype

```
FText SCharacterRangeEditor::GetRangeComponentAsHexString(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036942)

Комментарий исходника

```
Get the given range component in its numerical hex form (0 for min, 1 for max)
```

<a id="sym-1037034"></a>

## SCharacterRangeEditor::GetRangeComponentAsOptional

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 444 · prototype

```
TOptional<int32> SCharacterRangeEditor::GetRangeComponentAsOptional(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036943)

Комментарий исходника

```
Get the given range component in its numeric form (0 for min, 1 for max)
```

<a id="sym-1037035"></a>

## SCharacterRangeEditor::GetRangeComponent

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 447 · prototype

```
int32 SCharacterRangeEditor::GetRangeComponent(const int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036944)

Комментарий исходника

```
Get the given range component in its numeric form (0 for min, 1 for max)
```

<a id="sym-1037036"></a>

## SCharacterRangeEditor::OnRangeComponentCommittedAsTCHAR

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 450 · prototype

```
void SCharacterRangeEditor::OnRangeComponentCommittedAsTCHAR(const FText & InNewValue,ETextCommit::Type InCommitType,int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036945)

Комментарий исходника

```
Set the the given range component from its TCHAR form (0 for min, 1 for max)
```

<a id="sym-1037037"></a>

## SCharacterRangeEditor::OnRangeComponentCommittedAsHexString

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 453 · prototype

```
void SCharacterRangeEditor::OnRangeComponentCommittedAsHexString(const FText & InNewValue,ETextCommit::Type InCommitType,int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036946)

Комментарий исходника

```
Set the the given range component from its numerical hex form (0 for min, 1 for max)
```

<a id="sym-1037038"></a>

## SCharacterRangeEditor::OnRangeComponentCommittedAsNumeric

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 456 · prototype

```
void SCharacterRangeEditor::OnRangeComponentCommittedAsNumeric(int32 InNewValue,ETextCommit::Type InCommitType,int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036947)

Комментарий исходника

```
Set the the given range component from its numerical form (0 for min, 1 for max)
```

<a id="sym-1037039"></a>

## SCharacterRangeEditor::SetRangeComponent

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 459 · prototype

```
void SCharacterRangeEditor::SetRangeComponent(const int32 InNewValue,const int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036948)

Комментарий исходника

```
Set the given range component from its numeric form (0 for min, 1 for max)
```

<a id="sym-1037040"></a>

## SCharacterRangeEditor::CacheCurrentRangeSelection

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 462 · prototype

```
void SCharacterRangeEditor::CacheCurrentRangeSelection()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036949)

Комментарий исходника

```
Cache the current range selection (calculated based on the current range)
```

<a id="sym-1037041"></a>

## SCharacterRangeEditor::GetCurrentRangeSelectionDisplayName

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 465 · prototype

```
FText SCharacterRangeEditor::GetCurrentRangeSelectionDisplayName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036950)

Комментарий исходника

```
Get the display name of the current range selection (or "Custom" if there is no range selection)
```

<a id="sym-1037042"></a>

## SCharacterRangeEditor::OnRangeSelectionComboOpening

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 468 · prototype

```
void SCharacterRangeEditor::OnRangeSelectionComboOpening()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036951)

Комментарий исходника

```
Called before the range selection combo is opened - used to sort the list of available range selections
```

<a id="sym-1037043"></a>

## SCharacterRangeEditor::OnRangeSelectionChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 471 · prototype

```
void SCharacterRangeEditor::OnRangeSelectionChanged(TSharedPtr<FUnicodeBlockRange> InNewRangeSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036953)

Комментарий исходника

```
Called when the selection of the range selection combo is changed
```

<a id="sym-1037044"></a>

## SCharacterRangeEditor::MakeRangeSelectionWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 474 · prototype

```
TSharedRef<SWidget> SCharacterRangeEditor::MakeRangeSelectionWidget(TSharedPtr<FUnicodeBlockRange> InRangeSelection)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036954)

Комментарий исходника

```
Make the widget for an entry in the range selection combo
```

<a id="sym-1037045"></a>

## SFontScalingFactorEditor::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 495 · function

```
SFontScalingFactorEditor::SLATE_BEGIN_ARGS(SFontScalingFactorEditor)
```

AST · строки 495–498

```
496 Инициализирует — : _CompositeFontEditor(nullptr) , _FallbackFont(nullptr)
498 Пустое тело функции.
```

<a id="sym-1037046"></a>

## SFontScalingFactorEditor::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 501 · prototype

```
SFontScalingFactorEditor::SLATE_ARGUMENT(SCompositeFontEditor *,CompositeFontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the composite font editor that owns us
```

<a id="sym-1037047"></a>

## SFontScalingFactorEditor::GetScalingFactorAsOptional

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 513 · prototype

```
TOptional<float> SFontScalingFactorEditor::GetScalingFactorAsOptional() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036956)

Комментарий исходника

```
Get the scaling factor in its numeric form
```

<a id="sym-1037048"></a>

## SFontScalingFactorEditor::OnScalingFactorCommittedAsNumeric

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 516 · prototype

```
void SFontScalingFactorEditor::OnScalingFactorCommittedAsNumeric(float InNewValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036957)

Комментарий исходника

```
Set the the scaling factor from its numerical form
```

<a id="sym-1037049"></a>

## SFontOverrideSelector::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 528 · function

```
SFontOverrideSelector::SLATE_BEGIN_ARGS(SFontOverrideSelector)
```

AST · строки 528–533

```
529 Инициализирует — : _CompositeFontEditor(nullptr) , _TypefaceEditor(nullptr) , _Typeface(nullptr) , _ParentTypeface(nullptr)
533 Пустое тело функции.
```

<a id="sym-1037050"></a>

## SFontOverrideSelector::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 536 · prototype

```
SFontOverrideSelector::SLATE_ARGUMENT(SCompositeFontEditor *,CompositeFontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the composite font editor that owns us
```

<a id="sym-1037051"></a>

## SFontOverrideSelector::GetAddFontOverrideVisibility

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 554 · prototype

```
EVisibility SFontOverrideSelector::GetAddFontOverrideVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036959)

Комментарий исходника

```
Get the visibility of the "Add Font Override" combo button
```

<a id="sym-1037052"></a>

## SFontOverrideSelector::IsFontOverrideComboEnabled

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 557 · prototype

```
bool SFontOverrideSelector::IsFontOverrideComboEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036960)

Комментарий исходника

```
True if the font override combo should be enabled (due to still having parent fonts that can be overridden in this sub-font)
```

<a id="sym-1037053"></a>

## SFontOverrideSelector::OnAddFontOverrideComboOpening

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 560 · prototype

```
void SFontOverrideSelector::OnAddFontOverrideComboOpening()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036962)

Комментарий исходника

```
Called before the font override combo is opened - used to update the list of available font overrides
```

<a id="sym-1037054"></a>

## SFontOverrideSelector::OnAddFontOverrideSelectionChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 563 · prototype

```
void SFontOverrideSelector::OnAddFontOverrideSelectionChanged(TSharedPtr<FName> InNewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036963)

Комментарий исходника

```
Called when the selection of the font override combo is changed
```

<a id="sym-1037055"></a>

## SFontOverrideSelector::MakeAddFontOverrideWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 566 · prototype

```
TSharedRef<SWidget> SFontOverrideSelector::MakeAddFontOverrideWidget(TSharedPtr<FName> InFontEntry)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036964)

Комментарий исходника

```
Make the widget for an entry in the font override combo
```

<a id="sym-1037056"></a>

## FFontEditorViewportClient::FFontEditorViewportClient

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 69 · prototype

```
FFontEditorViewportClient::FFontEditorViewportClient(TWeakPtr<SFontEditorViewport> InFontEditorViewport)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037079)

Комментарий исходника

```
Constructor
```

<a id="sym-1037057"></a>

## FFontEditorViewportClient::Draw

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 73 · prototype

```
void FFontEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037081)

Комментарий исходника

```
FLevelEditorViewportClient interface
```

<a id="sym-1037058"></a>

## FFontEditorViewportClient::InputKey

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 74 · prototype

```
bool FFontEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037082)

<a id="sym-1037059"></a>

## FFontEditorViewportClient::UpdateSelectedPage

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 77 · prototype

```
void FFontEditorViewportClient::UpdateSelectedPage(UObject * SelectedObject)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037083)

Комментарий исходника

```
Determines which texture page was selected.
```

<a id="sym-1037060"></a>

## FFontEditorViewportClient::GetCurrentSelectedPage

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 80 · prototype

```
int32 FFontEditorViewportClient::GetCurrentSelectedPage() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037084)

Комментарий исходника

```
Accessors
```

<a id="sym-1037061"></a>

## FFontEditorViewportClient::SetPreviewText

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 81 · prototype

```
void FFontEditorViewportClient::SetPreviewText(const FText & InPreviewText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037085)

<a id="sym-1037062"></a>

## FFontEditorViewportClient::SetBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 82 · prototype

```
void FFontEditorViewportClient::SetBackgroundColor(const FColor & InBackgroundColor)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037086)

<a id="sym-1037063"></a>

## FFontEditorViewportClient::GetBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 83 · prototype

```
const FColor & FFontEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037087)

<a id="sym-1037064"></a>

## FFontEditorViewportClient::SetForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 84 · prototype

```
void FFontEditorViewportClient::SetForegroundColor(const FColor & InForgroundColor)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037088)

<a id="sym-1037065"></a>

## FFontEditorViewportClient::GetForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 85 · prototype

```
const FColor & FFontEditorViewportClient::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037089)

<a id="sym-1037066"></a>

## FFontEditorViewportClient::SetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 86 · prototype

```
void FFontEditorViewportClient::SetPreviewFontScale(float InScale)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037090)

<a id="sym-1037067"></a>

## FFontEditorViewportClient::GetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 87 · prototype

```
float FFontEditorViewportClient::GetPreviewFontScale() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037091)

<a id="sym-1037068"></a>

## FFontEditorViewportClient::SetDrawFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 88 · prototype

```
void FFontEditorViewportClient::SetDrawFontMetrics(const bool InDrawFontMetrics)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037092)

<a id="sym-1037069"></a>

## FFontEditorViewportClient::GetDrawFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 89 · prototype

```
bool FFontEditorViewportClient::GetDrawFontMetrics() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037093)

<a id="sym-1037070"></a>

## FFontEditorViewportClient::GetViewportVerticalScrollBarRatio

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 92 · prototype

```
float FFontEditorViewportClient::GetViewportVerticalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037094)

Комментарий исходника

```
Returns the ratio of the size of the font texture to the size of the viewport
```

<a id="sym-1037071"></a>

## FFontEditorViewportClient::GetViewportHorizontalScrollBarRatio

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 93 · prototype

```
float FFontEditorViewportClient::GetViewportHorizontalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037095)

<a id="sym-1037072"></a>

## FFontEditorViewportClient::UpdateViewportClientWindowDPIScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 96 · prototype

```
float FFontEditorViewportClient::UpdateViewportClientWindowDPIScale() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037097)

Комментарий исходника

```
FViewport interface
```

<a id="sym-1037073"></a>

## FFontEditorViewportClient::ShouldDPIScaleSceneCanvas

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 97 · function

```
bool FFontEditorViewportClient::ShouldDPIScaleSceneCanvas() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1037074"></a>

## FFontEditorViewportClient::UpdateScrollBars

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 101 · prototype

```
void FFontEditorViewportClient::UpdateScrollBars()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037098)

Комментарий исходника

```
Updates the states of the scrollbars
```

<a id="sym-1037075"></a>

## FFontEditorViewportClient::ChangeViewportScrollBarPosition

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 104 · prototype

```
void FFontEditorViewportClient::ChangeViewportScrollBarPosition(EScrollDirection Direction)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037099)

Комментарий исходника

```
Changes the position of the vertical scrollbar (on a mouse scrollwheel event)
```

<a id="sym-1037076"></a>

## FFontEditorViewportClient::GetViewportScrollBarPositions

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 107 · prototype

```
FVector2D FFontEditorViewportClient::GetViewportScrollBarPositions() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037100)

Комментарий исходника

```
Returns the positions of the scrollbars relative to the font textures
```

<a id="sym-1037077"></a>

## FFontEditorViewportClient::GetDPIUnscaledViewportSizeXY

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 110 · prototype

```
FIntPoint FFontEditorViewportClient::GetDPIUnscaledViewportSizeXY() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037096)

Комментарий исходника

```
Get the raw (unscaled) FontEditorViewport size
```

<a id="sym-1037078"></a>

## FFontEditorViewportClient::HandleWindowDPIScaleChanged

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 112 · prototype

```
void FFontEditorViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037101)

<a id="sym-1037079"></a>

## FFontEditorViewportClient::FFontEditorViewportClient

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 136 · function

```
FFontEditorViewportClient::FFontEditorViewportClient(TWeakPtr<SFontEditorViewport> InFontEditorViewport)
```

AST · строки 136–148

```
137 Инициализирует — : FontEditorViewportPtr(InFontEditorViewport) , CurrentSelectedPage(INDEX_NONE) , DrawFontScale(1.0f) , PageGap(4)
142 Записывает в PreviewText значение LOCTEXT("DefaultPreviewText", "The quick brown fox jumps over the lazy dog")
143 Записывает в BackgroundColor значение FColor::Black
144 Записывает в ForegroundColor значение FColor::White
145 Записывает в bDrawFontMetrics значение false
147 Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().AddRaw(this, &FFontEditorViewportClient::HandleWindowDPIScaleChanged)
```

<a id="sym-1037080"></a>

## FFontEditorViewportClient::~FFontEditorViewportClient

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 150 · function

```
FFontEditorViewportClient::~FFontEditorViewportClient()
```

AST · строки 150–156

```
152 Если (FSlateApplication::IsInitialized())
154   Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().RemoveAll(this)
```

<a id="sym-1037081"></a>

## FFontEditorViewportClient::Draw

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 158 · function

```
void FFontEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 158–444

```
160 Объявляет — UFont* Font = FontEditorViewportPtr.Pin()->GetFontEditor().Pin()->GetFont();
162 Если (!FontEditorViewportPtr.Pin()->IsPreviewViewport())
164   Объявляет — FVector2f Ratio = FVector2f(GetViewportHorizontalScrollBarRatio(), GetViewportVerticalScrollBarRatio());
165   Объявляет — const FIntPoint DPIUnscaledViewportSize = GetDPIUnscaledViewportSizeXY();
166   Объявляет — FVector2f ViewportSize = FVector2f((float)DPIUnscaledViewportSize.X, (float)DPIUnscaledViewportSize.Y);
167   Объявляет — FVector2f ScrollBarPos = FVector2f(GetViewportScrollBarPositions());
168   Объявляет — int32 YOffset = FMath::TruncToInt32((Ratio.Y > 1.0f)? ((ViewportSize.Y - (ViewportSize.Y / Ratio.Y)) * 0.5f): 0);
169   Объявляет — int32 YPos = FMath::TruncToInt32(YOffset - ScrollBarPos.Y);
170   Объявляет — int32 LastDrawnYPos = YPos;
171   Объявляет — int32 XOffset = FMath::TruncToInt32((Ratio.X > 1.0f)? ((ViewportSize.X - (ViewportSize.X / Ratio.X)) * 0.5f): 0);
172   Объявляет — int32 XPos = FMath::TruncToInt32(XOffset - ScrollBarPos.X);
174   Вызывает UpdateScrollBars()
176   Вызывает Canvas->Clear( FColor(0,0,0))
179   Объявляет — const static float BoxSize = 40.0f;
180   Объявляет — bool XColor = false;
181   Объявляет — bool YColor = false;
182   Объявляет — FVector2f BackgroundPos;
183   Цикл — for (BackgroundPos.Y = 0.0f; BackgroundPos.Y <= ViewportSize.Y; BackgroundPos.Y += BoxSize)
185     Записывает в YColor значение !YColor
186     Записывает в XColor значение YColor
187     Цикл — for (BackgroundPos.X = 0.0f; BackgroundPos.X <= ViewportSize.X; BackgroundPos.X += BoxSize)
189       Записывает в XColor значение !XColor
190       Вызывает Canvas->DrawTile( BackgroundPos.X, BackgroundPos.Y, BoxSize, BoxSize, 0.0f, 0.0f, 1.0f, 1.0f, XColor? FLinearColor::Gray: FLinearColor(0.25f, 0.25f, 0.25f))
195   Цикл — for (int32 Index = 0; Index < Font->Textures.Num(); ++Index)
197     Объявляет — UTexture* Texture = Font->Textures[Index];
200     Если (Texture != NULL)
203       Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Texture);
205       Если (RenderInfo != NULL && RenderInfo->Renderer != NULL)
207         Объявляет — uint32 Width, Height;
210         Вызывает RenderInfo->Renderer->GetThumbnailSize(Texture, 1.0f, Width, Height)
213         Если (YPos + (int32)Height >= 0 && YPos <= (int32)Viewport->GetSizeXY().Y)
216           Если (Canvas->IsHitTesting())
218             Вызывает Canvas->SetHitProxy(new HObject(Texture))
221             Вызывает Canvas->DrawTile( (float)XPos, (float)YPos, (float)Width, (float)Height, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White, nullptr )
223             Вызывает Canvas->SetHitProxy(NULL)
226           Иначе
229             Если (Texture->IsSelected())
231               Вызывает Canvas->DrawTile((float)XPos, (float)YPos, (float)Width, (float)Height, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor(0.084f, .127f, 0.098f), nullptr )
233             Иначе
235               Вызывает Canvas->DrawTile((float)XPos, (float)YPos, (float)Width, (float)Height, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black)
239             Вызывает Canvas->DrawTile((float)XPos, (float)YPos, (float)Width, (float)Height, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White, Texture->GetResource(), true)
243         Обновляет YPos операцией += с Height + PageGap
248 Иначе
251   Вызывает Canvas->Clear( BackgroundColor)
253   Объявляет — static const FVector2D StartPos(4.0f, 4.0f);
256   Если (Font->FontCacheType == EFontCacheType::Runtime)
258     Объявляет — const float FontScale = GetDPIScale() * DrawFontScale;
259     Объявляет — const float DebugDrawScale = GetDPIScale();
261     Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
263     Объявляет — FVector2D CurPos = StartPos * FontScale;
264     Объявляет — int32 WidestName = 0;
266     Объявляет — TArrayView<const FTypefaceEntry> TypefaceEntries;
267     Если (const FCompositeFont* CompositeFont = Font->GetCompositeFont())
269       Записывает в TypefaceEntries значение CompositeFont->DefaultTypeface.Fonts
273     Перебор — for (const FTypefaceEntry& TypefaceEntry : TypefaceEntries)
275       Объявляет — FSlateFontInfo FontInfo(Font, Font->LegacyFontSize, TypefaceEntry.Name);
276       Записывает в FontInfo.FontFallback значение EFontFallback::FF_NoFallback
278       Объявляет — FShapedGlyphSequenceRef EntryNameShapedText = FontCache->ShapeBidirectionalText(TypefaceEntry.Name.ToString(), FontInfo, FontScale, TextBiDi::ETextDirection::LeftToRight, GetDefaultTextShapingMethod());
280       Объявляет — FCanvasShapedTextItem ShapedTextItem(CurPos, EntryNameShapedText, FLinearColor(ForegroundColor));
281       Вызывает Canvas->DrawItem(ShapedTextItem)
283       Объявляет — const FVector2D MeasuredText = ShapedTextItem.DrawnSize;
284       Записывает в WidestName значение FMath::Max(WidestName, EntryNameShapedText->GetMeasuredWidth())
286       Обновляет CurPos.Y операцией += с EntryNameShapedText->GetMaxTextHeight() + (8.0f * FontScale)
289     Записывает в CurPos значение FVector2D(WidestName + (12.0f * FontScale), StartPos.Y * FontScale)
292     Перебор — for (const FTypefaceEntry& TypefaceEntry : TypefaceEntries)
294       Объявляет — FSlateFontInfo FontInfo(Font, Font->LegacyFontSize, TypefaceEntry.Name);
295       Записывает в FontInfo.FontFallback значение EFontFallback::FF_NoFallback
297       Объявляет — FShapedGlyphSequenceRef ShapedPreviewText = FontCache->ShapeBidirectionalText(PreviewText.ToString(), FontInfo, FontScale, TextBiDi::ETextDirection::LeftToRight, GetDefaultTextShapingMethod());
299       Объявляет — FCanvasShapedTextItem ShapedTextItem(CurPos, ShapedPreviewText, FLinearColor(ForegroundColor));
300       Вызывает Canvas->DrawItem(ShapedTextItem)
302       Если (bDrawFontMetrics)
306         Объявляет — float LineX = 0.0f;
307         Перебор — for (const auto& GlyphToRender : ShapedPreviewText->GetGlyphsToRender())
309           Если (GlyphToRender.bIsVisible)
311             Объявляет — const FShapedGlyphFontAtlasData GlyphAtlasData = FontCache->GetShapedGlyphFontAtlasData(GlyphToRender, FFontOutlineSettings::NoOutline);
313             Объявляет — const float BitmapRenderScale = GlyphToRender.GetBitmapRenderScale();
314             Объявляет — const float InvBitmapRenderScale = 1.0f / BitmapRenderScale;
316             Объявляет — const double X = CurPos.X + LineX + GlyphAtlasData.HorizontalOffset + GlyphToRender.XOffset;
317             Объявляет — const double Y = CurPos.Y - GlyphAtlasData.VerticalOffset + GlyphToRender.YOffset + ((ShapedPreviewText->GetTextBaseline() + ShapedPreviewText->GetMaxTextHeight()) * InvBitmapRenderScale);
319             Объявляет — FCanvasBoxItem BoundingBoxItem(FVector2D(X, Y), FVector2D(GlyphAtlasData.USize * BitmapRenderScale, GlyphAtlasData.VSize * BitmapRenderScale));
320             Вызывает BoundingBoxItem.SetColor(FColor::Orange)
321             Вызывает Canvas->DrawItem(BoundingBoxItem)
324           Обновляет LineX операцией += с GlyphToRender.XAdvance
330         Объявляет — float LineX = 0.0f;
331         Объявляет — const auto& GlyphsToRender = ShapedPreviewText->GetGlyphsToRender();
332         Цикл — for (int32 CurrentGlyphIndex = 0; CurrentGlyphIndex < GlyphsToRender.Num(); ++CurrentGlyphIndex)
335           Объявляет — int16 GlyphClusterAdvance = 0;
336           Объявляет — FBox2D GlyphClusterBounds = FBox2D(ForceInitToZero);
337           Цикл — for (;;)
339             Объявляет — const auto& GlyphToRender = GlyphsToRender[CurrentGlyphIndex];
340             Объявляет — const bool bIsWithinGlyphCluster = GlyphsToRender.IsValidIndex(CurrentGlyphIndex + 1) && GlyphToRender.SourceIndex == GlyphsToRender[CurrentGlyphIndex + 1].SourceIndex;
342             Если (GlyphToRender.bIsVisible)
344               Объявляет — const FShapedGlyphFontAtlasData GlyphAtlasData = FontCache->GetShapedGlyphFontAtlasData(GlyphToRender,FFontOutlineSettings::NoOutline);
346               Объявляет — const float BitmapRenderScale = GlyphToRender.GetBitmapRenderScale();
347               Объявляет — const float InvBitmapRenderScale = 1.0f / BitmapRenderScale;
349               Объявляет — const double X = CurPos.X + LineX + GlyphClusterAdvance + GlyphAtlasData.HorizontalOffset + GlyphToRender.XOffset;
350               Объявляет — const double Y = CurPos.Y - GlyphAtlasData.VerticalOffset + GlyphToRender.YOffset + ((ShapedPreviewText->GetTextBaseline() + ShapedPreviewText->GetMaxTextHeight()) * InvBitmapRenderScale);
352               Объявляет — FVector2D ExtraWidth = FVector2D(ForceInitToZero);
353               Если (GlyphClusterBounds.bIsValid)
355                 Записывает в ExtraWidth.X значение (GlyphClusterBounds.Min.X > X) ? FMath::Abs(GlyphClusterBounds.Min.X - X) : 0.0f
356                 Записывает в ExtraWidth.Y значение (GlyphClusterBounds.Min.Y > Y) ? FMath::Abs(GlyphClusterBounds.Min.Y - Y) : 0.0f
359               Обновляет GlyphClusterBounds операцией += с FBox2D(FVector2D(X, Y), FVector2D(GlyphAtlasData.USize * BitmapRenderScale, GlyphAtlasData.VSize * BitmapRenderScale))
360               Обновляет GlyphClusterBounds.Max операцией += с ExtraWidth
363             Обновляет GlyphClusterAdvance операцией += с GlyphToRender.XAdvance
365             Если (!bIsWithinGlyphCluster)
367               Выходит из ближайшего цикла или switch — break;
370             Операция — ++CurrentGlyphIndex
373           Объявляет — FCanvasBoxItem BoundingBoxItem(GlyphClusterBounds.Min, GlyphClusterBounds.Max);
374           Вызывает BoundingBoxItem.SetColor(FLinearColor::Yellow)
375           Вызывает Canvas->DrawItem(BoundingBoxItem)
377           Обновляет LineX операцией += с GlyphClusterAdvance
383         Объявляет — const double Y = CurPos.Y + ShapedPreviewText->GetTextBaseline() + ShapedPreviewText->GetMaxTextHeight();
385         Объявляет — FCanvasLineItem BaseLineItem(FVector2D(CurPos.X, Y), FVector2D(CurPos.X + ShapedPreviewText->GetMeasuredWidth(), Y));
386         Вызывает BaseLineItem.SetColor(FLinearColor::Red)
387         Вызывает Canvas->DrawItem(BaseLineItem)
392         Объявляет — FCanvasBoxItem LineHeightBoxItem(CurPos, FVector2D(ShapedPreviewText->GetMeasuredWidth(), ShapedPreviewText->GetMaxTextHeight()));
393         Вызывает LineHeightBoxItem.SetColor(FLinearColor::Green)
394         Вызывает Canvas->DrawItem(LineHeightBoxItem)
398       Обновляет CurPos.Y операцией += с ShapedPreviewText->GetMaxTextHeight() + (8.0f * FontScale)
402     Если (bDrawFontMetrics)
404       Объявляет — const FSlateFontInfo FontInfo = FAppStyle::GetFontStyle("NormalFont");
405       Объявляет — const float KeyBoxSize = 14.0f * DebugDrawScale;
407       Операция — struct FKeyDataType { FLinearColor KeyColor; FText KeyText; }
413       Объявляет — static const FKeyDataType KeyDataArray[] = { { FLinearColor::Red, LOCTEXT("BaselineKeyLabel", "Baseline") }, { FLinearColor::Green, LOCTEXT("LineBoundsKeyLabel", "Line Bounds") }, { FLinearColor::Yellow, LOCTEXT("GraphemeClusterBoundsKeyLabel", "Grapheme Cluster Bounds") }, { FColor::Orange, LOCTEXT("GlyphBoundsKeyLabel", "Glyph Bounds") }, };
420       Перебор — for (const FKeyDataType& KeyData : KeyDataArray)
422         Объявляет — FCanvasBoxItem KeyBox(CurPos + (KeyBoxSize * 0.25f), FVector2D(KeyBoxSize * 0.5f, KeyBoxSize * 0.5f));
423         Вызывает KeyBox.SetColor(KeyData.KeyColor)
424         Записывает в KeyBox.LineThickness значение KeyBoxSize * 0.5f
425         Вызывает Canvas->DrawItem(KeyBox)
427         Обновляет CurPos.X операцией += с KeyBoxSize + (4.0f * DebugDrawScale)
429         Объявляет — FShapedGlyphSequenceRef KeyLabelShapedText = FontCache->ShapeBidirectionalText(*KeyData.KeyText.ToString(), FontInfo, DebugDrawScale, TextBiDi::ETextDirection::LeftToRight, GetDefaultTextShapingMethod());
430         Объявляет — FCanvasShapedTextItem ShapedTextItem(CurPos, KeyLabelShapedText, FLinearColor(ForegroundColor));
431         Вызывает Canvas->DrawItem(ShapedTextItem)
433         Обновляет CurPos.X операцией += с KeyLabelShapedText->GetMeasuredWidth() + (8.0f * DebugDrawScale)
437   Иначе
439     Объявляет — FCanvasTextItem TextItem(StartPos, PreviewText, Font, FLinearColor(ForegroundColor));
440     Записывает в TextItem.BlendMode значение (Font->ImportOptions.bUseDistanceFieldAlpha) ? SE_BLEND_TranslucentDistanceField : SE_BLEND_Translucent
441     Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-1037082"></a>

## FFontEditorViewportClient::InputKey

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 446 · function

```
bool FFontEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 446–520

```
449 Если (FontEditorViewportPtr.Pin()->IsPreviewViewport())
451   Возвращает false
454 Объявляет — bool bHandled = false;
456 Объявляет — const FKey& Key = EventArgs.Key;
457 Объявляет — FViewport* Viewport = EventArgs.Viewport;
459 Если (Key == EKeys::LeftMouseButton && EventArgs.Event == IE_Released)
461   Вызывает EventArgs.Viewport->Invalidate()
462   Записывает в bHandled значение true
464 Иначе
466   Если ((Key == EKeys::LeftMouseButton || Key == EKeys::RightMouseButton) && EventArgs.Event == IE_Pressed)
468     Объявляет — const int32 HitX = Viewport->GetMouseX();
469     Объявляет — const int32 HitY = Viewport->GetMouseY();
471     Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(HitX,HitY);
472     Если (HitResult)
474       Если (HitResult->IsA(HObject::StaticGetType()))
477         Объявляет — UObject* HitObject = ((HObject*)HitResult)->Object;
478         Если (HitObject)
481           Если (HitObject->IsA(AActor::StaticClass()))
484             Вызывает GEditor->GetSelectedActors()->DeselectAll()
485             Вызывает GEditor->GetSelectedActors()->Select(HitObject)
487           Иначе
490             Вызывает GEditor->GetSelectedObjects()->DeselectAll()
491             Вызывает GEditor->GetSelectedObjects()->Select(HitObject)
495           Вызывает UpdateSelectedPage(HitObject)
501     Вызывает Viewport->Invalidate()
503     Записывает в bHandled значение true
506   Иначе
506     Если (Key == EKeys::MouseScrollUp)
508       Вызывает ChangeViewportScrollBarPosition(Scroll_Down)
509       Записывает в bHandled значение true
512     Иначе
512       Если (Key == EKeys::MouseScrollDown)
514         Вызывает ChangeViewportScrollBarPosition(Scroll_Up)
515         Записывает в bHandled значение true
519 Возвращает bHandled
```

<a id="sym-1037083"></a>

## FFontEditorViewportClient::UpdateSelectedPage

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 522 · function

```
void FFontEditorViewportClient::UpdateSelectedPage(UObject * SelectedObject)
```

AST · строки 522–541

```
524 Объявляет — UFont* Font = FontEditorViewportPtr.Pin()->GetFontEditor().Pin()->GetFont();
527 Записывает в CurrentSelectedPage значение INDEX_NONE
530 Цикл — for (int32 Index = 0; Index < Font->Textures.Num() && CurrentSelectedPage == INDEX_NONE; Index++)
533   Если (Font->Textures[Index] == SelectedObject)
535     Записывает в CurrentSelectedPage значение Index
536     Выходит из ближайшего цикла или switch — break;
540 Вызывает FontEditorViewportPtr.Pin()->GetFontEditor().Pin()->SetSelectedPage(CurrentSelectedPage)
```

<a id="sym-1037084"></a>

## FFontEditorViewportClient::GetCurrentSelectedPage

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 543 · function

```
int32 FFontEditorViewportClient::GetCurrentSelectedPage() const
```

AST · строки 543–546

```
545 Возвращает CurrentSelectedPage
```

<a id="sym-1037085"></a>

## FFontEditorViewportClient::SetPreviewText

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 548 · function

```
void FFontEditorViewportClient::SetPreviewText(const FText & InPreviewText)
```

Выполняет присваивание PreviewText из InPreviewText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 548–551

```
550 Записывает в PreviewText значение InPreviewText
```

<a id="sym-1037086"></a>

## FFontEditorViewportClient::SetBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 553 · function

```
void FFontEditorViewportClient::SetBackgroundColor(const FColor & InBackgroundColor)
```

Выполняет присваивание BackgroundColor из InBackgroundColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–556

```
555 Записывает в BackgroundColor значение InBackgroundColor
```

<a id="sym-1037087"></a>

## FFontEditorViewportClient::GetBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 558 · function

```
const FColor & FFontEditorViewportClient::GetBackgroundColor() const
```

Границы Ctags · строки 558–561

```
560 Возвращает BackgroundColor
```

<a id="sym-1037088"></a>

## FFontEditorViewportClient::SetForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 563 · function

```
void FFontEditorViewportClient::SetForegroundColor(const FColor & InForegroundColor)
```

Выполняет присваивание ForegroundColor из InForegroundColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–566

```
565 Записывает в ForegroundColor значение InForegroundColor
```

<a id="sym-1037089"></a>

## FFontEditorViewportClient::GetForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 568 · function

```
const FColor & FFontEditorViewportClient::GetForegroundColor() const
```

Границы Ctags · строки 568–571

```
570 Возвращает ForegroundColor
```

<a id="sym-1037090"></a>

## FFontEditorViewportClient::SetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 573 · function

```
void FFontEditorViewportClient::SetPreviewFontScale(float InScale)
```

Выполняет присваивание DrawFontScale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 573–576

```
575 Записывает в DrawFontScale значение InScale
```

<a id="sym-1037091"></a>

## FFontEditorViewportClient::GetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 578 · function

```
float FFontEditorViewportClient::GetPreviewFontScale() const
```

AST · строки 578–581

```
580 Возвращает DrawFontScale
```

<a id="sym-1037092"></a>

## FFontEditorViewportClient::SetDrawFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 583 · function

```
void FFontEditorViewportClient::SetDrawFontMetrics(const bool InDrawFontMetrics)
```

Выполняет присваивание bDrawFontMetrics из InDrawFontMetrics. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 583–586

```
585 Записывает в bDrawFontMetrics значение InDrawFontMetrics
```

<a id="sym-1037093"></a>

## FFontEditorViewportClient::GetDrawFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 588 · function

```
bool FFontEditorViewportClient::GetDrawFontMetrics() const
```

AST · строки 588–591

```
590 Возвращает bDrawFontMetrics
```

<a id="sym-1037094"></a>

## FFontEditorViewportClient::GetViewportVerticalScrollBarRatio

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 593 · function

```
float FFontEditorViewportClient::GetViewportVerticalScrollBarRatio() const
```

AST · строки 593–618

```
595 Объявляет — float WidgetHeight = 1.0f;
596 Объявляет — float TextureHeight = 1.0f;
597 Если (FontEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
599   Объявляет — UFont* Font = FontEditorViewportPtr.Pin()->GetFontEditor().Pin()->GetFont();
601   Записывает в WidgetHeight значение (float)GetDPIUnscaledViewportSizeXY().Y
603   Цикл — for (int32 Idx = 0; Idx < Font->Textures.Num(); ++Idx)
605     Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Font->Textures[Idx]);
606     Если (RenderInfo != NULL && RenderInfo->Renderer != NULL)
608       Объявляет — uint32 Width, Height;
609       Вызывает RenderInfo->Renderer->GetThumbnailSize(Font->Textures[Idx], 1.0f, Width, Height)
610       Обновляет TextureHeight операцией += с Height
614   Обновляет TextureHeight операцией += с (Font->Textures.Num() - 1) * PageGap
617 Возвращает WidgetHeight / TextureHeight
```

<a id="sym-1037095"></a>

## FFontEditorViewportClient::GetViewportHorizontalScrollBarRatio

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 620 · function

```
float FFontEditorViewportClient::GetViewportHorizontalScrollBarRatio() const
```

AST · строки 620–643

```
622 Объявляет — uint32 Width = 1;
623 Объявляет — float WidgetWidth = 1.0f;
624 Если (FontEditorViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
626   Объявляет — UFont* Font = FontEditorViewportPtr.Pin()->GetFontEditor().Pin()->GetFont();
627   Объявляет — uint32 Height = 1;
629   Записывает в WidgetWidth значение (float)GetDPIUnscaledViewportSizeXY().X
631   Если (Font->Textures.Num())
633     Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Font->Textures[0]);
634     Если (RenderInfo != NULL && RenderInfo->Renderer != NULL)
636       Вызывает RenderInfo->Renderer->GetThumbnailSize(Font->Textures[0], 1.0f, Width, Height)
642 Возвращает WidgetWidth / Width
```

<a id="sym-1037096"></a>

## FFontEditorViewportClient::GetDPIUnscaledViewportSizeXY

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 645 · function

```
FIntPoint FFontEditorViewportClient::GetDPIUnscaledViewportSizeXY() const
```

AST · строки 645–650

```
647 Объявляет — const FIntPoint SizeXY = FontEditorViewportPtr.Pin()->GetViewport()->GetSizeXY();
648 Объявляет — const float DPIScale = GetDPIScale();
649 Возвращает FIntPoint(FMath::TruncToInt32(SizeXY.X / DPIScale), FMath::TruncToInt32(SizeXY.Y / DPIScale))
```

<a id="sym-1037097"></a>

## FFontEditorViewportClient::UpdateViewportClientWindowDPIScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 652 · function

```
float FFontEditorViewportClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 652–665

```
654 Объявляет — float DPIScale = 1.f;
655 Если (FontEditorViewportPtr.IsValid())
657   Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(FontEditorViewportPtr.Pin().ToSharedRef());
658   Если (WidgetWindow.IsValid())
660     Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
664 Возвращает DPIScale
```

<a id="sym-1037098"></a>

## FFontEditorViewportClient::UpdateScrollBars

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 667 · function

```
void FFontEditorViewportClient::UpdateScrollBars()
```

AST · строки 667–700

```
669 Если (FontEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid() && FontEditorViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
671   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
672   Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
673   Объявляет — float VDistFromBottom = FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
674   Объявляет — float HDistFromBottom = FontEditorViewportPtr.Pin()->GetHorizontalScrollBar()->DistanceFromBottom();
676   Если (VRatio < 1.0f)
678     Если (VDistFromBottom < 1.0f)
680       Вызывает FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->SetState(FMath::Clamp(1.0f - VRatio - VDistFromBottom, 0.0f, 1.0f), VRatio)
682     Иначе
684       Вызывает FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->SetState(0.0f, VRatio)
688   Если (HRatio < 1.0f)
690     Если (HDistFromBottom < 1.0f)
692       Вызывает FontEditorViewportPtr.Pin()->GetHorizontalScrollBar()->SetState(FMath::Clamp(1.0f - HRatio - HDistFromBottom, 0.0f, 1.0f), HRatio)
694     Иначе
696       Вызывает FontEditorViewportPtr.Pin()->GetHorizontalScrollBar()->SetState(0.0f, HRatio)
```

<a id="sym-1037099"></a>

## FFontEditorViewportClient::ChangeViewportScrollBarPosition

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 702 · function

```
void FFontEditorViewportClient::ChangeViewportScrollBarPosition(EScrollDirection Direction)
```

AST · строки 702–721

```
704 Если (FontEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
706   Объявляет — float Ratio = GetViewportVerticalScrollBarRatio();
707   Объявляет — float DistFromBottom = FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
708   Объявляет — float OneMinusRatio = 1.0f - Ratio;
709   Объявляет — float Diff = 0.1f * OneMinusRatio;
711   Если (Direction == Scroll_Down)
713     Обновляет Diff операцией *= с -1.0f
716   Вызывает FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->SetState(FMath::Clamp(OneMinusRatio - DistFromBottom + Diff, 0.0f, OneMinusRatio), Ratio)
718   Вызывает FontEditorViewportPtr.Pin()->GetViewport()->Invalidate()
719   Вызывает FontEditorViewportPtr.Pin()->GetViewport()->InvalidateDisplay()
```

<a id="sym-1037100"></a>

## FFontEditorViewportClient::GetViewportScrollBarPositions

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 723 · function

```
FVector2D FFontEditorViewportClient::GetViewportScrollBarPositions() const
```

AST · строки 723–776

```
725 Объявляет — FVector2D Positions = FVector2D::ZeroVector;
726 Если (FontEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid() && FontEditorViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
728   Объявляет — UFont* Font = FontEditorViewportPtr.Pin()->GetFontEditor().Pin()->GetFont();
729   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
730   Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
731   Объявляет — float VDistFromBottom = FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
732   Объявляет — float HDistFromBottom = FontEditorViewportPtr.Pin()->GetHorizontalScrollBar()->DistanceFromBottom();
734   Если ((FontEditorViewportPtr.Pin()->GetVerticalScrollBar()->GetVisibility() == EVisibility::Visible) && VDistFromBottom < 1.0f)
736     Объявляет — float TextureHeight = 0.0f;
737     Цикл — for (int32 Idx = 0; Idx < Font->Textures.Num(); ++Idx)
739       Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Font->Textures[Idx]);
740       Если (RenderInfo != NULL && RenderInfo->Renderer != NULL)
742         Объявляет — uint32 Width, Height;
743         Вызывает RenderInfo->Renderer->GetThumbnailSize(Font->Textures[Idx], 1.0f, Width, Height)
744         Обновляет TextureHeight операцией += с Height
748     Обновляет TextureHeight операцией += с (Font->Textures.Num() - 1) * PageGap
750     Записывает в Positions.Y значение FMath::Clamp(1.0f - VRatio - VDistFromBottom, 0.0f, 1.0f) * TextureHeight
752   Иначе
754     Записывает в Positions.Y значение 0.0f
757   Если ((FontEditorViewportPtr.Pin()->GetHorizontalScrollBar()->GetVisibility() == EVisibility::Visible) && HDistFromBottom < 1.0f)
759     Объявляет — uint32 Width = 0;
760     Объявляет — uint32 Height = 0;
761     Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Font->Textures[0]);
762     Если (RenderInfo != NULL && RenderInfo->Renderer != NULL)
764       Вызывает RenderInfo->Renderer->GetThumbnailSize(Font->Textures[0], 1.0f, Width, Height)
767     Записывает в Positions.X значение FMath::Clamp(1.0f - HRatio - HDistFromBottom, 0.0f, 1.0f) * Width
769   Иначе
771     Записывает в Positions.X значение 0.0f
775 Возвращает Positions
```

<a id="sym-1037101"></a>

## FFontEditorViewportClient::HandleWindowDPIScaleChanged

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 779 · function

```
void FFontEditorViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> Window)
```

AST · строки 779–786

```
781 Вызывает RequestUpdateDPIScale()
782 Если (FontEditorViewportPtr.IsValid())
784   Вызывает FontEditorViewportPtr.Pin()->RefreshViewport()
```

<a id="sym-1037102"></a>

## SFontEditorViewport::~SFontEditorViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 788 · function

```
SFontEditorViewport::~SFontEditorViewport()
```

AST · строки 788–791

```
789 Пустое тело функции.
```

<a id="sym-1037103"></a>

## SFontEditorViewport::Construct

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 793 · function

```
void SFontEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 793–839

```
795 Записывает в FontEditorPtr значение InArgs._FontEditor
796 Записывает в bIsPreview значение InArgs._IsPreview
798 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ShowEffectWhenDisabled(false) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(FontViewportVerticalScrollBar, SScrollBar) .Visibility(this, &SFontEditorViewport::GetViewportVerticalScrollBarVisibility) .OnUserScrolled(this, &SFontEditorViewport::OnViewportVerticalScrollBarScrolled) ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FontViewportHorizontalScrollBar, SScrollBar) .Orientation( Orient_Horizontal ) .Visibility(this, &SFontEditorViewport::GetViewportHorizontalScrollBarVisibility) .OnUserScrolled(this, &SFontEditorViewport::OnViewportHorizontalScrollBarScrolled) ] ]
836 Записывает в ViewportClient значение MakeShareable(new FFontEditorViewportClient(SharedThis(this)))
838 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
```

<a id="sym-1037104"></a>

## SFontEditorViewport::RefreshViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 841 · function

```
void SFontEditorViewport::RefreshViewport()
```

Передаёт управление Viewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает Viewport->Invalidate()
```

<a id="sym-1037105"></a>

## SFontEditorViewport::GetCurrentSelectedPage

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 846 · function

```
int32 SFontEditorViewport::GetCurrentSelectedPage() const
```

AST · строки 846–854

```
848 Если (ViewportClient.IsValid())
850   Возвращает ViewportClient->GetCurrentSelectedPage()
853 Возвращает INDEX_NONE
```

<a id="sym-1037106"></a>

## SFontEditorViewport::SetPreviewText

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 856 · function

```
void SFontEditorViewport::SetPreviewText(const FText & PreviewText)
```

AST · строки 856–864

```
858 Если (ViewportClient.IsValid())
860   Вызывает ViewportClient->SetPreviewText(PreviewText)
862   Вызывает RefreshViewport()
```

<a id="sym-1037107"></a>

## SFontEditorViewport::SetPreviewBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 866 · function

```
void SFontEditorViewport::SetPreviewBackgroundColor(const FColor & BackgroundColor)
```

AST · строки 866–874

```
868 Если (ViewportClient.IsValid())
870   Вызывает ViewportClient->SetBackgroundColor(BackgroundColor)
872   Вызывает RefreshViewport()
```

<a id="sym-1037108"></a>

## SFontEditorViewport::GetPreviewBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 876 · function

```
const FColor & SFontEditorViewport::GetPreviewBackgroundColor() const
```

Границы Ctags · строки 876–884

```
878 Если (ViewportClient.IsValid())
880   Возвращает ViewportClient->GetBackgroundColor()
883 Возвращает FColor::Black
```

<a id="sym-1037109"></a>

## SFontEditorViewport::SetPreviewForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 886 · function

```
void SFontEditorViewport::SetPreviewForegroundColor(const FColor & InForegroundColor)
```

AST · строки 886–894

```
888 Если (ViewportClient.IsValid())
890   Вызывает ViewportClient->SetForegroundColor(InForegroundColor)
892   Вызывает RefreshViewport()
```

<a id="sym-1037110"></a>

## SFontEditorViewport::GetPreviewForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 896 · function

```
const FColor & SFontEditorViewport::GetPreviewForegroundColor() const
```

Границы Ctags · строки 896–904

```
898 Если (ViewportClient.IsValid())
900   Возвращает ViewportClient->GetForegroundColor()
903 Возвращает FColor::White
```

<a id="sym-1037111"></a>

## SFontEditorViewport::SetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 906 · function

```
void SFontEditorViewport::SetPreviewFontScale(float InScale)
```

AST · строки 906–914

```
908 Если (ViewportClient.IsValid())
910   Вызывает ViewportClient->SetPreviewFontScale(InScale)
912   Вызывает RefreshViewport()
```

<a id="sym-1037112"></a>

## SFontEditorViewport::GetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 916 · function

```
float SFontEditorViewport::GetPreviewFontScale() const
```

AST · строки 916–924

```
918 Если (ViewportClient.IsValid())
920   Возвращает ViewportClient->GetPreviewFontScale()
923 Возвращает 1.0f
```

<a id="sym-1037113"></a>

## SFontEditorViewport::SetPreviewFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 926 · function

```
void SFontEditorViewport::SetPreviewFontMetrics(const bool InDrawFontMetrics)
```

AST · строки 926–934

```
928 Если (ViewportClient.IsValid())
930   Вызывает ViewportClient->SetDrawFontMetrics(InDrawFontMetrics)
932   Вызывает RefreshViewport()
```

<a id="sym-1037114"></a>

## SFontEditorViewport::GetPreviewFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 936 · function

```
bool SFontEditorViewport::GetPreviewFontMetrics() const
```

AST · строки 936–944

```
938 Если (ViewportClient.IsValid())
940   Возвращает ViewportClient->GetDrawFontMetrics()
943 Возвращает false
```

<a id="sym-1037115"></a>

## SFontEditorViewport::GetFontEditor

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 946 · function

```
TWeakPtr<IFontEditor> SFontEditorViewport::GetFontEditor() const
```

AST · строки 946–949

```
948 Возвращает FontEditorPtr
```

<a id="sym-1037116"></a>

## SFontEditorViewport::IsPreviewViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 951 · function

```
bool SFontEditorViewport::IsPreviewViewport() const
```

AST · строки 951–954

```
953 Возвращает bIsPreview
```

<a id="sym-1037117"></a>

## SFontEditorViewport::GetViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 956 · function

```
TSharedPtr<FSceneViewport> SFontEditorViewport::GetViewport() const
```

AST · строки 956–959

```
958 Возвращает Viewport
```

<a id="sym-1037118"></a>

## SFontEditorViewport::GetViewportWidget

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 961 · function

```
TSharedPtr<SViewport> SFontEditorViewport::GetViewportWidget() const
```

AST · строки 961–964

```
963 Возвращает ViewportWidget
```

<a id="sym-1037119"></a>

## SFontEditorViewport::GetVerticalScrollBar

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 966 · function

```
TSharedPtr<SScrollBar> SFontEditorViewport::GetVerticalScrollBar() const
```

AST · строки 966–969

```
968 Возвращает FontViewportVerticalScrollBar
```

<a id="sym-1037120"></a>

## SFontEditorViewport::GetHorizontalScrollBar

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 971 · function

```
TSharedPtr<SScrollBar> SFontEditorViewport::GetHorizontalScrollBar() const
```

AST · строки 971–974

```
973 Возвращает FontViewportHorizontalScrollBar
```

<a id="sym-1037121"></a>

## SFontEditorViewport::GetViewportVerticalScrollBarVisibility

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 976 · function

```
EVisibility SFontEditorViewport::GetViewportVerticalScrollBarVisibility() const
```

AST · строки 976–979

```
978 Возвращает (!bIsPreview && (ViewportClient->GetViewportVerticalScrollBarRatio() < 1.0f))? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-1037122"></a>

## SFontEditorViewport::GetViewportHorizontalScrollBarVisibility

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 981 · function

```
EVisibility SFontEditorViewport::GetViewportHorizontalScrollBarVisibility() const
```

AST · строки 981–984

```
983 Возвращает (!bIsPreview && (ViewportClient->GetViewportHorizontalScrollBarRatio() < 1.0f))? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-1037123"></a>

## SFontEditorViewport::OnViewportVerticalScrollBarScrolled

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 986 · function

```
void SFontEditorViewport::OnViewportVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 986–993

```
988 Объявляет — float Ratio = ViewportClient->GetViewportVerticalScrollBarRatio();
989 Объявляет — float MaxOffset = (Ratio < 1.0f)? 1.0f - Ratio: 0.0f;
990 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
991 Вызывает FontViewportVerticalScrollBar->SetState(InScrollOffsetFraction, Ratio)
992 Вызывает RefreshViewport()
```

<a id="sym-1037124"></a>

## SFontEditorViewport::OnViewportHorizontalScrollBarScrolled

Source/Editor/FontEditor/Private/SFontEditorViewport.cpp, строка 995 · function

```
void SFontEditorViewport::OnViewportHorizontalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 995–1002

```
997 Объявляет — float Ratio = ViewportClient->GetViewportHorizontalScrollBarRatio();
998 Объявляет — float MaxOffset = (Ratio < 1.0f)? 1.0f - Ratio: 0.0f;
999 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
1000 Вызывает FontViewportHorizontalScrollBar->SetState(InScrollOffsetFraction, Ratio)
1001 Вызывает RefreshViewport()
```

<a id="sym-1037125"></a>

## SFontEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 26 · function

```
SFontEditorViewport::SLATE_BEGIN_ARGS(SFontEditorViewport)
```

AST · строки 26–28

```
27 Инициализирует — : _IsPreview(false)
28 Пустое тело функции.
```

<a id="sym-1037126"></a>

## SFontEditorViewport::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 30 · prototype

```
SFontEditorViewport::SLATE_ARGUMENT(TWeakPtr<IFontEditor>,FontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1037127"></a>

## SFontEditorViewport::Construct

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 38 · prototype

```
void SFontEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037103)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1037128"></a>

## SFontEditorViewport::RefreshViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 41 · prototype

```
void SFontEditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037104)

Комментарий исходника

```
Refreshes the viewport
```

<a id="sym-1037129"></a>

## SFontEditorViewport::GetCurrentSelectedPage

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 44 · prototype

```
int32 SFontEditorViewport::GetCurrentSelectedPage() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037105)

Комментарий исходника

```
Accessors
```

<a id="sym-1037130"></a>

## SFontEditorViewport::SetPreviewText

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 45 · prototype

```
void SFontEditorViewport::SetPreviewText(const FText & PreviewText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037106)

<a id="sym-1037131"></a>

## SFontEditorViewport::SetPreviewBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 46 · prototype

```
void SFontEditorViewport::SetPreviewBackgroundColor(const FColor & BackgroundColor)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037107)

<a id="sym-1037132"></a>

## SFontEditorViewport::GetPreviewBackgroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 47 · prototype

```
const FColor & SFontEditorViewport::GetPreviewBackgroundColor() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037108)

<a id="sym-1037133"></a>

## SFontEditorViewport::SetPreviewForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 48 · prototype

```
void SFontEditorViewport::SetPreviewForegroundColor(const FColor & ForgroundColor)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037109)

<a id="sym-1037134"></a>

## SFontEditorViewport::GetPreviewForegroundColor

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 49 · prototype

```
const FColor & SFontEditorViewport::GetPreviewForegroundColor() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037110)

<a id="sym-1037135"></a>

## SFontEditorViewport::SetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 50 · prototype

```
void SFontEditorViewport::SetPreviewFontScale(float InScale)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037111)

<a id="sym-1037136"></a>

## SFontEditorViewport::GetPreviewFontScale

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 51 · prototype

```
float SFontEditorViewport::GetPreviewFontScale() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037112)

<a id="sym-1037137"></a>

## SFontEditorViewport::SetPreviewFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 52 · prototype

```
void SFontEditorViewport::SetPreviewFontMetrics(const bool InDrawFontMetrics)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037113)

<a id="sym-1037138"></a>

## SFontEditorViewport::GetPreviewFontMetrics

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 53 · prototype

```
bool SFontEditorViewport::GetPreviewFontMetrics() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037114)

<a id="sym-1037139"></a>

## SFontEditorViewport::GetFontEditor

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 54 · prototype

```
TWeakPtr<IFontEditor> SFontEditorViewport::GetFontEditor() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037115)

<a id="sym-1037140"></a>

## SFontEditorViewport::IsPreviewViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 55 · prototype

```
bool SFontEditorViewport::IsPreviewViewport() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037116)

<a id="sym-1037141"></a>

## SFontEditorViewport::GetViewport

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 56 · prototype

```
TSharedPtr<FSceneViewport> SFontEditorViewport::GetViewport() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037117)

<a id="sym-1037142"></a>

## SFontEditorViewport::GetViewportWidget

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 57 · prototype

```
TSharedPtr<SViewport> SFontEditorViewport::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037118)

<a id="sym-1037143"></a>

## SFontEditorViewport::GetVerticalScrollBar

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 58 · prototype

```
TSharedPtr<SScrollBar> SFontEditorViewport::GetVerticalScrollBar() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037119)

<a id="sym-1037144"></a>

## SFontEditorViewport::GetHorizontalScrollBar

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 59 · prototype

```
TSharedPtr<SScrollBar> SFontEditorViewport::GetHorizontalScrollBar() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037120)

<a id="sym-1037145"></a>

## SFontEditorViewport::GetViewportVerticalScrollBarVisibility

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 63 · prototype

```
EVisibility SFontEditorViewport::GetViewportVerticalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037121)

Комментарий исходника

```
Returns the visibility of the viewport scrollbars
```

<a id="sym-1037146"></a>

## SFontEditorViewport::GetViewportHorizontalScrollBarVisibility

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 64 · prototype

```
EVisibility SFontEditorViewport::GetViewportHorizontalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037122)

<a id="sym-1037147"></a>

## SFontEditorViewport::OnViewportVerticalScrollBarScrolled

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 67 · prototype

```
void SFontEditorViewport::OnViewportVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037123)

Комментарий исходника

```
Called when the viewport scrollbars are scrolled
```

<a id="sym-1037148"></a>

## SFontEditorViewport::OnViewportHorizontalScrollBarScrolled

Source/Editor/FontEditor/Private/SFontEditorViewport.h, строка 68 · prototype

```
void SFontEditorViewport::OnViewportHorizontalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037124)

<a id="sym-1037149"></a>

## IFontEditorModule::CreateFontEditor

Source/Editor/FontEditor/Public/FontEditorModule.h, строка 30 · prototype

```
TSharedRef<IFontEditor> IFontEditorModule::CreateFontEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UFont * Font)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037150"></a>

## IFontEditorModule::CreateFontFaceEditor

Source/Editor/FontEditor/Public/FontEditorModule.h, строка 33 · prototype

```
TSharedRef<IFontFaceEditor> IFontEditorModule::CreateFontFaceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UFontFace * FontFace)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037151"></a>

## IFontEditor::GetFont

Source/Editor/FontEditor/Public/IFontEditor.h, строка 18 · prototype

```
UFont * IFontEditor::GetFont() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037152"></a>

## IFontEditor::SetSelectedPage

Source/Editor/FontEditor/Public/IFontEditor.h, строка 21 · prototype

```
void IFontEditor::SetSelectedPage(int32 PageIdx)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037153"></a>

## IFontEditor::RefreshPreview

Source/Editor/FontEditor/Public/IFontEditor.h, строка 24 · prototype

```
void IFontEditor::RefreshPreview()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037154"></a>

## IFontFaceEditor::GetFontFace

Source/Editor/FontEditor/Public/IFontFaceEditor.h, строка 18 · prototype

```
UFontFace * IFontFaceEditor::GetFontFace() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037155"></a>

## IFontFaceEditor::RefreshPreview

Source/Editor/FontEditor/Public/IFontFaceEditor.h, строка 21 · prototype

```
void IFontFaceEditor::RefreshPreview()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1037156"></a>

## UDefaultTemplateProjectDefs::GeneratesCode

Source/Editor/GameProjectGeneration/Classes/DefaultTemplateProjectDefs.h, строка 23 · prototype

```
UE_API bool UDefaultTemplateProjectDefs::GeneratesCode(const FString & ProjectTemplatePath) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037192)

<a id="sym-1037157"></a>

## UDefaultTemplateProjectDefs::IsClassRename

Source/Editor/GameProjectGeneration/Classes/DefaultTemplateProjectDefs.h, строка 25 · prototype

```
UE_API bool UDefaultTemplateProjectDefs::IsClassRename(const FString & DestFilename,const FString & SrcFilename,const FString & FileExtension) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037193)

<a id="sym-1037158"></a>

## UDefaultTemplateProjectDefs::AddConfigValues

Source/Editor/GameProjectGeneration/Classes/DefaultTemplateProjectDefs.h, строка 27 · prototype

```
UE_API void UDefaultTemplateProjectDefs::AddConfigValues(TArray<FTemplateConfigValue> & ConfigValuesToSet,const FString & TemplateName,const FString & ProjectName,bool bShouldGenerateCode) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037194)

<a id="sym-1037159"></a>

## FTemplateConfigValue::FTemplateConfigValue

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 29 · prototype

```
FTemplateConfigValue::FTemplateConfigValue(const FString & InFile,const FString & InSection,const FString & InKey,const FString & InValue,bool InShouldReplaceExistingValue)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037769)

<a id="sym-1037160"></a>

## FLocalizedTemplateString::GetLocalizedText

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 74 · prototype

```
FText FLocalizedTemplateString::GetLocalizedText(const TArray<FLocalizedTemplateString> & LocalizedStrings)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037764)

Комментарий исходника

```
Find a text value for the current locale (or fallback to English) from the given array of localized strings.
```

<a id="sym-1037161"></a>

## FTemplateVariant::GetDisplayNameText

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 96 · prototype

```
FText FTemplateVariant::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037767)

Комментарий исходника

```
Returns the display name for the current culture, or English if the current culture has no translation
```

<a id="sym-1037162"></a>

## FTemplateVariant::GetLocalizedDescription

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 99 · prototype

```
FText FTemplateVariant::GetLocalizedDescription() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037768)

Комментарий исходника

```
Returns the display name for the current culture, or English if the current culture has no translation
```

<a id="sym-1037163"></a>

## UTemplateProjectDefs::FixupStrings

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 197 · prototype

```
void UTemplateProjectDefs::FixupStrings(const FString & TemplateName,const FString & ProjectName)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037771)

Комментарий исходника

```
Fixes up all strings in this definitions object to replace \%TEMPLATENAME\% with the supplied template name and \%PROJECTNAME\% with the supplied project name
```

<a id="sym-1037164"></a>

## UTemplateProjectDefs::GetDisplayNameText

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 200 · prototype

```
FText UTemplateProjectDefs::GetDisplayNameText()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037772)

Комментарий исходника

```
Returns the display name for the current culture, or English if the current culture has no translation
```

<a id="sym-1037165"></a>

## UTemplateProjectDefs::GetLocalizedDescription

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 203 · prototype

```
FText UTemplateProjectDefs::GetLocalizedDescription()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037773)

Комментарий исходника

```
Returns the display name for the current culture, or English if the current culture has no translation
```

<a id="sym-1037166"></a>

## UTemplateProjectDefs::FindVariant

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 206 · prototype

```
const FTemplateVariant * UTemplateProjectDefs::FindVariant(FName VariantName) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037774)

Комментарий исходника

```
Finds a Variant with the given name, returns null if not found
```

<a id="sym-1037167"></a>

## UTemplateProjectDefs::GeneratesCode

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 209 · function

```
bool UTemplateProjectDefs::GeneratesCode(const FString & ProjectTemplatePath) const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 209–212

```
212 Возвращает false
```

<a id="sym-1037168"></a>

## UTemplateProjectDefs::AddConfigValues

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 215 · function

```
void UTemplateProjectDefs::AddConfigValues(TArray<FTemplateConfigValue> & ConfigValuesToSet,const FString & TemplateName,const FString & ProjectName,bool bShouldGenerateCode) const
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1037169"></a>

## UTemplateProjectDefs::PreGenerateProject

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 218 · function

```
bool UTemplateProjectDefs::PreGenerateProject(const FString & DestFolder,const FString & SrcFolder,const FString & NewProjectFile,const FString & TemplateFile,bool bShouldGenerateCode,FText & OutFailReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–218

```
218 Возвращает true
```

<a id="sym-1037170"></a>

## UTemplateProjectDefs::PostGenerateProject

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 221 · function

```
bool UTemplateProjectDefs::PostGenerateProject(const FString & DestFolder,const FString & SrcFolder,const FString & NewProjectFile,const FString & TemplateFile,bool bShouldGenerateCode,FText & OutFailReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-1037171"></a>

## UTemplateProjectDefs::FixString

Source/Editor/GameProjectGeneration/Classes/TemplateProjectDefs.h, строка 224 · prototype

```
void UTemplateProjectDefs::FixString(FString & InOutStringToFix,const FString & TemplateName,const FString & ProjectName)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037776)

<a id="sym-1037172"></a>

## UClassTemplate::GetDirectory

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 26 · function

```
FString UClassTemplate::GetDirectory() const
```

Возвращает результат UClassTemplateEditorSubsystem::GetEngineTemplateDirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UClassTemplateEditorSubsystem::GetEngineTemplateDirectory()
```

<a id="sym-1037173"></a>

## UClassTemplate::GetFilename

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 31 · function

```
FString UClassTemplate::GetFilename() const
```

AST · строки 31–39

```
33 Если (GeneratedBaseClass)
35   Возвращает GeneratedBaseClass->GetName()
38 Возвращает *GetName()
```

<a id="sym-1037174"></a>

## UClassTemplate::GetHeaderFilename

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 41 · function

```
FString UClassTemplate::GetHeaderFilename() const
```

AST · строки 41–45

```
43 Объявляет — static const FString Extension = TEXT(".h.template");
44 Возвращает GetFilename() + Extension
```

<a id="sym-1037175"></a>

## UClassTemplate::GetSourceFilename

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 47 · function

```
FString UClassTemplate::GetSourceFilename() const
```

AST · строки 47–51

```
49 Объявляет — static const FString Extension = TEXT(".cpp.template");
50 Возвращает GetFilename() + Extension
```

<a id="sym-1037176"></a>

## UClassTemplate::ReadHeader

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 53 · function

```
bool UClassTemplate::ReadHeader(FString & OutHeaderFileText,FText & OutFailReason) const
```

AST · строки 53–67

```
55 Объявляет — const FString Dir = GetDirectory();
56 Объявляет — const FString FilePath = Dir / GetHeaderFilename();
58 Если (!FFileHelper::LoadFileToString(OutHeaderFileText, *FilePath))
60   Объявляет — FFormatNamedArguments Args;
61   Вызывает Args.Add(TEXT("FilePath"), FText::FromString(FilePath))
62   Записывает в OutFailReason значение FText::Format(LOCTEXT("ReadClassTemplateFailure_FailedToReadTemplateHeaderFile", "Failed to read template source file \"{FilePath}\""), Args)
63   Возвращает false
66 Возвращает true
```

<a id="sym-1037177"></a>

## UClassTemplate::ReadSource

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 69 · function

```
bool UClassTemplate::ReadSource(FString & OutSourceFileText,FText & OutFailReason) const
```

AST · строки 69–83

```
71 Объявляет — const FString Dir = GetDirectory();
72 Объявляет — const FString FilePath = Dir / GetSourceFilename();
74 Если (!FFileHelper::LoadFileToString(OutSourceFileText, *FilePath))
76   Объявляет — FFormatNamedArguments Args;
77   Вызывает Args.Add(TEXT("FilePath"), FText::FromString(FilePath))
78   Записывает в OutFailReason значение FText::Format(LOCTEXT("ReadClassTemplateFailure_FailedToReadTemplateSourceFile", "Failed to read template source file \"{FilePath}\""), Args)
79   Возвращает false
82 Возвращает true
```

<a id="sym-1037178"></a>

## UClassTemplate::BeginDestroy

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 85 · function

```
void UClassTemplate::BeginDestroy()
```

AST · строки 85–96

```
87 Если (GEditor)
89   Если (UClassTemplateEditorSubsystem* TemplateSubsystem = GEditor->GetEditorSubsystem<UClassTemplateEditorSubsystem>())
91     Вызывает TemplateSubsystem->Unregister(this)
95 Вызывает Super::BeginDestroy()
```

<a id="sym-1037179"></a>

## UClassTemplate::GetGeneratedBaseClass

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 98 · function

```
const UClass * UClassTemplate::GetGeneratedBaseClass() const
```

AST · строки 98–101

```
100 Возвращает GeneratedBaseClass
```

<a id="sym-1037180"></a>

## UClassTemplate::SetGeneratedBaseClass

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 103 · function

```
void UClassTemplate::SetGeneratedBaseClass(UClass * InClass)
```

AST · строки 103–123

```
105 Записывает в GeneratedBaseClass значение InClass
107 Объявляет — const UClass* Class = GetClass();
108 Вызывает check(Class)
110 Объявляет — const bool bIsAbstract = Class->HasAnyClassFlags(CLASS_Abstract);
111 Если (GEditor && !bIsAbstract)
113   Если (UClassTemplateEditorSubsystem* TemplateSubsystem = GEditor->GetEditorSubsystem<UClassTemplateEditorSubsystem>())
115     Если (TemplateSubsystem->ContainsClassTemplate(GeneratedBaseClass))
117       Вызывает TemplateSubsystem->Unregister(this)
120     Вызывает TemplateSubsystem->Register(this)
```

<a id="sym-1037181"></a>

## UPluginClassTemplate::GetDirectory

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 125 · function

```
FString UPluginClassTemplate::GetDirectory() const
```

AST · строки 125–134

```
127 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
128 Если (Plugin.IsValid())
130   Возвращает Plugin->GetContentDir() / TEXT("Templates")
133 Возвращает UClassTemplate::GetDirectory()
```

<a id="sym-1037182"></a>

## UClassTemplateEditorSubsystem::UClassTemplateEditorSubsystem

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 136 · function

```
UClassTemplateEditorSubsystem::UClassTemplateEditorSubsystem()
```

AST · строки 136–140

```
137 Инициализирует — : UEditorSubsystem()
139 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UClassTemplateEditorSubsystem::RegisterTemplates)
```

<a id="sym-1037183"></a>

## UClassTemplateEditorSubsystem::Deinitialize

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 142 · function

```
void UClassTemplateEditorSubsystem::Deinitialize()
```

AST · строки 142–146

```
144 Вызывает TemplateRegistry.Reset()
145 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-1037184"></a>

## UClassTemplateEditorSubsystem::Initialize

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 148 · function

```
void UClassTemplateEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление RegisterTemplates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает RegisterTemplates()
```

<a id="sym-1037185"></a>

## UClassTemplateEditorSubsystem::RegisterTemplates

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 153 · function

```
void UClassTemplateEditorSubsystem::RegisterTemplates()
```

AST · строки 153–163

```
155 Цикл — for (TObjectIterator<UClass> It; It; ++It)
157   Если (It->IsChildOf(UClassTemplate::StaticClass()) && !It->HasAnyClassFlags(CLASS_Abstract))
159     Объявляет — const UClassTemplate* ClassTemplate = Cast<const UClassTemplate>((*It)->GetDefaultObject());
160     Вызывает Register(ClassTemplate)
```

<a id="sym-1037186"></a>

## UClassTemplateEditorSubsystem::Register

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 165 · function

```
void UClassTemplateEditorSubsystem::Register(const UClassTemplate * InClassTemplate)
```

AST · строки 165–182

```
167 Если (!ensure(InClassTemplate))
169   Завершает вызов без значения
172 Объявляет — TWeakObjectPtr<const UClassTemplate> ClassTemplate = InClassTemplate;
173 Объявляет — TWeakObjectPtr<const UClass> GeneratedBaseClass = ClassTemplate->GetGeneratedBaseClass();
174 Если (ensure(GeneratedBaseClass.IsValid()))
176   Объявляет — const bool bIsRegistered = TemplateRegistry.Contains(GeneratedBaseClass);
177   Если (!bIsRegistered)
179     Вызывает TemplateRegistry.Add(GeneratedBaseClass, ClassTemplate)
```

<a id="sym-1037187"></a>

## UClassTemplateEditorSubsystem::Unregister

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 184 · function

```
bool UClassTemplateEditorSubsystem::Unregister(const UClassTemplate * InClassTemplate)
```

AST · строки 184–193

```
186 Если (!ensure(InClassTemplate))
188   Возвращает false
191 Объявляет — TWeakObjectPtr<const UClass> Class = InClassTemplate->GetGeneratedBaseClass();
192 Возвращает TemplateRegistry.Remove(Class) > 0
```

<a id="sym-1037188"></a>

## UClassTemplateEditorSubsystem::ContainsClassTemplate

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 195 · function

```
bool UClassTemplateEditorSubsystem::ContainsClassTemplate(const UClass * InClass) const
```

AST · строки 195–199

```
197 Объявляет — const TWeakObjectPtr<const UClass> ClassPtr = MakeWeakObjectPtr(InClass);
198 Возвращает TemplateRegistry.Contains(ClassPtr)
```

<a id="sym-1037189"></a>

## UClassTemplateEditorSubsystem::FindClassTemplate

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 201 · function

```
const UClassTemplate * UClassTemplateEditorSubsystem::FindClassTemplate(const UClass * InClass) const
```

AST · строки 201–205

```
203 Объявляет — const TWeakObjectPtr<const UClass> ClassPtr = MakeWeakObjectPtr(InClass);
204 Возвращает TemplateRegistry.FindRef(ClassPtr).Get()
```

<a id="sym-1037190"></a>

## UClassTemplateEditorSubsystem::GetEngineTemplateDirectory

Source/Editor/GameProjectGeneration/Private/ClassTemplateEditorSubsystem.cpp, строка 207 · function

```
FString UClassTemplateEditorSubsystem::GetEngineTemplateDirectory()
```

AST · строки 207–210

```
209 Возвращает FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Templates")
```

<a id="sym-1037191"></a>

## UDefaultTemplateProjectDefs::UDefaultTemplateProjectDefs

Source/Editor/GameProjectGeneration/Private/DefaultTemplateProjectDefs.cpp, строка 14 · function

```
UDefaultTemplateProjectDefs::UDefaultTemplateProjectDefs(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1037192"></a>

## UDefaultTemplateProjectDefs::GeneratesCode

Source/Editor/GameProjectGeneration/Private/DefaultTemplateProjectDefs.cpp, строка 19 · function

```
bool UDefaultTemplateProjectDefs::GeneratesCode(const FString & ProjectTemplatePath) const
```

AST · строки 19–24

```
22 Объявляет — const FString SourceFolder = (ProjectTemplatePath / TEXT("Source"));
23 Возвращает IFileManager::Get().DirectoryExists(*SourceFolder)
```

<a id="sym-1037193"></a>

## UDefaultTemplateProjectDefs::IsClassRename

Source/Editor/GameProjectGeneration/Private/DefaultTemplateProjectDefs.cpp, строка 26 · function

```
bool UDefaultTemplateProjectDefs::IsClassRename(const FString & DestFilename,const FString & SrcFilename,const FString & FileExtension) const
```

AST · строки 26–46

```
29 Вызывает check(FPaths::GetBaseFilename(SrcFilename) != FPaths::GetBaseFilename(DestFilename))
32 Если (FileExtension == TEXT("h"))
34   Объявляет — FString FileContents;
35   Если (ensure(FFileHelper::LoadFileToString(FileContents, *DestFilename)))
38     Если (FileContents.Contains(TEXT(".generated.h\""), ESearchCase::IgnoreCase))
40       Возвращает true
45 Возвращает false
```

<a id="sym-1037194"></a>

## UDefaultTemplateProjectDefs::AddConfigValues

Source/Editor/GameProjectGeneration/Private/DefaultTemplateProjectDefs.cpp, строка 48 · function

```
void UDefaultTemplateProjectDefs::AddConfigValues(TArray<FTemplateConfigValue> & ConfigValuesToSet,const FString & TemplateName,const FString & ProjectName,bool bShouldGenerateCode) const
```

AST · строки 48–54

```
50 Объявляет — const FString ActiveGameNameRedirectsValue_LongName = FString::Printf(TEXT("(OldGameName=\"/Script/%s\",NewGameName=\"/Script/%s\")"), *TemplateName, *ProjectName);
51 Объявляет — const FString ActiveGameNameRedirectsValue_ShortName = FString::Printf(TEXT("(OldGameName=\"%s\",NewGameName=\"/Script/%s\")"), *TemplateName, *ProjectName);
52 Операция — new (ConfigValuesToSet) FTemplateConfigValue(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.Engine"), TEXT("+ActiveGameNameRedirects"), *ActiveGameNameRedirectsValue_LongName, /*InShouldReplaceExistingValue=*/false)
53 Операция — new (ConfigValuesToSet) FTemplateConfigValue(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.Engine"), TEXT("+ActiveGameNameRedirects"), *ActiveGameNameRedirectsValue_ShortName, /*InShouldReplaceExistingValue=*/false)
```

<a id="sym-1037195"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameProjectGeneration,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1037196"></a>

## IMPLEMENT_MODULE

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FGameProjectGenerationModule,GameProjectGeneration)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1037197"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogGameProjectGeneration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1037198"></a>

## FGameProjectGenerationModule::StartupModule

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 37 · function

```
void FGameProjectGenerationModule::StartupModule()
```

Передаёт управление LoadTemplateCategories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает LoadTemplateCategories()
```

<a id="sym-1037199"></a>

## FGameProjectGenerationModule::ShutdownModule

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 42 · function

```
void FGameProjectGenerationModule::ShutdownModule()
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-1037200"></a>

## FGameProjectGenerationModule::CreateGameProjectDialog

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 47 · function

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateGameProjectDialog(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

AST · строки 47–63

```
49 Вызывает ensure(bAllowProjectOpening || bAllowProjectCreate)
51 Объявляет — EProjectDialogModeMode Mode = EProjectDialogModeMode::Hybrid;
53 Если (bAllowProjectOpening && !bAllowProjectCreate)
55   Записывает в Mode значение EProjectDialogModeMode::OpenProject
57 Иначе
57   Если (bAllowProjectCreate && !bAllowProjectOpening)
59     Записывает в Mode значение EProjectDialogModeMode::NewProject
62 Возвращает SNew(SProjectDialog, Mode)
```

<a id="sym-1037201"></a>

## FGameProjectGenerationModule::CreateNewClassDialog

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 66 · function

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateNewClassDialog(const UClass * InClass)
```

AST · строки 66–69

```
68 Возвращает SNew(SNewClassDialog).Class(InClass)
```

<a id="sym-1037202"></a>

## FGameProjectGenerationModule::CreateProjectBrowser

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 71 · function

```
TSharedRef<SWidget> FGameProjectGenerationModule::CreateProjectBrowser(bool bInShowHeaderBar,bool bInAllowScrolling)
```

AST · строки 71–74

```
73 Возвращает SNew(SProjectBrowser).ShowHeaderBar(bInShowHeaderBar).AllowScrolling(bInAllowScrolling)
```

<a id="sym-1037203"></a>

## FGameProjectGenerationModule::CreateEmbeddedProjectBrowser

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 76 · function

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateEmbeddedProjectBrowser()
```

AST · строки 76–79

```
78 Возвращает SNew(SProjectBrowser).IsEmbedded(true)
```

<a id="sym-1037204"></a>

## FGameProjectGenerationModule::OpenAddCodeToProjectDialog

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 81 · function

```
void FGameProjectGenerationModule::OpenAddCodeToProjectDialog(const FAddToProjectConfig & Config)
```

AST · строки 81–85

```
83 Вызывает GameProjectUtils::OpenAddToProjectDialog(Config, EClassDomain::Native)
84 Вызывает AddCodeToProjectDialogOpenedEvent.Broadcast()
```

<a id="sym-1037205"></a>

## FGameProjectGenerationModule::OpenAddBlueprintToProjectDialog

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 87 · function

```
void FGameProjectGenerationModule::OpenAddBlueprintToProjectDialog(const FAddToProjectConfig & Config)
```

Передаёт управление GameProjectUtils::OpenAddToProjectDialog с аргументами Config, EClassDomain::Blueprint. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает GameProjectUtils::OpenAddToProjectDialog(Config, EClassDomain::Blueprint)
```

<a id="sym-1037206"></a>

## FGameProjectGenerationModule::TryMakeProjectFileWriteable

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 92 · function

```
void FGameProjectGenerationModule::TryMakeProjectFileWriteable(const FString & ProjectFile)
```

Передаёт управление GameProjectUtils::TryMakeProjectFileWriteable с аргументами ProjectFile. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает GameProjectUtils::TryMakeProjectFileWriteable(ProjectFile)
```

<a id="sym-1037207"></a>

## FGameProjectGenerationModule::CheckForOutOfDateGameProjectFile

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 97 · function

```
void FGameProjectGenerationModule::CheckForOutOfDateGameProjectFile()
```

Передаёт управление GameProjectUtils::CheckForOutOfDateGameProjectFile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает GameProjectUtils::CheckForOutOfDateGameProjectFile()
```

<a id="sym-1037208"></a>

## FGameProjectGenerationModule::UpdateGameProject

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 103 · function

```
bool FGameProjectGenerationModule::UpdateGameProject(const FString & ProjectFile,const FString & EngineIdentifier,FText & OutFailReason)
```

Возвращает результат GameProjectUtils::UpdateGameProject с аргументами ProjectFile, EngineIdentifier, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает GameProjectUtils::UpdateGameProject(ProjectFile, EngineIdentifier, OutFailReason)
```

<a id="sym-1037209"></a>

## FGameProjectGenerationModule::UpdateCodeProject

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 109 · function

```
bool FGameProjectGenerationModule::UpdateCodeProject(FText & OutFailReason,FText & OutFailLog)
```

AST · строки 109–115

```
111 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT( "UpdatingCodeProject", "Updating code project..." ) );
112 Вызывает SlowTask.MakeDialog()
114 Возвращает GameProjectUtils::GenerateCodeProjectFiles(FPaths::GetProjectFilePath(), OutFailReason, OutFailLog)
```

<a id="sym-1037210"></a>

## FGameProjectGenerationModule::GenerateBasicSourceCode

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 117 · function

```
bool FGameProjectGenerationModule::GenerateBasicSourceCode(TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

Возвращает результат GameProjectUtils::GenerateBasicSourceCode с аргументами OutCreatedFiles, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает GameProjectUtils::GenerateBasicSourceCode(OutCreatedFiles, OutFailReason)
```

<a id="sym-1037211"></a>

## FGameProjectGenerationModule::ProjectHasCodeFiles

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 122 · function

```
bool FGameProjectGenerationModule::ProjectHasCodeFiles()
```

Возвращает результат GameProjectUtils::ProjectHasCodeFiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает GameProjectUtils::ProjectHasCodeFiles()
```

<a id="sym-1037212"></a>

## FGameProjectGenerationModule::DetermineModuleIncludePath

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 127 · function

```
FString FGameProjectGenerationModule::DetermineModuleIncludePath(const FModuleContextInfo & ModuleInfo,const FString & FileRelativeTo)
```

Возвращает результат GameProjectUtils::DetermineModuleIncludePath с аргументами ModuleInfo, FileRelativeTo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает GameProjectUtils::DetermineModuleIncludePath(ModuleInfo, FileRelativeTo)
```

<a id="sym-1037213"></a>

## FGameProjectGenerationModule::GetCurrentProjectModules

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 132 · function

```
const TArray<FModuleContextInfo> & FGameProjectGenerationModule::GetCurrentProjectModules()
```

Возвращает результат GameProjectUtils::GetCurrentProjectModules без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–135

```
134 Возвращает GameProjectUtils::GetCurrentProjectModules()
```

<a id="sym-1037214"></a>

## FGameProjectGenerationModule::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 137 · function

```
bool FGameProjectGenerationModule::IsValidBaseClassForCreation(const UClass * InClass,const FModuleContextInfo & InModuleInfo)
```

Возвращает результат GameProjectUtils::IsValidBaseClassForCreation с аргументами InClass, InModuleInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает GameProjectUtils::IsValidBaseClassForCreation(InClass, InModuleInfo)
```

<a id="sym-1037215"></a>

## FGameProjectGenerationModule::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 142 · function

```
bool FGameProjectGenerationModule::IsValidBaseClassForCreation(const UClass * InClass,const TArray<FModuleContextInfo> & InModuleInfoArray)
```

Возвращает результат GameProjectUtils::IsValidBaseClassForCreation с аргументами InClass, InModuleInfoArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает GameProjectUtils::IsValidBaseClassForCreation(InClass, InModuleInfoArray)
```

<a id="sym-1037216"></a>

## FGameProjectGenerationModule::GetProjectSourceDirectoryInfo

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 147 · function

```
void FGameProjectGenerationModule::GetProjectSourceDirectoryInfo(int32 & OutNumFiles,int64 & OutDirectorySize)
```

Передаёт управление GameProjectUtils::GetProjectSourceDirectoryInfo с аргументами OutNumFiles, OutDirectorySize. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает GameProjectUtils::GetProjectSourceDirectoryInfo(OutNumFiles, OutDirectorySize)
```

<a id="sym-1037217"></a>

## FGameProjectGenerationModule::CheckAndWarnProjectFilenameValid

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 152 · function

```
void FGameProjectGenerationModule::CheckAndWarnProjectFilenameValid()
```

Передаёт управление GameProjectUtils::CheckAndWarnProjectFilenameValid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает GameProjectUtils::CheckAndWarnProjectFilenameValid()
```

<a id="sym-1037218"></a>

## FGameProjectGenerationModule::UpdateSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 158 · function

```
void FGameProjectGenerationModule::UpdateSupportedTargetPlatforms(const FName & InPlatformName,const bool bIsSupported)
```

Передаёт управление GameProjectUtils::UpdateSupportedTargetPlatforms с аргументами InPlatformName, bIsSupported. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает GameProjectUtils::UpdateSupportedTargetPlatforms(InPlatformName, bIsSupported)
```

<a id="sym-1037219"></a>

## FGameProjectGenerationModule::ClearSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 163 · function

```
void FGameProjectGenerationModule::ClearSupportedTargetPlatforms()
```

Передаёт управление GameProjectUtils::ClearSupportedTargetPlatforms без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает GameProjectUtils::ClearSupportedTargetPlatforms()
```

<a id="sym-1037220"></a>

## FGameProjectGenerationModule::CreateProject

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 168 · function

```
bool FGameProjectGenerationModule::CreateProject(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog,TArray<FString> * OutCreatedFiles)
```

Возвращает результат GameProjectUtils::CreateProject с аргументами InProjectInfo, OutFailReason, OutFailLog, OutCreatedFiles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает GameProjectUtils::CreateProject(InProjectInfo, OutFailReason, OutFailLog, OutCreatedFiles)
```

<a id="sym-1037221"></a>

## FGameProjectGenerationModule::OpenProject

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 173 · function

```
bool FGameProjectGenerationModule::OpenProject(const FString & InProjectFile,FText & OutFailReason)
```

Возвращает результат GameProjectUtils::OpenProject с аргументами InProjectFile, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает GameProjectUtils::OpenProject(InProjectFile, OutFailReason)
```

<a id="sym-1037222"></a>

## FGameProjectGenerationModule::LoadTemplateCategories

Source/Editor/GameProjectGeneration/Private/GameProjectGenerationModule.cpp, строка 178 · function

```
void FGameProjectGenerationModule::LoadTemplateCategories()
```

AST · строки 178–241

```
180 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGameProjectGenerationModule::LoadTemplateCategories)
183 Объявляет — TArray<FString> TemplateRootFolders;
186 Вызывает TemplateRootFolders.Add(FPaths::RootDir() / TEXT("Templates"))
189 Вызывает TemplateRootFolders.Add(FPaths::EnterpriseDir() / TEXT("Templates"))
192 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetDiscoveredPlugins();
193 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
195   Объявляет — FString PluginDirectory = Plugin->GetBaseDir();
196   Если (!PluginDirectory.IsEmpty())
198     Объявляет — const FString PluginTemplatesDirectory = PluginDirectory / TEXT("Templates");
200     Если (IFileManager::Get().DirectoryExists(*PluginTemplatesDirectory))
202       Вызывает TemplateRootFolders.Add(PluginTemplatesDirectory)
207 Перебор — for (const FString& Root : TemplateRootFolders)
209   Объявляет — UTemplateCategories* CategoryDefs = GameProjectUtils::LoadTemplateCategories(Root);
210   Если (CategoryDefs != nullptr)
212     Перебор — for (const FTemplateCategoryDef& Category : CategoryDefs->Categories)
214       Объявляет — TSharedPtr<FTemplateCategory> TemplateCategory;
216       Объявляет — TSharedPtr<FTemplateCategory>* Existing = TemplateCategories.Find(Category.Key);
217       Если (Existing == nullptr)
219         Записывает в TemplateCategory значение TemplateCategories.Add(Category.Key, MakeShareable(new FTemplateCategory))
221       Иначе
223         Записывает в TemplateCategory значение *Existing
226       Записывает в TemplateCategory->Key значение Category.Key
227       Записывает в TemplateCategory->LocalizedDisplayNames значение Category.LocalizedDisplayNames
228       Записывает в TemplateCategory->LocalizedDescriptions значение Category.LocalizedDescriptions
230       Объявляет — const FName BrushName(*Category.Icon);
232       Объявляет — TSharedPtr<FSlateDynamicImageBrush> Brush = MakeShared<FSlateDynamicImageBrush>(BrushName, FAppStyle::Get().GetVector("ProjectBrowser.MajorCategory.Size"));
233       Записывает в Brush->OutlineSettings.CornerRadii значение FVector4(4, 4, 4, 4)
234       Записывает в Brush->OutlineSettings.RoundingType значение ESlateBrushRoundingType::FixedRadius
235       Записывает в Brush->DrawAs значение ESlateBrushDrawType::RoundedBox
237       Записывает в TemplateCategory->Icon значение Brush
```

<a id="sym-1037223"></a>

## __anone8dd7c040111::AddLumenConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 101 · function

```
void __anone8dd7c040111::AddLumenConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues,bool bDisableStaticLighting=true)
```

AST · строки 101–134

```
104 Если (bDisableStaticLighting)
107   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.AllowStaticLighting"), TEXT("0"), true /* ShouldReplaceExistingValue */)
115 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.GenerateMeshDistanceFields"), TEXT("True"), true /* ShouldReplaceExistingValue */)
122 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.DynamicGlobalIlluminationMethod"), TEXT("1"), true /* ShouldReplaceExistingValue */)
129 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.ReflectionMethod"), TEXT("1"), true /* ShouldReplaceExistingValue */)
```

<a id="sym-1037224"></a>

## __anone8dd7c040111::AddNewProjectDefaultShadowConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 136 · function

```
void __anone8dd7c040111::AddNewProjectDefaultShadowConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 136–144

```
139 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.Shadow.Virtual.Enable"), TEXT("1"), true /* ShouldReplaceExistingValue */)
```

<a id="sym-1037225"></a>

## __anone8dd7c040111::AddPostProcessingConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 146 · function

```
void __anone8dd7c040111::AddPostProcessingConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 146–168

```
149 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"), TEXT("True"), false /* ShouldReplaceExistingValue */)
156 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.DefaultFeature.LocalExposure.HighlightContrastScale"), TEXT("0.8"), false /* ShouldReplaceExistingValue */)
163 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.DefaultFeature.LocalExposure.ShadowContrastScale"), TEXT("0.8"), false /* ShouldReplaceExistingValue */)
```

<a id="sym-1037226"></a>

## __anone8dd7c040111::AddRaytracingConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 171 · function

```
void __anone8dd7c040111::AddRaytracingConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 171–196

```
173 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("DefaultGraphicsRHI"), TEXT("DefaultGraphicsRHI_DX12"), false /* ShouldReplaceExistingValue */)
179 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.SkinCache.CompileShaders"), TEXT("True"), false /* ShouldReplaceExistingValue */)
185 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.RayTracing"), TEXT("True"), false /* ShouldReplaceExistingValue */)
191 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.RayTracing.RayTracingProxies.ProjectEnabled"), TEXT("True"), false /* ShouldReplaceExistingValue */)
```

<a id="sym-1037227"></a>

## __anone8dd7c040111::AddSubstrateConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 199 · function

```
void __anone8dd7c040111::AddSubstrateConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 199–212

```
201 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.Substrate"), TEXT("True"), false /* ShouldReplaceExistingValue */)
207 Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.RendererSettings"), TEXT("r.Substrate.ProjectGBufferFormat"), TEXT("0"), false /* ShouldReplaceExistingValue */)
```

<a id="sym-1037228"></a>

## __anone8dd7c040111::AddWorldPartitionConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 215 · function

```
void __anone8dd7c040111::AddWorldPartitionConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 215–225

```
217 Если (InProjectInfo.bIsBlankTemplate)
219   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/WorldPartitionEditor.WorldPartitionEditorSettings"), TEXT("CommandletClass"), TEXT("Class'/Script/UnrealEd.WorldPartitionConvertCommandlet'"), true /* ShouldReplaceExistingValue */)
```

<a id="sym-1037229"></a>

## __anone8dd7c040111::AddUserInterfaceEngineConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 227 · function

```
void __anone8dd7c040111::AddUserInterfaceEngineConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 227–249

```
229 Если (InProjectInfo.bIsBlankTemplate)
231   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.UserInterfaceSettings"), TEXT("bAuthorizeAutomaticWidgetVariableCreation"), TEXT("False"), true /* ShouldReplaceExistingValue */)
237   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.UserInterfaceSettings"), TEXT("FontDPIPreset"), TEXT("Standard"), true /* ShouldReplaceExistingValue */)
243   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.UserInterfaceSettings"), TEXT("FontDPI"), TEXT("72"), true /* ShouldReplaceExistingValue */)
```

<a id="sym-1037230"></a>

## __anone8dd7c040111::AddUserInterfaceGameConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 251 · function

```
void __anone8dd7c040111::AddUserInterfaceGameConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 251–279

```
253 Если (InProjectInfo.bIsBlankTemplate)
255   Вызывает ConfigValues.Emplace(TEXT("DefaultGame.ini"), TEXT("/Script/CommonUI.CommonUISettings"), TEXT("CommonButtonAcceptKeyHandling"), TEXT("TriggerClick"), true /* ShouldReplaceExistingValue */)
262 Вызывает ConfigValues.Emplace(TEXT("DefaultGame.ini"), TEXT("ConsoleVariables"), TEXT("CommonUI.CheckKeyboardFocusAndParentage"), TEXT("1"), true /* ShouldReplaceExistingValue */)
268 Вызывает ConfigValues.Emplace(TEXT("DefaultGame.ini"), TEXT("ConsoleVariables"), TEXT("CommonUI.DisallowUserFocusedWidgetForPendingFocusRecipient"), TEXT("1"), true /* ShouldReplaceExistingValue */)
274 Вызывает ConfigValues.Emplace(TEXT("DefaultGame.ini"), TEXT("ConsoleVariables"), TEXT("CommonUI.FallbackToDesiredOnAutoRestoreFailure"), TEXT("1"), true /* ShouldReplaceExistingValue */)
```

<a id="sym-1037231"></a>

## FNewClassInfo::GetClassName

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 282 · function

```
FText FNewClassInfo::GetClassName() const
```

AST · строки 282–306

```
284 Выбор ветви — switch(ClassType)
286   Ветка EClassType::UObject
287     Возвращает BaseClass ? BaseClass->GetDisplayNameText() : FText::GetEmpty()
289   Ветка EClassType::EmptyCpp
290     Возвращает LOCTEXT("NoParentClass", "None")
292   Ветка EClassType::SlateWidget
293     Возвращает LOCTEXT("SlateWidgetParentClass", "Slate Widget")
295   Ветка EClassType::SlateWidgetStyle
296     Возвращает LOCTEXT("SlateWidgetStyleParentClass", "Slate Widget Style")
298   Ветка EClassType::UInterface
299     Возвращает LOCTEXT("UInterfaceParentClass", "Unreal Interface")
301   Ветка default
302     Выходит из ближайшего цикла или switch — break;
305 Возвращает FText::GetEmpty()
```

<a id="sym-1037232"></a>

## FNewClassInfo::GetClassDescription

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 308 · function

```
FText FNewClassInfo::GetClassDescription(const bool bFullDescription) const
```

AST · строки 308–353

```
310 Выбор ветви — switch(ClassType)
312   Ветка EClassType::UObject
314     Если (BaseClass)
316       Объявляет — FString ClassDescription = BaseClass->GetToolTipText(/*bShortTooltip=*/!bFullDescription).ToString();
318       Если (!bFullDescription)
320         Объявляет — int32 FullStopIndex = 0;
321         Если (ClassDescription.FindChar('.', FullStopIndex))
324           Вызывает ClassDescription.LeftInline(FullStopIndex + 1, EAllowShrinking::No)
328         Вызывает ClassDescription.ReplaceInline(TEXT("\n"), TEXT(" "), ESearchCase::CaseSensitive)
331       Возвращает FText::FromString(ClassDescription)
334     Выходит из ближайшего цикла или switch — break;
336   Ветка EClassType::EmptyCpp
337     Возвращает LOCTEXT("EmptyClassDescription", "An empty C++ class with a default constructor and destructor.")
339   Ветка EClassType::SlateWidget
340     Возвращает LOCTEXT("SlateWidgetClassDescription", "A custom Slate widget, deriving from SCompoundWidget.")
342   Ветка EClassType::SlateWidgetStyle
343     Возвращает LOCTEXT("SlateWidgetStyleClassDescription", "A custom Slate widget style, deriving from FSlateWidgetStyle, along with its associated UObject wrapper class.")
345   Ветка EClassType::UInterface
346     Возвращает LOCTEXT("UInterfaceClassDescription", "A UObject Interface class, to be implemented by other UObject-based classes.")
348   Ветка default
349     Выходит из ближайшего цикла или switch — break;
352 Возвращает FText::GetEmpty()
```

<a id="sym-1037233"></a>

## FNewClassInfo::GetClassIcon

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 355 · function

```
const FSlateBrush * FNewClassInfo::GetClassIcon() const
```

Возвращает результат FSlateIconFinder::FindIconBrushForClass с аргументами BaseClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–359

```
358 Возвращает FSlateIconFinder::FindIconBrushForClass(BaseClass)
```

<a id="sym-1037234"></a>

## FNewClassInfo::GetClassPrefixCPP

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 361 · function

```
FString FNewClassInfo::GetClassPrefixCPP() const
```

AST · строки 361–384

```
363 Выбор ветви — switch(ClassType)
365   Ветка EClassType::UObject
366     Возвращает BaseClass ? BaseClass->GetPrefixCPP() : TEXT("U")
368   Ветка EClassType::EmptyCpp
369     Возвращает TEXT("F")
371   Ветка EClassType::SlateWidget
372     Возвращает TEXT("S")
374   Ветка EClassType::SlateWidgetStyle
375     Возвращает TEXT("F")
377   Ветка EClassType::UInterface
378     Возвращает TEXT("U")
380   Ветка default
381     Выходит из ближайшего цикла или switch — break;
383 Возвращает TEXT("")
```

<a id="sym-1037235"></a>

## FNewClassInfo::GetClassNameCPP

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 386 · function

```
FString FNewClassInfo::GetClassNameCPP() const
```

AST · строки 386–409

```
388 Выбор ветви — switch(ClassType)
390   Ветка EClassType::UObject
391     Возвращает BaseClass ? BaseClass->GetName() : TEXT("")
393   Ветка EClassType::EmptyCpp
394     Возвращает TEXT("")
396   Ветка EClassType::SlateWidget
397     Возвращает TEXT("CompoundWidget")
399   Ветка EClassType::SlateWidgetStyle
400     Возвращает TEXT("SlateWidgetStyle")
402   Ветка EClassType::UInterface
403     Возвращает TEXT("Interface")
405   Ветка default
406     Выходит из ближайшего цикла или switch — break;
408 Возвращает TEXT("")
```

<a id="sym-1037236"></a>

## FNewClassInfo::GetCleanClassName

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 411 · function

```
FString FNewClassInfo::GetCleanClassName(const FString & ClassName) const
```

AST · строки 411–437

```
413 Объявляет — FString CleanClassName = ClassName;
415 Выбор ветви — switch(ClassType)
417   Ветка EClassType::SlateWidgetStyle
421     Если (CleanClassName.EndsWith(TEXT("Style")))
423       Вызывает CleanClassName.LeftChopInline(5, EAllowShrinking::No)
425     Если (CleanClassName.EndsWith(TEXT("Widget")))
427       Вызывает CleanClassName.LeftChopInline(6, EAllowShrinking::No)
430     Выходит из ближайшего цикла или switch — break;
432   Ветка default
433     Выходит из ближайшего цикла или switch — break;
436 Возвращает CleanClassName
```

<a id="sym-1037237"></a>

## FNewClassInfo::GetFinalClassName

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 439 · function

```
FString FNewClassInfo::GetFinalClassName(const FString & ClassName) const
```

AST · строки 439–453

```
441 Объявляет — const FString CleanClassName = GetCleanClassName(ClassName);
443 Выбор ветви — switch(ClassType)
445   Ветка EClassType::SlateWidgetStyle
446     Возвращает FString::Printf(TEXT("%sWidgetStyle"), *CleanClassName)
448   Ветка default
449     Выходит из ближайшего цикла или switch — break;
452 Возвращает CleanClassName
```

<a id="sym-1037238"></a>

## FNewClassInfo::GetIncludePath

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 455 · function

```
bool FNewClassInfo::GetIncludePath(FString & OutIncludePath) const
```

AST · строки 455–479

```
457 Выбор ветви — switch(ClassType)
459   Ветка EClassType::UObject
460     Если (BaseClass && BaseClass->HasMetaData(TEXT("IncludePath")))
462       Записывает в OutIncludePath значение BaseClass->GetMetaData(TEXT("IncludePath"))
463       Возвращает true
465     Выходит из ближайшего цикла или switch — break;
467   Ветка EClassType::SlateWidget
468     Записывает в OutIncludePath значение "Widgets/SCompoundWidget.h"
469     Возвращает true
471   Ветка EClassType::SlateWidgetStyle
472     Записывает в OutIncludePath значение "Styling/SlateWidgetStyle.h"
473     Возвращает true
475   Ветка default
476     Выходит из ближайшего цикла или switch — break;
478 Возвращает false
```

<a id="sym-1037239"></a>

## FNewClassInfo::GetBaseClassHeaderFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 481 · function

```
FString FNewClassInfo::GetBaseClassHeaderFilename() const
```

AST · строки 481–507

```
483 Объявляет — FString IncludePath;
485 Выбор ветви — switch (ClassType)
487   Ветка EClassType::UObject
488     Если (BaseClass)
490       Объявляет — FString ClassHeaderPath;
491       Если (FSourceCodeNavigation::FindClassHeaderPath(BaseClass, ClassHeaderPath) && IFileManager::Get().FileSize(*ClassHeaderPath) != INDEX_NONE)
493         Возвращает ClassHeaderPath
496     Выходит из ближайшего цикла или switch — break;
498   Ветка EClassType::SlateWidget
499   Ветка EClassType::SlateWidgetStyle
500     Вызывает GetIncludePath(IncludePath)
501     Возвращает FPaths::EngineDir() / TEXT("Source") / TEXT("Runtime") / TEXT("SlateCore") / TEXT("Public") / IncludePath
502   Ветка default
503     Возвращает FString()
506 Возвращает FString()
```

<a id="sym-1037240"></a>

## FNewClassInfo::GetHeaderFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 509 · function

```
FString FNewClassInfo::GetHeaderFilename(const FString & ClassName) const
```

AST · строки 509–523

```
511 Объявляет — const FString HeaderFilename = GetFinalClassName(ClassName) + TEXT(".h");
513 Выбор ветви — switch(ClassType)
515   Ветка EClassType::SlateWidget
516     Возвращает TEXT("S") + HeaderFilename
518   Ветка default
519     Выходит из ближайшего цикла или switch — break;
522 Возвращает HeaderFilename
```

<a id="sym-1037241"></a>

## FNewClassInfo::GetSourceFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 525 · function

```
FString FNewClassInfo::GetSourceFilename(const FString & ClassName) const
```

AST · строки 525–539

```
527 Объявляет — const FString SourceFilename = GetFinalClassName(ClassName) + TEXT(".cpp");
529 Выбор ветви — switch(ClassType)
531   Ветка EClassType::SlateWidget
532     Возвращает TEXT("S") + SourceFilename
534   Ветка default
535     Выходит из ближайшего цикла или switch — break;
538 Возвращает SourceFilename
```

<a id="sym-1037242"></a>

## FNewClassInfo::GetHeaderTemplateFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 541 · function

```
FString FNewClassInfo::GetHeaderTemplateFilename() const
```

AST · строки 541–586

```
543 Выбор ветви — switch(ClassType)
545   Ветка EClassType::UObject
547     Если (BaseClass != nullptr)
549       Если ((BaseClass == UActorComponent::StaticClass()) || (BaseClass == USceneComponent::StaticClass()))
551         Возвращает TEXT("ActorComponentClass.h.template")
553       Иначе
553         Если (BaseClass == AActor::StaticClass())
555           Возвращает TEXT("ActorClass.h.template")
557         Иначе
557           Если (BaseClass == APawn::StaticClass())
559             Возвращает TEXT("PawnClass.h.template")
561           Иначе
561             Если (BaseClass == ACharacter::StaticClass())
563               Возвращает TEXT("CharacterClass.h.template")
567     Возвращает TEXT( "UObjectClass.h.template" )
570   Ветка EClassType::EmptyCpp
571     Возвращает TEXT("EmptyClass.h.template")
573   Ветка EClassType::SlateWidget
574     Возвращает TEXT("SlateWidget.h.template")
576   Ветка EClassType::SlateWidgetStyle
577     Возвращает TEXT("SlateWidgetStyle.h.template")
579   Ветка EClassType::UInterface
580     Возвращает TEXT("InterfaceClass.h.template")
582   Ветка default
583     Выходит из ближайшего цикла или switch — break;
585 Возвращает TEXT("")
```

<a id="sym-1037243"></a>

## FNewClassInfo::GetSourceTemplateFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 588 · function

```
FString FNewClassInfo::GetSourceTemplateFilename() const
```

AST · строки 588–631

```
590 Выбор ветви — switch(ClassType)
592   Ветка EClassType::UObject
593     Если (BaseClass != nullptr)
595       Если ((BaseClass == UActorComponent::StaticClass()) || (BaseClass == USceneComponent::StaticClass()))
597         Возвращает TEXT("ActorComponentClass.cpp.template")
599       Иначе
599         Если (BaseClass == AActor::StaticClass())
601           Возвращает TEXT("ActorClass.cpp.template")
603         Иначе
603           Если (BaseClass == APawn::StaticClass())
605             Возвращает TEXT("PawnClass.cpp.template")
607           Иначе
607             Если (BaseClass == ACharacter::StaticClass())
609               Возвращает TEXT("CharacterClass.cpp.template")
613     Возвращает TEXT( "UObjectClass.cpp.template" )
615   Ветка EClassType::EmptyCpp
616     Возвращает TEXT("EmptyClass.cpp.template")
618   Ветка EClassType::SlateWidget
619     Возвращает TEXT("SlateWidget.cpp.template")
621   Ветка EClassType::SlateWidgetStyle
622     Возвращает TEXT("SlateWidgetStyle.cpp.template")
624   Ветка EClassType::UInterface
625     Возвращает TEXT("InterfaceClass.cpp.template")
627   Ветка default
628     Выходит из ближайшего цикла или switch — break;
630 Возвращает TEXT("")
```

<a id="sym-1037244"></a>

## GameProjectUtils::IsValidProjectFileForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 633 · function

```
bool GameProjectUtils::IsValidProjectFileForCreation(const FString & ProjectFile,FText & OutFailReason)
```

AST · строки 633–737

```
635 Объявляет — const FString BaseProjectFile = FPaths::GetBaseFilename(ProjectFile);
636 Если ( FPaths::GetPath(ProjectFile).IsEmpty() )
638   Записывает в OutFailReason значение LOCTEXT( "NoProjectPath", "You must specify a path." )
639   Возвращает false
642 Если ( BaseProjectFile.IsEmpty() )
644   Записывает в OutFailReason значение LOCTEXT( "NoProjectName", "You must specify a project name." )
645   Возвращает false
648 Если ( BaseProjectFile.Contains(TEXT(" ")) )
650   Записывает в OutFailReason значение LOCTEXT( "ProjectNameContainsSpace", "Project names may not contain a space." )
651   Возвращает false
654 Если ( !FChar::IsAlpha(BaseProjectFile[0]) )
656   Записывает в OutFailReason значение LOCTEXT( "ProjectNameMustBeginWithACharacter", "Project names must begin with an alphabetic character." )
657   Возвращает false
660 Если ( BaseProjectFile.Len() > MAX_PROJECT_NAME_LENGTH )
662   Объявляет — FFormatNamedArguments Args;
663   Вызывает Args.Add( TEXT("MaxProjectNameLength"), MAX_PROJECT_NAME_LENGTH )
664   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ProjectNameTooLong", "Project names must not be longer than {MaxProjectNameLength} characters." ), Args )
665   Возвращает false
668 Объявляет — const int32 MaxProjectPathLength = FPlatformMisc::GetMaxPathLength() - MAX_PROJECT_PATH_BUFFER_SPACE;
669 Если ( FPaths::GetBaseFilename(ProjectFile, false).Len() > MaxProjectPathLength )
671   Объявляет — FFormatNamedArguments Args;
672   Вызывает Args.Add( TEXT("MaxProjectPathLength"), MaxProjectPathLength )
673   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ProjectPathTooLong", "A project's path must not be longer than {MaxProjectPathLength} characters." ), Args )
674   Возвращает false
677 Если ( FPaths::GetExtension(ProjectFile) != FProjectDescriptor::GetExtension() )
679   Объявляет — FFormatNamedArguments Args;
680   Вызывает Args.Add( TEXT("ProjectFileExtension"), FText::FromString( FProjectDescriptor::GetExtension() ) )
681   Записывает в OutFailReason значение FText::Format( LOCTEXT( "InvalidProjectFileExtension", "File extension is not {ProjectFileExtension}" ), Args )
682   Возвращает false
685 Объявляет — FString IllegalNameCharacters;
686 Если ( !NameContainsOnlyLegalCharacters(BaseProjectFile, IllegalNameCharacters) )
688   Объявляет — FFormatNamedArguments Args;
689   Вызывает Args.Add( TEXT("IllegalNameCharacters"), FText::FromString( IllegalNameCharacters ) )
690   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ProjectNameContainsIllegalCharacters", "Project names may not contain the following characters: {IllegalNameCharacters}" ), Args )
691   Возвращает false
694 Если (NameMatchesPlatformModuleName(BaseProjectFile))
696   Объявляет — FFormatNamedArguments Args;
697   Вызывает Args.Add(TEXT("PlatformModuleName"), FText::FromString(BaseProjectFile))
698   Записывает в OutFailReason значение FText::Format(LOCTEXT("ProjectNameConflictsWithPlatformModuleName", "Project name conflicts with a platform name: {PlatformModuleName}"), Args)
699   Возвращает false
702 Если ( !FPaths::ValidatePath(FPaths::GetPath(ProjectFile), &OutFailReason) )
704   Возвращает false
707 Если ( ProjectFileExists(ProjectFile) )
709   Записывает в OutFailReason значение LOCTEXT( "ProjectFileAlreadyExists", "This project file already exists." )
710   Возвращает false
713 Если ( FPaths::ConvertRelativePathToFull(FPaths::GetPath(ProjectFile)).StartsWith( FPaths::ConvertRelativePathToFull(FPaths::EngineDir())) )
715   Записывает в OutFailReason значение LOCTEXT( "ProjectFileCannotBeUnderEngineFolder", "Project cannot be saved under the Engine folder. Please choose a different directory." )
716   Возвращает false
719 Если ( AnyProjectFilesExistInFolder(FPaths::GetPath(ProjectFile)) )
721   Объявляет — FFormatNamedArguments Args;
722   Вызывает Args.Add( TEXT("ProjectFileExtension"), FText::FromString( FProjectDescriptor::GetExtension() ) )
723   Записывает в OutFailReason значение FText::Format( LOCTEXT( "AProjectFileAlreadyExistsAtLoction", "Another .{ProjectFileExtension} file already exists in the specified folder" ), Args )
724   Возвращает false
728 Объявляет — TArray<FString> ExistingFiles;
729 Вызывает IFileManager::Get().FindFiles(ExistingFiles, *(FPaths::GetPath(ProjectFile) / TEXT("*")), true, true)
730 Если (ExistingFiles.Num() > 0)
732   Записывает в OutFailReason значение LOCTEXT("ProjectFileCannotBeWithExistingFiles", "Project cannot be saved in a folder with existing files. Please choose a different directory/project name.")
733   Возвращает false
736 Возвращает true
```

<a id="sym-1037245"></a>

## GameProjectUtils::OpenProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 739 · function

```
bool GameProjectUtils::OpenProject(const FString & ProjectFile,FText & OutFailReason)
```

AST · строки 739–807

```
741 Если ( ProjectFile.IsEmpty() )
743   Записывает в OutFailReason значение LOCTEXT( "NoProjectFileSpecified", "You must specify a project file." )
744   Возвращает false
747 Объявляет — const FString BaseProjectFile = FPaths::GetBaseFilename(ProjectFile);
748 Если ( BaseProjectFile.Contains(TEXT(" ")) )
750   Записывает в OutFailReason значение LOCTEXT( "ProjectNameContainsSpace", "Project names may not contain a space." )
751   Возвращает false
754 Если ( !FChar::IsAlpha(BaseProjectFile[0]) )
756   Записывает в OutFailReason значение LOCTEXT( "ProjectNameMustBeginWithACharacter", "Project names must begin with an alphabetic character." )
757   Возвращает false
760 Объявляет — const int32 MaxProjectPathLength = FPlatformMisc::GetMaxPathLength() - MAX_PROJECT_PATH_BUFFER_SPACE;
761 Если ( FPaths::GetBaseFilename(ProjectFile, false).Len() > MaxProjectPathLength )
763   Объявляет — FFormatNamedArguments Args;
764   Вызывает Args.Add( TEXT("MaxProjectPathLength"), MaxProjectPathLength )
765   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ProjectPathTooLong", "A project's path must not be longer than {MaxProjectPathLength} characters." ), Args )
766   Возвращает false
769 Если ( FPaths::GetExtension(ProjectFile) != FProjectDescriptor::GetExtension() )
771   Объявляет — FFormatNamedArguments Args;
772   Вызывает Args.Add( TEXT("ProjectFileExtension"), FText::FromString( FProjectDescriptor::GetExtension() ) )
773   Записывает в OutFailReason значение FText::Format( LOCTEXT( "InvalidProjectFileExtension", "File extension is not {ProjectFileExtension}" ), Args )
774   Возвращает false
777 Объявляет — FString IllegalNameCharacters;
778 Если ( !NameContainsOnlyLegalCharacters(BaseProjectFile, IllegalNameCharacters) )
780   Объявляет — FFormatNamedArguments Args;
781   Вызывает Args.Add( TEXT("IllegalNameCharacters"), FText::FromString( IllegalNameCharacters ) )
782   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ProjectNameContainsIllegalCharacters", "Project names may not contain the following characters: {IllegalNameCharacters}" ), Args )
783   Возвращает false
786 Если ( !FPaths::ValidatePath(FPaths::GetPath(ProjectFile), &OutFailReason) )
788   Возвращает false
791 Если ( !ProjectFileExists(ProjectFile) )
793   Объявляет — FFormatNamedArguments Args;
794   Вызывает Args.Add( TEXT("ProjectFile"), FText::FromString( ProjectFile ) )
795   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ProjectFileDoesNotExist", "{ProjectFile} does not exist." ), Args )
796   Возвращает false
799 Если (FEngineAnalytics::IsAvailable())
801   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.OpenProject"))
804 Вызывает FUnrealEdMisc::Get().SwitchProject(ProjectFile, false)
806 Возвращает true
```

<a id="sym-1037246"></a>

## GameProjectUtils::OpenCodeIDE

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 809 · function

```
bool GameProjectUtils::OpenCodeIDE(const FString & ProjectFile,FText & OutFailReason)
```

AST · строки 809–840

```
811 Если ( ProjectFile.IsEmpty() )
813   Записывает в OutFailReason значение LOCTEXT( "NoProjectFileSpecified", "You must specify a project file." )
814   Возвращает false
818 Объявляет — FString SolutionFolder;
819 Объявляет — FString SolutionFilenameWithoutExtension;
820 Если ( FUProjectDictionary(FPaths::RootDir()).IsForeignProject(ProjectFile) )
822   Записывает в SolutionFolder значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::GetPath(ProjectFile))
823   Записывает в SolutionFilenameWithoutExtension значение FPaths::GetBaseFilename(ProjectFile)
825 Иначе
827   Записывает в SolutionFolder значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::RootDir())
828   Записывает в SolutionFilenameWithoutExtension значение TEXT("UE5")
831 Если (!FSourceCodeNavigation::OpenProjectSolution(FPaths::Combine(SolutionFolder, SolutionFilenameWithoutExtension)))
833   Объявляет — FFormatNamedArguments Args;
834   Вызывает Args.Add(TEXT("AccessorName"), FSourceCodeNavigation::GetSelectedSourceCodeIDE())
835   Записывает в OutFailReason значение FText::Format(LOCTEXT("OpenCodeIDE_FailedToOpen", "Failed to open selected source code accessor '{AccessorName}'"), Args)
836   Возвращает false
839 Возвращает true
```

<a id="sym-1037247"></a>

## GameProjectUtils::CreateProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 842 · function

```
bool GameProjectUtils::CreateProject(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog,TArray<FString> * OutCreatedFiles)
```

AST · строки 842–909

```
844 Если ( !IsValidProjectFileForCreation(InProjectInfo.ProjectFilename, OutFailReason) )
846   Возвращает false
849 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT( "CreatingProjectStatus", "Creating project..." ));
850 Вызывает SlowTask.MakeDialog()
852 Объявляет — TOptional<FGuid> ProjectID;
853 Объявляет — FString TemplateName;
854 Если ( InProjectInfo.TemplateFile.IsEmpty() )
856   Записывает в ProjectID значение GenerateProjectFromScratch(InProjectInfo, OutFailReason, OutFailLog)
857   Записывает в TemplateName значение InProjectInfo.bShouldGenerateCode ? TEXT("Basic Code") : TEXT("Blank")
859 Иначе
861   Записывает в ProjectID значение CreateProjectFromTemplate(InProjectInfo, OutFailReason, OutFailLog, OutCreatedFiles)
862   Записывает в TemplateName значение FPaths::GetBaseFilename(InProjectInfo.TemplateFile)
865 Объявляет — bool bProjectCreationSuccessful = ProjectID.IsSet();
867 Если (!bProjectCreationSuccessful && CleanupIsEnabled())
870   Объявляет — const FString NewProjectFolder = FPaths::GetPath(InProjectInfo.ProjectFilename);
871   Вызывает IFileManager::Get().DeleteDirectory(*NewProjectFolder, /*RequireExists=*/false, /*Tree=*/true)
872   Если ( OutCreatedFiles != nullptr )
874     Вызывает OutCreatedFiles->Empty()
878 Если ( FEngineAnalytics::IsAvailable() )
880   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
881   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Template"), TemplateName))
882   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Category"), InProjectInfo.TemplateCategory.ToString()))
883   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ProjectType"), InProjectInfo.bShouldGenerateCode ? TEXT("C++ Code") : TEXT("Content Only")))
884   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Outcome"), bProjectCreationSuccessful ? TEXT("Successful") : TEXT("Failed")))
885   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ProjectID"), *(bProjectCreationSuccessful ? ProjectID.GetValue().ToString() : FString())))
887   Если (InProjectInfo.TargetedHardware.IsSet())
889     Объявляет — UEnum* HardwareClassEnum = StaticEnum<EHardwareClass>();
890     Если (HardwareClassEnum != nullptr)
892       Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HardwareClass"), HardwareClassEnum->GetNameStringByValue(static_cast<int32>(InProjectInfo.TargetedHardware.GetValue()))))
896   Если (InProjectInfo.DefaultGraphicsPerformance.IsSet())
898     Объявляет — UEnum* GraphicsPresetEnum = StaticEnum<EGraphicsPreset>();
899     Если (GraphicsPresetEnum != nullptr)
901       Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("GraphicsPreset"), GraphicsPresetEnum->GetNameStringByValue(static_cast<int32>(InProjectInfo.DefaultGraphicsPerformance.GetValue()))))
905   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.NewProject.ProjectCreated"), EventAttributes)
908 Возвращает bProjectCreationSuccessful
```

<a id="sym-1037248"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 911 · function

```
void GameProjectUtils::CheckForOutOfDateGameProjectFile()
```

AST · строки 911–1055

```
913 Если (FPaths::IsProjectFilePathSet() && !IProjectManager::Get().IsSuppressingProjectFileWrite())
915   Если (IProjectManager::Get().IsCurrentProjectDirty())
917     Объявляет — FText FailMessage;
918     Вызывает TryMakeProjectFileWriteable(FPaths::GetProjectFilePath())
919     Если (!IProjectManager::Get().SaveCurrentProjectToDisk(FailMessage))
921       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailMessage)
926   Объявляет — FProjectStatus ProjectStatus;
927   Объявляет — bool bRequiresUpdate = false;
928   Если (IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus))
930     Если ( ProjectStatus.bRequiresUpdate )
932       Записывает в bRequiresUpdate значение true
933       Вызывает UE_LOGF(LogGameProjectGeneration, Log, "Project %ls requires update. Determined from QueryStatusForCurrentProject", *ProjectStatus.Name)
938   Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
939   Объявляет — TArray<FPluginReferenceDescriptor> NewPluginReferences = Project->Plugins;
940   Перебор — for(FPluginReferenceDescriptor& Reference: NewPluginReferences)
942     Если (Reference.bEnabled)
944       Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(Reference.Name);
945       Если (Plugin.IsValid())
947         Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
948         Если (Reference.MarketplaceURL != Descriptor.MarketplaceURL)
950           Вызывает UE_LOGF(LogGameProjectGeneration, Log, "Project %ls requires update. Plugin %ls MarketplaceURL value in project descriptor (%ls) differs from value in plugin descriptor (%ls) ", *ProjectStatus.Name, *Plugin->GetName(), *Reference.MarketplaceURL, *Descriptor.MarketplaceURL)
953           Записывает в Reference.MarketplaceURL значение Descriptor.MarketplaceURL
954           Записывает в bRequiresUpdate значение true
956         Если (Reference.SupportedTargetPlatforms != Descriptor.SupportedTargetPlatforms)
958           Объявляет — auto CombineStrings = [](const TArray<FString>& Strings) -> FString { TStringBuilder<64> Output; const int32 LastIndex = Strings.Num() - 1; for (int32 I = 0; I <= LastIndex; ++I) { Output += Strings[I]; if (I != LastIndex) { Output += TEXT(", "); } } return FString(Output); };
973           Вызывает UE_LOGF(LogGameProjectGeneration, Log, "Project %ls requires update. Plugin %ls SupportedTargetPlatforms value in project descriptor (%ls) differs from value in plugin descriptor (%ls) ", *ProjectStatus.Name, *Plugin->GetName(), *CombineStrings(Reference.SupportedTargetPlatforms), *CombineStrings(Descriptor.SupportedTargetPlatforms))
976           Записывает в Reference.SupportedTargetPlatforms значение Descriptor.SupportedTargetPlatforms
977           Записывает в bRequiresUpdate значение true
984   Если (bRequiresUpdate)
986     Объявляет — FProjectDescriptorModifier ModifyProject = FProjectDescriptorModifier::CreateLambda( [NewPluginReferences](FProjectDescriptor& Descriptor) { Descriptor.Plugins = NewPluginReferences; return true; });
989     Объявляет — FSimpleDelegate OnUpdateProjectConfirm = FSimpleDelegate::CreateLambda( [ModifyProject]() { UpdateProject_Impl(&ModifyProject); });
992     Объявляет — const FText UpdateProjectText = LOCTEXT("UpdateProjectFilePrompt", "Project file is out of date. Would you like to update it?");
993     Объявляет — const FText UpdateProjectConfirmText = LOCTEXT("UpdateProjectFileConfirm", "Update");
994     Объявляет — const FText UpdateProjectCancelText = LOCTEXT("UpdateProjectFileCancel", "Not Now");
998     Операция — struct FSuppressDialogOptions { static bool ShouldSuppressModal() { bool bSuppressNotification = false; GConfig->GetBool(TEXT("GameProjectUtils"), TEXT("SuppressUpdateProjectFilePromptNotification"), bSuppressNotification, GEditorPerProjectIni); return bSuppressNotification; } static ECheckBoxState GetDontAskAgainCheckBoxState() { // Check the config for any preferences return ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } static void OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState) { // If the user selects to not show this again, set that in the config so we know about it in between sessions const bool bSuppressNotification = (NewState == ECheckBoxState::Checked); GConfig->SetBool(TEXT("GameProjectUtils"), TEXT("SuppressUpdateProjectFilePromptNotification"), bSuppressNotification, GEditorPerProjectIni); } }
1022     Если (FSuppressDialogOptions::ShouldSuppressModal())
1024       Завершает вызов без значения
1027     Объявляет — FNotificationInfo Info(UpdateProjectText);
1028     Записывает в Info.ExpireDuration значение 10.0f
1029     Записывает в Info.bFireAndForget значение true
1030     Записывает в Info.bUseLargeFont значение false
1031     Записывает в Info.bUseThrobber значение false
1032     Записывает в Info.bUseSuccessFailIcons значение false
1033     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(UpdateProjectConfirmText, FText(), OnUpdateProjectConfirm))
1034     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(UpdateProjectCancelText, FText(), FSimpleDelegate::CreateStatic(&GameProjectUtils::OnUpdateProjectCancel)))
1037     Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>::Create(&FSuppressDialogOptions::GetDontAskAgainCheckBoxState)
1038     Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic(&FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged)
1039     Записывает в Info.CheckBoxText значение LOCTEXT("DefaultCheckBoxMessage", "Don't show this again")
1041     Если (UpdateGameProjectNotification.IsValid())
1043       Вызывает UpdateGameProjectNotification.Pin()->ExpireAndFadeout()
1044       Вызывает UpdateGameProjectNotification.Reset()
1047     Записывает в UpdateGameProjectNotification значение FSlateNotificationManager::Get().AddNotification(Info)
1049     Если (UpdateGameProjectNotification.IsValid())
1051       Вызывает UpdateGameProjectNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1037249"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile::__anone8dd7c040202

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 959 · function

```
FString GameProjectUtils::CheckForOutOfDateGameProjectFile::__anone8dd7c040202(const TArray<FString>& Strings)
```

Лямбда AST · строки 959–971

```
958 Захват лямбды — []
960 Объявляет — TStringBuilder<64> Output;
961 Объявляет — const int32 LastIndex = Strings.Num() - 1;
962 Цикл — for (int32 I = 0; I <= LastIndex; ++I)
964   Обновляет Output операцией += с Strings[I]
965   Если (I != LastIndex)
967     Обновляет Output операцией += с TEXT(", ")
970 Возвращает FString(Output)
```

<a id="sym-1037250"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile::__anone8dd7c040302

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 987 · function

```
GameProjectUtils::CheckForOutOfDateGameProjectFile::__anone8dd7c040302(FProjectDescriptor& Descriptor)
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — [NewPluginReferences]
987 Записывает в Descriptor.Plugins значение NewPluginReferences
987 Возвращает true
```

<a id="sym-1037251"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile::__anone8dd7c040402

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 990 · function

```
GameProjectUtils::CheckForOutOfDateGameProjectFile::__anone8dd7c040402()
```

Лямбда AST · строки 990–990

```
990 Захват лямбды — [ModifyProject]
990 Вызывает UpdateProject_Impl(&ModifyProject)
```

<a id="sym-1037252"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile::FSuppressDialogOptions::ShouldSuppressModal

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1000 · function

```
bool GameProjectUtils::CheckForOutOfDateGameProjectFile::FSuppressDialogOptions::ShouldSuppressModal()
```

AST · строки 1000–1005

```
1002 Объявляет — bool bSuppressNotification = false;
1003 Вызывает GConfig->GetBool(TEXT("GameProjectUtils"), TEXT("SuppressUpdateProjectFilePromptNotification"), bSuppressNotification, GEditorPerProjectIni)
1004 Возвращает bSuppressNotification
```

<a id="sym-1037253"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile::FSuppressDialogOptions::GetDontAskAgainCheckBoxState

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1007 · function

```
ECheckBoxState GameProjectUtils::CheckForOutOfDateGameProjectFile::FSuppressDialogOptions::GetDontAskAgainCheckBoxState()
```

AST · строки 1007–1011

```
1010 Возвращает ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1037254"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1013 · function

```
void GameProjectUtils::CheckForOutOfDateGameProjectFile::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 1013–1018

```
1016 Объявляет — const bool bSuppressNotification = (NewState == ECheckBoxState::Checked);
1017 Вызывает GConfig->SetBool(TEXT("GameProjectUtils"), TEXT("SuppressUpdateProjectFilePromptNotification"), bSuppressNotification, GEditorPerProjectIni)
```

<a id="sym-1037255"></a>

## GameProjectUtils::CheckAndWarnProjectFilenameValid

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1057 · function

```
void GameProjectUtils::CheckAndWarnProjectFilenameValid()
```

AST · строки 1057–1092

```
1059 Объявляет — const FString& LoadedProjectFilePath = FPaths::IsProjectFilePathSet() ? FPaths::GetProjectFilePath() : FString();
1060 Если ( !LoadedProjectFilePath.IsEmpty() )
1062   Объявляет — const FString BaseProjectFile = FPaths::GetBaseFilename(LoadedProjectFilePath);
1063   Если ( BaseProjectFile.Len() > MAX_PROJECT_NAME_LENGTH )
1065     Объявляет — FFormatNamedArguments Args;
1066     Вызывает Args.Add( TEXT("MaxProjectNameLength"), MAX_PROJECT_NAME_LENGTH )
1067     Объявляет — const FText WarningReason = FText::Format( LOCTEXT( "WarnProjectNameTooLong", "Project names must not be longer than {MaxProjectNameLength} characters.\nYou might have problems saving or modifying a project with a longer name." ), Args );
1068     Объявляет — const FText WarningReasonOkText = LOCTEXT("WarningReasonOkText", "Ok");
1070     Объявляет — FNotificationInfo Info(WarningReason);
1071     Записывает в Info.bFireAndForget значение false
1072     Записывает в Info.bUseLargeFont значение false
1073     Записывает в Info.bUseThrobber значение false
1074     Записывает в Info.bUseSuccessFailIcons значение false
1075     Записывает в Info.FadeOutDuration значение 3.f
1076     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(WarningReasonOkText, FText(), FSimpleDelegate::CreateStatic(&GameProjectUtils::OnWarningReasonOk)))
1078     Если (WarningProjectNameNotification.IsValid())
1080       Вызывает WarningProjectNameNotification.Pin()->ExpireAndFadeout()
1081       Вызывает WarningProjectNameNotification.Reset()
1084     Записывает в WarningProjectNameNotification значение FSlateNotificationManager::Get().AddNotification(Info)
1086     Если (WarningProjectNameNotification.IsValid())
1088       Вызывает WarningProjectNameNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1037256"></a>

## GameProjectUtils::OnWarningReasonOk

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1094 · function

```
void GameProjectUtils::OnWarningReasonOk()
```

AST · строки 1094–1102

```
1096 Если ( WarningProjectNameNotification.IsValid() )
1098   Вызывает WarningProjectNameNotification.Pin()->SetCompletionState(SNotificationItem::CS_None)
1099   Вызывает WarningProjectNameNotification.Pin()->ExpireAndFadeout()
1100   Вызывает WarningProjectNameNotification.Reset()
```

<a id="sym-1037257"></a>

## GameProjectUtils::UpdateStartupModuleNames

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1104 · function

```
bool GameProjectUtils::UpdateStartupModuleNames(FProjectDescriptor & Descriptor,const TArray<FString> * StartupModuleNames)
```

AST · строки 1104–1121

```
1106 Если (StartupModuleNames == nullptr)
1108   Возвращает false
1112 Вызывает Descriptor.Modules.Empty()
1113 Цикл — for (int32 Idx = 0; Idx < StartupModuleNames->Num(); Idx++)
1115   Вызывает Descriptor.Modules.Add(FModuleDescriptor(*(*StartupModuleNames)[Idx]))
1118 Вызывает ResetCurrentProjectModulesCache()
1120 Возвращает true
```

<a id="sym-1037258"></a>

## GameProjectUtils::UpdateRequiredAdditionalDependencies

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1123 · function

```
bool GameProjectUtils::UpdateRequiredAdditionalDependencies(FProjectDescriptor & Descriptor,TArray<FString> & RequiredDependencies,const FString & ModuleName)
```

AST · строки 1123–1145

```
1125 Объявляет — bool bNeedsUpdate = false;
1127 Перебор — for (auto& ModuleDesc : Descriptor.Modules)
1129   Если (ModuleDesc.Name != *ModuleName)
1131     Переходит к следующей итерации — continue;
1134   Перебор — for (const auto& RequiredDep : RequiredDependencies)
1136     Если (!ModuleDesc.AdditionalDependencies.Contains(RequiredDep))
1138       Вызывает ModuleDesc.AdditionalDependencies.Add(RequiredDep)
1139       Записывает в bNeedsUpdate значение true
1144 Возвращает bNeedsUpdate
```

<a id="sym-1037259"></a>

## GameProjectUtils::UpdateGameProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1147 · function

```
bool GameProjectUtils::UpdateGameProject(const FString & ProjectFile,const FString & EngineIdentifier,FText & OutFailReason)
```

Возвращает результат UpdateGameProjectFile с аргументами ProjectFile, EngineIdentifier, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1147–1150

```
1149 Возвращает UpdateGameProjectFile(ProjectFile, EngineIdentifier, OutFailReason)
```

<a id="sym-1037260"></a>

## GameProjectUtils::OpenAddToProjectDialog

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1152 · function

```
void GameProjectUtils::OpenAddToProjectDialog(const FAddToProjectConfig & Config,EClassDomain InDomain)
```

AST · строки 1152–1206

```
1155 Объявляет — const FVector2D WindowSize = (Config._ParentClass) ? (InDomain == EClassDomain::Blueprint) ? FVector2D(940, 480) : FVector2D(940, 380) : FVector2D(940, 540);
1157 Объявляет — FText WindowTitle = Config._WindowTitle;
1158 Если (WindowTitle.IsEmpty())
1160   Записывает в WindowTitle значение InDomain == EClassDomain::Native ? LOCTEXT("AddCodeWindowHeader_Native", "Add C++ Class") : LOCTEXT("AddCodeWindowHeader_Blueprint", "Add Blueprint Class")
1163 Объявляет — TSharedRef<SCustomDialog> AddCodeWindow = SNew(SCustomDialog) .Title( WindowTitle ) .ClientSize( WindowSize );
1168 Объявляет — TSharedRef<SNewClassDialog> NewClassDialog = SNew(SNewClassDialog) .ParentWindow(AddCodeWindow) .Class(Config._ParentClass) .ClassViewerFilter(Config._AllowableParents) .ClassDomain(InDomain) .FeaturedClasses(Config._FeaturedClasses) .InitialPath(Config._InitialPath) .OnAddedToProject( Config._OnAddedToProject ) .DefaultClassPrefix( Config._DefaultClassPrefix ) .DefaultClassName( Config._DefaultClassName ) .SyncContentBrowserToNewClass(Config._SyncContentBrowserToNewClass);
1181 Вызывает AddCodeWindow->SetContent( NewClassDialog )
1182 Вызывает AddCodeWindow->SetOnCancelHotkeyPressed(FExecuteAction::CreateSP(NewClassDialog, &SNewClassDialog::CancelClicked))
1183 Вызывает AddCodeWindow->SetOnConfirmHotkeyPressed(FExecuteAction::CreateSP(NewClassDialog, &SNewClassDialog::OnConfirmHotkeyPressed))
1184 Вызывает AddCodeWindow->SetWidgetToFocusOnActivate(NewClassDialog->GetWidgetToFocusOnActivate())
1186 Объявляет — TSharedPtr<SWindow> ParentWindow = Config._ParentWindow;
1187 Если (!ParentWindow.IsValid())
1189   Объявляет — static const FName MainFrameModuleName = "MainFrame";
1190   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(MainFrameModuleName);
1191   Записывает в ParentWindow значение MainFrameModule.GetParentWindow()
1194 Если (Config._bModal)
1196   Вызывает FSlateApplication::Get().AddModalWindow(AddCodeWindow, ParentWindow)
1198 Иначе
1198   Если (ParentWindow.IsValid())
1200     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(AddCodeWindow, ParentWindow.ToSharedRef())
1202   Иначе
1204     Вызывает FSlateApplication::Get().AddWindow(AddCodeWindow)
```

<a id="sym-1037261"></a>

## GameProjectUtils::IsValidClassNameForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1208 · function

```
bool GameProjectUtils::IsValidClassNameForCreation(const FString & NewClassName,FText & OutFailReason)
```

AST · строки 1208–1244

```
1210 Если ( NewClassName.IsEmpty() )
1212   Записывает в OutFailReason значение LOCTEXT( "NoClassName", "You must specify a class name." )
1213   Возвращает false
1216 Если ( NewClassName.Contains(TEXT(" ")) )
1218   Записывает в OutFailReason значение LOCTEXT( "ClassNameContainsSpace", "Your class name may not contain a space." )
1219   Возвращает false
1222 Если ( !FChar::IsAlpha(NewClassName[0]) )
1224   Записывает в OutFailReason значение LOCTEXT( "ClassNameMustBeginWithACharacter", "Your class name must begin with an alphabetic character." )
1225   Возвращает false
1228 Если ( NewClassName.Len() > MAX_CLASS_NAME_LENGTH )
1230   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ClassNameTooLong", "The class name must not be longer than {0} characters." ), FText::AsNumber(MAX_CLASS_NAME_LENGTH) )
1231   Возвращает false
1234 Объявляет — FString IllegalNameCharacters;
1235 Если ( !NameContainsOnlyLegalCharacters(NewClassName, IllegalNameCharacters) )
1237   Объявляет — FFormatNamedArguments Args;
1238   Вызывает Args.Add( TEXT("IllegalNameCharacters"), FText::FromString( IllegalNameCharacters ) )
1239   Записывает в OutFailReason значение FText::Format( LOCTEXT( "ClassNameContainsIllegalCharacters", "The class name may not contain the following characters: '{IllegalNameCharacters}'" ), Args )
1240   Возвращает false
1243 Возвращает true
```

<a id="sym-1037262"></a>

## GameProjectUtils::IsValidClassNameForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1246 · function

```
bool GameProjectUtils::IsValidClassNameForCreation(const FString & NewClassName,const FModuleContextInfo & ModuleInfo,const TSet<FString> & DisallowedHeaderNames,FText & OutFailReason)
```

AST · строки 1246–1290

```
1248 Если (!IsValidClassNameForCreation(NewClassName, OutFailReason))
1250   Возвращает false
1254 Цикл — for ( TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt )
1256   Если ( ClassIt->GetName() == NewClassName )
1258     Объявляет — FFormatNamedArguments Args;
1259     Вызывает Args.Add( TEXT("NewClassName"), FText::FromString( NewClassName ) )
1260     Записывает в OutFailReason значение FText::Format( LOCTEXT("ClassNameAlreadyExists", "The name {NewClassName} is already used by another class."), Args )
1261     Возвращает false
1267 Объявляет — FString UnusedFoundPath;
1268 Если ( FindSourceFileInProject(NewClassName + ".h", ModuleInfo.ModuleSourcePath, UnusedFoundPath) )
1270   Объявляет — FFormatNamedArguments Args;
1271   Вызывает Args.Add( TEXT("NewClassName"), FText::FromString( NewClassName ) )
1272   Записывает в OutFailReason значение FText::Format( LOCTEXT("ClassNameAlreadyExists", "The name {NewClassName} is already used by another class."), Args )
1273   Возвращает false
1279 Объявляет — FString UnusedFoundPath;
1280 Если (DisallowedHeaderNames.Contains(NewClassName))
1282   Объявляет — FFormatNamedArguments Args;
1283   Вызывает Args.Add(TEXT("NewHeaderName"), FText::FromString(NewClassName + ".h"))
1284   Записывает в OutFailReason значение FText::Format(LOCTEXT("HeaderNameAlreadyExists", "The file {NewHeaderName} already exists elsewhere in the engine."), Args)
1285   Возвращает false
1289 Возвращает true
```

<a id="sym-1037263"></a>

## GameProjectUtils::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1292 · function

```
bool GameProjectUtils::IsValidBaseClassForCreation(const UClass * InClass,const FModuleContextInfo & InModuleInfo)
```

AST · строки 1292–1300

```
1294 Объявляет — auto DoesClassNeedAPIExport = [&InModuleInfo](const FString& InClassModuleName) -> bool { return InModuleInfo.ModuleName != InClassModuleName; };
1299 Возвращает IsValidBaseClassForCreation_Internal(InClass, FDoesClassNeedAPIExportCallback::CreateLambda(DoesClassNeedAPIExport))
```

<a id="sym-1037264"></a>

## GameProjectUtils::IsValidBaseClassForCreation::__anone8dd7c040502

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1295 · function

```
bool GameProjectUtils::IsValidBaseClassForCreation::__anone8dd7c040502(const FString& InClassModuleName)
```

Лямбда AST · строки 1295–1297

```
1294 Захват лямбды — [&InModuleInfo]
1296 Возвращает InModuleInfo.ModuleName != InClassModuleName
```

<a id="sym-1037265"></a>

## GameProjectUtils::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1302 · function

```
bool GameProjectUtils::IsValidBaseClassForCreation(const UClass * InClass,const TArray<FModuleContextInfo> & InModuleInfoArray)
```

AST · строки 1302–1317

```
1304 Объявляет — auto DoesClassNeedAPIExport = [&InModuleInfoArray](const FString& InClassModuleName) -> bool { for(const FModuleContextInfo& ModuleInfo : InModuleInfoArray) { if(ModuleInfo.ModuleName == InClassModuleName) { return false; } } return true; };
1316 Возвращает IsValidBaseClassForCreation_Internal(InClass, FDoesClassNeedAPIExportCallback::CreateLambda(DoesClassNeedAPIExport))
```

<a id="sym-1037266"></a>

## GameProjectUtils::IsValidBaseClassForCreation::__anone8dd7c040602

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1305 · function

```
bool GameProjectUtils::IsValidBaseClassForCreation::__anone8dd7c040602(const FString& InClassModuleName)
```

Лямбда AST · строки 1305–1314

```
1304 Захват лямбды — [&InModuleInfoArray]
1306 Перебор — for(const FModuleContextInfo& ModuleInfo : InModuleInfoArray)
1308   Если (ModuleInfo.ModuleName == InClassModuleName)
1310     Возвращает false
1313 Возвращает true
```

<a id="sym-1037267"></a>

## GameProjectUtils::IsValidBaseClassForCreation_Internal

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1319 · function

```
bool GameProjectUtils::IsValidBaseClassForCreation_Internal(const UClass * InClass,const FDoesClassNeedAPIExportCallback & InDoesClassNeedAPIExport)
```

AST · строки 1319–1339

```
1322 Объявляет — const bool bIsBlueprintClass = (InClass->ClassGeneratedBy != nullptr);
1325 Объявляет — const bool bIsExplicitlyUObject = (InClass == UObject::StaticClass());
1328 Объявляет — const FString ClassModuleName = InClass->GetOutermost()->GetName().RightChop( FString(TEXT("/Script/")).Len() );
1329 Объявляет — const bool bNeedsAPI = !bIsExplicitlyUObject && InDoesClassNeedAPIExport.Execute(ClassModuleName);
1333 Объявляет — const bool bHasAPI = InClass->HasAnyClassFlags(CLASS_RequiredAPI) || InClass->HasAnyClassFlags(CLASS_MinimalAPI);
1336 Объявляет — const bool bIsInterface = InClass->IsChildOf(UInterface::StaticClass());
1338 Возвращает !bIsBlueprintClass && (!bNeedsAPI || bHasAPI) && !bIsInterface
```

<a id="sym-1037268"></a>

## GameProjectUtils::AddCodeToProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1341 · function

```
GameProjectUtils::EAddCodeToProjectResult GameProjectUtils::AddCodeToProject(const FString & NewClassName,const FString & NewClassPath,const FModuleContextInfo & ModuleInfo,const FNewClassInfo ParentClassInfo,const TSet<FString> & DisallowedHeaderNames,FString & OutHeaderFilePath,FString & OutCppFilePath,FText & OutFailReason)
```

AST · строки 1341–1345

```
1343 Объявляет — EReloadStatus OutReloadStatus;
1344 Возвращает AddCodeToProject(NewClassName, NewClassPath, ModuleInfo, ParentClassInfo, DisallowedHeaderNames, OutHeaderFilePath, OutCppFilePath, OutFailReason, OutReloadStatus)
```

<a id="sym-1037269"></a>

## GameProjectUtils::AddCodeToProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1347 · function

```
GameProjectUtils::EAddCodeToProjectResult GameProjectUtils::AddCodeToProject(const FString & NewClassName,const FString & NewClassPath,const FModuleContextInfo & ModuleInfo,const FNewClassInfo ParentClassInfo,const TSet<FString> & DisallowedHeaderNames,FString & OutHeaderFilePath,FString & OutCppFilePath,FText & OutFailReason,EReloadStatus & OutReloadStatus)
```

AST · строки 1347–1365

```
1349 Объявляет — const EAddCodeToProjectResult Result = AddCodeToProject_Internal(NewClassName, NewClassPath, ModuleInfo, ParentClassInfo, DisallowedHeaderNames, OutHeaderFilePath, OutCppFilePath, OutFailReason, OutReloadStatus);
1351 Если ( FEngineAnalytics::IsAvailable() )
1353   Объявляет — const FString ParentClassName = ParentClassInfo.GetClassNameCPP();
1355   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
1356   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ParentClass"), ParentClassName.IsEmpty() ? TEXT("None") : ParentClassName))
1357   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Outcome"), Result == EAddCodeToProjectResult::Succeeded ? TEXT("Successful") : TEXT("Failed")))
1358   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FailureReason"), OutFailReason.ToString()))
1359   Вызывает EventAttributes.Emplace(TEXT("Enterprise"), IProjectManager::Get().IsEnterpriseProject())
1361   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT( "Editor.AddCodeToProject.CodeAdded" ), EventAttributes )
1364 Возвращает Result
```

<a id="sym-1037270"></a>

## GameProjectUtils::LoadTemplateCategories

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1367 · function

```
UTemplateCategories * GameProjectUtils::LoadTemplateCategories(const FString & RootDir)
```

AST · строки 1367–1389

```
1369 Объявляет — UTemplateCategories* TemplateCategories = nullptr;
1371 Объявляет — FString TemplateCategoriesIniFilename = RootDir / TEXT("TemplateCategories.ini");
1372 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*TemplateCategoriesIniFilename))
1374   Записывает в TemplateCategories значение NewObject<UTemplateCategories>()
1375   Вызывает TemplateCategories->LoadConfig(UTemplateCategories::StaticClass(), *TemplateCategoriesIniFilename)
1377   Перебор — for (FTemplateCategoryDef& Category : TemplateCategories->Categories)
1380     Объявляет — FString TemplateCategoryIcon = RootDir / Category.Icon;
1381     Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*TemplateCategoryIcon))
1383       Записывает в Category.Icon значение TemplateCategoryIcon
1388 Возвращает TemplateCategories
```

<a id="sym-1037271"></a>

## GameProjectUtils::LoadTemplateDefs

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1391 · function

```
UTemplateProjectDefs * GameProjectUtils::LoadTemplateDefs(const FString & ProjectDirectory)
```

AST · строки 1391–1449

```
1393 Объявляет — UTemplateProjectDefs* TemplateDefs = nullptr;
1395 Объявляет — const FString TemplateDefsIniFilename = FConfigCacheIni::NormalizeConfigIniPath(ProjectDirectory / TEXT("Config") / GetTemplateDefsFilename());
1396 Если ( FPlatformFileManager::Get().GetPlatformFile().FileExists(*TemplateDefsIniFilename) )
1398   Объявляет — UClass* ClassToConstruct = UDefaultTemplateProjectDefs::StaticClass();
1401   Объявляет — FString ClassName;
1402   Объявляет — const bool bFoundValue = GConfig->GetString(*UTemplateProjectDefs::StaticClass()->GetPathName(), TEXT("TemplateProjectDefsClass"), ClassName, TemplateDefsIniFilename);
1403   Если (bFoundValue && ClassName.Len() > 0)
1405     Объявляет — UClass* OverrideClass = UClass::TryFindTypeSlow<UClass>(ClassName);
1406     Если (nullptr != OverrideClass)
1408       Записывает в ClassToConstruct значение OverrideClass
1410     Иначе
1412       Вызывает UE_LOGF(LogGameProjectGeneration, Error, "Failed to find template project defs class '%ls', using default.", *ClassName)
1416   Записывает в TemplateDefs значение NewObject<UTemplateProjectDefs>(GetTransientPackage(), ClassToConstruct)
1417   Вызывает TemplateDefs->LoadConfig(UTemplateProjectDefs::StaticClass(), *TemplateDefsIniFilename)
1419   Если (TemplateDefs->HiddenSettings.Num() > 1 && TemplateDefs->HiddenSettings.Contains(ETemplateSetting::All))
1421     Вызывает UE_LOGF(LogGameProjectGeneration, Warning, "Template '%ls' contains 'All' in HiddenSettings in addition to other entries. This is a mistake, and means that all settings will be hidden.", *ProjectDirectory)
1424   Если (TemplateDefs->Variants.Num() > 0)
1426     Объявляет — TSet<FName> VariantNames;
1427     Цикл — for (TArray<FTemplateVariant>::TIterator It = TemplateDefs->Variants.CreateIterator(); It; ++It)
1429       Объявляет — const FTemplateVariant& Variant = *It;
1430       Если (VariantNames.Contains(Variant.Name))
1432         Вызывает UE_LOGF(LogGameProjectGeneration, Warning, "Template '%ls' contains multiple Variants with the name '%ls', only the first one will be kept.", *ProjectDirectory, *Variant.Name.ToString())
1434       Иначе
1434         Если (Variant.Name.IsNone())
1436           Вызывает UE_LOGF(LogGameProjectGeneration, Error, "Template '%ls' contains a Variant with the name '%ls' which is not allowed, it will be discarded.", *ProjectDirectory, *Variant.Name.ToString())
1438         Иначе
1440           Вызывает VariantNames.Add(Variant.Name)
1441           Переходит к следующей итерации — continue;
1443       Вызывает It.RemoveCurrent()
1448 Возвращает TemplateDefs
```

<a id="sym-1037272"></a>

## GameProjectUtils::GenerateProjectFromScratch

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1451 · function

```
TOptional<FGuid> GameProjectUtils::GenerateProjectFromScratch(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog)
```

AST · строки 1451–1563

```
1453 Объявляет — FScopedSlowTask SlowTask(5);
1455 Объявляет — const FString NewProjectFolder = FPaths::GetPath(InProjectInfo.ProjectFilename);
1456 Объявляет — const FString NewProjectName = FPaths::GetBaseFilename(InProjectInfo.ProjectFilename);
1457 Объявляет — TArray<FString> CreatedFiles;
1459 Вызывает SlowTask.EnterProgressFrame()
1461 Вызывает ResetCurrentProjectModulesCache()
1463 Объявляет — FGuid ProjectID;
1465 Если (!GenerateConfigFiles(InProjectInfo, CreatedFiles, OutFailReason, ProjectID))
1467   Возвращает TOptional<FGuid>()
1471 Объявляет — const FString ContentFolder = NewProjectFolder / TEXT("Content");
1472 Если ( !IFileManager::Get().MakeDirectory(*ContentFolder) )
1474   Объявляет — FFormatNamedArguments Args;
1475   Вызывает Args.Add( TEXT("ContentFolder"), FText::FromString( ContentFolder ) )
1476   Записывает в OutFailReason значение FText::Format( LOCTEXT("FailedToCreateContentFolder", "Failed to create the content folder {ContentFolder}"), Args )
1477   Возвращает TOptional<FGuid>()
1480 Вызывает SlowTask.EnterProgressFrame()
1482 Объявляет — TArray<FString> StartupModuleNames;
1483 Если ( InProjectInfo.bShouldGenerateCode )
1485   Объявляет — FScopedSlowTask LocalScope(2);
1487   Вызывает LocalScope.EnterProgressFrame()
1489   Если ( !GenerateBasicSourceCode(NewProjectFolder / TEXT("Source"), NewProjectName, NewProjectFolder, StartupModuleNames, CreatedFiles, OutFailReason) )
1491     Возвращает TOptional<FGuid>()
1494   Вызывает LocalScope.EnterProgressFrame()
1496   Если ( !GenerateGameFrameworkSourceCode(NewProjectFolder / TEXT("Source"), NewProjectName, CreatedFiles, OutFailReason) )
1498     Возвращает TOptional<FGuid>()
1502 Вызывает SlowTask.EnterProgressFrame()
1507 Объявляет — FProjectDescriptor Project;
1508 Цикл — for(int32 Idx = 0; Idx < StartupModuleNames.Num(); Idx++)
1510   Вызывает Project.Modules.Add(FModuleDescriptor(*StartupModuleNames[Idx]))
1522 Объявляет — TSharedPtr<IPlugin> ModelingModePlugin = IPluginManager::Get().FindPlugin(TEXT("ModelingToolsEditorMode"));
1523 Если ( ModelingModePlugin.IsValid() )
1525   Объявляет — FPluginReferenceDescriptor ModelingModeDescriptor(ModelingModePlugin->GetName(), true);
1526   Вызывает ModelingModeDescriptor.TargetAllowList.Add(EBuildTargetType::Editor)
1527   Вызывает Project.Plugins.Add(ModelingModeDescriptor)
1530 Записывает в Project.bIsEnterpriseProject значение InProjectInfo.bIsEnterpriseProject
1533 Объявляет — FText LocalFailReason;
1534 Если (!Project.Save(InProjectInfo.ProjectFilename, LocalFailReason))
1536   Записывает в OutFailReason значение LocalFailReason
1537   Возвращает TOptional<FGuid>()
1539 Вызывает CreatedFiles.Add(InProjectInfo.ProjectFilename)
1542 Если (!SetEngineAssociationForForeignProject(InProjectInfo.ProjectFilename, OutFailReason))
1544   Возвращает TOptional<FGuid>()
1548 Вызывает SlowTask.EnterProgressFrame()
1550 Если ( InProjectInfo.bShouldGenerateCode )
1553   Если ( !GenerateCodeProjectFiles(InProjectInfo.ProjectFilename, OutFailReason, OutFailLog) )
1555     Возвращает TOptional<FGuid>()
1559 Вызывает SlowTask.EnterProgressFrame()
1561 Вызывает UE_LOGF(LogGameProjectGeneration, Log, "Created new project with %d files (plus project files)", CreatedFiles.Num())
1562 Возвращает ProjectID
```

<a id="sym-1037273"></a>

## SaveConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1565 · function

```
bool SaveConfigValues(const FProjectInformation & InProjectInfo,const TArray<FTemplateConfigValue> & ConfigValues,FText & OutFailReason)
```

AST · строки 1565–1670

```
1567 Объявляет — const FString ProjectConfigPath = FPaths::GetPath(InProjectInfo.ProjectFilename) / TEXT("Config");
1570 Перебор — for (const FTemplateConfigValue& ConfigValue : ConfigValues)
1572   Объявляет — const FString IniFilename = ProjectConfigPath / ConfigValue.ConfigFile;
1573   Объявляет — bool bSuccessfullyProcessed = false;
1575   Объявляет — TArray<FString> FileLines;
1576   Если (FFileHelper::LoadANSITextFileToStrings(*IniFilename, &IFileManager::Get(), FileLines))
1578     Объявляет — FString FileOutput;
1579     Объявляет — const FString TargetSection = ConfigValue.ConfigSection;
1580     Объявляет — FString CurSection;
1581     Объявляет — bool bFoundTargetKey = false;
1582     Перебор — for (const FString& LineIn : FileLines)
1584       Объявляет — FString Line = LineIn;
1585       Вызывает Line.TrimStartAndEndInline()
1587       Объявляет — bool bShouldExcludeLineFromOutput = false;
1590       Если (!bFoundTargetKey)
1592         Если (Line.Len() == 0)
1596         Иначе
1596           Если (Line.StartsWith(TEXT(";")))
1600           Иначе
1600             Если (Line.StartsWith(TEXT("[")))
1604               Если (CurSection == TargetSection)
1606                 Обновляет FileOutput операцией += с ConfigValue.ConfigKey + TEXT("=") + ConfigValue.ConfigValue + LINE_TERMINATOR + LINE_TERMINATOR
1607                 Записывает в bFoundTargetKey значение true
1611               Записывает в CurSection значение Line.Mid(1, Line.Len() - 2)
1614             Иначе
1614               Если (CurSection == TargetSection)
1617                 Объявляет — const int32 EqualsIdx = Line.Find(TEXT("="));
1618                 Если (EqualsIdx != INDEX_NONE)
1621                   Объявляет — const FString Key = Line.Left(EqualsIdx);
1622                   Если (Key == ConfigValue.ConfigKey)
1625                     Обновляет FileOutput операцией += с ConfigValue.ConfigKey + TEXT("=") + ConfigValue.ConfigValue + LINE_TERMINATOR
1626                     Записывает в bShouldExcludeLineFromOutput значение ConfigValue.bShouldReplaceExistingValue
1627                     Записывает в bFoundTargetKey значение true
1634       Если (!bShouldExcludeLineFromOutput)
1636         Обновляет FileOutput операцией += с Line
1637         Если (&LineIn != &FileLines.Last())
1640           Обновляет FileOutput операцией += с LINE_TERMINATOR
1646     Если (!bFoundTargetKey)
1649       Если (CurSection != TargetSection)
1651         Обновляет FileOutput операцией += с LINE_TERMINATOR
1652         Обновляет FileOutput операцией += с FString::Printf(TEXT("[%s]"), *TargetSection) + LINE_TERMINATOR
1656       Обновляет FileOutput операцией += с ConfigValue.ConfigKey + TEXT("=") + ConfigValue.ConfigValue + LINE_TERMINATOR
1659     Если (!FFileHelper::SaveStringToFile(FileOutput, *IniFilename))
1661       Объявляет — FFormatNamedArguments Args;
1662       Вызывает Args.Add(TEXT("ConfigFile"), FText::FromString(IniFilename))
1663       Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToFixUpConfigFile", "Failed to process file {ConfigFile}."), Args)
1664       Возвращает false
1669 Возвращает true
```

<a id="sym-1037274"></a>

## GetReplacePlaceholder

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1672 · function

```
FString GetReplacePlaceholder(int Idx)
```

AST · строки 1672–1675

```
1674 Возвращает FString::Printf(TEXT("{{{REPLACE:%d}}}"), Idx)
```

<a id="sym-1037275"></a>

## GameProjectUtils::CreateProjectFromTemplate

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1677 · function

```
TOptional<FGuid> GameProjectUtils::CreateProjectFromTemplate(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog,TArray<FString> * OutCreatedFiles)
```

AST · строки 1677–1994

```
1679 Объявляет — FScopedSlowTask SlowTask(10);
1681 Объявляет — const FString ProjectName = FPaths::GetBaseFilename(InProjectInfo.ProjectFilename);
1682 Объявляет — const FString TemplateName = FPaths::GetBaseFilename(InProjectInfo.TemplateFile);
1683 Объявляет — const FString SrcFolder = FPaths::GetPath(InProjectInfo.TemplateFile);
1684 Объявляет — const FString DestFolder = FPaths::GetPath(InProjectInfo.ProjectFilename);
1686 Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*InProjectInfo.TemplateFile))
1688   Объявляет — FFormatNamedArguments Args;
1689   Вызывает Args.Add( TEXT("TemplateFile"), FText::FromString( InProjectInfo.TemplateFile ) )
1690   Записывает в OutFailReason значение FText::Format( LOCTEXT("InvalidTemplate_MissingProject", "Template project \"{TemplateFile}\" does not exist."), Args )
1691   Возвращает TOptional<FGuid>()
1694 Вызывает SlowTask.EnterProgressFrame()
1696 Объявляет — UTemplateProjectDefs* TemplateDefs = LoadTemplateDefs(SrcFolder);
1697 Если (TemplateDefs == nullptr)
1699   Объявляет — FFormatNamedArguments Args;
1700   Вызывает Args.Add( TEXT("TemplateFile"), FText::FromString( FPaths::GetBaseFilename(InProjectInfo.TemplateFile) ) )
1701   Вызывает Args.Add( TEXT("TemplateDefinesFile"), FText::FromString( GetTemplateDefsFilename() ) )
1702   Записывает в OutFailReason значение FText::Format( LOCTEXT("InvalidTemplate_MissingDefs", "Template project \"{TemplateFile}\" does not have definitions file: '{TemplateDefinesFile}'."), Args )
1703   Возвращает TOptional<FGuid>()
1706 Вызывает SlowTask.EnterProgressFrame()
1709 Объявляет — const FString DestContentFolder = DestFolder / TEXT("Content");
1710 Если (!IFileManager::Get().MakeDirectory(*DestContentFolder, true))
1712   Объявляет — FFormatNamedArguments FailArgs;
1713   Вызывает FailArgs.Add(TEXT("DestContentFolder"), FText::FromString(DestContentFolder))
1714   Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToCreateDirectory", "Failed to create directory \"{DestContentFolder}\"."), FailArgs)
1715   Возвращает TOptional<FGuid>()
1719 Объявляет — FTemplateReplacement& DefaultBuildSettingsRepl = TemplateDefs->ReplacementsInFiles.AddZeroed_GetRef();
1720 Вызывает DefaultBuildSettingsRepl.Extensions.Add("cs")
1721 Записывает в DefaultBuildSettingsRepl.From значение TEXT("BuildSettingsVersion.Latest")
1722 Записывает в DefaultBuildSettingsRepl.To значение GetDefaultBuildSettingsVersion()
1723 Записывает в DefaultBuildSettingsRepl.bCaseSensitive значение true
1726 Вызывает TemplateDefs->FixupStrings(TemplateName, ProjectName)
1729 Объявляет — TSet<FString> ReplacementsInFilesExtensions;
1730 Перебор — for ( const FTemplateReplacement& Replacement : TemplateDefs->ReplacementsInFiles )
1732   Вызывает ReplacementsInFilesExtensions.Append(Replacement.Extensions)
1736 Объявляет — TArray<FString> CreatedFiles;
1738 Вызывает SlowTask.EnterProgressFrame()
1741 Объявляет — TArray<FString> FilesToCopy;
1742 Объявляет — TArray<FString> FilesThatNeedContentsReplaced;
1743 Объявляет — TMap<FString, FString> ClassRenames;
1744 Вызывает IFileManager::Get().FindFilesRecursive(FilesToCopy, *SrcFolder, TEXT("*"), /*Files=*/true, /*Directories=*/false)
1746 Вызывает SlowTask.EnterProgressFrame()
1749 Объявляет — FScopedSlowTask InnerSlowTask(static_cast<float>(FilesToCopy.Num()));
1750 Перебор — for ( const FString& SrcFilename : FilesToCopy )
1753   Объявляет — FFormatNamedArguments Args;
1754   Вызывает Args.Add( TEXT("SrcFilename"), FText::FromString( FPaths::GetCleanFilename(SrcFilename) ) )
1755   Вызывает InnerSlowTask.EnterProgressFrame(1, FText::Format( LOCTEXT( "CreatingProjectStatus_CopyingFile", "Copying File {SrcFilename}..." ), Args ))
1758   Объявляет — const FString SrcFileSubpath = SrcFilename.RightChop(SrcFolder.Len() + 1);
1761   Если ( TemplateDefs->FilesToIgnore.Contains(SrcFileSubpath) )
1764     Переходит к следующей итерации — continue;
1768   Если ( const FString* IgnoredFolder = TemplateDefs->FoldersToIgnore.FindByPredicate([&SrcFileSubpath](const FString& Ignore){ return SrcFileSubpath.StartsWith(Ignore + TEXT("/")); }) )
1771     Вызывает UE_LOGF(LogGameProjectGeneration, Verbose, "'%ls': Skipping as it is in an ignored folder '%ls'", *SrcFilename, **IgnoredFolder)
1772     Переходит к следующей итерации — continue;
1776   Объявляет — FString DestFileSubpathWithoutFilename = FPaths::GetPath(SrcFileSubpath) + TEXT("/");
1777   Перебор — for ( const FTemplateFolderRename& FolderRename : TemplateDefs->FolderRenames )
1779     Если ( SrcFileSubpath.StartsWith(FolderRename.From + TEXT("/")) )
1782       Записывает в DestFileSubpathWithoutFilename значение FolderRename.To / DestFileSubpathWithoutFilename.RightChop( FolderRename.From.Len() )
1783       Вызывает UE_LOGF(LogGameProjectGeneration, Verbose, "'%ls': Moving to '%ls' as it matched folder rename ('%ls'->'%ls')", *SrcFilename, *DestFileSubpathWithoutFilename, *FolderRename.From, *FolderRename.To)
1788   Объявляет — FString DestBaseFilename = FPaths::GetBaseFilename(SrcFileSubpath);
1789   Объявляет — const FString FileExtension = FPaths::GetExtension(SrcFileSubpath);
1790   Перебор — for ( const FTemplateReplacement& Replacement : TemplateDefs->FilenameReplacements )
1792     Если ( Replacement.Extensions.Contains( FileExtension ) )
1795       Объявляет — FString LastDestBaseFilename = DestBaseFilename;
1796       Записывает в DestBaseFilename значение DestBaseFilename.Replace(*Replacement.From, *Replacement.To, Replacement.bCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase)
1798       Если (LastDestBaseFilename != DestBaseFilename)
1800         Вызывает UE_LOGF(LogGameProjectGeneration, Verbose, "'%ls': Renaming to '%ls/%ls' as it matched file rename ('%ls'->'%ls')", *SrcFilename, *DestFileSubpathWithoutFilename, *DestBaseFilename, *Replacement.From, *Replacement.To)
1806   Объявляет — const FString DestFilename = DestFolder / DestFileSubpathWithoutFilename + DestBaseFilename + TEXT(".") + FileExtension;
1807   Если ( IFileManager::Get().Copy(*DestFilename, *SrcFilename) == COPY_OK )
1809     Вызывает CreatedFiles.Add(DestFilename)
1811     Если ( ReplacementsInFilesExtensions.Contains(FileExtension) )
1813       Вызывает FilesThatNeedContentsReplaced.Add(DestFilename)
1817     Если (FPaths::GetBaseFilename(SrcFilename) != FPaths::GetBaseFilename(DestFilename) && TemplateDefs->IsClassRename(DestFilename, SrcFilename, FileExtension))
1821       Вызывает ClassRenames.Add(FPaths::GetBaseFilename(SrcFilename), FPaths::GetBaseFilename(DestFilename))
1824   Иначе
1826     Объявляет — FFormatNamedArguments FailArgs;
1827     Вызывает FailArgs.Add(TEXT("SrcFilename"), FText::FromString(SrcFilename))
1828     Вызывает FailArgs.Add(TEXT("DestFilename"), FText::FromString(DestFilename))
1829     Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToCopyFile", "Failed to copy \"{SrcFilename}\" to \"{DestFilename}\"."), FailArgs)
1830     Возвращает TOptional<FGuid>()
1835 Вызывает SlowTask.EnterProgressFrame()
1838 Объявляет — FScopedSlowTask InnerSlowTask(static_cast<float>(FilesThatNeedContentsReplaced.Num()));
1841 Перебор — for ( const FString& FileToFix : FilesThatNeedContentsReplaced )
1843   Вызывает InnerSlowTask.EnterProgressFrame()
1845   Объявляет — bool bSuccessfullyProcessed = false;
1847   Объявляет — FString FileContents;
1848   Если ( FFileHelper::LoadFileToString(FileContents, *FileToFix) )
1851     Цикл — for (int Idx = 0; Idx < TemplateDefs->ReplacementsInFiles.Num(); Idx++)
1853       Объявляет — const FTemplateReplacement& Replacement = TemplateDefs->ReplacementsInFiles[Idx];
1854       Если (Replacement.Extensions.Contains(FPaths::GetExtension(FileToFix)))
1856         Объявляет — FString Placeholder = GetReplacePlaceholder(Idx);
1857         Вызывает FileContents.ReplaceInline(*Replacement.From, *Placeholder, Replacement.bCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase)
1860     Цикл — for (int Idx = 0; Idx < TemplateDefs->ReplacementsInFiles.Num(); Idx++)
1862       Объявляет — const FTemplateReplacement& Replacement = TemplateDefs->ReplacementsInFiles[Idx];
1863       Если (Replacement.Extensions.Contains(FPaths::GetExtension(FileToFix)))
1865         Объявляет — FString Placeholder = GetReplacePlaceholder(Idx);
1866         Вызывает FileContents.ReplaceInline(*Placeholder, *Replacement.To, ESearchCase::CaseSensitive)
1870     Если ( FFileHelper::SaveStringToFile(FileContents, *FileToFix) )
1872       Записывает в bSuccessfullyProcessed значение true
1876   Если ( !bSuccessfullyProcessed )
1878     Объявляет — FFormatNamedArguments Args;
1879     Вызывает Args.Add( TEXT("FileToFix"), FText::FromString( FileToFix ) )
1880     Записывает в OutFailReason значение FText::Format( LOCTEXT("FailedToFixUpFile", "Failed to process file \"{FileToFix}\"."), Args )
1881     Возвращает TOptional<FGuid>()
1886 Вызывает SlowTask.EnterProgressFrame()
1889 Объявляет — TArray<FTemplateConfigValue> ConfigValuesToSet;
1891 Вызывает AddHardwareConfigValues(InProjectInfo, ConfigValuesToSet)
1893 Вызывает AddLumenConfigValues(InProjectInfo, ConfigValuesToSet, /* do not disable static lighting, as some templates need it */ false)
1894 Вызывает AddRaytracingConfigValues(InProjectInfo, ConfigValuesToSet)
1895 Вызывает AddSubstrateConfigValues(InProjectInfo, ConfigValuesToSet)
1896 Вызывает AddNewProjectDefaultShadowConfigValues(InProjectInfo, ConfigValuesToSet)
1897 Вызывает AddPostProcessingConfigValues(InProjectInfo, ConfigValuesToSet)
1898 Вызывает AddWorldPartitionConfigValues(InProjectInfo, ConfigValuesToSet)
1899 Вызывает AddUserInterfaceEngineConfigValues(InProjectInfo, ConfigValuesToSet)
1900 Вызывает AddUserInterfaceGameConfigValues(InProjectInfo, ConfigValuesToSet)
1902 Вызывает TemplateDefs->AddConfigValues(ConfigValuesToSet, TemplateName, ProjectName, InProjectInfo.bShouldGenerateCode)
1904 Объявляет — FGuid ProjectID = FGuid::NewGuid();
1905 Вызывает ConfigValuesToSet.Emplace(TEXT("DefaultGame.ini"), TEXT("/Script/EngineSettings.GeneralProjectSettings"), TEXT("ProjectID"), ProjectID.ToString(), /*InShouldReplaceExistingValue=*/true)
1908 Перебор — for (const TPair<FString, FString>& Rename : ClassRenames)
1910   Объявляет — const FString ClassRedirectString = FString::Printf(TEXT("(OldClassName=\"%s\",NewClassName=\"%s\")"), *Rename.Key, *Rename.Value);
1911   Вызывает ConfigValuesToSet.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/Engine.Engine"), TEXT("+ActiveClassRedirects"), *ClassRedirectString, /*InShouldReplaceExistingValue=*/false)
1914 Вызывает SlowTask.EnterProgressFrame()
1916 Если (!SaveConfigValues(InProjectInfo, ConfigValuesToSet, OutFailReason))
1918   Возвращает TOptional<FGuid>()
1921 Если (!AddSharedContentToProject(InProjectInfo, CreatedFiles, OutFailReason))
1923   Возвращает TOptional<FGuid>()
1926 Если (!TemplateDefs->PreGenerateProject(DestFolder, SrcFolder, InProjectInfo.ProjectFilename, InProjectInfo.TemplateFile, InProjectInfo.bShouldGenerateCode, OutFailReason))
1928   Возвращает TOptional<FGuid>()
1931 Вызывает SlowTask.EnterProgressFrame()
1936 Объявляет — FProjectDescriptor Project;
1937 Если (!Project.Load(InProjectInfo.TemplateFile, OutFailReason))
1939   Возвращает TOptional<FGuid>()
1943 Вызывает Project.EngineAssociation.Empty()
1944 Записывает в Project.EpicSampleNameHash значение 0
1947 Объявляет — const FString BaseSourceName = FPaths::GetBaseFilename(InProjectInfo.TemplateFile);
1948 Объявляет — const FString BaseNewName = FPaths::GetBaseFilename(InProjectInfo.ProjectFilename);
1949 Перебор — for (FModuleDescriptor& ModuleInfo : Project.Modules)
1951   Записывает в ModuleInfo.Name значение FName(*ModuleInfo.Name.ToString().Replace(*BaseSourceName, *BaseNewName))
1955 Если (!Project.Save(InProjectInfo.ProjectFilename, OutFailReason))
1957   Возвращает TOptional<FGuid>()
1961 Если (!SetEngineAssociationForForeignProject(InProjectInfo.ProjectFilename, OutFailReason))
1963   Возвращает TOptional<FGuid>()
1967 Вызывает CreatedFiles.Add(InProjectInfo.ProjectFilename)
1970 Вызывает SlowTask.EnterProgressFrame()
1972 Если (InProjectInfo.bShouldGenerateCode)
1975   Если (!GenerateCodeProjectFiles(InProjectInfo.ProjectFilename, OutFailReason, OutFailLog))
1977     Возвращает TOptional<FGuid>()
1981 Вызывает SlowTask.EnterProgressFrame()
1983 Если (!TemplateDefs->PostGenerateProject(DestFolder, SrcFolder, InProjectInfo.ProjectFilename, InProjectInfo.TemplateFile, InProjectInfo.bShouldGenerateCode, OutFailReason))
1985   Возвращает TOptional<FGuid>()
1988 Если (OutCreatedFiles != nullptr)
1990   Вызывает OutCreatedFiles->Append(CreatedFiles)
1993 Возвращает ProjectID
```

<a id="sym-1037276"></a>

## GameProjectUtils::CreateProjectFromTemplate::__anone8dd7c040702

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1768 · function

```
GameProjectUtils::CreateProjectFromTemplate::__anone8dd7c040702(const FString& Ignore)
```

Лямбда AST · строки 1768–1768

```
1768 Захват лямбды — [&SrcFileSubpath]
1768 Возвращает SrcFileSubpath.StartsWith(Ignore + TEXT("/"))
```

<a id="sym-1037277"></a>

## GameProjectUtils::SetEngineAssociationForForeignProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 1996 · function

```
bool GameProjectUtils::SetEngineAssociationForForeignProject(const FString & ProjectFileName,FText & OutFailReason)
```

AST · строки 1996–2007

```
1998 Если (FUProjectDictionary(FPaths::RootDir()).IsForeignProject(ProjectFileName))
2000   Если (!FDesktopPlatformModule::Get()->SetEngineIdentifierForProject(ProjectFileName, FDesktopPlatformModule::Get()->GetCurrentEngineIdentifier()))
2002     Записывает в OutFailReason значение LOCTEXT("FailedToSetEngineIdentifier", "Couldn't set engine identifier for project")
2003     Возвращает false
2006 Возвращает true
```

<a id="sym-1037278"></a>

## GameProjectUtils::GetTemplateDefsFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2009 · function

```
FString GameProjectUtils::GetTemplateDefsFilename()
```

Возвращает результат TEXT с аргументами "TemplateDefs.ini". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2009–2012

```
2011 Возвращает TEXT("TemplateDefs.ini")
```

<a id="sym-1037279"></a>

## GameProjectUtils::GetIncludePathForFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2014 · function

```
FString GameProjectUtils::GetIncludePathForFile(const FString & InFullFilePath,const FString & ModuleRootPath)
```

AST · строки 2014–2031

```
2016 Объявляет — FString RelativeHeaderPath = FPaths::ChangeExtension(InFullFilePath, "h");
2018 Объявляет — const FString PublicString = ModuleRootPath / "Public" / "";
2019 Если (RelativeHeaderPath.StartsWith(PublicString))
2021   Возвращает RelativeHeaderPath.RightChop(PublicString.Len())
2024 Объявляет — const FString PrivateString = ModuleRootPath / "Private" / "";
2025 Если (RelativeHeaderPath.StartsWith(PrivateString))
2027   Возвращает RelativeHeaderPath.RightChop(PrivateString.Len())
2030 Возвращает RelativeHeaderPath.RightChop(ModuleRootPath.Len())
```

<a id="sym-1037280"></a>

## GameProjectUtils::NameContainsOnlyLegalCharacters

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2033 · function

```
bool GameProjectUtils::NameContainsOnlyLegalCharacters(const FString & TestName,FString & OutIllegalCharacters)
```

AST · строки 2033–2054

```
2035 Объявляет — bool bContainsIllegalCharacters = false;
2038 Объявляет — bool bFoundAlphaNumericChar = false;
2039 Цикл — for ( int32 CharIdx = 0 ; CharIdx < TestName.Len() ; ++CharIdx )
2041   Объявляет — const FString& Char = TestName.Mid( CharIdx, 1 );
2042   Если ( !FChar::IsAlnum(Char[0]) && Char != TEXT("_") )
2044     Если ( !OutIllegalCharacters.Contains( Char ) )
2046       Обновляет OutIllegalCharacters операцией += с Char
2049     Записывает в bContainsIllegalCharacters значение true
2053 Возвращает !bContainsIllegalCharacters
```

<a id="sym-1037281"></a>

## GameProjectUtils::NameMatchesPlatformModuleName

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2056 · function

```
bool GameProjectUtils::NameMatchesPlatformModuleName(const FString & TestName)
```

AST · строки 2056–2076

```
2058 Перебор — for (auto Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
2060   Объявляет — FString PlatformNameString = Pair.Key.ToString();
2061   Если ((PlatformNameString == TestName) || ((PlatformNameString += "TargetPlatform") == TestName))
2063     Возвращает true
2066 Объявляет — TArray<FString> CustomTargetPlatformModules;
2067 Вызывает GConfig->GetArray(TEXT("CustomTargetPlatforms"), TEXT("ModuleName"), CustomTargetPlatformModules, GEditorIni)
2068 Перебор — for (const FString& ModuleName : CustomTargetPlatformModules)
2070   Если (TestName == ModuleName)
2072     Возвращает true
2075 Возвращает false
```

<a id="sym-1037282"></a>

## GameProjectUtils::ProjectFileExists

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2078 · function

```
bool GameProjectUtils::ProjectFileExists(const FString & ProjectFile)
```

AST · строки 2078–2081

```
2080 Возвращает FPlatformFileManager::Get().GetPlatformFile().FileExists(*ProjectFile)
```

<a id="sym-1037283"></a>

## GameProjectUtils::AnyProjectFilesExistInFolder

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2083 · function

```
bool GameProjectUtils::AnyProjectFilesExistInFolder(const FString & Path)
```

AST · строки 2083–2090

```
2085 Объявляет — TArray<FString> ExistingFiles;
2086 Объявляет — const FString Wildcard = FString::Printf(TEXT("%s/*.%s"), *Path, *FProjectDescriptor::GetExtension());
2087 Вызывает IFileManager::Get().FindFiles(ExistingFiles, *Wildcard, /*Files=*/true, /*Directories=*/false)
2089 Возвращает ExistingFiles.Num() > 0
```

<a id="sym-1037284"></a>

## GameProjectUtils::CleanupIsEnabled

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2092 · function

```
bool GameProjectUtils::CleanupIsEnabled()
```

AST · строки 2092–2096

```
2095 Возвращает FParse::Param(FCommandLine::Get(), TEXT("norocketcleanup")) == false
```

<a id="sym-1037285"></a>

## GameProjectUtils::DeleteCreatedFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2098 · function

```
void GameProjectUtils::DeleteCreatedFiles(const FString & RootFolder,const TArray<FString> & CreatedFiles)
```

AST · строки 2098–2115

```
2100 Если (CleanupIsEnabled())
2102   Цикл — for ( auto FileToDeleteIt = CreatedFiles.CreateConstIterator(); FileToDeleteIt; ++FileToDeleteIt )
2104     Вызывает IFileManager::Get().Delete(**FileToDeleteIt)
2108   Объявляет — TArray<FString> RemainingFiles;
2109   Вызывает IFileManager::Get().FindFilesRecursive(RemainingFiles, *RootFolder, TEXT("*.*"), /*Files=*/true, /*Directories=*/false)
2110   Если ( RemainingFiles.Num() == 0 )
2112     Вызывает IFileManager::Get().DeleteDirectory(*RootFolder, /*RequireExists=*/false, /*Tree=*/true)
```

<a id="sym-1037286"></a>

## GameProjectUtils::AddHardwareConfigValues

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2117 · function

```
void GameProjectUtils::AddHardwareConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

AST · строки 2117–2181

```
2119 Если (InProjectInfo.TargetedHardware.IsSet())
2121   Объявляет — UEnum* HardwareClassEnum = StaticEnum<EHardwareClass>();
2122   Если (HardwareClassEnum != nullptr)
2124     Объявляет — FString TargetHardwareString;
2125     Вызывает HardwareClassEnum->GetValueAsString(InProjectInfo.TargetedHardware.GetValue(), /*out*/ TargetHardwareString)
2127     Если (!TargetHardwareString.IsEmpty())
2129       Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/HardwareTargeting.HardwareTargetingSettings"), TEXT("TargetedHardwareClass"), TargetHardwareString, true /* ShouldReplaceExistingValue */)
2138 Если (InProjectInfo.DefaultGraphicsPerformance.IsSet())
2140   Объявляет — UEnum* GraphicsPresetEnum = StaticEnum<EGraphicsPreset>();
2141   Если (GraphicsPresetEnum != nullptr)
2143     Объявляет — FString GraphicsPresetString;
2144     Вызывает GraphicsPresetEnum->GetValueAsString(InProjectInfo.DefaultGraphicsPerformance.GetValue(), /*out*/ GraphicsPresetString)
2146     Если (!GraphicsPresetString.IsEmpty())
2148       Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/HardwareTargeting.HardwareTargetingSettings"), TEXT("DefaultGraphicsPerformance"), GraphicsPresetString, true /* ShouldReplaceExistingValue */)
2158 Если (InProjectInfo.TemplateFile.IsEmpty())
2161   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("DefaultGraphicsRHI"), TEXT("DefaultGraphicsRHI_DX12"), false /* ShouldReplaceExistingValue */)
2168   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("!D3D12TargetedShaderFormats"), TEXT("ClearArray"), false /* ShouldReplaceExistingValue */)
2175   Вызывает ConfigValues.Emplace(TEXT("DefaultEngine.ini"), TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("+D3D12TargetedShaderFormats"), TEXT("PCD3D_SM6"), false /* ShouldReplaceExistingValue */)
```

<a id="sym-1037287"></a>

## GameProjectUtils::GenerateConfigFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2183 · function

```
bool GameProjectUtils::GenerateConfigFiles(const FProjectInformation & InProjectInfo,TArray<FString> & OutCreatedFiles,FText & OutFailReason,FGuid & OutProjectID)
```

AST с фрагментами · строки 2183–2275

```
2185 Объявляет — const FString NewProjectFolder = FPaths::GetPath(InProjectInfo.ProjectFilename);
2186 Объявляет — const FString NewProjectName = FPaths::GetBaseFilename(InProjectInfo.ProjectFilename);
2188 Объявляет — FString ProjectConfigPath = NewProjectFolder / TEXT("Config");
2192 Объявляет — const FString DefaultEngineIniFilename = ProjectConfigPath / TEXT("DefaultEngine.ini");
2193 Объявляет — FString FileContents;
2195 Обновляет FileContents операцией += с LINE_TERMINATOR
2196 Обновляет FileContents операцией += с TEXT("[Audio]")
2196 Операция — LINE_TERMINATOR
2197 Обновляет FileContents операцией += с TEXT("UseAudioMixer=True")
2197 Операция — LINE_TERMINATOR
2199 Если (WriteOutputFile(DefaultEngineIniFilename, FileContents, OutFailReason))
2201   Вызывает OutCreatedFiles.Add(DefaultEngineIniFilename)
2203 Иначе
2205   Возвращает false
2208 Объявляет — TArray<FTemplateConfigValue> ConfigValuesToSet;
2209 Вызывает AddHardwareConfigValues(InProjectInfo, ConfigValuesToSet)
2210 Вызывает AddLumenConfigValues(InProjectInfo, ConfigValuesToSet)
2211 Вызывает AddNewProjectDefaultShadowConfigValues(InProjectInfo, ConfigValuesToSet)
2212 Вызывает AddPostProcessingConfigValues(InProjectInfo, ConfigValuesToSet)
2213 Вызывает AddRaytracingConfigValues(InProjectInfo, ConfigValuesToSet)
2214 Вызывает AddSubstrateConfigValues(InProjectInfo, ConfigValuesToSet)
2215 Вызывает AddWorldPartitionConfigValues(InProjectInfo, ConfigValuesToSet)
2216 Вызывает AddUserInterfaceEngineConfigValues(InProjectInfo, ConfigValuesToSet)
2218 Если (!SaveConfigValues(InProjectInfo, ConfigValuesToSet, OutFailReason))
2220   Возвращает false
2226 Объявляет — const FString DefaultEditorIniFilename = ProjectConfigPath / TEXT("DefaultEditor.ini");
2227 Объявляет — FString FileContents;
2229 Если (WriteOutputFile(DefaultEditorIniFilename, FileContents, OutFailReason))
2231   Вызывает OutCreatedFiles.Add(DefaultEditorIniFilename)
2233 Иначе
2235   Возвращает false
2241 Объявляет — const FString DefaultGameIniFilename = ProjectConfigPath / TEXT("DefaultGame.ini");
2242 Объявляет — FString FileContents;
2243 Обновляет FileContents операцией += с TEXT("[/Script/EngineSettings.GeneralProjectSettings]")
2243 Операция — LINE_TERMINATOR
2245 Записывает в OutProjectID значение FGuid::NewGuid()
2246 Обновляет FileContents операцией += с TEXT("ProjectID=") + OutProjectID.ToString() + LINE_TERMINATOR
2248 Если (WriteOutputFile(DefaultGameIniFilename, FileContents, OutFailReason))
2250   Вызывает OutCreatedFiles.Add(DefaultGameIniFilename)
2252 Иначе
2254   Возвращает false
2257 Объявляет — TArray<FTemplateConfigValue> ConfigValuesToSet;
2258 Вызывает AddUserInterfaceGameConfigValues(InProjectInfo, ConfigValuesToSet)
2260 Если (!SaveConfigValues(InProjectInfo, ConfigValuesToSet, OutFailReason))
2262   Возвращает false
2268 Если (!GeneratePlatformConfigFiles(InProjectInfo, OutFailReason))
2270   Возвращает false
2274 Возвращает true
```

<a id="sym-1037288"></a>

## GameProjectUtils::GeneratePlatformConfigFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2277 · function

```
bool GameProjectUtils::GeneratePlatformConfigFiles(const FProjectInformation & InProjectInfo,FText & OutFailReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2277–2280

```
2279 Возвращает true
```

<a id="sym-1037289"></a>

## GameProjectUtils::GenerateBasicSourceCode

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2282 · function

```
bool GameProjectUtils::GenerateBasicSourceCode(TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

AST · строки 2282–2297

```
2284 Объявляет — TArray<FString> StartupModuleNames;
2285 Если (GameProjectUtils::GenerateBasicSourceCode(FPaths::GameSourceDir().LeftChop(1), FApp::GetProjectName(), FPaths::ProjectDir(), StartupModuleNames, OutCreatedFiles, OutFailReason))
2287   Вызывает GameProjectUtils::UpdateProject( FProjectDescriptorModifier::CreateLambda( [&StartupModuleNames](FProjectDescriptor& Descriptor) { return UpdateStartupModuleNames(Descriptor, &StartupModuleNames); }))
2293   Возвращает true
2296 Возвращает false
```

<a id="sym-1037290"></a>

## GameProjectUtils::GenerateBasicSourceCode::__anone8dd7c040802

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2290 · function

```
GameProjectUtils::GenerateBasicSourceCode::__anone8dd7c040802(FProjectDescriptor& Descriptor)
```

Лямбда AST · строки 2290–2292

```
2289 Захват лямбды — [&StartupModuleNames]
2291 Возвращает UpdateStartupModuleNames(Descriptor, &StartupModuleNames)
```

<a id="sym-1037291"></a>

## GameProjectUtils::GenerateBasicSourceCode

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2299 · function

```
bool GameProjectUtils::GenerateBasicSourceCode(const FString & NewProjectSourcePath,const FString & NewProjectName,const FString & NewProjectRoot,TArray<FString> & OutGeneratedStartupModuleNames,TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

AST · строки 2299–2383

```
2301 Объявляет — const FString GameModulePath = NewProjectSourcePath / NewProjectName;
2302 Объявляет — const FString EditorName = NewProjectName + TEXT("Editor");
2306 Объявляет — const FString NewBuildFilename = GameModulePath / NewProjectName + TEXT(".Build.cs");
2307 Объявляет — TArray<FString> PublicDependencyModuleNames;
2308 Вызывает PublicDependencyModuleNames.Add(TEXT("Core"))
2309 Вызывает PublicDependencyModuleNames.Add(TEXT("CoreUObject"))
2310 Вызывает PublicDependencyModuleNames.Add(TEXT("Engine"))
2311 Вызывает PublicDependencyModuleNames.Add(TEXT("InputCore"))
2312 Объявляет — TArray<FString> PrivateDependencyModuleNames;
2313 Если ( GenerateGameModuleBuildFile(NewBuildFilename, NewProjectName, PublicDependencyModuleNames, PrivateDependencyModuleNames, OutFailReason) )
2315   Вызывает OutGeneratedStartupModuleNames.Add(NewProjectName)
2316   Вызывает OutCreatedFiles.Add(NewBuildFilename)
2318 Иначе
2320   Возвращает false
2326 Объявляет — const FString NewTargetFilename = NewProjectSourcePath / NewProjectName + TEXT(".Target.cs");
2327 Объявляет — TArray<FString> ExtraModuleNames;
2328 Вызывает ExtraModuleNames.Add( NewProjectName )
2329 Если ( GenerateGameModuleTargetFile(NewTargetFilename, NewProjectName, ExtraModuleNames, OutFailReason) )
2331   Вызывает OutCreatedFiles.Add(NewTargetFilename)
2333 Иначе
2335   Возвращает false
2341 Объявляет — const FString NewTargetFilename = NewProjectSourcePath / EditorName + TEXT(".Target.cs");
2343 Объявляет — TArray<FString> ExtraModuleNames;
2344 Вызывает ExtraModuleNames.Add(NewProjectName)
2345 Если ( GenerateEditorModuleTargetFile(NewTargetFilename, EditorName, ExtraModuleNames, OutFailReason) )
2347   Вызывает OutCreatedFiles.Add(NewTargetFilename)
2349 Иначе
2351   Возвращает false
2357 Объявляет — const FString NewHeaderFilename = GameModulePath / NewProjectName + TEXT(".h");
2358 Объявляет — TArray<FString> PublicHeaderIncludes;
2359 Если ( GenerateGameModuleHeaderFile(NewHeaderFilename, PublicHeaderIncludes, OutFailReason) )
2361   Вызывает OutCreatedFiles.Add(NewHeaderFilename)
2363 Иначе
2365   Возвращает false
2371 Объявляет — const FString NewCPPFilename = GameModulePath / NewProjectName + TEXT(".cpp");
2372 Если ( GenerateGameModuleCPPFile(NewCPPFilename, NewProjectName, NewProjectName, OutFailReason) )
2374   Вызывает OutCreatedFiles.Add(NewCPPFilename)
2376 Иначе
2378   Возвращает false
2382 Возвращает true
```

<a id="sym-1037292"></a>

## GameProjectUtils::GenerateGameFrameworkSourceCode

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2385 · function

```
bool GameProjectUtils::GenerateGameFrameworkSourceCode(const FString & NewProjectSourcePath,const FString & NewProjectName,TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

AST · строки 2385–2432

```
2387 Объявляет — const FString GameModulePath = NewProjectSourcePath / NewProjectName;
2390 Объявляет — FModuleContextInfo NewModuleInfo;
2391 Записывает в NewModuleInfo.ModuleName значение NewProjectName
2392 Записывает в NewModuleInfo.ModuleType значение EHostType::Runtime
2393 Записывает в NewModuleInfo.ModuleSourcePath значение FPaths::ConvertRelativePathToFull(GameModulePath / "")
2397 Объявляет — const UClass* BaseClass = AGameModeBase::StaticClass();
2398 Объявляет — const FString NewClassName = NewProjectName + BaseClass->GetName();
2399 Объявляет — const FString NewHeaderFilename = GameModulePath / NewClassName + TEXT(".h");
2400 Объявляет — FString UnusedSyncLocation;
2401 Если ( GenerateClassHeaderFile(NewHeaderFilename, NewClassName, FNewClassInfo(BaseClass), TArray<FString>(), TEXT(""), TEXT(""), UnusedSyncLocation, NewModuleInfo, false, OutFailReason) )
2403   Вызывает OutCreatedFiles.Add(NewHeaderFilename)
2405 Иначе
2407   Возвращает false
2413 Объявляет — const UClass* BaseClass = AGameModeBase::StaticClass();
2414 Объявляет — const FString NewClassName = NewProjectName + BaseClass->GetName();
2415 Объявляет — const FString NewCPPFilename = GameModulePath / NewClassName + TEXT(".cpp");
2417 Объявляет — TArray<FString> PropertyOverrides;
2418 Объявляет — TArray<FString> AdditionalIncludes;
2419 Объявляет — FString UnusedSyncLocation;
2421 Если ( GenerateClassCPPFile(NewCPPFilename, NewClassName, FNewClassInfo(BaseClass), AdditionalIncludes, PropertyOverrides, TEXT(""), UnusedSyncLocation, NewModuleInfo, OutFailReason) )
2423   Вызывает OutCreatedFiles.Add(NewCPPFilename)
2425 Иначе
2427   Возвращает false
2431 Возвращает true
```

<a id="sym-1037293"></a>

## GameProjectUtils::BuildCodeProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2434 · function

```
bool GameProjectUtils::BuildCodeProject(const FString & ProjectFilename)
```

AST · строки 2434–2462

```
2437 Объявляет — FStringOutputDevice OutputLog;
2438 Вызывает OutputLog.SetAutoEmitLineTerminator(true)
2439 Вызывает GLog->AddOutputDevice(&OutputLog)
2440 Объявляет — bool bCompileSucceeded = FDesktopPlatformModule::Get()->CompileGameProject(FPaths::RootDir(), ProjectFilename, GWarn);
2441 Вызывает GLog->RemoveOutputDevice(&OutputLog)
2444 Если (!bCompileSucceeded)
2446   Объявляет — FText DevEnvName = FSourceCodeNavigation::GetSelectedSourceCodeIDE();
2448   Объявляет — TArray<FText> CompileFailedButtons;
2449   Объявляет — int32 OpenIDEButton = CompileFailedButtons.Add(FText::Format(LOCTEXT("CompileFailedOpenIDE", "Open with {0}"), DevEnvName));
2450   Вызывает CompileFailedButtons.Add(LOCTEXT("CompileFailedCancel", "Cancel"))
2452   Объявляет — FText LogText = FText::FromString(OutputLog.Replace(LINE_TERMINATOR, TEXT("\n")).TrimEnd());
2453   Объявляет — int32 CompileFailedChoice = SOutputLogDialog::Open(LOCTEXT("CompileFailedTitle", "Compile Failed"), FText::Format(LOCTEXT("CompileFailedHeader", "The project could not be compiled. Would you like to open it in {0}?"), DevEnvName), LogText, FText::GetEmpty(), CompileFailedButtons);
2455   Объявляет — FText FailReason;
2456   Если (CompileFailedChoice == OpenIDEButton && !GameProjectUtils::OpenCodeIDE(ProjectFilename, FailReason))
2458     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailReason)
2461 Возвращает bCompileSucceeded
```

<a id="sym-1037294"></a>

## GameProjectUtils::GenerateCodeProjectFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2464 · function

```
bool GameProjectUtils::GenerateCodeProjectFiles(const FString & ProjectFilename,FText & OutFailReason,FText & OutFailLog)
```

AST · строки 2464–2480

```
2466 Объявляет — FStringOutputDevice OutputLog;
2467 Вызывает OutputLog.SetAutoEmitLineTerminator(true)
2468 Вызывает GLog->AddOutputDevice(&OutputLog)
2469 Объявляет — bool bHaveProjectFiles = FDesktopPlatformModule::Get()->GenerateProjectFiles(FPaths::RootDir(), ProjectFilename, GWarn);
2470 Вызывает GLog->RemoveOutputDevice(&OutputLog)
2472 Если ( !bHaveProjectFiles )
2474   Записывает в OutFailReason значение LOCTEXT("ErrorWhileGeneratingProjectFiles", "An error occurred while trying to generate project files.")
2475   Записывает в OutFailLog значение FText::FromString(OutputLog)
2476   Возвращает false
2479 Возвращает true
```

<a id="sym-1037295"></a>

## FindSpecificBuildFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2482 · function

```
int32 FindSpecificBuildFiles(const TCHAR * Path,TMap<FString,FString> & BuildFiles)
```

AST · строки 2482–2572

```
2484 Операция — class FBuildFileVistor : public IPlatformFile::FDirectoryVisitor { public: TMap<FString, FString>& BuildFiles; int32& NumBuildFilesFound; FString CheckFilename; bool bSawAnyBuildFile; FBuildFileVistor(TMap<FString, FString>& InBuildFiles, int32& InNumBuildFilesFound) : BuildFiles(InBuildFiles), NumBuildFilesFound(InNumBuildFilesFound), bSawAnyBuildFile(false) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { return true; } static const FString BuildFileSuffix(TEXT(".Build.cs")); CheckFilename = FilenameOrDirectory; if (!CheckFilename.EndsWith(BuildFileSuffix)) { return true; } bSawAnyBuildFile = true; CheckFilename = FPaths::GetCleanFilename(CheckFilename); FString* Found = BuildFiles.Find(CheckFilename); if (Found && Found->Len() == 0) { *Found = FilenameOrDirectory; ++NumBuildFilesFound; } return false; } }
2527 Операция — class FBuildDirectoryVistor : public IPlatformFile::FDirectoryVisitor { public: FBuildFileVistor FileVisitor; FString CheckDirectory; FBuildDirectoryVistor(TMap<FString, FString>& InBuildFiles, int32& InNumBuildFilesFound) : FileVisitor(InBuildFiles, InNumBuildFilesFound) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { static const FString Dot(TEXT(".")); CheckDirectory = FPaths::GetCleanFilename(FilenameOrDirectory); if (!CheckDirectory.StartsWith(Dot) && CheckDirectory != TEXT("Public") && CheckDirectory != TEXT("Private")) { return ScanDirectory(FilenameOrDirectory); } } return true; } bool ScanDirectory(const TCHAR* FilenameOrDirectory) { // Iterate files only the first time FileVisitor.bSawAnyBuildFile = false; IFileManager::Get().IterateDirectory(FilenameOrDirectory, FileVisitor); if (!FileVisitor.bSawAnyBuildFile && FileVisitor.NumBuildFilesFound < FileVisitor.BuildFiles.Num()) { // Iterate directories only the second time IFileManager::Get().IterateDirectory(FilenameOrDirectory, *this); } return FileVisitor.NumBuildFilesFound < FileVisitor.BuildFiles.Num(); } }
2568 Объявляет — int32 NumBuildFilesFound = 0;
2569 Объявляет — FBuildDirectoryVistor DirectoryVisitor(BuildFiles, NumBuildFilesFound);
2570 Вызывает DirectoryVisitor.ScanDirectory(Path)
2571 Возвращает NumBuildFilesFound
```

<a id="sym-1037296"></a>

## FindSpecificBuildFiles::FBuildFileVistor::FBuildFileVistor

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2492 · function

```
FindSpecificBuildFiles::FBuildFileVistor::FBuildFileVistor(TMap<FString,FString> & InBuildFiles,int32 & InNumBuildFilesFound)
```

AST · строки 2492–2497

```
2492 Инициализирует — : BuildFiles(InBuildFiles), NumBuildFilesFound(InNumBuildFilesFound), bSawAnyBuildFile(false)
2496 Пустое тело функции.
```

<a id="sym-1037297"></a>

## FindSpecificBuildFiles::FBuildFileVistor::Visit

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2499 · function

```
bool FindSpecificBuildFiles::FBuildFileVistor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 2499–2524

```
2501 Если (bIsDirectory)
2503   Возвращает true
2506 Объявляет — static const FString BuildFileSuffix(TEXT(".Build.cs"));
2507 Записывает в CheckFilename значение FilenameOrDirectory
2508 Если (!CheckFilename.EndsWith(BuildFileSuffix))
2510   Возвращает true
2513 Записывает в bSawAnyBuildFile значение true
2515 Записывает в CheckFilename значение FPaths::GetCleanFilename(CheckFilename)
2516 Объявляет — FString* Found = BuildFiles.Find(CheckFilename);
2517 Если (Found && Found->Len() == 0)
2519   Записывает в *Found значение FilenameOrDirectory
2520   Операция — ++NumBuildFilesFound
2523 Возвращает false
```

<a id="sym-1037298"></a>

## FindSpecificBuildFiles::FBuildDirectoryVistor::FBuildDirectoryVistor

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2533 · function

```
FindSpecificBuildFiles::FBuildDirectoryVistor::FBuildDirectoryVistor(TMap<FString,FString> & InBuildFiles,int32 & InNumBuildFilesFound)
```

AST · строки 2533–2536

```
2533 Инициализирует — : FileVisitor(InBuildFiles, InNumBuildFilesFound)
2535 Пустое тело функции.
```

<a id="sym-1037299"></a>

## FindSpecificBuildFiles::FBuildDirectoryVistor::Visit

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2538 · function

```
bool FindSpecificBuildFiles::FBuildDirectoryVistor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 2538–2551

```
2540 Если (bIsDirectory)
2542   Объявляет — static const FString Dot(TEXT("."));
2543   Записывает в CheckDirectory значение FPaths::GetCleanFilename(FilenameOrDirectory)
2544   Если (!CheckDirectory.StartsWith(Dot) && CheckDirectory != TEXT("Public") && CheckDirectory != TEXT("Private"))
2546     Возвращает ScanDirectory(FilenameOrDirectory)
2550 Возвращает true
```

<a id="sym-1037300"></a>

## FindSpecificBuildFiles::FBuildDirectoryVistor::ScanDirectory

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2553 · function

```
bool FindSpecificBuildFiles::FBuildDirectoryVistor::ScanDirectory(const TCHAR * FilenameOrDirectory)
```

AST · строки 2553–2565

```
2556 Записывает в FileVisitor.bSawAnyBuildFile значение false
2557 Вызывает IFileManager::Get().IterateDirectory(FilenameOrDirectory, FileVisitor)
2558 Если (!FileVisitor.bSawAnyBuildFile && FileVisitor.NumBuildFilesFound < FileVisitor.BuildFiles.Num())
2561   Вызывает IFileManager::Get().IterateDirectory(FilenameOrDirectory, *this)
2564 Возвращает FileVisitor.NumBuildFilesFound < FileVisitor.BuildFiles.Num()
```

<a id="sym-1037301"></a>

## GameProjectUtils::ResetCurrentProjectModulesCache

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2574 · function

```
void GameProjectUtils::ResetCurrentProjectModulesCache()
```

AST · строки 2574–2577

```
2576 Вызывает IProjectManager::Get().GetCurrentProjectModuleContextInfos().Reset()
```

<a id="sym-1037302"></a>

## GameProjectUtils::GetCurrentProjectModules

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2579 · function

```
const TArray<FModuleContextInfo> & GameProjectUtils::GetCurrentProjectModules()
```

Границы Ctags · строки 2579–2633

```
2581 Объявляет — const FProjectDescriptor* const CurrentProject = IProjectManager::Get().GetCurrentProject();
2582 Вызывает check(CurrentProject)
2584 Объявляет — TArray<FModuleContextInfo>& RetModuleInfos = IProjectManager::Get().GetCurrentProjectModuleContextInfos();
2585 Если (RetModuleInfos.Num() > 0)
2587   Возвращает RetModuleInfos
2590 Вызывает RetModuleInfos.Reset(CurrentProject->Modules.Num() + 1)
2591 Если (!GameProjectUtils::ProjectHasCodeFiles() || CurrentProject->Modules.Num() == 0)
2595   Объявляет — FModuleContextInfo ModuleInfo;
2596   Записывает в ModuleInfo.ModuleName значение FApp::GetProjectName()
2597   Записывает в ModuleInfo.ModuleType значение EHostType::Runtime
2598   Записывает в ModuleInfo.ModuleSourcePath значение FPaths::ConvertRelativePathToFull(FPaths::GameSourceDir() / ModuleInfo.ModuleName / "")
2599   Вызывает RetModuleInfos.Emplace(ModuleInfo)
2602 Объявляет — TMap<FString, FString> BuildFilePathsByName;
2603 Вызывает BuildFilePathsByName.Reserve(CurrentProject->Modules.Num())
2604 Перебор — for (const FModuleDescriptor& ModuleDesc : CurrentProject->Modules)
2606   Вызывает BuildFilePathsByName.Add(ModuleDesc.Name.ToString() + TEXT(".Build.cs"))
2609 Вызывает FindSpecificBuildFiles(*FPaths::GameSourceDir(), BuildFilePathsByName)
2612 Перебор — for (const FModuleDescriptor& ModuleDesc : CurrentProject->Modules)
2614   Объявляет — FModuleContextInfo ModuleInfo;
2615   Записывает в ModuleInfo.ModuleName значение ModuleDesc.Name.ToString()
2616   Записывает в ModuleInfo.ModuleType значение ModuleDesc.Type
2619   Объявляет — FString* FullPath = BuildFilePathsByName.Find(ModuleInfo.ModuleName + TEXT(".Build.cs"));
2620   Если (!FullPath)
2622     Переходит к следующей итерации — continue;
2626   Записывает в ModuleInfo.ModuleSourcePath значение FPaths::GetPath(*FullPath)
2627   Записывает в ModuleInfo.ModuleSourcePath значение FPaths::ConvertRelativePathToFull(ModuleInfo.ModuleSourcePath / "")
2629   Вызывает RetModuleInfos.Emplace(ModuleInfo)
2632 Возвращает RetModuleInfos
```

<a id="sym-1037303"></a>

## GameProjectUtils::GetCurrentProjectPluginModules

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2635 · function

```
TArray<FModuleContextInfo> GameProjectUtils::GetCurrentProjectPluginModules()
```

AST · строки 2635–2677

```
2637 Объявляет — const FProjectDescriptor* const CurrentProject = IProjectManager::Get().GetCurrentProject();
2638 Вызывает check(CurrentProject)
2640 Объявляет — TArray<FModuleContextInfo> RetModuleInfos;
2642 Если (!GameProjectUtils::ProjectHasCodeFiles() || CurrentProject->Modules.Num() == 0)
2645   Возвращает RetModuleInfos
2649 Перебор — for (const auto& Plugin : IPluginManager::Get().GetDiscoveredPlugins())
2652   Если (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Project)
2654     Перебор — for (const auto& PluginModule : Plugin->GetDescriptor().Modules)
2656       Объявляет — FModuleContextInfo ModuleInfo;
2657       Записывает в ModuleInfo.ModuleName значение PluginModule.Name.ToString()
2658       Записывает в ModuleInfo.ModuleType значение PluginModule.Type
2661       Объявляет — FString TmpPath;
2662       Если (!FindSourceFileInProject(ModuleInfo.ModuleName + ".Build.cs", Plugin->GetBaseDir(), TmpPath))
2664         Переходит к следующей итерации — continue;
2668       Записывает в ModuleInfo.ModuleSourcePath значение FPaths::GetPath(TmpPath)
2669       Записывает в ModuleInfo.ModuleSourcePath значение FPaths::ConvertRelativePathToFull(ModuleInfo.ModuleSourcePath / "")
2671       Вызывает RetModuleInfos.Emplace(ModuleInfo)
2676 Возвращает RetModuleInfos
```

<a id="sym-1037304"></a>

## GameProjectUtils::IsValidSourcePath

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2679 · function

```
bool GameProjectUtils::IsValidSourcePath(const FString & InPath,const FModuleContextInfo & ModuleInfo,FText * const OutFailReason)
```

AST · строки 2679–2702

```
2681 Объявляет — const FString AbsoluteInPath = FPaths::ConvertRelativePathToFull(InPath) / "";
2684 Если (!FPaths::ValidatePath(AbsoluteInPath, OutFailReason))
2686   Возвращает false
2689 Если (!AbsoluteInPath.StartsWith(ModuleInfo.ModuleSourcePath))
2691   Если (OutFailReason)
2693     Объявляет — FFormatNamedArguments Args;
2694     Вызывает Args.Add(TEXT("ModuleName"), FText::FromString(ModuleInfo.ModuleName))
2695     Вызывает Args.Add(TEXT("RootSourcePath"), FText::FromString(ModuleInfo.ModuleSourcePath))
2696     Записывает в *OutFailReason значение FText::Format( LOCTEXT("SourcePathInvalidForModule", "All source code for '{ModuleName}' must exist within '{RootSourcePath}'"), Args )
2698   Возвращает false
2701 Возвращает true
```

<a id="sym-1037305"></a>

## GameProjectUtils::CalculateSourcePaths

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2704 · function

```
bool GameProjectUtils::CalculateSourcePaths(const FString & InPath,const FModuleContextInfo & ModuleInfo,FString & OutHeaderPath,FString & OutSourcePath,FText * const OutFailReason)
```

AST · строки 2704–2761

```
2706 Объявляет — const FString AbsoluteInPath = FPaths::ConvertRelativePathToFull(InPath) / "";
2707 Записывает в OutHeaderPath значение AbsoluteInPath
2708 Записывает в OutSourcePath значение AbsoluteInPath
2710 Объявляет — EClassLocation ClassPathLocation = EClassLocation::UserDefined;
2711 Если (!GetClassLocation(InPath, ModuleInfo, ClassPathLocation, OutFailReason))
2713   Возвращает false
2716 Объявляет — const FString RootPath = ModuleInfo.ModuleSourcePath;
2717 Объявляет — const FString PublicPath = RootPath / "Public" / "";
2718 Объявляет — const FString PrivatePath = RootPath / "Private" / "";
2719 Объявляет — const FString ClassesPath = RootPath / "Classes" / "";
2723 Объявляет — const bool bHasCodeFiles = GameProjectUtils::ProjectHasCodeFiles();
2724 Если (!IFileManager::Get().DirectoryExists(*RootPath) && bHasCodeFiles)
2726   Если (OutFailReason)
2728     Объявляет — FFormatNamedArguments Args;
2729     Вызывает Args.Add(TEXT("ModuleSourcePath"), FText::FromString(RootPath))
2730     Записывает в *OutFailReason значение FText::Format(LOCTEXT("SourcePathMissingModuleRoot", "The specified module path does not exist on disk: {ModuleSourcePath}"), Args)
2732   Возвращает false
2738 Если (AbsoluteInPath == RootPath)
2740   Записывает в OutHeaderPath значение (ClassPathLocation == EClassLocation::Public) ? PublicPath : AbsoluteInPath
2747 Если (AbsoluteInPath == RootPath)
2749   Записывает в OutSourcePath значение (ClassPathLocation == EClassLocation::Public) ? PrivatePath : AbsoluteInPath
2751 Иначе
2751   Если (ClassPathLocation == EClassLocation::Public)
2753     Записывает в OutSourcePath значение AbsoluteInPath.Replace(*PublicPath, *PrivatePath)
2755   Иначе
2755     Если (ClassPathLocation == EClassLocation::Classes)
2757       Записывает в OutSourcePath значение AbsoluteInPath.Replace(*ClassesPath, *PrivatePath)
2760 Возвращает !OutHeaderPath.IsEmpty() && !OutSourcePath.IsEmpty()
```

<a id="sym-1037306"></a>

## GameProjectUtils::GetClassLocation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2763 · function

```
bool GameProjectUtils::GetClassLocation(const FString & InPath,const FModuleContextInfo & ModuleInfo,EClassLocation & OutClassLocation,FText * const OutFailReason)
```

AST · строки 2763–2805

```
2765 Объявляет — const FString AbsoluteInPath = FPaths::ConvertRelativePathToFull(InPath) / "";
2766 Записывает в OutClassLocation значение EClassLocation::UserDefined
2768 Если (!IsValidSourcePath(InPath, ModuleInfo, OutFailReason))
2770   Возвращает false
2773 Объявляет — const FString RootPath = ModuleInfo.ModuleSourcePath;
2774 Объявляет — const FString PublicPath = RootPath / "Public" / "";
2775 Объявляет — const FString PrivatePath = RootPath / "Private" / "";
2776 Объявляет — const FString ClassesPath = RootPath / "Classes" / "";
2779 Объявляет — const bool bPublicPathExists = IFileManager::Get().DirectoryExists(*PublicPath);
2780 Объявляет — const bool bPrivatePathExists = IFileManager::Get().DirectoryExists(*PrivatePath);
2781 Объявляет — const bool bForceInternalPath = AbsoluteInPath == RootPath && (bPublicPathExists || bPrivatePathExists);
2783 Если (AbsoluteInPath == RootPath)
2785   Записывает в OutClassLocation значение (bPublicPathExists || bForceInternalPath) ? EClassLocation::Public : EClassLocation::UserDefined
2787 Иначе
2787   Если (AbsoluteInPath.StartsWith(PublicPath))
2789     Записывает в OutClassLocation значение EClassLocation::Public
2791   Иначе
2791     Если (AbsoluteInPath.StartsWith(PrivatePath))
2793       Записывает в OutClassLocation значение EClassLocation::Private
2795     Иначе
2795       Если (AbsoluteInPath.StartsWith(ClassesPath))
2797         Записывает в OutClassLocation значение EClassLocation::Classes
2799       Иначе
2801         Записывает в OutClassLocation значение EClassLocation::UserDefined
2804 Возвращает true
```

<a id="sym-1037307"></a>

## GameProjectUtils::DuplicateProjectForUpgrade

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2807 · function

```
GameProjectUtils::EProjectDuplicateResult GameProjectUtils::DuplicateProjectForUpgrade(const FString & InProjectFile,FString & OutNewProjectFile)
```

AST · строки 2807–2957

```
2809 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
2812 Объявляет — FString OldDirectoryName = FPaths::GetPath(InProjectFile);
2813 Вызывает FPaths::NormalizeDirectoryName(OldDirectoryName)
2814 Объявляет — FString NewDirectoryName = OldDirectoryName;
2817 Цикл — for(int32 LastSpace; NewDirectoryName.FindLastChar(' ', LastSpace); )
2819   Объявляет — const TCHAR *End = *NewDirectoryName + LastSpace + 1;
2820   Если (End[0] != '4' || End[1] != '.' || !FChar::IsDigit(End[2]))
2822     Выходит из ближайшего цикла или switch — break;
2825   Обновляет End операцией += с 3
2827   Цикл с условием — while(FChar::IsDigit(*End))
2829     Операция — End++
2832   Если (*End != 0)
2834     Выходит из ближайшего цикла или switch — break;
2837   Вызывает NewDirectoryName.LeftInline(LastSpace, EAllowShrinking::No)
2838   Вызывает NewDirectoryName.TrimEndInline()
2842 Обновляет NewDirectoryName операцией += с FString::Printf(TEXT(" %s"), *FEngineVersion::Current().ToString(EVersionComponent::Minor))
2845 Объявляет — FString BaseDirectoryName = NewDirectoryName;
2846 Цикл — for(int32 Idx = 2; IFileManager::Get().DirectoryExists(*NewDirectoryName); Idx++)
2848   Записывает в NewDirectoryName значение FString::Printf(TEXT("%s - %d"), *BaseDirectoryName, Idx)
2852 Операция — struct FGatherFilesToCopyHelper { public: FGatherFilesToCopyHelper(FString InRootSourceDirectory) : RootSourceDirectory(MoveTemp(InRootSourceDirectory)) { static const FString RelativeDirectoriesToSkip[] = { TEXT("Binaries"), TEXT("DerivedDataCache"), TEXT("Intermediate"), TEXT("Saved/Autosaves"), TEXT("Saved/Backup"), TEXT("Saved/Cooked"), TEXT("Saved/Config"), TEXT("Saved/HardwareSurvey"), TEXT("Saved/Logs"), TEXT("Saved/StagedBuilds"), }; SourceDirectoriesToSkip.Reserve(UE_ARRAY_COUNT(RelativeDirectoriesToSkip)); for (const FString& RelativeDirectoryToSkip : RelativeDirectoriesToSkip) { SourceDirectoriesToSkip.Emplace(RootSourceDirectory / RelativeDirectoryToSkip); } } void GatherFilesToCopy(TArray<FString>& OutSourceDirectories, TArray<FString>& OutSourceFiles) { GatherFilesToCopy(RootSourceDirectory, OutSourceDirectories, OutSourceFiles); } private: void GatherFilesToCopy(const FString& InSourceDirectoryPath, TArray<FString>& OutSourceDirectories, TArray<FString>& OutSourceFiles) { const FString SourceDirectorySearchWildcard = InSourceDirectoryPath / TEXT("*"); OutSourceDirectories.Emplace(InSourceDirectoryPath); TArray<FString> SourceFilenames; IFileManager::Get().FindFiles(SourceFilenames, *SourceDirectorySearchWildcard, true, false); OutSourceFiles.Reserve(OutSourceFiles.Num() + SourceFilenames.Num()); for (const FString& SourceFilename : SourceFilenames) { OutSourceFiles.Emplace(InSourceDirectoryPath / SourceFilename); } TArray<FString> SourceSubDirectoryNames; IFileManager::Get().FindFiles(SourceSubDirectoryNames, *SourceDirectorySearchWildcard, false, true); for (const FString& SourceSubDirectoryName : SourceSubDirectoryNames) { const FString SourceSubDirectoryPath = InSourceDirectoryPath / SourceSubDirectoryName; if (!SourceDirectoriesToSkip.Contains(SourceSubDirectoryPath)) { GatherFilesToCopy(SourceSubDirectoryPath, OutSourceDirectories, OutSourceFiles); } } } FString RootSourceDirectory; TArray<FString> SourceDirectoriesToSkip; }
2916 Объявляет — TArray<FString> SourceDirectories;
2917 Объявляет — TArray<FString> SourceFiles;
2918 Вызывает FGatherFilesToCopyHelper(OldDirectoryName).GatherFilesToCopy(SourceDirectories, SourceFiles)
2921 Объявляет — bool bCopySucceeded = true;
2922 Объявляет — bool bUserCanceled = false;
2923 Вызывает GWarn->BeginSlowTask(LOCTEXT("CreatingCopyOfProject", "Creating copy of project..."), true, true)
2924 Цикл — for(int32 Idx = 0; Idx < SourceDirectories.Num() && bCopySucceeded; Idx++)
2926   Объявляет — FString TargetDirectory = NewDirectoryName + SourceDirectories[Idx].Mid(OldDirectoryName.Len());
2927   Записывает в bUserCanceled значение GWarn->ReceivedUserCancel()
2928   Записывает в bCopySucceeded значение !bUserCanceled && PlatformFile.CreateDirectory(*TargetDirectory)
2929   Вызывает GWarn->UpdateProgress(Idx + 1, SourceDirectories.Num() + SourceFiles.Num())
2931 Цикл — for(int32 Idx = 0; Idx < SourceFiles.Num() && bCopySucceeded; Idx++)
2933   Объявляет — FString TargetFile = NewDirectoryName + SourceFiles[Idx].Mid(OldDirectoryName.Len());
2934   Записывает в bUserCanceled значение GWarn->ReceivedUserCancel()
2935   Записывает в bCopySucceeded значение !bUserCanceled && PlatformFile.CopyFile(*TargetFile, *SourceFiles[Idx])
2936   Вызывает GWarn->UpdateProgress(SourceDirectories.Num() + Idx + 1, SourceDirectories.Num() + SourceFiles.Num())
2938 Вызывает GWarn->EndSlowTask()
2941 Если (!bCopySucceeded)
2943   Вызывает PlatformFile.DeleteDirectoryRecursively(*NewDirectoryName)
2944   Если (bUserCanceled)
2946     Возвращает EProjectDuplicateResult::UserCanceled
2948   Иначе
2950     Возвращает EProjectDuplicateResult::Failed
2955 Записывает в OutNewProjectFile значение NewDirectoryName / FPaths::GetCleanFilename(InProjectFile)
2956 Возвращает EProjectDuplicateResult::Succeeded
```

<a id="sym-1037308"></a>

## GameProjectUtils::DuplicateProjectForUpgrade::FGatherFilesToCopyHelper::FGatherFilesToCopyHelper

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2855 · function

```
GameProjectUtils::DuplicateProjectForUpgrade::FGatherFilesToCopyHelper::FGatherFilesToCopyHelper(FString InRootSourceDirectory)
```

AST · строки 2855–2876

```
2856 Инициализирует — : RootSourceDirectory(MoveTemp(InRootSourceDirectory))
2858 Объявляет — static const FString RelativeDirectoriesToSkip[] = { TEXT("Binaries"), TEXT("DerivedDataCache"), TEXT("Intermediate"), TEXT("Saved/Autosaves"), TEXT("Saved/Backup"), TEXT("Saved/Cooked"), TEXT("Saved/Config"), TEXT("Saved/HardwareSurvey"), TEXT("Saved/Logs"), TEXT("Saved/StagedBuilds"), };
2871 Вызывает SourceDirectoriesToSkip.Reserve(UE_ARRAY_COUNT(RelativeDirectoriesToSkip))
2872 Перебор — for (const FString& RelativeDirectoryToSkip : RelativeDirectoriesToSkip)
2874   Вызывает SourceDirectoriesToSkip.Emplace(RootSourceDirectory / RelativeDirectoryToSkip)
```

<a id="sym-1037309"></a>

## GameProjectUtils::DuplicateProjectForUpgrade::FGatherFilesToCopyHelper::GatherFilesToCopy

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2878 · function

```
void GameProjectUtils::DuplicateProjectForUpgrade::FGatherFilesToCopyHelper::GatherFilesToCopy(TArray<FString> & OutSourceDirectories,TArray<FString> & OutSourceFiles)
```

Передаёт управление GatherFilesToCopy с аргументами RootSourceDirectory, OutSourceDirectories, OutSourceFiles. Сам вызов записан как отдельная инструкция.

AST · строки 2878–2881

```
2880 Вызывает GatherFilesToCopy(RootSourceDirectory, OutSourceDirectories, OutSourceFiles)
```

<a id="sym-1037310"></a>

## GameProjectUtils::DuplicateProjectForUpgrade::FGatherFilesToCopyHelper::GatherFilesToCopy

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2884 · function

```
void GameProjectUtils::DuplicateProjectForUpgrade::FGatherFilesToCopyHelper::GatherFilesToCopy(const FString & InSourceDirectoryPath,TArray<FString> & OutSourceDirectories,TArray<FString> & OutSourceFiles)
```

AST · строки 2884–2910

```
2886 Объявляет — const FString SourceDirectorySearchWildcard = InSourceDirectoryPath / TEXT("*");
2888 Вызывает OutSourceDirectories.Emplace(InSourceDirectoryPath)
2890 Объявляет — TArray<FString> SourceFilenames;
2891 Вызывает IFileManager::Get().FindFiles(SourceFilenames, *SourceDirectorySearchWildcard, true, false)
2893 Вызывает OutSourceFiles.Reserve(OutSourceFiles.Num() + SourceFilenames.Num())
2894 Перебор — for (const FString& SourceFilename : SourceFilenames)
2896   Вызывает OutSourceFiles.Emplace(InSourceDirectoryPath / SourceFilename)
2899 Объявляет — TArray<FString> SourceSubDirectoryNames;
2900 Вызывает IFileManager::Get().FindFiles(SourceSubDirectoryNames, *SourceDirectorySearchWildcard, false, true)
2902 Перебор — for (const FString& SourceSubDirectoryName : SourceSubDirectoryNames)
2904   Объявляет — const FString SourceSubDirectoryPath = InSourceDirectoryPath / SourceSubDirectoryName;
2905   Если (!SourceDirectoriesToSkip.Contains(SourceSubDirectoryPath))
2907     Вызывает GatherFilesToCopy(SourceSubDirectoryPath, OutSourceDirectories, OutSourceFiles)
```

<a id="sym-1037311"></a>

## GameProjectUtils::UpdateSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2959 · function

```
void GameProjectUtils::UpdateSupportedTargetPlatforms(const FName & InPlatformName,const bool bIsSupported)
```

AST · строки 2959–2979

```
2961 Объявляет — const FString& ProjectFilename = FPaths::GetProjectFilePath();
2962 Если (!ProjectFilename.IsEmpty())
2965   Если (ISourceControlModule::Get().IsEnabled())
2967     Объявляет — FText UnusedFailReason;
2968     Вызывает CheckoutGameProjectFile(ProjectFilename, UnusedFailReason)
2972   Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*ProjectFilename))
2974     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ProjectFilename, false)
2977   Вызывает IProjectManager::Get().UpdateSupportedTargetPlatformsForCurrentProject(InPlatformName, bIsSupported)
```

<a id="sym-1037312"></a>

## GameProjectUtils::ClearSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 2981 · function

```
void GameProjectUtils::ClearSupportedTargetPlatforms()
```

AST · строки 2981–3001

```
2983 Объявляет — const FString& ProjectFilename = FPaths::GetProjectFilePath();
2984 Если (!ProjectFilename.IsEmpty())
2987   Если (ISourceControlModule::Get().IsEnabled())
2989     Объявляет — FText UnusedFailReason;
2990     Вызывает CheckoutGameProjectFile(ProjectFilename, UnusedFailReason)
2994   Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*ProjectFilename))
2996     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ProjectFilename, false)
2999   Вызывает IProjectManager::Get().ClearSupportedTargetPlatformsForCurrentProject()
```

<a id="sym-1037313"></a>

## GameProjectUtils::UpdateAdditionalPluginDirectory

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3003 · function

```
bool GameProjectUtils::UpdateAdditionalPluginDirectory(const FString & InDir,const bool bAddOrRemove)
```

AST · строки 3003–3025

```
3005 Объявляет — const FString& ProjectFilename = FPaths::GetProjectFilePath();
3006 Если (!ProjectFilename.IsEmpty())
3009   Если (ISourceControlModule::Get().IsEnabled())
3011     Объявляет — FText UnusedFailReason;
3012     Вызывает CheckoutGameProjectFile(ProjectFilename, UnusedFailReason)
3016   Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*ProjectFilename))
3018     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ProjectFilename, false)
3021   Возвращает IProjectManager::Get().UpdateAdditionalPluginDirectory(InDir, bAddOrRemove)
3024 Возвращает false
```

<a id="sym-1037314"></a>

## GameProjectUtils::GetDefaultBuildSettingsVersion

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3027 · function

```
const TCHAR * GameProjectUtils::GetDefaultBuildSettingsVersion()
```

Возвращает результат TEXT с аргументами "BuildSettingsVersion.V7". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3027–3030

```
3029 Возвращает TEXT("BuildSettingsVersion.V7")
```

<a id="sym-1037315"></a>

## GameProjectUtils::ReadTemplateFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3032 · function

```
bool GameProjectUtils::ReadTemplateFile(const FString & TemplateFileName,FString & OutFileContents,FText & OutFailReason)
```

AST · строки 3032–3044

```
3034 Объявляет — const FString FullFileName = UClassTemplateEditorSubsystem::GetEngineTemplateDirectory() / TemplateFileName;
3035 Если ( FFileHelper::LoadFileToString(OutFileContents, *FullFileName) )
3037   Возвращает true
3040 Объявляет — FFormatNamedArguments Args;
3041 Вызывает Args.Add( TEXT("FullFileName"), FText::FromString( FullFileName ) )
3042 Записывает в OutFailReason значение FText::Format( LOCTEXT("FailedToReadTemplateFile", "Failed to read template file \"{FullFileName}\""), Args )
3043 Возвращает false
```

<a id="sym-1037316"></a>

## GameProjectUtils::WriteOutputFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3046 · function

```
bool GameProjectUtils::WriteOutputFile(const FString & OutputFilename,const FString & OutputFileContents,FText & OutFailReason)
```

AST · строки 3046–3057

```
3048 Если ( FFileHelper::SaveStringToFile(OutputFileContents, *OutputFilename ) )
3050   Возвращает true
3053 Объявляет — FFormatNamedArguments Args;
3054 Вызывает Args.Add( TEXT("OutputFilename"), FText::FromString( OutputFilename ) )
3055 Записывает в OutFailReason значение FText::Format( LOCTEXT("FailedToWriteOutputFile", "Failed to write output file \"{OutputFilename}\". Perhaps the file is Read-Only?"), Args )
3056 Возвращает false
```

<a id="sym-1037317"></a>

## GameProjectUtils::MakeCopyrightLine

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3059 · function

```
FString GameProjectUtils::MakeCopyrightLine()
```

AST · строки 3059–3070

```
3061 Объявляет — const FString CopyrightNotice = GetDefault<UGeneralProjectSettings>()->CopyrightNotice;
3062 Если (!CopyrightNotice.IsEmpty())
3064   Возвращает FString(TEXT("// ")) + CopyrightNotice
3066 Иначе
3068   Возвращает FString()
```

<a id="sym-1037318"></a>

## GameProjectUtils::MakeCommaDelimitedList

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3072 · function

```
FString GameProjectUtils::MakeCommaDelimitedList(const TArray<FString> & InList,bool bPlaceQuotesAroundEveryElement)
```

AST · строки 3072–3098

```
3074 Объявляет — FString ReturnString;
3076 Цикл — for ( auto ListIt = InList.CreateConstIterator(); ListIt; ++ListIt )
3078   Объявляет — FString ElementStr;
3079   Если ( bPlaceQuotesAroundEveryElement )
3081     Записывает в ElementStr значение FString::Printf( TEXT("\"%s\""), **ListIt)
3083   Иначе
3085     Записывает в ElementStr значение *ListIt
3088   Если ( ReturnString.Len() > 0 )
3091     Записывает в ElementStr значение FString::Printf(TEXT(", %s"), *ElementStr)
3094   Обновляет ReturnString операцией += с ElementStr
3097 Возвращает ReturnString
```

<a id="sym-1037319"></a>

## GameProjectUtils::MakeIncludeList

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3100 · function

```
FString GameProjectUtils::MakeIncludeList(const TArray<FString> & InList)
```

AST · строки 3100–3111

```
3102 Объявляет — FString ReturnString;
3104 Цикл — for ( auto ListIt = InList.CreateConstIterator(); ListIt; ++ListIt )
3106   Обновляет ReturnString операцией += с FString::Printf(IncludePathFormatString, **ListIt)
3107   Обновляет ReturnString операцией += с LINE_TERMINATOR
3110 Возвращает ReturnString
```

<a id="sym-1037320"></a>

## GameProjectUtils::DetermineModuleIncludePath

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3113 · function

```
FString GameProjectUtils::DetermineModuleIncludePath(const FModuleContextInfo & ModuleInfo,const FString & FileRelativeTo)
```

AST · строки 3113–3163

```
3115 Объявляет — FString ModuleIncludePath;
3117 Если (FindSourceFileInProject(ModuleInfo.ModuleName + ".h", ModuleInfo.ModuleSourcePath, ModuleIncludePath))
3123   Объявляет — EClassLocation ModuleLocation;
3124   Если (GetClassLocation(ModuleIncludePath, ModuleInfo, ModuleLocation))
3126     Если (ModuleLocation == EClassLocation::Public || ModuleLocation == EClassLocation::Classes)
3128       Записывает в ModuleIncludePath значение ModuleInfo.ModuleName + ".h"
3130     Иначе
3133       Объявляет — const FString ModulePath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(ModuleIncludePath));
3134       Объявляет — const FString ClassPath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(FileRelativeTo));
3135       Если (ModulePath == ClassPath)
3137         Записывает в ModuleIncludePath значение ModuleInfo.ModuleName + ".h"
3139       Иначе
3142         Если (!FPaths::MakePathRelativeTo(ModuleIncludePath, *ModuleInfo.ModuleSourcePath))
3145           Записывает в ModuleIncludePath значение ModuleInfo.ModuleName + ".h"
3150   Иначе
3153     Записывает в ModuleIncludePath значение ModuleInfo.ModuleName + ".h"
3156 Иначе
3159   Записывает в ModuleIncludePath значение ModuleInfo.ModuleName + ".h"
3162 Возвращает ModuleIncludePath
```

<a id="sym-1037321"></a>

## GenerateConstructorDefinition

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3175 · function

```
bool GenerateConstructorDefinition(FString & Out,const FString & PrefixedClassName,const FString & PropertyOverridesStr,FText & OutFailReason)
```

AST · строки 3175–3187

```
3177 Объявляет — FString Template;
3178 Если (!GameProjectUtils::ReadTemplateFile(TEXT("UObjectClassConstructorDefinition.template"), Template, OutFailReason))
3180   Возвращает false
3183 Записывает в Out значение Template.Replace(TEXT("%PREFIXED_CLASS_NAME%"), *PrefixedClassName, ESearchCase::CaseSensitive)
3184 Записывает в Out значение Out.Replace(TEXT("%PROPERTY_OVERRIDES%"), *PropertyOverridesStr, ESearchCase::CaseSensitive)
3186 Возвращает true
```

<a id="sym-1037322"></a>

## GenerateConstructorDeclaration

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3198 · function

```
bool GenerateConstructorDeclaration(FString & Out,const FString & PrefixedClassName,FText & OutFailReason)
```

AST · строки 3198–3209

```
3200 Объявляет — FString Template;
3201 Если (!GameProjectUtils::ReadTemplateFile(TEXT("UObjectClassConstructorDeclaration.template"), Template, OutFailReason))
3203   Возвращает false
3206 Записывает в Out значение Template.Replace(TEXT("%PREFIXED_CLASS_NAME%"), *PrefixedClassName, ESearchCase::CaseSensitive)
3208 Возвращает true
```

<a id="sym-1037323"></a>

## GameProjectUtils::GenerateClassHeaderFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3211 · function

```
bool GameProjectUtils::GenerateClassHeaderFile(const FString & NewHeaderFileName,const FString UnPrefixedClassName,const FNewClassInfo ParentClassInfo,const TArray<FString> & ClassSpecifierList,const FString & ClassProperties,const FString & ClassFunctionDeclarations,FString & OutSyncLocation,const FModuleContextInfo & ModuleInfo,bool bDeclareConstructor,FText & OutFailReason)
```

AST с фрагментами · строки 3211–3296

```
3213 Объявляет — FString Template;
3214 Объявляет — bool bTemplateFound = false;
3215 Если (GEditor)
3217   Если (UClassTemplateEditorSubsystem* TemplateSubsystem = GEditor->GetEditorSubsystem<UClassTemplateEditorSubsystem>())
3219     Цикл — for (const UClass* BaseClass = ParentClassInfo.BaseClass; BaseClass != nullptr; BaseClass = BaseClass->GetSuperClass())
3221       Если (const UClassTemplate* ClassTemplate = TemplateSubsystem->FindClassTemplate(BaseClass))
3223         Записывает в bTemplateFound значение ClassTemplate->ReadHeader(Template, OutFailReason)
3224         Если (!bTemplateFound)
3226           Возвращает false
3228         Выходит из ближайшего цикла или switch — break;
3234 Если (!bTemplateFound && !ReadTemplateFile(ParentClassInfo.GetHeaderTemplateFilename(), Template, OutFailReason))
3236   Возвращает false
3239 Объявляет — const FString ClassPrefix = ParentClassInfo.GetClassPrefixCPP();
3240 Объявляет — const FString PrefixedClassName = ClassPrefix + UnPrefixedClassName;
3241 Объявляет — const FString PrefixedBaseClassName = ClassPrefix + ParentClassInfo.GetClassNameCPP();
3243 Объявляет — FString BaseClassIncludeDirective;
3244 Объявляет — FString BaseClassIncludePath;
3245 Если (ParentClassInfo.GetIncludePath(BaseClassIncludePath))
3247   Записывает в BaseClassIncludeDirective значение FString::Printf(IncludePathFormatString, *BaseClassIncludePath)
3250 Объявляет — FString ModuleAPIMacro;
3252 Объявляет — EClassLocation ClassPathLocation = EClassLocation::UserDefined;
3253 Если ( GetClassLocation(NewHeaderFileName, ModuleInfo, ClassPathLocation) )
3256   Если ( ClassPathLocation != EClassLocation::Private )
3258     Записывает в ModuleAPIMacro значение ModuleInfo.ModuleName.ToUpper() + "_API "
3263 Объявляет — FString EventualConstructorDeclaration;
3264 Если (bDeclareConstructor)
3266   Если (!GenerateConstructorDeclaration(EventualConstructorDeclaration, PrefixedClassName, OutFailReason))
3268     Возвращает false
3273 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3274 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%UNPREFIXED_CLASS_NAME%"), *UnPrefixedClassName, ESearchCase::CaseSensitive)
3275 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%CLASS_MODULE_API_MACRO%"), *ModuleAPIMacro, ESearchCase::CaseSensitive)
3276 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%UCLASS_SPECIFIER_LIST%"), *MakeCommaDelimitedList(ClassSpecifierList, false), ESearchCase::CaseSensitive)
3277 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PREFIXED_CLASS_NAME%"), *PrefixedClassName, ESearchCase::CaseSensitive)
3278 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PREFIXED_BASE_CLASS_NAME%"), *PrefixedBaseClassName, ESearchCase::CaseSensitive)
3279 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleInfo.ModuleName, ESearchCase::CaseSensitive)
3282 Объявляет — const bool bLeadingTab = true;
3283 Объявляет — const bool bTrailingNewLine = true;
3284 Записывает в FinalOutput значение ReplaceWildcard(FinalOutput, TEXT("%EVENTUAL_CONSTRUCTOR_DECLARATION%"), *EventualConstructorDeclaration, bLeadingTab, bTrailingNewLine)
3285 Записывает в FinalOutput значение ReplaceWildcard(FinalOutput, TEXT("%CLASS_PROPERTIES%"), *ClassProperties, bLeadingTab, bTrailingNewLine)
3286 Записывает в FinalOutput значение ReplaceWildcard(FinalOutput, TEXT("%CLASS_FUNCTION_DECLARATIONS%"), *ClassFunctionDeclarations, bLeadingTab, bTrailingNewLine)
3287 Если (BaseClassIncludeDirective.Len() == 0)
3289   Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%BASE_CLASS_INCLUDE_DIRECTIVE%") LINE_TERMINATOR, TEXT(""), ESearchCase::CaseSensitive)
3291 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%BASE_CLASS_INCLUDE_DIRECTIVE%"), *BaseClassIncludeDirective, ESearchCase::CaseSensitive)
3293 Вызывает HarvestCursorSyncLocation( FinalOutput, OutSyncLocation )
3295 Возвращает WriteOutputFile(NewHeaderFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037324"></a>

## TryParseIncludeDirective

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3298 · function

```
bool TryParseIncludeDirective(const FString & Text,int StartPos,int EndPos,FString & IncludePath)
```

AST · строки 3298–3342

```
3301 Объявляет — int Pos = StartPos;
3302 Цикл с условием — while (Pos < EndPos && FChar::IsWhitespace(Text[Pos]))
3304   Операция — Pos++
3306 Если (Pos == EndPos || Text[Pos++] != '#')
3308   Возвращает false
3310 Цикл с условием — while (Pos < EndPos && FChar::IsWhitespace(Text[Pos]))
3312   Операция — Pos++
3316 Объявляет — const TCHAR* IncludeText = TEXT("include");
3317 Цикл — for (int Idx = 0; IncludeText[Idx] != 0; Idx++)
3319   Если (Pos == EndPos || Text[Pos] != IncludeText[Idx])
3321     Возвращает false
3323   Операция — Pos++
3325 Цикл с условием — while (Pos < EndPos && FChar::IsWhitespace(Text[Pos]))
3327   Операция — Pos++
3331 Если (Pos == EndPos || Text[Pos++] != '"')
3333   Возвращает false
3335 Объявляет — int IncludePathPos = Pos;
3336 Цикл с условием — while (Pos < EndPos && Text[Pos] != '"')
3338   Операция — Pos++
3340 Записывает в IncludePath значение Text.Mid(IncludePathPos, Pos - IncludePathPos)
3341 Возвращает true
```

<a id="sym-1037325"></a>

## IsUsingOldStylePch

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3344 · function

```
bool IsUsingOldStylePch(FString BaseDir)
```

AST · строки 3344–3377

```
3347 Объявляет — TArray<FString> Files;
3348 Вызывает IFileManager::Get().FindFilesRecursive(Files, *BaseDir, TEXT("*.cpp"), true, false, false)
3351 Объявляет — TArray<FString> FirstIncludedFiles;
3352 Цикл — for (int Idx = 0; Idx < Files.Num() && Idx < 16; Idx++)
3354   Объявляет — FString Text;
3355   Вызывает FFileHelper::LoadFileToString(Text, *Files[Idx])
3357   Объявляет — int LinePos = 0;
3358   Цикл с условием — while(LinePos < Text.Len())
3360     Объявляет — int EndOfLinePos = LinePos;
3361     Цикл с условием — while (EndOfLinePos < Text.Len() && Text[EndOfLinePos] != '\n')
3363       Операция — EndOfLinePos++
3366     Объявляет — FString IncludePath;
3367     Если (TryParseIncludeDirective(Text, LinePos, EndOfLinePos, IncludePath))
3369       Вызывает FirstIncludedFiles.AddUnique(FPaths::GetCleanFilename(IncludePath))
3370       Выходит из ближайшего цикла или switch — break;
3373     Записывает в LinePos значение EndOfLinePos + 1
3376 Возвращает FirstIncludedFiles.Num() == 1 && Files.Num() > 1
```

<a id="sym-1037326"></a>

## GameProjectUtils::GenerateClassCPPFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3379 · function

```
bool GameProjectUtils::GenerateClassCPPFile(const FString & NewCPPFileName,const FString UnPrefixedClassName,const FNewClassInfo ParentClassInfo,const TArray<FString> & AdditionalIncludes,const TArray<FString> & PropertyOverrides,const FString & AdditionalMemberDefinitions,FString & OutSyncLocation,const FModuleContextInfo & ModuleInfo,FText & OutFailReason)
```

AST · строки 3379–3480

```
3381 Объявляет — FString Template;
3382 Объявляет — bool bTemplateFound = false;
3383 Если (GEditor)
3385   Если (UClassTemplateEditorSubsystem* TemplateSubsystem = GEditor->GetEditorSubsystem<UClassTemplateEditorSubsystem>())
3387     Цикл — for (const UClass* BaseClass = ParentClassInfo.BaseClass; BaseClass != nullptr; BaseClass = BaseClass->GetSuperClass())
3389       Если (const UClassTemplate* ClassTemplate = TemplateSubsystem->FindClassTemplate(BaseClass))
3391         Записывает в bTemplateFound значение ClassTemplate->ReadSource(Template, OutFailReason)
3392         Если (!bTemplateFound)
3394           Возвращает false
3396         Выходит из ближайшего цикла или switch — break;
3402 Если (!bTemplateFound && !ReadTemplateFile(ParentClassInfo.GetSourceTemplateFilename(), Template, OutFailReason))
3404   Возвращает false
3407 Объявляет — const FString ClassPrefix = ParentClassInfo.GetClassPrefixCPP();
3408 Объявляет — const FString PrefixedClassName = ClassPrefix + UnPrefixedClassName;
3409 Объявляет — const FString PrefixedBaseClassName = ClassPrefix + ParentClassInfo.GetClassNameCPP();
3411 Объявляет — EClassLocation ClassPathLocation = EClassLocation::UserDefined;
3412 Если ( !GetClassLocation(NewCPPFileName, ModuleInfo, ClassPathLocation, &OutFailReason) )
3414   Возвращает false
3417 Объявляет — FString PropertyOverridesStr;
3418 Цикл — for ( int32 OverrideIdx = 0; OverrideIdx < PropertyOverrides.Num(); ++OverrideIdx )
3420   Если ( OverrideIdx > 0 )
3422     Обновляет PropertyOverridesStr операцией += с LINE_TERMINATOR
3425   Обновляет PropertyOverridesStr операцией += с TEXT("\t")
3426   Обновляет PropertyOverridesStr операцией += с *PropertyOverrides[OverrideIdx]
3430 Объявляет — FString PchIncludeDirective;
3431 Если (IsUsingOldStylePch(ModuleInfo.ModuleSourcePath))
3433   Объявляет — const FString ModuleIncludePath = DetermineModuleIncludePath(ModuleInfo, NewCPPFileName);
3434   Если (ModuleIncludePath.Len() > 0)
3436     Записывает в PchIncludeDirective значение FString::Printf(IncludePathFormatString, *ModuleIncludePath)
3440 Объявляет — FString EventualConstructorDefinition;
3441 Если (PropertyOverrides.Num() != 0)
3443   Если (!GenerateConstructorDefinition(EventualConstructorDefinition, PrefixedClassName, PropertyOverridesStr, OutFailReason))
3445     Возвращает false
3450 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3451 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%UNPREFIXED_CLASS_NAME%"), *UnPrefixedClassName, ESearchCase::CaseSensitive)
3452 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PREFIXED_CLASS_NAME%"), *PrefixedClassName, ESearchCase::CaseSensitive)
3453 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleInfo.ModuleName, ESearchCase::CaseSensitive)
3454 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PCH_INCLUDE_DIRECTIVE%"), *PchIncludeDirective, ESearchCase::CaseSensitive)
3458 Объявляет — const FString RelativeHeaderIncludePath = GetIncludePathForFile(NewCPPFileName, ModuleInfo.ModuleSourcePath);
3462 Объявляет — const FString LegacyHeaderInclude = FString::Printf(IncludePathFormatString, *FPaths::GetCleanFilename(RelativeHeaderIncludePath));
3463 Записывает в FinalOutput значение FinalOutput.Replace(*LegacyHeaderInclude, TEXT(""), ESearchCase::CaseSensitive)
3466 Объявляет — const FString HeaderIncludeDirective = FString::Printf(IncludePathFormatString, *RelativeHeaderIncludePath);
3467 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MY_HEADER_INCLUDE_DIRECTIVE%"), *HeaderIncludeDirective, ESearchCase::CaseSensitive)
3471 Объявляет — const bool bLeadingTab = false;
3472 Объявляет — const bool bTrailingNewLine = true;
3473 Записывает в FinalOutput значение ReplaceWildcard(FinalOutput, TEXT("%ADDITIONAL_INCLUDE_DIRECTIVES%"), *MakeIncludeList(AdditionalIncludes), bLeadingTab, bTrailingNewLine)
3474 Записывает в FinalOutput значение ReplaceWildcard(FinalOutput, TEXT("%EVENTUAL_CONSTRUCTOR_DEFINITION%"), *EventualConstructorDefinition, bLeadingTab, bTrailingNewLine)
3475 Записывает в FinalOutput значение ReplaceWildcard(FinalOutput, TEXT("%ADDITIONAL_MEMBER_DEFINITIONS%"), *AdditionalMemberDefinitions, bLeadingTab, bTrailingNewLine)
3477 Вызывает HarvestCursorSyncLocation( FinalOutput, OutSyncLocation )
3479 Возвращает WriteOutputFile(NewCPPFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037327"></a>

## GameProjectUtils::GenerateGameModuleBuildFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3482 · function

```
bool GameProjectUtils::GenerateGameModuleBuildFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & PublicDependencyModuleNames,const TArray<FString> & PrivateDependencyModuleNames,FText & OutFailReason)
```

AST · строки 3482–3498

```
3484 Объявляет — FString Template;
3485 Если (!ReadTemplateFile(TEXT("GameModule.Build.cs.template"), Template, OutFailReason))
3487   Возвращает false
3490 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3491 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PUBLIC_DEPENDENCY_MODULE_NAMES%"), *MakeCommaDelimitedList(PublicDependencyModuleNames), ESearchCase::CaseSensitive)
3492 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PRIVATE_DEPENDENCY_MODULE_NAMES%"), *MakeCommaDelimitedList(PrivateDependencyModuleNames), ESearchCase::CaseSensitive)
3493 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3495 Вызывает ResetCurrentProjectModulesCache()
3497 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037328"></a>

## GameProjectUtils::GeneratePluginModuleBuildFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3500 · function

```
bool GameProjectUtils::GeneratePluginModuleBuildFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & PublicDependencyModuleNames,const TArray<FString> & PrivateDependencyModuleNames,FText & OutFailReason,bool bUseExplicitOrSharedPCHs)
```

AST · строки 3500–3517

```
3502 Объявляет — FString Template;
3503 Если ( !ReadTemplateFile(TEXT("PluginModule.Build.cs.template"), Template, OutFailReason) )
3505   Возвращает false
3508 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3509 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PUBLIC_DEPENDENCY_MODULE_NAMES%"), *MakeCommaDelimitedList(PublicDependencyModuleNames), ESearchCase::CaseSensitive)
3510 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PRIVATE_DEPENDENCY_MODULE_NAMES%"), *MakeCommaDelimitedList(PrivateDependencyModuleNames), ESearchCase::CaseSensitive)
3511 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3513 Объявляет — const FString PCHUsage = bUseExplicitOrSharedPCHs ? TEXT("UseExplicitOrSharedPCHs") : TEXT("UseSharedPCHs");
3514 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PCH_USAGE%"), *PCHUsage, ESearchCase::CaseSensitive)
3516 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037329"></a>

## GameProjectUtils::GenerateGameModuleTargetFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3519 · function

```
bool GameProjectUtils::GenerateGameModuleTargetFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & ExtraModuleNames,FText & OutFailReason)
```

AST · строки 3519–3534

```
3521 Объявляет — FString Template;
3522 Если ( !ReadTemplateFile(TEXT("Stub.Target.cs.template"), Template, OutFailReason) )
3524   Возвращает false
3527 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3528 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%EXTRA_MODULE_NAMES%"), *MakeCommaDelimitedList(ExtraModuleNames), ESearchCase::CaseSensitive)
3529 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3530 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%TARGET_TYPE%"), TEXT("Game"), ESearchCase::CaseSensitive)
3531 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%DEFAULT_BUILD_SETTINGS_VERSION%"), GetDefaultBuildSettingsVersion(), ESearchCase::CaseSensitive)
3533 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037330"></a>

## GameProjectUtils::GenerateEditorModuleBuildFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3536 · function

```
bool GameProjectUtils::GenerateEditorModuleBuildFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & PublicDependencyModuleNames,const TArray<FString> & PrivateDependencyModuleNames,FText & OutFailReason)
```

AST · строки 3536–3552

```
3538 Объявляет — FString Template;
3539 Если ( !ReadTemplateFile(TEXT("EditorModule.Build.cs.template"), Template, OutFailReason) )
3541   Возвращает false
3544 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3545 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PUBLIC_DEPENDENCY_MODULE_NAMES%"), *MakeCommaDelimitedList(PublicDependencyModuleNames), ESearchCase::CaseSensitive)
3546 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PRIVATE_DEPENDENCY_MODULE_NAMES%"), *MakeCommaDelimitedList(PrivateDependencyModuleNames), ESearchCase::CaseSensitive)
3547 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3549 Вызывает ResetCurrentProjectModulesCache()
3551 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037331"></a>

## GameProjectUtils::GenerateEditorModuleTargetFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3554 · function

```
bool GameProjectUtils::GenerateEditorModuleTargetFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & ExtraModuleNames,FText & OutFailReason)
```

AST · строки 3554–3569

```
3556 Объявляет — FString Template;
3557 Если ( !ReadTemplateFile(TEXT("Stub.Target.cs.template"), Template, OutFailReason) )
3559   Возвращает false
3562 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3563 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%EXTRA_MODULE_NAMES%"), *MakeCommaDelimitedList(ExtraModuleNames), ESearchCase::CaseSensitive)
3564 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3565 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%TARGET_TYPE%"), TEXT("Editor"), ESearchCase::CaseSensitive)
3566 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%DEFAULT_BUILD_SETTINGS_VERSION%"), GetDefaultBuildSettingsVersion(), ESearchCase::CaseSensitive)
3568 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037332"></a>

## GameProjectUtils::GenerateGameModuleCPPFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3571 · function

```
bool GameProjectUtils::GenerateGameModuleCPPFile(const FString & NewBuildFileName,const FString & ModuleName,const FString & GameName,FText & OutFailReason)
```

AST · строки 3571–3584

```
3573 Объявляет — FString Template;
3574 Если ( !ReadTemplateFile(TEXT("GameModule.cpp.template"), Template, OutFailReason) )
3576   Возвращает false
3579 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3580 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3581 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%GAME_NAME%"), *GameName, ESearchCase::CaseSensitive)
3583 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037333"></a>

## GameProjectUtils::GenerateGameModuleHeaderFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3586 · function

```
bool GameProjectUtils::GenerateGameModuleHeaderFile(const FString & NewBuildFileName,const TArray<FString> & PublicHeaderIncludes,FText & OutFailReason)
```

AST · строки 3586–3598

```
3588 Объявляет — FString Template;
3589 Если ( !ReadTemplateFile(TEXT("GameModule.h.template"), Template, OutFailReason) )
3591   Возвращает false
3594 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3595 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PUBLIC_HEADER_INCLUDES%"), *MakeIncludeList(PublicHeaderIncludes), ESearchCase::CaseSensitive)
3597 Возвращает WriteOutputFile(NewBuildFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037334"></a>

## GameProjectUtils::GeneratePluginModuleCPPFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3600 · function

```
bool GameProjectUtils::GeneratePluginModuleCPPFile(const FString & CPPFileName,const FString & ModuleName,const FString & StartupSourceCode,FText & OutFailReason)
```

AST · строки 3600–3613

```
3602 Объявляет — FString Template;
3603 Если (!ReadTemplateFile(TEXT("PluginModule.cpp.template"), Template, OutFailReason))
3605   Возвращает false
3608 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3609 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_NAME%"), *ModuleName, ESearchCase::CaseSensitive)
3610 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%MODULE_STARTUP_CODE%"), *StartupSourceCode, ESearchCase::CaseSensitive)
3612 Возвращает WriteOutputFile(CPPFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037335"></a>

## GameProjectUtils::GeneratePluginModuleHeaderFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3615 · function

```
bool GameProjectUtils::GeneratePluginModuleHeaderFile(const FString & HeaderFileName,const TArray<FString> & PublicHeaderIncludes,FText & OutFailReason)
```

AST · строки 3615–3627

```
3617 Объявляет — FString Template;
3618 Если (!ReadTemplateFile(TEXT("PluginModule.h.template"), Template, OutFailReason))
3620   Возвращает false
3623 Объявляет — FString FinalOutput = Template.Replace(TEXT("%COPYRIGHT_LINE%"), *MakeCopyrightLine(), ESearchCase::CaseSensitive);
3624 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%PUBLIC_HEADER_INCLUDES%"), *MakeIncludeList(PublicHeaderIncludes), ESearchCase::CaseSensitive)
3626 Возвращает WriteOutputFile(HeaderFileName, FinalOutput, OutFailReason)
```

<a id="sym-1037336"></a>

## GameProjectUtils::ReplaceWildcard

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3629 · function

```
FString GameProjectUtils::ReplaceWildcard(const FString & Input,const FString & From,const FString & To,bool bLeadingTab,bool bTrailingNewLine)
```

AST · строки 3629–3650

```
3631 Объявляет — FString Result = Input;
3632 Объявляет — FString WildCard = bLeadingTab ? TEXT("\t") : TEXT("");
3634 Вызывает WildCard.Append(From)
3636 Если (bTrailingNewLine)
3638   Вызывает WildCard.Append(LINE_TERMINATOR)
3641 Объявляет — int32 NumReplacements = Result.ReplaceInline(*WildCard, *To, ESearchCase::CaseSensitive);
3644 Если (NumReplacements == 0)
3646   Записывает в Result значение Result.Replace(*From, *To, ESearchCase::CaseSensitive)
3649 Возвращает Result
```

<a id="sym-1037337"></a>

## GameProjectUtils::OnUpdateProjectConfirm

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3652 · function

```
void GameProjectUtils::OnUpdateProjectConfirm()
```

Передаёт управление UpdateProject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3652–3655

```
3654 Вызывает UpdateProject()
```

<a id="sym-1037338"></a>

## GameProjectUtils::UpdateProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3657 · function

```
void GameProjectUtils::UpdateProject(const FProjectDescriptorModifier & Modifier)
```

Передаёт управление UpdateProject_Impl с аргументами &Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 3657–3660

```
3659 Вызывает UpdateProject_Impl(&Modifier)
```

<a id="sym-1037339"></a>

## GameProjectUtils::UpdateProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3662 · function

```
void GameProjectUtils::UpdateProject()
```

Передаёт управление UpdateProject_Impl с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 3662–3665

```
3664 Вызывает UpdateProject_Impl(nullptr)
```

<a id="sym-1037340"></a>

## GameProjectUtils::UpdateProject_Impl

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3667 · function

```
void GameProjectUtils::UpdateProject_Impl(const FProjectDescriptorModifier * Modifier)
```

AST · строки 3667–3702

```
3669 Объявляет — const FString& ProjectFilename = FPaths::GetProjectFilePath();
3670 Объявляет — const FString& ShortFilename = FPaths::GetCleanFilename(ProjectFilename);
3671 Объявляет — FText FailReason;
3672 Объявляет — FText UpdateMessage;
3673 Объявляет — SNotificationItem::ECompletionState NewCompletionState;
3674 Если (UpdateGameProjectFile_Impl(ProjectFilename, FDesktopPlatformModule::Get()->GetCurrentEngineIdentifier(), Modifier, FailReason))
3677   Вызывает IProjectManager::Get().LoadProjectFile(ProjectFilename)
3680   Объявляет — FFormatNamedArguments Args;
3681   Вызывает Args.Add( TEXT("ShortFilename"), FText::FromString( ShortFilename ) )
3682   Записывает в UpdateMessage значение FText::Format( LOCTEXT("ProjectFileUpdateComplete", "{ShortFilename} was successfully updated."), Args )
3683   Записывает в NewCompletionState значение SNotificationItem::CS_Success
3685 Иначе
3688   Объявляет — FFormatNamedArguments Args;
3689   Вызывает Args.Add( TEXT("ShortFilename"), FText::FromString( ShortFilename ) )
3690   Вызывает Args.Add( TEXT("FailReason"), FailReason )
3691   Записывает в UpdateMessage значение FText::Format( LOCTEXT("ProjectFileUpdateFailed", "{ShortFilename} failed to update. {FailReason}"), Args )
3692   Записывает в NewCompletionState значение SNotificationItem::CS_Fail
3695 Если ( UpdateGameProjectNotification.IsValid() )
3697   Вызывает UpdateGameProjectNotification.Pin()->SetCompletionState(NewCompletionState)
3698   Вызывает UpdateGameProjectNotification.Pin()->SetText(UpdateMessage)
3699   Вызывает UpdateGameProjectNotification.Pin()->ExpireAndFadeout()
3700   Вызывает UpdateGameProjectNotification.Reset()
```

<a id="sym-1037341"></a>

## GameProjectUtils::UpdateProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3704 · function

```
void GameProjectUtils::UpdateProject(const TArray<FString> * StartupModuleNames)
```

AST · строки 3704–3717

```
3706 Вызывает UpdateProject( FProjectDescriptorModifier::CreateLambda( [StartupModuleNames](FProjectDescriptor& Desc) { if (StartupModuleNames != nullptr) { return UpdateStartupModuleNames(Desc, StartupModuleNames); } return false; }))
```

<a id="sym-1037342"></a>

## GameProjectUtils::UpdateProject::__anone8dd7c040902

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3709 · function

```
GameProjectUtils::UpdateProject::__anone8dd7c040902(FProjectDescriptor& Desc)
```

Лямбда AST · строки 3709–3716

```
3708 Захват лямбды — [StartupModuleNames]
3710 Если (StartupModuleNames != nullptr)
3712   Возвращает UpdateStartupModuleNames(Desc, StartupModuleNames)
3715 Возвращает false
```

<a id="sym-1037343"></a>

## GameProjectUtils::OnUpdateProjectCancel

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3719 · function

```
void GameProjectUtils::OnUpdateProjectCancel()
```

AST · строки 3719–3727

```
3721 Если ( UpdateGameProjectNotification.IsValid() )
3723   Вызывает UpdateGameProjectNotification.Pin()->SetCompletionState(SNotificationItem::CS_None)
3724   Вызывает UpdateGameProjectNotification.Pin()->ExpireAndFadeout()
3725   Вызывает UpdateGameProjectNotification.Reset()
```

<a id="sym-1037344"></a>

## GameProjectUtils::TryMakeProjectFileWriteable

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3729 · function

```
void GameProjectUtils::TryMakeProjectFileWriteable(const FString & ProjectFile)
```

AST · строки 3729–3756

```
3731 Если (IProjectManager::Get().IsSuppressingProjectFileWrite())
3733   Завершает вызов без значения
3737 Если ( ISourceControlModule::Get().IsEnabled() )
3739   Объявляет — FText FailReason;
3740   Вызывает GameProjectUtils::CheckoutGameProjectFile(ProjectFile, FailReason)
3744 Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*ProjectFile))
3746   Объявляет — FText ShouldMakeProjectWriteable = LOCTEXT("ShouldMakeProjectWriteable_Message", "'{ProjectFilename}' is read-only and cannot be updated. Would you like to make it writeable?");
3748   Объявляет — FFormatNamedArguments Arguments;
3749   Вызывает Arguments.Add( TEXT("ProjectFilename"), FText::FromString(ProjectFile))
3751   Если (FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(ShouldMakeProjectWriteable, Arguments)) == EAppReturnType::Yes)
3753     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ProjectFile, false)
```

<a id="sym-1037345"></a>

## GameProjectUtils::UpdateGameProjectFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3758 · function

```
bool GameProjectUtils::UpdateGameProjectFile(const FString & ProjectFile,const FString & EngineIdentifier,const FProjectDescriptorModifier & Modifier,FText & OutFailReason)
```

Возвращает результат UpdateGameProjectFile_Impl с аргументами ProjectFile, EngineIdentifier, &Modifier, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3758–3761

```
3760 Возвращает UpdateGameProjectFile_Impl(ProjectFile, EngineIdentifier, &Modifier, OutFailReason)
```

<a id="sym-1037346"></a>

## GameProjectUtils::UpdateGameProjectFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3763 · function

```
bool GameProjectUtils::UpdateGameProjectFile(const FString & ProjectFile,const FString & EngineIdentifier,FText & OutFailReason)
```

Возвращает результат UpdateGameProjectFile_Impl с аргументами ProjectFile, EngineIdentifier, nullptr, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3763–3766

```
3765 Возвращает UpdateGameProjectFile_Impl(ProjectFile, EngineIdentifier, nullptr, OutFailReason)
```

<a id="sym-1037347"></a>

## GameProjectUtils::UpdateGameProjectFile_Impl

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3768 · function

```
bool GameProjectUtils::UpdateGameProjectFile_Impl(const FString & ProjectFile,const FString & EngineIdentifier,const FProjectDescriptorModifier * Modifier,FText & OutFailReason)
```

AST · строки 3768–3787

```
3771 Вызывает TryMakeProjectFileWriteable(ProjectFile)
3774 Объявляет — FProjectDescriptor Descriptor;
3775 Если (Descriptor.Load(ProjectFile, OutFailReason))
3777   Если (Modifier && Modifier->IsBound() && !Modifier->Execute(Descriptor))
3780     Возвращает true
3784   Возвращает Descriptor.Save(ProjectFile, OutFailReason) && FDesktopPlatformModule::Get()->SetEngineIdentifierForProject(ProjectFile, EngineIdentifier)
3786 Возвращает false
```

<a id="sym-1037348"></a>

## GameProjectUtils::UpdateGameProjectFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3789 · function

```
bool GameProjectUtils::UpdateGameProjectFile(const FString & ProjectFilename,const FString & EngineIdentifier,const TArray<FString> * StartupModuleNames,FText & OutFailReason)
```

AST · строки 3789–3803

```
3791 Возвращает UpdateGameProjectFile(ProjectFilename, EngineIdentifier, FProjectDescriptorModifier::CreateLambda( [StartupModuleNames](FProjectDescriptor& Desc) { if (StartupModuleNames != nullptr) { return UpdateStartupModuleNames(Desc, StartupModuleNames); } return false; } ), OutFailReason)
```

<a id="sym-1037349"></a>

## GameProjectUtils::UpdateGameProjectFile::__anone8dd7c040a02

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3794 · function

```
GameProjectUtils::UpdateGameProjectFile::__anone8dd7c040a02(FProjectDescriptor& Desc)
```

Лямбда AST · строки 3794–3801

```
3793 Захват лямбды — [StartupModuleNames]
3795 Если (StartupModuleNames != nullptr)
3797   Возвращает UpdateStartupModuleNames(Desc, StartupModuleNames)
3800 Возвращает false
```

<a id="sym-1037350"></a>

## GameProjectUtils::CheckoutGameProjectFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3805 · function

```
bool GameProjectUtils::CheckoutGameProjectFile(const FString & ProjectFilename,FText & OutFailReason)
```

AST · строки 3805–3850

```
3807 Если ( !ensure(ProjectFilename.Len()) )
3809   Записывает в OutFailReason значение LOCTEXT("NoProjectFilename", "The project filename was not specified.")
3810   Возвращает false
3813 Если ( !ISourceControlModule::Get().IsEnabled() )
3815   Записывает в OutFailReason значение LOCTEXT("SCCDisabled", "Revision control is not enabled. Enable revision control in the preferences menu.")
3816   Возвращает false
3819 Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(ProjectFilename);
3820 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
3821 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
3822 Объявляет — TArray<FString> FilesToBeCheckedOut;
3823 Вызывает FilesToBeCheckedOut.Add(AbsoluteFilename)
3825 Объявляет — bool bSuccessfullyCheckedOut = false;
3826 Записывает в OutFailReason значение LOCTEXT("SCCStateInvalid", "Could not determine revision control state.")
3828 Если (SourceControlState.IsValid())
3830   Если (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded() || !SourceControlState->IsSourceControlled())
3833     Записывает в bSuccessfullyCheckedOut значение true
3835   Иначе
3835     Если (SourceControlState->CanCheckout() || SourceControlState->IsCheckedOutOther())
3837       Записывает в bSuccessfullyCheckedOut значение (SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), FilesToBeCheckedOut) == ECommandResult::Succeeded)
3838       Если (!bSuccessfullyCheckedOut)
3840         Записывает в OutFailReason значение LOCTEXT("SCCCheckoutFailed", "Failed to check out the project file.")
3843     Иначе
3843       Если (!SourceControlState->IsCurrent())
3845         Записывает в OutFailReason значение LOCTEXT("SCCNotCurrent", "The project file is not at head revision.")
3849 Возвращает bSuccessfullyCheckedOut
```

<a id="sym-1037351"></a>

## GameProjectUtils::GetDefaultProjectTemplateFilename

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3852 · function

```
FString GameProjectUtils::GetDefaultProjectTemplateFilename()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3852–3855

```
3854 Возвращает TEXT("")
```

<a id="sym-1037352"></a>

## FindCodeFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3857 · function

```
void FindCodeFiles(const TCHAR * BaseDirectory,TFunctionRef<bool (const TCHAR * FileName)> SourceFoundThreadSafeCallback)
```

AST · строки 3857–3919

```
3860 Операция — struct FDirectoryVisitor : public IPlatformFile::FDirectoryVisitor { TFunctionRef<bool(const TCHAR* FileName)> SourceFoundThreadSafeCallback; FRWLock DirectoriesLock; TArray<FString>& Directories; FDirectoryVisitor(TFunctionRef<bool(const TCHAR* FileName)> InSourceFoundThreadSafeCallback, TArray<FString>& InDirectories) : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , SourceFoundThreadSafeCallback(InSourceFoundThreadSafeCallback) , Directories(InDirectories) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (bIsDirectory) { FString CleanDirectoryName(FPaths::GetCleanFilename(FilenameOrDirectory)); // Skip directories like (i.e. .git) when finding code files to improve performance. if (!CleanDirectoryName.StartsWith(TEXT("."))) { FString Directory(FilenameOrDirectory); FRWScopeLock ScopeLock(DirectoriesLock, SLT_Write); Directories.Emplace(MoveTemp(Directory)); } } else { FStringView FileName(FilenameOrDirectory); if (FileName.EndsWith(TEXT(".h")) || FileName.EndsWith(TEXT(".cpp"))) { return SourceFoundThreadSafeCallback(FilenameOrDirectory); } } return true; } }
3898 Объявляет — TArray<FString> DirectoriesToVisitNext;
3899 Вызывает DirectoriesToVisitNext.Add(BaseDirectory)
3901 Объявляет — TAtomic<bool> bResult(true);
3902 Объявляет — FDirectoryVisitor Visitor(SourceFoundThreadSafeCallback, DirectoriesToVisitNext);
3903 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
3904 Цикл с условием — while (bResult && DirectoriesToVisitNext.Num() > 0)
3906   Объявляет — TArray<FString> DirectoriesToVisit = MoveTemp(DirectoriesToVisitNext);
3907   Вызывает ParallelFor( DirectoriesToVisit.Num(), [&PlatformFile , &DirectoriesToVisit, &Visitor, &bResult](int32 Index) { if (bResult && !PlatformFile.IterateDirectory(*DirectoriesToVisit[Index], Visitor)) { bResult = false; } }, EParallelForFlags::Unbalanced )
```

<a id="sym-1037353"></a>

## FindCodeFiles::FDirectoryVisitor::FDirectoryVisitor

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3866 · function

```
FindCodeFiles::FDirectoryVisitor::FDirectoryVisitor(TFunctionRef<bool (const TCHAR * FileName)> InSourceFoundThreadSafeCallback,TArray<FString> & InDirectories)
```

AST · строки 3866–3871

```
3867 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , SourceFoundThreadSafeCallback(InSourceFoundThreadSafeCallback) , Directories(InDirectories)
3870 Пустое тело функции.
```

<a id="sym-1037354"></a>

## FindCodeFiles::FDirectoryVisitor::Visit

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3873 · function

```
bool FindCodeFiles::FDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 3873–3895

```
3875 Если (bIsDirectory)
3877   Объявляет — FString CleanDirectoryName(FPaths::GetCleanFilename(FilenameOrDirectory));
3879   Если (!CleanDirectoryName.StartsWith(TEXT(".")))
3881     Объявляет — FString Directory(FilenameOrDirectory);
3882     Объявляет — FRWScopeLock ScopeLock(DirectoriesLock, SLT_Write);
3883     Вызывает Directories.Emplace(MoveTemp(Directory))
3886 Иначе
3888   Объявляет — FStringView FileName(FilenameOrDirectory);
3889   Если (FileName.EndsWith(TEXT(".h")) || FileName.EndsWith(TEXT(".cpp")))
3891     Возвращает SourceFoundThreadSafeCallback(FilenameOrDirectory)
3894 Возвращает true
```

<a id="sym-1037355"></a>

## FindCodeFiles::__anone8dd7c040b02

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3910 · function

```
FindCodeFiles::__anone8dd7c040b02(int32 Index)
```

Лямбда AST · строки 3910–3915

```
3909 Захват лямбды — [&PlatformFile , &DirectoriesToVisit, &Visitor, &bResult]
3911 Если (bResult && !PlatformFile.IterateDirectory(*DirectoriesToVisit[Index], Visitor))
3913   Записывает в bResult значение false
```

<a id="sym-1037356"></a>

## FindCodeFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3921 · function

```
void FindCodeFiles(const TCHAR * BaseDirectory,TArray<FString> & FileNames,int32 MaxNumFileNames)
```

AST · строки 3921–3941

```
3923 Объявляет — FRWLock FileNamesLock;
3924 Объявляет — auto SourceFoundThreadSafeCallback = [&FileNamesLock, &FileNames, MaxNumFileNames](const TCHAR* FileName) -> bool { // Prepare the string out of the lock FString SourceFile(FileName); FRWScopeLock ScopeLock(FileNamesLock, SLT_Write); // Make sure we don't go over the requested MaxNumFileNames even // when multiple threads are reaching this at the same time if (FileNames.Num() < MaxNumFileNames) { FileNames.Emplace(MoveTemp(SourceFile)); } return FileNames.Num() < MaxNumFileNames; };
3940 Вызывает FindCodeFiles(BaseDirectory, SourceFoundThreadSafeCallback)
```

<a id="sym-1037357"></a>

## FindCodeFiles::__anone8dd7c040c02

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3926 · function

```
bool FindCodeFiles::__anone8dd7c040c02(const TCHAR* FileName)
```

Лямбда AST · строки 3926–3938

```
3925 Захват лямбды — [&FileNamesLock, &FileNames, MaxNumFileNames]
3928 Объявляет — FString SourceFile(FileName);
3930 Объявляет — FRWScopeLock ScopeLock(FileNamesLock, SLT_Write);
3933 Если (FileNames.Num() < MaxNumFileNames)
3935   Вызывает FileNames.Emplace(MoveTemp(SourceFile))
3937 Возвращает FileNames.Num() < MaxNumFileNames
```

<a id="sym-1037358"></a>

## GameProjectUtils::GetProjectCodeFilenames

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3943 · function

```
void GameProjectUtils::GetProjectCodeFilenames(TArray<FString> & OutProjectCodeFilenames)
```

AST · строки 3943–3946

```
3945 Вызывает FindCodeFiles(*FPaths::GameSourceDir(), OutProjectCodeFilenames, INT_MAX)
```

<a id="sym-1037359"></a>

## GameProjectUtils::GetProjectCodeFileCount

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3948 · function

```
int32 GameProjectUtils::GetProjectCodeFileCount()
```

AST · строки 3948–3953

```
3950 Объявляет — TArray<FString> Filenames;
3951 Вызывает GetProjectCodeFilenames(Filenames)
3952 Возвращает Filenames.Num()
```

<a id="sym-1037360"></a>

## GameProjectUtils::GetProjectSourceDirectoryInfo

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3955 · function

```
void GameProjectUtils::GetProjectSourceDirectoryInfo(int32 & OutNumCodeFiles,int64 & OutDirectorySize)
```

AST с фрагментами · строки 3955–3972

```
3957 Операция — TRACE_CPUPROFILER_EVENT_SCOPE(GameProjectUtils::GetProjectSourceDirectoryInfo) TAtomic<int32> NumCodeFiles(0)
3960 Объявляет — TAtomic<int64> DirectorySize(0);
3961 Объявляет — auto SourceFoundThreadSafeCallback = [&DirectorySize, &NumCodeFiles](const TCHAR* FileName) -> bool { NumCodeFiles++; DirectorySize += IFileManager::Get().FileSize(FileName); return true; };
3969 Вызывает FindCodeFiles(*FPaths::GameSourceDir(), SourceFoundThreadSafeCallback)
3970 Записывает в OutDirectorySize значение DirectorySize
3971 Записывает в OutNumCodeFiles значение NumCodeFiles
```

<a id="sym-1037361"></a>

## GameProjectUtils::GetProjectSourceDirectoryInfo::__anone8dd7c040d02

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3963 · function

```
bool GameProjectUtils::GetProjectSourceDirectoryInfo::__anone8dd7c040d02(const TCHAR* FileName)
```

Лямбда AST · строки 3963–3967

```
3962 Захват лямбды — [&DirectorySize, &NumCodeFiles]
3964 Операция — NumCodeFiles++
3965 Обновляет DirectorySize операцией += с IFileManager::Get().FileSize(FileName)
3966 Возвращает true
```

<a id="sym-1037362"></a>

## GameProjectUtils::ProjectHasCodeFiles

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3974 · function

```
bool GameProjectUtils::ProjectHasCodeFiles()
```

AST · строки 3974–3979

```
3976 Объявляет — TArray<FString> FileNames;
3977 Вызывает FindCodeFiles(*FPaths::GameSourceDir(), FileNames, 1)
3978 Возвращает FileNames.Num() > 0
```

<a id="sym-1037363"></a>

## GameProjectUtils::GetRequiredAdditionalDependencies

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 3981 · function

```
TArray<FString> GameProjectUtils::GetRequiredAdditionalDependencies(const FNewClassInfo & ClassInfo)
```

AST · строки 3981–4004

```
3983 Объявляет — TArray<FString> Out;
3985 Выбор ветви — switch (ClassInfo.ClassType)
3987   Ветка FNewClassInfo::EClassType::SlateWidget
3988   Ветка FNewClassInfo::EClassType::SlateWidgetStyle
3989     Вызывает Out.Reserve(2)
3990     Вызывает Out.Add(TEXT("Slate"))
3991     Вызывает Out.Add(TEXT("SlateCore"))
3992     Выходит из ближайшего цикла или switch — break;
3994   Ветка FNewClassInfo::EClassType::UObject
3995     Объявляет — auto ClassPackageName = ClassInfo.BaseClass->GetOutermost()->GetFName().ToString();
3997     Вызывает checkf(ClassPackageName.StartsWith(TEXT("/Script/")), TEXT("Class outermost should start with /Script/"))
3999     Вызывает Out.Add(ClassPackageName.Mid(8))
4000     Выходит из ближайшего цикла или switch — break;
4003 Возвращает Out
```

<a id="sym-1037364"></a>

## GameProjectUtils::AddCodeToProject_Internal

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 4006 · function

```
GameProjectUtils::EAddCodeToProjectResult GameProjectUtils::AddCodeToProject_Internal(const FString & NewClassName,const FString & NewClassPath,const FModuleContextInfo & ModuleInfo,const FNewClassInfo ParentClassInfo,const TSet<FString> & DisallowedHeaderNames,FString & OutHeaderFilePath,FString & OutCppFilePath,FText & OutFailReason,EReloadStatus & OutReloadStatus)
```

AST · строки 4006–4262

```
4008 Если ( !ParentClassInfo.IsSet() )
4010   Записывает в OutFailReason значение LOCTEXT("MissingParentClass", "You must specify a parent class")
4011   Возвращает EAddCodeToProjectResult::InvalidInput
4014 Объявляет — const FString CleanClassName = ParentClassInfo.GetCleanClassName(NewClassName);
4015 Объявляет — const FString FinalClassName = ParentClassInfo.GetFinalClassName(NewClassName);
4017 Если (!IsValidClassNameForCreation(FinalClassName, ModuleInfo, DisallowedHeaderNames, OutFailReason))
4019   Возвращает EAddCodeToProjectResult::InvalidInput
4022 Если ( !FApp::HasProjectName() )
4024   Записывает в OutFailReason значение LOCTEXT("AddCodeToProject_NoGameName", "You can not add code because you have not loaded a project.")
4025   Возвращает EAddCodeToProjectResult::FailedToAddCode
4028 Объявляет — FString NewHeaderPath;
4029 Объявляет — FString NewCppPath;
4030 Если ( !CalculateSourcePaths(NewClassPath, ModuleInfo, NewHeaderPath, NewCppPath, &OutFailReason) )
4032   Возвращает EAddCodeToProjectResult::FailedToAddCode
4035 Объявляет — FScopedSlowTask SlowTask( 7, LOCTEXT( "AddingCodeToProject", "Adding code to project..." ) );
4036 Вызывает SlowTask.MakeDialog()
4038 Вызывает SlowTask.EnterProgressFrame()
4040 Объявляет — auto RequiredDependencies = GetRequiredAdditionalDependencies(ParentClassInfo);
4041 Вызывает RequiredDependencies.Remove(ModuleInfo.ModuleName)
4044 Объявляет — auto bUpdateProjectModules = false;
4047 Объявляет — TArray<FString> CreatedFiles;
4048 Объявляет — TArray<FString> StartupModuleNames;
4050 Объявляет — const bool bProjectHadCodeFiles = ProjectHasCodeFiles();
4051 Если (!bProjectHadCodeFiles)
4054   Вызывает IFileManager::Get().DeleteDirectory(*(FPaths::ProjectIntermediateDir() / TEXT("Source")), false, true)
4057   Объявляет — const FString SourceDir = FPaths::GameSourceDir().LeftChop(1);
4060   Объявляет — const FString GameModuleName = FApp::GetProjectName();
4062   Если ( GenerateBasicSourceCode(SourceDir, GameModuleName, FPaths::ProjectDir(), StartupModuleNames, CreatedFiles, OutFailReason) )
4064     Записывает в bUpdateProjectModules значение true
4066   Иначе
4068     Вызывает DeleteCreatedFiles(SourceDir, CreatedFiles)
4069     Возвращает EAddCodeToProjectResult::FailedToAddCode
4073 Если (RequiredDependencies.Num() > 0 || bUpdateProjectModules)
4075   Вызывает UpdateProject( FProjectDescriptorModifier::CreateLambda( [&StartupModuleNames, &RequiredDependencies, &ModuleInfo, bUpdateProjectModules](FProjectDescriptor& Descriptor) { bool bNeedsUpdate = false; bNeedsUpdate |= UpdateStartupModuleNames(Descriptor, bUpdateProjectModules ? &StartupModuleNames : nullptr); bNeedsUpdate |= UpdateRequiredAdditionalDependencies(Descriptor, RequiredDependencies, ModuleInfo.ModuleName); return bNeedsUpdate; }))
4088 Вызывает SlowTask.EnterProgressFrame()
4091 Объявляет — const FString NewHeaderFilename = NewHeaderPath / ParentClassInfo.GetHeaderFilename(NewClassName);
4093 Объявляет — FString UnusedSyncLocation;
4094 Объявляет — TArray<FString> ClassSpecifiers;
4097 Если (ParentClassInfo.ClassType == FNewClassInfo::EClassType::UInterface)
4099   Вызывает ClassSpecifiers.Add(TEXT("MinimalAPI"))
4102 Если ( GenerateClassHeaderFile(NewHeaderFilename, CleanClassName, ParentClassInfo, ClassSpecifiers, TEXT(""), TEXT(""), UnusedSyncLocation, ModuleInfo, false, OutFailReason) )
4104   Вызывает CreatedFiles.Add(NewHeaderFilename)
4106 Иначе
4108   Вызывает DeleteCreatedFiles(NewHeaderPath, CreatedFiles)
4109   Возвращает EAddCodeToProjectResult::FailedToAddCode
4113 Вызывает SlowTask.EnterProgressFrame()
4116 Объявляет — const FString NewCppFilename = NewCppPath / ParentClassInfo.GetSourceFilename(NewClassName);
4118 Объявляет — FString UnusedSyncLocation;
4119 Если ( GenerateClassCPPFile(NewCppFilename, CleanClassName, ParentClassInfo, TArray<FString>(), TArray<FString>(), TEXT(""), UnusedSyncLocation, ModuleInfo, OutFailReason) )
4121   Вызывает CreatedFiles.Add(NewCppFilename)
4123 Иначе
4125   Вызывает DeleteCreatedFiles(NewCppPath, CreatedFiles)
4126   Возвращает EAddCodeToProjectResult::FailedToAddCode
4130 Вызывает SlowTask.EnterProgressFrame()
4132 Объявляет — TArray<FString> CreatedFilesForExternalAppRead;
4133 Вызывает CreatedFilesForExternalAppRead.Reserve(CreatedFiles.Num())
4134 Перебор — for (const FString& CreatedFile : CreatedFiles)
4136   Вызывает CreatedFilesForExternalAppRead.Add( IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*CreatedFile) )
4139 Объявляет — bool bGenerateProjectFiles = true;
4142 Если ( bProjectHadCodeFiles && FSourceCodeNavigation::AddSourceFiles(CreatedFilesForExternalAppRead) )
4145   Записывает в bGenerateProjectFiles значение false
4148 Если ( bGenerateProjectFiles )
4151   Если ( !FDesktopPlatformModule::Get()->GenerateProjectFiles(FPaths::RootDir(), FPaths::GetProjectFilePath(), GWarn) )
4153     Записывает в OutFailReason значение LOCTEXT("FailedToGenerateProjectFiles", "Failed to generate project files.")
4154     Возвращает EAddCodeToProjectResult::FailedToHotReload
4158 Вызывает SlowTask.EnterProgressFrame()
4161 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
4162 Если ( ISourceControlModule::Get().IsEnabled() && SourceControlProvider.IsAvailable() )
4164   Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), CreatedFilesForExternalAppRead)
4167 Вызывает SlowTask.EnterProgressFrame( 1.0f, LOCTEXT("CompilingCPlusPlusCode", "Compiling new C++ code.  Please wait..."))
4169 Записывает в OutHeaderFilePath значение NewHeaderFilename
4170 Записывает в OutCppFilePath значение NewCppFilename
4171 Записывает в OutReloadStatus значение EReloadStatus::NotReloaded
4173 Ветка препроцессора — #if WITH_LIVE_CODING
4174   Объявляет — ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME);
4175   Если (LiveCoding != nullptr && LiveCoding->IsEnabledForSession())
4177     Если (!bProjectHadCodeFiles)
4179       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("LiveCodingNoSources", "Project now includes sources, please close the editor and build from your IDE."))
4180       Возвращает EAddCodeToProjectResult::Succeeded
4183     Если (LiveCoding->AutomaticallyCompileNewClasses())
4185       Вызывает LiveCoding->Compile(ELiveCodingCompileFlags::None, nullptr)
4186       Записывает в OutReloadStatus значение EReloadStatus::Reloaded
4188     Возвращает EAddCodeToProjectResult::Succeeded
4192 Если (!bProjectHadCodeFiles)
4195   Объявляет — const FString GameModuleName = FApp::GetProjectName();
4196   Вызывает check(ModuleInfo.ModuleName == GameModuleName)
4200   Объявляет — FString NewUBTTargetName = GameModuleName + TEXT("Editor");
4201   Вызывает FPlatformMisc::SetUBTTargetName(*NewUBTTargetName)
4203   Объявляет — IHotReloadInterface& HotReloadSupport = FModuleManager::LoadModuleChecked<IHotReloadInterface>("HotReload");
4204   Если (!HotReloadSupport.RecompileModule(*GameModuleName, *GWarn, ERecompileModuleFlags::ReloadAfterRecompile | ERecompileModuleFlags::ForceCodeProject))
4206     Записывает в OutFailReason значение LOCTEXT("FailedToCompileNewGameModule", "Failed to compile newly created game module.")
4207     Возвращает EAddCodeToProjectResult::FailedToHotReload
4211   Вызывает FSourceCodeNavigation::AccessOnNewModuleAdded().Broadcast(*GameModuleName)
4212   Записывает в OutReloadStatus значение EReloadStatus::Reloaded
4214 Иначе
4214   Если (GetDefault<UEditorPerProjectUserSettings>()->bAutomaticallyHotReloadNewClasses)
4216     Объявляет — FModuleStatus ModuleStatus;
4217     Объявляет — const FName ModuleFName = *ModuleInfo.ModuleName;
4218     Если (ensure(FModuleManager::Get().QueryModule(ModuleFName, ModuleStatus)))
4221       Объявляет — TArray<UPackage*> PackagesToRebind;
4222       Если (ModuleStatus.bIsLoaded)
4224         Объявляет — const bool bIsHotReloadable = FModuleManager::Get().DoesLoadedModuleHaveUObjects(ModuleFName);
4225         Если (bIsHotReloadable)
4228           Объявляет — const FString PotentialPackageName = FString(TEXT("/Script/")) + ModuleInfo.ModuleName;
4229           Объявляет — UPackage* Package = FindPackage(nullptr, *PotentialPackageName);
4230           Если (Package)
4232             Вызывает PackagesToRebind.Add(Package)
4237       Объявляет — IHotReloadInterface& HotReloadSupport = FModuleManager::LoadModuleChecked<IHotReloadInterface>("HotReload");
4238       Если (PackagesToRebind.Num() > 0)
4241         Объявляет — ECompilationResult::Type CompilationResult = HotReloadSupport.RebindPackages( PackagesToRebind, EHotReloadFlags::WaitForCompletion, *GWarn );
4242         Если ( CompilationResult != ECompilationResult::Succeeded && CompilationResult != ECompilationResult::UpToDate )
4244           Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToHotReloadModuleFmt", "Failed to automatically hot reload the '{0}' module."), FText::FromString(ModuleInfo.ModuleName))
4245           Возвращает EAddCodeToProjectResult::FailedToHotReload
4248       Иначе
4251         Если (!HotReloadSupport.RecompileModule(ModuleFName, *GWarn, ERecompileModuleFlags::ReloadAfterRecompile))
4253           Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToCompileModuleFmt", "Failed to automatically compile the '{0}' module."), FText::FromString(ModuleInfo.ModuleName))
4254           Возвращает EAddCodeToProjectResult::FailedToHotReload
4258     Записывает в OutReloadStatus значение EReloadStatus::Reloaded
4261 Возвращает EAddCodeToProjectResult::Succeeded
```

<a id="sym-1037365"></a>

## GameProjectUtils::AddCodeToProject_Internal::__anone8dd7c040e02

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 4078 · function

```
GameProjectUtils::AddCodeToProject_Internal::__anone8dd7c040e02(FProjectDescriptor& Descriptor)
```

Лямбда AST · строки 4078–4085

```
4077 Захват лямбды — [&StartupModuleNames, &RequiredDependencies, &ModuleInfo, bUpdateProjectModules]
4079 Объявляет — bool bNeedsUpdate = false;
4081 Обновляет bNeedsUpdate операцией |= с UpdateStartupModuleNames(Descriptor, bUpdateProjectModules ? &StartupModuleNames : nullptr)
4082 Обновляет bNeedsUpdate операцией |= с UpdateRequiredAdditionalDependencies(Descriptor, RequiredDependencies, ModuleInfo.ModuleName)
4084 Возвращает bNeedsUpdate
```

<a id="sym-1037366"></a>

## GameProjectUtils::FindSourceFileInProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 4264 · function

```
bool GameProjectUtils::FindSourceFileInProject(const FString & InFilename,const FString & InSearchPath,FString & OutPath)
```

AST · строки 4264–4277

```
4266 Объявляет — TArray<FString> Filenames;
4267 Вызывает IFileManager::Get().FindFilesRecursive(Filenames, *InSearchPath, *InFilename, true, false, false)
4269 Если (Filenames.Num())
4272   Записывает в OutPath значение Filenames[0]
4273   Возвращает true
4276 Возвращает false
```

<a id="sym-1037367"></a>

## GameProjectUtils::HarvestCursorSyncLocation

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 4280 · function

```
void GameProjectUtils::HarvestCursorSyncLocation(FString & FinalOutput,FString & OutSyncLocation)
```

AST · строки 4280–4307

```
4282 Вызывает OutSyncLocation.Empty()
4285 Объявляет — TArray<FString> Lines;
4286 Вызывает FinalOutput.ParseIntoArray( Lines, TEXT( "\n" ), false )
4287 Цикл — for( int32 LineIdx = 0; LineIdx < Lines.Num(); ++LineIdx )
4289   Объявляет — const FString& Line = Lines[ LineIdx ];
4290   Объявляет — int32 CharLoc = Line.Find( TEXT( "%CURSORFOCUSLOCATION%" ) );
4291   Если ( CharLoc != INDEX_NONE )
4294     Записывает в OutSyncLocation значение FString::Printf( TEXT( "%d:%d" ), LineIdx + 1, CharLoc + 1 )
4295     Выходит из ближайшего цикла или switch — break;
4300 Если ( OutSyncLocation.IsEmpty() )
4302   Записывает в OutSyncLocation значение TEXT( "1:1" )
4306 Записывает в FinalOutput значение FinalOutput.Replace(TEXT("%CURSORFOCUSLOCATION%"), TEXT(""), ESearchCase::CaseSensitive)
```

<a id="sym-1037368"></a>

## GameProjectUtils::InsertFeaturePacksIntoINIFile

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 4309 · function

```
bool GameProjectUtils::InsertFeaturePacksIntoINIFile(const FProjectInformation & InProjectInfo,FText & OutFailReason)
```

AST · строки 4309–4313

```
4311 Записывает в OutFailReason значение LOCTEXT("DeprecatedStarterPack", "Deprecated: Ability to add Starter Content has been removed")
4312 Возвращает false
```

<a id="sym-1037369"></a>

## GameProjectUtils::AddSharedContentToProject

Source/Editor/GameProjectGeneration/Private/GameProjectUtils.cpp, строка 4315 · function

```
bool GameProjectUtils::AddSharedContentToProject(const FProjectInformation & InProjectInfo,TArray<FString> & CreatedFiles,FText & OutFailReason)
```

AST · строки 4315–4365

```
4318 Объявляет — const FString SrcFolder = FPaths::GetPath(InProjectInfo.TemplateFile);
4319 Объявляет — const FString DestFolder = FPaths::GetPath(InProjectInfo.ProjectFilename);
4322 Объявляет — UTemplateProjectDefs* TemplateDefs = LoadTemplateDefs(SrcFolder);
4323 Если (TemplateDefs != NULL)
4325   Объявляет — EFeaturePackDetailLevel RequiredDetail = EFeaturePackDetailLevel::High;
4326   Если (InProjectInfo.TargetedHardware == EHardwareClass::Mobile)
4328     Записывает в RequiredDetail значение EFeaturePackDetailLevel::Standard
4331   Объявляет — TUniquePtr<FFeaturePackContentSource> TempFeaturePack = MakeUnique<FFeaturePackContentSource>();
4332   Объявляет — bool bCopied = TempFeaturePack->InsertAdditionalResources(TemplateDefs->SharedContentPacks, RequiredDetail, DestFolder, CreatedFiles);
4333   Если ( bCopied == false )
4335     Объявляет — FFormatNamedArguments Args;
4336     Вызывает Args.Add(TEXT("TemplateName"), FText::FromString(SrcFolder))
4337     Записывает в OutFailReason значение FText::Format(LOCTEXT("SharedResourceError", "Error adding shared resources for '{TemplateName}'."), Args)
4338     Возвращает false
4341   Если (!TemplateDefs->Variants.IsEmpty() && InProjectInfo.Variant != NAME_None)
4343     Объявляет — const FTemplateVariant* Variant = TemplateDefs->FindVariant(InProjectInfo.Variant);
4344     Если (!Variant)
4346       Объявляет — FFormatNamedArguments Args;
4347       Вызывает Args.Add(TEXT("TemplateName"), FText::FromString(SrcFolder))
4348       Записывает в OutFailReason значение FText::Format(LOCTEXT("UnknownVariantError", "Unknown variant specified for '{TemplateName}'."), Args)
4349       Возвращает false
4352     Объявляет — TUniquePtr<FFeaturePackContentSource> TempVariantFeaturePack = MakeUnique<FFeaturePackContentSource>();
4353     Объявляет — bool bVariantCopied = TempVariantFeaturePack->InsertAdditionalResources(Variant->SharedContentPacks, RequiredDetail, DestFolder, CreatedFiles);
4354     Если ( bVariantCopied == false )
4356       Объявляет — FFormatNamedArguments Args;
4357       Вызывает Args.Add(TEXT("VariantName"), Variant->GetDisplayNameText())
4358       Вызывает Args.Add(TEXT("TemplateName"), FText::FromString(SrcFolder))
4359       Записывает в OutFailReason значение FText::Format(LOCTEXT("VariantSharedResourceError", "Error adding variant '{VariantName}' shared resources for '{TemplateName}'."), Args)
4360       Возвращает false
4364 Возвращает true
```

<a id="sym-1037370"></a>

## SGetDisableIDEWidget::Construct

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 25 · function

```
void SGetDisableIDEWidget::Construct(const FArguments & InArgs)
```

AST · строки 25–31

```
27 Операция — ChildSlot [ CreateGetDisableIDEWidget() ]
```

<a id="sym-1037371"></a>

## SGetDisableIDEWidget::CreateGetDisableIDEWidget

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 33 · function

```
TSharedRef<SWidget> SGetDisableIDEWidget::CreateGetDisableIDEWidget()
```

AST · строки 33–39

```
35 Возвращает SNew(SPrimaryButton) .Text(FText::Format(LOCTEXT("IDEDisableButton", "Disable {0}"), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())) .OnClicked(this, &SGetDisableIDEWidget::OnDisableIDEClicked)
```

<a id="sym-1037372"></a>

## SGetDisableIDEWidget::OnDisableIDEClicked

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 41 · function

```
FReply SGetDisableIDEWidget::OnDisableIDEClicked()
```

AST · строки 41–46

```
43 Вызывает FSourceCodeNavigation::SetPreferredAccessor(TEXT("NullSourceCodeAccessor"))
45 Возвращает FReply::Handled()
```

<a id="sym-1037373"></a>

## SGetSuggestedIDEWidget::Construct

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 50 · function

```
void SGetSuggestedIDEWidget::Construct(const FArguments & InArgs)
```

AST · строки 50–58

```
52 Вызывает SetVisibility(InArgs._VisibilityOverride.IsSet() ? InArgs._VisibilityOverride : TAttribute<EVisibility>(this, &SGetSuggestedIDEWidget::GetVisibility))
54 Операция — ChildSlot [ CreateGetSuggestedIDEWidget() ]
```

<a id="sym-1037374"></a>

## SGetSuggestedIDEWidget::CreateGetSuggestedIDEWidget

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 60 · function

```
TSharedRef<SWidget> SGetSuggestedIDEWidget::CreateGetSuggestedIDEWidget()
```

AST · строки 60–77

```
62 Если (FSourceCodeNavigation::GetCanDirectlyInstallSourceCodeIDE())
65   Возвращает SNew(SPrimaryButton) .Text(FText::Format(LOCTEXT("IDEInstallButtonText", "Install {0}"), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())) .OnClicked(this, &SGetSuggestedIDEWidget::OnInstallIDEClicked)
70 Иначе
72   Возвращает SNew(SPrimaryButton) .Text(FText::Format(LOCTEXT("IDEDownloadLinkText", "Download {0}"), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())) .OnClicked(this, &SGetSuggestedIDEWidget::OnDownloadIDEClicked, FSourceCodeNavigation::GetSuggestedSourceCodeIDEDownloadURL())
```

<a id="sym-1037375"></a>

## SGetSuggestedIDEWidget::GetVisibility

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 79 · function

```
EVisibility SGetSuggestedIDEWidget::GetVisibility() const
```

AST · строки 79–82

```
81 Возвращает FSourceCodeNavigation::IsCompilerAvailable() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1037376"></a>

## SGetSuggestedIDEWidget::OnDownloadIDEClicked

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 84 · function

```
FReply SGetSuggestedIDEWidget::OnDownloadIDEClicked(FString URL)
```

AST · строки 84–89

```
86 Вызывает FPlatformProcess::LaunchURL(*URL, NULL, NULL)
88 Возвращает FReply::Handled()
```

<a id="sym-1037377"></a>

## SGetSuggestedIDEWidget::OnInstallIDEClicked

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 91 · function

```
FReply SGetSuggestedIDEWidget::OnInstallIDEClicked()
```

AST · строки 91–140

```
94 Если (IDEDownloadNotification.IsValid() && IDEDownloadNotification->GetCompletionState() == SNotificationItem::CS_None)
96   Вызывает IDEDownloadNotification.Reset()
100 Если (!IDEDownloadNotification.IsValid() || IDEDownloadNotification->GetCompletionState() != SNotificationItem::ECompletionState::CS_Pending)
102   Объявляет — FText MessageText = FText::Format(LOCTEXT("DownloadingIDEInstaller", "Downloading {0} Installer..."), FSourceCodeNavigation::GetSuggestedSourceCodeIDE(true));
104   Если (!IDEDownloadNotification.IsValid())
106     Объявляет — FNotificationInfo Info(MessageText);
107     Записывает в Info.bUseLargeFont значение false
108     Записывает в Info.bFireAndForget значение false
109     Записывает в Info.bUseSuccessFailIcons значение true
110     Записывает в Info.bUseThrobber значение true
112     Записывает в IDEDownloadNotification значение FSlateNotificationManager::Get().AddNotification(Info)
114   Иначе
117     Вызывает IDEDownloadNotification->SetText(MessageText)
119   Вызывает IDEDownloadNotification->SetCompletionState(SNotificationItem::ECompletionState::CS_Pending)
121   Вызывает FSourceCodeNavigation::DownloadAndInstallSuggestedIDE(FOnIDEInstallerDownloadComplete::CreateStatic(&SGetSuggestedIDEWidget::OnIDEInstallerDownloadComplete))
123   Если (FEngineAnalytics::IsAvailable())
125     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.InstalledIDE"))
130 Объявляет — TSharedPtr<SWindow> ThisWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
132 Если (ThisWindow.IsValid() && ThisWindow->IsModalWindow())
136   Вызывает ThisWindow->RequestDestroyWindow()
139 Возвращает FReply::Handled()
```

<a id="sym-1037378"></a>

## SGetSuggestedIDEWidget::OnIDEInstallerDownloadComplete

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.cpp, строка 142 · function

```
void SGetSuggestedIDEWidget::OnIDEInstallerDownloadComplete(bool bWasSuccessful)
```

AST · строки 142–160

```
144 Если (IDEDownloadNotification.IsValid())
146   Если (bWasSuccessful)
148     Вызывает IDEDownloadNotification->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
149     Вызывает IDEDownloadNotification->SetText(LOCTEXT("IDEDownloadSuccess", "Starting installation..."))
151   Иначе
153     Вызывает IDEDownloadNotification->SetCompletionState(SNotificationItem::ECompletionState::CS_Fail)
154     Вызывает IDEDownloadNotification->SetText(LOCTEXT("IDEDownloadFailure", "Failed to download installer. Please check your internet connection."))
157   Вызывает IDEDownloadNotification->ExpireAndFadeout()
158   Записывает в IDEDownloadNotification значение nullptr
```

<a id="sym-1037379"></a>

## SGetSuggestedIDEWidget::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 22 · function

```
SGetSuggestedIDEWidget::SLATE_BEGIN_ARGS(SGetSuggestedIDEWidget)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1037380"></a>

## SGetSuggestedIDEWidget::SLATE_ATTRIBUTE

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 24 · prototype

```
SGetSuggestedIDEWidget::SLATE_ATTRIBUTE(EVisibility,VisibilityOverride)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1037381"></a>

## SGetSuggestedIDEWidget::CreateGetSuggestedIDEWidget

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 32 · prototype

```
TSharedRef<SWidget> SGetSuggestedIDEWidget::CreateGetSuggestedIDEWidget()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037374)

Комментарий исходника

```
Creates the appropriate widget to display for the platform
```

<a id="sym-1037382"></a>

## SGetSuggestedIDEWidget::GetVisibility

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 35 · prototype

```
EVisibility SGetSuggestedIDEWidget::GetVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037375)

Комментарий исходника

```
Gets the visibility of the global error label IDE Link
```

<a id="sym-1037383"></a>

## SGetSuggestedIDEWidget::OnDownloadIDEClicked

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 38 · prototype

```
FReply SGetSuggestedIDEWidget::OnDownloadIDEClicked(FString URL)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037376)

Комментарий исходника

```
Handler for when the error label IDE hyperlink was clicked
```

<a id="sym-1037384"></a>

## SGetSuggestedIDEWidget::OnInstallIDEClicked

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 41 · prototype

```
FReply SGetSuggestedIDEWidget::OnInstallIDEClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037377)

Комментарий исходника

```
Handler for when the install IDE button was clicked
```

<a id="sym-1037385"></a>

## SGetSuggestedIDEWidget::OnIDEInstallerDownloadComplete

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 44 · prototype

```
void SGetSuggestedIDEWidget::OnIDEInstallerDownloadComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037378)

Комментарий исходника

```
Handler for when the suggested IDE installer has finished downloading
```

<a id="sym-1037386"></a>

## SGetDisableIDEWidget::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 60 · function

```
SGetDisableIDEWidget::SLATE_BEGIN_ARGS(SGetDisableIDEWidget)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1037387"></a>

## SGetDisableIDEWidget::SLATE_END_ARGS

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 61 · prototype

```
SGetDisableIDEWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1037388"></a>

## SGetDisableIDEWidget::CreateGetDisableIDEWidget

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 68 · prototype

```
TSharedRef<SWidget> SGetDisableIDEWidget::CreateGetDisableIDEWidget()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037371)

Комментарий исходника

```
Creates the appropriate widget to display for the platform
```

<a id="sym-1037389"></a>

## SGetDisableIDEWidget::OnDisableIDEClicked

Source/Editor/GameProjectGeneration/Private/SGetSuggestedIDEWidget.h, строка 71 · prototype

```
FReply SGetDisableIDEWidget::OnDisableIDEClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037372)

Комментарий исходника

```
Handler for when the disable button is clicked
```

<a id="sym-1037390"></a>

## FParentClassItem::FParentClassItem

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 60 · function

```
FParentClassItem::FParentClassItem(const FNewClassInfo & InParentClassInfo)
```

AST · строки 60–62

```
61 Инициализирует — : ParentClassInfo(InParentClassInfo)
62 Пустое тело функции.
```

<a id="sym-1037391"></a>

## FNativeClassParentFilter::FNativeClassParentFilter

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 68 · function

```
FNativeClassParentFilter::FNativeClassParentFilter()
```

AST · строки 68–71

```
70 Записывает в ProjectModules значение GameProjectUtils::GetCurrentProjectModules()
```

<a id="sym-1037392"></a>

## FNativeClassParentFilter::IsClassAllowed

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 73 · function

```
bool FNativeClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат GameProjectUtils::IsValidBaseClassForCreation с аргументами InClass, ProjectModules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–77

```
76 Возвращает GameProjectUtils::IsValidBaseClassForCreation(InClass, ProjectModules)
```

<a id="sym-1037393"></a>

## FNativeClassParentFilter::IsUnloadedClassAllowed

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 79 · function

```
bool FNativeClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-1037394"></a>

## FindPublicEngineHeaderFiles

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 89 · function

```
void FindPublicEngineHeaderFiles(TArray<FString> & OutFiles,const FString & Path)
```

AST · строки 89–98

```
91 Объявляет — TArray<FString> ModuleDirs;
92 Вызывает IFileManager::Get().FindFiles(ModuleDirs, *(Path / TEXT("*")), false, true)
93 Перебор — for (const FString& ModuleDir : ModuleDirs)
95   Вызывает IFileManager::Get().FindFilesRecursive(OutFiles, *(Path / ModuleDir / TEXT("Classes")), TEXT("*.h"), true, false, false)
96   Вызывает IFileManager::Get().FindFilesRecursive(OutFiles, *(Path / ModuleDir / TEXT("Public")), TEXT("*.h"), true, false, false)
```

<a id="sym-1037395"></a>

## SNewClassDialog::Construct

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 101 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNewClassDialog::Construct(const FArguments & InArgs)
```

AST · строки 101–782

```
103 Записывает в ClassDomain значение InArgs._ClassDomain
104 Записывает в bSyncContentBrowserToNewClass значение InArgs._SyncContentBrowserToNewClass
107 Объявляет — TArray<FModuleContextInfo> CurrentModules = GameProjectUtils::GetCurrentProjectModules();
108 Вызывает check(CurrentModules.Num())
110 Объявляет — TArray<FModuleContextInfo> CurrentPluginModules = GameProjectUtils::GetCurrentProjectPluginModules();
112 Вызывает CurrentModules.Append(CurrentPluginModules)
114 Вызывает AvailableModules.Reserve(CurrentModules.Num())
115 Перебор — for(const FModuleContextInfo& ModuleInfo : CurrentModules)
117   Вызывает AvailableModules.Emplace(MakeShareable(new FModuleContextInfo(ModuleInfo)))
120 Вызывает Algo::SortBy(AvailableModules, &FModuleContextInfo::ModuleName)
125 Если (ClassDomain == EClassDomain::Blueprint)
127   Записывает в NewClassPath значение InArgs._InitialPath.IsEmpty() ? TEXT("/Game") : InArgs._InitialPath
130   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
131   Записывает в NewClassPath значение ContentBrowserModule.Get().GetInitialPathToSaveAsset(FContentBrowserItemPath(NewClassPath, EContentBrowserPathType::Internal)).GetInternalPathString()
133 Иначе
133   Если (!InArgs._InitialPath.IsEmpty())
135     Объявляет — const FString AbsoluteInitialPath = FPaths::ConvertRelativePathToFull(InArgs._InitialPath);
136     Перебор — for(const auto& AvailableModule : AvailableModules)
138       Если (AbsoluteInitialPath.StartsWith(AvailableModule->ModuleSourcePath))
140         Записывает в SelectedModuleInfo значение AvailableModule
141         Записывает в NewClassPath значение AbsoluteInitialPath
142         Выходит из ближайшего цикла или switch — break;
147 Записывает в DefaultClassPrefix значение InArgs._DefaultClassPrefix
148 Записывает в DefaultClassName значение InArgs._DefaultClassName
153 Если (ClassDomain == EClassDomain::Native && !SelectedModuleInfo.IsValid())
155   Объявляет — const FString ProjectName = FApp::GetProjectName();
159   Объявляет — TSharedPtr<FModuleContextInfo> ProjectModule;
160   Объявляет — TSharedPtr<FModuleContextInfo> RuntimeModule;
162   Перебор — for (const auto& AvailableModule : AvailableModules)
165     Если (AvailableModule->ModuleName == LastSelectedModuleName)
167       Записывает в SelectedModuleInfo значение AvailableModule
168       Выходит из ближайшего цикла или switch — break;
171     Если (AvailableModule->ModuleName == ProjectName)
173       Записывает в ProjectModule значение AvailableModule
177     Если (AvailableModule->ModuleType == EHostType::Runtime && RuntimeModule == nullptr)
179       Записывает в RuntimeModule значение AvailableModule
183   Если (!SelectedModuleInfo.IsValid())
185     Если (ProjectModule.IsValid())
188       Записывает в SelectedModuleInfo значение ProjectModule
190     Иначе
190       Если (RuntimeModule.IsValid())
193         Записывает в SelectedModuleInfo значение RuntimeModule
195       Иначе
198         Записывает в SelectedModuleInfo значение AvailableModules[0]
202   Записывает в NewClassPath значение SelectedModuleInfo->ModuleSourcePath
205 Записывает в ClassLocation значение GameProjectUtils::EClassLocation::UserDefined
207 Записывает в ParentClassInfo значение FNewClassInfo(InArgs._Class)
209 Записывает в bShowFullClassTree значение false
211 Записывает в LastPeriodicValidityCheckTime значение 0
212 Записывает в PeriodicValidityCheckFrequency значение 4
213 Записывает в bLastInputValidityCheckSuccessful значение true
214 Записывает в bPreventPeriodicValidityChecksUntilNextChange значение false
216 Объявляет — FClassViewerInitializationOptions Options;
217 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
218 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
219 Записывает в Options.bIsActorsOnly значение false
220 Записывает в Options.bIsPlaceableOnly значение false
221 Записывает в Options.bIsBlueprintBaseOnly значение false
222 Записывает в Options.bShowUnloadedBlueprints значение false
223 Записывает в Options.bShowNoneOption значение false
224 Записывает в Options.bShowObjectRootClass значение true
225 Записывает в Options.bExpandRootNodes значение true
227 Объявляет — TSharedPtr<IClassViewerFilter> ClassFilter = InArgs._ClassViewerFilter;
228 Если (!ClassFilter.IsValid() && InArgs._ClassDomain == EClassDomain::Native)
231   Записывает в ClassFilter значение MakeShared<FNativeClassParentFilter>()
234 Если (ClassFilter.IsValid())
236   Вызывает Options.ClassFilters.Add(ClassFilter.ToSharedRef())
239   Если (!ClassFilter->IsClassAllowed(Options, UObject::StaticClass(), MakeShared<FClassViewerFilterFuncs>()))
241     Записывает в Options.bShowObjectRootClass значение false
245 Записывает в ClassViewer значение StaticCastSharedRef<SClassViewer>(FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SNewClassDialog::OnAdvancedClassSelected)))
248 Объявляет — TArray<FNewClassInfo> ValidatedFeaturedClasses;
249 Вызывает ValidatedFeaturedClasses.Reserve(InArgs._FeaturedClasses.Num())
250 Перебор — for (const FNewClassInfo& FeaturedClassInfo : InArgs._FeaturedClasses)
252   Если (FeaturedClassInfo.ClassType != FNewClassInfo::EClassType::UObject || ClassViewer->IsClassAllowed(FeaturedClassInfo.BaseClass))
254     Вызывает ValidatedFeaturedClasses.Add(FeaturedClassInfo)
258 Вызывает SetupParentClassItems(ValidatedFeaturedClasses)
259 Вызывает UpdateInputValidity()
261 Объявляет — TSharedRef<SWidget> DocWidget = IDocumentation::Get()->CreateAnchor(TAttribute<FString>(this, &SNewClassDialog::GetSelectedParentDocLink));
262 Вызывает DocWidget->SetVisibility(TAttribute<EVisibility>(this, &SNewClassDialog::GetDocLinkVisibility))
264 Объявляет — const float EditableTextHeight = 26.0f;
266 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
268 Объявляет — FPathPickerConfig BlueprintPathConfig;
269 Если (ClassDomain == EClassDomain::Blueprint)
271   Записывает в BlueprintPathConfig.DefaultPath значение NewClassPath
272   Записывает в BlueprintPathConfig.bFocusSearchBoxWhenOpened значение false
273   Записывает в BlueprintPathConfig.bAllowContextMenu значение true
274   Записывает в BlueprintPathConfig.bAllowClassesFolder значение false
275   Записывает в BlueprintPathConfig.bAllowReadOnlyFolders значение false
276   Записывает в BlueprintPathConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SNewClassDialog::OnBlueprintPathSelected)
277   Записывает в BlueprintPathConfig.bNotifyDefaultPathSelected значение true
280 Записывает в OnAddedToProject значение InArgs._OnAddedToProject
282 Операция — ChildSlot [ SNew(SBorder) .Padding(18.0f) .BorderImage( FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush") ) [ SNew(SVerticalBox) .AddMetaData<FTutorialMetaData>(TEXT("AddCodeMajorAnchor")) +SVerticalBox::Slot() [ SAssignNew( MainWizard, SWizard) .ShowPageList(false) .CanFinish(this, &SNewClassDialog::CanFinish) .FinishButtonText( ClassDomain == EClassDomain::Native ? LOCTEXT("FinishButtonText_Native", "Create Class") : FText::Format(LOCTEXT("FinishButtonText_Blueprint", "Create {0} Class"), ParentClassInfo.IsSet() ? ParentClassInfo.GetClassName() : FText::FromStringView(TEXT("Blueprint")))) .FinishButtonToolTip ( ClassDomain == EClassDomain::Native ? LOCTEXT("FinishButtonToolTip_Native", "Creates the code files to add your new class.") : FText::Format(LOCTEXT("FinishButtonToolTip_Blueprint", "Creates the new class based on the specified parent {0} class."), ParentClassInfo.IsSet() ? ParentClassInfo.GetClassName() : FText::FromStringView(TEXT("Blueprint"))) ) .OnCanceled(this, &SNewClassDialog::CancelClicked) .OnFinished(this, &SNewClassDialog::FinishClicked) .ShowHistoryButtons(ClassDomain == EClassDomain::Native || !ParentClassInfo.IsSet()) .InitialPageIndex(ParentClassInfo.IsSet() ? 1 : 0) .PageFooter() [ // Get IDE information SNew(SBorder) .Visibility( this, &SNewClassDialog::GetGlobalErrorLabelVisibility ) .BorderImage(FAppStyle::Get().GetBrush("RoundedError")) .Padding(FMargin(0.0f, 5.0f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.f, 2.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ErrorWithColor")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( this, &SNewClassDialog::GetGlobalErrorLabelText ) .AutoWrapText(true) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(5.f, 0.f) [ SNew(SGetSuggestedIDEWidget) ] ] ] // Choose parent class +SWizard::Page() .CanShow(!ParentClassInfo.IsSet()) // We can't move to this widget page if we've been given a parent class to use [ SNew(SVerticalBox) // Title +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .Text( LOCTEXT( "ParentClassTitle", "Choose Parent Class" ) ) .TransformPolicy(ETextTransformPolicy::ToUpper) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SSegmentedControl<bool>) .OnValueChanged(this, &SNewClassDialog::OnFullClassTreeChanged) .Value(this, &SNewClassDialog::IsFullClassTreeShown) +SSegmentedControl<bool>::Slot(false) .Text(LOCTEXT("CommonClasses", "Common Classes")) + SSegmentedControl<bool>::Slot(true) .Text(LOCTEXT("AllClasses", "All Classes")) ] // Page description and view options +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 10.0f) [ SNew(STextBlock) .Text( ClassDomain == EClassDomain::Native ? LOCTEXT("ChooseParentClassDescription_Native", "This will add a C++ header and source code file to your game project.") : FText::Format(LOCTEXT("ChooseParentClassDescription_Blueprint", "This will add a new class inheriting from {0} to your game project."), ParentClassInfo.IsSet() ? ParentClassInfo.GetClassName() : FText::FromStringView(TEXT("Blueprint"))) ) ] // Add Code list +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.0f, 10.0f) [ SNew(SBorder) .AddMetaData<FTutorialMetaData>(TEXT("AddCodeOptions")) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ // Basic view SAssignNew(ParentClassListView, SListView< TSharedPtr<FParentClassItem> >) .ListItemsSource(&ParentClassItemsSource) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .OnGenerateRow(this, &SNewClassDialog::MakeParentClassListViewWidget) .OnMouseButtonDoubleClick( this, &SNewClassDialog::OnParentClassItemDoubleClicked ) .OnSelectionChanged(this, &SNewClassDialog::OnClassSelected) .Visibility(this, &SNewClassDialog::GetBasicParentClassVisibility) ] +SVerticalBox::Slot() [ // Advanced view SNew(SBox) .Visibility(this, &SNewClassDialog::GetAdvancedParentClassVisibility) [ ClassViewer.ToSharedRef() ] ] ] ] // Class selection +SVerticalBox::Slot() .Padding(30.0f, 2.0f) .AutoHeight() [ SNew(SGridPanel) .FillColumn(1, 1.0f) // Class label + SGridPanel::Slot(0,0) .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 10.0f, 2.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ParentClassLabel", "Selected Class")) ] + SGridPanel::Slot(0, 1) .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 10.0f, 2.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .Text(LOCTEXT("ParentClassSourceLabel", "Selected Class Source")) ] + SGridPanel::Slot(1, 0) .VAlign(VAlign_Center) .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SNewClassDialog::GetSelectedParentClassName) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ DocWidget ] ] + SGridPanel::Slot(1, 1) .VAlign(VAlign_Center) .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .OnNavigate(this, &SNewClassDialog::OnEditCodeClicked) .Text(this, &SNewClassDialog::GetSelectedParentClassFilename) .ToolTipText(FText::Format(LOCTEXT("GoToCode_ToolTip", "Click to open this source file in {0}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE())) .Visibility(this, &SNewClassDialog::GetSourceHyperlinkVisibility) ] ] ] // Name class +SWizard::Page() .OnEnter(this, &SNewClassDialog::OnNamePageEntered) [ SNew(SScrollBox) .AllowContentToShrink(true) // Title +SScrollBox::Slot() .AutoSize() .Padding(0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .Text( this, &SNewClassDialog::GetNameClassTitle ) .TransformPolicy(ETextTransformPolicy::ToUpper) ] +SScrollBox::Slot() .FillSize(1.0f) .MinSize(358.0f) .Padding(0.0f, 10.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("ClassNameDescription", "Enter a name for your new class. Class names may only contain alphanumeric characters, and may not contain a space.") ) .AutoWrapText(true) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text( ClassDomain == EClassDomain::Native ? LOCTEXT("ClassNameDetails_Native", "When you click the \"Create\" button below, a header (.h) file and a source (.cpp) file will be made using this name.") : FText::Format(LOCTEXT("ClassNameDetails_Blueprint", "When you click the \"Create\" button below, a new class inheriting from {0} will be created."), ParentClassInfo.IsSet() ? ParentClassInfo.GetClassName() : FText::FromStringView(TEXT("Blueprint"))) ) .AutoWrapText(true) ] // Name Error label +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Visibility(this, &SNewClassDialog::GetNameErrorLabelVisibility) .Message(this, &SNewClassDialog::GetNameErrorLabelText) ] // Properties +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f )) .Padding(FMargin(6.0f, 4.0f, 7.0f, 4.0f)) [ SNew(SGridPanel) .FillColumn(1, 1.0f) .FillRow(2, 1.0f) // Class type label + SGridPanel::Slot(0, 0) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .Text(LOCTEXT("ClassTypeLabel", "Class Type")) ] +SGridPanel::Slot(1,0) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f) [ SNew(SSegmentedControl<GameProjectUtils::EClassLocation>) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .OnValueChanged(this, &SNewClassDialog::OnClassLocationChanged) .Value(this, &SNewClassDialog::IsClassLocationActive) + SSegmentedControl<GameProjectUtils::EClassLocation>::Slot(GameProjectUtils::EClassLocation::Public) .Text(LOCTEXT("Public", "Public")) .ToolTip(LOCTEXT("ClassLocation_Public", "A public class can be included and used inside other modules in addition to the module it resides in")) + SSegmentedControl<GameProjectUtils::EClassLocation>::Slot(GameProjectUtils::EClassLocation::Private) .Text(LOCTEXT("Private", "Private")) .ToolTip(LOCTEXT("ClassLocation_Private", "A private class can only be included and used within the module it resides in")) ] // Name label +SGridPanel::Slot(0, 1) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Text( LOCTEXT( "NameLabel", "Name" ) ) ] // Name edit box +SGridPanel::Slot(1, 1) .Padding(0.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(EditableTextHeight) .AddMetaData<FTutorialMetaData>(TEXT("ClassName")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(.7f) [ SAssignNew( ClassNameEditBox, SEditableTextBox) .Text( this, &SNewClassDialog::OnGetClassNameText ) .OnTextChanged( this, &SNewClassDialog::OnClassNameTextChanged ) .OnTextCommitted( this, &SNewClassDialog::OnClassNameTextCommitted ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(AvailableModulesCombo, SComboBox<TSharedPtr<FModuleContextInfo>>) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .ToolTipText( LOCTEXT("ModuleComboToolTip", "Choose the target module for your new class") ) .OptionsSource( &AvailableModules ) .InitiallySelectedItem( SelectedModuleInfo ) .OnSelectionChanged( this, &SNewClassDialog::SelectedModuleComboBoxSelectionChanged ) .OnGenerateWidget( this, &SNewClassDialog::MakeWidgetForSelectedModuleCombo ) [ SNew(STextBlock) .Text( this, &SNewClassDialog::GetSelectedModuleComboText ) ] ] ] ] // Path label +SGridPanel::Slot(0, 2) .VAlign(ClassDomain == EClassDomain::Blueprint ? VAlign_Top : VAlign_Center) .Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Text( LOCTEXT( "PathLabel", "Path" ) ) ] // Path edit box +SGridPanel::Slot(1, 2) .Padding(0.0f, 3.0f) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) // Blueprint Class asset path + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SBox) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SNewClassDialog::OnGetClassPathText) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ ContentBrowser.CreatePathPicker(BlueprintPathConfig) ] ] ] // Native C++ path + SVerticalBox::Slot() .Padding(0.0f) .AutoHeight() [ SNew(SBox) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .HeightOverride(EditableTextHeight) .AddMetaData<FTutorialMetaData>(TEXT("Path")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SEditableTextBox) .Text(this, &SNewClassDialog::OnGetClassPathText) .OnTextChanged(this, &SNewClassDialog::OnClassPathTextChanged) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 1.0f, 0.0f, 0.0f) [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNewClassDialog::HandleChooseFolderButtonClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] // Header output label +SGridPanel::Slot(0, 3) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .Text( LOCTEXT( "HeaderFileLabel", "Header File" ) ) ] // Header output text +SGridPanel::Slot(1, 3) .Padding(0.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .VAlign(VAlign_Center) .HeightOverride(EditableTextHeight) [ SNew(STextBlock) .Text(this, &SNewClassDialog::OnGetClassHeaderFileText) ] ] // Source output label +SGridPanel::Slot(0, 4) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .Text( LOCTEXT( "SourceFileLabel", "Source File" ) ) ] // Source output text +SGridPanel::Slot(1, 4) .Padding(0.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(ClassDomain == EClassDomain::Blueprint ? EVisibility::Collapsed : EVisibility::Visible) .VAlign(VAlign_Center) .HeightOverride(EditableTextHeight) [ SNew(STextBlock) .Text(this, &SNewClassDialog::OnGetClassSourceFileText) ] ] ] ] ] ] ] ] ]
771 Если ( InArgs._Class == NULL && ParentClassItemsSource.Num() > 0 )
773   Вызывает ParentClassListView->SetSelection(ParentClassItemsSource[0], ESelectInfo::Direct)
776 Объявляет — TSharedPtr<SWindow> ParentWindow = InArgs._ParentWindow;
777 Если (ParentWindow.IsValid())
779   Вызывает ParentWindow.Get()->SetWidgetToFocusOnActivate(ParentClassListView)
```

<a id="sym-1037396"></a>

## SNewClassDialog::GetWidgetToFocusOnActivate

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 785 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> SNewClassDialog::GetWidgetToFocusOnActivate()
```

Возвращает результат MainWizard->GetWidgetToFocusOnActivate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает MainWizard->GetWidgetToFocusOnActivate()
```

<a id="sym-1037397"></a>

## SNewClassDialog::Tick

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 790 · function

```
void SNewClassDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 790–799

```
795 Если ( !bPreventPeriodicValidityChecksUntilNextChange && (InCurrentTime > LastPeriodicValidityCheckTime + PeriodicValidityCheckFrequency) )
797   Вызывает UpdateInputValidity()
```

<a id="sym-1037398"></a>

## SNewClassDialog::MakeParentClassListViewWidget

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 801 · function

```
TSharedRef<ITableRow> SNewClassDialog::MakeParentClassListViewWidget(TSharedPtr<FParentClassItem> ParentClassItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 801–867

```
803 Если ( !ensure(ParentClassItem.IsValid()) )
805   Возвращает SNew( STableRow<TSharedPtr<FParentClassItem>>, OwnerTable )
808 Если ( !ParentClassItem->ParentClassInfo.IsSet() )
810   Возвращает SNew( STableRow<TSharedPtr<FParentClassItem>>, OwnerTable )
813 Объявляет — const FText ClassName = ParentClassItem->ParentClassInfo.GetClassName();
814 Объявляет — const FText ClassFullDescription = ParentClassItem->ParentClassInfo.GetClassDescription(/*bFullDescription*/true);
815 Объявляет — const FText ClassShortDescription = ParentClassItem->ParentClassInfo.GetClassDescription(/*bFullDescription*/false);
816 Объявляет — const UClass* Class = ParentClassItem->ParentClassInfo.BaseClass;
817 Объявляет — const FSlateBrush* const ClassBrush = FClassIconFinder::FindThumbnailForClass(Class);
819 Объявляет — const int32 ItemHeight = 64;
820 Возвращает SNew( STableRow<TSharedPtr<FParentClassItem>>, OwnerTable ) .Padding(4.0f) .Style(FAppStyle::Get(), "NewClassDialog.ParentClassListView.TableRow") .ToolTip(IDocumentation::Get()->CreateToolTip(ClassFullDescription, nullptr, FEditorClassUtils::GetDocumentationPage(Class), FEditorClassUtils::GetDocumentationExcerpt(Class))) [ SNew(SBox) .HeightOverride(static_cast<float>(ItemHeight)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(8.0f) [ SNew(SBox) .HeightOverride(ItemHeight / 2.0f) .WidthOverride(ItemHeight / 2.0f) [ SNew(SImage) .Image(ClassBrush) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(ClassName) ] +SVerticalBox::Slot() [ SNew(STextBlock) .Text(ClassShortDescription) .AutoWrapText(true) ] ] ] ]
```

<a id="sym-1037399"></a>

## SNewClassDialog::GetSelectedParentClassName

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 869 · function

```
FText SNewClassDialog::GetSelectedParentClassName() const
```

AST · строки 869–872

```
871 Возвращает ParentClassInfo.IsSet() ? ParentClassInfo.GetClassName() : FText::GetEmpty()
```

<a id="sym-1037400"></a>

## GetClassHeaderPath

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 874 · function

```
FString GetClassHeaderPath(const UClass * Class)
```

AST · строки 874–885

```
876 Если (Class)
878   Объявляет — FString ClassHeaderPath;
879   Если (FSourceCodeNavigation::FindClassHeaderPath(Class, ClassHeaderPath) && IFileManager::Get().FileSize(*ClassHeaderPath) != INDEX_NONE)
881     Возвращает ClassHeaderPath
884 Возвращает FString()
```

<a id="sym-1037401"></a>

## SNewClassDialog::GetSourceHyperlinkVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 887 · function

```
EVisibility SNewClassDialog::GetSourceHyperlinkVisibility() const
```

AST · строки 887–895

```
889 Если (ClassDomain == EClassDomain::Blueprint)
891   Возвращает EVisibility::Collapsed
894 Возвращает (ParentClassInfo.GetBaseClassHeaderFilename().Len() > 0 ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1037402"></a>

## SNewClassDialog::GetSelectedParentClassFilename

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 897 · function

```
FText SNewClassDialog::GetSelectedParentClassFilename() const
```

AST · строки 897–905

```
899 Объявляет — const FString ClassHeaderPath = ParentClassInfo.GetBaseClassHeaderFilename();
900 Если (ClassHeaderPath.Len() > 0)
902   Возвращает FText::FromString(FPaths::GetCleanFilename(*ClassHeaderPath))
904 Возвращает FText::GetEmpty()
```

<a id="sym-1037403"></a>

## SNewClassDialog::GetDocLinkVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 907 · function

```
EVisibility SNewClassDialog::GetDocLinkVisibility() const
```

AST · строки 907–910

```
909 Возвращает (ParentClassInfo.BaseClass == nullptr || FEditorClassUtils::GetDocumentationLink(ParentClassInfo.BaseClass).IsEmpty() ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-1037404"></a>

## SNewClassDialog::GetSelectedParentDocLink

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 912 · function

```
FString SNewClassDialog::GetSelectedParentDocLink() const
```

Возвращает результат FEditorClassUtils::GetDocumentationLink с аргументами ParentClassInfo.BaseClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает FEditorClassUtils::GetDocumentationLink(ParentClassInfo.BaseClass)
```

<a id="sym-1037405"></a>

## SNewClassDialog::OnEditCodeClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 917 · function

```
void SNewClassDialog::OnEditCodeClicked()
```

AST · строки 917–925

```
919 Объявляет — const FString ClassHeaderPath = ParentClassInfo.GetBaseClassHeaderFilename();
920 Если (ClassHeaderPath.Len() > 0)
922   Объявляет — const FString AbsoluteHeaderPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ClassHeaderPath);
923   Вызывает FSourceCodeNavigation::OpenSourceFileAsync(AbsoluteHeaderPath)
```

<a id="sym-1037406"></a>

## SNewClassDialog::OnParentClassItemDoubleClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 928 · function

```
void SNewClassDialog::OnParentClassItemDoubleClicked(TSharedPtr<FParentClassItem> TemplateItem)
```

AST · строки 928–936

```
931 Объявляет — const int32 NamePageIdx = 1;
932 Если ( MainWizard->CanShowPage(NamePageIdx) )
934   Вызывает MainWizard->ShowPage(NamePageIdx)
```

<a id="sym-1037407"></a>

## SNewClassDialog::OnClassSelected

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 938 · function

```
void SNewClassDialog::OnClassSelected(TSharedPtr<FParentClassItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 938–949

```
940 Если ( Item.IsValid() )
942   Вызывает ClassViewer->ClearSelection()
943   Записывает в ParentClassInfo значение Item->ParentClassInfo
945 Иначе
947   Записывает в ParentClassInfo значение FNewClassInfo()
```

<a id="sym-1037408"></a>

## SNewClassDialog::OnAdvancedClassSelected

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 951 · function

```
void SNewClassDialog::OnAdvancedClassSelected(UClass * Class)
```

AST · строки 951–955

```
953 Вызывает ParentClassListView->ClearSelection()
954 Записывает в ParentClassInfo значение FNewClassInfo(Class)
```

<a id="sym-1037409"></a>

## SNewClassDialog::IsFullClassTreeShown

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 957 · function

```
bool SNewClassDialog::IsFullClassTreeShown() const
```

AST · строки 957–960

```
959 Возвращает bShowFullClassTree
```

<a id="sym-1037410"></a>

## SNewClassDialog::OnFullClassTreeChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 962 · function

```
void SNewClassDialog::OnFullClassTreeChanged(bool bInShowFullClassTree)
```

Выполняет присваивание bShowFullClassTree из bInShowFullClassTree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 962–965

```
964 Записывает в bShowFullClassTree значение bInShowFullClassTree
```

<a id="sym-1037411"></a>

## SNewClassDialog::GetBasicParentClassVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 967 · function

```
EVisibility SNewClassDialog::GetBasicParentClassVisibility() const
```

Выбирает возвращаемое выражение по условию bShowFullClassTree. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 967–970

```
969 Возвращает bShowFullClassTree ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1037412"></a>

## SNewClassDialog::GetAdvancedParentClassVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 972 · function

```
EVisibility SNewClassDialog::GetAdvancedParentClassVisibility() const
```

Выбирает возвращаемое выражение по условию bShowFullClassTree. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 972–975

```
974 Возвращает bShowFullClassTree ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037413"></a>

## SNewClassDialog::GetNameErrorLabelVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 977 · function

```
EVisibility SNewClassDialog::GetNameErrorLabelVisibility() const
```

AST · строки 977–980

```
979 Возвращает GetNameErrorLabelText().IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1037414"></a>

## SNewClassDialog::GetNameErrorLabelText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 982 · function

```
FText SNewClassDialog::GetNameErrorLabelText() const
```

AST · строки 982–990

```
984 Если ( !bLastInputValidityCheckSuccessful )
986   Возвращает LastInputValidityErrorText
989 Возвращает FText::GetEmpty()
```

<a id="sym-1037415"></a>

## SNewClassDialog::GetGlobalErrorLabelVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 992 · function

```
EVisibility SNewClassDialog::GetGlobalErrorLabelVisibility() const
```

AST · строки 992–995

```
994 Возвращает GetGlobalErrorLabelText().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1037416"></a>

## SNewClassDialog::GetGlobalErrorLabelText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 997 · function

```
FText SNewClassDialog::GetGlobalErrorLabelText() const
```

AST · строки 997–1010

```
999 Если ( ClassDomain == EClassDomain::Native && !FSourceCodeNavigation::IsCompilerAvailable() )
1001   Ветка препроцессора — #if PLATFORM_LINUX
1002     Возвращает FText::Format(LOCTEXT("NoCompilerFoundNewClassLinux", "Your IDE {0} is missing or incorrectly configured, please consider using {1}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE(), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())
1004     Ветка препроцессора — #else
1005       Возвращает FText::Format(LOCTEXT("NoCompilerFoundNewClass", "No compiler was found. In order to use C++ code, you must first install {0}."), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())
1009 Возвращает FText::GetEmpty()
```

<a id="sym-1037417"></a>

## SNewClassDialog::OnNamePageEntered

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1012 · function

```
void SNewClassDialog::OnNamePageEntered()
```

AST · строки 1012–1031

```
1015 Объявляет — const FString ParentClassName = ParentClassInfo.GetClassNameCPP();
1016 Объявляет — const FString PotentialNewClassName = FString::Printf(TEXT("%s%s"), DefaultClassPrefix.IsEmpty() ? TEXT("My") : *DefaultClassPrefix, DefaultClassName.IsEmpty() ? (ParentClassName.IsEmpty() ? TEXT("Class") : *ParentClassName) : *DefaultClassName);
1021 Если (LastAutoGeneratedClassName.IsEmpty() || NewClassName == LastAutoGeneratedClassName)
1023   Записывает в NewClassName значение PotentialNewClassName
1024   Записывает в LastAutoGeneratedClassName значение PotentialNewClassName
1027 Вызывает UpdateInputValidity()
1030 Вызывает FSlateApplication::Get().SetKeyboardFocus(ClassNameEditBox, EFocusCause::SetDirectly)
```

<a id="sym-1037418"></a>

## SNewClassDialog::GetNameClassTitle

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1033 · function

```
FText SNewClassDialog::GetNameClassTitle() const
```

AST · строки 1033–1044

```
1035 Объявляет — static const FString NoneString = TEXT("None");
1037 Объявляет — const FText ParentClassName = GetSelectedParentClassName();
1038 Если (!ParentClassName.IsEmpty() && ParentClassName.ToString() != NoneString)
1040   Возвращает FText::Format( LOCTEXT( "NameClassTitle", "Name Your New {0}" ), ParentClassName )
1043 Возвращает LOCTEXT( "NameClassGenericTitle", "Name Your New Class" )
```

<a id="sym-1037419"></a>

## SNewClassDialog::OnGetClassNameText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1046 · function

```
FText SNewClassDialog::OnGetClassNameText() const
```

Возвращает результат FText::FromString с аргументами NewClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает FText::FromString(NewClassName)
```

<a id="sym-1037420"></a>

## SNewClassDialog::OnClassNameTextChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1051 · function

```
void SNewClassDialog::OnClassNameTextChanged(const FText & NewText)
```

AST · строки 1051–1055

```
1053 Записывает в NewClassName значение NewText.ToString()
1054 Вызывает UpdateInputValidity()
```

<a id="sym-1037421"></a>

## SNewClassDialog::OnClassNameTextCommitted

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1057 · function

```
void SNewClassDialog::OnClassNameTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 1057–1066

```
1059 Если (CommitType == ETextCommit::OnEnter)
1061   Если (CanFinish())
1063     Вызывает FinishClicked()
```

<a id="sym-1037422"></a>

## SNewClassDialog::OnGetClassPathText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1068 · function

```
FText SNewClassDialog::OnGetClassPathText() const
```

Возвращает результат FText::FromString с аргументами NewClassPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1071

```
1070 Возвращает FText::FromString(NewClassPath)
```

<a id="sym-1037423"></a>

## SNewClassDialog::OnClassPathTextChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1073 · function

```
void SNewClassDialog::OnClassPathTextChanged(const FText & NewText)
```

AST · строки 1073–1089

```
1075 Записывает в NewClassPath значение NewText.ToString()
1078 Перебор — for(const auto& AvailableModule : AvailableModules)
1080   Если (NewClassPath.StartsWith(AvailableModule->ModuleSourcePath))
1082     Записывает в SelectedModuleInfo значение AvailableModule
1083     Вызывает AvailableModulesCombo->SetSelectedItem(SelectedModuleInfo)
1084     Выходит из ближайшего цикла или switch — break;
1088 Вызывает UpdateInputValidity()
```

<a id="sym-1037424"></a>

## SNewClassDialog::OnBlueprintPathSelected

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1091 · function

```
void SNewClassDialog::OnBlueprintPathSelected(const FString & NewPath)
```

AST · строки 1091–1096

```
1093 Записывает в IsBlueprintPathSelected значение true
1094 Записывает в NewClassPath значение NewPath
1095 Вызывает UpdateInputValidity()
```

<a id="sym-1037425"></a>

## SNewClassDialog::OnGetClassHeaderFileText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1098 · function

```
FText SNewClassDialog::OnGetClassHeaderFileText() const
```

Возвращает результат FText::FromString с аргументами CalculatedClassHeaderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1101

```
1100 Возвращает FText::FromString(CalculatedClassHeaderName)
```

<a id="sym-1037426"></a>

## SNewClassDialog::OnGetClassSourceFileText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1103 · function

```
FText SNewClassDialog::OnGetClassSourceFileText() const
```

Возвращает результат FText::FromString с аргументами CalculatedClassSourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1103–1106

```
1105 Возвращает FText::FromString(CalculatedClassSourceName)
```

<a id="sym-1037427"></a>

## SNewClassDialog::CancelClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1108 · function

```
void SNewClassDialog::CancelClicked()
```

Передаёт управление CloseContainingWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1108–1111

```
1110 Вызывает CloseContainingWindow()
```

<a id="sym-1037428"></a>

## SNewClassDialog::CanFinish

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1113 · function

```
bool SNewClassDialog::CanFinish() const
```

AST · строки 1113–1116

```
1115 Возвращает bLastInputValidityCheckSuccessful && ParentClassInfo.IsSet() && (ClassDomain == EClassDomain::Blueprint || FSourceCodeNavigation::IsCompilerAvailable()) && (ClassDomain != EClassDomain::Blueprint || IsBlueprintPathSelected)
```

<a id="sym-1037429"></a>

## SNewClassDialog::FinishClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1118 · function

```
void SNewClassDialog::FinishClicked()
```

AST · строки 1118–1293

```
1120 Вызывает check(CanFinish())
1122 Если (ClassDomain == EClassDomain::Blueprint)
1124   Объявляет — FString PackagePath = NewClassPath / NewClassName;
1126   Если (!ParentClassInfo.BaseClass)
1129     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AddCodeFailed_Blueprint_NoBase", "No parent class has been specified. Failed to generate new {0} class."), FText::FromString(NewClassName)))
1131   Иначе
1131     Если (FindObject<UBlueprint>(nullptr, *PackagePath))
1134       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AddCodeFailed_Blueprint_AlreadyExists", "The chosen class name ({0}) already exists, please try again with a different name."), FText::FromString(NewClassName)))
1136     Иначе
1136       Если (!NewClassPath.IsEmpty() && !NewClassName.IsEmpty())
1138         Объявляет — UPackage* Package = CreatePackage( *PackagePath);
1139         Если (Package)
1142           Объявляет — UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(const_cast<UClass*>(ParentClassInfo.BaseClass), Package, FName(*NewClassName), BPTYPE_Normal);
1143           Если (NewBP)
1146             Вызывает Package->SetAssetAccessSpecifier(IAssetTools::Get().ShouldCreateAssetsAsExternallyReferenceableForPath(PackagePath) ? EAssetAccessSpecifier::Public : EAssetAccessSpecifier::Private)
1149             Вызывает FAssetRegistryModule::AssetCreated(NewBP)
1152             Вызывает Package->MarkPackageDirty()
1154             Вызывает OnAddedToProject.ExecuteIfBound( NewClassName, PackagePath, FString() )
1156             Если (bSyncContentBrowserToNewClass)
1159               Вызывает GEditor->SyncBrowserToObject(NewBP)
1163             Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP)
1166             Вызывает CloseContainingWindow()
1168             Завершает вызов без значения
1175   Объявляет — const FText Message = FText::Format( LOCTEXT("AddCodeFailed_Blueprint", "Failed to create package for class {0}. Please try again with a different name."), FText::FromString(NewClassName) );
1176   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
1178 Иначе
1181   Объявляет — FString HeaderFilePath;
1182   Объявляет — FString CppFilePath;
1185   Записывает в LastSelectedModuleName значение SelectedModuleInfo->ModuleName
1187   Объявляет — GameProjectUtils::EReloadStatus ReloadStatus;
1188   Объявляет — FText FailReason;
1189   Объявляет — const TSet<FString>& DisallowedHeaderNames = FSourceCodeNavigation::GetSourceFileDatabase().GetDisallowedHeaderNames();
1190   Объявляет — const GameProjectUtils::EAddCodeToProjectResult AddCodeResult = GameProjectUtils::AddCodeToProject(NewClassName, NewClassPath, *SelectedModuleInfo, ParentClassInfo, DisallowedHeaderNames, HeaderFilePath, CppFilePath, FailReason, ReloadStatus);
1191   Если (AddCodeResult == GameProjectUtils::EAddCodeToProjectResult::Succeeded)
1193     Вызывает OnAddedToProject.ExecuteIfBound( NewClassName, NewClassPath, SelectedModuleInfo->ModuleName )
1196     Вызывает IProjectManager::Get().LoadProjectFile(FPaths::GetProjectFilePath())
1199     Записывает в bPreventPeriodicValidityChecksUntilNextChange значение true
1202     Объявляет — bool bWasReloaded = ReloadStatus == GameProjectUtils::EReloadStatus::Reloaded;
1204     Если ( bWasReloaded )
1206       Объявляет — FNotificationInfo Notification( FText::Format( LOCTEXT("AddedClassSuccessNotification", "Added new class {0}"), FText::FromString(NewClassName) ) );
1207       Вызывает FSlateNotificationManager::Get().AddNotification( Notification )
1210     Если ( HeaderFilePath.IsEmpty() || CppFilePath.IsEmpty() || !FSlateApplication::Get().SupportsSourceAccess() )
1212       Если ( !bWasReloaded )
1215         Объявляет — const FText Message = FText::Format( LOCTEXT("AddCodeSuccessWithHotReload", "Successfully added class '{0}', however you must recompile the '{1}' module before it will appear in the Content Browser.") , FText::FromString(NewClassName), FText::FromString(SelectedModuleInfo->ModuleName) );
1218         Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
1220       Иначе
1225     Иначе
1227       Объявляет — bool bEditSourceFilesNow = false;
1228       Если ( bWasReloaded )
1231         Записывает в bEditSourceFilesNow значение true
1233       Иначе
1236         Объявляет — const FText Message = FText::Format( LOCTEXT("AddCodeSuccessWithHotReloadAndSync", "Successfully added class '{0}', however you must recompile the '{1}' module before it will appear in the Content Browser.\n\nWould you like to edit the code now?") , FText::FromString(NewClassName), FText::FromString(SelectedModuleInfo->ModuleName) );
1239         Записывает в bEditSourceFilesNow значение ( FMessageDialog::Open( EAppMsgType::YesNo, Message ) == EAppReturnType::Yes )
1242       Если ( bEditSourceFilesNow )
1244         Объявляет — TArray<FString> SourceFiles;
1245         Вызывает SourceFiles.Add(IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*HeaderFilePath))
1246         Вызывает SourceFiles.Add(IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*CppFilePath))
1248         Вызывает FSourceCodeNavigation::OpenSourceFilesAsync(SourceFiles)
1253     Объявляет — UPackage* const ClassPackage = FindPackage(nullptr, *(FString("/Script/") + SelectedModuleInfo->ModuleName));
1254     Если ( ClassPackage )
1256       Объявляет — UClass* const NewClass = static_cast<UClass*>(FindObjectWithOuter(ClassPackage, UClass::StaticClass(), *NewClassName));
1257       Если ( NewClass )
1259         Вызывает GEditor->SyncBrowserToObject(NewClass)
1264     Вызывает CloseContainingWindow()
1266   Иначе
1266     Если (AddCodeResult == GameProjectUtils::EAddCodeToProjectResult::FailedToHotReload)
1268       Вызывает OnAddedToProject.ExecuteIfBound( NewClassName, NewClassPath, SelectedModuleInfo->ModuleName )
1271       Записывает в bPreventPeriodicValidityChecksUntilNextChange значение true
1274       Объявляет — const FText Message = FText::Format( LOCTEXT("AddCodeFailed_HotReloadFailed", "Successfully added class '{0}', however you must recompile the '{1}' module before it will appear in the Content Browser. {2}\n\nWould you like to open the Output Log to see more details?") , FText::FromString(NewClassName), FText::FromString(SelectedModuleInfo->ModuleName), FailReason );
1277       Если ( FMessageDialog::Open(EAppMsgType::YesNo, Message) == EAppReturnType::Yes )
1279         Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
1283       Вызывает CloseContainingWindow()
1285     Иначе
1289       Объявляет — const FText Message = FText::Format( LOCTEXT("AddCodeFailed_AddCodeFailed", "Failed to add class '{0}'. {1}"), FText::FromString(NewClassName), FailReason );
1290       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
```

<a id="sym-1037430"></a>

## SNewClassDialog::HandleChooseFolderButtonClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1295 · function

```
FReply SNewClassDialog::HandleChooseFolderButtonClicked()
```

AST · строки 1295–1337

```
1297 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1298 Если ( DesktopPlatform )
1300   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1301   Объявляет — void* ParentWindowWindowHandle = (ParentWindow.IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
1303   Объявляет — FString FolderName;
1304   Объявляет — const FString Title = LOCTEXT("NewClassBrowseTitle", "Choose a source location").ToString();
1305   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( ParentWindowWindowHandle, Title, NewClassPath, FolderName );
1312   Если ( bFolderSelected )
1314     Если ( !FolderName.EndsWith(TEXT("/")) )
1316       Обновляет FolderName операцией += с TEXT("/")
1319     Записывает в NewClassPath значение FolderName
1322     Перебор — for(const auto& AvailableModule : AvailableModules)
1324       Если (NewClassPath.StartsWith(AvailableModule->ModuleSourcePath))
1326         Записывает в SelectedModuleInfo значение AvailableModule
1327         Вызывает AvailableModulesCombo->SetSelectedItem(SelectedModuleInfo)
1328         Выходит из ближайшего цикла или switch — break;
1332     Вызывает UpdateInputValidity()
1336 Возвращает FReply::Handled()
```

<a id="sym-1037431"></a>

## SNewClassDialog::GetSelectedModuleComboText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1339 · function

```
FText SNewClassDialog::GetSelectedModuleComboText() const
```

AST · строки 1339–1345

```
1341 Объявляет — FFormatNamedArguments Args;
1342 Вызывает Args.Add(TEXT("ModuleName"), FText::FromString(SelectedModuleInfo->ModuleName))
1343 Вызывает Args.Add(TEXT("ModuleType"), FText::FromString(EHostType::ToString(SelectedModuleInfo->ModuleType)))
1344 Возвращает FText::Format(LOCTEXT("ModuleComboEntry", "{ModuleName} ({ModuleType})"), Args)
```

<a id="sym-1037432"></a>

## SNewClassDialog::SelectedModuleComboBoxSelectionChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1347 · function

```
void SNewClassDialog::SelectedModuleComboBoxSelectionChanged(TSharedPtr<FModuleContextInfo> Value,ESelectInfo::Type SelectInfo)
```

AST · строки 1347–1362

```
1349 Объявляет — const FString& OldModulePath = SelectedModuleInfo->ModuleSourcePath;
1350 Объявляет — const FString& NewModulePath = Value->ModuleSourcePath;
1352 Записывает в SelectedModuleInfo значение Value
1355 Объявляет — const FString AbsoluteClassPath = FPaths::ConvertRelativePathToFull(NewClassPath) / "";
1356 Если (AbsoluteClassPath.StartsWith(OldModulePath))
1358   Записывает в NewClassPath значение AbsoluteClassPath.Replace(*OldModulePath, *NewModulePath)
1361 Вызывает UpdateInputValidity()
```

<a id="sym-1037433"></a>

## SNewClassDialog::MakeWidgetForSelectedModuleCombo

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1364 · function

```
TSharedRef<SWidget> SNewClassDialog::MakeWidgetForSelectedModuleCombo(TSharedPtr<FModuleContextInfo> Value)
```

AST · строки 1364–1371

```
1366 Объявляет — FFormatNamedArguments Args;
1367 Вызывает Args.Add(TEXT("ModuleName"), FText::FromString(Value->ModuleName))
1368 Вызывает Args.Add(TEXT("ModuleType"), FText::FromString(EHostType::ToString(Value->ModuleType)))
1369 Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("ModuleComboEntry", "{ModuleName} ({ModuleType})"), Args))
```

<a id="sym-1037434"></a>

## SNewClassDialog::OnConfirmHotkeyPressed

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1373 · function

```
void SNewClassDialog::OnConfirmHotkeyPressed()
```

AST · строки 1373–1386

```
1376 Объявляет — constexpr int32 NamePageIdx = 1;
1377 Если (MainWizard->CanShowPage(NamePageIdx))
1379   Вызывает MainWizard->ShowPage(NamePageIdx)
1382 Иначе
1382   Если (CanFinish())
1384     Вызывает FinishClicked()
```

<a id="sym-1037435"></a>

## SNewClassDialog::GetClassLocationTextColor

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1388 · function

```
FSlateColor SNewClassDialog::GetClassLocationTextColor(GameProjectUtils::EClassLocation InLocation) const
```

AST · строки 1388–1391

```
1390 Возвращает (ClassLocation == InLocation) ? FSlateColor(FLinearColor(0, 0, 0)) : FSlateColor(FLinearColor(0.72f, 0.72f, 0.72f, 1.f))
```

<a id="sym-1037436"></a>

## SNewClassDialog::IsClassLocationActive

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1393 · function

```
GameProjectUtils::EClassLocation SNewClassDialog::IsClassLocationActive() const
```

AST · строки 1393–1396

```
1395 Возвращает ClassLocation
```

<a id="sym-1037437"></a>

## SNewClassDialog::OnClassLocationChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1398 · function

```
void SNewClassDialog::OnClassLocationChanged(GameProjectUtils::EClassLocation InLocation)
```

AST · строки 1398–1448

```
1400 Объявляет — const FString AbsoluteClassPath = FPaths::ConvertRelativePathToFull(NewClassPath) / "";
1402 Объявляет — GameProjectUtils::EClassLocation TmpClassLocation = GameProjectUtils::EClassLocation::UserDefined;
1403 Вызывает GameProjectUtils::GetClassLocation(AbsoluteClassPath, *SelectedModuleInfo, TmpClassLocation)
1405 Объявляет — const FString RootPath = SelectedModuleInfo->ModuleSourcePath;
1406 Объявляет — const FString PublicPath = RootPath / "Public" / "";
1407 Объявляет — const FString PrivatePath = RootPath / "Private" / "";
1410 Выбор ветви — switch (InLocation)
1412   Ветка GameProjectUtils::EClassLocation::Public
1413     Если (AbsoluteClassPath.StartsWith(PrivatePath))
1415       Записывает в NewClassPath значение AbsoluteClassPath.Replace(*PrivatePath, *PublicPath)
1417     Иначе
1417       Если (AbsoluteClassPath.StartsWith(RootPath))
1419         Записывает в NewClassPath значение AbsoluteClassPath.Replace(*RootPath, *PublicPath)
1421       Иначе
1423         Записывает в NewClassPath значение PublicPath
1425     Выходит из ближайшего цикла или switch — break;
1427   Ветка GameProjectUtils::EClassLocation::Private
1428     Если (AbsoluteClassPath.StartsWith(PublicPath))
1430       Записывает в NewClassPath значение AbsoluteClassPath.Replace(*PublicPath, *PrivatePath)
1432     Иначе
1432       Если (AbsoluteClassPath.StartsWith(RootPath))
1434         Записывает в NewClassPath значение AbsoluteClassPath.Replace(*RootPath, *PrivatePath)
1436       Иначе
1438         Записывает в NewClassPath значение PrivatePath
1440     Выходит из ближайшего цикла или switch — break;
1442   Ветка default
1443     Выходит из ближайшего цикла или switch — break;
1447 Вызывает UpdateInputValidity()
```

<a id="sym-1037438"></a>

## SNewClassDialog::UpdateInputValidity

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1450 · function

```
void SNewClassDialog::UpdateInputValidity()
```

AST · строки 1450–1519

```
1452 Записывает в bLastInputValidityCheckSuccessful значение true
1454 Если (ClassDomain == EClassDomain::Blueprint)
1456   Записывает в bLastInputValidityCheckSuccessful значение GameProjectUtils::IsValidClassNameForCreation(NewClassName, LastInputValidityErrorText)
1457   Записывает в ClassLocation значение GameProjectUtils::EClassLocation::UserDefined
1458   Если (bLastInputValidityCheckSuccessful)
1460     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
1461     Объявляет — const FSoftObjectPath ObjectPath(NewClassPath / NewClassName + "." + NewClassName);
1462     Если (AssetRegistry.GetAssetByObjectPath(ObjectPath).IsValid())
1464       Записывает в bLastInputValidityCheckSuccessful значение false
1465       Записывает в LastInputValidityErrorText значение FText::Format(LOCTEXT("AssetAlreadyExists", "An asset called {0} already exists in {1}."), FText::FromString(NewClassName), FText::FromString(NewClassPath))
1469 Иначе
1472   Записывает в bLastInputValidityCheckSuccessful значение GameProjectUtils::CalculateSourcePaths(NewClassPath, *SelectedModuleInfo, CalculatedClassHeaderName, CalculatedClassSourceName, &LastInputValidityErrorText)
1473   Обновляет CalculatedClassHeaderName операцией /= с ParentClassInfo.GetHeaderFilename(NewClassName)
1474   Обновляет CalculatedClassSourceName операцией /= с ParentClassInfo.GetSourceFilename(NewClassName)
1477   Если (bLastInputValidityCheckSuccessful)
1479     Вызывает GameProjectUtils::GetClassLocation(NewClassPath, *SelectedModuleInfo, ClassLocation)
1482     Если (ClassLocation != GameProjectUtils::EClassLocation::Public && ClassLocation != GameProjectUtils::EClassLocation::Private)
1484       Записывает в ClassLocation значение GameProjectUtils::EClassLocation::UserDefined
1487   Иначе
1489     Записывает в ClassLocation значение GameProjectUtils::EClassLocation::UserDefined
1493   Если ( bLastInputValidityCheckSuccessful )
1495     Объявляет — const TSet<FString>& DisallowedHeaderNames = FSourceCodeNavigation::GetSourceFileDatabase().GetDisallowedHeaderNames();
1496     Записывает в bLastInputValidityCheckSuccessful значение GameProjectUtils::IsValidClassNameForCreation(NewClassName, *SelectedModuleInfo, DisallowedHeaderNames, LastInputValidityErrorText)
1501   Если ( bLastInputValidityCheckSuccessful && ParentClassInfo.BaseClass )
1503     Записывает в bLastInputValidityCheckSuccessful значение GameProjectUtils::IsValidBaseClassForCreation(ParentClassInfo.BaseClass, *SelectedModuleInfo)
1504     Если ( !bLastInputValidityCheckSuccessful )
1506       Записывает в LastInputValidityErrorText значение FText::Format( LOCTEXT("NewClassError_InvalidBaseClassForModule", "{0} cannot be used as a base class in the {1} module. Please make sure that {0} is API exported."), FText::FromString(ParentClassInfo.BaseClass->GetName()), FText::FromString(SelectedModuleInfo->ModuleName) )
1515 Записывает в LastPeriodicValidityCheckTime значение FSlateApplication::Get().GetCurrentTime()
1518 Записывает в bPreventPeriodicValidityChecksUntilNextChange значение false
```

<a id="sym-1037439"></a>

## SNewClassDialog::GetSelectedParentClassInfo

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1521 · function

```
const FNewClassInfo & SNewClassDialog::GetSelectedParentClassInfo() const
```

Границы Ctags · строки 1521–1524

```
1523 Возвращает ParentClassInfo
```

<a id="sym-1037440"></a>

## SNewClassDialog::SetupParentClassItems

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1526 · function

```
void SNewClassDialog::SetupParentClassItems(const TArray<FNewClassInfo> & UserSpecifiedFeaturedClasses)
```

AST · строки 1526–1542

```
1528 Объявляет — TArray<FNewClassInfo> DefaultFeaturedClasses;
1529 Объявляет — const TArray<FNewClassInfo>* ArrayToUse = &UserSpecifiedFeaturedClasses;
1532 Если (ArrayToUse->Num() == 0)
1534   Записывает в DefaultFeaturedClasses значение ClassDomain == EClassDomain::Native ? FFeaturedClasses::AllNativeClasses() : FFeaturedClasses::ActorClasses()
1535   Записывает в ArrayToUse значение &DefaultFeaturedClasses
1538 Перебор — for (const auto& Featured : *ArrayToUse)
1540   Вызывает ParentClassItemsSource.Add( MakeShareable( new FParentClassItem(Featured) ) )
```

<a id="sym-1037441"></a>

## SNewClassDialog::CloseContainingWindow

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.cpp, строка 1544 · function

```
void SNewClassDialog::CloseContainingWindow()
```

AST · строки 1544–1552

```
1546 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1548 Если ( ContainingWindow.IsValid() )
1550   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-1037442"></a>

## SNewClassDialog::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 51 · function

```
SNewClassDialog::SLATE_BEGIN_ARGS(SNewClassDialog)
```

AST · строки 51–55

```
52 Инициализирует — : _ClassDomain(EClassDomain::Native) , _Class(NULL) , _SyncContentBrowserToNewClass(true)
55 Пустое тело функции.
```

<a id="sym-1037443"></a>

## SNewClassDialog::SLATE_ARGUMENT

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 58 · prototype

```
SNewClassDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the parent window
```

<a id="sym-1037444"></a>

## SNewClassDialog::GetWidgetToFocusOnActivate

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 94 · prototype

```
TSharedPtr<SWidget> SNewClassDialog::GetWidgetToFocusOnActivate()
```

Комментарий исходника

```
Get the widget to focus on activation
```

<a id="sym-1037445"></a>

## SNewClassDialog::Tick

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 96 · prototype

```
void SNewClassDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037397)

<a id="sym-1037446"></a>

## SNewClassDialog::CancelClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 99 · prototype

```
void SNewClassDialog::CancelClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037427)

Комментарий исходника

```
Handler for when cancel is clicked
```

<a id="sym-1037447"></a>

## SNewClassDialog::OnConfirmHotkeyPressed

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 102 · prototype

```
void SNewClassDialog::OnConfirmHotkeyPressed()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037434)

Комментарий исходника

```
Handler for when the Confirm hotkey is pressed
```

<a id="sym-1037448"></a>

## SNewClassDialog::MakeParentClassListViewWidget

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 107 · prototype

```
TSharedRef<ITableRow> SNewClassDialog::MakeParentClassListViewWidget(TSharedPtr<FParentClassItem> ParentClassItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037398)

Комментарий исходника

```
Creates a row in the parent class list
```

<a id="sym-1037449"></a>

## SNewClassDialog::GetSelectedParentClassName

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 110 · prototype

```
FText SNewClassDialog::GetSelectedParentClassName() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037399)

Комментарий исходника

```
Gets the currently selected parent class name
```

<a id="sym-1037450"></a>

## SNewClassDialog::GetSelectedParentClassFilename

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 113 · prototype

```
FText SNewClassDialog::GetSelectedParentClassFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037402)

Комментарий исходника

```
Gets the currently selected parent class's filename
```

<a id="sym-1037451"></a>

## SNewClassDialog::GetSourceHyperlinkVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 116 · prototype

```
EVisibility SNewClassDialog::GetSourceHyperlinkVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037401)

Комментарий исходника

```
Whether the hyper link to go to source should be visible
```

<a id="sym-1037452"></a>

## SNewClassDialog::GetSelectedParentDocLink

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 119 · prototype

```
FString SNewClassDialog::GetSelectedParentDocLink() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037404)

Комментарий исходника

```
Gets the currently select parent class's doc link
```

<a id="sym-1037453"></a>

## SNewClassDialog::GetDocLinkVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 122 · prototype

```
EVisibility SNewClassDialog::GetDocLinkVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037403)

Комментарий исходника

```
Whether the document link anchor should be visible
```

<a id="sym-1037454"></a>

## SNewClassDialog::OnEditCodeClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 125 · prototype

```
void SNewClassDialog::OnEditCodeClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037405)

Комментарий исходника

```
Handler for when the selected parent class's filename is clicked
```

<a id="sym-1037455"></a>

## SNewClassDialog::OnParentClassItemDoubleClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 128 · prototype

```
void SNewClassDialog::OnParentClassItemDoubleClicked(TSharedPtr<FParentClassItem> TemplateItem)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037406)

Комментарий исходника

```
Handler for when a parent class item is double clicked
```

<a id="sym-1037456"></a>

## SNewClassDialog::OnClassSelected

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 131 · prototype

```
void SNewClassDialog::OnClassSelected(TSharedPtr<FParentClassItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037407)

Комментарий исходника

```
Handler for when a class is selected in the parent class list
```

<a id="sym-1037457"></a>

## SNewClassDialog::OnAdvancedClassSelected

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 134 · prototype

```
void SNewClassDialog::OnAdvancedClassSelected(UClass * Class)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037408)

Комментарий исходника

```
Handler for when a class was picked in the full class tree
```

<a id="sym-1037458"></a>

## SNewClassDialog::IsFullClassTreeShown

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 137 · prototype

```
bool SNewClassDialog::IsFullClassTreeShown() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037409)

Комментарий исходника

```
Gets the boolean for the full class list
```

<a id="sym-1037459"></a>

## SNewClassDialog::OnFullClassTreeChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 140 · prototype

```
void SNewClassDialog::OnFullClassTreeChanged(bool bInShowFullClassTree)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037410)

Комментарий исходника

```
Sets the boolean for the full class list
```

<a id="sym-1037460"></a>

## SNewClassDialog::GetBasicParentClassVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 143 · prototype

```
EVisibility SNewClassDialog::GetBasicParentClassVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037411)

Комментарий исходника

```
Gets the visibility of the basic class list
```

<a id="sym-1037461"></a>

## SNewClassDialog::GetAdvancedParentClassVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 146 · prototype

```
EVisibility SNewClassDialog::GetAdvancedParentClassVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037412)

Комментарий исходника

```
Gets the visibility of the full class list
```

<a id="sym-1037462"></a>

## SNewClassDialog::GetNameErrorLabelVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 149 · prototype

```
EVisibility SNewClassDialog::GetNameErrorLabelVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037413)

Комментарий исходника

```
Gets the visibility of the name error label
```

<a id="sym-1037463"></a>

## SNewClassDialog::GetNameErrorLabelText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 152 · prototype

```
FText SNewClassDialog::GetNameErrorLabelText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037414)

Комментарий исходника

```
Gets the text to display in the name error label
```

<a id="sym-1037464"></a>

## SNewClassDialog::GetGlobalErrorLabelVisibility

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 155 · prototype

```
EVisibility SNewClassDialog::GetGlobalErrorLabelVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037415)

Комментарий исходника

```
Gets the visibility of the global error label
```

<a id="sym-1037465"></a>

## SNewClassDialog::GetGlobalErrorLabelText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 158 · prototype

```
FText SNewClassDialog::GetGlobalErrorLabelText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037416)

Комментарий исходника

```
Gets the text to display in the global error label
```

<a id="sym-1037466"></a>

## SNewClassDialog::OnNamePageEntered

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 161 · prototype

```
void SNewClassDialog::OnNamePageEntered()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037417)

Комментарий исходника

```
Handler for when the user enters the "name class" page
```

<a id="sym-1037467"></a>

## SNewClassDialog::GetNameClassTitle

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 164 · prototype

```
FText SNewClassDialog::GetNameClassTitle() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037418)

Комментарий исходника

```
Returns the title text for the "name class" page
```

<a id="sym-1037468"></a>

## SNewClassDialog::OnGetClassNameText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 167 · prototype

```
FText SNewClassDialog::OnGetClassNameText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037419)

Комментарий исходника

```
Returns the text in the class name edit box
```

<a id="sym-1037469"></a>

## SNewClassDialog::OnClassNameTextChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 170 · prototype

```
void SNewClassDialog::OnClassNameTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037420)

Комментарий исходника

```
Handler for when the text in the class name edit box has changed
```

<a id="sym-1037470"></a>

## SNewClassDialog::OnClassNameTextCommitted

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 173 · prototype

```
void SNewClassDialog::OnClassNameTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037421)

Комментарий исходника

```
Handler for when the text in the class name edit box is committed
```

<a id="sym-1037471"></a>

## SNewClassDialog::OnGetClassPathText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 176 · prototype

```
FText SNewClassDialog::OnGetClassPathText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037422)

Комментарий исходника

```
Returns the text in the class path edit box
```

<a id="sym-1037472"></a>

## SNewClassDialog::OnClassPathTextChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 179 · prototype

```
void SNewClassDialog::OnClassPathTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037423)

Комментарий исходника

```
Handler for when the text in the class path edit box has changed
```

<a id="sym-1037473"></a>

## SNewClassDialog::OnBlueprintPathSelected

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 182 · prototype

```
void SNewClassDialog::OnBlueprintPathSelected(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037424)

Комментарий исходника

```
Called when the user chooses a path for a blueprint
```

<a id="sym-1037474"></a>

## SNewClassDialog::OnGetClassHeaderFileText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 185 · prototype

```
FText SNewClassDialog::OnGetClassHeaderFileText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037425)

Комментарий исходника

```
Returns the text for the calculated header file name
```

<a id="sym-1037475"></a>

## SNewClassDialog::OnGetClassSourceFileText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 188 · prototype

```
FText SNewClassDialog::OnGetClassSourceFileText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037426)

Комментарий исходника

```
Returns the text for the calculated source file name
```

<a id="sym-1037476"></a>

## SNewClassDialog::CanFinish

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 191 · prototype

```
bool SNewClassDialog::CanFinish() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037428)

Комментарий исходника

```
Returns true if Finish is allowed
```

<a id="sym-1037477"></a>

## SNewClassDialog::FinishClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 194 · prototype

```
void SNewClassDialog::FinishClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037429)

Комментарий исходника

```
Handler for when finish is clicked
```

<a id="sym-1037478"></a>

## SNewClassDialog::HandleChooseFolderButtonClicked

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 197 · prototype

```
FReply SNewClassDialog::HandleChooseFolderButtonClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037430)

Комментарий исходника

```
Handler for when the "Choose Folder" button is clicked
```

<a id="sym-1037479"></a>

## SNewClassDialog::GetSelectedModuleComboText

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 200 · prototype

```
FText SNewClassDialog::GetSelectedModuleComboText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037431)

Комментарий исходника

```
Get the combo box text for the currently selected module
```

<a id="sym-1037480"></a>

## SNewClassDialog::SelectedModuleComboBoxSelectionChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 203 · prototype

```
void SNewClassDialog::SelectedModuleComboBoxSelectionChanged(TSharedPtr<FModuleContextInfo> Value,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037432)

Комментарий исходника

```
Called when the currently selected module is changed
```

<a id="sym-1037481"></a>

## SNewClassDialog::MakeWidgetForSelectedModuleCombo

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 206 · prototype

```
TSharedRef<SWidget> SNewClassDialog::MakeWidgetForSelectedModuleCombo(TSharedPtr<FModuleContextInfo> Value)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037433)

Комментарий исходника

```
Create the widget to use as the combo box entry for the given module info
```

<a id="sym-1037482"></a>

## SNewClassDialog::GetClassLocationTextColor

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 211 · prototype

```
FSlateColor SNewClassDialog::GetClassLocationTextColor(GameProjectUtils::EClassLocation InLocation) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037435)

Комментарий исходника

```
Get the text color to use for the given class location checkbox
```

<a id="sym-1037483"></a>

## SNewClassDialog::IsClassLocationActive

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 214 · prototype

```
GameProjectUtils::EClassLocation SNewClassDialog::IsClassLocationActive() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037436)

Комментарий исходника

```
Checks to see if the given class location is active based on the current value of NewClassPath
```

<a id="sym-1037484"></a>

## SNewClassDialog::OnClassLocationChanged

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 217 · prototype

```
void SNewClassDialog::OnClassLocationChanged(GameProjectUtils::EClassLocation InLocation)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037437)

Комментарий исходника

```
Update the value of NewClassPath so that it uses the given class location
```

<a id="sym-1037485"></a>

## SNewClassDialog::UpdateInputValidity

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 220 · prototype

```
void SNewClassDialog::UpdateInputValidity()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037438)

Комментарий исходника

```
Checks the current class name/path for validity and updates cached values accordingly
```

<a id="sym-1037486"></a>

## SNewClassDialog::GetSelectedParentClassInfo

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 223 · prototype

```
const FNewClassInfo & SNewClassDialog::GetSelectedParentClassInfo() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037439)

Комментарий исходника

```
Gets the currently selected parent class
```

<a id="sym-1037487"></a>

## SNewClassDialog::SetupParentClassItems

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 226 · prototype

```
void SNewClassDialog::SetupParentClassItems(const TArray<FNewClassInfo> & UserSpecifiedFeaturedClasses)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037440)

Комментарий исходника

```
Adds parent classes to the ParentClassListView source
```

<a id="sym-1037488"></a>

## SNewClassDialog::CloseContainingWindow

Source/Editor/GameProjectGeneration/Private/SNewClassDialog.h, строка 229 · prototype

```
void SNewClassDialog::CloseContainingWindow()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037441)

Комментарий исходника

```
Closes the window that contains this widget
```

<a id="sym-1037489"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 94 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProjectBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1037490"></a>

## FProjectItem::FProjectItem

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 121 · function

```
FProjectItem::FProjectItem(const FText & InName,const FText & InDescription,const FString & InEngineIdentifier,bool InUpToDate,const TSharedPtr<FSlateBrush> & InProjectThumbnail,const FString & InProjectFile,TArray<FName> InTargetPlatforms,bool InSupportsAllPlatforms)
```

AST · строки 121–148

```
122 Инициализирует — : Name(InName) , Description(InDescription) , Category() , EngineIdentifier(InEngineIdentifier) , ProjectFile(InProjectFile) , TargetPlatforms(InTargetPlatforms) , ProjectThumbnail(InProjectThumbnail) , bUpToDate(InUpToDate) , bSupportsAllPlatforms(InSupportsAllPlatforms)
132 Если (bUpToDate)
134   Записывает в ProjectVersion значение FEngineVersion::Current()
136 Иначе
136   Если (FDesktopPlatformModule::Get()->IsStockEngineRelease(EngineIdentifier))
138     Вызывает FDesktopPlatformModule::Get()->TryParseStockEngineVersion(EngineIdentifier, ProjectVersion)
142 Если (ProjectVersion.IsEmpty())
144   Объявляет — FString RootDir;
145   Вызывает FDesktopPlatformModule::Get()->GetEngineRootDirFromIdentifier(EngineIdentifier, RootDir)
146   Вызывает FDesktopPlatformModule::Get()->TryGetEngineVersion(RootDir, ProjectVersion)
```

<a id="sym-1037491"></a>

## FProjectItem::IsUpToDate

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 151 · function

```
bool FProjectItem::IsUpToDate() const
```

AST · строки 151–154

```
153 Возвращает bUpToDate
```

<a id="sym-1037492"></a>

## FProjectItem::GetEngineLabel

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 157 · function

```
FText FProjectItem::GetEngineLabel() const
```

AST · строки 157–175

```
159 Если (bUpToDate)
161   Возвращает LOCTEXT("CurrentEngineVersion", "Current")
163 Иначе
163   Если (FDesktopPlatformModule::Get()->IsStockEngineRelease(EngineIdentifier))
165     Возвращает FText::FromString(EngineIdentifier)
167   Иначе
167     Если (!ProjectVersion.IsEmpty())
169       Возвращает FText::FromString(ProjectVersion.ToString(EVersionComponent::Patch))
171     Иначе
173       Возвращает FText::FromString(TEXT("?"))
```

<a id="sym-1037493"></a>

## FProjectItem::CompareEngineVersion

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 177 · function

```
bool FProjectItem::CompareEngineVersion(const FProjectItem & Other) const
```

AST · строки 177–181

```
179 Объявляет — EVersionComponent Component;
180 Возвращает FEngineVersion::GetNewest(ProjectVersion, Other.ProjectVersion, &Component) == EVersionComparison::First ? true : false
```

<a id="sym-1037494"></a>

## SProjectTile::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 187 · function

```
SProjectTile::SLATE_BEGIN_ARGS(SProjectTile)
```

AST · строки 187–188

```
188 Пустое тело функции.
```

<a id="sym-1037495"></a>

## SProjectTile::Construct

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 192 · function

```
void SProjectTile::Construct(const FArguments & InArgs,TSharedPtr<FProjectItem> ProjectItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 192–348

```
194 Вызывает STableRow::Construct( STableRow::FArguments() .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) .Content() [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(102.0f) .HeightOverride(102.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0)) [ SNew(SImage) .Image(ProjectItem->ProjectThumbnail ? ProjectItem->ProjectThumbnail.Get() : FAppStyle::Get().GetBrush("UnrealDefaultThumbnailRounded")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) ] ] ] // Name + SVerticalBox::Slot() [ SNew(SBorder) .Padding(FMargin(ProjectBrowserDefs::ThumbnailPadding, 0)) .Padding(FMargin(3.0f, 3.0f)) .BorderImage_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected && bIsRowHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground"); return FAppStyle::Get().GetBrush(SelectedHover); } else if (bIsSelected) { static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground"); return FAppStyle::Get().GetBrush(Selected); } else if (bIsRowHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground"); return FAppStyle::Get().GetBrush(Hovered); } return FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground"); } ) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .WrapTextAt(ProjectBrowserDefs::ProjectTileWidth - 4.0f) .LineBreakPolicy(FBreakIterator::CreateCamelCaseBreakIterator()) .Text(ProjectItem->Name) .ColorAndOpacity_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected || bIsRowHovered) { return FStyleColors::White; } return FSlateColor::UseForeground(); } ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(ProjectItem->GetEngineLabel()) .Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .ColorAndOpacity_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected || bIsRowHovered) { return FStyleColors::White; } return FSlateColor::UseSubduedForeground(); } ) ] ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected && bIsRowHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder"); return FAppStyle::Get().GetBrush(SelectedHover); } else if (bIsSelected) { static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder"); return FAppStyle::Get().GetBrush(Selected); } else if (bIsRowHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder"); return FAppStyle::Get().GetBrush(Hovered); } return FStyleDefaults::GetNoBrush(); } ) ] ] ], OwnerTable)
```

<a id="sym-1037496"></a>

## SProjectTile::Construct::__anon72f1bb900102

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 239 · function

```
SProjectTile::Construct::__anon72f1bb900102()
```

Лямбда AST · строки 239–260

```
238 Захват лямбды — [this]
240 Объявляет — const bool bIsSelected = IsSelected();
241 Объявляет — const bool bIsRowHovered = IsHovered();
243 Если (bIsSelected && bIsRowHovered)
245   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground");
246   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
248 Иначе
248   Если (bIsSelected)
250     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground");
251     Возвращает FAppStyle::Get().GetBrush(Selected)
253   Иначе
253     Если (bIsRowHovered)
255       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground");
256       Возвращает FAppStyle::Get().GetBrush(Hovered)
259 Возвращает FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")
```

<a id="sym-1037497"></a>

## SProjectTile::Construct::__anon72f1bb900202

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 274 · function

```
SProjectTile::Construct::__anon72f1bb900202()
```

Лямбда AST · строки 274–284

```
273 Захват лямбды — [this]
275 Объявляет — const bool bIsSelected = IsSelected();
276 Объявляет — const bool bIsRowHovered = IsHovered();
278 Если (bIsSelected || bIsRowHovered)
280   Возвращает FStyleColors::White
283 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1037498"></a>

## SProjectTile::Construct::__anon72f1bb900302

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 298 · function

```
SProjectTile::Construct::__anon72f1bb900302()
```

Лямбда AST · строки 298–308

```
297 Захват лямбды — [this]
299 Объявляет — const bool bIsSelected = IsSelected();
300 Объявляет — const bool bIsRowHovered = IsHovered();
302 Если (bIsSelected || bIsRowHovered)
304   Возвращает FStyleColors::White
307 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-1037499"></a>

## SProjectTile::Construct::__anon72f1bb900402

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 321 · function

```
SProjectTile::Construct::__anon72f1bb900402()
```

Лямбда AST · строки 321–342

```
320 Захват лямбды — [this]
322 Объявляет — const bool bIsSelected = IsSelected();
323 Объявляет — const bool bIsRowHovered = IsHovered();
325 Если (bIsSelected && bIsRowHovered)
327   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
328   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
330 Иначе
330   Если (bIsSelected)
332     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
333     Возвращает FAppStyle::Get().GetBrush(Selected)
335   Иначе
335     Если (bIsRowHovered)
337       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
338       Возвращает FAppStyle::Get().GetBrush(Hovered)
341 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1037500"></a>

## ProjectItemToString

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 351 · function

```
void ProjectItemToString(const TSharedPtr<FProjectItem> InItem,TArray<FString> & OutFilterStrings)
```

AST · строки 351–354

```
353 Вызывает OutFilterStrings.Add(InItem->Name.ToString())
```

<a id="sym-1037501"></a>

## SProjectBrowser::SProjectBrowser

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 360 · function

```
SProjectBrowser::SProjectBrowser()
```

AST · строки 360–365

```
361 Инициализирует — : ProjectItemFilter( ProjectItemTextFilter::FItemToStringArray::CreateStatic( ProjectItemToString )) , bPreventSelectionChangeEvent(false)
363 Пустое тело функции.
```

<a id="sym-1037502"></a>

## SProjectBrowser::Construct

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 367 · function

```
void SProjectBrowser::Construct(const FArguments & InArgs)
```

AST · строки 367–494

```
369 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SProjectBrowser::Construct)
372 Записывает в ProjectsBox значение SNew(SVerticalBox)
375 Записывает в bIsEmbedded значение InArgs._IsEmbedded
376 Объявляет — const bool ShowHeaderBar = InArgs._ShowHeaderBar && !bIsEmbedded;
377 Объявляет — const bool AllowScrolling = InArgs._AllowScrolling && !bIsEmbedded;
379 Вызывает SAssignNew(ProjectTileView, STileView<TSharedPtr<FProjectItem>>) .ListItemsSource(&FilteredProjectItemsSource) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile(this, &SProjectBrowser::MakeProjectViewWidget) .OnContextMenuOpening(this, &SProjectBrowser::OnGetContextMenuContent) .OnMouseButtonDoubleClick(this, &SProjectBrowser::HandleProjectItemDoubleClick) .OnSelectionChanged(this, &SProjectBrowser::HandleProjectViewSelectionChanged) .AllowOverscroll(AllowScrolling ? EAllowOverscroll::Yes : EAllowOverscroll::No) .ConsumeMouseWheel(AllowScrolling ? EConsumeMouseWheel::Always : EConsumeMouseWheel::Never) .ScrollbarVisibility(AllowScrolling ? EVisibility::Visible : EVisibility::Collapsed) .WheelScrollMultiplier(AllowScrolling ? GetGlobalScrollAmount() : 0.f) .ItemHeight(ProjectBrowserDefs::ProjectTileHeight+9) .ItemWidth(ProjectBrowserDefs::ProjectTileWidth+9)
396 Вызывает FindProjects()
398 Операция — ProjectsBox->AddSlot() .HAlign(HAlign_Center) .Padding(FMargin(0.f, 25.f)) [ SNew(STextBlock) .Visibility(this, &SProjectBrowser::GetNoProjectsErrorVisibility) .Text(LOCTEXT("NoProjects", "You don't have any projects yet :(")) ]
407 Операция — ProjectsBox->AddSlot() .HAlign(HAlign_Center) .Padding(FMargin(0.f, 25.f)) [ SNew(STextBlock) .Visibility(this, &SProjectBrowser::GetNoProjectsAfterFilterErrorVisibility) .Text(LOCTEXT("NoProjectsAfterFilter", "There are no projects that match the specified filter")) ]
416 Операция — ProjectsBox->AddSlot() [ ProjectTileView.ToSharedRef() ]
421 Объявляет — FMenuBuilder SortOptionsBuilder(true, nullptr);
423 Объявляет — auto MakeSortMenuEntry = [this, &SortOptionsBuilder](EProjectSortOption Option, FText Label, FText Tooltip) { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateSP(this, &SProjectBrowser::SortProjectTiles, Option); Action.GetActionCheckState = FGetActionCheckState::CreateSP(this, &SProjectBrowser::GetSortOptionCheckState, Option); SortOptionsBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::RadioButton); };
433 Вызывает MakeSortMenuEntry(EProjectSortOption::LastAccessTime, LOCTEXT("ProjectSortMode_LastAcessTime", "Most Recently Used"), FText::GetEmpty())
434 Вызывает MakeSortMenuEntry(EProjectSortOption::Alphabetical, LOCTEXT("ProjectSortMode_Alphabetical", "Alphabetical"), FText::GetEmpty())
435 Вызывает MakeSortMenuEntry(EProjectSortOption::Version, LOCTEXT("ProjectSortMode_Version", "Version"), FText::GetEmpty())
438 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility(ShowHeaderBar ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .Padding(FMargin(0, 0, 5.f, 5)) .VAlign(VAlign_Center) [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("FilterHint", "Filter Projects...")) .OnTextChanged(this, &SProjectBrowser::OnFilterTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 5.f, 5)) [ SNew(SComboButton) .ToolTipText(LOCTEXT("SortProjectList", "Sort the project list")) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .MenuContent() [ SortOptionsBuilder.MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.SortDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 5.f, 5)) [ SNew(SSimpleButton) .OnClicked(this, &SProjectBrowser::FindProjects) .Icon(FAppStyle::GetBrush("Icons.Refresh")) .ToolTipText(LOCTEXT("RefreshProjectList", "Refresh the project list")) ] ] + SVerticalBox::Slot() .Padding(FMargin(0, 5.f)) [ ProjectsBox.ToSharedRef() ] ]
493 Записывает в ProjectSelectionChangedDelegate значение InArgs._OnSelectionChanged
```

<a id="sym-1037503"></a>

## SProjectBrowser::Construct::__anon72f1bb900502

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 424 · function

```
SProjectBrowser::Construct::__anon72f1bb900502(EProjectSortOption Option, FText Label, FText Tooltip)
```

Лямбда AST · строки 424–431

```
423 Захват лямбды — [this, &SortOptionsBuilder]
425 Объявляет — FUIAction Action;
427 Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &SProjectBrowser::SortProjectTiles, Option)
428 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateSP(this, &SProjectBrowser::GetSortOptionCheckState, Option)
429 Вызывает SortOptionsBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1037504"></a>

## SProjectBrowser::HasProjects

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 496 · function

```
bool SProjectBrowser::HasProjects() const
```

AST · строки 496–499

```
498 Возвращает ProjectItemsSource.Num() > 0
```

<a id="sym-1037505"></a>

## SProjectBrowser::GetSelectedProjectFile

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 501 · function

```
FString SProjectBrowser::GetSelectedProjectFile() const
```

AST · строки 501–510

```
503 Объявляет — TSharedPtr<FProjectItem> SelectedItem = GetSelectedProjectItem();
504 Если (SelectedItem.IsValid())
506   Возвращает SelectedItem->ProjectFile
509 Возвращает FString()
```

<a id="sym-1037506"></a>

## SProjectBrowser::MakeProjectViewWidget

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 515 · function

```
TSharedRef<ITableRow> SProjectBrowser::MakeProjectViewWidget(TSharedPtr<FProjectItem> ProjectItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 515–519

```
517 Возвращает SNew(SProjectTile, ProjectItem, OwnerTable) .ToolTip(MakeProjectToolTip(ProjectItem))
```

<a id="sym-1037507"></a>

## SProjectBrowser::MakeProjectToolTip

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 522 · function

```
TSharedRef<SToolTip> SProjectBrowser::MakeProjectToolTip(TSharedPtr<FProjectItem> ProjectItem) const
```

AST · строки 522–636

```
525 Объявляет — TSharedRef<SVerticalBox> InfoBox = SNew(SVerticalBox);
527 Если (!ProjectItem->Description.IsEmpty())
529   Вызывает AddToToolTipInfoBox( InfoBox, LOCTEXT("ProjectTileTooltipDescription", "Description"), ProjectItem->Description )
533 Объявляет — const FString ProjectPath = FPaths::GetPath(ProjectItem->ProjectFile);
534 Вызывает AddToToolTipInfoBox( InfoBox, LOCTEXT("ProjectTileTooltipPath", "Path"), FText::FromString(ProjectPath) )
538 Объявляет — FText Description;
539 Если (FDesktopPlatformModule::Get()->IsStockEngineRelease(ProjectItem->EngineIdentifier))
541   Записывает в Description значение FText::FromString(ProjectItem->EngineIdentifier)
543 Иначе
545   Объявляет — FString RootDir;
546   Если (FDesktopPlatformModule::Get()->GetEngineRootDirFromIdentifier(ProjectItem->EngineIdentifier, RootDir))
548     Объявляет — FString PlatformRootDir = RootDir;
549     Вызывает FPaths::MakePlatformFilename(PlatformRootDir)
550     Записывает в Description значение FText::FromString(PlatformRootDir)
552   Иначе
554     Записывает в Description значение LOCTEXT("UnknownEngineVersion", "Unknown engine version")
557 Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("EngineVersion", "Engine"), Description)
561 Объявляет — TSharedRef<SHorizontalBox> TargetPlatformIconsBox = SNew(SHorizontalBox);
562 Перебор — for(const FName& PlatformName : ProjectItem->TargetPlatforms)
564   Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformName);
565   Вызывает check(PlatformInfo)
567   Операция — TargetPlatformIconsBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 1.0f, 0.0f)) [ SNew(SBox) .WidthOverride(20.0f) .HeightOverride(20.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal))) ] ]
583 Объявляет — TSharedRef<SToolTip> Tooltip = SNew(SToolTip) .TextMargin(1.0f) .BorderImage( FAppStyle::GetBrush("ProjectBrowser.TileViewTooltip.ToolTipBorder") ) [ SNew(SBorder) .Padding(6.0f) .BorderImage( FAppStyle::GetBrush("ProjectBrowser.TileViewTooltip.NonContentBorder") ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SBorder) .Padding(6.0f) .BorderImage( FAppStyle::GetBrush("ProjectBrowser.TileViewTooltip.ContentBorder") ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( ProjectItem->Name ) .Font( FAppStyle::GetFontStyle("ProjectBrowser.TileViewTooltip.NameFont") ) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ TargetPlatformIconsBox ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(6.0f) .BorderImage( FAppStyle::GetBrush("ProjectBrowser.TileViewTooltip.ContentBorder") ) [ InfoBox ] ] ] ];
635 Возвращает Tooltip
```

<a id="sym-1037508"></a>

## SProjectBrowser::AddToToolTipInfoBox

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 639 · function

```
void SProjectBrowser::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,const FText & Value) const
```

AST · строки 639–662

```
641 Операция — InfoBox->AddSlot() .AutoHeight() .Padding(0.0f, 1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text( FText::Format(LOCTEXT("ProjectBrowserTooltipFormat", "{0}:"), Key ) ) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( Value ) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1037509"></a>

## SProjectBrowser::OnGetContextMenuContent

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 665 · function

```
TSharedPtr<SWidget> SProjectBrowser::OnGetContextMenuContent() const
```

AST · строки 665–690

```
667 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
669 Объявляет — TSharedPtr<FProjectItem> SelectedProjectItem = GetSelectedProjectItem();
670 Объявляет — const FText ProjectContextActionsText = (SelectedProjectItem.IsValid()) ? SelectedProjectItem->Name : LOCTEXT("ProjectActionsMenuHeading", "Project Actions");
671 Вызывает MenuBuilder.BeginSection("ProjectContextActions", ProjectContextActionsText)
673 Объявляет — FFormatNamedArguments Args;
674 Вызывает Args.Add(TEXT("FileManagerName"), FPlatformMisc::GetFileManagerName())
675 Объявляет — const FText ExploreToText = FText::Format(NSLOCTEXT("GenericPlatform", "ShowInFileManager", "Show in {FileManagerName}"), Args);
677 Вызывает MenuBuilder.AddMenuEntry( ExploreToText, LOCTEXT("FindInExplorerTooltip", "Finds this project on disk"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SProjectBrowser::ExecuteFindInExplorer ), FCanExecuteAction::CreateSP( this, &SProjectBrowser::CanExecuteFindInExplorer ) ) )
687 Вызывает MenuBuilder.EndSection()
689 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1037510"></a>

## SProjectBrowser::ExecuteFindInExplorer

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 693 · function

```
void SProjectBrowser::ExecuteFindInExplorer() const
```

AST · строки 693–698

```
695 Объявляет — TSharedPtr<FProjectItem> SelectedProjectItem = GetSelectedProjectItem();
696 Вызывает check(SelectedProjectItem.IsValid())
697 Вызывает FPlatformProcess::ExploreFolder(*SelectedProjectItem->ProjectFile)
```

<a id="sym-1037511"></a>

## SProjectBrowser::CanExecuteFindInExplorer

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 701 · function

```
bool SProjectBrowser::CanExecuteFindInExplorer() const
```

AST · строки 701–705

```
703 Объявляет — TSharedPtr<FProjectItem> SelectedProjectItem = GetSelectedProjectItem();
704 Возвращает SelectedProjectItem.IsValid()
```

<a id="sym-1037512"></a>

## SProjectBrowser::GetSelectedProjectItem

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 707 · function

```
TSharedPtr<FProjectItem> SProjectBrowser::GetSelectedProjectItem() const
```

AST · строки 707–716

```
709 Объявляет — TArray< TSharedPtr<FProjectItem> > SelectedItems = ProjectTileView->GetSelectedItems();
710 Если (SelectedItems.Num() > 0)
712   Возвращает SelectedItems[0]
715 Возвращает nullptr
```

<a id="sym-1037513"></a>

## SProjectBrowser::GetSelectedProjectName

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 719 · function

```
FText SProjectBrowser::GetSelectedProjectName() const
```

AST · строки 719–728

```
721 Объявляет — TSharedPtr<FProjectItem> SelectedItem = GetSelectedProjectItem();
722 Если ( SelectedItem.IsValid() )
724   Возвращает SelectedItem->Name
727 Возвращает FText::GetEmpty()
```

<a id="sym-1037514"></a>

## GetThumbnailForProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 730 · function

```
TSharedPtr<FSlateDynamicImageBrush> GetThumbnailForProject(const FString & ProjectFilename)
```

AST · строки 730–756

```
732 Объявляет — TSharedPtr<FSlateDynamicImageBrush> DynamicBrush;
733 Объявляет — const FString ThumbnailPNGFile = FPaths::GetBaseFilename(ProjectFilename, false) + TEXT(".png");
734 Объявляет — const FString AutoScreenShotPNGFile = FPaths::Combine(*FPaths::GetPath(ProjectFilename), TEXT("Saved"), TEXT("AutoScreenshot.png"));
735 Объявляет — FString PNGFileToUse;
736 Если (FPaths::FileExists(ThumbnailPNGFile))
738   Записывает в PNGFileToUse значение ThumbnailPNGFile
740 Иначе
740   Если (FPaths::FileExists(AutoScreenShotPNGFile))
742     Записывает в PNGFileToUse значение AutoScreenShotPNGFile
745 Если (!PNGFileToUse.IsEmpty())
747   Объявляет — const FName BrushName = FName(*PNGFileToUse);
748   Записывает в DynamicBrush значение MakeShared<FSlateDynamicImageBrush>(BrushName, FVector2D(128, 128))
749   Записывает в DynamicBrush->OutlineSettings.CornerRadii значение FVector4(4, 4, 0, 0)
750   Записывает в DynamicBrush->OutlineSettings.RoundingType значение ESlateBrushRoundingType::FixedRadius
751   Записывает в DynamicBrush->DrawAs значение ESlateBrushDrawType::RoundedBox
755 Возвращает DynamicBrush
```

<a id="sym-1037515"></a>

## CreateProjectItem

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 758 · function

```
TSharedPtr<FProjectItem> CreateProjectItem(const FString & ProjectFilename)
```

AST · строки 758–807

```
760 Если (FPaths::FileExists(ProjectFilename))
762   Объявляет — FProjectStatus ProjectStatus;
763   Если (IProjectManager::Get().QueryStatusForProject(ProjectFilename, ProjectStatus))
766     Объявляет — const FText ProjectName = FText::FromString(ProjectStatus.Name);
767     Объявляет — const FText ProjectDescription = FText::FromString(ProjectStatus.Description);
769     Объявляет — TSharedPtr<FSlateDynamicImageBrush> DynamicBrush = GetThumbnailForProject(ProjectFilename);
771     Объявляет — const FString EngineIdentifier = FDesktopPlatformModule::Get()->GetCurrentEngineIdentifier();
773     Объявляет — FString ProjectEngineIdentifier;
774     Объявляет — bool bIsUpToDate = FDesktopPlatformModule::Get()->GetEngineIdentifierForProject(ProjectFilename, ProjectEngineIdentifier) && ProjectEngineIdentifier == EngineIdentifier;
778     Объявляет — TArray<FName> TargetPlatforms;
779     Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfo::GetVanillaPlatformInfoArray())
781       Если (ProjectStatus.IsTargetPlatformSupported(PlatformInfo->Name))
783         Вызывает TargetPlatforms.Add(PlatformInfo->Name)
786     Вызывает TargetPlatforms.Sort(FNameLexicalLess())
788     Объявляет — TSharedPtr<FProjectItem> ProjectItem = MakeShareable(new FProjectItem(FText::FromString(ProjectStatus.Name), FText::FromString(ProjectStatus.Description), ProjectEngineIdentifier, bIsUpToDate, DynamicBrush, ProjectFilename, TargetPlatforms, ProjectStatus.SupportsAllPlatforms()));
793     Объявляет — const FText SamplesCategoryName = LOCTEXT("SamplesCategoryName", "Samples");
794     Если (ProjectStatus.bSignedSampleProject)
797       Записывает в ProjectItem->Category значение SamplesCategoryName
800     Записывает в ProjectItem->LastAccessTime значение IFileManager::Get().GetAccessTimeStamp(*ProjectFilename)
802     Возвращает ProjectItem
806 Возвращает nullptr
```

<a id="sym-1037516"></a>

## SProjectBrowser::FindProjects

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 809 · function

```
FReply SProjectBrowser::FindProjects()
```

AST · строки 809–905

```
811 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SProjectBrowser::FindProjects)
813 Объявляет — const FString LastSelectedProjectFile = CurrentSelectedProjectPath;
815 Вызывает ProjectItemsSource.Empty()
816 Вызывает FilteredProjectItemsSource.Empty()
817 Вызывает ProjectTileView->RequestListRefresh()
819 Объявляет — TArray<FRecentProjectFile> RecentProjects = GetDefault<UEditorSettings>()->RecentlyOpenedProjectFiles;
821 Объявляет — TSet<FString> AllFoundProjectFiles;
824 Объявляет — TMap<FString, FString> EngineInstallations;
825 Вызывает FDesktopPlatformModule::Get()->EnumerateEngineInstallations(EngineInstallations)
827 Вызывает UE_LOGF(LogProjectBrowser, Log, "Looking for projects...")
830 Цикл — for (TMap<FString, FString>::TConstIterator Iter(EngineInstallations); Iter; ++Iter)
832   Объявляет — TArray<FString> ProjectFiles;
834   Вызывает UE_LOGF(LogProjectBrowser, Log, "Found Engine Installation \"%ls\"(%ls)", *Iter.Key(), *Iter.Value())
836   Если (FDesktopPlatformModule::Get()->EnumerateProjectsKnownByEngine(Iter.Key(), false, ProjectFiles))
838     Вызывает AllFoundProjectFiles.Append(MoveTemp(ProjectFiles))
843 Объявляет — TArray<FString> LauncherSampleProjects;
844 Вызывает FDesktopPlatformModule::Get()->EnumerateLauncherSampleProjects(LauncherSampleProjects)
846 Вызывает UE_LOGF(LogProjectBrowser, Log, "Enumerating Launcher Sample Projects...")
848 Перебор — for (const FString& Str : LauncherSampleProjects)
850   Вызывает UE_LOGF(LogProjectBrowser, Log, "Found Sample Project:\"%ls\"", *Str)
853 Вызывает AllFoundProjectFiles.Append(MoveTemp(LauncherSampleProjects))
856 Объявляет — FUProjectDictionary& DefaultProjectDictionary = FUProjectDictionary::GetDefault();
857 Вызывает DefaultProjectDictionary.Refresh()
858 Объявляет — const TArray<FString>& NativeProjectFiles = DefaultProjectDictionary.GetProjectPaths();
859 Перебор — for(const FString& ProjectFile : NativeProjectFiles)
861   Если (!ProjectFile.Contains(TEXT("/Templates/")) && !ProjectFile.Contains(TEXT("/Programs/")))
863     Вызывает AllFoundProjectFiles.Add(ProjectFile)
867 Объявляет — TSharedPtr<FProjectItem> NewProjectToSelect;
870 Перебор — for (FString& ProjectFile : AllFoundProjectFiles)
872   Объявляет — FString ProjectFilename = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ProjectFile);
873   Объявляет — TSharedPtr<FProjectItem> NewProjectItem = CreateProjectItem(ProjectFilename);
874   Если (NewProjectItem)
876     Если (NewProjectItem->ProjectFile == LastSelectedProjectFile)
878       Записывает в NewProjectToSelect значение NewProjectItem
882     Если (FRecentProjectFile* RecentProject = RecentProjects.FindByKey(NewProjectItem->ProjectFile))
884       Записывает в NewProjectItem->LastAccessTime значение RecentProject->LastOpenTime
887     Вызывает ProjectItemsSource.Add(NewProjectItem)
891 Вызывает SortProjectTiles(CurrentSortOption)
893 Вызывает PopulateFilteredProjects()
895 Если (NewProjectToSelect && FilteredProjectItemsSource.Contains(NewProjectToSelect))
897   Вызывает ProjectTileView->SetSelection(NewProjectToSelect, ESelectInfo::Direct)
899 Иначе
899   Если (FilteredProjectItemsSource.Num() > 0)
901     Вызывает ProjectTileView->SetSelection(FilteredProjectItemsSource[0], ESelectInfo::Direct)
904 Возвращает FReply::Handled()
```

<a id="sym-1037517"></a>

## SProjectBrowser::PopulateFilteredProjects

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 907 · function

```
void SProjectBrowser::PopulateFilteredProjects()
```

AST · строки 907–920

```
909 Вызывает FilteredProjectItemsSource.Empty()
911 Перебор — for (TSharedPtr<FProjectItem>& ProjectItem : ProjectItemsSource)
913   Если (ProjectItemFilter.PassesFilter(ProjectItem))
915     Вызывает FilteredProjectItemsSource.Add(ProjectItem)
919 Вызывает ProjectTileView->RequestListRefresh()
```

<a id="sym-1037518"></a>

## SProjectBrowser::OnKeyDown

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 922 · function

```
FReply SProjectBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 922–930

```
924 Если (InKeyEvent.GetKey() == EKeys::F5)
926   Возвращает FindProjects()
929 Возвращает FReply::Unhandled()
```

<a id="sym-1037519"></a>

## SProjectBrowser::OpenProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 932 · function

```
bool SProjectBrowser::OpenProject(const FString & InProjectFile)
```

AST · строки 932–1153

```
934 Объявляет — FText FailReason;
935 Объявляет — FString ProjectFile = InProjectFile;
938 Объявляет — FString ProjectIdentifier;
939 Вызывает FDesktopPlatformModule::Get()->GetEngineIdentifierForProject(ProjectFile, ProjectIdentifier)
942 Объявляет — FEngineVersion EngineVersion;
943 Если (FDesktopPlatformModule::Get()->TryParseStockEngineVersion(ProjectIdentifier, EngineVersion))
945   Если (FEngineVersion::GetNewest(EngineVersion, FEngineVersion::Current(), nullptr) == EVersionComparison::First)
947     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CantLoadNewerProject", "Unable to open this project, as it was made with a newer version of the Unreal Engine."))
948     Возвращает false
953 Объявляет — FString CurrentIdentifier = FDesktopPlatformModule::Get()->GetCurrentEngineIdentifier();
954 Если (ProjectIdentifier != CurrentIdentifier)
957   Объявляет — FProjectStatus ProjectStatus;
958   Если (!IProjectManager::Get().QueryStatusForProject(ProjectFile, ProjectStatus))
960     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CouldNotReadProjectStatus", "Unable to read project status."))
961     Возвращает false
965   Если ( ProjectStatus.bCodeBasedProject )
967     Если ( !FSourceCodeNavigation::IsCompilerAvailable() )
969       Объявляет — const FText TitleText = LOCTEXT("CompilerNeeded", "Missing Compiler");
970       Объявляет — const FText CompilerStillNotInstalled = FText::Format(LOCTEXT("CompilerStillNotInstalledFormatted", "Press OK when you've finished installing {0}."), FSourceCodeNavigation::GetSuggestedSourceCodeIDE());
972       Если ( FSourceCodeNavigation::GetCanDirectlyInstallSourceCodeIDE() )
974         Объявляет — const FText ErrorText = FText::Format(LOCTEXT("WouldYouLikeToDownloadAndInstallCompiler", "To open this project you must first install {0}.\n\nWould you like to download and install it now?"), FSourceCodeNavigation::GetSuggestedSourceCodeIDE());
976         Объявляет — EAppReturnType::Type InstallCompilerResult = FMessageDialog::Open(EAppMsgType::YesNo, ErrorText, TitleText);
977         Если ( InstallCompilerResult == EAppReturnType::No )
979           Возвращает false
982         Вызывает GWarn->BeginSlowTask(LOCTEXT("DownloadingInstalling", "Waiting for Installer to complete."), true, true)
984         Объявляет — TOptional<bool> bWasDownloadASuccess;
986         Вызывает FSourceCodeNavigation::DownloadAndInstallSuggestedIDE(FOnIDEInstallerDownloadComplete::CreateLambda([&bWasDownloadASuccess] (bool bSuccessful) { bWasDownloadASuccess = bSuccessful; }))
990         Цикл с условием — while ( !bWasDownloadASuccess.IsSet() )
993           Если ( GWarn->ReceivedUserCancel() )
995             Вызывает GWarn->EndSlowTask()
996             Возвращает false
999           Вызывает GWarn->StatusUpdate(1, 1, LOCTEXT("WaitingForDownload", "Waiting for download to complete..."))
1000           Вызывает FPlatformProcess::Sleep(0.1f)
1003         Вызывает GWarn->EndSlowTask()
1005         Если ( !bWasDownloadASuccess.GetValue() )
1007           Объявляет — const FText DownloadFailed = LOCTEXT("DownloadFailed", "Failed to download. Please check your internet connection.");
1008           Если ( FMessageDialog::Open(EAppMsgType::OkCancel, DownloadFailed) == EAppReturnType::Cancel )
1011             Возвращает false
1015       Иначе
1017         Объявляет — const FText ErrorText = FText::Format(LOCTEXT("WouldYouLikeToInstallCompiler", "To open this project you must first install {0}.\n\nWould you like to install it now?"), FSourceCodeNavigation::GetSuggestedSourceCodeIDE());
1018         Объявляет — EAppReturnType::Type InstallCompilerResult = FMessageDialog::Open(EAppMsgType::YesNo, ErrorText, TitleText);
1019         Если ( InstallCompilerResult == EAppReturnType::No )
1021           Возвращает false
1024         Объявляет — FString DownloadURL = FSourceCodeNavigation::GetSuggestedSourceCodeIDEDownloadURL();
1025         Вызывает FPlatformProcess::LaunchURL(*DownloadURL, nullptr, nullptr)
1029       Цикл с условием — while ( !FSourceCodeNavigation::IsCompilerAvailable() )
1031         Объявляет — EAppReturnType::Type UserInstalledResult = FMessageDialog::Open(EAppMsgType::OkCancel, CompilerStillNotInstalled);
1032         Если ( UserInstalledResult == EAppReturnType::Cancel )
1034           Возвращает false
1037         Вызывает FSourceCodeNavigation::RefreshCompilerAvailability()
1043   Объявляет — TArray<FText> Hyperlinks;
1044   Объявляет — int32 MoreOptionsHyperlink = Hyperlinks.Add(LOCTEXT("ProjectConvert_MoreOptions", "More Options..."));
1047   Объявляет — TArray<FText> Buttons;
1048   Объявляет — int32 OpenCopyButton = Buttons.Add(LOCTEXT("ProjectConvert_OpenCopy", "Open a copy"));
1049   Объявляет — int32 CancelButton = Buttons.Add(LOCTEXT("ProjectConvert_Cancel", "Cancel"));
1050   Объявляет — int32 OpenExistingButton = -1;
1051   Объявляет — int32 SkipConversionButton = -1;
1054   Объявляет — FText DialogText;
1055   Если (ProjectStatus.bCodeBasedProject)
1057     Записывает в DialogText значение LOCTEXT("ConvertCodeProjectPrompt", "This project was made with a different version of the Unreal Engine. Converting to this version will rebuild your code projects.\n\nNew features and improvements sometimes cause API changes, which may require you to modify your code before it compiles. Content saved with newer versions of the editor will not open in older versions.\n\nWe recommend you open a copy of your project to avoid damaging the original.")
1059   Иначе
1061     Записывает в DialogText значение LOCTEXT("ConvertContentProjectPrompt", "This project was made with a different version of the Unreal Engine.\n\nOpening it with this version of the editor may prevent it opening with the original editor, and may lose data. We recommend you open a copy to avoid damaging the original.")
1065   Объявляет — int32 Selection = SVerbChoiceDialog::ShowModal(LOCTEXT("ProjectConversionTitle", "Convert Project"), DialogText, Hyperlinks, Buttons);
1066   Если (~Selection == MoreOptionsHyperlink)
1068     Записывает в OpenExistingButton значение Buttons.Insert(LOCTEXT("ProjectConvert_ConvertInPlace", "Convert in-place"), 1)
1069     Записывает в SkipConversionButton значение Buttons.Insert(LOCTEXT("ProjectConvert_SkipConversion", "Skip conversion"), 2)
1070     Обновляет CancelButton операцией += с 2
1071     Записывает в Selection значение SVerbChoiceDialog::ShowModal(LOCTEXT("ProjectConversionTitle", "Convert Project"), DialogText, Buttons)
1075   Если (Selection == CancelButton)
1077     Возвращает false
1079   Если (Selection == OpenCopyButton)
1081     Объявляет — FString NewProjectFile;
1082     Объявляет — GameProjectUtils::EProjectDuplicateResult DuplicateResult = GameProjectUtils::DuplicateProjectForUpgrade(ProjectFile, NewProjectFile);
1084     Если (DuplicateResult == GameProjectUtils::EProjectDuplicateResult::UserCanceled)
1086       Возвращает false
1088     Иначе
1088       Если (DuplicateResult == GameProjectUtils::EProjectDuplicateResult::Failed)
1090         Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("ConvertProjectCopyFailed", "Couldn't copy project. Check you have sufficient hard drive space and write access to the project folder.") )
1091         Возвращает false
1094     Записывает в ProjectFile значение NewProjectFile
1096   Если (Selection == OpenExistingButton)
1098     Объявляет — FString FailPath;
1099     Если (!FDesktopPlatformModule::Get()->CleanGameProject(FPaths::GetPath(ProjectFile), FailPath, GWarn))
1101       Объявляет — FText FailMessage = FText::Format(LOCTEXT("ConvertProjectCleanFailed", "{0} could not be removed. Try deleting it manually and try again."), FText::FromString(FailPath));
1102       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailMessage)
1103       Возвращает false
1106   Если (Selection != SkipConversionButton)
1109     Если (!GameProjectUtils::UpdateGameProject(ProjectFile, CurrentIdentifier, FailReason))
1111       Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("ProjectUpgradeFailure", "The project file could not be updated to latest version. Attempt to open anyway?")) != EAppReturnType::Yes)
1113         Возвращает false
1118     Если (ProjectStatus.bCodeBasedProject)
1121       Объявляет — FStringOutputDevice OutputLog;
1122       Вызывает OutputLog.SetAutoEmitLineTerminator(true)
1123       Вызывает GLog->AddOutputDevice(&OutputLog)
1124       Объявляет — bool bHaveProjectFiles = FDesktopPlatformModule::Get()->GenerateProjectFiles(FPaths::RootDir(), ProjectFile, GWarn);
1125       Вызывает GLog->RemoveOutputDevice(&OutputLog)
1128       Если (!bHaveProjectFiles)
1130         Объявляет — FFormatNamedArguments Args;
1131         Вызывает Args.Add( TEXT("LogOutput"), FText::FromString(OutputLog) )
1132         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("CouldNotGenerateProjectFiles", "Project files could not be generated. Log output:\n\n{LogOutput}"), Args))
1133         Возвращает false
1137       Если (!GameProjectUtils::BuildCodeProject(ProjectFile))
1139         Возвращает false
1146 Если (!GameProjectUtils::OpenProject(ProjectFile, FailReason))
1148   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailReason)
1149   Возвращает false
1152 Возвращает true
```

<a id="sym-1037520"></a>

## SProjectBrowser::OpenProject::__anon72f1bb900602

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 986 · function

```
SProjectBrowser::OpenProject::__anon72f1bb900602(bool bSuccessful)
```

Лямбда AST · строки 986–988

```
986 Захват лямбды — [&bWasDownloadASuccess]
987 Записывает в bWasDownloadASuccess значение bSuccessful
```

<a id="sym-1037521"></a>

## SProjectBrowser::OpenSelectedProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1156 · function

```
void SProjectBrowser::OpenSelectedProject()
```

AST · строки 1156–1164

```
1158 Если (CurrentSelectedProjectPath.IsEmpty())
1160   Завершает вызов без значения
1163 Вызывает OpenProject(CurrentSelectedProjectPath)
```

<a id="sym-1037522"></a>

## SProjectBrowser::OnOpenProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1169 · function

```
FReply SProjectBrowser::OnOpenProject()
```

AST · строки 1169–1174

```
1171 Вызывает OpenSelectedProject()
1173 Возвращает FReply::Handled()
```

<a id="sym-1037523"></a>

## SProjectBrowser::HandleOpenProjectButtonIsEnabled

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1177 · function

```
bool SProjectBrowser::HandleOpenProjectButtonIsEnabled() const
```

AST · строки 1177–1180

```
1179 Возвращает !CurrentSelectedProjectPath.IsEmpty()
```

<a id="sym-1037524"></a>

## SProjectBrowser::HandleProjectItemDoubleClick

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1183 · function

```
void SProjectBrowser::HandleProjectItemDoubleClick(TSharedPtr<FProjectItem> TemplateItem)
```

Передаёт управление OpenSelectedProject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1183–1186

```
1185 Вызывает OpenSelectedProject()
```

<a id="sym-1037525"></a>

## SProjectBrowser::OnBrowseToProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1188 · function

```
FReply SProjectBrowser::OnBrowseToProject()
```

AST · строки 1188–1248

```
1190 Объявляет — const FString ProjectFileDescription = LOCTEXT( "FileTypeDescription", "Unreal Project File" ).ToString();
1191 Объявляет — const FString ProjectFileExtension = FString::Printf(TEXT("*.%s"), *FProjectDescriptor::GetExtension());
1192 Объявляет — const FString FileTypes = FString::Printf( TEXT("%s (%s)|%s"), *ProjectFileDescription, *ProjectFileExtension, *ProjectFileExtension );
1195 Объявляет — FString DefaultFolder = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::PROJECT);
1196 Перебор — for (const FRecentProjectFile& RecentFile : GetDefault<UEditorSettings>()->RecentlyOpenedProjectFiles)
1198   Если ( IFileManager::Get().FileSize(*RecentFile.ProjectName) > 0 )
1201     Записывает в DefaultFolder значение FPaths::GetPath(*RecentFile.ProjectName)
1202     Выходит из ближайшего цикла или switch — break;
1207 Объявляет — TArray<FString> OpenFilenames;
1208 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1209 Объявляет — bool bOpened = false;
1210 Если ( DesktopPlatform )
1212   Объявляет — void* ParentWindowWindowHandle = NULL;
1214   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
1215   Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
1216   Если ( MainFrameParentWindow.IsValid() && MainFrameParentWindow->GetNativeWindow().IsValid() )
1218     Записывает в ParentWindowWindowHandle значение MainFrameParentWindow->GetNativeWindow()->GetOSWindowHandle()
1221   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("OpenProjectBrowseTitle", "Open Project").ToString(), DefaultFolder, TEXT(""), FileTypes, EFileDialogFlags::None, OpenFilenames )
1232 Если (bOpened && OpenFilenames.Num() > 0)
1234   Вызывает HandleProjectViewSelectionChanged(nullptr, ESelectInfo::Direct)
1236   Объявляет — FString Path = OpenFilenames[0];
1237   Если ( FPaths::IsRelative( Path ) )
1239     Записывает в Path значение FPaths::ConvertRelativePathToFull(Path)
1242   Записывает в CurrentSelectedProjectPath значение Path
1244   Вызывает OpenSelectedProject()
1247 Возвращает FReply::Handled()
```

<a id="sym-1037526"></a>

## SProjectBrowser::HandleProjectViewSelectionChanged

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1250 · function

```
void SProjectBrowser::HandleProjectViewSelectionChanged(TSharedPtr<FProjectItem> ProjectItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1250–1264

```
1252 Объявляет — FString ProjectFile;
1253 Если (ProjectItem.IsValid())
1255   Записывает в ProjectFile значение ProjectItem->ProjectFile
1256   Записывает в CurrentSelectedProjectPath значение ProjectFile
1258 Иначе
1260   Записывает в CurrentSelectedProjectPath значение FString()
1263 Вызывает ProjectSelectionChangedDelegate.ExecuteIfBound(ProjectFile)
```

<a id="sym-1037527"></a>

## SProjectBrowser::OnFilterTextChanged

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1266 · function

```
void SProjectBrowser::OnFilterTextChanged(const FText & InText)
```

AST · строки 1266–1271

```
1268 Вызывает ProjectItemFilter.SetRawFilterText(InText)
1269 Вызывает SearchBoxPtr->SetError(ProjectItemFilter.GetFilterErrorText())
1270 Вызывает PopulateFilteredProjects()
```

<a id="sym-1037528"></a>

## SProjectBrowser::OnAutoloadLastProjectChanged

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1273 · function

```
void SProjectBrowser::OnAutoloadLastProjectChanged(ECheckBoxState NewState)
```

AST с фрагментами · строки 1273–1287

```
1275 Объявляет — UEditorSettings *Settings = GetMutableDefault<UEditorSettings>();
1277 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Settings->bLoadTheMostRecentlyLoadedProjectAtStartup = (NewState == ECheckBoxState::Checked);
1279 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FProperty* AutoloadProjectProperty = FindFProperty<FProperty>(Settings->GetClass(), "bLoadTheMostRecentlyLoadedProjectAtStartup");
1282 Если (AutoloadProjectProperty != NULL)
1284   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(AutoloadProjectProperty);
1285   Вызывает Settings->PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-1037529"></a>

## SProjectBrowser::GetProjectCategoryVisibility

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1289 · function

```
EVisibility SProjectBrowser::GetProjectCategoryVisibility(const TSharedRef<FProjectCategory> InCategory) const
```

AST · строки 1289–1292

```
1291 Возвращает FilteredProjectItemsSource.Num() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037530"></a>

## SProjectBrowser::GetNoProjectsErrorVisibility

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1294 · function

```
EVisibility SProjectBrowser::GetNoProjectsErrorVisibility() const
```

AST · строки 1294–1297

```
1296 Возвращает ProjectItemsSource.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1037531"></a>

## SProjectBrowser::GetNoProjectsAfterFilterErrorVisibility

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1299 · function

```
EVisibility SProjectBrowser::GetNoProjectsAfterFilterErrorVisibility() const
```

AST · строки 1299–1302

```
1301 Возвращает (ProjectItemsSource.Num() && FilteredProjectItemsSource.Num() == 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037532"></a>

## SProjectBrowser::SortProjectTiles

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1304 · function

```
void SProjectBrowser::SortProjectTiles(EProjectSortOption NewSortOption)
```

AST · строки 1304–1323

```
1306 Записывает в CurrentSortOption значение NewSortOption
1308 Выбор ветви — switch (CurrentSortOption)
1310   Ветка EProjectSortOption::Version
1311     Вызывает ProjectItemsSource.StableSort([](auto& A, auto& B) { return A->CompareEngineVersion(*B); })
1312     Выходит из ближайшего цикла или switch — break;
1313   Ветка EProjectSortOption::Alphabetical
1314     Вызывает ProjectItemsSource.StableSort([](auto& A, auto& B) { return A->Name.CompareTo(B->Name) < 0; })
1315     Выходит из ближайшего цикла или switch — break;
1316   Ветка EProjectSortOption::LastAccessTime
1317   Ветка default
1318     Вызывает ProjectItemsSource.StableSort([](auto& A, auto& B) { return A->LastAccessTime > B->LastAccessTime; })
1319     Выходит из ближайшего цикла или switch — break;
1322 Вызывает PopulateFilteredProjects()
```

<a id="sym-1037533"></a>

## SProjectBrowser::SortProjectTiles::__anon72f1bb900702

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1311 · function

```
SProjectBrowser::SortProjectTiles::__anon72f1bb900702(auto& A, auto& B)
```

Лямбда AST · строки 1311–1311

```
1311 Захват лямбды — []
1311 Возвращает A->CompareEngineVersion(*B)
```

<a id="sym-1037534"></a>

## SProjectBrowser::SortProjectTiles::__anon72f1bb900802

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1314 · function

```
SProjectBrowser::SortProjectTiles::__anon72f1bb900802(auto& A, auto& B)
```

Лямбда AST · строки 1314–1314

```
1314 Захват лямбды — []
1314 Возвращает A->Name.CompareTo(B->Name) < 0
```

<a id="sym-1037535"></a>

## SProjectBrowser::SortProjectTiles::__anon72f1bb900902

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1318 · function

```
SProjectBrowser::SortProjectTiles::__anon72f1bb900902(auto& A, auto& B)
```

Лямбда AST · строки 1318–1318

```
1318 Захват лямбды — []
1318 Возвращает A->LastAccessTime > B->LastAccessTime
```

<a id="sym-1037536"></a>

## SProjectBrowser::GetSortOptionCheckState

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1325 · function

```
ECheckBoxState SProjectBrowser::GetSortOptionCheckState(EProjectSortOption TestOption) const
```

AST · строки 1325–1328

```
1327 Возвращает CurrentSortOption == TestOption ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1037537"></a>

## SProjectBrowser::GetItemHighlightText

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.cpp, строка 1330 · function

```
FText SProjectBrowser::GetItemHighlightText() const
```

Возвращает результат ProjectItemFilter.GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1330–1333

```
1332 Возвращает ProjectItemFilter.GetRawFilterText()
```

<a id="sym-1037538"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 52 · prototype

```
DECLARE_DELEGATE_OneParam(FProjectSelectionChanged,FString)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FProjectSelectionChanged,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1037539"></a>

## SProjectBrowser::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 64 · function

```
FNewProjectScreenRequested SProjectBrowser::SLATE_BEGIN_ARGS(SProjectBrowser)
```

AST · строки 64–68

```
65 Инициализирует — : _ShowHeaderBar(true) , _AllowScrolling(true) , _IsEmbedded(false)
68 Пустое тело функции.
```

<a id="sym-1037540"></a>

## SProjectBrowser::SLATE_ARGUMENT

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 69 · prototype

```
SProjectBrowser::SLATE_ARGUMENT(bool,ShowHeaderBar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1037541"></a>

## SProjectBrowser::SProjectBrowser

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 80 · prototype

```
SProjectBrowser::SProjectBrowser()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037501)

Комментарий исходника

```
Constructor
```

<a id="sym-1037542"></a>

## SProjectBrowser::Construct

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 87 · prototype

```
void SProjectBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037502)

Комментарий исходника

```
Constructs this widget with InArgs.

@param InArgs - The construction arguments.
```

<a id="sym-1037543"></a>

## SProjectBrowser::HasProjects

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 89 · prototype

```
bool SProjectBrowser::HasProjects() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037504)

<a id="sym-1037544"></a>

## SProjectBrowser::HasSelectedProjectFile

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 91 · function

```
bool SProjectBrowser::HasSelectedProjectFile() const
```

AST · строки 91–91

```
91 Возвращает !GetSelectedProjectFile().IsEmpty()
```

<a id="sym-1037545"></a>

## SProjectBrowser::GetSelectedProjectFile

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 93 · prototype

```
FString SProjectBrowser::GetSelectedProjectFile() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037505)

<a id="sym-1037546"></a>

## SProjectBrowser::GetSelectedProjectName

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 95 · prototype

```
FText SProjectBrowser::GetSelectedProjectName() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037513)

<a id="sym-1037547"></a>

## SProjectBrowser::OpenSelectedProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 98 · prototype

```
void SProjectBrowser::OpenSelectedProject()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037521)

Комментарий исходника

```
Begins the opening process for the selected project
```

<a id="sym-1037548"></a>

## SProjectBrowser::OnBrowseToProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 100 · prototype

```
FReply SProjectBrowser::OnBrowseToProject()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037525)

<a id="sym-1037549"></a>

## SProjectBrowser::OnOpenProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 103 · prototype

```
FReply SProjectBrowser::OnOpenProject()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037522)

Комментарий исходника

```
Handler for when the Open button is clicked
```

<a id="sym-1037550"></a>

## SProjectBrowser::OnAutoloadLastProjectChanged

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 106 · prototype

```
void SProjectBrowser::OnAutoloadLastProjectChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037528)

Комментарий исходника

```
Whether to autoload the last project.
```

<a id="sym-1037551"></a>

## SProjectBrowser::MakeProjectViewWidget

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 110 · prototype

```
TSharedRef<ITableRow> SProjectBrowser::MakeProjectViewWidget(TSharedPtr<FProjectItem> ProjectItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037506)

Комментарий исходника

```
Creates a row in the template list
```

<a id="sym-1037552"></a>

## SProjectBrowser::MakeProjectToolTip

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 113 · prototype

```
TSharedRef<SToolTip> SProjectBrowser::MakeProjectToolTip(TSharedPtr<FProjectItem> ProjectItem) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037507)

Комментарий исходника

```
Create a tooltip for the given project item
```

<a id="sym-1037553"></a>

## SProjectBrowser::AddToToolTipInfoBox

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 116 · prototype

```
void SProjectBrowser::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,const FText & Value) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037508)

Комментарий исходника

```
Add information to the tooltip for this project item
```

<a id="sym-1037554"></a>

## SProjectBrowser::OnGetContextMenuContent

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 119 · prototype

```
TSharedPtr<SWidget> SProjectBrowser::OnGetContextMenuContent() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037509)

Комментарий исходника

```
Get the context menu to use for the selected project item
```

<a id="sym-1037555"></a>

## SProjectBrowser::ExecuteFindInExplorer

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 122 · prototype

```
void SProjectBrowser::ExecuteFindInExplorer() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037510)

Комментарий исходника

```
Handler for when find in explorer is selected
```

<a id="sym-1037556"></a>

## SProjectBrowser::CanExecuteFindInExplorer

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 125 · prototype

```
bool SProjectBrowser::CanExecuteFindInExplorer() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037511)

Комментарий исходника

```
Handler to check to see if a find in explorer command is allowed
```

<a id="sym-1037557"></a>

## SProjectBrowser::GetSelectedProjectItem

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 128 · prototype

```
TSharedPtr<FProjectItem> SProjectBrowser::GetSelectedProjectItem() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037512)

Комментарий исходника

```
Gets the currently selected template item
```

<a id="sym-1037558"></a>

## SProjectBrowser::FindProjects

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 131 · prototype

```
FReply SProjectBrowser::FindProjects()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037516)

Комментарий исходника

```
Populates ProjectItemsSource with projects found on disk
```

<a id="sym-1037559"></a>

## SProjectBrowser::OpenProject

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 134 · prototype

```
bool SProjectBrowser::OpenProject(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037519)

Комментарий исходника

```
Opens the specified project file
```

<a id="sym-1037560"></a>

## SProjectBrowser::PopulateFilteredProjects

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 137 · prototype

```
void SProjectBrowser::PopulateFilteredProjects()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037517)

Комментарий исходника

```
Populate the list of filtered project categories
```

<a id="sym-1037561"></a>

## SProjectBrowser::OnKeyDown

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 147 · prototype

```
FReply SProjectBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037518)

Комментарий исходника

```
Called after a key is pressed when this widget has focus (this event bubbles if not handled)

@param MyGeometry The Geometry of the widget receiving the event
@param  InKeyEvent  Key event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1037562"></a>

## SProjectBrowser::HandleOpenProjectButtonIsEnabled

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 151 · prototype

```
bool SProjectBrowser::HandleOpenProjectButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037523)

Комментарий исходника

```
Returns true if the user is allowed to open a project with the supplied name and path
```

<a id="sym-1037563"></a>

## SProjectBrowser::HandleProjectItemDoubleClick

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 154 · prototype

```
void SProjectBrowser::HandleProjectItemDoubleClick(TSharedPtr<FProjectItem> ProjectItem)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037524)

Комментарий исходника

```
Called when a user double-clicks a project item in the project view
```

<a id="sym-1037564"></a>

## SProjectBrowser::HandleProjectViewSelectionChanged

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 157 · prototype

```
void SProjectBrowser::HandleProjectViewSelectionChanged(TSharedPtr<FProjectItem> ProjectItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037526)

Комментарий исходника

```
Handler for when the selection changes in the project view
```

<a id="sym-1037565"></a>

## SProjectBrowser::OnFilterTextChanged

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 160 · prototype

```
void SProjectBrowser::OnFilterTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037527)

Комментарий исходника

```
Called when the text in the filter box is changed
```

<a id="sym-1037566"></a>

## SProjectBrowser::GetProjectCategoryVisibility

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 163 · prototype

```
EVisibility SProjectBrowser::GetProjectCategoryVisibility(const TSharedRef<FProjectCategory> InCategory) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037529)

Комментарий исходника

```
Get the visibility of the specified category
```

<a id="sym-1037567"></a>

## SProjectBrowser::GetNoProjectsErrorVisibility

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 165 · prototype

```
EVisibility SProjectBrowser::GetNoProjectsErrorVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037530)

<a id="sym-1037568"></a>

## SProjectBrowser::GetNoProjectsAfterFilterErrorVisibility

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 168 · prototype

```
EVisibility SProjectBrowser::GetNoProjectsAfterFilterErrorVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037531)

Комментарий исходника

```
Get the visibility of the "no projects" error
```

<a id="sym-1037569"></a>

## SProjectBrowser::GetItemHighlightText

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 171 · prototype

```
FText SProjectBrowser::GetItemHighlightText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037537)

Комментарий исходника

```
Get the filter text to highlight on items in the list
```

<a id="sym-1037570"></a>

## SProjectBrowser::SortProjectTiles

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 173 · prototype

```
void SProjectBrowser::SortProjectTiles(EProjectSortOption NewSortOption)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037532)

<a id="sym-1037571"></a>

## SProjectBrowser::GetSortOptionCheckState

Source/Editor/GameProjectGeneration/Private/SProjectBrowser.h, строка 174 · prototype

```
ECheckBoxState SProjectBrowser::GetSortOptionCheckState(EProjectSortOption TestOption) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037536)

<a id="sym-1037572"></a>

## SMajorCategoryTile::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 67 · function

```
SMajorCategoryTile::SLATE_BEGIN_ARGS(SMajorCategoryTile)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1037573"></a>

## SMajorCategoryTile::Construct

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 72 · function

```
void SMajorCategoryTile::Construct(const FArguments & InArgs,TSharedPtr<FTemplateCategory> Item)
```

AST · строки 72–113

```
74 Записывает в IsSelected значение InArgs._IsSelected
75 Записывает в TemplateCategoryWeak значение Item
77 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(this, &SMajorCategoryTile::GetIconBrush) ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(FMargin(18.0f, 8.0f)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .ColorAndOpacity(FLinearColor(1, 1, 1, .9f)) .TransformPolicy(ETextTransformPolicy::ToUpper) .ShadowOffset(FVector2D(1, 1)) .ShadowColorAndOpacity(FLinearColor(0, 0, 0, .75)) .Text_Lambda([WeakItem = Item.ToWeakPtr()]() { if (const TSharedPtr<FTemplateCategory> TemplateCategory = WeakItem.Pin()) { return TemplateCategory->GetDisplayName(); } return FText::GetEmpty(); }) .WrapTextAt(250.0f) ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(this, &SMajorCategoryTile::GetSelectionOutlineBrush) ] ]
```

<a id="sym-1037574"></a>

## SMajorCategoryTile::Construct::__anon1c1ce79c0102

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 97 · function

```
SMajorCategoryTile::Construct::__anon1c1ce79c0102()
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
98 Если (const TSharedPtr<FTemplateCategory> TemplateCategory = WeakItem.Pin())
100   Возвращает TemplateCategory->GetDisplayName()
102 Возвращает FText::GetEmpty()
```

<a id="sym-1037575"></a>

## SMajorCategoryTile::GetSelectionOutlineBrush

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 116 · function

```
const FSlateBrush * SMajorCategoryTile::GetSelectionOutlineBrush() const
```

AST · строки 116–138

```
118 Объявляет — const bool bIsSelected = IsSelected.Get();
119 Объявляет — const bool bIsTileHovered = IsHovered();
121 Если (bIsSelected && bIsTileHovered)
123   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
124   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
126 Иначе
126   Если (bIsSelected)
128     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
129     Возвращает FAppStyle::Get().GetBrush(Selected)
131   Иначе
131     Если (bIsTileHovered)
133       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
134       Возвращает FAppStyle::Get().GetBrush(Hovered)
137 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1037576"></a>

## SMajorCategoryTile::GetIconBrush

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 140 · function

```
const FSlateBrush * SMajorCategoryTile::GetIconBrush() const
```

AST · строки 140–151

```
142 Если (TSharedPtr<FTemplateCategory> TemplateCategory = TemplateCategoryWeak.Pin())
144   Если (TSharedPtr<FSlateBrush> Icon = TemplateCategory->Icon; Icon && FPaths::FileExists(Icon->GetResourceName().ToString()))
146     Возвращает Icon.Get()
150 Возвращает FAppStyle::Get().GetBrush("ProjectBrowser.MajorCategory.FallBackThumbnail")
```

<a id="sym-1037577"></a>

## STemplateTile::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 163 · function

```
STemplateTile::SLATE_BEGIN_ARGS(STemplateTile)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1037578"></a>

## STemplateTile::BuildTile

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 172 · function

```
TSharedRef<ITableRow> STemplateTile::BuildTile(TSharedPtr<FTemplateItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 172–180

```
174 Если (!ensure(Item.IsValid()))
176   Возвращает SNew(STableRow<TSharedPtr<FTemplateItem>>, OwnerTable)
179 Возвращает SNew(STemplateTile, OwnerTable).Item(Item)
```

<a id="sym-1037579"></a>

## STemplateTile::Construct

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 183 · function

```
void STemplateTile::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 183–345

```
185 Обновляет check(InArgs._Item.IsValid()) операцией Item = с InArgs._Item
188 Объявляет — STableRow::FArguments TableRowArguments;
189 Записывает в TableRowArguments._SignalSelectionMode значение ETableRowSignalSelectionMode::Instantaneous
191 Объявляет — TSharedPtr<SOverlay> ProjectTileOverlay;
193 Вызывает STableRow::Construct( TableRowArguments .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) .Content() [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SAssignNew(ProjectTileOverlay, SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(102.0f) .HeightOverride(102.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &STemplateTile::GetThumbnail) .DesiredSizeOverride(InArgs._Item->bThumbnailAsIcon ? TOptional<FVector2D>() : FVector2D(NewProjectDialogDefs::ThumbnailSize, NewProjectDialogDefs::ThumbnailSize)) ] ] ] // Name + SVerticalBox::Slot() [ SNew(SBorder) .Padding(FMargin(NewProjectDialogDefs::ThumbnailPadding, 0)) .VAlign(VAlign_Top) .Padding(FMargin(3.0f, 3.0f)) .BorderImage_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected && bIsRowHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground"); return FAppStyle::Get().GetBrush(SelectedHover); } else if (bIsSelected) { static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground"); return FAppStyle::Get().GetBrush(Selected); } else if (bIsRowHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground"); return FAppStyle::Get().GetBrush(Hovered); } return FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground"); } ) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .WrapTextAt(NewProjectDialogDefs::TemplateTileWidth-4.0f) .LineBreakPolicy(FBreakIterator::CreateCamelCaseBreakIterator()) .Text_Lambda([this]() { if (const TSharedPtr<FTemplateItem> ItemPtr = Item.Pin()) { return ItemPtr->GetDisplayName(); } return FText::GetEmpty(); }) .ColorAndOpacity_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected || bIsRowHovered) { return FStyleColors::White; } return FSlateColor::UseForeground(); } ) ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image_Lambda ( [this]() { const bool bIsSelected = IsSelected(); const bool bIsRowHovered = IsHovered(); if (bIsSelected && bIsRowHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder"); return FAppStyle::Get().GetBrush(SelectedHover); } else if (bIsSelected) { static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder"); return FAppStyle::Get().GetBrush(Selected); } else if (bIsRowHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder"); return FAppStyle::Get().GetBrush(Hovered); } return FStyleDefaults::GetNoBrush(); } ) ] ] ], OwnerTable )
329 Если (const TSharedPtr<IPlugin> Plugin = InArgs._Item->PluginWeak.Pin(); Plugin && !Plugin->IsEnabled())
331   Если (ProjectTileOverlay.IsValid())
333     Операция — ProjectTileOverlay->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(2) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) .ToolTipText(LOCTEXT("WarnNotEnabled", "This template comes from a plugin that is not enabled by default.")) .ColorAndOpacity(EStyleColor::Warning) ]
```

<a id="sym-1037580"></a>

## STemplateTile::Construct::__anon1c1ce79c0202

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 239 · function

```
STemplateTile::Construct::__anon1c1ce79c0202()
```

Лямбда AST · строки 239–260

```
238 Захват лямбды — [this]
240 Объявляет — const bool bIsSelected = IsSelected();
241 Объявляет — const bool bIsRowHovered = IsHovered();
243 Если (bIsSelected && bIsRowHovered)
245   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground");
246   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
248 Иначе
248   Если (bIsSelected)
250     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground");
251     Возвращает FAppStyle::Get().GetBrush(Selected)
253   Иначе
253     Если (bIsRowHovered)
255       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground");
256       Возвращает FAppStyle::Get().GetBrush(Hovered)
259 Возвращает FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")
```

<a id="sym-1037581"></a>

## STemplateTile::Construct::__anon1c1ce79c0302

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 268 · function

```
STemplateTile::Construct::__anon1c1ce79c0302()
```

Лямбда AST · строки 268–274

```
267 Захват лямбды — [this]
269 Если (const TSharedPtr<FTemplateItem> ItemPtr = Item.Pin())
271   Возвращает ItemPtr->GetDisplayName()
273 Возвращает FText::GetEmpty()
```

<a id="sym-1037582"></a>

## STemplateTile::Construct::__anon1c1ce79c0402

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 278 · function

```
STemplateTile::Construct::__anon1c1ce79c0402()
```

Лямбда AST · строки 278–288

```
277 Захват лямбды — [this]
279 Объявляет — const bool bIsSelected = IsSelected();
280 Объявляет — const bool bIsRowHovered = IsHovered();
282 Если (bIsSelected || bIsRowHovered)
284   Возвращает FStyleColors::White
287 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1037583"></a>

## STemplateTile::Construct::__anon1c1ce79c0502

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 300 · function

```
STemplateTile::Construct::__anon1c1ce79c0502()
```

Лямбда AST · строки 300–321

```
299 Захват лямбды — [this]
301 Объявляет — const bool bIsSelected = IsSelected();
302 Объявляет — const bool bIsRowHovered = IsHovered();
304 Если (bIsSelected && bIsRowHovered)
306   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
307   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
309 Иначе
309   Если (bIsSelected)
311     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
312     Возвращает FAppStyle::Get().GetBrush(Selected)
314   Иначе
314     Если (bIsRowHovered)
316       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
317       Возвращает FAppStyle::Get().GetBrush(Hovered)
320 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1037584"></a>

## STemplateTile::GetThumbnail

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 350 · function

```
const FSlateBrush * STemplateTile::GetThumbnail() const
```

AST · строки 350–358

```
352 Объявляет — TSharedPtr<FTemplateItem> ItemPtr = Item.Pin();
353 Если (ItemPtr.IsValid() && ItemPtr->Thumbnail.IsValid())
355   Возвращает ItemPtr->Thumbnail.Get()
357 Возвращает FAppStyle::GetBrush("UnrealDefaultThumbnailRounded")
```

<a id="sym-1037585"></a>

## SFilepath::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 369 · function

```
SFilepath::SLATE_BEGIN_ARGS(SFilepath)
```

AST · строки 369–371

```
370 Инициализирует — : _IsReadOnly(false)
371 Пустое тело функции.
```

<a id="sym-1037586"></a>

## SFilepath::SLATE_ATTRIBUTE

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 373 · function

```
SFilepath::SLATE_ATTRIBUTE(FText,FolderPath)
```

Границы Ctags · строки 373–485

```
398 Записывает в WarningText значение InArgs._WarningText
400 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(0.0f, 4.0f, 8.0f, 8.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ProjectLocation", "Project Location")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ SNew(SBox) .WidthOverride(595.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableTextBox) .IsReadOnly(InArgs._IsReadOnly) .Text(InArgs._FolderPath) .OnTextChanged(InArgs._OnFolderChanged) .OnTextCommitted(InArgs._OnFolderCommitted) ] + SVerticalBox::Slot() .Padding(0.0f, 8.0f) [ SNew(SWarningOrErrorBox) .Visibility(this, &SFilepath::GetWarningVisibility) .IconSize(FVector2D(16,16)) .Padding(FMargin(8.0f, 4.0f, 4.0f, 4.0f)) .Message(WarningText) .MessageStyle(EMessageStyle::Error) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(InArgs._OnBrowseForFolder) .ToolTipText(LOCTEXT("BrowseForFolder", "Browse for a folder")) .Visibility(InArgs._IsReadOnly ? EVisibility::Hidden : EVisibility::Visible) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() .Padding(32.0f, 4.0f, 8.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("ProjectName", "Project Name")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) [ SNew(SBox) .WidthOverride(275.0f) [ SNew(SEditableTextBox) .IsReadOnly(InArgs._IsReadOnly) .Text(InArgs._Name) .OnTextChanged(InArgs._OnNameChanged) .OnTextCommitted(InArgs._OnNameCommitted) ] ] ] ]
```

<a id="sym-1037587"></a>

## SFilepath::GetWarningVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 488 · function

```
EVisibility SFilepath::GetWarningVisibility() const
```

AST · строки 488–491

```
490 Возвращает WarningText.Get().IsEmpty() ? EVisibility::Hidden : EVisibility::HitTestInvisible
```

<a id="sym-1037588"></a>

## SProjectDialog::SetupThumbnailBrush

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 496 · function

```
TSharedRef<FSlateBrush> SProjectDialog::SetupThumbnailBrush(TSharedRef<FSlateBrush> ThumbnailBrush)
```

AST · строки 496–503

```
498 Записывает в ThumbnailBrush->OutlineSettings.CornerRadii значение FVector4(4, 4, 0, 0)
499 Записывает в ThumbnailBrush->OutlineSettings.RoundingType значение ESlateBrushRoundingType::FixedRadius
500 Записывает в ThumbnailBrush->DrawAs значение ESlateBrushDrawType::RoundedBox
502 Возвращает ThumbnailBrush
```

<a id="sym-1037589"></a>

## SProjectDialog::Construct

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 505 · function

```
void SProjectDialog::Construct(const FArguments & InArgs,EProjectDialogModeMode Mode)
```

AST с фрагментами · строки 505–583

```
507 Записывает в bLastGlobalValidityCheckSuccessful значение true
508 Записывает в bLastNameAndLocationValidityCheckSuccessful значение true
510 Вызывает PopulateTemplateCategories()
512 Записывает в ProjectBrowser значение SNew(SProjectBrowser)
513 Если (UEditorSettings* EditorSettings = GetMutableDefault<UEditorSettings>())
515   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bLoadMostRecentlyLoadedProject = EditorSettings->bLoadTheMostRecentlyLoadedProjectAtStartup;
517   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EditorSettings->OnMostRecentProjectSettingChanged().AddSP(this, &SProjectDialog::OnLoadMostRecentProjectEditorSettingChanged);
521 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16.0f, 8.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 12.0f) [ MakeHybridView(Mode) ] +SVerticalBox::Slot() .AutoHeight() .Padding(-16.0f, 0.0f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) .Thickness(2.0f) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(145.0f) [ SAssignNew(PathAreaSwitcher, SWidgetSwitcher) +SWidgetSwitcher::Slot() [ MakeNewProjectPathArea() ] +SWidgetSwitcher::Slot() [ MakeOpenProjectPathArea() ] ] ] ] ]
561 Вызывает RegisterActiveTimer(1.0f, FWidgetActiveTimerDelegate::CreateLambda( [this](double, float) { UpdateProjectFileValidity(); return EActiveTimerReturnType::Continue; }))
568 Если (Mode == EProjectDialogModeMode::OpenProject)
570   Вызывает PathAreaSwitcher->SetActiveWidgetIndex(1)
572 Иначе
572   Если (Mode == EProjectDialogModeMode::Hybrid && ProjectBrowser->HasProjects())
575     Вызывает OnRecentProjectsClicked()
577   Иначе
577     Если (!ProjectBrowser->HasProjects() || Mode == EProjectDialogModeMode::NewProject)
580       Вызывает MajorCategoryList->SetSelection(TemplateCategories[0])
```

<a id="sym-1037590"></a>

## SProjectDialog::Construct::__anon1c1ce79c0602

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 563 · function

```
SProjectDialog::Construct::__anon1c1ce79c0602(double, float)
```

Лямбда AST · строки 563–566

```
562 Захват лямбды — [this]
564 Вызывает UpdateProjectFileValidity()
565 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1037591"></a>

## SProjectDialog::~SProjectDialog

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 585 · function

```
SProjectDialog::~SProjectDialog()
```

AST · строки 585–609

```
588 Если (UEditorSettings* EditorSettings = GetMutableDefault<UEditorSettings>())
590   Вызывает EditorSettings->OnMostRecentProjectSettingChanged().RemoveAll(this)
594 Перебор — for (const TPair<FName, TArray<TSharedPtr<FTemplateItem>>>& Pair : Templates)
596   Перебор — for (const TSharedPtr<FTemplateItem>& Template : Pair.Value)
598     Если (Template->CodeTemplateDefs != nullptr)
600       Вызывает Template->CodeTemplateDefs->RemoveFromRoot()
603     Если (Template->BlueprintTemplateDefs != nullptr)
605       Вызывает Template->BlueprintTemplateDefs->RemoveFromRoot()
```

<a id="sym-1037592"></a>

## SProjectDialog::PopulateTemplateCategories

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 611 · function

```
void SProjectDialog::PopulateTemplateCategories()
```

AST · строки 611–617

```
613 Вызывает TemplateCategories.Empty()
614 Вызывает CurrentCategory.Reset()
616 Записывает в TemplateCategories значение GetAllTemplateCategories()
```

<a id="sym-1037593"></a>

## SProjectDialog::MakeNewProjectDialogButtons

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 619 · function

```
TSharedRef<SWidget> SProjectDialog::MakeNewProjectDialogButtons()
```

AST · строки 619–661

```
621 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SGetSuggestedIDEWidget) .VisibilityOverride(this, &SProjectDialog::GetSuggestedIDEButtonVisibility) ] + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SGetDisableIDEWidget) .Visibility(this, &SProjectDialog::GetDisableIDEButtonVisibility) ] +SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SPrimaryButton) .Visibility(this, &SProjectDialog::GetCreateButtonVisibility) .Text(LOCTEXT("CreateNewProject", "Create")) .IsEnabled(this, &SProjectDialog::CanCreateProject) .OnClicked_Lambda([this](){CreateAndOpenProject(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CancelNewProjectCreation", "Cancel")) .OnClicked(this, &SProjectDialog::OnCancel) ]
```

<a id="sym-1037594"></a>

## SProjectDialog::MakeNewProjectDialogButtons::__anon1c1ce79c0702

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 648 · function

```
SProjectDialog::MakeNewProjectDialogButtons::__anon1c1ce79c0702()
```

Лямбда AST · строки 648–648

```
648 Захват лямбды — [this]
648 Вызывает CreateAndOpenProject()
648 Возвращает FReply::Handled()
```

<a id="sym-1037595"></a>

## SProjectDialog::MakeOpenProjectDialogButtons

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 663 · function

```
TSharedRef<SWidget> SProjectDialog::MakeOpenProjectDialogButtons()
```

AST · строки 663–704

```
665 Объявляет — TSharedRef<SProjectBrowser> ProjectBrowserRef = ProjectBrowser.ToSharedRef();
667 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("BrowseForProjects", "Browse...")) .ToolTipText(LOCTEXT("BrowseForProjects_Tooltip", "Browse to and open a project on your computer.")) .OnClicked(ProjectBrowserRef, &SProjectBrowser::OnBrowseToProject) ] +SHorizontalBox::Slot() .Padding(8.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SPrimaryButton) .Visibility(this, &SProjectDialog::GetCreateButtonVisibility) .Text(LOCTEXT("OpenProject", "Open")) .ToolTipText(LOCTEXT("OpenProject_Tooltip", "Open the selected project.")) .IsEnabled(ProjectBrowserRef, &SProjectBrowser::HasSelectedProjectFile) .OnClicked(ProjectBrowserRef, &SProjectBrowser::OnOpenProject) ] + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CancelNewProjectCreation", "Cancel")) .OnClicked(this, &SProjectDialog::OnCancel) ]
```

<a id="sym-1037596"></a>

## SProjectDialog::MakeTemplateProjectView

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 706 · function

```
TSharedRef<SWidget> SProjectDialog::MakeTemplateProjectView()
```

AST · строки 706–860

```
708 Возвращает SNew(SVerticalBox) // Templates list + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, -12.0f) [ SNew(SScrollBorder, TemplateListView.ToSharedRef()) [ TemplateListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .Padding(0, -8.0f, 0.0f, -12.0f) .AutoWidth() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2.0f) ] // Selected template details + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) .VAlign(VAlign_Top) [ // Preview image SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 15.f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(400, 200)) .Image(this, &SProjectDialog::GetSelectedTemplatePreviewImage) ] // Template Name + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) .Text_Lambda([this]() { if (const TSharedPtr<FTemplateItem> SelectedItem = GetSelectedTemplateItem()) { return SelectedItem->GetDisplayName(); } return FText::GetEmpty(); }) ] // Template Description + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBox) .WidthOverride(358.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .AutoHeight() [ SNew(STextBlock) .WrapTextAt(350.0f) .Text_Lambda([this]() { if (const TSharedPtr<FTemplateItem> SelectedItem = GetSelectedTemplateItem()) { return SelectedItem->GetDescription(); } return FText::GetEmpty(); }) ] // Asset types + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f, 0.0f, 5.0f)) [ SNew(SVerticalBox) .Visibility(this, &SProjectDialog::GetSelectedTemplateAssetVisibility) + SVerticalBox::Slot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) .Text(LOCTEXT("ProjectTemplateAssetTypes", "Asset Type References")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SProjectDialog::GetSelectedTemplateAssetTypes) ] ] // Class types + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f, 0.0f, 5.0f)) [ SNew(SVerticalBox) .Visibility(this, &SProjectDialog::GetSelectedTemplateClassVisibility) + SVerticalBox::Slot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) .Text(LOCTEXT("ProjectTemplateClassTypes", "Class Type References")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SProjectDialog::GetSelectedTemplateClassTypes) ] ] // Plugin Information + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f, 0.0f, 0.0f)) .Expose(PluginInformationSlot) ] ] ] ] // Project Options + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 15.0f)) .AutoHeight() .VAlign(VAlign_Bottom) .Expose(ProjectOptionsSlot) ] ]
```

<a id="sym-1037597"></a>

## SProjectDialog::MakeTemplateProjectView::__anon1c1ce79c0802

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 763 · function

```
SProjectDialog::MakeTemplateProjectView::__anon1c1ce79c0802()
```

Лямбда AST · строки 763–769

```
762 Захват лямбды — [this]
764 Если (const TSharedPtr<FTemplateItem> SelectedItem = GetSelectedTemplateItem())
766   Возвращает SelectedItem->GetDisplayName()
768 Возвращает FText::GetEmpty()
```

<a id="sym-1037598"></a>

## SProjectDialog::MakeTemplateProjectView::__anon1c1ce79c0902

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 789 · function

```
SProjectDialog::MakeTemplateProjectView::__anon1c1ce79c0902()
```

Лямбда AST · строки 789–795

```
788 Захват лямбды — [this]
790 Если (const TSharedPtr<FTemplateItem> SelectedItem = GetSelectedTemplateItem())
792   Возвращает SelectedItem->GetDescription()
794 Возвращает FText::GetEmpty()
```

<a id="sym-1037599"></a>

## SProjectDialog::MakeHybridView

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 862 · function

```
TSharedRef<SWidget> SProjectDialog::MakeHybridView(EProjectDialogModeMode Mode)
```

AST · строки 862–941

```
864 Записывает в SelectedHardwareClassTarget значение EHardwareClass::Desktop
865 Записывает в SelectedGraphicsPreset значение EGraphicsPreset::Maximum
868 Записывает в Templates значение FindTemplateProjects()
869 Вызывает SetDefaultProjectLocation()
871 Записывает в TemplateListView значение SNew(STileView<TSharedPtr<FTemplateItem>>) .ListItemsSource(&FilteredTemplateList) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile_Static(&STemplateTile::BuildTile) .ItemHeight(NewProjectDialogDefs::TemplateTileHeight+9) .ItemWidth(NewProjectDialogDefs::TemplateTileWidth+9) .OnSelectionChanged(this, &SProjectDialog::HandleTemplateListViewSelectionChanged)
881 Объявляет — const UE::Slate::FDeprecateVector2DResult MajorCategorySize = FAppStyle::Get().GetVector("ProjectBrowser.MajorCategory.Size");
883 Объявляет — TSharedRef<SWidget> HybridView = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 16.0f) .AutoHeight() [ SNew(SBox) .Visibility(Mode == EProjectDialogModeMode::Hybrid ? EVisibility::Visible : EVisibility::Collapsed) [ MakeRecentProjectsTile() ] ] + SVerticalBox::Slot() .Padding(0.0f, -4.0f, 0.0f, 0.0f) [ SNew(SBorder) .Visibility(Mode == EProjectDialogModeMode::OpenProject ? EVisibility::Collapsed : EVisibility::Visible) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.MajorCategory.ViewBorder")) [ SAssignNew(MajorCategoryList, STileView<TSharedPtr<FTemplateCategory>>) .ListItemsSource(&TemplateCategories) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .OnGenerateTile(this, &SProjectDialog::ConstructMajorCategoryTableRow) .ItemHeight(MajorCategorySize.Y) .ItemWidth(MajorCategorySize.X) .OnSelectionChanged(this, &SProjectDialog::OnMajorTemplateCategorySelectionChanged) ] ] ] +SHorizontalBox::Slot() .Padding(11.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(TemplateAndRecentProjectsSwitcher, SWidgetSwitcher) + SWidgetSwitcher::Slot() [ MakeTemplateProjectView() ] + SWidgetSwitcher::Slot() [ ProjectBrowser.ToSharedRef() ] ];
931 Вызывает SetCurrentMajorCategory(ActiveCategory)
933 Если (Mode == EProjectDialogModeMode::OpenProject)
935   Вызывает TemplateAndRecentProjectsSwitcher->SetActiveWidgetIndex(1)
938 Вызывает UpdateProjectFileValidity()
940 Возвращает HybridView
```

<a id="sym-1037600"></a>

## SProjectDialog::MakeProjectOptionsWidget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 943 · function

```
TSharedRef<SWidget> SProjectDialog::MakeProjectOptionsWidget()
```

AST · строки 943–1155

```
945 Объявляет — IHardwareTargetingModule& HardwareTargeting = IHardwareTargetingModule::Get();
947 Объявляет — TSharedPtr<SVerticalBox> ProjectOptionsBox;
949 Объявляет — TSharedRef<SWidget> ProjectOptionsWidget = SNew(SVerticalBox) .Visibility(this, &SProjectDialog::GetProjectSettingsVisibility) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(FMargin(10.0f, 7.0f)) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("ProjectDefaults", "Project Defaults")) ] ] + SVerticalBox::Slot() .Padding(0.0f, 10.f, 0.0f, 0.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ProjectOptionsBox, SVerticalBox) ] ];
974 Объявляет — const TArray<ETemplateSetting>& HiddenSettings = GetSelectedTemplateProperty(&FTemplateItem::HiddenSettings);
976 Объявляет — bool bIsBlueprintAvailable = !GetSelectedTemplateProperty(&FTemplateItem::BlueprintProjectFile).IsEmpty();
977 Объявляет — bool bIsCodeAvailable = !GetSelectedTemplateProperty(&FTemplateItem::CodeProjectFile).IsEmpty();
979 Если (!HiddenSettings.Contains(ETemplateSetting::Languages))
982   Если (!bIsBlueprintAvailable && !bIsCodeAvailable)
984     Записывает в bIsBlueprintAvailable значение true
985     Записывает в bIsCodeAvailable значение true
988   Записывает в bShouldGenerateCode значение !bIsBlueprintAvailable
990   Объявляет — TSharedRef<SSegmentedControl<int32>> ScriptTypeChooser = SNew(SSegmentedControl<int32>) .UniformPadding(FMargin(25.0f,4.0f)) .ToolTipText(LOCTEXT("ProjectDialog_BlueprintOrCppDescription", "Choose whether to create a Blueprint or C++ project.\nNote: You can also add blueprints to a C++ project and C++ to a Blueprint project later.")) .Value(this, &SProjectDialog::OnGetBlueprintOrCppIndex) .OnValueChanged(this, &SProjectDialog::OnSetBlueprintOrCppIndex);
998   Если (bIsBlueprintAvailable)
1000     Вызывает ScriptTypeChooser->AddSlot(0) .HAlign(HAlign_Center) .Text(LOCTEXT("ProjectDialog_Blueprint", "BLUEPRINT"))
1005   Если (bIsCodeAvailable)
1007     Вызывает ScriptTypeChooser->AddSlot(1) .HAlign(HAlign_Center) .Text(LOCTEXT("ProjectDialog_Code", "C++"))
1012   Операция — ProjectOptionsBox->AddSlot() .AutoHeight() .HAlign(HAlign_Center) [ ScriptTypeChooser ]
1019 Иначе
1021   Записывает в bShouldGenerateCode значение bIsCodeAvailable
1024 Если (!HiddenSettings.Contains(ETemplateSetting::HardwareTarget))
1026   Объявляет — TSharedRef<SWidget> HardwareClassTarget = HardwareTargeting.MakeHardwareClassTargetCombo( FOnHardwareClassChanged::CreateSP(this, &SProjectDialog::SetHardwareClassTarget), TAttribute<EHardwareClass>(this, &SProjectDialog::GetHardwareClassTarget));
1030   Операция — ProjectOptionsBox->AddSlot() .Padding(0.0f, 16.0f, 0.0f, 8.0f) .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("ProjectDialog_HardwareClassTargetDescription", "Choose the closest equivalent target platform. You can change this later in the Target Hardware section of Project Settings.")) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TargetPlatform", "Target Platform")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SBox) [ HardwareClassTarget ] ] ]
1057 Если (!HiddenSettings.Contains(ETemplateSetting::GraphicsPreset))
1059   Объявляет — TSharedRef<SWidget> GraphicsPreset = HardwareTargeting.MakeGraphicsPresetTargetCombo( FOnGraphicsPresetChanged::CreateSP(this, &SProjectDialog::SetGraphicsPreset), TAttribute<EGraphicsPreset>(this, &SProjectDialog::GetGraphicsPreset));
1063   Операция — ProjectOptionsBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("ProjectDialog_GraphicsPresetDescription", "Choose the performance characteristics of your project. You can change this later in the Target Hardware section of Project Settings.")) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("QualityPreset", "Quality Preset")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SBox) [ GraphicsPreset ] ] ]
1088 Вызывает ResetVariants()
1089 Объявляет — const UTemplateProjectDefs* ProjectDefs = GetSelectedTemplateDefs();
1090 Если (!HiddenSettings.Contains(ETemplateSetting::Variants) && ProjectDefs && !ProjectDefs->Variants.IsEmpty())
1092   Операция — ProjectOptionsBox->AddSlot() .Padding(0.0f, 8.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("Variants_ToolTip", "Which variant would you like to use?")) .Visibility(this, &SProjectDialog::GetVariantsVisibility) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("Variant", "Variant")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SComboButton) .ContentPadding(FMargin(4.0f, 0.0f)) .OnGetMenuContent(this, &SProjectDialog::GetVariantsDropdownContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &SProjectDialog::GetVariantsButtonText) .ToolTipText(this, &SProjectDialog::GetVariantsButtonTooltip) ] ] ]
1124 Ветка препроцессора — #if 0 // @todo: XR settings cannot be shown at the moment as the setting causes issues with binary builds.
1125   Если (!HiddenSettings.Contains(ETemplateSetting::XR))
1127     Объявляет — TArray<SDecoratedEnumCombo<int32>::FComboOption> VirtualRealityOptions;
1128     Вызывает VirtualRealityOptions.Add(SDecoratedEnumCombo<int32>::FComboOption( 0, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GameProjectDialog.XRDisabled"), LOCTEXT("XRDisabled", "XR Disabled")))
1132     Вызывает VirtualRealityOptions.Add(SDecoratedEnumCombo<int32>::FComboOption( 1, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GameProjectDialog.XREnabled"), LOCTEXT("XREnabled", "XR Enabled")))
1137     Объявляет — TSharedRef<SDecoratedEnumCombo<int32>> Enum = SNew(SDecoratedEnumCombo<int32>, MoveTemp(VirtualRealityOptions)) .SelectedEnum(this, &SProjectDialog::OnGetXREnabled) .OnEnumChanged(this, &SProjectDialog::OnSetXREnabled) .Orientation(Orient_Vertical);
1142     Объявляет — TSharedRef<SRichTextBlock> Description = SNew(SRichTextBlock) .Text(LOCTEXT("ProjectDialog_XREnabledDescription", "Choose if XR should be enabled in the new project.")) .AutoWrapText(true) .DecoratorStyleSet(&FAppStyle::Get());
1149 Если (ProjectOptionsBox->NumSlots() == 0)
1151   Возвращает SNullWidget::NullWidget
1154 Возвращает ProjectOptionsWidget
```

<a id="sym-1037601"></a>

## SProjectDialog::MakePluginInformationWidget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1157 · function

```
TSharedRef<SWidget> SProjectDialog::MakePluginInformationWidget()
```

AST · строки 1157–1288

```
1159 Объявляет — const TSharedPtr<IPlugin> Plugin = GetSelectedTemplateProperty(&FTemplateItem::PluginWeak).Pin();
1160 Если (!Plugin)
1162   Возвращает SNullWidget::NullWidget
1165 Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
1167 Объявляет — const ISlateStyle* PluginStyle = FSlateStyleRegistry::FindSlateStyle("PluginStyle");
1169 Объявляет — const float PaddingAmount = PluginStyle->GetFloat("PluginTile.Padding");
1170 Объявляет — const float ThumbnailImageSize = PluginStyle->GetFloat("PluginTile.ThumbnailImageSize");
1173 Объявляет — FString Icon128FilePath = Plugin->GetBaseDir() / TEXT("Resources/Icon128.png");
1175 Объявляет — const FName BrushName(*Icon128FilePath);
1176 Объявляет — const FIntPoint Size = FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(BrushName);
1178 Если ((Size.X > 0) && (Size.Y > 0))
1180   Записывает в PluginIconDynamicImageBrush значение MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(Size.X, Size.Y)))
1183 Объявляет — const FText PluginName = FText::FromString(Plugin->GetFriendlyName());
1184 Объявляет — const FText PluginAuthor = FText::FromString(PluginDescriptor.CreatedBy);
1187 Объявляет — TSharedRef<SWidget> PluginInformationWidget = SNew(SVerticalBox) .Visibility(this, &SProjectDialog::GetProjectSettingsVisibility) // Plugin information header + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) .Text(LOCTEXT("PluginInformation", "Plugin Information")) ] // Plugin tile + SVerticalBox::Slot() .Padding(0.0f, 10.f, 0.0f, 0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0) [ SNew(SHorizontalBox) // Thumbnail image + SHorizontalBox::Slot() .Padding(PaddingAmount, PaddingAmount, PaddingAmount + 10.f, PaddingAmount) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(ThumbnailImageSize) .HeightOverride(ThumbnailImageSize) [ SNew(SBorder) .BorderImage(PluginStyle->GetBrush("PluginTile.ThumbnailBorderImage")) [ SNew(SImage) .Image(PluginIconDynamicImageBrush.IsValid() ? PluginIconDynamicImageBrush.Get() : PluginStyle->GetBrush("PluginTile.ThumbnailImageFallBack")) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // Friendly Name +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(PluginName) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ToolTipText(PluginName) .TextStyle(FAppStyle::Get(), "DialogButtonText") .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) ] // Created By + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(PluginAuthor) .TextStyle(FAppStyle::Get(), "DialogButtonText") ] ] // Version + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) .Padding(0.0f, PaddingAmount, 0.0f, 0.0f) [ SNew(SHorizontalBox) // version number + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 1.0f) // Lower padding to align font with version number base [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("PluginVersionLabel", "Version {0}"), FText::FromString(PluginDescriptor.VersionName))) .TextStyle(FAppStyle::Get(), "DialogButtonText") ] ] ] ] ] ];
1287 Возвращает PluginInformationWidget
```

<a id="sym-1037602"></a>

## SProjectDialog::MakeRecentProjectsTile

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1290 · function

```
TSharedRef<SWidget> SProjectDialog::MakeRecentProjectsTile()
```

AST · строки 1290–1314

```
1292 Записывает в RecentProjectsCategory значение MakeShared<FTemplateCategory>()
1294 Записывает в RecentProjectsCategory->DisplayNameOverride значение LOCTEXT("RecentProjects", "Recent Projects")
1295 Записывает в RecentProjectsCategory->DescriptionOverride значение FText::GetEmpty()
1296 Записывает в RecentProjectsCategory->Key значение "RecentProjects"
1297 Записывает в RecentProjectsCategory->IsEnterprise значение false
1299 Объявляет — static const FName BrushName = *(FAppStyle::Get().GetContentRootDir() / TEXT("/Starship/Projects/") / TEXT("RecentProjects_2x.png"));
1301 Записывает в RecentProjectsBrush значение SetupThumbnailBrush(MakeShared<FSlateDynamicImageBrush>(BrushName, FVector2D(300, 100)))
1302 Записывает в RecentProjectsCategory->Icon значение RecentProjectsBrush
1304 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "InvisibleButton") .OnClicked(this, &SProjectDialog::OnRecentProjectsClicked) .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(4.0f, 0.0f)) [ SNew(SMajorCategoryTile, RecentProjectsCategory) .IsSelected_Lambda([this]() { return RecentProjectsCategory == CurrentCategory; }) ]
```

<a id="sym-1037603"></a>

## SProjectDialog::MakeRecentProjectsTile::__anon1c1ce79c0a02

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1312 · function

```
SProjectDialog::MakeRecentProjectsTile::__anon1c1ce79c0a02()
```

Лямбда AST · строки 1312–1312

```
1312 Захват лямбды — [this]
1312 Возвращает RecentProjectsCategory == CurrentCategory
```

<a id="sym-1037604"></a>

## SProjectDialog::MakeNewProjectPathArea

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1316 · function

```
TSharedRef<SWidget> SProjectDialog::MakeNewProjectPathArea()
```

AST · строки 1316–1367

```
1318 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(25.0f, 36.0f, 0.0f, 0) [ SNew(SFilepath) .OnBrowseForFolder(this, &SProjectDialog::HandlePathBrowseButtonClicked) .FolderPath(this, &SProjectDialog::GetCurrentProjectFilePath) .WarningText(this, &SProjectDialog::GetNameAndLocationValidityErrorText) .Name(this, &SProjectDialog::GetCurrentProjectFileName) .OnFolderChanged(this, &SProjectDialog::OnCurrentProjectFilePathChanged) .OnNameChanged(this, &SProjectDialog::OnCurrentProjectFileNameChanged) ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 8.0f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SWarningOrErrorBox) .Padding(FMargin(8.0f, 4.0f, 4.0f, 4.0f)) .IconSize(FVector2D(16, 16)) .MessageStyle(EMessageStyle::Warning) .Message(this, &SProjectDialog::GetGlobalWarningLabelText) .Visibility(this, &SProjectDialog::GetGlobalWarningVisibility) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SWarningOrErrorBox) .Padding(FMargin(8.0f, 4.0f, 4.0f, 4.0f)) .IconSize(FVector2D(16,16)) .MessageStyle(EMessageStyle::Error) .Message(this, &SProjectDialog::GetGlobalErrorLabelText) .Visibility(this, &SProjectDialog::GetGlobalErrorVisibility) ] +SHorizontalBox::Slot() .VAlign(VAlign_Bottom) [ MakeNewProjectDialogButtons() ] ]
```

<a id="sym-1037605"></a>

## SProjectDialog::MakeOpenProjectPathArea

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1369 · function

```
TSharedRef<SWidget> SProjectDialog::MakeOpenProjectPathArea()
```

AST · строки 1369–1406

```
1371 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(25.0f, 36.0f, 0.0f, 0) [ SNew(SFilepath) .IsReadOnly(true) .FolderPath(this, &SProjectDialog::GetCurrentProjectFilePath) .Name(this, &SProjectDialog::GetCurrentProjectFileName) ] +SVerticalBox::Slot() .Padding(25.0f, 0.0f, 0.0f, 8.0f) .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SCheckBox) .IsChecked(this, &SProjectDialog::IsLoadMostRecentProjectChecked) .OnCheckStateChanged(ProjectBrowser.ToSharedRef(), &SProjectBrowser::OnAutoloadLastProjectChanged) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("AutoloadOnStartupCheckbox", "Always load last project on startup")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ MakeOpenProjectDialogButtons() ] ]
```

<a id="sym-1037606"></a>

## SProjectDialog::CanCreateProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1408 · function

```
bool SProjectDialog::CanCreateProject() const
```

AST · строки 1408–1411

```
1410 Возвращает bLastGlobalValidityCheckSuccessful && bLastNameAndLocationValidityCheckSuccessful
```

<a id="sym-1037607"></a>

## SProjectDialog::OnCancel

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1413 · function

```
FReply SProjectDialog::OnCancel() const
```

AST · строки 1413–1419

```
1415 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
1416 Вызывает Window->RequestDestroyWindow()
1418 Возвращает FReply::Handled()
```

<a id="sym-1037608"></a>

## SProjectDialog::OnSetBlueprintOrCppIndex

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1421 · function

```
void SProjectDialog::OnSetBlueprintOrCppIndex(int32 Index)
```

AST · строки 1421–1428

```
1423 Записывает в bShouldGenerateCode значение Index == 1
1424 Вызывает UpdateProjectFileValidity()
1425 Объявляет — FProjectInformation ProjectInfo = CreateProjectInfo();
1427 Вызывает ResetVariants()
```

<a id="sym-1037609"></a>

## SProjectDialog::SetHardwareClassTarget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1430 · function

```
void SProjectDialog::SetHardwareClassTarget(EHardwareClass InHardwareClass)
```

Выполняет присваивание SelectedHardwareClassTarget из InHardwareClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1430–1433

```
1432 Записывает в SelectedHardwareClassTarget значение InHardwareClass
```

<a id="sym-1037610"></a>

## SProjectDialog::SetGraphicsPreset

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1435 · function

```
void SProjectDialog::SetGraphicsPreset(EGraphicsPreset InGraphicsPreset)
```

Выполняет присваивание SelectedGraphicsPreset из InGraphicsPreset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1435–1438

```
1437 Записывает в SelectedGraphicsPreset значение InGraphicsPreset
```

<a id="sym-1037611"></a>

## SProjectDialog::GetVariantsVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1440 · function

```
EVisibility SProjectDialog::GetVariantsVisibility() const
```

AST · строки 1440–1444

```
1442 Объявляет — const UTemplateProjectDefs* ProjectDefs = GetSelectedTemplateDefs();
1443 Возвращает ProjectDefs && !ProjectDefs->Variants.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037612"></a>

## SProjectDialog::GetVariantsDropdownContent

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1446 · function

```
TSharedRef<SWidget> SProjectDialog::GetVariantsDropdownContent()
```

AST · строки 1446–1468

```
1448 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
1450 Перебор — for (const FName& VariantName : TemplateVariantNames)
1452   Объявляет — const FTemplateVariant* Variant = GetSelectedTemplateDefsVariant(VariantName);
1453   Вызывает MenuBuilder.AddMenuEntry( Variant ? Variant->GetDisplayNameText() : LOCTEXT("NoVariant", "None"), Variant ? Variant->GetLocalizedDescription() : LOCTEXT("NoVariantDescription", "Do not include a variant"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, VariantName]() { SelectedVariantName = VariantName; }) ) )
1467 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1037613"></a>

## SProjectDialog::GetVariantsDropdownContent::__anon1c1ce79c0b02

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1460 · function

```
SProjectDialog::GetVariantsDropdownContent::__anon1c1ce79c0b02()
```

Лямбда AST · строки 1460–1462

```
1459 Захват лямбды — [this, VariantName]
1461 Записывает в SelectedVariantName значение VariantName
```

<a id="sym-1037614"></a>

## SProjectDialog::GetVariantsButtonText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1470 · function

```
FText SProjectDialog::GetVariantsButtonText() const
```

AST · строки 1470–1474

```
1472 Объявляет — const FTemplateVariant* Variant = GetSelectedTemplateDefsVariant();
1473 Возвращает Variant ? Variant->GetDisplayNameText() : LOCTEXT("NoVariant", "None")
```

<a id="sym-1037615"></a>

## SProjectDialog::GetVariantsButtonTooltip

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1476 · function

```
FText SProjectDialog::GetVariantsButtonTooltip() const
```

AST · строки 1476–1480

```
1478 Объявляет — const FTemplateVariant* Variant = GetSelectedTemplateDefsVariant();
1479 Возвращает Variant ? Variant->GetLocalizedDescription() : LOCTEXT("NoVariantDescription", "Do not include a variant")
```

<a id="sym-1037616"></a>

## SProjectDialog::ResetVariants

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1482 · function

```
void SProjectDialog::ResetVariants()
```

AST · строки 1482–1499

```
1485 Вызывает TemplateVariantNames.Empty()
1486 Вызывает TemplateVariantNames.Add(NAME_None)
1488 Объявляет — const UTemplateProjectDefs* ProjectDefs = GetSelectedTemplateDefs();
1489 Если (ProjectDefs)
1491   Вызывает Algo::Transform(ProjectDefs->Variants, TemplateVariantNames, [](const FTemplateVariant& Variant) { return Variant.Name; })
1494 Объявляет — const bool bFoundVariant = ProjectDefs && ProjectDefs->FindVariant(SelectedVariantName);
1495 Если (!bFoundVariant)
1497   Записывает в SelectedVariantName значение NAME_None
```

<a id="sym-1037617"></a>

## SProjectDialog::ResetVariants::__anon1c1ce79c0c02

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1491 · function

```
SProjectDialog::ResetVariants::__anon1c1ce79c0c02(const FTemplateVariant& Variant)
```

Лямбда AST · строки 1491–1491

```
1491 Захват лямбды — []
1491 Возвращает Variant.Name
```

<a id="sym-1037618"></a>

## SProjectDialog::HandleTemplateListViewSelectionChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1501 · function

```
void SProjectDialog::HandleTemplateListViewSelectionChanged(TSharedPtr<FTemplateItem> TemplateItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1501–1517

```
1503 Операция — (*ProjectOptionsSlot) [ MakeProjectOptionsWidget() ]
1508 Операция — (*PluginInformationSlot) [ MakePluginInformationWidget() ]
1514 Вызывает UpdateProjectFileValidity()
1516 Вызывает UpdateTemplateTrustWarning()
```

<a id="sym-1037619"></a>

## SProjectDialog::GetSelectedTemplateItem

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1519 · function

```
TSharedPtr<FTemplateItem> SProjectDialog::GetSelectedTemplateItem() const
```

AST · строки 1519–1528

```
1521 Объявляет — TArray<TSharedPtr<FTemplateItem>> SelectedItems = TemplateListView->GetSelectedItems();
1522 Если (SelectedItems.Num() > 0)
1524   Возвращает SelectedItems[0]
1527 Возвращает nullptr
```

<a id="sym-1037620"></a>

## SProjectDialog::GetSelectedTemplateDefs

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1530 · function

```
UTemplateProjectDefs * SProjectDialog::GetSelectedTemplateDefs() const
```

AST · строки 1530–1537

```
1532 Если (const TSharedPtr<FTemplateItem> TemplateItem = GetSelectedTemplateItem())
1534   Возвращает bShouldGenerateCode ? TemplateItem->CodeTemplateDefs : TemplateItem->BlueprintTemplateDefs
1536 Возвращает nullptr
```

<a id="sym-1037621"></a>

## SProjectDialog::GetSelectedTemplateDefsVariant

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1539 · function

```
const FTemplateVariant * SProjectDialog::GetSelectedTemplateDefsVariant(FName VariantName) const
```

AST · строки 1539–1543

```
1541 Объявляет — const UTemplateProjectDefs* ProjectDefs = GetSelectedTemplateDefs();
1542 Возвращает ProjectDefs ? ProjectDefs->FindVariant(VariantName) : nullptr
```

<a id="sym-1037622"></a>

## __anon1c1ce79c0d11::MakeSortKey

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1547 · function

```
FString __anon1c1ce79c0d11::MakeSortKey(const FString & TemplateKey)
```

AST · строки 1547–1557

```
1549 Объявляет — FString Output = TemplateKey;
1551 Ветка препроцессора — #if PLATFORM_LINUX
1553   Вызывает Output.RemoveFromStart("/")
1556 Возвращает Output
```

<a id="sym-1037623"></a>

## SProjectDialog::FindTemplateProjects

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1560 · function

```
TMap<FName,TArray<TSharedPtr<FTemplateItem>>> SProjectDialog::FindTemplateProjects()
```

AST · строки 1560–1777

```
1563 Объявляет — TMap<FName, TArray<TSharedPtr<FTemplateItem>>> Templates;
1565 Операция — struct FTemplateFolderMetadata { FString Folder; TWeakPtr<IPlugin> PluginWeak; }
1571 Объявляет — TArray<FTemplateFolderMetadata> TemplateRootFolders;
1574 Вызывает TemplateRootFolders.Add({ FPaths::RootDir() + TEXT("Templates"), nullptr })
1577 Вызывает TemplateRootFolders.Add({ FPaths::EnterpriseDir() + TEXT("Templates"), nullptr })
1580 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetDiscoveredPlugins();
1581 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
1583   Объявляет — FString PluginDirectory = Plugin->GetBaseDir();
1584   Если (!PluginDirectory.IsEmpty())
1586     Объявляет — const FString PluginTemplatesDirectory = FPaths::Combine(*PluginDirectory, TEXT("Templates"));
1588     Если (IFileManager::Get().DirectoryExists(*PluginTemplatesDirectory))
1590       Вызывает TemplateRootFolders.Add({ PluginTemplatesDirectory, Plugin.ToWeakPtr() })
1597 Объявляет — TArray<FTemplateFolderMetadata> AllTemplateFolders;
1598 Перебор — for (const auto& [RootFolder, Plugin] : TemplateRootFolders)
1600   Объявляет — const FString SearchString = RootFolder / TEXT("*");
1601   Объявляет — TArray<FString> TemplateFolders;
1602   Вызывает IFileManager::Get().FindFiles(TemplateFolders, *SearchString, /*Files=*/false, /*Directories=*/true)
1604   Перебор — for (const FString& Folder : TemplateFolders)
1606     Вызывает AllTemplateFolders.Add({ RootFolder / Folder, Plugin })
1610 Объявляет — TArray<TSharedPtr<FTemplateItem>> FoundTemplates;
1613 Перебор — for (const auto& [Folder, Plugin] : AllTemplateFolders)
1615   Объявляет — const FString SearchString = Folder / TEXT("*.") + FProjectDescriptor::GetExtension();
1616   Объявляет — TArray<FString> FoundProjectFiles;
1617   Вызывает IFileManager::Get().FindFiles(FoundProjectFiles, *SearchString, /*Files=*/true, /*Directories=*/false)
1619   Если (FoundProjectFiles.Num() == 0 || !ensure(FoundProjectFiles.Num() == 1))
1621     Переходит к следующей итерации — continue;
1625   Объявляет — UTemplateProjectDefs* TemplateDefs = GameProjectUtils::LoadTemplateDefs(Folder);
1626   Если (TemplateDefs == nullptr)
1628     Переходит к следующей итерации — continue;
1632   Вызывает TemplateDefs->AddToRoot()
1635   Если (TemplateDefs->bAllowProjectCreation == false)
1637     Переходит к следующей итерации — continue;
1640   Объявляет — const FString ProjectFile = Folder / FoundProjectFiles[0];
1643   Объявляет — TArray<FName> TemplateCategoryNames = TemplateDefs->Categories;
1644   Если (TemplateCategoryNames.Num() == 0)
1646     Вызывает TemplateCategoryNames.Add(NewProjectDialogDefs::DefaultCategoryName)
1650   Объявляет — FString TemplateKey = Folder;
1651   Вызывает TemplateKey.RemoveFromEnd("BP")
1653   Объявляет — TSharedPtr<FTemplateItem>* ExistingTemplate = FoundTemplates.FindByPredicate([&TemplateKey](TSharedPtr<FTemplateItem> Item) { return Item->Key == TemplateKey; });
1658   Объявляет — TSharedPtr<FTemplateItem> Template;
1661   Если (ExistingTemplate != nullptr)
1663     Записывает в Template значение *ExistingTemplate
1665   Иначе
1667     Записывает в Template значение MakeShareable(new FTemplateItem())
1670   Если (TemplateDefs->GeneratesCode(Folder))
1672     Записывает в Template->CodeProjectFile значение ProjectFile
1673     Записывает в Template->CodeTemplateDefs значение TemplateDefs
1675   Иначе
1677     Записывает в Template->BlueprintProjectFile значение ProjectFile
1678     Записывает в Template->BlueprintTemplateDefs значение TemplateDefs
1682   Если (ExistingTemplate != nullptr)
1684     Переходит к следующей итерации — continue;
1688   Записывает в Template->Key значение TemplateKey
1691   Записывает в Template->Categories значение TemplateCategoryNames
1692   Записывает в Template->LocalizedDisplayNames значение TemplateDefs->LocalizedDisplayNames
1693   Записывает в Template->LocalizedDescriptions значение TemplateDefs->LocalizedDescriptions
1694   Записывает в Template->ClassTypes значение TemplateDefs->ClassTypes
1695   Записывает в Template->AssetTypes значение TemplateDefs->AssetTypes
1696   Записывает в Template->HiddenSettings значение TemplateDefs->HiddenSettings
1697   Записывает в Template->bIsEnterprise значение TemplateDefs->bIsEnterprise
1698   Записывает в Template->bIsBlankTemplate значение TemplateDefs->bIsBlank
1699   Записывает в Template->bThumbnailAsIcon значение TemplateDefs->bThumbnailAsIcon
1700   Записывает в Template->PluginWeak значение Plugin
1702   Объявляет — const FString ThumbnailPNGFile = (Folder + TEXT("/Media/") + FoundProjectFiles[0]).Replace(TEXT(".uproject"), TEXT(".png"));
1703   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*ThumbnailPNGFile))
1705     Объявляет — const FName BrushName = FName(*ThumbnailPNGFile);
1706     Записывает в Template->Thumbnail значение SetupThumbnailBrush(MakeShared<FSlateDynamicImageBrush>(BrushName, FVector2D(128, 128)))
1709   Объявляет — TSharedPtr<FSlateDynamicImageBrush> PreviewBrush;
1710   Объявляет — const FString PreviewPNGFile = (Folder + TEXT("/Media/") + FoundProjectFiles[0]).Replace(TEXT(".uproject"), TEXT("_Preview.png"));
1711   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*PreviewPNGFile))
1713     Объявляет — const FName BrushName = FName(*PreviewPNGFile);
1714     Записывает в Template->PreviewImage значение MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(512, 256)))
1717   Записывает в Template->SortKey значение TemplateDefs->SortKey
1718   Если (Template->SortKey.IsEmpty())
1720     Записывает в Template->SortKey значение MakeSortKey(TemplateKey)
1723   Вызывает FoundTemplates.Add(Template)
1726 Перебор — for (const TSharedPtr<FTemplateItem>& Template : FoundTemplates)
1728   Перебор — for (const FName& Category : Template->Categories)
1730     Вызывает Templates.FindOrAdd(Category).Add(Template)
1734 Объявляет — TArray<TSharedPtr<FTemplateCategory>> AllTemplateCategories = GetAllTemplateCategories();
1737 Объявляет — TArray<FName> CategoryKeys;
1738 Вызывает Templates.GetKeys(CategoryKeys)
1739 Перебор — for (const FName& CategoryKey : CategoryKeys)
1741   Объявляет — bool bCategoryExists = AllTemplateCategories.ContainsByPredicate([&CategoryKey](const TSharedPtr<FTemplateCategory>& Category) { return Category->Key == CategoryKey; });
1746   Если (!bCategoryExists)
1748     Вызывает UE_LOGF(LogGameProjectGeneration, Warning, "Failed to find category definition named '%ls', it is not defined in any TemplateCategories.ini.", *CategoryKey.ToString())
1754 Объявляет — TSharedPtr<FTemplateItem> BlankTemplate = MakeShareable(new FTemplateItem());
1755 Записывает в BlankTemplate->DisplayNameOverride значение LOCTEXT("BlankProjectName", "Blank")
1756 Записывает в BlankTemplate->DescriptionOverride значение LOCTEXT("BlankProjectDescription", "A clean empty project with no code and default settings.")
1757 Записывает в BlankTemplate->Key значение TEXT("Blank")
1758 Записывает в BlankTemplate->SortKey значение TEXT("_1")
1759 Записывает в BlankTemplate->Thumbnail значение SetupThumbnailBrush(MakeShared<FSlateBrush>(*FAppStyle::GetBrush("GameProjectDialog.BlankProjectThumbnail")))
1760 Записывает в BlankTemplate->PreviewImage значение MakeShareable(new FSlateBrush(*FAppStyle::GetBrush("GameProjectDialog.BlankProjectPreview")))
1761 Записывает в BlankTemplate->BlueprintProjectFile значение TEXT("")
1762 Записывает в BlankTemplate->CodeProjectFile значение TEXT("")
1763 Записывает в BlankTemplate->bIsEnterprise значение false
1764 Записывает в BlankTemplate->bIsBlankTemplate значение true
1766 Перебор — for (const TSharedPtr<FTemplateCategory>& Category : AllTemplateCategories)
1768   Объявляет — const TArray<TSharedPtr<FTemplateItem>>* CategoryEntry = Templates.Find(Category->Key);
1769   Если (CategoryEntry == nullptr)
1771     Вызывает Templates.Add(Category->Key).Add(BlankTemplate)
1776 Возвращает Templates
```

<a id="sym-1037624"></a>

## SProjectDialog::FindTemplateProjects::__anon1c1ce79c0e02

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1654 · function

```
SProjectDialog::FindTemplateProjects::__anon1c1ce79c0e02(TSharedPtr<FTemplateItem> Item)
```

Лямбда AST · строки 1654–1656

```
1653 Захват лямбды — [&TemplateKey]
1655 Возвращает Item->Key == TemplateKey
```

<a id="sym-1037625"></a>

## SProjectDialog::FindTemplateProjects::__anon1c1ce79c0f02

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1742 · function

```
SProjectDialog::FindTemplateProjects::__anon1c1ce79c0f02(const TSharedPtr<FTemplateCategory>& Category)
```

Лямбда AST · строки 1742–1744

```
1741 Захват лямбды — [&CategoryKey]
1743 Возвращает Category->Key == CategoryKey
```

<a id="sym-1037626"></a>

## SProjectDialog::SetDefaultProjectLocation

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1780 · function

```
void SProjectDialog::SetDefaultProjectLocation()
```

AST · строки 1780–1842

```
1782 Объявляет — FString DefaultProjectFilePath;
1785 Перебор — for (const FString& CreatedProjectPath : GetDefault<UEditorSettings>()->CreatedProjectPaths)
1787   Если (IFileManager::Get().DirectoryExists(*CreatedProjectPath))
1789     Записывает в DefaultProjectFilePath значение CreatedProjectPath
1790     Выходит из ближайшего цикла или switch — break;
1794 Если (DefaultProjectFilePath.IsEmpty())
1797   Записывает в DefaultProjectFilePath значение FDesktopPlatformModule::Get()->GetDefaultProjectCreationPath()
1798   Вызывает IFileManager::Get().MakeDirectory(*DefaultProjectFilePath, true)
1801 Если (DefaultProjectFilePath.EndsWith(TEXT("/")))
1803   Вызывает DefaultProjectFilePath.LeftChopInline(1)
1806 Вызывает FPaths::NormalizeFilename(DefaultProjectFilePath)
1807 Вызывает FPaths::MakePlatformFilename(DefaultProjectFilePath)
1808 Объявляет — const FString GenericProjectName = LOCTEXT("DefaultProjectName", "MyProject").ToString();
1809 Объявляет — FString ProjectName = GenericProjectName;
1812 Объявляет — FText FailReason;
1813 Если (!GameProjectUtils::IsValidProjectFileForCreation(DefaultProjectFilePath / ProjectName / ProjectName + TEXT(".") + FProjectDescriptor::GetExtension(), FailReason))
1816   Объявляет — const int MaxSuffix = 1000;
1817   Объявляет — int32 Suffix;
1818   Цикл — for (Suffix = 2; Suffix < MaxSuffix; ++Suffix)
1820     Записывает в ProjectName значение GenericProjectName + FString::Printf(TEXT("%d"), Suffix)
1821     Если (GameProjectUtils::IsValidProjectFileForCreation(DefaultProjectFilePath / ProjectName / ProjectName + TEXT(".") + FProjectDescriptor::GetExtension(), FailReason))
1824       Выходит из ближайшего цикла или switch — break;
1828   Если (Suffix >= MaxSuffix)
1830     Вызывает UE_LOGF(LogGameProjectGeneration, Warning, "Failed to find a suffix for the default project name")
1831     Записывает в ProjectName значение TEXT("")
1835 Если (!DefaultProjectFilePath.IsEmpty())
1837   Записывает в CurrentProjectFileName значение ProjectName
1838   Записывает в CurrentProjectFilePath значение DefaultProjectFilePath
1839   Вызывает FPaths::MakePlatformFilename(CurrentProjectFilePath)
1840   Записывает в LastBrowsePath значение CurrentProjectFilePath
```

<a id="sym-1037627"></a>

## SProjectDialog::SetCurrentMajorCategory

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1844 · function

```
void SProjectDialog::SetCurrentMajorCategory(FName Category)
```

AST · строки 1844–1860

```
1846 Записывает в FilteredTemplateList значение Templates.FindRef(Category)
1849 Вызывает FilteredTemplateList.Sort([](const TSharedPtr<FTemplateItem>& A, const TSharedPtr<FTemplateItem>& B) { return A->SortKey < B->SortKey; })
1853 Если (FilteredTemplateList.Num() > 0)
1855   Вызывает TemplateListView->SetSelection(FilteredTemplateList[0])
1857 Вызывает TemplateListView->RequestListRefresh()
1859 Записывает в ActiveCategory значение Category
```

<a id="sym-1037628"></a>

## SProjectDialog::SetCurrentMajorCategory::__anon1c1ce79c1002

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1849 · function

```
SProjectDialog::SetCurrentMajorCategory::__anon1c1ce79c1002(const TSharedPtr<FTemplateItem>& A, const TSharedPtr<FTemplateItem>& B)
```

Лямбда AST · строки 1849–1851

```
1849 Захват лямбды — []
1850 Возвращает A->SortKey < B->SortKey
```

<a id="sym-1037629"></a>

## SProjectDialog::OnRecentProjectsClicked

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1862 · function

```
FReply SProjectDialog::OnRecentProjectsClicked()
```

AST · строки 1862–1874

```
1864 Записывает в CurrentCategory значение RecentProjectsCategory
1866 Записывает в ActiveCategory значение NAME_None
1868 Вызывает MajorCategoryList->ClearSelection()
1870 Вызывает TemplateAndRecentProjectsSwitcher->SetActiveWidgetIndex(1)
1871 Вызывает PathAreaSwitcher->SetActiveWidgetIndex(1)
1873 Возвращает FReply::Handled()
```

<a id="sym-1037630"></a>

## SProjectDialog::OnLoadMostRecentProjectEditorSettingChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1876 · function

```
void SProjectDialog::OnLoadMostRecentProjectEditorSettingChanged(bool bInAutoLoadOption)
```

AST · строки 1876–1882

```
1878 Если (bLoadMostRecentlyLoadedProject != bInAutoLoadOption)
1880   Записывает в bLoadMostRecentlyLoadedProject значение bInAutoLoadOption
```

<a id="sym-1037631"></a>

## SProjectDialog::IsLoadMostRecentProjectChecked

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1884 · function

```
ECheckBoxState SProjectDialog::IsLoadMostRecentProjectChecked() const
```

Выбирает возвращаемое выражение по условию bLoadMostRecentlyLoadedProject. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1884–1887

```
1886 Возвращает bLoadMostRecentlyLoadedProject ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1037632"></a>

## SProjectDialog::CreateProjectInfo

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1889 · function

```
FProjectInformation SProjectDialog::CreateProjectInfo() const
```

AST · строки 1889–1926

```
1891 Объявляет — TSharedPtr<FTemplateItem> SelectedTemplate = GetSelectedTemplateItem();
1892 Если (!SelectedTemplate.IsValid())
1894   Возвращает FProjectInformation()
1897 Объявляет — FProjectInformation ProjectInfo;
1898 Записывает в ProjectInfo.bShouldGenerateCode значение bShouldGenerateCode
1899 Записывает в ProjectInfo.TemplateFile значение bShouldGenerateCode ? SelectedTemplate->CodeProjectFile : SelectedTemplate->BlueprintProjectFile
1900 Записывает в ProjectInfo.Variant значение SelectedVariantName
1901 Записывает в ProjectInfo.TemplateCategory значение ActiveCategory
1902 Записывает в ProjectInfo.bIsEnterpriseProject значение SelectedTemplate->bIsEnterprise
1903 Записывает в ProjectInfo.bIsBlankTemplate значение SelectedTemplate->bIsBlankTemplate
1905 Объявляет — const TArray<ETemplateSetting>& HiddenSettings = SelectedTemplate->HiddenSettings;
1907 Если (!HiddenSettings.Contains(ETemplateSetting::All))
1909   Если (!HiddenSettings.Contains(ETemplateSetting::HardwareTarget))
1911     Записывает в ProjectInfo.TargetedHardware значение SelectedHardwareClassTarget
1914   Если (!HiddenSettings.Contains(ETemplateSetting::GraphicsPreset))
1916     Записывает в ProjectInfo.DefaultGraphicsPerformance значение SelectedGraphicsPreset
1919   Если (!HiddenSettings.Contains(ETemplateSetting::XR))
1921     Записывает в ProjectInfo.bEnableXR значение bEnableXR
1925 Возвращает MoveTemp(ProjectInfo)
```

<a id="sym-1037633"></a>

## SProjectDialog::CreateProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1928 · function

```
bool SProjectDialog::CreateProject(const FString & ProjectFile)
```

AST · строки 1928–1965

```
1931 Объявляет — TSharedPtr<FTemplateItem> SelectedTemplate = GetSelectedTemplateItem();
1933 Если (!ensure(SelectedTemplate.IsValid()))
1936   Возвращает false
1939 Объявляет — FText FailReason, FailLog;
1941 Объявляет — FProjectInformation ProjectInfo = CreateProjectInfo();
1942 Записывает в ProjectInfo.ProjectFilename значение ProjectFile
1944 Если (!GameProjectUtils::CreateProject(ProjectInfo, FailReason, FailLog))
1946   Вызывает SOutputLogDialog::Open(LOCTEXT("CreateProject", "Create Project"), FailReason, FailLog, FText::GetEmpty())
1947   Возвращает false
1951 Объявляет — FString CreatedProjectPath = FPaths::GetPath(FPaths::GetPath(ProjectFile));
1954 Если (CreatedProjectPath.EndsWith(":"))
1956   Вызывает CreatedProjectPath.AppendChar('/')
1959 Объявляет — UEditorSettings* Settings = GetMutableDefault<UEditorSettings>();
1960 Вызывает Settings->CreatedProjectPaths.Remove(CreatedProjectPath)
1961 Вызывает Settings->CreatedProjectPaths.Insert(CreatedProjectPath, 0)
1962 Вызывает Settings->PostEditChange()
1964 Возвращает true
```

<a id="sym-1037634"></a>

## SProjectDialog::CreateAndOpenProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 1967 · function

```
void SProjectDialog::CreateAndOpenProject()
```

AST · строки 1967–2005

```
1969 Если (!CanCreateProject())
1971   Завершает вызов без значения
1974 Объявляет — FString ProjectFile = GetProjectFilenameWithPath();
1975 Если (!CreateProject(ProjectFile))
1977   Завершает вызов без значения
1980 Если (bShouldGenerateCode)
1984   Если (FApp::IsEngineInstalled())
1986     Если (GameProjectUtils::BuildCodeProject(ProjectFile))
1988       Вызывает OpenCodeIDE(ProjectFile)
1989       Вызывает OpenProject(ProjectFile)
1991     Иначе
1996   Иначе
1998     Вызывает OpenCodeIDE(ProjectFile)
2001 Иначе
2003   Вызывает OpenProject(ProjectFile)
```

<a id="sym-1037635"></a>

## SProjectDialog::OpenProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2007 · function

```
bool SProjectDialog::OpenProject(const FString & ProjectFile)
```

AST · строки 2007–2020

```
2009 Объявляет — FText FailReason;
2010 Если (GameProjectUtils::OpenProject(ProjectFile, FailReason))
2014   Вызывает CloseWindowIfAppropriate()
2015   Возвращает true
2018 Вызывает DisplayError(FailReason)
2019 Возвращает false
```

<a id="sym-1037636"></a>

## SProjectDialog::CloseWindowIfAppropriate

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2022 · function

```
void SProjectDialog::CloseWindowIfAppropriate(bool ForceClose)
```

AST · строки 2022–2033

```
2024 Если (ForceClose || FApp::HasProjectName())
2026   Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
2028   Если (ContainingWindow.IsValid())
2030     Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-1037637"></a>

## SProjectDialog::DisplayError

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2035 · function

```
void SProjectDialog::DisplayError(const FText & ErrorText)
```

AST · строки 2035–2047

```
2037 Объявляет — FString ErrorString = ErrorText.ToString();
2038 Вызывает UE_LOGF(LogGameProjectGeneration, Log, "%ls", *ErrorString)
2039 Если (ErrorString.Contains("\n"))
2041   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorText)
2043 Иначе
2045   Записывает в PersistentGlobalErrorLabelText значение ErrorText
```

<a id="sym-1037638"></a>

## SProjectDialog::DisplayWarning

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2049 · function

```
void SProjectDialog::DisplayWarning(const FText & WarningText)
```

AST · строки 2049–2054

```
2051 Объявляет — FString WarningString = WarningText.ToString();
2052 Вызывает UE_LOGF(LogGameProjectGeneration, Log, "%ls", *WarningString)
2053 Записывает в PersistentGlobalWarningLabelText значение WarningText
```

<a id="sym-1037639"></a>

## SProjectDialog::OpenCodeIDE

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2056 · function

```
bool SProjectDialog::OpenCodeIDE(const FString & ProjectFile)
```

AST с фрагментами · строки 2056–2091

```
2058 Объявляет — FText FailReason;
2060 Ветка препроцессора — #if PLATFORM_MAC
2062   Объявляет — FString Extension = FPaths::GetExtension(ProjectFile);
2063   Объявляет — FString ModernXcodeProjectFile = ProjectFile;
2064   Если (SelectedHardwareClassTarget == EHardwareClass::Desktop)
2066     Вызывает ModernXcodeProjectFile.RemoveFromEnd(TEXT(".") + Extension)
2067     Обновляет ModernXcodeProjectFile операцией += с TEXT(" (Mac).") + Extension
2069   Иначе
2069     Если (SelectedHardwareClassTarget == EHardwareClass::Mobile)
2071       Вызывает ModernXcodeProjectFile.RemoveFromEnd(TEXT(".") + Extension)
2072       Обновляет ModernXcodeProjectFile операцией += с TEXT(" (IOS).") + Extension
2076 Фрагмент с неоднозначным синтаксисом — if (
2077 Ветка препроцессора — #if PLATFORM_MAC
2078   Фрагмент с неоднозначным синтаксисом — GameProjectUtils::OpenCodeIDE(ModernXcodeProjectFile, FailReason) || // if modern failed, try again with legacy project name #endif GameProjectUtils::OpenCodeIDE(ProjectFile, FailReason))
2085   Вызывает CloseWindowIfAppropriate(true)
2086   Возвращает true
2089   Вызывает DisplayError(FailReason)
2090   Возвращает false
```

<a id="sym-1037640"></a>

## SProjectDialog::GetAllTemplateCategories

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2094 · function

```
TArray<TSharedPtr<FTemplateCategory>> SProjectDialog::GetAllTemplateCategories()
```

AST · строки 2094–2118

```
2096 Объявляет — TArray<TSharedPtr<FTemplateCategory>> AllTemplateCategories;
2097 Вызывает FGameProjectGenerationModule::Get().GetAllTemplateCategories(AllTemplateCategories)
2099 Если (AllTemplateCategories.Num() == 0)
2101   Объявляет — static const FName BrushName = *(FAppStyle::Get().GetContentRootDir() / TEXT("/Starship/Projects/") / TEXT("CustomTemplate_2x.png"));
2103   Если (!CustomTemplateBrush)
2105     Записывает в CustomTemplateBrush значение SetupThumbnailBrush(MakeShared<FSlateDynamicImageBrush>(BrushName, FVector2D(300, 100)))
2108   Объявляет — TSharedPtr<FTemplateCategory> DefaultCategory = MakeShared<FTemplateCategory>();
2109   Записывает в DefaultCategory->Key значение NewProjectDialogDefs::BlankCategoryKey
2110   Записывает в DefaultCategory->DisplayNameOverride значение LOCTEXT("ProjectDialog_DefaultCategoryName", "Blank Project")
2111   Записывает в DefaultCategory->DescriptionOverride значение LOCTEXT("ProjectDialog_DefaultCategoryDescription", "Create a new blank Unreal project.")
2112   Записывает в DefaultCategory->Icon значение CustomTemplateBrush
2114   Вызывает AllTemplateCategories.Add(DefaultCategory)
2117 Возвращает AllTemplateCategories
```

<a id="sym-1037641"></a>

## SProjectDialog::GetGlobalErrorLabelText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2122 · function

```
FText SProjectDialog::GetGlobalErrorLabelText() const
```

AST · строки 2122–2135

```
2124 Если (!PersistentGlobalErrorLabelText.IsEmpty())
2126   Возвращает PersistentGlobalErrorLabelText
2129 Если (!bLastGlobalValidityCheckSuccessful)
2131   Возвращает LastGlobalValidityErrorText
2134 Возвращает FText::GetEmpty()
```

<a id="sym-1037642"></a>

## SProjectDialog::GetGlobalWarningLabelText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2137 · function

```
FText SProjectDialog::GetGlobalWarningLabelText() const
```

AST · строки 2137–2140

```
2139 Возвращает PersistentGlobalWarningLabelText
```

<a id="sym-1037643"></a>

## SProjectDialog::GetNameAndLocationValidityErrorText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2142 · function

```
FText SProjectDialog::GetNameAndLocationValidityErrorText() const
```

AST · строки 2142–2150

```
2144 Если (GetGlobalErrorLabelText().IsEmpty())
2146   Возвращает bLastNameAndLocationValidityCheckSuccessful == false ? LastNameAndLocationValidityErrorText : FText::GetEmpty()
2149 Возвращает FText::GetEmpty()
```

<a id="sym-1037644"></a>

## SProjectDialog::GetCreateButtonVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2152 · function

```
EVisibility SProjectDialog::GetCreateButtonVisibility() const
```

AST · строки 2152–2155

```
2154 Возвращает IsCompilerRequired() && !FSourceCodeNavigation::IsCompilerAvailable() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1037645"></a>

## SProjectDialog::GetSuggestedIDEButtonVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2157 · function

```
EVisibility SProjectDialog::GetSuggestedIDEButtonVisibility() const
```

AST · строки 2157–2160

```
2159 Возвращает IsCompilerRequired() && !FSourceCodeNavigation::IsCompilerAvailable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037646"></a>

## SProjectDialog::GetDisableIDEButtonVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2163 · function

```
EVisibility SProjectDialog::GetDisableIDEButtonVisibility() const
```

AST · строки 2163–2171

```
2165 Если (GetSuggestedIDEButtonVisibility() == EVisibility::Visible && !IsIDERequired())
2167   Возвращает EVisibility::Visible
2170 Возвращает EVisibility::Collapsed
```

<a id="sym-1037647"></a>

## SProjectDialog::GetSelectedTemplatePreviewImage

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2173 · function

```
const FSlateBrush * SProjectDialog::GetSelectedTemplatePreviewImage() const
```

AST · строки 2173–2177

```
2175 Объявляет — TSharedPtr<FSlateBrush> PreviewImage = GetSelectedTemplateProperty(&FTemplateItem::PreviewImage);
2176 Возвращает PreviewImage.IsValid() ? PreviewImage.Get() : nullptr
```

<a id="sym-1037648"></a>

## SProjectDialog::GetCurrentProjectFilePath

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2180 · function

```
FText SProjectDialog::GetCurrentProjectFilePath() const
```

AST · строки 2180–2183

```
2182 Возвращает PathAreaSwitcher && PathAreaSwitcher->GetActiveWidgetIndex() == 1 ? FText::FromString(ProjectBrowser->GetSelectedProjectFile()) : FText::FromString(CurrentProjectFilePath)
```

<a id="sym-1037649"></a>

## SProjectDialog::OnCurrentProjectFilePathChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2185 · function

```
void SProjectDialog::OnCurrentProjectFilePathChanged(const FText & InValue)
```

AST · строки 2185–2190

```
2187 Записывает в CurrentProjectFilePath значение InValue.ToString()
2188 Вызывает FPaths::MakePlatformFilename(CurrentProjectFilePath)
2189 Вызывает UpdateProjectFileValidity()
```

<a id="sym-1037650"></a>

## SProjectDialog::OnCurrentProjectFileNameChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2192 · function

```
void SProjectDialog::OnCurrentProjectFileNameChanged(const FText & InValue)
```

AST · строки 2192–2196

```
2194 Записывает в CurrentProjectFileName значение InValue.ToString()
2195 Вызывает UpdateProjectFileValidity()
```

<a id="sym-1037651"></a>

## SProjectDialog::GetCurrentProjectFileName

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2198 · function

```
FText SProjectDialog::GetCurrentProjectFileName() const
```

AST · строки 2198–2201

```
2200 Возвращает PathAreaSwitcher && PathAreaSwitcher->GetActiveWidgetIndex() == 1 ? ProjectBrowser->GetSelectedProjectName() : FText::FromString(CurrentProjectFileName)
```

<a id="sym-1037652"></a>

## SProjectDialog::HandlePathBrowseButtonClicked

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2203 · function

```
FReply SProjectDialog::HandlePathBrowseButtonClicked()
```

AST · строки 2203–2231

```
2205 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2206 Если (DesktopPlatform)
2208   Объявляет — FString FolderName;
2209   Объявляет — const FString Title = LOCTEXT("NewProjectBrowseTitle", "Choose a project location").ToString();
2210   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, LastBrowsePath, FolderName );
2217   Если (bFolderSelected)
2219     Если (!FolderName.EndsWith(TEXT("/")))
2221       Обновляет FolderName операцией += с TEXT("/")
2224     Вызывает FPaths::MakePlatformFilename(FolderName)
2225     Записывает в LastBrowsePath значение FolderName
2226     Записывает в CurrentProjectFilePath значение FolderName
2230 Возвращает FReply::Handled()
```

<a id="sym-1037653"></a>

## SProjectDialog::IsCompilerRequired

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2233 · function

```
bool SProjectDialog::IsCompilerRequired() const
```

AST · строки 2233–2243

```
2235 Объявляет — TSharedPtr<FTemplateItem> SelectedTemplate = GetSelectedTemplateItem();
2237 Если (SelectedTemplate.IsValid())
2239   Возвращает bShouldGenerateCode && !SelectedTemplate->CodeProjectFile.IsEmpty()
2242 Возвращает false
```

<a id="sym-1037654"></a>

## SProjectDialog::IsIDERequired

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2246 · function

```
bool SProjectDialog::IsIDERequired() const
```

AST · строки 2246–2253

```
2248 Ветка препроцессора — #if PLATFORM_LINUX
2249   Возвращает false
2250   Ветка препроцессора — #else
2251     Возвращает true
```

<a id="sym-1037655"></a>

## SProjectDialog::GetProjectSettingsVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2255 · function

```
EVisibility SProjectDialog::GetProjectSettingsVisibility() const
```

AST · строки 2255–2259

```
2257 Объявляет — const TArray<ETemplateSetting>& HiddenSettings = GetSelectedTemplateProperty(&FTemplateItem::HiddenSettings);
2258 Возвращает HiddenSettings.Contains(ETemplateSetting::All) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1037656"></a>

## SProjectDialog::GetSelectedTemplateClassVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2261 · function

```
EVisibility SProjectDialog::GetSelectedTemplateClassVisibility() const
```

AST · строки 2261–2264

```
2263 Возвращает GetSelectedTemplateProperty(&FTemplateItem::ClassTypes).IsEmpty() == false ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037657"></a>

## SProjectDialog::GetSelectedTemplateAssetTypes

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2266 · function

```
FText SProjectDialog::GetSelectedTemplateAssetTypes() const
```

AST · строки 2266–2269

```
2268 Возвращает FText::FromString(GetSelectedTemplateProperty(&FTemplateItem::AssetTypes))
```

<a id="sym-1037658"></a>

## SProjectDialog::GetSelectedTemplateClassTypes

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2271 · function

```
FText SProjectDialog::GetSelectedTemplateClassTypes() const
```

AST · строки 2271–2274

```
2273 Возвращает FText::FromString(GetSelectedTemplateProperty(&FTemplateItem::ClassTypes))
```

<a id="sym-1037659"></a>

## SProjectDialog::GetSelectedTemplateAssetVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2276 · function

```
EVisibility SProjectDialog::GetSelectedTemplateAssetVisibility() const
```

AST · строки 2276–2279

```
2278 Возвращает GetSelectedTemplateProperty(&FTemplateItem::AssetTypes).IsEmpty() == false ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1037660"></a>

## SProjectDialog::GetProjectFilenameWithPath

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2281 · function

```
FString SProjectDialog::GetProjectFilenameWithPath() const
```

AST · строки 2281–2297

```
2283 Если (CurrentProjectFilePath.IsEmpty())
2286   Возвращает TEXT("")
2288 Иначе
2290   Объявляет — const FString ProjectName = CurrentProjectFileName;
2291   Объявляет — const FString ProjectPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*CurrentProjectFilePath);
2292   Объявляет — const FString Filename = ProjectName + TEXT(".") + FProjectDescriptor::GetExtension();
2293   Объявляет — FString ProjectFilename = FPaths::Combine(*ProjectPath, *ProjectName, *Filename);
2294   Вызывает FPaths::MakePlatformFilename(ProjectFilename)
2295   Возвращает ProjectFilename
```

<a id="sym-1037661"></a>

## SProjectDialog::UpdateProjectFileValidity

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2299 · function

```
void SProjectDialog::UpdateProjectFileValidity()
```

AST · строки 2299–2372

```
2303 Записывает в bLastGlobalValidityCheckSuccessful значение true
2306 Если (TSharedPtr<FTemplateItem> SelectedTemplate = GetSelectedTemplateItem(); !SelectedTemplate.IsValid())
2308   Записывает в bLastGlobalValidityCheckSuccessful значение false
2309   Записывает в LastGlobalValidityErrorText значение LOCTEXT("NoTemplateSelected", "No Template Selected")
2311 Иначе
2313   Если (IsCompilerRequired())
2315     Если (!FSourceCodeNavigation::IsCompilerAvailable())
2317       Записывает в bLastGlobalValidityCheckSuccessful значение false
2319       Если (IsIDERequired())
2321         Записывает в LastGlobalValidityErrorText значение FText::Format(LOCTEXT("NoCompilerFoundProjectDialog", "No compiler was found. In order to use a C++ template, you must first install {0}."), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())
2323       Иначе
2325         Записывает в LastGlobalValidityErrorText значение FText::Format(LOCTEXT("MissingIDEProjectDialog", "Your IDE {0} is missing or incorrectly configured, please consider using {1}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE(), FSourceCodeNavigation::GetSuggestedSourceCodeIDE())
2329     Иначе
2329       Если (!FDesktopPlatformModule::Get()->IsUnrealBuildToolAvailable())
2331         Записывает в bLastGlobalValidityCheckSuccessful значение false
2332         Записывает в LastGlobalValidityErrorText значение LOCTEXT("UBTNotFound", "Engine source code was not found. In order to use a C++ template, you must have engine source code in Engine/Source.")
2340 Записывает в bLastNameAndLocationValidityCheckSuccessful значение true
2342 Если (!FPlatformMisc::IsValidAbsolutePathFormat(CurrentProjectFilePath))
2344   Записывает в bLastNameAndLocationValidityCheckSuccessful значение false
2345   Записывает в LastNameAndLocationValidityErrorText значение LOCTEXT("InvalidFolderPath", "The folder path is invalid")
2347 Иначе
2349   Объявляет — FText FailReason;
2350   Если (!GameProjectUtils::IsValidProjectFileForCreation(GetProjectFilenameWithPath(), FailReason))
2352     Записывает в bLastNameAndLocationValidityCheckSuccessful значение false
2353     Записывает в LastNameAndLocationValidityErrorText значение FailReason
2357 Если (CurrentProjectFileName.Contains(TEXT("/")) || CurrentProjectFileName.Contains(TEXT("\\")))
2359   Записывает в bLastNameAndLocationValidityCheckSuccessful значение false
2360   Записывает в LastNameAndLocationValidityErrorText значение LOCTEXT("SlashOrBackslashInProjectName", "The project name may not contain a slash or backslash")
2362 Иначе
2364   Объявляет — FText FailReason;
2365   Если (!GameProjectUtils::IsValidProjectFileForCreation(GetProjectFilenameWithPath(), FailReason))
2367     Записывает в bLastNameAndLocationValidityCheckSuccessful значение false
2368     Записывает в LastNameAndLocationValidityErrorText значение FailReason
```

<a id="sym-1037662"></a>

## SProjectDialog::UpdateTemplateTrustWarning

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2374 · function

```
void SProjectDialog::UpdateTemplateTrustWarning()
```

AST · строки 2374–2386

```
2376 Если (TSharedPtr<FTemplateItem> SelectedTemplate = GetSelectedTemplateItem(); SelectedTemplate.IsValid() && SelectedTemplate->PluginWeak != nullptr)
2378   Если (const TSharedPtr<IPlugin> Plugin = SelectedTemplate->PluginWeak.Pin(); !Plugin->IsEnabled())
2380     Вызывает DisplayWarning(LOCTEXT("WarnNotEnabledTrust", "This template comes from a plugin that is not enabled by default. Make sure you trust the authors."))
2381     Завершает вызов без значения
2385 Записывает в PersistentGlobalWarningLabelText значение FText::GetEmpty()
```

<a id="sym-1037663"></a>

## SProjectDialog::OnMajorTemplateCategorySelectionChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2388 · function

```
void SProjectDialog::OnMajorTemplateCategorySelectionChanged(TSharedPtr<FTemplateCategory> Item,ESelectInfo::Type SelectType)
```

AST · строки 2388–2399

```
2390 Если (Item.IsValid())
2392   Записывает в CurrentCategory значение Item
2394   Вызывает SetCurrentMajorCategory(Item->Key)
2396   Вызывает TemplateAndRecentProjectsSwitcher->SetActiveWidgetIndex(0)
2397   Вызывает PathAreaSwitcher->SetActiveWidgetIndex(0)
```

<a id="sym-1037664"></a>

## SProjectDialog::ConstructMajorCategoryTableRow

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2401 · function

```
TSharedRef<ITableRow> SProjectDialog::ConstructMajorCategoryTableRow(TSharedPtr<FTemplateCategory> Item,const TSharedRef<STableViewBase> & TableView)
```

AST · строки 2401–2418

```
2403 Объявляет — TWeakPtr<FTemplateCategory> CurrentItem = Item;
2405 Объявляет — TSharedRef<STableRow<TSharedPtr<FTemplateCategory>>> Row = SNew(STableRow<TSharedPtr<FTemplateCategory>>, TableView) .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .ShowSelection(false) .Padding(2.0f);
2410 Объявляет — TWeakPtr<STableRow<TSharedPtr<FTemplateCategory>>> RowWeakPtr = Row;
2412 Вызывает Row->SetContent( SNew(SMajorCategoryTile, Item) .IsSelected_Lambda([CurrentItem, this]() { return CurrentItem == CurrentCategory; }) )
2417 Возвращает Row
```

<a id="sym-1037665"></a>

## SProjectDialog::ConstructMajorCategoryTableRow::__anon1c1ce79c1102

Source/Editor/GameProjectGeneration/Private/SProjectDialog.cpp, строка 2414 · function

```
SProjectDialog::ConstructMajorCategoryTableRow::__anon1c1ce79c1102()
```

Лямбда AST · строки 2414–2414

```
2414 Захват лямбды — [CurrentItem, this]
2414 Возвращает CurrentItem == CurrentCategory
```

<a id="sym-1037666"></a>

## SProjectDialog::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 56 · function

```
SProjectDialog::SLATE_BEGIN_ARGS(SProjectDialog)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1037667"></a>

## SProjectDialog::SLATE_END_ARGS

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 57 · prototype

```
SProjectDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1037668"></a>

## SProjectDialog::~SProjectDialog

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 62 · prototype

```
SProjectDialog::~SProjectDialog()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037591)

<a id="sym-1037669"></a>

## SProjectDialog::FindTemplateProjects

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 65 · prototype

```
TMap<FName,TArray<TSharedPtr<FTemplateItem>>> SProjectDialog::FindTemplateProjects()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037623)

Комментарий исходника

```
@returns All templates found on disk
```

<a id="sym-1037670"></a>

## SProjectDialog::GetSelectedTemplateItem

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 69 · prototype

```
TSharedPtr<FTemplateItem> SProjectDialog::GetSelectedTemplateItem() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037619)

Комментарий исходника

```
Accessor for the currently selected template item
```

<a id="sym-1037671"></a>

## SProjectDialog::GetSelectedTemplateDefs

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 72 · prototype

```
UTemplateProjectDefs * SProjectDialog::GetSelectedTemplateDefs() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037620)

Комментарий исходника

```
Accessor for the TemplateDefs of the currently selected template item. Will return either the BP or CPP version based on bShouldGenerateCode
```

<a id="sym-1037672"></a>

## SProjectDialog::GetSelectedTemplateDefsVariant

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 74 · function

```
const FTemplateVariant * SProjectDialog::GetSelectedTemplateDefsVariant() const
```

Возвращает результат GetSelectedTemplateDefsVariant с аргументами SelectedVariantName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает GetSelectedTemplateDefsVariant(SelectedVariantName)
```

<a id="sym-1037673"></a>

## SProjectDialog::GetSelectedTemplateDefsVariant

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 79 · prototype

```
const FTemplateVariant * SProjectDialog::GetSelectedTemplateDefsVariant(FName VariantName) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037621)

Комментарий исходника

```
Accessor for the Variant with the given name for the currently selected TemplateDefs (see GetSelectedTemplateDefs). Returns null if not found
```

<a id="sym-1037674"></a>

## SProjectDialog::GetSelectedTemplateProperty

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 84 · function

```
T SProjectDialog::GetSelectedTemplateProperty(T FTemplateItem::* Prop) const
```

AST · строки 84–93

```
86 Объявляет — TSharedPtr<FTemplateItem> SelectedItem = GetSelectedTemplateItem();
87 Если (SelectedItem.IsValid())
89   Возвращает (*SelectedItem).*Prop
92 Возвращает T()
```

<a id="sym-1037675"></a>

## SProjectDialog::OnMajorTemplateCategorySelectionChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 95 · prototype

```
void SProjectDialog::OnMajorTemplateCategorySelectionChanged(TSharedPtr<FTemplateCategory> Item,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037663)

<a id="sym-1037676"></a>

## SProjectDialog::ConstructMajorCategoryTableRow

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 96 · prototype

```
TSharedRef<ITableRow> SProjectDialog::ConstructMajorCategoryTableRow(TSharedPtr<FTemplateCategory> Item,const TSharedRef<STableViewBase> & TableView)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037664)

<a id="sym-1037677"></a>

## SProjectDialog::PopulateTemplateCategories

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 98 · prototype

```
void SProjectDialog::PopulateTemplateCategories()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037592)

<a id="sym-1037678"></a>

## SProjectDialog::OnCurrentProjectFilePathChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 101 · prototype

```
void SProjectDialog::OnCurrentProjectFilePathChanged(const FText & InValue)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037649)

Комментарий исходника

```
Handler for when the project path string was changed
```

<a id="sym-1037679"></a>

## SProjectDialog::OnCurrentProjectFileNameChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 104 · prototype

```
void SProjectDialog::OnCurrentProjectFileNameChanged(const FText & InValue)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037650)

Комментарий исходника

```
Handler for when the project name string was changed
```

<a id="sym-1037680"></a>

## SProjectDialog::HandlePathBrowseButtonClicked

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 106 · prototype

```
FReply SProjectDialog::HandlePathBrowseButtonClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037652)

<a id="sym-1037681"></a>

## SProjectDialog::UpdateProjectFileValidity

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 109 · prototype

```
void SProjectDialog::UpdateProjectFileValidity()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037661)

Комментарий исходника

```
Checks the current project path an name for validity and updates cached values accordingly
```

<a id="sym-1037682"></a>

## SProjectDialog::UpdateTemplateTrustWarning

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 112 · prototype

```
void SProjectDialog::UpdateTemplateTrustWarning()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037662)

Комментарий исходника

```
Checks if the currently selected template is from a plugin that is not enabled and updates the warning message accordingly
```

<a id="sym-1037683"></a>

## SProjectDialog::IsCompilerRequired

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 115 · prototype

```
bool SProjectDialog::IsCompilerRequired() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037653)

Комментарий исходника

```
Returns true if we have a code template selected
```

<a id="sym-1037684"></a>

## SProjectDialog::IsIDERequired

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 117 · prototype

```
bool SProjectDialog::IsIDERequired() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037654)

<a id="sym-1037685"></a>

## SProjectDialog::GetProjectSettingsVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 119 · prototype

```
EVisibility SProjectDialog::GetProjectSettingsVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037655)

<a id="sym-1037686"></a>

## SProjectDialog::GetSelectedTemplateClassVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 122 · prototype

```
EVisibility SProjectDialog::GetSelectedTemplateClassVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037656)

Комментарий исходника

```
Get a visibility of the class types display. If the string is empty this return Collapsed otherwise it will return Visible
```

<a id="sym-1037687"></a>

## SProjectDialog::GetSelectedTemplateAssetVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 125 · prototype

```
EVisibility SProjectDialog::GetSelectedTemplateAssetVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037659)

Комментарий исходника

```
Get a visibility of the asset types display. If the string is empty this return Collapsed otherwise it will return Visible
```

<a id="sym-1037688"></a>

## SProjectDialog::GetGlobalErrorVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 127 · function

```
EVisibility SProjectDialog::GetGlobalErrorVisibility() const
```

AST · строки 127–127

```
127 Возвращает GetGlobalErrorLabelText().IsEmpty() ? EVisibility::Hidden : EVisibility::HitTestInvisible
```

<a id="sym-1037689"></a>

## SProjectDialog::GetGlobalWarningVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 129 · function

```
EVisibility SProjectDialog::GetGlobalWarningVisibility() const
```

AST · строки 129–129

```
129 Возвращает PersistentGlobalWarningLabelText.IsEmpty() ? EVisibility::Hidden : EVisibility::HitTestInvisible
```

<a id="sym-1037690"></a>

## SProjectDialog::GetCreateButtonVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 131 · prototype

```
EVisibility SProjectDialog::GetCreateButtonVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037644)

<a id="sym-1037691"></a>

## SProjectDialog::GetSuggestedIDEButtonVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 133 · prototype

```
EVisibility SProjectDialog::GetSuggestedIDEButtonVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037645)

<a id="sym-1037692"></a>

## SProjectDialog::GetDisableIDEButtonVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 135 · prototype

```
EVisibility SProjectDialog::GetDisableIDEButtonVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037646)

<a id="sym-1037693"></a>

## SProjectDialog::GetCurrentProjectFileName

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 138 · prototype

```
FText SProjectDialog::GetCurrentProjectFileName() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037651)

Комментарий исходника

```
Accessor for the project name text
```

<a id="sym-1037694"></a>

## SProjectDialog::GetCurrentProjectFilePath

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 141 · prototype

```
FText SProjectDialog::GetCurrentProjectFilePath() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037648)

Комментарий исходника

```
Accessor for the project path text
```

<a id="sym-1037695"></a>

## SProjectDialog::GetSelectedTemplateAssetTypes

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 144 · prototype

```
FText SProjectDialog::GetSelectedTemplateAssetTypes() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037657)

Комментарий исходника

```
Get a visibility of the asset types display. If the string is empty this return Collapsed otherwise it will return Visible
```

<a id="sym-1037696"></a>

## SProjectDialog::GetSelectedTemplateClassTypes

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 147 · prototype

```
FText SProjectDialog::GetSelectedTemplateClassTypes() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037658)

Комментарий исходника

```
Get a string that details the class types referenced in the selected template
```

<a id="sym-1037697"></a>

## SProjectDialog::GetGlobalErrorLabelText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 149 · prototype

```
FText SProjectDialog::GetGlobalErrorLabelText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037641)

<a id="sym-1037698"></a>

## SProjectDialog::GetGlobalWarningLabelText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 151 · prototype

```
FText SProjectDialog::GetGlobalWarningLabelText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037642)

<a id="sym-1037699"></a>

## SProjectDialog::GetNameAndLocationValidityErrorText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 153 · prototype

```
FText SProjectDialog::GetNameAndLocationValidityErrorText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037643)

<a id="sym-1037700"></a>

## SProjectDialog::GetProjectFilenameWithPath

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 156 · prototype

```
FString SProjectDialog::GetProjectFilenameWithPath() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037660)

Комментарий исходника

```
Gets the assembled project filename with path
```

<a id="sym-1037701"></a>

## SProjectDialog::MakeNewProjectDialogButtons

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 158 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeNewProjectDialogButtons()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037593)

<a id="sym-1037702"></a>

## SProjectDialog::MakeOpenProjectDialogButtons

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 160 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeOpenProjectDialogButtons()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037595)

<a id="sym-1037703"></a>

## SProjectDialog::MakeTemplateProjectView

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 162 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeTemplateProjectView()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037596)

<a id="sym-1037704"></a>

## SProjectDialog::MakeRecentProjectsView

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 164 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeRecentProjectsView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1037705"></a>

## SProjectDialog::MakeHybridView

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 166 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeHybridView(EProjectDialogModeMode Mode)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037599)

<a id="sym-1037706"></a>

## SProjectDialog::MakeProjectOptionsWidget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 168 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeProjectOptionsWidget()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037600)

<a id="sym-1037707"></a>

## SProjectDialog::MakePluginInformationWidget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 170 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakePluginInformationWidget()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037601)

<a id="sym-1037708"></a>

## SProjectDialog::MakeRecentProjectsTile

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 172 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeRecentProjectsTile()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037602)

<a id="sym-1037709"></a>

## SProjectDialog::MakeNewProjectPathArea

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 174 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeNewProjectPathArea()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037604)

<a id="sym-1037710"></a>

## SProjectDialog::MakeOpenProjectPathArea

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 176 · prototype

```
TSharedRef<SWidget> SProjectDialog::MakeOpenProjectPathArea()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037605)

<a id="sym-1037711"></a>

## SProjectDialog::GetSelectedTemplatePreviewImage

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 179 · prototype

```
const FSlateBrush * SProjectDialog::GetSelectedTemplatePreviewImage() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037647)

Комментарий исходника

```
Get the images for the selected template preview and category
```

<a id="sym-1037712"></a>

## SProjectDialog::CanCreateProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 181 · prototype

```
bool SProjectDialog::CanCreateProject() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037606)

<a id="sym-1037713"></a>

## SProjectDialog::OnCancel

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 183 · prototype

```
FReply SProjectDialog::OnCancel() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037607)

<a id="sym-1037714"></a>

## SProjectDialog::OnGetBlueprintOrCppIndex

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 185 · function

```
int32 SProjectDialog::OnGetBlueprintOrCppIndex() const
```

Выбирает возвращаемое выражение по условию bShouldGenerateCode. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 185–185

```
185 Возвращает bShouldGenerateCode ? 1 : 0
```

<a id="sym-1037715"></a>

## SProjectDialog::OnSetBlueprintOrCppIndex

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 186 · prototype

```
void SProjectDialog::OnSetBlueprintOrCppIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037608)

<a id="sym-1037716"></a>

## SProjectDialog::SetHardwareClassTarget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 188 · prototype

```
void SProjectDialog::SetHardwareClassTarget(EHardwareClass InHardwareClass)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037609)

<a id="sym-1037717"></a>

## SProjectDialog::GetHardwareClassTarget

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 189 · function

```
EHardwareClass SProjectDialog::GetHardwareClassTarget() const
```

AST · строки 189–189

```
189 Возвращает SelectedHardwareClassTarget
```

<a id="sym-1037718"></a>

## SProjectDialog::SetGraphicsPreset

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 191 · prototype

```
void SProjectDialog::SetGraphicsPreset(EGraphicsPreset InGraphicsPreset)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037610)

<a id="sym-1037719"></a>

## SProjectDialog::GetGraphicsPreset

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 192 · function

```
EGraphicsPreset SProjectDialog::GetGraphicsPreset() const
```

AST · строки 192–192

```
192 Возвращает SelectedGraphicsPreset
```

<a id="sym-1037720"></a>

## SProjectDialog::ResetVariants

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 194 · prototype

```
void SProjectDialog::ResetVariants()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037616)

<a id="sym-1037721"></a>

## SProjectDialog::GetVariantsVisibility

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 195 · prototype

```
EVisibility SProjectDialog::GetVariantsVisibility() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037611)

<a id="sym-1037722"></a>

## SProjectDialog::GetVariantsDropdownContent

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 196 · prototype

```
TSharedRef<SWidget> SProjectDialog::GetVariantsDropdownContent()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037612)

<a id="sym-1037723"></a>

## SProjectDialog::GetVariantsButtonText

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 197 · prototype

```
FText SProjectDialog::GetVariantsButtonText() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037614)

<a id="sym-1037724"></a>

## SProjectDialog::GetVariantsButtonTooltip

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 198 · prototype

```
FText SProjectDialog::GetVariantsButtonTooltip() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037615)

<a id="sym-1037725"></a>

## SProjectDialog::HandleTemplateListViewSelectionChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 201 · prototype

```
void SProjectDialog::HandleTemplateListViewSelectionChanged(TSharedPtr<FTemplateItem> TemplateItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037618)

Комментарий исходника

```
Handler for when the selection changes in the template list
```

<a id="sym-1037726"></a>

## SProjectDialog::SetDefaultProjectLocation

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 203 · prototype

```
void SProjectDialog::SetDefaultProjectLocation()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037626)

<a id="sym-1037727"></a>

## SProjectDialog::SetCurrentMajorCategory

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 205 · prototype

```
void SProjectDialog::SetCurrentMajorCategory(FName Category)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037627)

<a id="sym-1037728"></a>

## SProjectDialog::OnRecentProjectsClicked

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 207 · prototype

```
FReply SProjectDialog::OnRecentProjectsClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037629)

<a id="sym-1037729"></a>

## SProjectDialog::OnLoadMostRecentProjectEditorSettingChanged

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 210 · prototype

```
void SProjectDialog::OnLoadMostRecentProjectEditorSettingChanged(bool bInAutoLoadOption)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037630)

Комментарий исходника

```
Called from the editor setting when bLoadTheMostRecentlyLoadedProjectAtStartup change to sync it
```

<a id="sym-1037730"></a>

## SProjectDialog::IsLoadMostRecentProjectChecked

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 213 · prototype

```
ECheckBoxState SProjectDialog::IsLoadMostRecentProjectChecked() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037631)

Комментарий исходника

```
Checked if it should load the most recent project, unchecked otherwise
```

<a id="sym-1037731"></a>

## SProjectDialog::CreateProjectInfo

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 215 · prototype

```
FProjectInformation SProjectDialog::CreateProjectInfo() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037632)

<a id="sym-1037732"></a>

## SProjectDialog::CreateProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 216 · prototype

```
bool SProjectDialog::CreateProject(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037633)

<a id="sym-1037733"></a>

## SProjectDialog::CreateAndOpenProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 217 · prototype

```
void SProjectDialog::CreateAndOpenProject()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037634)

<a id="sym-1037734"></a>

## SProjectDialog::OpenProject

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 218 · prototype

```
bool SProjectDialog::OpenProject(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037635)

<a id="sym-1037735"></a>

## SProjectDialog::OpenCodeIDE

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 219 · prototype

```
bool SProjectDialog::OpenCodeIDE(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037639)

<a id="sym-1037736"></a>

## SProjectDialog::CloseWindowIfAppropriate

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 220 · prototype

```
void SProjectDialog::CloseWindowIfAppropriate(bool ForceClose=false)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037636)

<a id="sym-1037737"></a>

## SProjectDialog::DisplayError

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 221 · prototype

```
void SProjectDialog::DisplayError(const FText & ErrorText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037637)

<a id="sym-1037738"></a>

## SProjectDialog::DisplayWarning

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 222 · prototype

```
void SProjectDialog::DisplayWarning(const FText & WarningText)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037638)

<a id="sym-1037739"></a>

## SProjectDialog::GetAllTemplateCategories

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 225 · prototype

```
TArray<TSharedPtr<FTemplateCategory>> SProjectDialog::GetAllTemplateCategories()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037640)

<a id="sym-1037740"></a>

## SProjectDialog::SetupThumbnailBrush

Source/Editor/GameProjectGeneration/Private/SProjectDialog.h, строка 226 · prototype

```
TSharedRef<FSlateBrush> SProjectDialog::SetupThumbnailBrush(TSharedRef<FSlateBrush> ThumbnailBrush)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037588)

<a id="sym-1037741"></a>

## SVerbChoiceDialog::ShowModal

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 33 · function

```
int32 SVerbChoiceDialog::ShowModal(const FText & InTitle,const FText & InText,const TArray<FText> & InButtons)
```

AST · строки 33–37

```
35 Объявляет — TArray<FText> Hyperlinks;
36 Возвращает ShowModal(InTitle, InText, Hyperlinks, InButtons)
```

<a id="sym-1037742"></a>

## SVerbChoiceDialog::ShowModal

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 39 · function

```
int32 SVerbChoiceDialog::ShowModal(const FText & InTitle,const FText & InMessage,const TArray<FText> & InHyperlinks,const TArray<FText> & InButtons)
```

AST · строки 39–61

```
41 Объявляет — TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title( InTitle ) .SizingRule( ESizingRule::Autosized ) .AutoCenter(EAutoCenter::PreferredWorkArea) .HasCloseButton(false) .SupportsMinimize(false) .SupportsMaximize(false);
49 Объявляет — TSharedRef<SVerbChoiceDialog> MessageBox = SNew(SVerbChoiceDialog) .ParentWindow(ModalWindow) .Message( InMessage ) .Hyperlinks( InHyperlinks ) .Buttons( InButtons ) .WrapMessageAt(640.0f);
56 Вызывает ModalWindow->SetContent( MessageBox )
58 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
60 Возвращает MessageBox->Response
```

<a id="sym-1037743"></a>

## SVerbChoiceDialog::Construct

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 64 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SVerbChoiceDialog::Construct(const FArguments & InArgs)
```

AST · строки 64–175

```
66 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
67 Вызывает ParentWindow->SetWidgetToFocusOnActivate(SharedThis(this))
68 Записывает в Response значение EAppReturnType::Cancel
70 Объявляет — FSlateFontInfo MessageFont( FAppStyle::GetFontStyle("StandardDialog.LargeFont"));
71 Записывает в Message значение InArgs._Message
72 Записывает в Hyperlinks значение InArgs._Hyperlinks
73 Записывает в Buttons значение InArgs._Buttons
75 Объявляет — TSharedPtr<SUniformGridPanel> ButtonBox;
76 Объявляет — TSharedPtr<SHorizontalBox> HyperlinksBox;
78 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .MaxHeight(550) .Padding(12.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(STextBlock) .Text(Message) .Font(MessageFont) .WrapTextAt(InArgs._WrapMessageAt) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 0.f, 9.0f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SVerbChoiceDialog::HandleCopyMessageButtonClicked) .ToolTipText(NSLOCTEXT("SVerbChoiceDialog", "CopyMessageTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew( HyperlinksBox, SHorizontalBox ) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(5.0f) [ SAssignNew( ButtonBox, SUniformGridPanel ) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) ] ] ] ]
151 Цикл — for(int32 Idx = 0; Idx < Hyperlinks.Get().Num(); Idx++)
153   Операция — HyperlinksBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .Padding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) [ SNew(SHyperlink) .Text( Hyperlinks.Get()[Idx] ) .OnNavigate(this, &SVerbChoiceDialog::HandleHyperlinkClicked, ~Idx) ]
164 Цикл — for(int32 Idx = 0; Idx < Buttons.Get().Num(); Idx++)
166   Операция — ButtonBox->AddSlot(Idx, 0) [ SNew( SButton ) .Text( Buttons.Get()[Idx] ) .OnClicked( this, &SVerbChoiceDialog::HandleButtonClicked, Idx ) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .HAlign(HAlign_Center) ]
```

<a id="sym-1037744"></a>

## SVerbChoiceDialog::OnKeyDown

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 178 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SVerbChoiceDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 178–195

```
181 Если ( InKeyEvent.GetKey() == EKeys::Escape )
183   Возвращает HandleButtonClicked(EAppReturnType::Cancel)
186 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
188   Вызывает CopyMessageToClipboard()
190   Возвращает FReply::Handled()
194 Возвращает FReply::Unhandled()
```

<a id="sym-1037745"></a>

## SVerbChoiceDialog::SupportsKeyboardFocus

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 197 · function

```
bool SVerbChoiceDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 197–200

```
199 Возвращает true
```

<a id="sym-1037746"></a>

## SVerbChoiceDialog::CopyMessageToClipboard

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 202 · function

```
void SVerbChoiceDialog::CopyMessageToClipboard()
```

AST · строки 202–205

```
204 Вызывает FPlatformApplicationMisc::ClipboardCopy( *Message.Get().ToString() )
```

<a id="sym-1037747"></a>

## SVerbChoiceDialog::HandleCopyMessageButtonClicked

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 207 · function

```
FReply SVerbChoiceDialog::HandleCopyMessageButtonClicked()
```

AST · строки 207–211

```
209 Вызывает CopyMessageToClipboard()
210 Возвращает FReply::Handled()
```

<a id="sym-1037748"></a>

## SVerbChoiceDialog::HandleHyperlinkClicked

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 213 · function

```
void SVerbChoiceDialog::HandleHyperlinkClicked(int32 InResponse)
```

AST · строки 213–217

```
215 Записывает в Response значение InResponse
216 Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-1037749"></a>

## SVerbChoiceDialog::HandleButtonClicked

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.cpp, строка 219 · function

```
FReply SVerbChoiceDialog::HandleButtonClicked(int32 InResponse)
```

AST · строки 219–225

```
221 Записывает в Response значение InResponse
222 Вызывает ParentWindow->RequestDestroyWindow()
224 Возвращает FReply::Handled()
```

<a id="sym-1037750"></a>

## SVerbChoiceDialog::SLATE_BEGIN_ARGS

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 21 · function

```
SVerbChoiceDialog::SLATE_BEGIN_ARGS(SVerbChoiceDialog)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1037751"></a>

## SVerbChoiceDialog::SLATE_ATTRIBUTE

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 22 · prototype

```
SVerbChoiceDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1037752"></a>

## SVerbChoiceDialog::ShowModal

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 33 · prototype

```
int32 SVerbChoiceDialog::ShowModal(const FText & InTitle,const FText & InText,const TArray<FText> & InHyperlinks,const TArray<FText> & InButtons)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037742)

Комментарий исходника

```
Displays the modal dialog box, also allowing customization of the hyperlinks
```

<a id="sym-1037753"></a>

## SVerbChoiceDialog::Construct

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 36 · prototype

```
void SVerbChoiceDialog::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs the dialog
```

<a id="sym-1037754"></a>

## SVerbChoiceDialog::OnKeyDown

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 39 · prototype

```
FReply SVerbChoiceDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Комментарий исходника

```
Override behavior when a key is pressed
```

<a id="sym-1037755"></a>

## SVerbChoiceDialog::SupportsKeyboardFocus

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 42 · prototype

```
bool SVerbChoiceDialog::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037745)

Комментарий исходника

```
Override the base method to allow for keyboard focus
```

<a id="sym-1037756"></a>

## SVerbChoiceDialog::CopyMessageToClipboard

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 46 · prototype

```
void SVerbChoiceDialog::CopyMessageToClipboard()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037746)

Комментарий исходника

```
Copies the message text to the clipboard.
```

<a id="sym-1037757"></a>

## SVerbChoiceDialog::HandleCopyMessageButtonClicked

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 50 · prototype

```
FReply SVerbChoiceDialog::HandleCopyMessageButtonClicked()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037747)

Комментарий исходника

```
Handles clicking the 'Copy Message' button.
```

<a id="sym-1037758"></a>

## SVerbChoiceDialog::HandleHyperlinkClicked

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 53 · prototype

```
void SVerbChoiceDialog::HandleHyperlinkClicked(int32 InResponse)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037748)

Комментарий исходника

```
Handles clicking on a hyperlink.
```

<a id="sym-1037759"></a>

## SVerbChoiceDialog::HandleButtonClicked

Source/Editor/GameProjectGeneration/Private/SVerbChoiceDialog.h, строка 56 · prototype

```
FReply SVerbChoiceDialog::HandleButtonClicked(int32 InResponse)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037749)

Комментарий исходника

```
Handles clicking a message box button.
```

<a id="sym-1037760"></a>

## FTemplateCategory::GetDisplayName

Source/Editor/GameProjectGeneration/Private/TemplateCategory.h, строка 31 · function

```
FText FTemplateCategory::GetDisplayName() const
```

AST · строки 31–38

```
33 Если (!DisplayNameOverride.IsEmpty())
35   Возвращает DisplayNameOverride
37 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDisplayNames)
```

<a id="sym-1037761"></a>

## FTemplateCategory::GetDescription

Source/Editor/GameProjectGeneration/Private/TemplateCategory.h, строка 40 · function

```
FText FTemplateCategory::GetDescription() const
```

AST · строки 40–47

```
42 Если (!DescriptionOverride.IsEmpty())
44   Возвращает DescriptionOverride
46 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDescriptions)
```

<a id="sym-1037762"></a>

## FTemplateItem::GetDisplayName

Source/Editor/GameProjectGeneration/Private/TemplateItem.h, строка 42 · function

```
FText FTemplateItem::GetDisplayName() const
```

AST · строки 42–50

```
44 Если (!DisplayNameOverride.IsEmpty())
46   Возвращает DisplayNameOverride
48 Объявляет — const FText Name = FLocalizedTemplateString::GetLocalizedText(LocalizedDisplayNames);
49 Возвращает Name.IsEmpty() ? FText::FromString(Key) : Name
```

<a id="sym-1037763"></a>

## FTemplateItem::GetDescription

Source/Editor/GameProjectGeneration/Private/TemplateItem.h, строка 52 · function

```
FText FTemplateItem::GetDescription() const
```

AST · строки 52–59

```
54 Если (!DescriptionOverride.IsEmpty())
56   Возвращает DescriptionOverride
58 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDescriptions)
```

<a id="sym-1037764"></a>

## FLocalizedTemplateString::GetLocalizedText

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 15 · function

```
FText FLocalizedTemplateString::GetLocalizedText(const TArray<FLocalizedTemplateString> & LocalizedStrings)
```

AST · строки 15–55

```
17 Объявляет — auto FindLocalizedStringForCulture = [&LocalizedStrings](const FString& InCulture) { return LocalizedStrings.FindByPredicate([&InCulture](const FLocalizedTemplateString& LocalizedString) { return InCulture == LocalizedString.Language; }); };
25 Объявляет — const FString CurrentLanguage = FInternationalization::Get().GetCurrentLanguage()->GetName();
29 Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(CurrentLanguage);
30 Перебор — for (const FString& CultureName : PrioritizedCultureNames)
32   Если (const FLocalizedTemplateString* LocalizedStringForCulture = FindLocalizedStringForCulture(CultureName))
34     Возвращает FText::FromString(LocalizedStringForCulture->Text)
40 Если (CurrentLanguage != TEXT("en"))
42   Если (const FLocalizedTemplateString* LocalizedStringForEnglish = FindLocalizedStringForCulture(TEXT("en")))
44     Возвращает FText::FromString(LocalizedStringForEnglish->Text)
49 Если (LocalizedStrings.Num() > 0)
51   Возвращает FText::FromString(LocalizedStrings[0].Text)
54 Возвращает FText()
```

<a id="sym-1037765"></a>

## FLocalizedTemplateString::GetLocalizedText::__anonb77297970102

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 18 · function

```
FLocalizedTemplateString::GetLocalizedText::__anonb77297970102(const FString& InCulture)
```

Лямбда AST · строки 18–23

```
17 Захват лямбды — [&LocalizedStrings]
19 Возвращает LocalizedStrings.FindByPredicate([&InCulture](const FLocalizedTemplateString& LocalizedString) { return InCulture == LocalizedString.Language; })
```

<a id="sym-1037766"></a>

## FLocalizedTemplateString::GetLocalizedText::__anonb77297970102::__anonb77297970202

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 20 · function

```
FLocalizedTemplateString::GetLocalizedText::__anonb77297970102::__anonb77297970202(const FLocalizedTemplateString& LocalizedString)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [&InCulture]
21 Возвращает InCulture == LocalizedString.Language
```

<a id="sym-1037767"></a>

## FTemplateVariant::GetDisplayNameText

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 57 · function

```
FText FTemplateVariant::GetDisplayNameText() const
```

Возвращает результат FLocalizedTemplateString::GetLocalizedText с аргументами LocalizedDisplayNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDisplayNames)
```

<a id="sym-1037768"></a>

## FTemplateVariant::GetLocalizedDescription

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 62 · function

```
FText FTemplateVariant::GetLocalizedDescription() const
```

Возвращает результат FLocalizedTemplateString::GetLocalizedText с аргументами LocalizedDescriptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDescriptions)
```

<a id="sym-1037769"></a>

## FTemplateConfigValue::FTemplateConfigValue

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 67 · function

```
FTemplateConfigValue::FTemplateConfigValue(const FString & InFile,const FString & InSection,const FString & InKey,const FString & InValue,bool InShouldReplaceExistingValue)
```

AST · строки 67–74

```
68 Инициализирует — : ConfigFile(InFile) , ConfigSection(InSection) , ConfigKey(InKey) , ConfigValue(InValue) , bShouldReplaceExistingValue(InShouldReplaceExistingValue)
73 Пустое тело функции.
```

<a id="sym-1037770"></a>

## UTemplateProjectDefs::UTemplateProjectDefs

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 77 · function

```
UTemplateProjectDefs::UTemplateProjectDefs(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–83

```
78 Инициализирует — : Super(ObjectInitializer)
80 Записывает в bAllowProjectCreation значение true
81 Записывает в bThumbnailAsIcon значение false
82 Записывает в EditDetailLevelPreference значение EFeaturePackDetailLevel::Standard
```

<a id="sym-1037771"></a>

## UTemplateProjectDefs::FixupStrings

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 85 · function

```
void UTemplateProjectDefs::FixupStrings(const FString & TemplateName,const FString & ProjectName)
```

AST · строки 85–117

```
87 Цикл — for ( auto IgnoreIt = FoldersToIgnore.CreateIterator(); IgnoreIt; ++IgnoreIt )
89   Вызывает FixString(*IgnoreIt, TemplateName, ProjectName)
92 Цикл — for ( auto IgnoreIt = FilesToIgnore.CreateIterator(); IgnoreIt; ++IgnoreIt )
94   Вызывает FixString(*IgnoreIt, TemplateName, ProjectName)
97 Цикл — for ( auto RenameIt = FolderRenames.CreateIterator(); RenameIt; ++RenameIt )
99   Объявляет — FTemplateFolderRename& FolderRename = *RenameIt;
100   Вызывает FixString(FolderRename.From, TemplateName, ProjectName)
101   Вызывает FixString(FolderRename.To, TemplateName, ProjectName)
104 Цикл — for ( auto ReplacementsIt = FilenameReplacements.CreateIterator(); ReplacementsIt; ++ReplacementsIt )
106   Объявляет — FTemplateReplacement& Replacement = *ReplacementsIt;
107   Вызывает FixString(Replacement.From, TemplateName, ProjectName)
108   Вызывает FixString(Replacement.To, TemplateName, ProjectName)
111 Цикл — for ( auto ReplacementsIt = ReplacementsInFiles.CreateIterator(); ReplacementsIt; ++ReplacementsIt )
113   Объявляет — FTemplateReplacement& Replacement = *ReplacementsIt;
114   Вызывает FixString(Replacement.From, TemplateName, ProjectName)
115   Вызывает FixString(Replacement.To, TemplateName, ProjectName)
```

<a id="sym-1037772"></a>

## UTemplateProjectDefs::GetDisplayNameText

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 119 · function

```
FText UTemplateProjectDefs::GetDisplayNameText()
```

Возвращает результат FLocalizedTemplateString::GetLocalizedText с аргументами LocalizedDisplayNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDisplayNames)
```

<a id="sym-1037773"></a>

## UTemplateProjectDefs::GetLocalizedDescription

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 124 · function

```
FText UTemplateProjectDefs::GetLocalizedDescription()
```

Возвращает результат FLocalizedTemplateString::GetLocalizedText с аргументами LocalizedDescriptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FLocalizedTemplateString::GetLocalizedText(LocalizedDescriptions)
```

<a id="sym-1037774"></a>

## UTemplateProjectDefs::FindVariant

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 129 · function

```
const FTemplateVariant * UTemplateProjectDefs::FindVariant(FName VariantName) const
```

AST · строки 129–135

```
131 Возвращает VariantName == NAME_None ? nullptr : Algo::FindByPredicate(Variants, [&](const FTemplateVariant& Variant) { return Variant.Name == VariantName; })
```

<a id="sym-1037775"></a>

## UTemplateProjectDefs::FindVariant::__anonb77297970302

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 132 · function

```
UTemplateProjectDefs::FindVariant::__anonb77297970302(const FTemplateVariant& Variant)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&]
133 Возвращает Variant.Name == VariantName
```

<a id="sym-1037776"></a>

## UTemplateProjectDefs::FixString

Source/Editor/GameProjectGeneration/Private/TemplateProjectDefs.cpp, строка 137 · function

```
void UTemplateProjectDefs::FixString(FString & InOutStringToFix,const FString & TemplateName,const FString & ProjectName)
```

AST · строки 137–146

```
139 Вызывает InOutStringToFix.ReplaceInline(TEXT("%TEMPLATENAME%"), *TemplateName, ESearchCase::CaseSensitive)
140 Вызывает InOutStringToFix.ReplaceInline(TEXT("%TEMPLATENAME_UPPERCASE%"), *TemplateName.ToUpper(), ESearchCase::CaseSensitive)
141 Вызывает InOutStringToFix.ReplaceInline(TEXT("%TEMPLATENAME_LOWERCASE%"), *TemplateName.ToLower(), ESearchCase::CaseSensitive)
143 Вызывает InOutStringToFix.ReplaceInline(TEXT("%PROJECTNAME%"), *ProjectName, ESearchCase::CaseSensitive)
144 Вызывает InOutStringToFix.ReplaceInline(TEXT("%PROJECTNAME_UPPERCASE%"), *ProjectName.ToUpper(), ESearchCase::CaseSensitive)
145 Вызывает InOutStringToFix.ReplaceInline(TEXT("%PROJECTNAME_LOWERCASE%"), *ProjectName.ToLower(), ESearchCase::CaseSensitive)
```

<a id="sym-1037777"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameProjectGenerationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1037778"></a>

## GameProjectAutomationUtils::GetDesiredProjectFilename

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 34 · function

```
FString GameProjectAutomationUtils::GetDesiredProjectFilename()
```

AST · строки 34–67

```
36 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
37 Вызывает check(AutomationTestSettings)
39 Объявляет — FString ProjectName;
40 Объявляет — const FString ProjectNameOverride = AutomationTestSettings->BuildPromotionTest.NewProjectSettings.NewProjectNameOverride;
41 Если (ProjectNameOverride.Len())
43   Записывает в ProjectName значение ProjectNameOverride
45 Иначе
47   Записывает в ProjectName значение TEXT("NewTestProject")
50 Объявляет — FString ProjectPath;
51 Объявляет — const FString ProjectPathOverride = AutomationTestSettings->BuildPromotionTest.NewProjectSettings.NewProjectFolderOverride.Path;
52 Если (ProjectPathOverride.Len())
54   Записывает в ProjectPath значение ProjectPathOverride
56 Иначе
58   Записывает в ProjectPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FAutomationTestFramework::Get().GetUserAutomationDirectory())
62 Объявляет — const FString Filename = ProjectName + TEXT(".") + FProjectDescriptor::GetExtension();
63 Объявляет — FString ProjectFilename = FPaths::Combine(*ProjectPath, *ProjectName, *Filename);
64 Вызывает FPaths::MakePlatformFilename(ProjectFilename)
66 Возвращает ProjectFilename
```

<a id="sym-1037779"></a>

## GameProjectAutomationUtils::CreateProjectSet

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 79 · function

```
void GameProjectAutomationUtils::CreateProjectSet(TMap<FName,TArray<TSharedPtr<FTemplateItem>>> & InTemplates,EHardwareClass InTargetedHardware,EGraphicsPreset InGraphicPreset,FName InCategory,int32 & OutCreatedProjects,int32 & OutMatchedProjects)
```

AST · строки 79–173

```
82 Объявляет — FString TestRootFolder;
85 Объявляет — bool bRemoveCreatedProjects = true;
86 Записывает в OutCreatedProjects значение 0
87 Записывает в OutMatchedProjects значение 0
90 Перебор — for (auto& EachTemplate : InTemplates)
93   Если (EachTemplate.Key == InCategory)
96     Перебор — for (TSharedPtr<FTemplateItem> OneTemplate : EachTemplate.Value)
98       Объявляет — TSharedPtr<FTemplateItem> Item = OneTemplate;
101       Объявляет — FString ProjectFile = Item->BlueprintProjectFile;
102       Цикл — for (int i = 0; i < 2; ++i)
104         Если (ProjectFile.IsEmpty())
105           Переходит к следующей итерации — continue;
107         Объявляет — FString DesiredProjectFilename;
108         Если (TestRootFolder.IsEmpty() == true)
111           Записывает в DesiredProjectFilename значение GameProjectAutomationUtils::GetDesiredProjectFilename()
113         Иначе
116           Объявляет — FString Hardware;
117           Если (InTargetedHardware == EHardwareClass::Desktop)
119             Записывает в Hardware значение TEXT("Dsk")
121           Иначе
123             Записывает в Hardware значение TEXT("Mob")
125           Объявляет — FString ProjectName = FPaths::GetCleanFilename(ProjectFile).Replace(TEXT("TP_"), TEXT(""));
126           Объявляет — FString ProjectDirName = FPaths::GetBaseFilename(ProjectFile).Replace(TEXT("TP_"), TEXT(""));
127           Объявляет — FString BasePath = FPaths::RootDir();
128           Записывает в DesiredProjectFilename значение FString::Printf(TEXT("%s/%s/%s%s/%s%s"), *BasePath, *TestRootFolder, *Hardware, *ProjectDirName, *Hardware, *ProjectName)
132         Если (IFileManager::Get().DirectoryExists(*FPaths::GetPath(DesiredProjectFilename)))
134           Вызывает IFileManager::Get().DeleteDirectory(*FPaths::GetPath(DesiredProjectFilename), /*RequireExists=*/false, /*Tree=*/true)
138         Объявляет — FText FailReason, FailLog;
139         Объявляет — FProjectInformation ProjectInfo;
140         Записывает в ProjectInfo.ProjectFilename значение DesiredProjectFilename
141         Записывает в ProjectInfo.bShouldGenerateCode значение ProjectFile == Item->CodeProjectFile
142         Записывает в ProjectInfo.TemplateFile значение ProjectFile
143         Записывает в ProjectInfo.TargetedHardware значение InTargetedHardware
144         Записывает в ProjectInfo.DefaultGraphicsPerformance значение InGraphicPreset
145         Объявляет — TArray<FString> CreatedFiles;
146         Операция — OutMatchedProjects++
149         Если (!GameProjectUtils::CreateProject(ProjectInfo, FailReason, FailLog, &CreatedFiles))
152           Вызывает UE_LOGF(LogGameProjectGenerationTests, Error, "Failed to create %ls project %ls based on %ls. Reason: %ls\nProject Creation Failure Log:\n%ls", *InCategory.ToString(), *DesiredProjectFilename, *Item->GetDisplayName().ToString(), *FailReason.ToString(), *FailLog.ToString())
154         Иначе
157           Операция — OutCreatedProjects++
160           Если (bRemoveCreatedProjects == true)
162             Объявляет — FString RootFolder = FPaths::GetPath(DesiredProjectFilename);
163             Вызывает GameProjectUtils::DeleteCreatedFiles(RootFolder, CreatedFiles)
168       Записывает в ProjectFile значение Item->CodeProjectFile
172 Завершает вызов без значения
```

<a id="sym-1037780"></a>

## FBuildPromotionNewProjectCleanupTest::RunTest

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 180 · function

```
bool FBuildPromotionNewProjectCleanupTest::RunTest(const FString & Parameters)
```

AST · строки 180–209

```
182 Объявляет — FString DesiredProjectFilename = GameProjectAutomationUtils::GetDesiredProjectFilename();
184 Если (FPaths::FileExists(DesiredProjectFilename))
186   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Found an old project file at %ls", *DesiredProjectFilename)
187   Если (FPaths::IsProjectFilePathSet())
189     Объявляет — FString CurrentProjectPath = FPaths::GetProjectFilePath();
190     Если (CurrentProjectPath == DesiredProjectFilename)
192       Вызывает UE_LOGF(LogGameProjectGenerationTests, Warning, "Can not clean up the target project location because it is the current active project.")
194     Иначе
196       Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Removing files from old project path: %ls", *FPaths::GetPath(DesiredProjectFilename))
197       Объявляет — bool bEnsureExists = false;
198       Объявляет — bool bDeleteEntireTree = true;
199       Вызывает IFileManager::Get().DeleteDirectory(*FPaths::GetPath(DesiredProjectFilename), bEnsureExists, bDeleteEntireTree)
203 Иначе
205   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Target project location is clear")
208 Возвращает true
```

<a id="sym-1037781"></a>

## FBuildPromotionNewProjectCreateTest::RunTest

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 215 · function

```
bool FBuildPromotionNewProjectCreateTest::RunTest(const FString & Parameters)
```

AST · строки 215–256

```
217 Объявляет — FString DesiredProjectFilename = GameProjectAutomationUtils::GetDesiredProjectFilename();
219 Если (FPaths::FileExists(DesiredProjectFilename))
221   Вызывает UE_LOGF(LogGameProjectGenerationTests, Warning, "A project already exists at the target location: %ls", *DesiredProjectFilename)
222   Объявляет — const FString OldProjectFolder = FPaths::GetPath(DesiredProjectFilename);
223   Объявляет — const FString OldProjectName = FPaths::GetBaseFilename(DesiredProjectFilename);
224   Объявляет — const FString RootFolder = FPaths::GetPath(OldProjectFolder);
227   Цикл — for (uint32 i = 2;; ++i)
229     Объявляет — const FString PossibleProjectName = FString::Printf(TEXT("%s%i"), *OldProjectName, i);
230     Объявляет — const FString PossibleProjectFilename = FString::Printf(TEXT("%s/%s/%s.%s"), *RootFolder, *PossibleProjectName, *PossibleProjectName, *FProjectDescriptor::GetExtension());
231     Если (!FPaths::FileExists(PossibleProjectFilename))
233       Записывает в DesiredProjectFilename значение PossibleProjectFilename
234       Вызывает UE_LOGF(LogGameProjectGenerationTests, Warning, "Changing the target project name to: %ls", *FPaths::GetBaseFilename(DesiredProjectFilename))
235       Выходит из ближайшего цикла или switch — break;
240 Объявляет — FText FailReason, FailLog;
241 Объявляет — FProjectInformation ProjectInfo;
242 Записывает в ProjectInfo.ProjectFilename значение DesiredProjectFilename
243 Если (GameProjectUtils::CreateProject(ProjectInfo, FailReason, FailLog))
245   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Generated a new project: %ls", *DesiredProjectFilename)
246   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Test successful!")
247   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "\nPlease switch to the new project and continue to Step 2.")
249 Иначе
251   Вызывает UE_LOGF(LogGameProjectGenerationTests, Error, "Could not generate new project: %ls - %ls", *FailReason.ToString(), *FailLog.ToString())
252   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Test failed!")
255 Возвращает true
```

<a id="sym-1037782"></a>

## FBuildPromotionNewProjectMapTest::RunTest

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 262 · function

```
bool FBuildPromotionNewProjectMapTest::RunTest(const FString & Parameters)
```

AST · строки 262–313

```
265 Объявляет — UWorld* CurrentWorld = FAutomationEditorCommonUtils::CreateNewMap();
266 Если (!CurrentWorld)
268   Вызывает UE_LOGF(LogGameProjectGenerationTests, Error, "Failed to create an empty level")
269   Возвращает false
272 Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Adding Level Geometry")
275 Вызывает GEditor->Exec(CurrentWorld, TEXT("BRUSH Scale 1 1 1"))
276 Перебор — for(FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
278   Если (!ViewportClient->IsOrtho())
280     Вызывает ViewportClient->SetViewLocation(FVector(176, 2625, 2075))
281     Вызывает ViewportClient->SetViewRotation(FRotator(319, 269, 1))
284 Объявляет — ULevel* CurrentLevel = CurrentWorld->GetCurrentLevel();
287 Объявляет — UCubeBuilder* CubeAdditiveBrushBuilder = Cast<UCubeBuilder>(GEditor->FindBrushBuilder(UCubeBuilder::StaticClass()));
288 Записывает в CubeAdditiveBrushBuilder->X значение 4096.0f
289 Записывает в CubeAdditiveBrushBuilder->Y значение 4096.0f
290 Записывает в CubeAdditiveBrushBuilder->Z значение 128.0f
291 Вызывает CubeAdditiveBrushBuilder->Build(CurrentWorld)
292 Вызывает GEditor->Exec(CurrentWorld, TEXT("BRUSH MOVETO X=0 Y=0 Z=0"))
293 Вызывает GEditor->Exec(CurrentWorld, TEXT("BRUSH ADD"))
296 Объявляет — const FTransform Transform(FRotator(-16384, 0, 0), FVector(0.f, 1750.f, 166.f));
297 Объявляет — AActor* PlayerStart = GEditor->AddActor(CurrentWorld->GetCurrentLevel(), APlayerStart::StaticClass(), Transform);
298 Если (PlayerStart)
300   Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Added a player start")
302 Иначе
304   Вызывает UE_LOGF(LogGameProjectGenerationTests, Error, "Failed to add a player start")
308 Объявляет — FString PathToSave = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() + TEXT("Maps/NewProjectTest.umap"));
309 Вызывает FEditorFileUtils::SaveLevel(CurrentLevel, PathToSave)
310 Вызывает UE_LOGF(LogGameProjectGenerationTests, Display, "Saved map")
312 Возвращает true
```

<a id="sym-1037783"></a>

## FCreateBPTemplateProjectAutomationTests::RunTest

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 326 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCreateBPTemplateProjectAutomationTests,"System.Promotion.Project Promotion Pass.Step 3 NewProjectCreationTests.CreateBlueprintProjects",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCreateBPTemplateProjectAutomationTests::RunTest(const FString & Parameters)
```

AST · строки 326–338

```
328 Объявляет — TMap<FName, TArray<TSharedPtr<FTemplateItem>> > Templates = SProjectDialog::FindTemplateProjects();
329 Объявляет — int32 OutMatchedProjectsDesk = 0;
330 Объявляет — int32 OutCreatedProjectsDesk = 0;
331 Вызывает GameProjectAutomationUtils::CreateProjectSet(Templates, EHardwareClass::Desktop, EGraphicsPreset::Maximum, "Game", OutMatchedProjectsDesk, OutCreatedProjectsDesk)
333 Объявляет — int32 OutMatchedProjectsMob = 0;
334 Объявляет — int32 OutCreatedProjectsMob = 0;
335 Вызывает GameProjectAutomationUtils::CreateProjectSet(Templates, EHardwareClass::Mobile, EGraphicsPreset::Maximum, "Visualization", OutMatchedProjectsMob, OutCreatedProjectsMob)
337 Возвращает ( OutMatchedProjectsDesk == OutCreatedProjectsDesk ) && ( OutMatchedProjectsMob == OutCreatedProjectsMob )
```

<a id="sym-1037784"></a>

## FCreateCPPTemplateProjectAutomationTests::RunTest

Source/Editor/GameProjectGeneration/Private/Tests/GameProjectAutomationTests.cpp, строка 351 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCreateCPPTemplateProjectAutomationTests,"System.Promotion.Project Promotion Pass.Step 3 NewProjectCreationTests.CreateCodeProjects",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCreateCPPTemplateProjectAutomationTests::RunTest(const FString & Parameters)
```

AST · строки 351–365

```
353 Объявляет — TMap<FName, TArray<TSharedPtr<FTemplateItem>> > Templates = SProjectDialog::FindTemplateProjects();
355 Объявляет — int32 OutMatchedProjectsDesk = 0;
356 Объявляет — int32 OutCreatedProjectsDesk = 0;
357 Вызывает GameProjectAutomationUtils::CreateProjectSet(Templates, EHardwareClass::Desktop, EGraphicsPreset::Maximum, "Game", OutMatchedProjectsDesk, OutCreatedProjectsDesk)
359 Объявляет — int32 OutMatchedProjectsMob = 0;
360 Объявляет — int32 OutCreatedProjectsMob = 0;
361 Вызывает GameProjectAutomationUtils::CreateProjectSet(Templates, EHardwareClass::Mobile, EGraphicsPreset::Maximum, "Game", OutMatchedProjectsMob, OutCreatedProjectsMob)
363 Возвращает (OutMatchedProjectsDesk == OutCreatedProjectsDesk) && (OutMatchedProjectsMob == OutCreatedProjectsMob)
```

<a id="sym-1037785"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 20 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnAddedToProject,const FString &,const FString &,const FString &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddedToProject,const FString &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1037786"></a>

## FNewClassInfo::FNewClassInfo

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 47 · function

```
FNewClassInfo::FNewClassInfo()
```

AST · строки 47–51

```
48 Инициализирует — : ClassType(EClassType::UObject) , BaseClass(nullptr)
50 Пустое тело функции.
```

<a id="sym-1037787"></a>

## FNewClassInfo::FNewClassInfo

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 54 · function

```
FNewClassInfo::FNewClassInfo(const EClassType InClassType)
```

AST · строки 54–58

```
55 Инициализирует — : ClassType(InClassType) , BaseClass(nullptr)
57 Пустое тело функции.
```

<a id="sym-1037788"></a>

## FNewClassInfo::FNewClassInfo

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 61 · function

```
FNewClassInfo::FNewClassInfo(const UClass * InBaseClass)
```

AST · строки 61–65

```
62 Инициализирует — : ClassType(EClassType::UObject) , BaseClass(InBaseClass)
64 Пустое тело функции.
```

<a id="sym-1037789"></a>

## FNewClassInfo::IsSet

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 68 · function

```
bool FNewClassInfo::IsSet() const
```

AST · строки 68–71

```
70 Возвращает ClassType != EClassType::UObject || BaseClass
```

<a id="sym-1037790"></a>

## FNewClassInfo::GetClassName

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 74 · prototype

```
FText FNewClassInfo::GetClassName() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037231)

Комментарий исходника

```
Get the "friendly" class name to use in the UI
```

<a id="sym-1037791"></a>

## FNewClassInfo::GetClassDescription

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 77 · prototype

```
FText FNewClassInfo::GetClassDescription(const bool bFullDescription=true) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037232)

Комментарий исходника

```
Get the class description to use in the UI
```

<a id="sym-1037792"></a>

## FNewClassInfo::GetClassIcon

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 80 · prototype

```
const FSlateBrush * FNewClassInfo::GetClassIcon() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037233)

Комментарий исходника

```
Get the class icon to use in the UI
```

<a id="sym-1037793"></a>

## FNewClassInfo::GetClassPrefixCPP

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 83 · prototype

```
FString FNewClassInfo::GetClassPrefixCPP() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037234)

Комментарий исходника

```
Get the C++ prefix used for this class type
```

<a id="sym-1037794"></a>

## FNewClassInfo::GetClassNameCPP

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 86 · prototype

```
FString FNewClassInfo::GetClassNameCPP() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037235)

Комментарий исходника

```
Get the C++ class name; this may or may not be prefixed, but will always produce a valid C++ name via GetClassPrefix() + GetClassName()
```

<a id="sym-1037795"></a>

## FNewClassInfo::GetCleanClassName

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 89 · prototype

```
FString FNewClassInfo::GetCleanClassName(const FString & ClassName) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037236)

Комментарий исходника

```
Some classes may apply a particular suffix; this function returns the class name with those suffixes removed
```

<a id="sym-1037796"></a>

## FNewClassInfo::GetFinalClassName

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 92 · prototype

```
FString FNewClassInfo::GetFinalClassName(const FString & ClassName) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037237)

Комментарий исходника

```
Some classes may apply a particular suffix; this function returns the class name that will ultimately be used should that happen
```

<a id="sym-1037797"></a>

## FNewClassInfo::GetIncludePath

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 95 · prototype

```
bool FNewClassInfo::GetIncludePath(FString & OutIncludePath) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037238)

Комментарий исходника

```
Get the path needed to include this class into another file
```

<a id="sym-1037798"></a>

## FNewClassInfo::GetBaseClassHeaderFilename

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 98 · prototype

```
FString FNewClassInfo::GetBaseClassHeaderFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037239)

Комментарий исходника

```
Gets header filename of the base class.
```

<a id="sym-1037799"></a>

## FNewClassInfo::GetHeaderFilename

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 101 · prototype

```
FString FNewClassInfo::GetHeaderFilename(const FString & ClassName) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037240)

Комментарий исходника

```
Given a class name, generate the header file (.h) that should be used for this class
```

<a id="sym-1037800"></a>

## FNewClassInfo::GetSourceFilename

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 104 · prototype

```
FString FNewClassInfo::GetSourceFilename(const FString & ClassName) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037241)

Комментарий исходника

```
Given a class name, generate the source file (.cpp) that should be used for this class
```

<a id="sym-1037801"></a>

## FNewClassInfo::GetHeaderTemplateFilename

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 107 · prototype

```
FString FNewClassInfo::GetHeaderTemplateFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037242)

Комментарий исходника

```
Get the generation template filename to used based on the current class type
```

<a id="sym-1037802"></a>

## FNewClassInfo::GetSourceTemplateFilename

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 110 · prototype

```
FString FNewClassInfo::GetSourceTemplateFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037243)

Комментарий исходника

```
Get the generation template filename to used based on the current class type
```

<a id="sym-1037803"></a>

## FFeaturedClasses::AllNativeClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 125 · prototype

```
TArray<FNewClassInfo> FFeaturedClasses::AllNativeClasses()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037843)

Комментарий исходника

```
Get a list of all featured native class types
```

<a id="sym-1037804"></a>

## FFeaturedClasses::ActorClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 128 · prototype

```
TArray<FNewClassInfo> FFeaturedClasses::ActorClasses()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037844)

Комментарий исходника

```
Get a list of all featured Actor class types
```

<a id="sym-1037805"></a>

## FFeaturedClasses::ComponentClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 131 · prototype

```
TArray<FNewClassInfo> FFeaturedClasses::ComponentClasses()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037845)

Комментарий исходника

```
Get a list of all featured Component class types
```

<a id="sym-1037806"></a>

## FFeaturedClasses::AddCommonActorClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 135 · prototype

```
void FFeaturedClasses::AddCommonActorClasses(TArray<FNewClassInfo> & Array)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037846)

Комментарий исходника

```
Append the featured Actor class types that are commonly used
```

<a id="sym-1037807"></a>

## FFeaturedClasses::AddExtraActorClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 138 · prototype

```
void FFeaturedClasses::AddExtraActorClasses(TArray<FNewClassInfo> & Array)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037847)

Комментарий исходника

```
Append the featured Actor class types that are less commonly used
```

<a id="sym-1037808"></a>

## FFeaturedClasses::AddCommonComponentClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 141 · prototype

```
void FFeaturedClasses::AddCommonComponentClasses(TArray<FNewClassInfo> & Array)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037848)

Комментарий исходника

```
Append the featured Component class types that are commonly used
```

<a id="sym-1037809"></a>

## FFeaturedClasses::AddExtraComponentClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 144 · prototype

```
void FFeaturedClasses::AddExtraComponentClasses(TArray<FNewClassInfo> & Array)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037849)

Комментарий исходника

```
Append the featured Component class types that are less commonly used
```

<a id="sym-1037810"></a>

## FAddToProjectConfig::FAddToProjectConfig

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 150 · function

```
FAddToProjectConfig::FAddToProjectConfig()
```

AST · строки 150–150

```
150 Инициализирует — : _ParentClass(nullptr), _bModal(false)
150 Пустое тело функции.
```

<a id="sym-1037811"></a>

## FAddToProjectConfig::ParentClass

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 155 · function

```
FAddToProjectConfig & FAddToProjectConfig::ParentClass(const UClass * InClass)
```

Границы Ctags · строки 155–155

```
155 Записывает в _ParentClass значение InClass
155 Возвращает *this
```

<a id="sym-1037812"></a>

## FAddToProjectConfig::AllowableParents

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 157 · function

```
FAddToProjectConfig & FAddToProjectConfig::AllowableParents(const TSharedPtr<IClassViewerFilter> & In)
```

Границы Ctags · строки 157–157

```
157 Записывает в _ParentClass значение nullptr
157 Записывает в _AllowableParents значение In
157 Возвращает *this
```

<a id="sym-1037813"></a>

## FAddToProjectConfig::InitialPath

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 160 · function

```
FAddToProjectConfig & FAddToProjectConfig::InitialPath(FString InInitialPath)
```

Границы Ctags · строки 160–160

```
160 Записывает в _InitialPath значение MoveTemp(InInitialPath)
160 Возвращает *this
```

<a id="sym-1037814"></a>

## FAddToProjectConfig::DefaultClassName

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 162 · function

```
FAddToProjectConfig & FAddToProjectConfig::DefaultClassName(FString InDefaultClassName)
```

Границы Ctags · строки 162–162

```
162 Записывает в _DefaultClassName значение MoveTemp(InDefaultClassName)
162 Возвращает *this
```

<a id="sym-1037815"></a>

## FAddToProjectConfig::DefaultClassPrefix

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 164 · function

```
FAddToProjectConfig & FAddToProjectConfig::DefaultClassPrefix(FString InDefaultClassPrefix)
```

Границы Ctags · строки 164–164

```
164 Записывает в _DefaultClassPrefix значение MoveTemp(InDefaultClassPrefix)
164 Возвращает *this
```

<a id="sym-1037816"></a>

## FAddToProjectConfig::WindowTitle

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 167 · function

```
FAddToProjectConfig & FAddToProjectConfig::WindowTitle(FText InText)
```

Границы Ctags · строки 167–167

```
167 Записывает в _WindowTitle значение MoveTemp(InText)
167 Возвращает *this
```

<a id="sym-1037817"></a>

## FAddToProjectConfig::ParentWindow

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 169 · function

```
FAddToProjectConfig & FAddToProjectConfig::ParentWindow(const TSharedPtr<SWindow> & InParentWindow)
```

Границы Ctags · строки 169–169

```
169 Записывает в _ParentWindow значение InParentWindow
169 Возвращает *this
```

<a id="sym-1037818"></a>

## FAddToProjectConfig::Modal

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 171 · function

```
FAddToProjectConfig & FAddToProjectConfig::Modal(bool bModal=true)
```

Границы Ctags · строки 171–171

```
171 Записывает в _bModal значение bModal
171 Возвращает *this
```

<a id="sym-1037819"></a>

## FAddToProjectConfig::OnAddedToProject

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 174 · function

```
FAddToProjectConfig & FAddToProjectConfig::OnAddedToProject(const FOnAddedToProject & InDelegate)
```

Границы Ctags · строки 174–174

```
174 Записывает в _OnAddedToProject значение InDelegate
174 Возвращает *this
```

<a id="sym-1037820"></a>

## FAddToProjectConfig::FeatureAllNativeClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 177 · function

```
FAddToProjectConfig & FAddToProjectConfig::FeatureAllNativeClasses()
```

Границы Ctags · строки 177–177

```
177 Записывает в _FeaturedClasses значение FFeaturedClasses::AllNativeClasses()
177 Возвращает *this
```

<a id="sym-1037821"></a>

## FAddToProjectConfig::FeatureActorClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 179 · function

```
FAddToProjectConfig & FAddToProjectConfig::FeatureActorClasses()
```

Границы Ctags · строки 179–179

```
179 Записывает в _FeaturedClasses значение FFeaturedClasses::ActorClasses()
179 Возвращает *this
```

<a id="sym-1037822"></a>

## FAddToProjectConfig::FeatureComponentClasses

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 181 · function

```
FAddToProjectConfig & FAddToProjectConfig::FeatureComponentClasses()
```

Границы Ctags · строки 181–181

```
181 Записывает в _FeaturedClasses значение FFeaturedClasses::ComponentClasses()
181 Возвращает *this
```

<a id="sym-1037823"></a>

## FAddToProjectConfig::SyncContentBrowserToNewClass

Source/Editor/GameProjectGeneration/Public/AddToProjectConfig.h, строка 183 · function

```
FAddToProjectConfig & FAddToProjectConfig::SyncContentBrowserToNewClass(bool bInSyncContentBrowser)
```

Границы Ctags · строки 183–183

```
183 Записывает в _SyncContentBrowserToNewClass значение bInSyncContentBrowser
183 Возвращает *this
```

<a id="sym-1037824"></a>

## UClassTemplate::BeginDestroy

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 31 · prototype

```
UE_API void UClassTemplate::BeginDestroy()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037178)

<a id="sym-1037825"></a>

## UClassTemplate::GetDirectory

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 35 · prototype

```
UE_API FString UClassTemplate::GetDirectory() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037172)

Комментарий исходника

```
Returns the directory containing the text file template for
the given base generated class.
```

<a id="sym-1037826"></a>

## UClassTemplate::ReadHeader

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 39 · prototype

```
UE_API bool UClassTemplate::ReadHeader(FString & OutHeaderFileText,FText & OutFailReason) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037176)

Комментарий исходника

```
Reads the header template text from disk.  If failure to read from
disk, returns false and provides text reason.
```

<a id="sym-1037827"></a>

## UClassTemplate::ReadSource

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 43 · prototype

```
UE_API bool UClassTemplate::ReadSource(FString & OutSourceFileText,FText & OutFailReason) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037177)

Комментарий исходника

```
Reads the source template text from disk.  If failure to read from
disk, returns false and provides text reason.
```

<a id="sym-1037828"></a>

## UClassTemplate::GetGeneratedBaseClass

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 45 · prototype

```
UE_API const UClass * UClassTemplate::GetGeneratedBaseClass() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037179)

<a id="sym-1037829"></a>

## UClassTemplate::SetGeneratedBaseClass

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 49 · prototype

```
UE_API void UClassTemplate::SetGeneratedBaseClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037180)

Комментарий исходника

```
Sets the generated base class associated with the given template
```

<a id="sym-1037830"></a>

## UClassTemplate::GetFilename

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 53 · prototype

```
UE_API FString UClassTemplate::GetFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037173)

Комментарий исходника

```
Returns the filename associated with the provided class template
without an extension.  Defaults to class name.
```

<a id="sym-1037831"></a>

## UClassTemplate::GetHeaderFilename

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 56 · prototype

```
UE_API FString UClassTemplate::GetHeaderFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037174)

Комментарий исходника

```
Returns full header filename including '.h.template' extension
```

<a id="sym-1037832"></a>

## UClassTemplate::GetSourceFilename

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 59 · prototype

```
UE_API FString UClassTemplate::GetSourceFilename() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037175)

Комментарий исходника

```
Returns full sourcefilename including '.cpp.template' extension
```

<a id="sym-1037833"></a>

## UPluginClassTemplate::GetDirectory

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 75 · prototype

```
UE_API FString UPluginClassTemplate::GetDirectory() const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037181)

Комментарий исходника

```
Returns the directory containing the text file template for
the given base generated class.
```

<a id="sym-1037834"></a>

## UClassTemplateEditorSubsystem::UClassTemplateEditorSubsystem

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 92 · prototype

```
UE_API UClassTemplateEditorSubsystem::UClassTemplateEditorSubsystem()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037182)

<a id="sym-1037835"></a>

## UClassTemplateEditorSubsystem::Initialize

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 94 · prototype

```
UE_API void UClassTemplateEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037184)

<a id="sym-1037836"></a>

## UClassTemplateEditorSubsystem::Deinitialize

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 95 · prototype

```
UE_API void UClassTemplateEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037183)

<a id="sym-1037837"></a>

## UClassTemplateEditorSubsystem::RegisterTemplates

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 98 · prototype

```
UE_API void UClassTemplateEditorSubsystem::RegisterTemplates()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037185)

Комментарий исходника

```
Registers all currently loaded template classes with the internal registry.
```

<a id="sym-1037838"></a>

## UClassTemplateEditorSubsystem::GetEngineTemplateDirectory

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 101 · prototype

```
UE_API FString UClassTemplateEditorSubsystem::GetEngineTemplateDirectory()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037190)

Комментарий исходника

```
Returns path to the directory containing all engine class templates.
```

<a id="sym-1037839"></a>

## UClassTemplateEditorSubsystem::ContainsClassTemplate

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 104 · prototype

```
UE_API bool UClassTemplateEditorSubsystem::ContainsClassTemplate(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037188)

Комментарий исходника

```
Returns whether or not class has registered template
```

<a id="sym-1037840"></a>

## UClassTemplateEditorSubsystem::FindClassTemplate

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 107 · prototype

```
UE_API const UClassTemplate * UClassTemplateEditorSubsystem::FindClassTemplate(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1038.md#sym-1037189)

Комментарий исходника

```
Returns class template if one is registered.
```

<a id="sym-1037841"></a>

## UClassTemplateEditorSubsystem::Register

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 113 · prototype

```
UE_API void UClassTemplateEditorSubsystem::Register(const UClassTemplate * InClassTemplate)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037186)

Комментарий исходника

```
Registers a template class with the subsystem
```

<a id="sym-1037842"></a>

## UClassTemplateEditorSubsystem::Unregister

Source/Editor/GameProjectGeneration/Public/ClassTemplateEditorSubsystem.h, строка 116 · prototype

```
UE_API bool UClassTemplateEditorSubsystem::Unregister(const UClassTemplate * InClassTemplate)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037187)

Комментарий исходника

```
Unregisters a template class with the subsystem
```

<a id="sym-1037843"></a>

## FFeaturedClasses::AllNativeClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 32 · function

```
TArray<FNewClassInfo> FFeaturedClasses::AllNativeClasses()
```

Границы Ctags · строки 32–49

```
34 Объявляет — TArray<FNewClassInfo> Array;
35 Вызывает Array.Add(FNewClassInfo(FNewClassInfo::EClassType::EmptyCpp))
37 Вызывает AddCommonActorClasses(Array)
38 Вызывает AddCommonComponentClasses(Array)
40 Вызывает AddExtraActorClasses(Array)
42 Вызывает Array.Add(FNewClassInfo(UBlueprintFunctionLibrary::StaticClass()))
45 Вызывает Array.Add(FNewClassInfo(FNewClassInfo::EClassType::SlateWidget))
46 Вызывает Array.Add(FNewClassInfo(FNewClassInfo::EClassType::SlateWidgetStyle))
47 Вызывает Array.Add(FNewClassInfo(FNewClassInfo::EClassType::UInterface))
48 Возвращает Array
```

<a id="sym-1037844"></a>

## FFeaturedClasses::ActorClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 52 · function

```
TArray<FNewClassInfo> FFeaturedClasses::ActorClasses()
```

Границы Ctags · строки 52–58

```
54 Объявляет — TArray<FNewClassInfo> Array;
55 Вызывает AddCommonActorClasses(Array)
56 Вызывает AddExtraActorClasses(Array)
57 Возвращает Array
```

<a id="sym-1037845"></a>

## FFeaturedClasses::ComponentClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 61 · function

```
TArray<FNewClassInfo> FFeaturedClasses::ComponentClasses()
```

Границы Ctags · строки 61–67

```
63 Объявляет — TArray<FNewClassInfo> Array;
64 Вызывает AddCommonComponentClasses(Array)
65 Вызывает AddExtraComponentClasses(Array)
66 Возвращает Array
```

<a id="sym-1037846"></a>

## FFeaturedClasses::AddCommonActorClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 70 · function

```
void FFeaturedClasses::AddCommonActorClasses(TArray<FNewClassInfo> & Array)
```

AST · строки 70–75

```
72 Вызывает Array.Add(FNewClassInfo(ACharacter::StaticClass()))
73 Вызывает Array.Add(FNewClassInfo(APawn::StaticClass()))
74 Вызывает Array.Add(FNewClassInfo(AActor::StaticClass()))
```

<a id="sym-1037847"></a>

## FFeaturedClasses::AddExtraActorClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 78 · function

```
void FFeaturedClasses::AddExtraActorClasses(TArray<FNewClassInfo> & Array)
```

AST · строки 78–87

```
80 Вызывает Array.Add(FNewClassInfo(APlayerCameraManager::StaticClass()))
81 Вызывает Array.Add(FNewClassInfo(APlayerController::StaticClass()))
82 Вызывает Array.Add(FNewClassInfo(AGameModeBase::StaticClass()))
83 Вызывает Array.Add(FNewClassInfo(AWorldSettings::StaticClass()))
84 Вызывает Array.Add(FNewClassInfo(AHUD::StaticClass()))
85 Вызывает Array.Add(FNewClassInfo(APlayerState::StaticClass()))
86 Вызывает Array.Add(FNewClassInfo(AGameStateBase::StaticClass()))
```

<a id="sym-1037848"></a>

## FFeaturedClasses::AddCommonComponentClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 90 · function

```
void FFeaturedClasses::AddCommonComponentClasses(TArray<FNewClassInfo> & Array)
```

AST · строки 90–94

```
92 Вызывает Array.Add(FNewClassInfo(UActorComponent::StaticClass()))
93 Вызывает Array.Add(FNewClassInfo(USceneComponent::StaticClass()))
```

<a id="sym-1037849"></a>

## FFeaturedClasses::AddExtraComponentClasses

Source/Editor/GameProjectGeneration/Public/FeaturedClasses.inl, строка 97 · function

```
void FFeaturedClasses::AddExtraComponentClasses(TArray<FNewClassInfo> & Array)
```

AST · строки 97–103

```
99 Вызывает Array.Add(FNewClassInfo(UStaticMeshComponent::StaticClass()))
100 Вызывает Array.Add(FNewClassInfo(USkeletalMeshComponent::StaticClass()))
101 Вызывает Array.Add(FNewClassInfo(UCameraComponent::StaticClass()))
102 Вызывает Array.Add(FNewClassInfo(UDirectionalLightComponent::StaticClass()))
```

<a id="sym-1037850"></a>

## FGameProjectGenerationModule::StartupModule

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 38 · prototype

```
void FGameProjectGenerationModule::StartupModule()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037198)

Комментарий исходника

```
Called right after the plugin DLL has been loaded and the plugin object has been created
```

<a id="sym-1037851"></a>

## FGameProjectGenerationModule::ShutdownModule

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 43 · prototype

```
void FGameProjectGenerationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037199)

Комментарий исходника

```
Called before the plugin is unloaded, right before the plugin object is destroyed.
```

<a id="sym-1037852"></a>

## FGameProjectGenerationModule::Get

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 51 · function

```
FGameProjectGenerationModule & FGameProjectGenerationModule::Get()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static const FName ModuleName = "GameProjectGeneration";
54 Возвращает FModuleManager::LoadModuleChecked< FGameProjectGenerationModule >( ModuleName )
```

<a id="sym-1037853"></a>

## FGameProjectGenerationModule::CreateGameProjectDialog

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 58 · prototype

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateGameProjectDialog(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037200)

Комментарий исходника

```
Creates the game project dialog
```

<a id="sym-1037854"></a>

## FGameProjectGenerationModule::CreateNewClassDialog

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 61 · prototype

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateNewClassDialog(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037201)

Комментарий исходника

```
Creates a new class dialog for creating classes based on the passed-in class.
```

<a id="sym-1037855"></a>

## FGameProjectGenerationModule::CreateProjectBrowser

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 65 · prototype

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateProjectBrowser(bool bInShowHeaderBar=true,bool bInAllowScrolling=true)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037202)

Комментарий исходника

```
Creates the project browser widget
```

<a id="sym-1037856"></a>

## FGameProjectGenerationModule::CreateEmbeddedProjectBrowser

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 68 · prototype

```
TSharedRef<class SWidget> FGameProjectGenerationModule::CreateEmbeddedProjectBrowser()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037203)

Комментарий исходника

```
Creates the embedded project browser widget
```

<a id="sym-1037857"></a>

## FGameProjectGenerationModule::OpenAddCodeToProjectDialog

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 75 · prototype

```
void FGameProjectGenerationModule::OpenAddCodeToProjectDialog(const FAddToProjectConfig & Config=FAddToProjectConfig ())
```

[Разбор связанной реализации](symbols-1038.md#sym-1037204)

Комментарий исходника

```
Opens a dialog to add code files to the current project. 

@param	Config		Dialog configuration options
```

<a id="sym-1037858"></a>

## FGameProjectGenerationModule::OpenAddBlueprintToProjectDialog

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 82 · prototype

```
void FGameProjectGenerationModule::OpenAddBlueprintToProjectDialog(const FAddToProjectConfig & Config)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037205)

Комментарий исходника

```
Opens a dialog to add a new blueprint to the current project. 

@param	Config		Dialog configuration options
```

<a id="sym-1037859"></a>

## FGameProjectGenerationModule::DECLARE_EVENT

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 85 · prototype

```
FGameProjectGenerationModule::DECLARE_EVENT(FGameProjectGenerationModule,FAddCodeToProjectDialogOpenedEvent)
```

Явное объявление · строки 85–85

```
Объявляет событие. Аргументы объявления — (FGameProjectGenerationModule,FAddCodeToProjectDialogOpenedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1037860"></a>

## FGameProjectGenerationModule::OnAddCodeToProjectDialogOpened

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 86 · function

```
FAddCodeToProjectDialogOpenedEvent & FGameProjectGenerationModule::OnAddCodeToProjectDialogOpened()
```

Границы Ctags · строки 86–86

```
86 Возвращает AddCodeToProjectDialogOpenedEvent
```

<a id="sym-1037861"></a>

## FGameProjectGenerationModule::TryMakeProjectFileWriteable

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 89 · prototype

```
void FGameProjectGenerationModule::TryMakeProjectFileWriteable(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037206)

Комментарий исходника

```
Tries to make the project file writable. Prompts to check out as necessary.
```

<a id="sym-1037862"></a>

## FGameProjectGenerationModule::CheckForOutOfDateGameProjectFile

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 92 · prototype

```
void FGameProjectGenerationModule::CheckForOutOfDateGameProjectFile()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037207)

Комментарий исходника

```
Prompts the user to update their project file, if necessary.
```

<a id="sym-1037863"></a>

## FGameProjectGenerationModule::UpdateGameProject

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 95 · prototype

```
bool FGameProjectGenerationModule::UpdateGameProject(const FString & ProjectFile,const FString & EngineIdentifier,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037208)

Комментарий исходника

```
Updates the currently loaded project. Returns true if the project was updated successfully or if no update was needed
```

<a id="sym-1037864"></a>

## FGameProjectGenerationModule::UpdateCodeProject

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 98 · prototype

```
bool FGameProjectGenerationModule::UpdateCodeProject(FText & OutFailReason,FText & OutFailLog)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037209)

Комментарий исходника

```
Updates the current code project
```

<a id="sym-1037865"></a>

## FGameProjectGenerationModule::ProjectHasCodeFiles

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 101 · prototype

```
bool FGameProjectGenerationModule::ProjectHasCodeFiles()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037211)

Комментарий исходника

```
Gets the current projects source file count
```

<a id="sym-1037866"></a>

## FGameProjectGenerationModule::DetermineModuleIncludePath

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 104 · prototype

```
FString FGameProjectGenerationModule::DetermineModuleIncludePath(const FModuleContextInfo & ModuleInfo,const FString & FileRelativeTo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037212)

Комментарий исходника

```
Returns the path to the module's include header
```

<a id="sym-1037867"></a>

## FGameProjectGenerationModule::GetCurrentProjectModules

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 107 · prototype

```
const TArray<FModuleContextInfo> & FGameProjectGenerationModule::GetCurrentProjectModules()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037213)

Комментарий исходника

```
Get the information about any modules referenced in the .uproject file of the currently loaded project
```

<a id="sym-1037868"></a>

## FGameProjectGenerationModule::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 110 · prototype

```
bool FGameProjectGenerationModule::IsValidBaseClassForCreation(const UClass * InClass,const FModuleContextInfo & InModuleInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037214)

Комментарий исходника

```
Returns true if the specified class is a valid base class for the given module
```

<a id="sym-1037869"></a>

## FGameProjectGenerationModule::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 113 · prototype

```
bool FGameProjectGenerationModule::IsValidBaseClassForCreation(const UClass * InClass,const TArray<FModuleContextInfo> & InModuleInfoArray)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037215)

Комментарий исходника

```
Returns true if the specified class is a valid base class for any of the given modules
```

<a id="sym-1037870"></a>

## FGameProjectGenerationModule::GetProjectSourceDirectoryInfo

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 116 · prototype

```
void FGameProjectGenerationModule::GetProjectSourceDirectoryInfo(int32 & OutNumFiles,int64 & OutDirectorySize)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037216)

Комментарий исходника

```
Gets file and size info about the source directory
```

<a id="sym-1037871"></a>

## FGameProjectGenerationModule::CheckAndWarnProjectFilenameValid

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 119 · prototype

```
void FGameProjectGenerationModule::CheckAndWarnProjectFilenameValid()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037217)

Комментарий исходника

```
Warn the user if the project filename is invalid in case they renamed it outside the editor
```

<a id="sym-1037872"></a>

## FGameProjectGenerationModule::GenerateBasicSourceCode

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 122 · prototype

```
bool FGameProjectGenerationModule::GenerateBasicSourceCode(TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037210)

Комментарий исходника

```
Generate basic project source code
```

<a id="sym-1037873"></a>

## FGameProjectGenerationModule::UpdateSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 131 · prototype

```
void FGameProjectGenerationModule::UpdateSupportedTargetPlatforms(const FName & InPlatformName,const bool bIsSupported)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037218)

Комментарий исходника

```
Update the list of supported target platforms based upon the parameters provided
This will take care of checking out and saving the updated .uproject file automatically

@param	InPlatformName		Name of the platform to target (eg, WindowsClient)
@param	bIsSupported		true if the platform should be supported by this project, false if it should not
```

<a id="sym-1037874"></a>

## FGameProjectGenerationModule::ClearSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 134 · prototype

```
void FGameProjectGenerationModule::ClearSupportedTargetPlatforms()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037219)

Комментарий исходника

```
Clear the list of supported target platforms
```

<a id="sym-1037875"></a>

## FGameProjectGenerationModule::CreateProject

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 139 · prototype

```
bool FGameProjectGenerationModule::CreateProject(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog,TArray<FString> * OutCreatedFiles=nullptr)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037220)

Комментарий исходника

```
Creates the specified project file and all required folders. If TemplateFile is non-empty, it will be used as the template for creation. On failure, OutFailReason will be populated.
```

<a id="sym-1037876"></a>

## FGameProjectGenerationModule::OpenProject

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 142 · prototype

```
bool FGameProjectGenerationModule::OpenProject(const FString & InProjectFile,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037221)

Комментарий исходника

```
Opens the specified project, if it exists. Returns true if the project file is valid. On failure, OutFailReason will be populated.
```

<a id="sym-1037877"></a>

## FGameProjectGenerationModule::GetCategory

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 145 · function

```
TSharedPtr<const FTemplateCategory> FGameProjectGenerationModule::GetCategory(FName Type) const
```

Возвращает результат TemplateCategories.FindRef с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает TemplateCategories.FindRef(Type)
```

<a id="sym-1037878"></a>

## FGameProjectGenerationModule::GetAllTemplateCategories

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 147 · function

```
void FGameProjectGenerationModule::GetAllTemplateCategories(TArray<TSharedPtr<FTemplateCategory>> & OutCategories) const
```

Передаёт управление TemplateCategories.GenerateValueArray с аргументами OutCategories. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает TemplateCategories.GenerateValueArray(OutCategories)
```

<a id="sym-1037879"></a>

## FGameProjectGenerationModule::LoadTemplateCategories

Source/Editor/GameProjectGeneration/Public/GameProjectGenerationModule.h, строка 155 · prototype

```
void FGameProjectGenerationModule::LoadTemplateCategories()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037222)

<a id="sym-1037880"></a>

## FProjectInformation::FProjectInformation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 37 · prototype

```
FProjectInformation::FProjectInformation()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1037881"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 57 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FProjectDescriptorModifier,FProjectDescriptor &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FProjectDescriptorModifier,FProjectDescriptor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1037882"></a>

## GameProjectUtils::IsValidProjectFileForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 118 · prototype

```
UE_API bool GameProjectUtils::IsValidProjectFileForCreation(const FString & ProjectFile,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037244)

Комментарий исходника

```
Returns true if the project filename is properly formed and does not conflict with another project
```

<a id="sym-1037883"></a>

## GameProjectUtils::OpenProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 121 · prototype

```
UE_API bool GameProjectUtils::OpenProject(const FString & ProjectFile,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037245)

Комментарий исходника

```
Opens the specified project, if it exists. Returns true if the project file is valid. On failure, OutFailReason will be populated.
```

<a id="sym-1037884"></a>

## GameProjectUtils::OpenCodeIDE

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 124 · prototype

```
UE_API bool GameProjectUtils::OpenCodeIDE(const FString & ProjectFile,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037246)

Комментарий исходника

```
Opens the code editing IDE for the specified project, if it exists. Returns true if the IDE could be opened. On failure, OutFailReason will be populated.
```

<a id="sym-1037885"></a>

## GameProjectUtils::CreateProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 127 · prototype

```
UE_API bool GameProjectUtils::CreateProject(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog,TArray<FString> * OutCreatedFiles=nullptr)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037247)

Комментарий исходника

```
Creates the specified project file and all required folders. If TemplateFile is non-empty, it will be used as the template for creation. On failure, OutFailReason will be populated.
```

<a id="sym-1037886"></a>

## GameProjectUtils::CheckForOutOfDateGameProjectFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 130 · prototype

```
UE_API void GameProjectUtils::CheckForOutOfDateGameProjectFile()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037248)

Комментарий исходника

```
Prompts the user to update their project file, if necessary.
```

<a id="sym-1037887"></a>

## GameProjectUtils::CheckAndWarnProjectFilenameValid

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 133 · prototype

```
UE_API void GameProjectUtils::CheckAndWarnProjectFilenameValid()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037255)

Комментарий исходника

```
Warn the user if the project filename is invalid in case they renamed it outside the editor
```

<a id="sym-1037888"></a>

## GameProjectUtils::TryMakeProjectFileWriteable

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 136 · prototype

```
UE_API void GameProjectUtils::TryMakeProjectFileWriteable(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037344)

Комментарий исходника

```
Checks out the current project file (or prompts to make writable)
```

<a id="sym-1037889"></a>

## GameProjectUtils::UpdateGameProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 139 · prototype

```
UE_API bool GameProjectUtils::UpdateGameProject(const FString & ProjectFile,const FString & EngineIdentifier,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037259)

Комментарий исходника

```
Updates the given project file to an engine identifier. Returns true if the project was updated successfully or if no update was needed
```

<a id="sym-1037890"></a>

## GameProjectUtils::OpenAddToProjectDialog

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 147 · prototype

```
UE_API void GameProjectUtils::OpenAddToProjectDialog(const FAddToProjectConfig & Config,EClassDomain InDomain)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037260)

Комментарий исходника

```
Opens a dialog to add code files or blueprints to the current project.

@param	Config			Configuration options for the dialog
@param	InDomain		The domain of the class we're creating (native or blueprint)
```

<a id="sym-1037891"></a>

## GameProjectUtils::IsValidClassNameForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 150 · prototype

```
UE_API bool GameProjectUtils::IsValidClassNameForCreation(const FString & NewClassName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037261)

Комментарий исходника

```
Returns true if the specified class name is properly formed and does not conflict with another class
```

<a id="sym-1037892"></a>

## GameProjectUtils::IsValidClassNameForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 153 · prototype

```
UE_API bool GameProjectUtils::IsValidClassNameForCreation(const FString & NewClassName,const FModuleContextInfo & ModuleInfo,const TSet<FString> & DisallowedHeaderNames,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037262)

Комментарий исходника

```
Returns true if the specified class name is properly formed and does not conflict with another class, including source/header files
```

<a id="sym-1037893"></a>

## GameProjectUtils::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 156 · prototype

```
UE_API bool GameProjectUtils::IsValidBaseClassForCreation(const UClass * InClass,const FModuleContextInfo & InModuleInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037263)

Комментарий исходника

```
Returns true if the specified class is a valid base class for the given module
```

<a id="sym-1037894"></a>

## GameProjectUtils::IsValidBaseClassForCreation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 159 · prototype

```
UE_API bool GameProjectUtils::IsValidBaseClassForCreation(const UClass * InClass,const TArray<FModuleContextInfo> & InModuleInfoArray)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037265)

Комментарий исходника

```
Returns true if the specified class is a valid base class for any of the given modules
```

<a id="sym-1037895"></a>

## GameProjectUtils::AddCodeToProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 162 · prototype

```
UE_API EAddCodeToProjectResult GameProjectUtils::AddCodeToProject(const FString & NewClassName,const FString & NewClassPath,const FModuleContextInfo & ModuleInfo,const FNewClassInfo ParentClassInfo,const TSet<FString> & DisallowedHeaderNames,FString & OutHeaderFilePath,FString & OutCppFilePath,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037268)

Комментарий исходника

```
Adds new source code to the project. When returning Succeeded or FailedToHotReload, OutSyncFileAndLineNumber will be the the preferred target file to sync in the users code editing IDE, formatted for use with GenericApplication::GotoLineInSource
```

<a id="sym-1037896"></a>

## GameProjectUtils::AddCodeToProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 165 · prototype

```
UE_API EAddCodeToProjectResult GameProjectUtils::AddCodeToProject(const FString & NewClassName,const FString & NewClassPath,const FModuleContextInfo & ModuleInfo,const FNewClassInfo ParentClassInfo,const TSet<FString> & DisallowedHeaderNames,FString & OutHeaderFilePath,FString & OutCppFilePath,FText & OutFailReason,EReloadStatus & OutReloadStatus)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037269)

Комментарий исходника

```
Adds new source code to the project. When returning Succeeded or FailedToHotReload, OutSyncFileAndLineNumber will be the the preferred target file to sync in the users code editing IDE, formatted for use with GenericApplication::GotoLineInSource
```

<a id="sym-1037897"></a>

## GameProjectUtils::LoadTemplateCategories

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 168 · prototype

```
UE_API UTemplateCategories * GameProjectUtils::LoadTemplateCategories(const FString & RootDir)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037270)

Комментарий исходника

```
Loads a list of template categories defined in the TemplateCategories.ini file in the specified folder
```

<a id="sym-1037898"></a>

## GameProjectUtils::LoadTemplateDefs

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 171 · prototype

```
UE_API UTemplateProjectDefs * GameProjectUtils::LoadTemplateDefs(const FString & ProjectDirectory)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037271)

Комментарий исходника

```
Loads a template project definitions object from the TemplateDefs.ini file in the specified project
```

<a id="sym-1037899"></a>

## GameProjectUtils::GetProjectCodeFileCount

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 174 · prototype

```
UE_API int32 GameProjectUtils::GetProjectCodeFileCount()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037359)

Комментарий исходника

```
@return The number of code files in the currently loaded project
```

<a id="sym-1037900"></a>

## GameProjectUtils::GetProjectSourceDirectoryInfo

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 181 · prototype

```
UE_API void GameProjectUtils::GetProjectSourceDirectoryInfo(int32 & OutNumFiles,int64 & OutDirectorySize)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037360)

Комментарий исходника

```
Retrieves file and size info about the project's source directory
@param OutNumFiles Contains the number of files within the source directory
@param OutDirectorySize Contains the combined size of all files in the directory
```

<a id="sym-1037901"></a>

## GameProjectUtils::GetDefaultProjectTemplateFilename

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 184 · prototype

```
UE_API FString GameProjectUtils::GetDefaultProjectTemplateFilename()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037351)

Комментарий исходника

```
Returns the uproject template filename for the default project template.
```

<a id="sym-1037902"></a>

## GameProjectUtils::BuildCodeProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 187 · prototype

```
UE_API bool GameProjectUtils::BuildCodeProject(const FString & ProjectFilename)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037293)

Комментарий исходника

```
Compiles a project while showing a progress bar, and offers to open the IDE if it fails.
```

<a id="sym-1037903"></a>

## GameProjectUtils::GenerateCodeProjectFiles

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 190 · prototype

```
UE_API bool GameProjectUtils::GenerateCodeProjectFiles(const FString & ProjectFilename,FText & OutFailReason,FText & OutFailLog)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037294)

Комментарий исходника

```
Creates code project files for a new game project. On failure, OutFailReason and OutFailLog will be populated.
```

<a id="sym-1037904"></a>

## GameProjectUtils::IsEngineStarterContentAvailable

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 194 · function

```
bool GameProjectUtils::IsEngineStarterContentAvailable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-1037905"></a>

## GameProjectUtils::IsUsingEngineStarterContent

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 198 · function

```
bool GameProjectUtils::IsUsingEngineStarterContent(const FProjectInformation & ProjectInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1037906"></a>

## GameProjectUtils::IsStarterContentAvailableForProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 202 · function

```
bool GameProjectUtils::IsStarterContentAvailableForProject(const FProjectInformation & ProjectInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1037907"></a>

## GameProjectUtils::GetCurrentProjectModules

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 207 · prototype

```
UE_API const TArray<FModuleContextInfo> & GameProjectUtils::GetCurrentProjectModules()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037302)

Комментарий исходника

```
Get the information about any modules referenced in the .uproject file of the currently loaded project
```

<a id="sym-1037908"></a>

## GameProjectUtils::GetCurrentProjectPluginModules

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 212 · prototype

```
UE_API TArray<FModuleContextInfo> GameProjectUtils::GetCurrentProjectPluginModules()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037303)

Комментарий исходника

```
Get the information about any modules in any of the plugins in the currently loaded project (Ignores Engine Plugins)
```

<a id="sym-1037909"></a>

## GameProjectUtils::ResetCurrentProjectModulesCache

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 217 · prototype

```
UE_API void GameProjectUtils::ResetCurrentProjectModulesCache()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037301)

Комментарий исходника

```
Reset the cached result of information about any modules referenced in the .uproject file of the currently loaded project
```

<a id="sym-1037910"></a>

## GameProjectUtils::IsValidSourcePath

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 228 · prototype

```
UE_API bool GameProjectUtils::IsValidSourcePath(const FString & InPath,const FModuleContextInfo & ModuleInfo,FText * const OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037304)

Комментарий исходника

```
Check to see if the given path is a valid place to put source code for this project (exists within the source root path)

@param	InPath				The path to check
@param	ModuleInfo			Information about the module being validated
@param	OutFailReason		Optional parameter to fill with failure information

@return	true if the path is valid, false otherwise
```

<a id="sym-1037911"></a>

## GameProjectUtils::CalculateSourcePaths

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 241 · prototype

```
UE_API bool GameProjectUtils::CalculateSourcePaths(const FString & InPath,const FModuleContextInfo & ModuleInfo,FString & OutHeaderPath,FString & OutSourcePath,FText * const OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037305)

Комментарий исходника

```
Given the path provided, work out where generated .h and .cpp files would be placed

@param	InPath				The path to use a base
@param	ModuleInfo			Information about the module being validated
@param	OutHeaderPath		The path where the .h file should be placed
@param	OutSourcePath		The path where the .cpp file should be placed
@param	OutFailReason		Optional parameter to fill with failure information

@return	false if the paths are invalid
```

<a id="sym-1037912"></a>

## GameProjectUtils::GetClassLocation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 253 · prototype

```
UE_API bool GameProjectUtils::GetClassLocation(const FString & InPath,const FModuleContextInfo & ModuleInfo,EClassLocation & OutClassLocation,FText * const OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037306)

Комментарий исходника

```
Given the path provided, work out where it's located within the Source folder

@param	InPath				The path to use a base
@param	ModuleInfo			Information about the module being validated
@param	OutClassLocation	The location within the Source folder
@param	OutFailReason		Optional parameter to fill with failure information

@return	false if the paths are invalid
```

<a id="sym-1037913"></a>

## GameProjectUtils::DuplicateProjectForUpgrade

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 256 · prototype

```
UE_API EProjectDuplicateResult GameProjectUtils::DuplicateProjectForUpgrade(const FString & InProjectFile,FString & OutNewProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037307)

Комментарий исходника

```
Creates a copy of a project directory in order to upgrade it.
```

<a id="sym-1037914"></a>

## GameProjectUtils::UpdateSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 265 · prototype

```
UE_API void GameProjectUtils::UpdateSupportedTargetPlatforms(const FName & InPlatformName,const bool bIsSupported)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037311)

Комментарий исходника

```
Update the list of supported target platforms based upon the parameters provided
This will take care of checking out and saving the updated .uproject file automatically

@param	InPlatformName		Name of the platform to target (eg, WindowsClient)
@param	bIsSupported		true if the platform should be supported by this project, false if it should not
```

<a id="sym-1037915"></a>

## GameProjectUtils::ClearSupportedTargetPlatforms

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 268 · prototype

```
UE_API void GameProjectUtils::ClearSupportedTargetPlatforms()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037312)

Комментарий исходника

```
Clear the list of supported target platforms
```

<a id="sym-1037916"></a>

## GameProjectUtils::DetermineModuleIncludePath

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 271 · prototype

```
UE_API FString GameProjectUtils::DetermineModuleIncludePath(const FModuleContextInfo & ModuleInfo,const FString & FileRelativeTo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037320)

Комментарий исходника

```
Returns the path to the module's include header
```

<a id="sym-1037917"></a>

## GameProjectUtils::GenerateBasicSourceCode

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 274 · prototype

```
UE_API bool GameProjectUtils::GenerateBasicSourceCode(TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037289)

Комментарий исходника

```
Creates the basic source code for a new project. On failure, OutFailReason will be populated.
```

<a id="sym-1037918"></a>

## GameProjectUtils::GenerateGameModuleBuildFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 277 · prototype

```
UE_API bool GameProjectUtils::GenerateGameModuleBuildFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & PublicDependencyModuleNames,const TArray<FString> & PrivateDependencyModuleNames,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037327)

Комментарий исходника

```
Generates a Build.cs file for a game module
```

<a id="sym-1037919"></a>

## GameProjectUtils::GeneratePluginModuleBuildFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 280 · prototype

```
UE_API bool GameProjectUtils::GeneratePluginModuleBuildFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & PublicDependencyModuleNames,const TArray<FString> & PrivateDependencyModuleNames,FText & OutFailReason,bool bUseExplicitOrSharedPCHs=true)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037328)

Комментарий исходника

```
Generates a Build.cs file for a plugin module. Set 'bUseExplicitOrSharedPCHs' to false to disable IWYU conventions.
```

<a id="sym-1037920"></a>

## GameProjectUtils::GeneratePluginModuleCPPFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 283 · prototype

```
UE_API bool GameProjectUtils::GeneratePluginModuleCPPFile(const FString & CPPFileName,const FString & ModuleName,const FString & StartupSourceCode,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037334)

Комментарий исходника

```
Generates a module .cpp file, intended for plugin use
```

<a id="sym-1037921"></a>

## GameProjectUtils::GeneratePluginModuleHeaderFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 286 · prototype

```
UE_API bool GameProjectUtils::GeneratePluginModuleHeaderFile(const FString & HeaderFileName,const TArray<FString> & PublicHeaderIncludes,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037335)

Комментарий исходника

```
Generates a module .h file, intended for plugin use
```

<a id="sym-1037922"></a>

## GameProjectUtils::ProjectHasCodeFiles

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 289 · prototype

```
UE_API bool GameProjectUtils::ProjectHasCodeFiles()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037362)

Комментарий исходника

```
Returns true if the currently loaded project has code files
```

<a id="sym-1037923"></a>

## GameProjectUtils::ReadTemplateFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 292 · prototype

```
UE_API bool GameProjectUtils::ReadTemplateFile(const FString & TemplateFileName,FString & OutFileContents,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037315)

Комментарий исходника

```
Returns the contents of the specified template file
```

<a id="sym-1037924"></a>

## GameProjectUtils::WriteOutputFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 295 · prototype

```
UE_API bool GameProjectUtils::WriteOutputFile(const FString & OutputFilename,const FString & OutputFileContents,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037316)

Комментарий исходника

```
Writes an output file. OutputFilename includes a path
```

<a id="sym-1037925"></a>

## GameProjectUtils::MakeCommaDelimitedList

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 298 · prototype

```
UE_API FString GameProjectUtils::MakeCommaDelimitedList(const TArray<FString> & InList,bool bPlaceQuotesAroundEveryElement=true)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037318)

Комментарий исходника

```
Returns a comma delimited string comprised of all the elements in InList. If bPlaceQuotesAroundEveryElement, every element is within quotes.
```

<a id="sym-1037926"></a>

## GameProjectUtils::NameContainsOnlyLegalCharacters

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 301 · prototype

```
UE_API bool GameProjectUtils::NameContainsOnlyLegalCharacters(const FString & TestName,FString & OutIllegalCharacters)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037280)

Комментарий исходника

```
Checks the name for illegal characters
```

<a id="sym-1037927"></a>

## GameProjectUtils::NameMatchesPlatformModuleName

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 304 · prototype

```
UE_API bool GameProjectUtils::NameMatchesPlatformModuleName(const FString & TestName)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037281)

Комментарий исходника

```
Checks the name to see if it matches platform module names
```

<a id="sym-1037928"></a>

## GameProjectUtils::MakeIncludeList

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 307 · prototype

```
UE_API FString GameProjectUtils::MakeIncludeList(const TArray<FString> & InList)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037319)

Комментарий исходника

```
Returns a list of #include lines formed from InList
```

<a id="sym-1037929"></a>

## GameProjectUtils::DeleteCreatedFiles

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 310 · prototype

```
UE_API void GameProjectUtils::DeleteCreatedFiles(const FString & RootFolder,const TArray<FString> & CreatedFiles)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037285)

Комментарий исходника

```
Deletes the specified list of files that were created during file creation
```

<a id="sym-1037930"></a>

## GameProjectUtils::UpdateAdditionalPluginDirectory

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 320 · prototype

```
UE_API bool GameProjectUtils::UpdateAdditionalPluginDirectory(const FString & InDir,const bool bAddOrRemove)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037313)

Комментарий исходника

```
Update the list of plugin directories to scan
This will take care of checking out and saving the updated .uproject file automatically

@param	InDir directory to add/remove
@param	bAddOrRemove true if the directory should be added to this project, false if it should not
@return Whether the plugin directory list was changed
```

<a id="sym-1037931"></a>

## GameProjectUtils::GetDefaultBuildSettingsVersion

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 323 · prototype

```
UE_API const TCHAR * GameProjectUtils::GetDefaultBuildSettingsVersion()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037314)

Комментарий исходника

```
Gets the default build settings version for UBT
```

<a id="sym-1037932"></a>

## GameProjectUtils::AddHardwareConfigValues

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 328 · prototype

```
UE_API void GameProjectUtils::AddHardwareConfigValues(const FProjectInformation & InProjectInfo,TArray<FTemplateConfigValue> & ConfigValues)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037286)

Комментарий исходника

```
Add hardware-specific config values such as the target platform and RHI.
```

<a id="sym-1037933"></a>

## GameProjectUtils::GetStarterContentName

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 332 · function

```
FString GameProjectUtils::GetStarterContentName(const FProjectInformation & InProjectInfo)
```

AST · строки 332–332

```
332 Возвращает FString{}
```

<a id="sym-1037934"></a>

## GameProjectUtils::GenerateProjectFromScratch

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 335 · prototype

```
UE_API TOptional<FGuid> GameProjectUtils::GenerateProjectFromScratch(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037272)

Комментарий исходника

```
Generates a new project without using a template project
```

<a id="sym-1037935"></a>

## GameProjectUtils::CreateProjectFromTemplate

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 338 · prototype

```
UE_API TOptional<FGuid> GameProjectUtils::CreateProjectFromTemplate(const FProjectInformation & InProjectInfo,FText & OutFailReason,FText & OutFailLog,TArray<FString> * OutCreatedFiles=nullptr)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037275)

Комментарий исходника

```
Generates a new project using a template project
```

<a id="sym-1037936"></a>

## GameProjectUtils::SetEngineAssociationForForeignProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 341 · prototype

```
UE_API bool GameProjectUtils::SetEngineAssociationForForeignProject(const FString & ProjectFileName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037277)

Комментарий исходника

```
Sets the engine association for a new project. Handles foreign and non-foreign projects.
```

<a id="sym-1037937"></a>

## GameProjectUtils::InsertFeaturePacksIntoINIFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 345 · prototype

```
UE_API bool GameProjectUtils::InsertFeaturePacksIntoINIFile(const FProjectInformation & InProjectInfo,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037368)

Комментарий исходника

```
Insert any required feature packs into the DefaultGame.ini file
```

<a id="sym-1037938"></a>

## GameProjectUtils::AddSharedContentToProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 355 · prototype

```
UE_API bool GameProjectUtils::AddSharedContentToProject(const FProjectInformation & InProjectInfo,TArray<FString> & CreatedFiles,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037369)

Комментарий исходника

```
Insert the addition files from any feature packs specified in the temapalte defs file
@param InProjectInfo		Project infor to add content for
@param CreatedFiles		List of files we copied
@param OutFailReason		Failure reason (if any)

@returns true if no errors
```

<a id="sym-1037939"></a>

## GameProjectUtils::GetTemplateDefsFilename

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 358 · prototype

```
UE_API FString GameProjectUtils::GetTemplateDefsFilename()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037278)

Комментарий исходника

```
Returns the template defs ini filename
```

<a id="sym-1037940"></a>

## GameProjectUtils::GetIncludePathForFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 361 · prototype

```
UE_API FString GameProjectUtils::GetIncludePathForFile(const FString & InFullFilePath,const FString & ModuleRootPath)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037279)

Комментарий исходника

```
Returns the include header path for a given fully specified, normalized file path
```

<a id="sym-1037941"></a>

## GameProjectUtils::ProjectFileExists

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 364 · prototype

```
UE_API bool GameProjectUtils::ProjectFileExists(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037282)

Комментарий исходника

```
Returns true if the project file exists on disk
```

<a id="sym-1037942"></a>

## GameProjectUtils::AnyProjectFilesExistInFolder

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 367 · prototype

```
UE_API bool GameProjectUtils::AnyProjectFilesExistInFolder(const FString & Path)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037283)

Комментарий исходника

```
Returns true if any project files exist in the given folder
```

<a id="sym-1037943"></a>

## GameProjectUtils::CleanupIsEnabled

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 370 · prototype

```
UE_API bool GameProjectUtils::CleanupIsEnabled()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037284)

Комментарий исходника

```
Returns true if file cleanup on failure is enabled, false if not
```

<a id="sym-1037944"></a>

## GameProjectUtils::GenerateConfigFiles

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 373 · prototype

```
UE_API bool GameProjectUtils::GenerateConfigFiles(const FProjectInformation & InProjectInfo,TArray<FString> & OutCreatedFiles,FText & OutFailReason,FGuid & OutProjectID)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037287)

Комментарий исходника

```
Creates ini files for a new project. On failure, OutFailReason will be populated.
```

<a id="sym-1037945"></a>

## GameProjectUtils::GeneratePlatformConfigFiles

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 376 · prototype

```
UE_API bool GameProjectUtils::GeneratePlatformConfigFiles(const FProjectInformation & InProjectInfo,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037288)

Комментарий исходника

```
Creates new ini files for a specific project's platform configurations.
```

<a id="sym-1037946"></a>

## GameProjectUtils::GenerateBasicSourceCode

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 379 · prototype

```
UE_API bool GameProjectUtils::GenerateBasicSourceCode(const FString & NewProjectSourcePath,const FString & NewProjectName,const FString & NewProjectRoot,TArray<FString> & OutGeneratedStartupModuleNames,TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037291)

Комментарий исходника

```
Creates the basic source code for a new project. On failure, OutFailReason will be populated.
```

<a id="sym-1037947"></a>

## GameProjectUtils::GenerateGameFrameworkSourceCode

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 382 · prototype

```
UE_API bool GameProjectUtils::GenerateGameFrameworkSourceCode(const FString & NewProjectSourcePath,const FString & NewProjectName,TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037292)

Комментарий исходника

```
Creates the game framework source code for a new project (Pawn, GameMode, PlayerControlleR). On failure, OutFailReason will be populated.
```

<a id="sym-1037948"></a>

## GameProjectUtils::GenerateCodeProjectGenerationBatchFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 385 · prototype

```
UE_API bool GameProjectUtils::GenerateCodeProjectGenerationBatchFile(const FString & ProjectFolder,TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

Комментарий исходника

```
Creates the batch file to regenerate code projects.
```

<a id="sym-1037949"></a>

## GameProjectUtils::GenerateLaunchBatchFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 388 · prototype

```
UE_API bool GameProjectUtils::GenerateLaunchBatchFile(const FString & ProjectName,const FString & ProjectFolder,bool bLaunchEditor,TArray<FString> & OutCreatedFiles,FText & OutFailReason)
```

Комментарий исходника

```
Creates the batch file for launching the editor or game
```

<a id="sym-1037950"></a>

## GameProjectUtils::MakeCopyrightLine

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 391 · prototype

```
UE_API FString GameProjectUtils::MakeCopyrightLine()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037317)

Комментарий исходника

```
Returns the copyright line used at the top of all files
```

<a id="sym-1037951"></a>

## GameProjectUtils::GenerateClassHeaderFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 394 · prototype

```
UE_API bool GameProjectUtils::GenerateClassHeaderFile(const FString & NewHeaderFileName,const FString UnPrefixedClassName,const FNewClassInfo ParentClassInfo,const TArray<FString> & ClassSpecifierList,const FString & ClassProperties,const FString & ClassFunctionDeclarations,FString & OutSyncLocation,const FModuleContextInfo & ModuleInfo,bool bDeclareConstructor,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037323)

Комментарий исходника

```
Generates a header file for a UObject class. OutSyncLocation is a string representing the preferred cursor sync location for this file after creation.
```

<a id="sym-1037952"></a>

## GameProjectUtils::HarvestCursorSyncLocation

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 397 · prototype

```
UE_API void GameProjectUtils::HarvestCursorSyncLocation(FString & FinalOutput,FString & OutSyncLocation)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037367)

Комментарий исходника

```
Finds the cursor sync location in the source file and reports it back as a string
```

<a id="sym-1037953"></a>

## GameProjectUtils::GenerateClassCPPFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 400 · prototype

```
UE_API bool GameProjectUtils::GenerateClassCPPFile(const FString & NewCPPFileName,const FString UnPrefixedClassName,const FNewClassInfo ParentClassInfo,const TArray<FString> & AdditionalIncludes,const TArray<FString> & PropertyOverrides,const FString & AdditionalMemberDefinitions,FString & OutSyncLocation,const FModuleContextInfo & ModuleInfo,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037326)

Комментарий исходника

```
Generates a cpp file for a UObject class
```

<a id="sym-1037954"></a>

## GameProjectUtils::GenerateGameModuleTargetFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 403 · prototype

```
UE_API bool GameProjectUtils::GenerateGameModuleTargetFile(const FString & NewTargetFileName,const FString & ModuleName,const TArray<FString> & ExtraModuleNames,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037329)

Комментарий исходника

```
Generates a Target.cs file for a game module
```

<a id="sym-1037955"></a>

## GameProjectUtils::GenerateEditorModuleBuildFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 406 · prototype

```
UE_API bool GameProjectUtils::GenerateEditorModuleBuildFile(const FString & NewBuildFileName,const FString & ModuleName,const TArray<FString> & PublicDependencyModuleNames,const TArray<FString> & PrivateDependencyModuleNames,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037330)

Комментарий исходника

```
Generates a Build.cs file for a Editor module
```

<a id="sym-1037956"></a>

## GameProjectUtils::GenerateEditorModuleTargetFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 409 · prototype

```
UE_API bool GameProjectUtils::GenerateEditorModuleTargetFile(const FString & NewTargetFileName,const FString & ModuleName,const TArray<FString> & ExtraModuleNames,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037331)

Комментарий исходника

```
Generates a Target.cs file for a Editor module
```

<a id="sym-1037957"></a>

## GameProjectUtils::GenerateGameModuleCPPFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 412 · prototype

```
UE_API bool GameProjectUtils::GenerateGameModuleCPPFile(const FString & NewGameModuleCPPFileName,const FString & ModuleName,const FString & GameName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037332)

Комментарий исходника

```
Generates a main game module cpp file
```

<a id="sym-1037958"></a>

## GameProjectUtils::GenerateGameModuleHeaderFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 415 · prototype

```
UE_API bool GameProjectUtils::GenerateGameModuleHeaderFile(const FString & NewGameModuleHeaderFileName,const TArray<FString> & PublicHeaderIncludes,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037333)

Комментарий исходника

```
Generates a main game module header file
```

<a id="sym-1037959"></a>

## GameProjectUtils::ReplaceWildcard

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 428 · prototype

```
UE_API FString GameProjectUtils::ReplaceWildcard(const FString & Input,const FString & From,const FString & To,bool bLeadingTab=false,bool bTrailingNewLine=false)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037336)

Комментарий исходника

```
Replace a wildcard with another string

@param Input				The input string
@param From				The wildcard to be replaced
@param To					The text the wildcard should be replaced with
@param bLeadingTab		If the line where the wildcard is located starts with a tab
@param bTrailingNewLine	If the line where the wildcard is located ends with a new line

@return the input string after replacement of the wildcard
```

<a id="sym-1037960"></a>

## GameProjectUtils::OnUpdateProjectConfirm

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 431 · prototype

```
UE_API void GameProjectUtils::OnUpdateProjectConfirm()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037337)

Комментарий исходника

```
Handler for when the user confirms a project update
```

<a id="sym-1037961"></a>

## GameProjectUtils::GetProjectCodeFilenames

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 434 · prototype

```
UE_API void GameProjectUtils::GetProjectCodeFilenames(TArray<FString> & OutProjectCodeFilenames)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037358)

Комментарий исходника

```
@param OutProjectCodeFilenames Contains the filenames of the project source code files
```

<a id="sym-1037962"></a>

## GameProjectUtils::UpdateProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 441 · prototype

```
UE_API void GameProjectUtils::UpdateProject(const FProjectDescriptorModifier & Modifier)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037338)

Комментарий исходника

```
Updates the projects and modifies FProjectDescriptor accordingly to given modifier.

@param Modifier	Callback delegate that will modify the project descriptor accordingly.
```

<a id="sym-1037963"></a>

## GameProjectUtils::UpdateProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 446 · prototype

```
UE_API void GameProjectUtils::UpdateProject()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037339)

Комментарий исходника

```
Updates the project file.
```

<a id="sym-1037964"></a>

## GameProjectUtils::UpdateProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 453 · prototype

```
UE_API void GameProjectUtils::UpdateProject(const TArray<FString> * StartupModuleNames)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037341)

Комментарий исходника

```
Updates the projects, and optionally the modules names

@param StartupModuleNames	if specified, replaces the existing module names with this version
```

<a id="sym-1037965"></a>

## GameProjectUtils::OnUpdateProjectCancel

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 456 · prototype

```
UE_API void GameProjectUtils::OnUpdateProjectCancel()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037343)

Комментарий исходника

```
Handler for when the user opts out of a project update
```

<a id="sym-1037966"></a>

## GameProjectUtils::UpdateGameProjectFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 468 · prototype

```
UE_API bool GameProjectUtils::UpdateGameProjectFile(const FString & ProjectFilename,const FString & EngineIdentifier,const TArray<FString> * StartupModuleNames,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037348)

Комментарий исходника

```
Updates the loaded game project file to the current version and to use the given modules

@param ProjectFilename		The name of the project (used to checkout from source control)
@param EngineIdentifier		The identifier for the engine to open the project with
@param StartupModuleNames	if specified, replaces the existing module names with this version
@param OutFailReason			Out, if unsuccessful this is the reason why

@return true, if successful
```

<a id="sym-1037967"></a>

## GameProjectUtils::UpdateGameProjectFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 480 · prototype

```
UE_API bool GameProjectUtils::UpdateGameProjectFile(const FString & ProjectFilename,const FString & EngineIdentifier,const FProjectDescriptorModifier & Modifier,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037345)

Комментарий исходника

```
Updates the loaded game project file to the current version and modifies FProjectDescriptor accordingly to given modifier.

@param ProjectFilename		The name of the project (used to checkout from source control)
@param EngineIdentifier		The identifier for the engine to open the project with
@param Modifier				Callback delegate that will modify the project descriptor accordingly.
@param OutFailReason			Out, if unsuccessful this is the reason why

@return true, if successful
```

<a id="sym-1037968"></a>

## GameProjectUtils::UpdateGameProjectFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 491 · prototype

```
UE_API bool GameProjectUtils::UpdateGameProjectFile(const FString & ProjectFilename,const FString & EngineIdentifier,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037346)

Комментарий исходника

```
Updates the loaded game project file to the current version.

@param ProjectFilename		The name of the project (used to checkout from source control)
@param EngineIdentifier		The identifier for the engine to open the project with
@param OutFailReason			Out, if unsuccessful this is the reason why

@return true, if successful
```

<a id="sym-1037969"></a>

## GameProjectUtils::CheckoutGameProjectFile

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 494 · prototype

```
UE_API bool GameProjectUtils::CheckoutGameProjectFile(const FString & ProjectFilename,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037350)

Комментарий исходника

```
Checks the specified game project file out from source control
```

<a id="sym-1037970"></a>

## GameProjectUtils::AddCodeToProject_Internal

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 497 · prototype

```
UE_API EAddCodeToProjectResult GameProjectUtils::AddCodeToProject_Internal(const FString & NewClassName,const FString & NewClassPath,const FModuleContextInfo & ModuleInfo,const FNewClassInfo ParentClassInfo,const TSet<FString> & DisallowedHeaderNames,FString & OutHeaderFilePath,FString & OutCppFilePath,FText & OutFailReason,EReloadStatus & OutReloadStatus)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037364)

Комментарий исходника

```
Internal handler for AddCodeToProject
```

<a id="sym-1037971"></a>

## GameProjectUtils::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 500 · prototype

```
GameProjectUtils::DECLARE_DELEGATE_RetVal_OneParam(bool,FDoesClassNeedAPIExportCallback,const FString &)
```

Явное объявление · строки 500–500

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FDoesClassNeedAPIExportCallback,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1037972"></a>

## GameProjectUtils::IsValidBaseClassForCreation_Internal

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 501 · prototype

```
UE_API bool GameProjectUtils::IsValidBaseClassForCreation_Internal(const UClass * InClass,const FDoesClassNeedAPIExportCallback & InDoesClassNeedAPIExport)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037267)

<a id="sym-1037973"></a>

## GameProjectUtils::OnWarningReasonOk

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 504 · prototype

```
UE_API void GameProjectUtils::OnWarningReasonOk()
```

[Разбор связанной реализации](symbols-1038.md#sym-1037256)

Комментарий исходника

```
Handler for the user confirming they've read the name legnth warning
```

<a id="sym-1037974"></a>

## GameProjectUtils::FindSourceFileInProject

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 507 · prototype

```
UE_API bool GameProjectUtils::FindSourceFileInProject(const FString & InFilename,const FString & InSearchPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037366)

Комментарий исходника

```
Given a source file name, find its location within the project
```

<a id="sym-1037975"></a>

## GameProjectUtils::GetRequiredAdditionalDependencies

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 516 · prototype

```
UE_API TArray<FString> GameProjectUtils::GetRequiredAdditionalDependencies(const FNewClassInfo & ClassInfo)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037363)

Комментарий исходника

```
Gets required additional dependencies for fresh project for given class info.

@param ClassInfo Given class info.

@returns Array of required dependencies.
```

<a id="sym-1037976"></a>

## GameProjectUtils::UpdateStartupModuleNames

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 526 · prototype

```
UE_API bool GameProjectUtils::UpdateStartupModuleNames(FProjectDescriptor & Descriptor,const TArray<FString> * StartupModuleNames)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037257)

Комментарий исходника

```
Updates startup module names in project descriptor.

@param Descriptor Descriptor to update.
@param StartupModuleNames Modules to fill.

@returns True if descriptor has been modified. False otherwise.
```

<a id="sym-1037977"></a>

## GameProjectUtils::UpdateRequiredAdditionalDependencies

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 537 · prototype

```
UE_API bool GameProjectUtils::UpdateRequiredAdditionalDependencies(FProjectDescriptor & Descriptor,TArray<FString> & RequiredDependencies,const FString & ModuleName)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037258)

Комментарий исходника

```
Updates additional dependencies in project descriptor.

@param Descriptor Descriptor to update.
@param RequiredDependencies Required dependencies.
@param ModuleName Module name for which those dependencies are required.

@returns True if descriptor has been modified. False otherwise.
```

<a id="sym-1037978"></a>

## GameProjectUtils::UpdateProject_Impl

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 544 · prototype

```
UE_API void GameProjectUtils::UpdateProject_Impl(const FProjectDescriptorModifier * Modifier)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037340)

Комментарий исходника

```
Updates the projects and modifies FProjectDescriptor accordingly to given modifier.

@param Modifier	Callback delegate that will modify the project descriptor accordingly.
```

<a id="sym-1037979"></a>

## GameProjectUtils::UpdateGameProjectFile_Impl

Source/Editor/GameProjectGeneration/Public/GameProjectUtils.h, строка 556 · prototype

```
UE_API bool GameProjectUtils::UpdateGameProjectFile_Impl(const FString & ProjectFilename,const FString & EngineIdentifier,const FProjectDescriptorModifier * Modifier,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1038.md#sym-1037347)

Комментарий исходника

```
Updates the loaded game project file to the current version and modifies FProjectDescriptor accordingly to given modifier.

@param ProjectFilename		The name of the project (used to checkout from source control)
@param EngineIdentifier		The identifier for the engine to open the project with
@param Modifier				Callback delegate that will modify the project descriptor accordingly.
@param OutFailReason			Out, if unsuccessful this is the reason why

@return true, if successful
```

<a id="sym-1037980"></a>

## FGameplayDebuggerCategoryConfigCustomization::CustomizeHeader

Source/Editor/GameplayDebugger/Private/GameplayDebuggerCategoryConfigCustomization.cpp, строка 16 · function

```
void FGameplayDebuggerCategoryConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–37

```
18 Записывает в CategoryNameProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerCategoryConfig, CategoryName))
19 Записывает в SlotIdxProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerCategoryConfig, SlotIdx))
20 Записывает в ActiveInGameProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerCategoryConfig, ActiveInGame))
21 Записывает в ActiveInSimulateProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerCategoryConfig, ActiveInSimulate))
23 Объявляет — FSimpleDelegate RefreshHeaderDelegate = FSimpleDelegate::CreateSP(this, &FGameplayDebuggerCategoryConfigCustomization::OnChildValueChanged);
24 Вызывает StructPropertyHandle->SetOnChildPropertyValueChanged(RefreshHeaderDelegate)
25 Вызывает OnChildValueChanged()
27 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent().VAlign(VAlign_Center).MinDesiredWidth(300.0f) [ SNew(STextBlock) .Text(this, &FGameplayDebuggerCategoryConfigCustomization::GetHeaderDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1037981"></a>

## FGameplayDebuggerCategoryConfigCustomization::CustomizeChildren

Source/Editor/GameplayDebugger/Private/GameplayDebuggerCategoryConfigCustomization.cpp, строка 39 · function

```
void FGameplayDebuggerCategoryConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 39–54

```
41 Объявляет — uint32 NumChildProps = 0;
42 Вызывает StructPropertyHandle->GetNumChildren(NumChildProps)
44 Цикл — for (uint32 Idx = 0; Idx < NumChildProps; Idx++)
46   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructPropertyHandle->GetChildHandle(Idx);
47   Если (PropHandle->GetProperty() && PropHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGameplayDebuggerCategoryConfig, CategoryName))
49     Переходит к следующей итерации — continue;
52   Вызывает StructBuilder.AddProperty(PropHandle.ToSharedRef())
```

<a id="sym-1037982"></a>

## FGameplayDebuggerCategoryConfigCustomization::OnChildValueChanged

Source/Editor/GameplayDebugger/Private/GameplayDebuggerCategoryConfigCustomization.cpp, строка 56 · function

```
void FGameplayDebuggerCategoryConfigCustomization::OnChildValueChanged()
```

AST · строки 56–90

```
58 Объявляет — FString CategoryNameValue;
59 Если (CategoryNameProp.IsValid())
61   Вызывает CategoryNameProp->GetValue(CategoryNameValue)
64 Объявляет — int32 SlotIdxValue = -1;
65 Если (SlotIdxProp.IsValid())
67   Вызывает SlotIdxProp->GetValue(SlotIdxValue)
70 Объявляет — uint8 ActiveInGameValue = 0;
71 Если (ActiveInGameProp.IsValid())
73   Вызывает ActiveInGameProp->GetValue(ActiveInGameValue)
76 Объявляет — uint8 ActiveInSimulateValue = 0;
77 Если (ActiveInSimulateProp.IsValid())
79   Вызывает ActiveInSimulateProp->GetValue(ActiveInSimulateValue)
82 Записывает в CachedHeader значение FText::FromString(FString::Printf(TEXT("[%s]:%s%s%s"), SlotIdxValue < 0 ? TEXT("-") : *TTypeToString<int32>::ToString(SlotIdxValue), CategoryNameValue.Len() ? *CategoryNameValue : TEXT("??"), (ActiveInGameValue == (uint8)EGameplayDebuggerOverrideMode::UseDefault) ? TEXT("") : (ActiveInGameValue == (uint8)EGameplayDebuggerOverrideMode::Enable) ? TEXT(" game:ON") : TEXT(" game:OFF"), (ActiveInSimulateValue == (uint8)EGameplayDebuggerOverrideMode::UseDefault) ? TEXT("") : (ActiveInSimulateValue == (uint8)EGameplayDebuggerOverrideMode::Enable) ? TEXT(" simulate:ON") : TEXT(" simulate:OFF") ))
```

<a id="sym-1037983"></a>

## FGameplayDebuggerEdMode::Enter

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 16 · function

```
void FGameplayDebuggerEdMode::Enter()
```

AST · строки 16–28

```
18 Вызывает FEdMode::Enter()
20 Если (!Toolkit.IsValid())
22   Записывает в Toolkit значение MakeShareable(new FGameplayDebuggerToolkit(this))
23   Вызывает Toolkit->Init(Owner->GetToolkitHost())
26 Записывает в bPrevGAreScreenMessagesEnabled значение GAreScreenMessagesEnabled
27 Записывает в GAreScreenMessagesEnabled значение false
```

<a id="sym-1037984"></a>

## FGameplayDebuggerEdMode::Exit

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 30 · function

```
void FGameplayDebuggerEdMode::Exit()
```

AST · строки 30–46

```
32 Если (Toolkit.IsValid())
34   Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
35   Вызывает Toolkit.Reset()
38 Если (FocusedViewport)
40   Вызывает EnableViewportClientFlags(FocusedViewport, false)
41   Записывает в FocusedViewport значение nullptr
44 Вызывает FEdMode::Exit()
45 Записывает в GAreScreenMessagesEnabled значение bPrevGAreScreenMessagesEnabled
```

<a id="sym-1037985"></a>

## FGameplayDebuggerEdMode::EnableViewportClientFlags

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 48 · function

```
void FGameplayDebuggerEdMode::EnableViewportClientFlags(FEditorViewportClient * ViewportClient,bool bEnable)
```

Выполняет присваивание ViewportClient->bUseNumpadCameraControl из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в ViewportClient->bUseNumpadCameraControl значение false
```

<a id="sym-1037986"></a>

## FGameplayDebuggerEdMode::ReceivedFocus

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 53 · function

```
bool FGameplayDebuggerEdMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 53–58

```
55 Вызывает EnableViewportClientFlags(ViewportClient, true)
56 Записывает в FocusedViewport значение ViewportClient
57 Возвращает false
```

<a id="sym-1037987"></a>

## FGameplayDebuggerEdMode::LostFocus

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 60 · function

```
bool FGameplayDebuggerEdMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 60–65

```
62 Вызывает EnableViewportClientFlags(ViewportClient, false)
63 Записывает в FocusedViewport значение nullptr
64 Возвращает false
```

<a id="sym-1037988"></a>

## FGameplayDebuggerEdMode::InputKey

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 67 · function

```
bool FGameplayDebuggerEdMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 67–102

```
69 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
70   Объявляет — UWorld* MyWorld = GetWorld();
71   Объявляет — APlayerController* LocalPC = GEngine->GetFirstLocalPlayerController(MyWorld);
73   Если (LocalPC && InViewportClient)
79     Объявляет — AGameplayDebuggerPlayerManager& PlayerManager = AGameplayDebuggerPlayerManager::GetCurrent(MyWorld);
80     Объявляет — const FGameplayDebuggerPlayerData* DataPtr = PlayerManager.GetPlayerData(*LocalPC);
82     Если (DataPtr && DataPtr->InputComponent && DataPtr->Controller && DataPtr->Controller->IsKeyBound(InKey.GetFName()))
84       Объявляет — const FInputChord ActiveChord(InKey, InViewportClient->IsShiftPressed(), InViewportClient->IsCtrlPressed(), InViewportClient->IsAltPressed(), InViewportClient->IsCmdPressed());
87       Объявляет — const int32 NumBindings = DataPtr->InputComponent->KeyBindings.Num();
88       Цикл — for (int32 Idx = 0; Idx < NumBindings; Idx++)
90         Объявляет — const FInputKeyBinding& KeyBinding = DataPtr->InputComponent->KeyBindings[Idx];
91         Если (KeyBinding.KeyEvent == InEvent && KeyBinding.Chord == ActiveChord && KeyBinding.KeyDelegate.IsBound())
93           Вызывает KeyBinding.KeyDelegate.Execute(InKey)
97       Возвращает true
101 Возвращает false
```

<a id="sym-1037989"></a>

## FGameplayDebuggerEdMode::Tick

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 104 · function

```
void FGameplayDebuggerEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 104–110

```
106 Если (ViewportClient == nullptr || !ViewportClient->EngineShowFlags.DebugAI)
108   Вызывает Owner->DeactivateMode(FGameplayDebuggerEdMode::EM_GameplayDebugger)
```

<a id="sym-1037990"></a>

## FGameplayDebuggerEdMode::SafeOpenMode

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 112 · function

```
void FGameplayDebuggerEdMode::SafeOpenMode()
```

AST · строки 112–122

```
115 Если (IsRunningCommandlet())
117   Завершает вызов без значения
121 Вызывает GLevelEditorModeTools()
```

<a id="sym-1037991"></a>

## FGameplayDebuggerEdMode::SafeCloseMode

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEdMode.cpp, строка 124 · function

```
void FGameplayDebuggerEdMode::SafeCloseMode()
```

AST · строки 124–141

```
127 Если (IsRunningCommandlet())
129   Завершает вызов без значения
137 Если (IsEngineExitRequested() == false && GLevelEditorModeTools().HasToolkitHost())
139   Вызывает GLevelEditorModeTools().DeactivateMode(FGameplayDebuggerEdMode::EM_GameplayDebugger)
```

<a id="sym-1037992"></a>

## IMPLEMENT_MODULE

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEditorModule.cpp, строка 17 · function

```
IMPLEMENT_MODULE(FGameplayDebuggerEditorModule,GameplayDebuggerEditor)
```

Границы Ctags · строки 17–31

```
21 Вызывает FGameplayDebuggerModule::OnLocalControllerInitialized.AddRaw(this, &FGameplayDebuggerEditorModule::OnLocalControllerInitialized)
22 Вызывает FGameplayDebuggerModule::OnLocalControllerUninitialized.AddRaw(this, &FGameplayDebuggerEditorModule::OnLocalControllerUninitialized)
23 Вызывает FGameplayDebuggerModule::OnDebuggerEdModeActivation.AddRaw(this, &FGameplayDebuggerEditorModule::OnDebuggerEdModeActivation)
25 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
26 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("GameplayDebuggerCategoryConfig", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayDebuggerCategoryConfigCustomization::MakeInstance))
27 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("GameplayDebuggerExtensionConfig", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayDebuggerExtensionConfigCustomization::MakeInstance))
28 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("GameplayDebuggerInputConfig", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayDebuggerInputConfigCustomization::MakeInstance))
30 Вызывает FEditorModeRegistry::Get().RegisterMode<FGameplayDebuggerEdMode>(FGameplayDebuggerEdMode::EM_GameplayDebugger)
```

<a id="sym-1037993"></a>

## FGameplayDebuggerEditorModule::ShutdownModule

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEditorModule.cpp, строка 33 · function

```
void FGameplayDebuggerEditorModule::ShutdownModule()
```

AST · строки 33–44

```
35 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
36 Если (PropertyEditorModule)
38   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("GameplayDebuggerCategoryConfig")
39   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("GameplayDebuggerExtensionConfig")
40   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("GameplayDebuggerInputConfig")
43 Вызывает FEditorModeRegistry::Get().UnregisterMode(FGameplayDebuggerEdMode::EM_GameplayDebugger)
```

<a id="sym-1037994"></a>

## FGameplayDebuggerEditorModule::OnDebuggerEdModeActivation

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEditorModule.cpp, строка 46 · function

```
void FGameplayDebuggerEditorModule::OnDebuggerEdModeActivation()
```

AST · строки 46–49

```
48 Вызывает GLevelEditorModeTools().ActivateMode(FGameplayDebuggerEdMode::EM_GameplayDebugger)
```

<a id="sym-1037995"></a>

## FGameplayDebuggerEditorModule::OnLocalControllerInitialized

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEditorModule.cpp, строка 51 · function

```
void FGameplayDebuggerEditorModule::OnLocalControllerInitialized()
```

Передаёт управление FGameplayDebuggerEdMode::SafeOpenMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FGameplayDebuggerEdMode::SafeOpenMode()
```

<a id="sym-1037996"></a>

## FGameplayDebuggerEditorModule::OnLocalControllerUninitialized

Source/Editor/GameplayDebugger/Private/GameplayDebuggerEditorModule.cpp, строка 56 · function

```
void FGameplayDebuggerEditorModule::OnLocalControllerUninitialized()
```

Передаёт управление FGameplayDebuggerEdMode::SafeCloseMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает FGameplayDebuggerEdMode::SafeCloseMode()
```

<a id="sym-1037997"></a>

## FGameplayDebuggerExtensionConfigCustomization::CustomizeHeader

Source/Editor/GameplayDebugger/Private/GameplayDebuggerExtensionConfigCustomization.cpp, строка 16 · function

```
void FGameplayDebuggerExtensionConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–35

```
18 Записывает в ExtensionNameProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerExtensionConfig, ExtensionName))
19 Записывает в UseExtensionProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerExtensionConfig, UseExtension))
21 Объявляет — FSimpleDelegate RefreshHeaderDelegate = FSimpleDelegate::CreateSP(this, &FGameplayDebuggerExtensionConfigCustomization::OnChildValueChanged);
22 Вызывает StructPropertyHandle->SetOnChildPropertyValueChanged(RefreshHeaderDelegate)
23 Вызывает OnChildValueChanged()
25 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent().VAlign(VAlign_Center).MinDesiredWidth(300.0f) [ SNew(STextBlock) .Text(this, &FGameplayDebuggerExtensionConfigCustomization::GetHeaderDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1037998"></a>

## FGameplayDebuggerExtensionConfigCustomization::CustomizeChildren

Source/Editor/GameplayDebugger/Private/GameplayDebuggerExtensionConfigCustomization.cpp, строка 37 · function

```
void FGameplayDebuggerExtensionConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 37–52

```
39 Объявляет — uint32 NumChildProps = 0;
40 Вызывает StructPropertyHandle->GetNumChildren(NumChildProps)
42 Цикл — for (uint32 Idx = 0; Idx < NumChildProps; Idx++)
44   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = StructPropertyHandle->GetChildHandle(Idx);
45   Если (PropHandle->GetProperty() && PropHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGameplayDebuggerExtensionConfig, ExtensionName))
47     Переходит к следующей итерации — continue;
50   Вызывает StructBuilder.AddProperty(PropHandle.ToSharedRef())
```

<a id="sym-1037999"></a>

## FGameplayDebuggerExtensionConfigCustomization::OnChildValueChanged

Source/Editor/GameplayDebugger/Private/GameplayDebuggerExtensionConfigCustomization.cpp, строка 54 · function

```
void FGameplayDebuggerExtensionConfigCustomization::OnChildValueChanged()
```

AST · строки 54–73

```
56 Объявляет — FString ExtensionNameValue;
57 Если (ExtensionNameProp.IsValid())
59   Вызывает ExtensionNameProp->GetValue(ExtensionNameValue)
62 Объявляет — uint8 UseExtensionValue = 0;
63 Если (UseExtensionProp.IsValid())
65   Вызывает UseExtensionProp->GetValue(UseExtensionValue)
68 Записывает в CachedHeader значение FText::FromString(FString::Printf(TEXT("%s %s"), ExtensionNameValue.Len() ? *ExtensionNameValue : TEXT("??"), (UseExtensionValue == (uint8)EGameplayDebuggerOverrideMode::UseDefault) ? TEXT("") : (UseExtensionValue == (uint8)EGameplayDebuggerOverrideMode::Enable) ? TEXT("is enabled") : TEXT("is disabled") ))
```

<a id="sym-1038000"></a>

## FGameplayDebuggerInputConfigCustomization::CustomizeHeader

Source/Editor/GameplayDebugger/Private/GameplayDebuggerInputConfigCustomization.cpp, строка 16 · function

```
void FGameplayDebuggerInputConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–39

```
18 Записывает в ConfigNameProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, ConfigName))
19 Записывает в KeyProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, Key))
20 Записывает в ModShiftProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, bModShift))
21 Записывает в ModCtrlProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, bModCtrl))
22 Записывает в ModAltProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, bModAlt))
23 Записывает в ModCmdProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayDebuggerInputConfig, bModCmd))
25 Объявляет — FSimpleDelegate RefreshHeaderDelegate = FSimpleDelegate::CreateSP(this, &FGameplayDebuggerInputConfigCustomization::OnChildValueChanged);
26 Вызывает StructPropertyHandle->SetOnChildPropertyValueChanged(RefreshHeaderDelegate)
27 Вызывает OnChildValueChanged()
29 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent().VAlign(VAlign_Center).MinDesiredWidth(300.0f) [ SNew(STextBlock) .Text(this, &FGameplayDebuggerInputConfigCustomization::GetHeaderDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

