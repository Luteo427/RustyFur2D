# Записи 1141001–1142000

[По модулям](README.md) · [Предыдущий том](symbols-1141.md) · [Следующий том](symbols-1143.md)

<a id="sym-1141001"></a>

## FMainMRUFavoritesList::MRUItemPassesCurrentFilter

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 127 · prototype

```
bool FMainMRUFavoritesList::MRUItemPassesCurrentFilter(int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130941)

Комментарий исходника

```
Checks the MRU item specified by the provided index against the optional 'DoesMRUFavoritesItemPassFilterDelegate'.

@param ItemIndex Index of the MRU item to check

@return true if the item specified by the index passes the filter or if no filter has been provided; false if it does not pass the filter
```

<a id="sym-1141002"></a>

## FMRUList::FMRUList

Source/Editor/UnrealEd/Public/MRUList.h, строка 21 · prototype

```
FMRUList::FMRUList(const FString & InINISection,const int32 InitMaxItems=12)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130942)

<a id="sym-1141003"></a>

## FMRUList::~FMRUList

Source/Editor/UnrealEd/Public/MRUList.h, строка 22 · prototype

```
FMRUList::~FMRUList()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130943)

<a id="sym-1141004"></a>

## FMRUList::ReadFromINI

Source/Editor/UnrealEd/Public/MRUList.h, строка 24 · prototype

```
void FMRUList::ReadFromINI()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130946)

<a id="sym-1141005"></a>

## FMRUList::WriteToINI

Source/Editor/UnrealEd/Public/MRUList.h, строка 25 · prototype

```
void FMRUList::WriteToINI() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130947)

<a id="sym-1141006"></a>

## FMRUList::GetNumItems

Source/Editor/UnrealEd/Public/MRUList.h, строка 32 · function

```
int32 FMRUList::GetNumItems() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Items.Num()
```

<a id="sym-1141007"></a>

## FMRUList::AddMRUItem

Source/Editor/UnrealEd/Public/MRUList.h, строка 42 · prototype

```
void FMRUList::AddMRUItem(const FString & Item)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130949)

Комментарий исходника

```
Adds an item to the MRU list, moving it to the top.

@param	Item		The long package name of the item to add.
```

<a id="sym-1141008"></a>

## FMRUList::FindMRUItemIdx

Source/Editor/UnrealEd/Public/MRUList.h, строка 50 · prototype

```
int32 FMRUList::FindMRUItemIdx(const FString & Item) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130950)

Комментарий исходника

```
Returns the index of the specified item, or INDEX_NONE if not found.

@param	Item		The item to query.
@return				The index of the specified item.
```

<a id="sym-1141009"></a>

## FMRUList::RemoveMRUItem

Source/Editor/UnrealEd/Public/MRUList.h, строка 57 · prototype

```
void FMRUList::RemoveMRUItem(const FString & Item)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130951)

Комментарий исходника

```
Removes the specified item from the list if it exists.

@param	Item		The item to remove.
```

<a id="sym-1141010"></a>

## FMRUList::RemoveMRUItem

Source/Editor/UnrealEd/Public/MRUList.h, строка 64 · prototype

```
void FMRUList::RemoveMRUItem(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130952)

Комментарий исходника

```
Removes the item at the specified index.

@param	ItemIndex	Index of the item to remove.  Must be in [0, GetMaxItems()-1].
```

<a id="sym-1141011"></a>

## FMRUList::ClearMRUItems

Source/Editor/UnrealEd/Public/MRUList.h, строка 69 · prototype

```
void FMRUList::ClearMRUItems()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130945)

Комментарий исходника

```
Clears the list of MRU items.
```

<a id="sym-1141012"></a>

## FMRUList::VerifyMRUFile

Source/Editor/UnrealEd/Public/MRUList.h, строка 80 · prototype

```
bool FMRUList::VerifyMRUFile(int32 ItemIndex,FString & OutPackageName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130955)

Комментарий исходника

```
Checks to make sure the file specified still exists.  If it does, it is
moved to the top of the MRU list and we return true.  If not, we remove it
from the list and return false.

@param	ItemIndex		Index of the item to query
@param	OutPackageName	Long package name after following redirector
@return					true if the item exists, false if it doesn't
```

<a id="sym-1141013"></a>

## FMRUList::GetMRUItem

Source/Editor/UnrealEd/Public/MRUList.h, строка 88 · function

```
const FString & FMRUList::GetMRUItem(int32 ItemIndex) const
```

Возвращает результат индексирования Items значением ItemIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Items.

Границы Ctags · строки 88–88

```
88 Возвращает Items[ItemIndex]
```

<a id="sym-1141014"></a>

## FMRUList::GetMaxItems

Source/Editor/UnrealEd/Public/MRUList.h, строка 93 · function

```
int32 FMRUList::GetMaxItems()
```

AST · строки 93–93

```
93 Возвращает MaxItems
```

<a id="sym-1141015"></a>

## FMRUList::Cull

Source/Editor/UnrealEd/Public/MRUList.h, строка 99 · prototype

```
void FMRUList::Cull()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130944)

Комментарий исходника

```
Make sure we don't have more than GetMaxItems() in the list.
```

<a id="sym-1141016"></a>

## FMRUList::MoveToTop

Source/Editor/UnrealEd/Public/MRUList.h, строка 106 · prototype

```
void FMRUList::MoveToTop(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130948)

Комментарий исходника

```
Moves the specified item to the top of the MRU list.

@param	ItemIndex		Index of the item to bring to top.
```

<a id="sym-1141017"></a>

## FMRUList::InternalReadINI

Source/Editor/UnrealEd/Public/MRUList.h, строка 119 · prototype

```
void FMRUList::InternalReadINI(TArray<FString> & OutItems,const FString & INISection,const FString & INIKeyBase,int32 NumElements)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130953)

Комментарий исходника

```
Internal helper function to populate a provided array with data from the provided ini section using the provided ini key as a
base, searching for the number of provided elements at a maximum

@param	OutItems	Array to populate with items found in the INI file
@param	INISection	Section of the INI file to check for items
@param	INIKeyBase	Base string to use to search for individual items; this value will have a number appended to it while searching
@param	NumElements	Maximum number of elements to search in the INI for
```

<a id="sym-1141018"></a>

## FMRUList::InternalWriteINI

Source/Editor/UnrealEd/Public/MRUList.h, строка 129 · prototype

```
void FMRUList::InternalWriteINI(const TArray<FString> & InItems,const FString & INISection,const FString & INIKeyBase)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130954)

Комментарий исходника

```
Internal helper function to write out the provided array of data to the provided INI section, using the provided key base as a prefix
for each item written to the INI file

@param	InItems		Array of filenames to output to the INI file
@param	INISection	Section of the INI file to write to
@param	INIKeyBase	Base prefix to use for each item written to the INI file
```

<a id="sym-1141019"></a>

## UMaterialGraphNode_Knot::AllocateDefaultPins

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 14 · prototype

```
void UMaterialGraphNode_Knot::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131076)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1141020"></a>

## UMaterialGraphNode_Knot::GetTooltipText

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 15 · prototype

```
FText UMaterialGraphNode_Knot::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131077)

<a id="sym-1141021"></a>

## UMaterialGraphNode_Knot::GetNodeTitle

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 16 · prototype

```
FText UMaterialGraphNode_Knot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131078)

<a id="sym-1141022"></a>

## UMaterialGraphNode_Knot::ShouldOverridePinNames

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 17 · prototype

```
bool UMaterialGraphNode_Knot::ShouldOverridePinNames() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131079)

<a id="sym-1141023"></a>

## UMaterialGraphNode_Knot::GetPinNameOverride

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 18 · prototype

```
FText UMaterialGraphNode_Knot::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131080)

<a id="sym-1141024"></a>

## UMaterialGraphNode_Knot::OnRenameNode

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 19 · prototype

```
void UMaterialGraphNode_Knot::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131081)

<a id="sym-1141025"></a>

## UMaterialGraphNode_Knot::MakeNameValidator

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 20 · prototype

```
TSharedPtr<class INameValidatorInterface> UMaterialGraphNode_Knot::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131083)

<a id="sym-1141026"></a>

## UMaterialGraphNode_Knot::CanSplitPin

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 21 · prototype

```
bool UMaterialGraphNode_Knot::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131082)

<a id="sym-1141027"></a>

## UMaterialGraphNode_Knot::IsCompilerRelevant

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 22 · function

```
bool UMaterialGraphNode_Knot::IsCompilerRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1141028"></a>

## UMaterialGraphNode_Knot::GetPassThroughPin

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 23 · prototype

```
UEdGraphPin * UMaterialGraphNode_Knot::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131084)

<a id="sym-1141029"></a>

## UMaterialGraphNode_Knot::ShouldDrawNodeAsControlPointOnly

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 24 · function

```
bool UMaterialGraphNode_Knot::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 24–24

```
24 Записывает в OutInputPinIndex значение 0
24 Записывает в OutOutputPinIndex значение 1
24 Возвращает true
```

<a id="sym-1141030"></a>

## UMaterialGraphNode_Knot::CreateVisualWidget

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 25 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode_Knot::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131085)

<a id="sym-1141031"></a>

## UMaterialGraphNode_Knot::GetInputPin

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 28 · function

```
UEdGraphPin * UMaterialGraphNode_Knot::GetInputPin() const
```

Возвращает результат UMaterialGraphNode::GetInputPin с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UMaterialGraphNode::GetInputPin(0)
```

<a id="sym-1141032"></a>

## UMaterialGraphNode_Knot::GetOutputPin

Source/Editor/UnrealEd/Public/MaterialGraphNode_Knot.h, строка 33 · function

```
UEdGraphPin * UMaterialGraphNode_Knot::GetOutputPin() const
```

Возвращает результат UMaterialGraphNode::GetOutputPin с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UMaterialGraphNode::GetOutputPin(0)
```

<a id="sym-1141033"></a>

## MergeUtils::Merge

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 9 · prototype

```
EAssetCommandResult MergeUtils::Merge(const FAssetAutomaticMergeArgs & MergeArgs)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131203)

<a id="sym-1141034"></a>

## MergeUtils::Merge

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 10 · prototype

```
EAssetCommandResult MergeUtils::Merge(const FAssetManualMergeArgs & MergeArgs)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131204)

<a id="sym-1141035"></a>

## MergeUtils::LoadPackageForMerge

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 13 · prototype

```
UPackage * MergeUtils::LoadPackageForMerge(const FString & SCFile,const FString & Revision,const UPackage * LocalPackage)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131160)

Комментарий исходника

```
download and load a temp package at a source control file path
```

<a id="sym-1141036"></a>

## MergeUtils::LoadSCFileForMerge

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 15 · prototype

```
FString MergeUtils::LoadSCFileForMerge(const FString & SCFile,const FString & Revision)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131161)

Комментарий исходника

```
download a source control file path and return it's local path
```

<a id="sym-1141037"></a>

## UUndoableResolveHandler::SetManagedObject

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 23 · prototype

```
void UUndoableResolveHandler::SetManagedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131162)

<a id="sym-1141038"></a>

## UUndoableResolveHandler::MarkResolved

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 24 · prototype

```
void UUndoableResolveHandler::MarkResolved()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131163)

<a id="sym-1141039"></a>

## UUndoableResolveHandler::PostEditUndo

Source/Editor/UnrealEd/Public/MergeUtils.h, строка 26 · prototype

```
void UUndoableResolveHandler::PostEditUndo()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131164)

<a id="sym-1141040"></a>

## MeshPaintRendering::SetMeshPaintShaders

Source/Editor/UnrealEd/Public/MeshPaintRendering.h, строка 65 · prototype

```
void MeshPaintRendering::SetMeshPaintShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMeshPaintShaderParameters & InShaderParams)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131254)

Комментарий исходника

```
Binds the mesh paint vertex and pixel shaders to the graphics device
```

<a id="sym-1141041"></a>

## MeshPaintRendering::SetMeshPaintDilateShaders

Source/Editor/UnrealEd/Public/MeshPaintRendering.h, строка 73 · prototype

```
void MeshPaintRendering::SetMeshPaintDilateShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMeshPaintDilateShaderParameters & InShaderParams)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131255)

Комментарий исходника

```
Binds the mesh paint dilation vertex and pixel shaders to the graphics device
```

<a id="sym-1141042"></a>

## SMiniCurveEditor::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 18 · function

```
SMiniCurveEditor::SLATE_BEGIN_ARGS(SMiniCurveEditor)
```

AST · строки 18–21

```
19 Инициализирует — : _CurveOwner(nullptr) , _OwnerObject(nullptr)
21 Пустое тело функции.
```

<a id="sym-1141043"></a>

## SMiniCurveEditor::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 22 · prototype

```
SMiniCurveEditor::SLATE_ARGUMENT(FCurveOwnerInterface *,CurveOwner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141044"></a>

## SMiniCurveEditor::GetEditorName

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 31 · prototype

```
FName SMiniCurveEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131260)

Комментарий исходника

```
IAssetEditorInstance interface
```

<a id="sym-1141045"></a>

## SMiniCurveEditor::FocusWindow

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 32 · prototype

```
void SMiniCurveEditor::FocusWindow(UObject * ObjectToFocusOn)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131261)

<a id="sym-1141046"></a>

## SMiniCurveEditor::CloseWindow

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 33 · prototype

```
bool SMiniCurveEditor::CloseWindow()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131262)

<a id="sym-1141047"></a>

## SMiniCurveEditor::CloseWindow

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 34 · prototype

```
bool SMiniCurveEditor::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131263)

<a id="sym-1141048"></a>

## SMiniCurveEditor::IsPrimaryEditor

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 35 · function

```
bool SMiniCurveEditor::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1141049"></a>

## SMiniCurveEditor::InvokeTab

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 36 · function

```
void SMiniCurveEditor::InvokeTab(const struct FTabId & TabId)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1141050"></a>

## SMiniCurveEditor::GetAssociatedTabManager

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 37 · prototype

```
TSharedPtr<class FTabManager> SMiniCurveEditor::GetAssociatedTabManager()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131264)

<a id="sym-1141051"></a>

## SMiniCurveEditor::GetLastActivationTime

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 38 · prototype

```
double SMiniCurveEditor::GetLastActivationTime()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131265)

<a id="sym-1141052"></a>

## SMiniCurveEditor::RemoveEditingAsset

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 39 · prototype

```
void SMiniCurveEditor::RemoveEditingAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131266)

<a id="sym-1141053"></a>

## SMiniCurveEditor::GetViewMinInput

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 50 · function

```
float SMiniCurveEditor::GetViewMinInput() const
```

AST · строки 50–50

```
50 Возвращает ViewMinInput
```

<a id="sym-1141054"></a>

## SMiniCurveEditor::GetViewMaxInput

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 51 · function

```
float SMiniCurveEditor::GetViewMaxInput() const
```

AST · строки 51–51

```
51 Возвращает ViewMaxInput
```

<a id="sym-1141055"></a>

## SMiniCurveEditor::GetTimelineLength

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 54 · prototype

```
float SMiniCurveEditor::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131258)

Комментарий исходника

```
Return length of timeline
```

<a id="sym-1141056"></a>

## SMiniCurveEditor::SetInputViewRange

Source/Editor/UnrealEd/Public/MiniCurveEditor.h, строка 56 · prototype

```
void SMiniCurveEditor::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131259)

<a id="sym-1141057"></a>

## FMouseDeltaTracker::FMouseDeltaTracker

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 23 · prototype

```
FMouseDeltaTracker::FMouseDeltaTracker()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131267)

<a id="sym-1141058"></a>

## FMouseDeltaTracker::~FMouseDeltaTracker

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 24 · prototype

```
FMouseDeltaTracker::~FMouseDeltaTracker()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131268)

<a id="sym-1141059"></a>

## FMouseDeltaTracker::StartTracking

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 29 · prototype

```
void FMouseDeltaTracker::StartTracking(FEditorViewportClient * InViewportClient,const int32 InX,const int32 InY,const FInputEventState & InInputState,bool bNudge=false,bool bResetDragToolState=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131270)

Комментарий исходника

```
Begin tracking at the specified location for the specified viewport.
```

<a id="sym-1141060"></a>

## FMouseDeltaTracker::EndTracking

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 35 · prototype

```
bool FMouseDeltaTracker::EndTracking(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131271)

Комментарий исходника

```
Called when a mouse button has been released.  If there are no other
mouse buttons being held down, the internal information is reset.
```

<a id="sym-1141061"></a>

## FMouseDeltaTracker::AddDelta

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 40 · prototype

```
void FMouseDeltaTracker::AddDelta(FEditorViewportClient * InViewportClient,FKey InKey,const int32 InDelta,bool InNudge)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131273)

Комментарий исходника

```
Adds delta movement into the tracker.
```

<a id="sym-1141062"></a>

## FMouseDeltaTracker::GetDelta

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 45 · prototype

```
const FVector FMouseDeltaTracker::GetDelta() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131275)

Комментарий исходника

```
Returns the current delta.
```

<a id="sym-1141063"></a>

## FMouseDeltaTracker::GetDeltaSnapped

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 50 · prototype

```
const FVector FMouseDeltaTracker::GetDeltaSnapped() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131276)

Комментарий исходника

```
Returns the current snapped delta.
```

<a id="sym-1141064"></a>

## FMouseDeltaTracker::GetAbsoluteDelta

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 55 · prototype

```
const FVector FMouseDeltaTracker::GetAbsoluteDelta() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131277)

Комментарий исходника

```
Returns the absolute delta since dragging started.
```

<a id="sym-1141065"></a>

## FMouseDeltaTracker::GetAbsoluteDeltaSnapped

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 60 · prototype

```
const FVector FMouseDeltaTracker::GetAbsoluteDeltaSnapped() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131278)

Комментарий исходника

```
Returns the absolute snapped delta since dragging started.
```

<a id="sym-1141066"></a>

## FMouseDeltaTracker::GetScreenDelta

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 65 · prototype

```
const FVector FMouseDeltaTracker::GetScreenDelta() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131279)

Комментарий исходника

```
Returns the screen space delta since dragging started.
```

<a id="sym-1141067"></a>

## FMouseDeltaTracker::GetRawDelta

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 70 · prototype

```
const FVector FMouseDeltaTracker::GetRawDelta() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131274)

Комментарий исходника

```
Returns the raw mouse delta in pixels since dragging started.
```

<a id="sym-1141068"></a>

## FMouseDeltaTracker::GetDragStartPos

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 75 · prototype

```
const FVector FMouseDeltaTracker::GetDragStartPos() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131286)

Комментарий исходника

```
Returns the unsnapped start position of the current mouse drag. (This will be zero if there is no drag in progress)
```

<a id="sym-1141069"></a>

## FMouseDeltaTracker::GetUsedDragModifier

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 80 · prototype

```
const bool FMouseDeltaTracker::GetUsedDragModifier() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131287)

Комментарий исходника

```
Returns if the user used a modifier to drag a selected item. (Rather than using a widget handle)
```

<a id="sym-1141070"></a>

## FMouseDeltaTracker::ResetUsedDragModifier

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 85 · prototype

```
void FMouseDeltaTracker::ResetUsedDragModifier()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131288)

Комментарий исходника

```
Resets the UsedDragModifier flag
```

<a id="sym-1141071"></a>

## FMouseDeltaTracker::ConvertMovementDeltaToDragRot

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 90 · prototype

```
void FMouseDeltaTracker::ConvertMovementDeltaToDragRot(FSceneView * InView,FEditorViewportClient * InViewportClient,FVector & InDragDelta,FVector & OutDrag,FRotator & OutRotation,FVector & OutScale) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131280)

Комментарий исходника

```
Converts the delta movement to drag/rotation/scale based on the viewport type or widget axis.
```

<a id="sym-1141072"></a>

## FMouseDeltaTracker::AbsoluteTranslationConvertMouseToDragRot

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 94 · prototype

```
void FMouseDeltaTracker::AbsoluteTranslationConvertMouseToDragRot(FSceneView * InView,FEditorViewportClient * InViewportClient,FVector & OutDrag,FRotator & OutRotation,FVector & OutScale) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131281)

Комментарий исходника

```
Absolute Translation conversion from mouse position on the screen to widget axis movement/rotation.
```

<a id="sym-1141073"></a>

## FMouseDeltaTracker::ReduceBy

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 99 · prototype

```
void FMouseDeltaTracker::ReduceBy(const FVector & In)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131282)

Комментарий исходника

```
Subtracts the specified value from End and EndSnapped.
```

<a id="sym-1141074"></a>

## FMouseDeltaTracker::UsingDragTool

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 104 · prototype

```
bool FMouseDeltaTracker::UsingDragTool() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131283)

Комментарий исходника

```
@return		true if a drag tool is being used by the tracker, false otherwise.
```

<a id="sym-1141075"></a>

## FMouseDeltaTracker::HasReceivedDelta

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 109 · function

```
bool FMouseDeltaTracker::HasReceivedDelta() const
```

AST · строки 109–109

```
109 Возвращает bHasReceivedAddDelta
```

<a id="sym-1141076"></a>

## FMouseDeltaTracker::SetExternalMovement

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 114 · function

```
void FMouseDeltaTracker::SetExternalMovement(bool InExternalMovement=true)
```

Выполняет присваивание bExternalMovement из InExternalMovement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в bExternalMovement значение InExternalMovement
```

<a id="sym-1141077"></a>

## FMouseDeltaTracker::WasExternalMovement

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 118 · function

```
bool FMouseDeltaTracker::WasExternalMovement(void) const
```

AST · строки 118–118

```
118 Возвращает bExternalMovement
```

<a id="sym-1141078"></a>

## FMouseDeltaTracker::Render3DDragTool

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 123 · prototype

```
void FMouseDeltaTracker::Render3DDragTool(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131284)

Комментарий исходника

```
Renders the drag tool.  Does nothing if no drag tool exists.
```

<a id="sym-1141079"></a>

## FMouseDeltaTracker::RenderDragTool

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 128 · prototype

```
void FMouseDeltaTracker::RenderDragTool(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131285)

Комментарий исходника

```
Renders the drag tool.  Does nothing if no drag tool exists.
```

<a id="sym-1141080"></a>

## FMouseDeltaTracker::GetTrackingWidgetMode

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 133 · function

```
UE::Widget::EWidgetMode FMouseDeltaTracker::GetTrackingWidgetMode() const
```

AST · строки 133–133

```
133 Возвращает TrackingWidgetMode
```

<a id="sym-1141081"></a>

## FMouseDeltaTracker::ConditionalBeginUsingDragTool

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 138 · prototype

```
void FMouseDeltaTracker::ConditionalBeginUsingDragTool(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131272)

Комментарий исходника

```
Starts using a drag tool if needed
```

<a id="sym-1141082"></a>

## FMouseDeltaTracker::DetermineCurrentAxis

Source/Editor/UnrealEd/Public/MouseDeltaTracker.h, строка 188 · prototype

```
void FMouseDeltaTracker::DetermineCurrentAxis(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131269)

Комментарий исходника

```
Sets the current axis of the widget for the specified viewport.

@param	InViewportClient		The viewport whose widget axis is to be set.
```

<a id="sym-1141083"></a>

## FNormalMapBatchedElementParameters::BindShaders

Source/Editor/UnrealEd/Public/NormalMapPreview.h, строка 21 · prototype

```
void FNormalMapBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131312)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-1141084"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FLoadThumbnailsFromPackage,const FString &,const TSet<FName> &,FThumbnailMap &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FLoadThumbnailsFromPackage,const FString &,const TSet<FName> &,FThumbnailMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1141085"></a>

## ObjectTools::IsObjectBrowsable

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 38 · prototype

```
bool ObjectTools::IsObjectBrowsable(UObject * Obj)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131317)

Комментарий исходника

```
Returns true if the specified object can be displayed in a content browser
```

<a id="sym-1141086"></a>

## ObjectTools::FArchiveTopLevelReferenceCollector::FArchiveTopLevelReferenceCollector

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 46 · prototype

```
ObjectTools::FArchiveTopLevelReferenceCollector::FArchiveTopLevelReferenceCollector(TArray<UObject * > * InObjectArray,const TArray<UObject * > & InIgnoreOuters,const TArray<UClass * > & InIgnoreClasses)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131324)

<a id="sym-1141087"></a>

## ObjectTools::FArchiveTopLevelReferenceCollector::ShouldSearchForAssets

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 53 · function

```
bool ObjectTools::FArchiveTopLevelReferenceCollector::ShouldSearchForAssets(const UObject * Object) const
```

AST · строки 53–71

```
56 Если ( Object->IsTemplate(RF_ClassDefaultObject) )
58   Возвращает false
61 Если ( IsAnIgnoreClass(Object) )
63   Возвращает false
66 Если ( IsInIgnoreOuter(Object) )
68   Возвращает false
70 Возвращает true
```

<a id="sym-1141088"></a>

## ObjectTools::FArchiveTopLevelReferenceCollector::IsAnIgnoreClass

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 74 · function

```
bool ObjectTools::FArchiveTopLevelReferenceCollector::IsAnIgnoreClass(const UObject * Object) const
```

AST · строки 74–84

```
76 Цикл — for ( int32 ClassIndex = 0 ; ClassIndex < IgnoreClasses.Num() ; ++ClassIndex )
78   Если ( Object->IsA(IgnoreClasses[ClassIndex]) )
80     Возвращает true
83 Возвращает false
```

<a id="sym-1141089"></a>

## ObjectTools::FArchiveTopLevelReferenceCollector::IsInIgnoreOuter

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 87 · function

```
bool ObjectTools::FArchiveTopLevelReferenceCollector::IsInIgnoreOuter(const UObject * Object) const
```

AST · строки 87–100

```
89 Цикл — for ( int32 OuterIndex = 0 ; OuterIndex < IgnoreOuters.Num() ; ++OuterIndex )
91   Если ( ensure( IgnoreOuters[ OuterIndex ] != NULL ) )
93     Если ( Object->IsIn(IgnoreOuters[OuterIndex]) )
95       Возвращает true
99 Возвращает false
```

<a id="sym-1141090"></a>

## ObjectTools::FArchiveTopLevelReferenceCollector::operator <<

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 109 · prototype

```
FArchive & ObjectTools::FArchiveTopLevelReferenceCollector::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131325)

Комментарий исходника

```
UObject serialize operator implementation

@param Object	reference to Object reference
@return reference to instance of this class
```

<a id="sym-1141091"></a>

## ObjectTools::FMoveInfo::Set

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 128 · prototype

```
void ObjectTools::FMoveInfo::Set(const TCHAR * InFullPackageName,const TCHAR * InNewObjName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131326)

<a id="sym-1141092"></a>

## ObjectTools::FMoveInfo::IsValid

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 131 · prototype

```
bool ObjectTools::FMoveInfo::IsValid() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131327)

Комментарий исходника

```
@return		true once valid (non-empty) move info exists.
```

<a id="sym-1141093"></a>

## ObjectTools::HandleFullyLoadingPackages

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 154 · prototype

```
bool ObjectTools::HandleFullyLoadingPackages(const TArray<UObject * > & Objects,const FText & OperationText)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131328)

Комментарий исходника

```
Handles fully loading packages for a set of passed in objects.

@param	Objects				Array of objects whose packages need to be fully loaded
@param	OperationString		Localization key for a string describing the operation; appears in the warning string presented to the user.

@return true if all packages where fully loaded, false otherwise
```

<a id="sym-1141094"></a>

## ObjectTools::DuplicateObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 165 · prototype

```
void ObjectTools::DuplicateObjects(const TArray<UObject * > & SelectedObjects,const FString & SourcePath=TEXT (""),const FString & DestinationPath=TEXT (""),bool bOpenDialog=true,TArray<UObject * > * OutNewObjects=NULL)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131329)

Комментарий исходника

```
Duplicates a list of objects

@param	SelectedObjects			The objects to delete.
@param	SourcePath				A path to use to form a relative path for the copied objects.
@param	DestinationPath			A path to use as a default destination for the copied objects.
@param	OpenDialog				If true, a dialog will open to prompt the user for path information.
@param	OutNewObjects	If non-NULL, returns the list of duplicated objects.
```

<a id="sym-1141095"></a>

## ObjectTools::DuplicateSingleObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 176 · prototype

```
UObject * ObjectTools::DuplicateSingleObject(UObject * Object,const FPackageGroupName & PGN,TSet<UPackage * > & InOutPackagesUserRefusedToFullyLoad,bool bPromptToOverwrite=true,TMap<TSoftObjectPtr<UObject>,TSoftObjectPtr<UObject>> * DuplicatedObjects=nullptr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131330)

Комментарий исходника

```
Duplicates a single object

@param	Object									The objects to delete.
@param	PGN										The new package, group, and name of the object.
@param	InOutPackagesUserRefusedToFullyLoad		A set of packages the user opted out of fully loading. This is used internally to prevent asking multiple times.
@param	bPromptToOverwrite						If true the user will be prompted to overwrite if duplicating to an existing object.  If false, the duplication will always happen
@param	DuplicatedObjects						If non-null, the map is filled with all objects (including sub-objects) that were duplicated with their source object as key
@retun	The duplicated object or NULL if a failure occurred.
```

<a id="sym-1141096"></a>

## ObjectTools::FConsolidationResults::AddReferencedObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 182 · function

```
void ObjectTools::FConsolidationResults::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 182–187

```
184 Вызывает Collector.AddReferencedObjects( DirtiedPackages )
185 Вызывает Collector.AddReferencedObjects( InvalidConsolidationObjs )
186 Вызывает Collector.AddReferencedObjects( FailedConsolidationObjs )
```

<a id="sym-1141097"></a>

## ObjectTools::FConsolidationResults::GetReferencerName

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 188 · function

```
FString ObjectTools::FConsolidationResults::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "ObjectTools::FConsolidationResults". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает TEXT("ObjectTools::FConsolidationResults")
```

<a id="sym-1141098"></a>

## ObjectTools::ConsolidateObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 225 · prototype

```
FConsolidationResults ObjectTools::ConsolidateObjects(UObject * ObjectToConsolidateTo,TArray<UObject * > & ObjectsToConsolidate,bool bShowDeleteConfirmation=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131341)

Комментарий исходника

```
Consolidates objects by replacing all references/uses of the provided "objects to consolidate" with references to the "object to consolidate to." This is
useful for situations such as when a particular asset is duplicated in multiple places and it would be handy to allow all uses to point to one particular copy
of the asset. When executed, the function first attempts to directly replace all relevant references located within objects that are already loaded and in memory.
Next, it deletes the "objects to consolidate," leaving behind object redirectors to the "object to consolidate to" in their wake.

@param	ObjectToConsolidateTo	Object to which all references of the "objects to consolidate" will instead refer to after this operation completes
@param	ObjectsToConsolidate	Objects which all references of which will be replaced with references to the "object to consolidate to"; each will also be deleted
@param	Requests				Batch of consolidations. All objects consilidated to, i.e. FReplaceRequest::New, must be non-null.

@note	This function performs NO type checking, by design. It is potentially dangerous to replace references of one type with another, so utilize caution.
@note	The "objects to consolidate" are DELETED by this function.

@return	Structure of consolidation results, specifying which packages were dirtied, which objects failed consolidation (if any), etc.
```

<a id="sym-1141099"></a>

## ObjectTools::ConsolidateObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 226 · prototype

```
FConsolidationResults ObjectTools::ConsolidateObjects(UObject * ObjectToConsolidateTo,TArray<UObject * > & ObjectsToConsolidate,TSet<UObject * > & ObjectsToConsolidateWithin,TSet<UObject * > & ObjectsToNotConsolidateWithin,bool bShouldDeleteAfterConsolidate,bool bWarnAboutRootSet=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131340)

<a id="sym-1141100"></a>

## ObjectTools::ConsolidateObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 227 · prototype

```
FConsolidationResults ObjectTools::ConsolidateObjects(TArrayView<FReplaceRequest> Requests,TSet<UObject * > & ObjectsToConsolidateWithin,TSet<UObject * > & ObjectsToNotConsolidateWithin,bool bShouldDeleteAfterConsolidate,bool bWarnAboutRootSet=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131339)

<a id="sym-1141101"></a>

## ObjectTools::CompileBlueprintsAfterRefUpdate

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 230 · prototype

```
void ObjectTools::CompileBlueprintsAfterRefUpdate(const TArray<UObject * > & ObjectsConsolidatedWithin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131342)

<a id="sym-1141102"></a>

## ObjectTools::CopyReferences

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 234 · prototype

```
void ObjectTools::CopyReferences(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131343)

Комментарий исходника

```
Copies references for selected generic browser objects to the clipboard.
```

<a id="sym-1141103"></a>

## ObjectTools::ShowReferencers

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 236 · prototype

```
void ObjectTools::ShowReferencers(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131344)

<a id="sym-1141104"></a>

## ObjectTools::ShowReferenceGraph

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 244 · prototype

```
void ObjectTools::ShowReferenceGraph(UObject * ObjectToGraph)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131345)

Комментарий исходника

```
Displays a tree(currently) of all assets which reference the passed in object.

@param ObjectToGraph		The object to find references to.
@param InBrowsableTypes	A mapping of classes to browsable types.  The tool only shows browsable types or actors
```

<a id="sym-1141105"></a>

## ObjectTools::ShowReferencedObjs

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 250 · prototype

```
void ObjectTools::ShowReferencedObjs(UObject * Object)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131346)

Комментарий исходника

```
Displays all of the objects the passed in object references

@param	Object			Object whose references should be displayed
```

<a id="sym-1141106"></a>

## ObjectTools::ShowReferencedObjs

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 259 · prototype

```
void ObjectTools::ShowReferencedObjs(UObject * Object,const FString & CollectionName,ECollectionShareType::Type ShareType=ECollectionShareType::CST_Private)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131347)

Комментарий исходника

```
Displays all of the objects the passed in object references

@param	Object			Object whose references should be displayed
@param	CollectionName	Name of a collection that needs to be made with these referenced objects
@param	ShareType		The share type of any created collection
```

<a id="sym-1141107"></a>

## ObjectTools::ShowReferencedObjs

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 268 · prototype

```
void ObjectTools::ShowReferencedObjs(UObject * Object,ICollectionContainer * CollectionContainer,FName CollectionName,ECollectionShareType::Type ShareType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131348)

Комментарий исходника

```
Displays all of the objects the passed in object references

@param	Object				Object whose references should be displayed
@param	CollectionContainer	The collection container for any created collection
@param	CollectionName		Name of a collection that needs to be made with these referenced objects
@param	ShareType			The share type of any created collection
```

<a id="sym-1141108"></a>

## ObjectTools::SelectActorsInLevelDirectlyReferencingObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 276 · prototype

```
void ObjectTools::SelectActorsInLevelDirectlyReferencingObject(UObject * RefObj)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131349)

Комментарий исходника

```
Select the object referencers in the level

@param	Object			Object whose references are to be selected
```

<a id="sym-1141109"></a>

## ObjectTools::SelectObjectAndExternalReferencersInLevel

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 287 · prototype

```
void ObjectTools::SelectObjectAndExternalReferencersInLevel(UObject * Object,const bool bRecurseMaterial)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131350)

Комментарий исходника

```
Select the object and it's external referencers' referencers in the level.
This function calls AccumulateObjectReferencersForObjectRecursive to
recursively build a list of objects to check for referencers in the level

@param	Object				Object whose references are to be selected
@param	bRecurseMaterial	Whether or not we're allowed to recurse the material
```

<a id="sym-1141110"></a>

## ObjectTools::AccumulateObjectReferencersForObjectRecursive

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 297 · prototype

```
void ObjectTools::AccumulateObjectReferencersForObjectRecursive(UObject * Object,TArray<UObject * > & Referencers,const bool bRecurseMaterial)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131351)

Комментарий исходника

```
Recursively add the objects referencers to a single array

@param	Object				Object whose references are to be selected
@param	Referencers			Array of objects being referenced in level
@param	bRecurseMaterial	Whether or not we're allowed to recurse the material
```

<a id="sym-1141111"></a>

## ObjectTools::ShowDeleteConfirmationDialog

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 306 · prototype

```
bool ObjectTools::ShowDeleteConfirmationDialog(const TArray<UObject * > & ObjectsToDelete)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131352)

Комментарий исходника

```
Shows a confirmation dialog asking the user if it is ok to delete the packages containing the supplied objects

@param	ObjectsToDelete		The list of objects to delete

@return true if the user accepted the dialog or no dialog was necessary
```

<a id="sym-1141112"></a>

## ObjectTools::CleanupAfterSuccessfulDelete

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 313 · prototype

```
void ObjectTools::CleanupAfterSuccessfulDelete(const TArray<UPackage * > & ObjectsDeletedSuccessfully,bool bPerformReferenceCheck=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131353)

Комментарий исходника

```
Collects garbage and marks truely empty packages for delete

@param	ObjectsDeletedSuccessfully		The list of objects that were recently deleted but not yet cleaned up
```

<a id="sym-1141113"></a>

## ObjectTools::DeleteObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 323 · prototype

```
int32 ObjectTools::DeleteObjects(const TArray<UObject * > & ObjectsToDelete,bool bShowConfirmation=true,EAllowCancelDuringDelete AllowCancelDuringDelete=EAllowCancelDuringDelete::AllowCancel)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131365)

Комментарий исходника

```
Deletes the list of objects

@param	ObjectsToDelete		The list of objects to delete
@param	bShowConfirmation	True when a dialog should prompt the user that they are about to delete something

@return The number of objects successfully deleted
```

<a id="sym-1141114"></a>

## ObjectTools::DeleteItems

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 343 · prototype

```
FDeleteItemsResult ObjectTools::DeleteItems(const FDeleteItemsParameters & InOptions)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131366)

Комментарий исходника

```
Deletes items provided (objects, folders)
@param InOptions The payload and options for the deletion operation
@return FDeleteItemsResult The items successfully deleted
```

<a id="sym-1141115"></a>

## ObjectTools::PrivatizeObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 354 · prototype

```
int32 ObjectTools::PrivatizeObjects(const TArray<UObject * > & InObjectsToPrivatize,bool bShowConfirmation=true,EAllowCancelDuringPrivatize AllowCancelDuringPrivatize=EAllowCancelDuringPrivatize::AllowCancel,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131370)

Комментарий исходника

```
Privatizes the list of objects (marks their packages as NotExternallyReferencable)

@param InObjectsToPrivatize The list of objects to privatize
@param bShowConfirmation True when the dialog should prompt the user that they are about to privatize something and doing so would break references
@param AllowCancelDuringPrivatize Whether or not canceling is allowed when not showing the confirmation dialog

@return The number of objects successfully privatized
```

<a id="sym-1141116"></a>

## ObjectTools::DeleteObjectsUnchecked

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 364 · prototype

```
int32 ObjectTools::DeleteObjectsUnchecked(const TArray<UObject * > & ObjectsToDelete)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131372)

Комментарий исходника

```
Deletes the list of objects without checking if they are still being used.  This should not be called directly
this is primarily used by the delete system after it has done the work of making sure it's safe to delete.

@param	ObjectsToDelete		The list of objects to delete

@return The number of objects successfully deleted
```

<a id="sym-1141117"></a>

## ObjectTools::DeleteAssets

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 374 · prototype

```
int32 ObjectTools::DeleteAssets(const TArray<FAssetData> & AssetsToDelete,bool bShowConfirmation=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131357)

Комментарий исходника

```
Deletes the list of objects

@param	AssetsToDelete		The list of assets to delete
@param	bShowConfirmation	True when a dialog should prompt the user that they are about to delete something

@return The number of assets successfully deleted
```

<a id="sym-1141118"></a>

## ObjectTools::PrivatizeAssets

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 384 · prototype

```
int32 ObjectTools::PrivatizeAssets(const TArray<FAssetData> & AssetsToPrivatize,bool bShowConfirmation=true,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131358)

Комментарий исходника

```
Privatizes the list of Assets (marks their packages as NotExternallyReferenceable)

@param AssetsToPrivatize The list of assets to privatize
@param bShowConfirmation True when a dialog should prompt the user that they are about to privatize something and going to break references

@return The number of assets successfully privatized
```

<a id="sym-1141119"></a>

## ObjectTools::DeleteSingleObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 393 · prototype

```
bool ObjectTools::DeleteSingleObject(UObject * ObjectToDelete,bool bPerformReferenceCheck=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131373)

Комментарий исходника

```
Delete a single object

@param	ObjectToDelete		The object to delete

@return If the object was successfully
```

<a id="sym-1141120"></a>

## ObjectTools::ForceDeleteObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 403 · prototype

```
int32 ObjectTools::ForceDeleteObjects(const TArray<UObject * > & ObjectsToDelete,bool ShowConfirmation=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131375)

Комментарий исходника

```
Deletes the list of objects

@param	ObjectsToDelete		The list of objects to delete
@param   ShowConfirmation    Show the confirmation dialog.

@return The number of objects successfully deleted
```

<a id="sym-1141121"></a>

## ObjectTools::ForceReplaceReferences

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 412 · prototype

```
void ObjectTools::ForceReplaceReferences(UObject * ObjectToReplaceWith,TArray<UObject * > & ObjectsToReplace)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131336)

Комментарий исходника

```
Forcefully replaces references to passed in objects

@param ObjectToReplaceWith	Any references found to 'ObjectsToReplace' will be replaced with this object.  If the object is nullptr references will be nulled.
@param ObjectsToReplace		An array of objects that should be replaced with 'ObjectToReplaceWith'
@param Requests				Batch of replacements where all FReplaceRequest::Old are replaced with FReplaceRequest::New for each request
```

<a id="sym-1141122"></a>

## ObjectTools::ForceReplaceReferences

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 413 · prototype

```
void ObjectTools::ForceReplaceReferences(UObject * ObjectToReplaceWith,TArray<UObject * > & ObjectsToReplace,TSet<UObject * > & ObjectsToReplaceWithin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131337)

<a id="sym-1141123"></a>

## ObjectTools::ForceReplaceReferences

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 414 · prototype

```
void ObjectTools::ForceReplaceReferences(TArrayView<FReplaceRequest> Requests,TSet<UObject * > & ObjectsToReplaceWithin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131338)

<a id="sym-1141124"></a>

## ObjectTools::AddExtraObjectsToDelete

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 422 · prototype

```
void ObjectTools::AddExtraObjectsToDelete(TArray<UObject * > & ObjectsToDelete)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131359)

Комментарий исходника

```
Gathers additional objects to delete such as map built data

@param	ObjectsToDelete		List of objects to delete that is appended by additional objects that should be deleted
```

<a id="sym-1141125"></a>

## ObjectTools::AddExtraLocalizedVariantsToDelete

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 432 · prototype

```
bool ObjectTools::AddExtraLocalizedVariantsToDelete(const TArray<FAssetData> & InAssetsToDelete,TArray<FAssetData> & OutAssetsWithVariantsToDelete)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131360)

Комментарий исходника

```
Gathers additional localized variants to delete

@param	InAssetsToDelete				Initial list of assets to delete
@param	OutAssetsWithVariantsToDelete	Final list of assets to delete (initial + variants if the user requested it)

@return Whether or not the function succeeded. If it returns false, the delete process should be interrupted.
```

<a id="sym-1141126"></a>

## ObjectTools::ComposeStringOfReferencingObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 443 · prototype

```
bool ObjectTools::ComposeStringOfReferencingObjects(TArray<FReferencerInformation> & References,FString & RefObjNames,FString & DefObjNames)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131378)

Комментарий исходника

```
Utility function to compose a string list of referencing objects

@param References			Array of references to the relevant object
@param RefObjNames			String list of all objects
@param DefObjNames			String list of all objects referenced in default properties

@return Whether or not any objects are in default properties
```

<a id="sym-1141127"></a>

## ObjectTools::FMoveDialogInfo::FMoveDialogInfo

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 453 · function

```
ObjectTools::FMoveDialogInfo::FMoveDialogInfo()
```

AST · строки 453–457

```
454 Инициализирует — : bOkToAll(0) , bSavePackages(0) , bPromptForRenameOnConflict(1)
457 Пустое тело функции.
```

<a id="sym-1141128"></a>

## ObjectTools::DeleteRedirector

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 461 · prototype

```
void ObjectTools::DeleteRedirector(UObjectRedirector * Redirector)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131379)

Комментарий исходника

```
Sends the redirector to the deleted redirectors package where it will be cleaned up later
```

<a id="sym-1141129"></a>

## ObjectTools::GetMoveDialogInfo

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 474 · prototype

```
bool ObjectTools::GetMoveDialogInfo(const FText & DialogTitle,UObject * Object,bool bUniqueDefaultName,const FString & SourcePath,const FString & DestinationPath,FMoveDialogInfo & InOutInfo)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131380)

Комментарий исходника

```
Helper function for RenameObjectsInternal. This function Updates a FMoveDialogInfo with information from the user. If OkToAll was pressed, it simply updates the relevant information.

@param DialogTitle				The title text for the dialog, if it opens
@param Object					The object for which to provide move information.
@param bUniqueDefaultName		If true, when the user is prompted for a name the default supplied name will be unique.
@param SourcePath				A path to use to form a relative path for the renamed objects.
@param DestinationPath			The default target path for the objects. If empty string, the default will be based on the the package name.
@param InOutInfo					The information gathered from the move dialog.
@return true if the move information was successfully extracted from the dialog.
```

<a id="sym-1141130"></a>

## ObjectTools::RenameObjectsInternal

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 487 · prototype

```
bool ObjectTools::RenameObjectsInternal(const TArray<UObject * > & Objects,bool bLocPackages,const TMap<UObject *,FString> * ObjectToLanguageExtMap,const FString & SourcePath,const FString & DestinationPath,bool bOpenDialog)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131381)

Комментарий исходника

```
Internal implementation of rename objects with refs

@param Objects					The objects to rename
@param bLocPackages				If true, the objects belong in localized packages
@param ObjectToLanguageExtMap	A mapping of object to matching language (for fixing up localization if the objects are moved ).  Note: Not used if bLocPackages is false
@param SourcePath				A path to use to form a relative path for the renamed objects.
@param DestinationPath			The default target path for the objects. If empty string, the default will be based on the the package name.
@param	OpenDialog				If true, a dialog will open to prompt the user for path information.
@return true when all objects were renamed successfully
```

<a id="sym-1141131"></a>

## ObjectTools::RenameSingleObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 500 · prototype

```
bool ObjectTools::RenameSingleObject(UObject * Object,FPackageGroupName & PGN,TSet<UPackage * > & InOutPackagesUserRefusedToFullyLoad,FText & InOutErrorMessage,const TMap<UObject *,FString> * ObjectToLanguageExtMap=NULL,bool bLeaveRedirector=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131382)

Комментарий исходника

```
Renames a single object

@param Object								The object to rename
@param PGN									The new package, group, and name of the object.
@param InOutPackagesUserRefusedToFullyLoad	A set of packages the user opted out of fully loading. This is used internally to prevent asking multiple times.
@param InOutErrorMessage						A string with any errors that occurred during the rename.
@param ObjectToLanguageExtMap				A mapping of object to matching language (for fixing up localization if the objects are moved ).  Note: Not used if bLocPackages is false
@param bLeaveRedirector						If true, a redirector will be left to allow unloaded assets to maintain a reference to the renamed object
@return true when the object was renamed successfully
```

<a id="sym-1141132"></a>

## ObjectTools::AddLanguageVariants

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 509 · prototype

```
void ObjectTools::AddLanguageVariants(TArray<UObject * > & OutObjects,TMap<UObject *,FString> & OutObjectToLanguageExtMap,USoundWave * Wave)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131384)

Комментарий исходника

```
Finds all language variants for the passed in sound wave

@param OutObjects	A list of found localized sound wave objects
@param OutObjectToLanguageExtMap	A mapping of sound wave objects to their language extension
@param Wave	The sound wave to search for
```

<a id="sym-1141133"></a>

## ObjectTools::RenameObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 522 · prototype

```
bool ObjectTools::RenameObjects(const TArray<UObject * > & SelectedObjects,bool bIncludeLocInstances,const FString & SourcePath=TEXT (""),const FString & DestinationPath=TEXT (""),bool bOpenDialog=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131385)

Комментарий исходника

```
Renames an object and leaves redirectors so other content that references it does not break
Also renames all loc instances of the same asset
@param Objects					The objects to rename
@param bIncludeLocInstances		If true, the objects belong in localized packages
@param SourcePath				A path to use to form a relative path for the renamed objects.
@param DestinationPath			The default target path for the objects. If empty string, the default will be based on the the package name.
@param OpenDialog				If true, a dialog will open to prompt the user for path information.
@return true when all objects were renamed successfully
```

<a id="sym-1141134"></a>

## ObjectTools::SanitizeObjectName

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 525 · prototype

```
FString ObjectTools::SanitizeObjectName(const FString & InObjectName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131386)

Комментарий исходника

```
Converts all invalid object name characters to _
```

<a id="sym-1141135"></a>

## ObjectTools::SanitizeObjectPath

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 527 · prototype

```
FString ObjectTools::SanitizeObjectPath(const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131387)

Комментарий исходника

```
Converts all invalid object path characters to _
```

<a id="sym-1141136"></a>

## ObjectTools::SanitizeInvalidChars

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 529 · prototype

```
FString ObjectTools::SanitizeInvalidChars(const FString & InText,const FString & InvalidChars)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131388)

Комментарий исходника

```
Converts all specified invalid characters to _
```

<a id="sym-1141137"></a>

## ObjectTools::SanitizeInvalidChars

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 531 · prototype

```
FString ObjectTools::SanitizeInvalidChars(const FString & InText,const TCHAR * InvalidChars)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131389)

Комментарий исходника

```
Converts all specified invalid characters to _
```

<a id="sym-1141138"></a>

## ObjectTools::SanitizeInvalidCharsInline

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 533 · prototype

```
void ObjectTools::SanitizeInvalidCharsInline(FString & InText,const TCHAR * InvalidChars)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131390)

Комментарий исходника

```
Converts all specified invalid characters to _
```

<a id="sym-1141139"></a>

## ObjectTools::GenerateFactoryFileExtensions

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 543 · prototype

```
void ObjectTools::GenerateFactoryFileExtensions(const UFactory * InFactory,FString & out_Filetypes,FString & out_Extensions,TMultiMap<uint32,UFactory * > & out_FilterIndexToFactory)
```

Комментарий исходника

```
Populates two strings with all of the file types and extensions the provided factory supports.

@param	InFactory		Factory whose supported file types and extensions should be retrieved
@param	out_Filetypes	File types supported by the provided factory, concatenated into a string
@param	out_Extensions	Extensions supported by the provided factory, concatenated into a string
@param   SupportedExtensions			If not null only extension in the list can be added
```

<a id="sym-1141140"></a>

## ObjectTools::GenerateFactoryFileExtensions

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 556 · prototype

```
void ObjectTools::GenerateFactoryFileExtensions(const TArray<UFactory * > & InFactories,FString & out_Filetypes,FString & out_Extensions,TMultiMap<uint32,UFactory * > & out_FilterIndexToFactory)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131393)

Комментарий исходника

```
Populates two strings with all of the file types and extensions the provided factories support.

@param	InFactories		Factories whose supported file types and extensions should be retrieved
@param	out_Filetypes	File types supported by the provided factory, concatenated into a string
@param	out_Extensions	Extensions supported by the provided factory, concatenated into a string
@param   SupportedExtensions			If not null only extension in the list can be added
```

<a id="sym-1141141"></a>

## ObjectTools::AppendFactoryFileExtensions

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 565 · prototype

```
void ObjectTools::AppendFactoryFileExtensions(UFactory * InFactory,FString & out_Filetypes,FString & out_Extensions)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131397)

Комментарий исходника

```
Generates a list of file types for a given class.
@param   SupportedExtensions			If not null only extension in the list can be added
```

<a id="sym-1141142"></a>

## ObjectTools::AppendFormatsFileExtensions

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 577 · prototype

```
void ObjectTools::AppendFormatsFileExtensions(const TArray<FString> & InFormats,FString & out_FileTypes,FString & out_Extensions)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131395)

Комментарий исходника

```
Populates two strings with all of the file types and extensions the format list provides.

@param	InFormats		Array of supported file types. Each entry needs to be of the form "ext;Description" where ext is the file extension. 
@param	out_FileTypes	File types supported by the provided array of formats, concatenated into a string
@param	out_Extensions	Extensions supported by the provided array of formats, concatenated into a string
@param   SupportedExtensions			If not null only extension in the list can be added
```

<a id="sym-1141143"></a>

## ObjectTools::AppendFormatsFileExtensions

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 590 · prototype

```
void ObjectTools::AppendFormatsFileExtensions(const TArray<FString> & InFormats,FString & out_FileTypes,FString & out_Extensions,TMultiMap<uint32,UFactory * > & out_FilterIndexToFactory)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131396)

Комментарий исходника

```
Populates two strings with all of the file types and extensions the format list provides.

@param	InFormats		Array of supported file types. Each entry needs to be of the form "ext;Description" where ext is the file extension.
@param	out_FileTypes	File types supported by the provided array of formats, concatenated into a string
@param	out_Extensions	Extensions supported by the provided array of formats, concatenated into a string
@param	out_FilterIndexToFactory	Add INDEX_NONE entry for all provided Formats
@param   SupportedExtensions			If not null only extension in the list can be added
```

<a id="sym-1141144"></a>

## ObjectTools::AssembleListOfExporters

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 598 · prototype

```
void ObjectTools::AssembleListOfExporters(TArray<UExporter * > & OutExporters)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131398)

Комментарий исходника

```
Iterates over all classes and assembles a list of non-abstract UExport-derived type instances.
```

<a id="sym-1141145"></a>

## ObjectTools::GetDirectoryFromObjectPath

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 603 · prototype

```
void ObjectTools::GetDirectoryFromObjectPath(const UObject * Obj,FString & OutResult)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131399)

Комментарий исходника

```
Assembles a path from the outer chain of the specified object.
```

<a id="sym-1141146"></a>

## ObjectTools::ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 618 · prototype

```
ObjectTools::ENUM_CLASS_FLAGS(EInUseSearchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1141147"></a>

## ObjectTools::TagInUseObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 626 · prototype

```
void ObjectTools::TagInUseObjects(EInUseSearchOption SearchOption,EInUseSearchFlags InUseSearchFlags=EInUseSearchFlags::None)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131400)

Комментарий исходника

```
Tags objects which are in use by levels specified by the search option

@param SearchOption                  The search option for finding in use objects
@param bShouldSkipCompilingAssets    Whether to avoid stalls on assets still being compiled.
```

<a id="sym-1141148"></a>

## ObjectTools::OpenPropertiesForSelectedObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 634 · prototype

```
TSharedPtr<SWindow> ObjectTools::OpenPropertiesForSelectedObjects(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131401)

Комментарий исходника

```
Opens a property window for the selected objects

@param SelectedObjects	The objects to view in the property window
@return Pointer to the new properties window.
```

<a id="sym-1141149"></a>

## ObjectTools::RemoveDeletedObjectsFromPropertyWindows

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 641 · prototype

```
void ObjectTools::RemoveDeletedObjectsFromPropertyWindows(TArray<UObject * > & DeletedObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131402)

Комментарий исходника

```
Removes deleted objects from open property windows

@param DeletedObjects	The objects to remove
```

<a id="sym-1141150"></a>

## ObjectTools::IsAssetValidForPlacing

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 644 · prototype

```
bool ObjectTools::IsAssetValidForPlacing(UWorld * InWorld,const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131403)

<a id="sym-1141151"></a>

## ObjectTools::IsClassValidForPlacing

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 653 · prototype

```
bool ObjectTools::IsClassValidForPlacing(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131404)

Комментарий исходника

```
Determines if the class is placeable in a world.

@param InClass	Class to test.

@return true if the class can be placed in the world.
```

<a id="sym-1141152"></a>

## ObjectTools::IsClassRedirector

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 662 · prototype

```
bool ObjectTools::IsClassRedirector(const UClass * Class)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131406)

Комментарий исходника

```
Determines if a given class is a redirector.

@param Class	The class

@return true if the class is a redirector, otherwise false.
```

<a id="sym-1141153"></a>

## ObjectTools::AreObjectsOfEquivalantType

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 671 · prototype

```
bool ObjectTools::AreObjectsOfEquivalantType(const TArray<UObject * > & InProposedObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131405)

Комментарий исходника

```
Determines if an array of objects are all of interchangeable types.

@param InProposedObjects	The objects to check.

@return true if all objects are interchangeable, otherwise false.
```

<a id="sym-1141154"></a>

## ObjectTools::AreClassesInterchangeable

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 682 · prototype

```
bool ObjectTools::AreClassesInterchangeable(const UClass * ClassA,const UClass * ClassB)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131407)

Комментарий исходника

```
Determines if two classes are interchangeable.  This would tell you if you could substitute one object
reference for another.  For example, Material and MaterialInstances are interchangeable.

@param ClassA	The first class
@param ClassB	The second class

@return true if they are interchangeable otherwise false.
```

<a id="sym-1141155"></a>

## ObjectTools::GatherObjectReferencersForDeletion

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 693 · prototype

```
void ObjectTools::GatherObjectReferencersForDeletion(UObject * InObject,bool & bOutIsReferenced,bool & bOutIsReferencedByUndo,FReferencerInformationList * OutMemoryReferences=nullptr,bool bInRequireReferencingProperties=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131320)

Комментарий исходника

```
Find referencers of an object to be deleted.

@param InObject                          The object to be deleted.
@param bOutIsReferenced	                Set if the object is currently referenced
@param bOutIsReferencedByUndo	        Set if the object is currently referenced by an undo transaction
@param OutMemoryReferences               Optional pointer if specific information is required about referencers
@param bInRequireReferencingProperties   Whether referencing properties information should be filled. (Opt-in only has it can degrade performance)
```

<a id="sym-1141156"></a>

## ObjectTools::GatherSubObjectsForReferenceReplacement

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 701 · prototype

```
void ObjectTools::GatherSubObjectsForReferenceReplacement(TSet<UObject * > & InObjects,TSet<UObject * > & ObjectsToExclude,TSet<UObject * > & OutObjectsAndSubObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131321)

Комментарий исходника

```
Find any subobjects that might also need references replaced for a deep copy
@param InObjects					The objects that are going to have their references replaced
@param ObjectsToExclude			Any objects that should not have their references replaced
@param OutObjectsAndSubobjects	The complete list of objects and any subobjects that should have references replaced
```

<a id="sym-1141157"></a>

## ObjectTools::GatherPropertyChainsToObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 715 · prototype

```
bool ObjectTools::GatherPropertyChainsToObject(const UObject * SourceObject,const UObject * ObjectToSearchFor,TArray<FString> & OutFoundPropertyChains)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131323)

Комментарий исходника

```
Given a SourceObject and ObjectToSearchFor will attempt to find the ObjectToSearchFor on the given object.
If the ObjectToSearchFor is found this will report back properties needed to traverse to find this pointer.
This is useful to find out where a reference is being pulled in from.

Uses the CVar ObjectTools.MaxTimesToCheckSameObject to configure how many times the same object should be checked and traversed. This is to help avoid circular dependencies.

@param SourceObject - which object we will scan the properties on to attempt to find the given ObjectToSearchFor
@param ObjectToSearchFor - which object we will look for on each property of the SourceObject
@param OutFoundPropertyChains - an array of strings for which properties to traverse to find the ObjectToSearchFor
@return true when the ObjectToSearchFor is found, otherwise false.
```

<a id="sym-1141158"></a>

## ObjectTools::BatchGetArchetypeInstances

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 725 · prototype

```
void ObjectTools::BatchGetArchetypeInstances(TArrayView<UObject * > InObjects,TArray<TArray<UObject * >> & OutInstances)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131408)

Комментарий исходника

```
Batch version of UObject::GetArchetypeInstances.  Can be considerably faster in large worlds when querying multiple objects with the
same UClass, as it only traverses the world once per UClass.  Null pointers are allowed for InObjects, returning an empty output.

@param	InObjects		list of objects to query for archetype instances
@param	OutInstances	per InObjects array element, receives the list of objects which have the given object in its archetype chain
```

<a id="sym-1141159"></a>

## ObjectTools::GetUserFacingFunctionName

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 734 · prototype

```
FText ObjectTools::GetUserFacingFunctionName(const UFunction * Function,bool bAllowFriendlyNames=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131410)

Комментарий исходника

```
Gets the user-facing name for the given UFunction.
@param Function				the function to find the name for
@param bAllowFriendlyNames	set to true if you will allow a FriendlyName (name with spaces which does not match the Function's Name)
@return the name as localized text
```

<a id="sym-1141160"></a>

## ObjectTools::GetDefaultTooltipForFunction

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 743 · prototype

```
FString ObjectTools::GetDefaultTooltipForFunction(const UFunction * Function,bool bIncludeTarget=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131411)

Комментарий исходника

```
Gets the non-specific tooltip for the given UFunction.
@param Function the function to find the tooltip for
@param bIncludeTarget if true, appends a "Target is [ClassName]" line identifying the function's owning class
@return the tooltip as a string
```

<a id="sym-1141161"></a>

## ObjectTools::GetDefaultTooltipForFunctionParam

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 751 · prototype

```
FString ObjectTools::GetDefaultTooltipForFunctionParam(const UFunction * Function,const FString & ParamName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131413)

Комментарий исходника

```
Gets the non-specific tooltip for the given UFunction parameter.
@param Function the function to parse the param tooltip from
@param ParamName the name of the parameter
@return the tooltip as a string
```

<a id="sym-1141162"></a>

## ObjectTools::GetDefaultTooltipForFunctionReturn

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 758 · prototype

```
FString ObjectTools::GetDefaultTooltipForFunctionReturn(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131414)

Комментарий исходника

```
Gets the non-specific tooltip for the given UFunction's return value.
@param Function the function to parse the return tooltip from
@return the tooltip as a string
```

<a id="sym-1141163"></a>

## ThumbnailTools::QueryPackageFileNameForObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 780 · prototype

```
bool ThumbnailTools::QueryPackageFileNameForObject(const FString & InFullName,FString & OutPackageFileName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131433)

Комментарий исходника

```
Finds the file path/name of an existing package for the specified object full name, or false if the package is not valid.
```

<a id="sym-1141164"></a>

## ThumbnailTools::RenderThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 792 · prototype

```
void ThumbnailTools::RenderThumbnail(UObject * InObject,const uint32 InImageWidth,const uint32 InImageHeight,EThumbnailTextureFlushMode::Type InFlushMode,FTextureRenderTargetResource * InRenderTargetResource=NULL,FObjectThumbnail * OutThumbnail=NULL)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131427)

Комментарий исходника

```
Renders a thumbnail for the specified object.

@param	InObject				the rendered thumbnail will represent this object
@param	InImageWidth			the maximum width of the thumbnail. It may be smaller when supplying a OutThumbnail.
@param	InImageHeight			the maximum height of the thumbnail. It may be smaller when supplying a OutThumbnail.
@param	InFlushMode				Flushes or not texture streaming before rendering
@param	InRenderTargetResource	if non-NULL, the render target that will receive the thumbnail.
@param	OutThumbnail			if non-NULL, the FObjectThumbnail that will receive the thumbnail data. This would also force a synchronization with the RenderThread
```

<a id="sym-1141165"></a>

## ThumbnailTools::FAsyncObjectThumbnail::FAsyncObjectThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 803 · prototype

```
ThumbnailTools::FAsyncObjectThumbnail::FAsyncObjectThumbnail(int32 InWidth,int32 InHeight,TSharedRef<FRHIGPUTextureReadback> InTextureReadback)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131417)

<a id="sym-1141166"></a>

## ThumbnailTools::FAsyncObjectThumbnail::IsTextureReadbackReady

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 806 · prototype

```
bool ThumbnailTools::FAsyncObjectThumbnail::IsTextureReadbackReady() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131419)

Комментарий исходника

```
Checks if the texture data is available to be readback
```

<a id="sym-1141167"></a>

## ThumbnailTools::FAsyncObjectThumbnail::EnqueueReadbackDataCopy

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 809 · prototype

```
void ThumbnailTools::FAsyncObjectThumbnail::EnqueueReadbackDataCopy()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131420)

Комментарий исходника

```
Enqueues a render command to copy the texture readback data to the ObjectThumbnail
```

<a id="sym-1141168"></a>

## ThumbnailTools::FAsyncObjectThumbnail::IsObjectThumbnailReady

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 812 · prototype

```
bool ThumbnailTools::FAsyncObjectThumbnail::IsObjectThumbnailReady() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131418)

Комментарий исходника

```
ObjectThumbnail is available
```

<a id="sym-1141169"></a>

## ThumbnailTools::FAsyncObjectThumbnail::ConsumeObjectThumbnailUnchecked

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 818 · function

```
FObjectThumbnail ThumbnailTools::FAsyncObjectThumbnail::ConsumeObjectThumbnailUnchecked()
```

Возвращает результат ObjectThumbnailFuture->Consume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает ObjectThumbnailFuture->Consume()
```

<a id="sym-1141170"></a>

## ThumbnailTools::RenderThumbnailAsync

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 838 · prototype

```
TOptional<FAsyncObjectThumbnail> ThumbnailTools::RenderThumbnailAsync(UObject * InObject,const uint32 InImageWidth,const uint32 InImageHeight,EThumbnailTextureFlushMode::Type InFlushMode,FTextureRenderTargetResource * InRenderTargetResource=nullptr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131428)

Комментарий исходника

```
Renders a thumbnail for the specified object.
A FObjectThumbnail will be filled once the rendering is complete.

@param	InObject					the rendered thumbnail will represent this object
@param	InImageWidth				the maximum width of the thumbnail. It may be smaller when supplying a OutThumbnail.
@param	InImageHeight				the maximum height of the thumbnail. It may be smaller when supplying a OutThumbnail.
@param	InFlushMode					Flushes or not texture streaming before rendering
@param	InRenderTargetResource		if non-NULL, the render target that will receive the thumbnail.
```

<a id="sym-1141171"></a>

## ThumbnailTools::GenerateThumbnailForObjectToSaveToDisk

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 842 · prototype

```
FObjectThumbnail * ThumbnailTools::GenerateThumbnailForObjectToSaveToDisk(UObject * InObject)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131429)

Комментарий исходника

```
Generates a thumbnail for the specified object and caches it. Used to generate the thumbnail that gets saved in a package.
```

<a id="sym-1141172"></a>

## ThumbnailTools::CacheThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 853 · prototype

```
FObjectThumbnail * ThumbnailTools::CacheThumbnail(const FString & ObjectFullName,FObjectThumbnail * Thumbnail,UPackage * DestPackage)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131430)

Комментарий исходника

```
Caches a thumbnail into a package's thumbnail map.

@param	ObjectFullName	the full name for the object to associate with the thumbnail
@param	Thumbnail		the thumbnail to cache; specify NULL to remove the current cached thumbnail
@param	DestPackage		the package that will hold the cached thumbnail

@return	pointer to the thumbnail data that was cached into the package
```

<a id="sym-1141173"></a>

## ThumbnailTools::CacheEmptyThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 861 · prototype

```
void ThumbnailTools::CacheEmptyThumbnail(const FString & ObjectFullName,UPackage * DestPackage)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131431)

Комментарий исходника

```
Caches an empty thumbnail entry

@param	ObjectFullName	the full name for the object to associate with the thumbnail
@param	DestPackage		the package that will hold the cached thumbnail
```

<a id="sym-1141174"></a>

## ThumbnailTools::FindCachedThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 864 · prototype

```
const FObjectThumbnail * ThumbnailTools::FindCachedThumbnail(const FString & InFullName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131442)

Комментарий исходника

```
Searches for an object's thumbnail in memory and returns it if found
```

<a id="sym-1141175"></a>

## ThumbnailTools::GetThumbnailForObject

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 867 · prototype

```
FObjectThumbnail * ThumbnailTools::GetThumbnailForObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131443)

Комментарий исходника

```
Returns the thumbnail for the specified object or NULL if one doesn't exist yet
```

<a id="sym-1141176"></a>

## ThumbnailTools::LoadThumbnailFromPackage

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 870 · prototype

```
bool ThumbnailTools::LoadThumbnailFromPackage(const FAssetData & AssetData,FObjectThumbnail & OutThumbnail)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131446)

Комментарий исходника

```
Loads the thumbnail of an asset from the specified package file name (or from the external thumbnail cache file if it exists)
```

<a id="sym-1141177"></a>

## ThumbnailTools::LoadThumbnailsFromPackage

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 873 · prototype

```
bool ThumbnailTools::LoadThumbnailsFromPackage(const FString & InPackageFileName,const TSet<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131451)

Комментарий исходника

```
Loads thumbnails from the specified package file name (or from the external thumbnail cache file if it exists)
```

<a id="sym-1141178"></a>

## ThumbnailTools::LoadThumbnailsFromPackageDirectly

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 876 · prototype

```
bool ThumbnailTools::LoadThumbnailsFromPackageDirectly(const FString & InPackageFileName,const TSet<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails,const FString & InPackageFileNameToOpen)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131444)

Комментарий исходника

```
Loads thumbnails from the specified package file name (without using external thumbnail cache or delegates, only attempts to read from InPackageFileNameToOpen provided)
```

<a id="sym-1141179"></a>

## ThumbnailTools::ConditionallyLoadThumbnailsFromPackage

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 879 · prototype

```
bool ThumbnailTools::ConditionallyLoadThumbnailsFromPackage(const FString & InPackageFileName,const TSet<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131452)

Комментарий исходника

```
Loads thumbnails from a package unless they're already cached in that package's thumbnail map
```

<a id="sym-1141180"></a>

## ThumbnailTools::ConditionallyLoadThumbnailsForObjects

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 882 · prototype

```
bool ThumbnailTools::ConditionallyLoadThumbnailsForObjects(const TArray<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131453)

Комментарий исходника

```
Loads thumbnails for the specified objects (or copies them from a cache, if they're already loaded.)
```

<a id="sym-1141181"></a>

## ThumbnailTools::AssetHasCustomThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 888 · prototype

```
bool ThumbnailTools::AssetHasCustomThumbnail(const FString & InAssetDataFullName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131454)

Комментарий исходника

```
Returns true if the given asset has a custom thumbnail cached or on the disk.
```

<a id="sym-1141182"></a>

## ThumbnailTools::AssetHasCustomThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 889 · prototype

```
bool ThumbnailTools::AssetHasCustomThumbnail(const FString & InAssetDataFullName,FObjectThumbnail & OutThumbnail)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131455)

<a id="sym-1141183"></a>

## ThumbnailTools::AssetHasCustomCreatedThumbnail

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 891 · prototype

```
bool ThumbnailTools::AssetHasCustomCreatedThumbnail(const FString & InAssetDataFullName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131456)

Комментарий исходника

```
Returns true if the given asset has a custom thumbnail cached or on the disk and if the thumbnail was captured from a viewport.
```

<a id="sym-1141184"></a>

## ThumbnailTools::AddLoadThumbnailsFromPackageDelegate

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 894 · prototype

```
FDelegateHandle ThumbnailTools::AddLoadThumbnailsFromPackageDelegate(FLoadThumbnailsFromPackage InDelegate)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131448)

Комментарий исходника

```
Add delegate to handle loading of thumbnail from package.
```

<a id="sym-1141185"></a>

## ThumbnailTools::RemoveLoadThumbnailsFromPackageDelegate

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 897 · prototype

```
void ThumbnailTools::RemoveLoadThumbnailsFromPackageDelegate(const FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131449)

Комментарий исходника

```
Remove delegate to handle loading of thumbnail from package.
```

<a id="sym-1141186"></a>

## ThumbnailTools::LoadThumbnailsFromPackageUsingExternalFolders

Source/Editor/UnrealEd/Public/ObjectTools.h, строка 900 · prototype

```
bool ThumbnailTools::LoadThumbnailsFromPackageUsingExternalFolders(const FString & InPackageFileName,const TSet<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails,TConstArrayView<FString> ExternalFolders)
```

Комментарий исходника

```
Loads thumbnails from the specified package file name
```

<a id="sym-1141187"></a>

## FAutoPackageBackup::BackupPackage

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 34 · prototype

```
bool FAutoPackageBackup::BackupPackage(const UPackage & InPackage)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131554)

Комментарий исходника

```
Create a backup of the specified package. A backup is only created if the specified
package meets specific criteria, as outlined in the comments for ShouldBackupPackage().

@param	InPackage	Package which should be backed up

@see		FAutoPackageBackup::ShouldBackupPackage()

@return	true if the package was successfully backed up; false if it was not
```

<a id="sym-1141188"></a>

## FAutoPackageBackup::BackupPackages

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 47 · prototype

```
bool FAutoPackageBackup::BackupPackages(const TArray<UPackage * > & InPackages)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131555)

Комментарий исходника

```
Create a backup of the specified packages. A backup is only created if a specified
package meets specific criteria, as outlined in the comments for ShouldBackupPackage().

@param	InPackage	Package which should be backed up

@see		FAutoPackageBackup::ShouldBackupPackage()

@return	true if all provided packages were successfully backed up; false if one or more
		were not
```

<a id="sym-1141189"></a>

## FAutoPackageBackup::ShouldBackupPackage

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 62 · prototype

```
bool FAutoPackageBackup::ShouldBackupPackage(const UPackage & InPackage,FString & OutFilename)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131556)

Комментарий исходника

```
Helper function designed to determine if the provided package should be backed up or not.
The function checks for many conditions, such as if the package is too large to backup,
if the package has a particular attribute that should prevent it from being backed up (such
as being marked for PIE-use), if cooking is in progress, etc.

@param	InPackage		Package which should be checked to see if its valid for backing-up
@param	OutFileName		File name of the package on disk if the function determines the package
						already existed

@return	true if the package is valid for backing-up; false otherwise
```

<a id="sym-1141190"></a>

## FAutoPackageBackup::IsPackageBackupEnabled

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 70 · prototype

```
bool FAutoPackageBackup::IsPackageBackupEnabled()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131557)

Комментарий исходника

```
Helper function that returns whether the user has package backups enabled or not. The value
is determined by a configuration INI setting.

@return	true if package backups are enabled; false otherwise
```

<a id="sym-1141191"></a>

## FAutoPackageBackup::GetMaxAllowedBackupSpace

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 78 · prototype

```
int32 FAutoPackageBackup::GetMaxAllowedBackupSpace()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131558)

Комментарий исходника

```
Helper function that returns the maximum amount of space the user has designated to allow for
package backups. This value is determined by a configuration INI setting.

@return	The maximum amount of space allowed, in bytes
```

<a id="sym-1141192"></a>

## FAutoPackageBackup::GetBackupInterval

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 87 · prototype

```
int32 FAutoPackageBackup::GetBackupInterval()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131559)

Комментарий исходника

```
Helper function that returns the time in between backups of a package before another backup of
the same package should be considered valid. This value is determined by a configuration INI setting,
and prevents a package from being backed-up over and over again in a small time frame.

@return	The interval to wait before allowing another backup of the same package, in seconds
```

<a id="sym-1141193"></a>

## FAutoPackageBackup::GetBackupDirectory

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 94 · prototype

```
FString FAutoPackageBackup::GetBackupDirectory()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131560)

Комментарий исходника

```
Helper function that returns the directory to store package backups in.

@return	String containing the directory to store package backups in.
```

<a id="sym-1141194"></a>

## FAutoPackageBackup::PerformBackupSpaceMaintenance

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 110 · prototype

```
bool FAutoPackageBackup::PerformBackupSpaceMaintenance(TArray<struct FBackupFileInfo> & InBackupFiles,int64 InSpaceUsed,int64 InSpaceRequired)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131561)

Комментарий исходника

```
Deletes old backed-up package files until the provided amount of space (in bytes)
is available to use in the backup directory. Fails if the provided amount of space
is more than the amount of space the user has allowed for backups or if enough space
could not be made.

@param	InBackupFiles		File info of the files in the backup directory
@param	InSpaceUsed			The amount of space, in bytes, the files in the provided array take up
@param	InSpaceRequired		The amount of space, in bytes, to assure is available
							for the purposes of package backups

@return	true if the space was successfully provided, false if not or if the requested space was
		greater than the max allowed space by the user
```

<a id="sym-1141195"></a>

## FAutoPackageBackup::FAutoPackageBackup

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 114 · prototype

```
FAutoPackageBackup::FAutoPackageBackup(const FAutoPackageBackup &)
```

Комментарий исходника

```
Copy constructor, Destructor, and Self-assignment operator all left private and un-implemented in
order to prevent the class from being instantiated
```

<a id="sym-1141196"></a>

## FAutoPackageBackup::~FAutoPackageBackup

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 115 · prototype

```
FAutoPackageBackup::~FAutoPackageBackup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1141197"></a>

## FAutoPackageBackup::operator =

Source/Editor/UnrealEd/Public/PackageBackup.h, строка 116 · prototype

```
FAutoPackageBackup & FAutoPackageBackup::operator =(const FAutoPackageBackup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1141198"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPackageHelperFunctions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1141199"></a>

## SearchDirectoryRecursive

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 49 · prototype

```
void SearchDirectoryRecursive(const FString & SearchPathMask,TArray<FString> & out_PackageNames,TArray<FString> & out_PackageFilenames)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117977)

<a id="sym-1141200"></a>

## NormalizePackageNames

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 61 · prototype

```
bool NormalizePackageNames(TArray<FString> PackageNames,TArray<FString> & PackagePathNames,const FString & PackageWildcard=FString (TEXT ("*.*")),uint8 PackageFilter=NORMALIZE_DefaultFlags)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117978)

Комментарий исходника

```
Takes an array of package names (in any format) and converts them into relative pathnames for each package.

@param	PackageNames		the array of package names to normalize.  If this array is empty, the complete package list will be used.
@param	PackagePathNames	will be filled with the complete relative path name for each package name in the input array
@param	PackageWildcard		if specified, allows the caller to specify a wildcard to use for finding package files
@param	PackageFilter		allows the caller to limit the types of packages returned.

@return	true if packages were found successfully, false otherwise.
```

<a id="sym-1141201"></a>

## SavePackageHelper

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 74 · prototype

```
bool SavePackageHelper(UPackage * Package,FString Filename,EObjectFlags KeepObjectFlags=RF_Standalone,FOutputDevice * ErrorDevice=GWarn,ESaveFlags SaveFlags=SAVE_None)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117981)

Комментарий исходника

```
Helper function to save a package that may or may not be a map package

@param	Package		The package to save
@param	Filename	The location to save the package to
@param	KeepObjectFlags	Objects with any these flags will be kept when saving even if unreferenced.
@param	ErrorDevice	the output device to use for warning and error messages

@return true if successful
```

<a id="sym-1141202"></a>

## SavePackageHelper

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 77 · prototype

```
bool SavePackageHelper(UPackage * Package,FString Filename,EObjectFlags KeepObjectFlags,FOutputDevice * ErrorDevice,FLinkerNull * LinkerToConformAgainst,ESaveFlags SaveFlags=SAVE_None)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117980)

<a id="sym-1141203"></a>

## FContentHelper::FContentHelper

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 90 · prototype

```
FContentHelper::FContentHelper()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117992)

<a id="sym-1141204"></a>

## FContentHelper::FContentHelper

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 92 · prototype

```
FContentHelper::FContentHelper(const TSharedRef<ICollectionContainer> & InCollectionContainer)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117993)

<a id="sym-1141205"></a>

## FContentHelper::~FContentHelper

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 94 · function

```
FContentHelper::~FContentHelper()
```

AST · строки 94–100

```
96 Если (bInitialized == true)
98   Вызывает Shutdown()
```

<a id="sym-1141206"></a>

## FContentHelper::Initialize

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 107 · prototype

```
bool FContentHelper::Initialize()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117994)

Комментарий исходника

```
Initialize the Collection helper

@return	bool					true if successful, false if failed
```

<a id="sym-1141207"></a>

## FContentHelper::Shutdown

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 112 · prototype

```
void FContentHelper::Shutdown()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117995)

Комментарий исходника

```
Shutdown the collection helper
```

<a id="sym-1141208"></a>

## FContentHelper::CreateCollection

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 121 · prototype

```
bool FContentHelper::CreateCollection(FName CollectionName,ECollectionShareType::Type InType)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117996)

Комментарий исходника

```
Create a new tag

@param	CollectionName		The name of the tag to create

@return	bool			true if successful, false if failed
```

<a id="sym-1141209"></a>

## FContentHelper::ClearCollection

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 131 · prototype

```
bool FContentHelper::ClearCollection(FName InCollectionName,ECollectionShareType::Type InType)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117997)

Комментарий исходника

```
Clear the given collection

@param	InCollectionName		The name of the collection to clear
@param	InType					Type of collection

@return	bool					true if successful, false if failed
```

<a id="sym-1141210"></a>

## FContentHelper::SetCollection

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 142 · prototype

```
bool FContentHelper::SetCollection(FName InCollectionName,ECollectionShareType::Type InType,const TArray<FSoftObjectPath> & InAssetList)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117998)

Комментарий исходника

```
Fill the given collection with the given list of assets

@param	InCollectionName	The name of the collection to fill
@param	InType				Type of collection
@param	InAssetList			The list of items to fill the collection with (can be empty)

@return	bool				true if successful, false if not.
```

<a id="sym-1141211"></a>

## FContentHelper::UpdateCollection

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 154 · prototype

```
bool FContentHelper::UpdateCollection(FName InCollectionName,ECollectionShareType::Type InType,const TArray<FSoftObjectPath> & InAddList,const TArray<FSoftObjectPath> & InRemoveList)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117999)

Комментарий исходника

```
Update the given collection with the lists of adds/removes

@param	InCollectionName	The name of the collection to update
@param	InType				Type of collection
@param	InAddList			The list of items to ADD to the collection (can be empty)
@param	InRemoveList		The list of items to REMOVE from the collection (can be empty)

@return	bool				true if successful, false if not.
```

<a id="sym-1141212"></a>

## FContentHelper::QueryAssetsInCollection

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 165 · prototype

```
bool FContentHelper::QueryAssetsInCollection(FName InCollectionName,ECollectionShareType::Type InType,TArray<FSoftObjectPath> & OutAssetPaths)
```

[Разбор связанной реализации](symbols-1118.md#sym-1118000)

Комментарий исходника

```
Retrieve the assets contained in the given collection.

@param	InCollectionName	Name of collection to query
@param	InType				Type of collection
@param	OutAssetPaths		The assets contained in the collection

@return True if collection was created successfully
```

<a id="sym-1141213"></a>

## FContentHelper::CreateAssetSet

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 169 · prototype

```
bool FContentHelper::CreateAssetSet(FName InSetName,ECollectionShareType::Type InSetType)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117987)

Комментарий исходника

```
Creates a new collection
```

<a id="sym-1141214"></a>

## FContentHelper::ClearAssetSet

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 172 · prototype

```
bool FContentHelper::ClearAssetSet(FName InSetName,ECollectionShareType::Type InSetType)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117988)

Комментарий исходника

```
Clears the content of a Tag or Collection
```

<a id="sym-1141215"></a>

## FContentHelper::AssignSetContent

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 175 · prototype

```
bool FContentHelper::AssignSetContent(FName InSetName,ECollectionShareType::Type InType,const TArray<FSoftObjectPath> & InAssetList)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117989)

Комментарий исходника

```
Sets the contents of a Tag or Collection to be the InAssetList. Assets not mentioned in the list will be untagged.
```

<a id="sym-1141216"></a>

## FContentHelper::UpdateSetContent

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 178 · prototype

```
bool FContentHelper::UpdateSetContent(FName InSetName,ECollectionShareType::Type InType,const TArray<FSoftObjectPath> & InAddList,const TArray<FSoftObjectPath> & InRemoveList)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117990)

Комментарий исходника

```
Add and remove assets for the specified Tag or Connection. Assets from InAddList are added; assets from InRemoveList are removed.
```

<a id="sym-1141217"></a>

## FContentHelper::QuerySetContent

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 181 · prototype

```
bool FContentHelper::QuerySetContent(FName InCollectionName,ECollectionShareType::Type InType,TArray<FSoftObjectPath> & OutAssetPaths)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117991)

Комментарий исходника

```
Get the list of all assets in the specified Collection or Tag
```

<a id="sym-1141218"></a>

## DoActionToAllPackages

Source/Editor/UnrealEd/Public/PackageHelperFunctions.h, строка 196 · function

```
void DoActionToAllPackages(UCommandlet * Commandlet,const FString & Params)
```

AST · строки 196–269

```
199 Объявляет — TArray<FString> Tokens;
200 Объявляет — TArray<FString> Switches;
202 Вызывает UE_LOGF(LogPackageHelperFunctions, Warning, "%ls", *Params)
204 Объявляет — const TCHAR* Parms = *Params;
205 Вызывает UCommandlet::ParseCommandLine(Parms, Tokens, Switches)
207 Объявляет — const bool bVerbose = Switches.Contains(TEXT("VERBOSE"));
208 Объявляет — const bool bLoadMaps = Switches.Contains(TEXT("LOADMAPS"));
209 Объявляет — const bool bOverrideLoadMaps = Switches.Contains(TEXT("OVERRIDELOADMAPS"));
210 Объявляет — const bool bOnlyLoadMaps = Switches.Contains(TEXT("ONLYLOADMAPS"));
211 Объявляет — const bool bSkipReadOnly = Switches.Contains(TEXT("SKIPREADONLY"));
212 Объявляет — const bool bOverrideSkipOnly = Switches.Contains(TEXT("OVERRIDEREADONLY"));
213 Объявляет — const bool bGCEveryPackage = Switches.Contains(TEXT("GCEVERYPACKAGE"));
215 Объявляет — TArray<FString> FilesInPath;
216 Вызывает FEditorFileUtils::FindAllPackageFiles(FilesInPath)
218 Объявляет — int32 GCIndex = 0;
219 Цикл — for( int32 FileIndex = 0; FileIndex < FilesInPath.Num(); FileIndex++ )
221   Объявляет — const FString& Filename = FilesInPath[FileIndex];
223   Объявляет — const bool bIsAutoSave = Filename.Contains( TEXT("AUTOSAVES") );
226   Если ( bSkipReadOnly && !bOverrideSkipOnly )
228     Объявляет — const bool bIsReadOnly = IFileManager::Get().IsReadOnly( *Filename );
229     Если ( bIsReadOnly )
231       Вызывает UE_LOGF(LogPackageHelperFunctions, Warning, "Skipping %ls (read-only)", *Filename)
232       Переходит к следующей итерации — continue;
237   Если ( ((!bLoadMaps && !bOnlyLoadMaps) || bOverrideLoadMaps) && ( FPaths::GetExtension(Filename, true) == FPackageName::GetMapPackageExtension() ) )
239     Переходит к следующей итерации — continue;
243   Если ( ( bOnlyLoadMaps == true ) && ( FPaths::GetExtension(Filename, true) != FPackageName::GetMapPackageExtension() ) )
245     Переходит к следующей итерации — continue;
248   Если ( bVerbose == true )
250     Вызывает UE_LOGF(LogPackageHelperFunctions, Warning, "Loading %ls", *Filename )
253   Объявляет — UPackage* Package = LoadPackage( NULL, *Filename, LOAD_None );
254   Если ( Package != NULL )
256     Объявляет — FUNCTOR TheFunctor;
257     Вызывает TheFunctor.template DoIt<OBJECTYPE>( Commandlet, Package, Tokens, Switches )
259   Иначе
261     Вызывает UE_LOGF(LogPackageHelperFunctions, Error, "Error loading %ls!", *Filename )
264   Если ( ( (++GCIndex % 10) == 0 ) || ( bGCEveryPackage == true ) )
266     Вызывает CollectGarbage(RF_NoFlags)
```

<a id="sym-1141219"></a>

## FPackageSourceControlHelper::UseSourceControl

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 14 · prototype

```
bool FPackageSourceControlHelper::UseSourceControl() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131594)

<a id="sym-1141220"></a>

## FPackageSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 15 · prototype

```
bool FPackageSourceControlHelper::Delete(const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131596)

<a id="sym-1141221"></a>

## FPackageSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 16 · prototype

```
bool FPackageSourceControlHelper::Delete(const TArray<FString> & PackageNames,bool bErrorsAsWarnings=false) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131597)

<a id="sym-1141222"></a>

## FPackageSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 17 · prototype

```
bool FPackageSourceControlHelper::Delete(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131598)

<a id="sym-1141223"></a>

## FPackageSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 18 · prototype

```
bool FPackageSourceControlHelper::Delete(const TArray<UPackage * > & Packages) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131599)

<a id="sym-1141224"></a>

## FPackageSourceControlHelper::AddToSourceControl

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 19 · prototype

```
bool FPackageSourceControlHelper::AddToSourceControl(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131600)

<a id="sym-1141225"></a>

## FPackageSourceControlHelper::AddToSourceControl

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 20 · prototype

```
bool FPackageSourceControlHelper::AddToSourceControl(const TArray<UPackage * > & Packages,bool bErrorsAsWarnings=false) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131601)

<a id="sym-1141226"></a>

## FPackageSourceControlHelper::AddToSourceControl

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 21 · prototype

```
bool FPackageSourceControlHelper::AddToSourceControl(const TArray<FString> & PackageNames,bool bErrorsAsWarnings=false) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131602)

<a id="sym-1141227"></a>

## FPackageSourceControlHelper::Checkout

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 22 · prototype

```
bool FPackageSourceControlHelper::Checkout(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131603)

<a id="sym-1141228"></a>

## FPackageSourceControlHelper::Checkout

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 23 · prototype

```
bool FPackageSourceControlHelper::Checkout(const TArray<FString> & PackageNames,bool bErrorsAsWarnings=false) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131604)

<a id="sym-1141229"></a>

## FPackageSourceControlHelper::GetDesiredStatesForModification

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 24 · prototype

```
bool FPackageSourceControlHelper::GetDesiredStatesForModification(const TArray<FString> & PackageNames,TArray<FString> & OutPackagesToCheckout,TArray<FString> & OutPackagesToAdd,bool bErrorsAsWarnings=false) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131605)

<a id="sym-1141230"></a>

## FPackageSourceControlHelper::GetMarkedForDeleteFiles

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 25 · prototype

```
bool FPackageSourceControlHelper::GetMarkedForDeleteFiles(const TArray<FString> & PackageFilenames,TArray<FString> & OutPackageFilenames,bool bErrorsAsWarnings=false) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131606)

<a id="sym-1141231"></a>

## FPackageSourceControlHelper::GetSourceControlProvider

Source/Editor/UnrealEd/Public/PackageSourceControlHelper.h, строка 27 · prototype

```
ISourceControlProvider & FPackageSourceControlHelper::GetSourceControlProvider() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131595)

<a id="sym-1141232"></a>

## UPackageTools::GetFilteredPackageList

Source/Editor/UnrealEd/Public/PackageTools.h, строка 45 · prototype

```
void UPackageTools::GetFilteredPackageList(TSet<UPackage * > & OutFilteredPackageMap)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131615)

Комментарий исходника

```
Filters the global set of packages.

@param	OutGroupPackages			The map that receives the filtered list of group packages.
@param	OutPackageList				The array that will contain the list of filtered packages.
```

<a id="sym-1141233"></a>

## UPackageTools::GetObjectsInPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 54 · prototype

```
void UPackageTools::GetObjectsInPackages(const TArray<UPackage * > * InPackages,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131616)

Комментарий исходника

```
Fills the OutObjects list with all valid objects that are supported by the current
browser settings and that reside withing the set of specified packages.

@param	InPackages			Filters objects based on package.
@param	OutObjects			[out] Receives the list of objects
```

<a id="sym-1141234"></a>

## UPackageTools::HandleFullyLoadingPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 64 · prototype

```
bool UPackageTools::HandleFullyLoadingPackages(const TArray<UPackage * > & TopLevelPackages,const FText & OperationText)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131618)

Комментарий исходника

```
Handles fully loading passed in packages.

@param	TopLevelPackages	Packages to be fully loaded.
@param	OperationText		Text describing the operation; appears in the warning string presented to the user.

@return true if all packages where fully loaded, false otherwise
```

<a id="sym-1141235"></a>

## UPackageTools::LoadPackage

Source/Editor/UnrealEd/Public/PackageTools.h, строка 76 · prototype

```
UPackage * UPackageTools::LoadPackage(FString InFilename,uint32 InLoadFlags=0)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131619)

Комментарий исходника

```
Loads the specified package file (or returns an existing package if it's already loaded.)

@param	InFilename	File name of package to load
@param	InLoadFlags	Flags controlling loading behavior, from the ELoadFlags enum


@return	The loaded package (or NULL if something went wrong.)
```

<a id="sym-1141236"></a>

## UPackageTools::UnloadPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 85 · prototype

```
bool UPackageTools::UnloadPackages(const TArray<UPackage * > & PackagesToUnload)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131620)

Комментарий исходника

```
Helper function that attempts to unload the specified top-level packages.

@param	PackagesToUnload	the list of packages that should be unloaded

@return	true if the set of loaded packages was changed
```

<a id="sym-1141237"></a>

## UPackageTools::UnloadPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 96 · prototype

```
bool UPackageTools::UnloadPackages(const TArray<UPackage * > & PackagesToUnload,FText & OutErrorMessage,bool bUnloadDirtyPackages=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131621)

Комментарий исходника

```
Helper function that attempts to unload the specified top-level packages.

@param	PackagesToUnload		the list of packages that should be unloaded
@param	OutErrorMessage			An error message specifying any problems with unloading packages
@param	bUnloadDirtyPackages	Whether to unload packages that are dirty (that need to be saved)

@return	true if the set of loaded packages was changed
```

<a id="sym-1141238"></a>

## UPackageTools::FUnloadPackageParams::FUnloadPackageParams

Source/Editor/UnrealEd/Public/PackageTools.h, строка 103 · function

```
UPackageTools::FUnloadPackageParams::FUnloadPackageParams(const TArray<UPackage * > & PackagesToUnload)
```

AST · строки 103–103

```
103 Инициализирует — : Packages(PackagesToUnload)
103 Пустое тело функции.
```

<a id="sym-1141239"></a>

## UPackageTools::UnloadPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 123 · prototype

```
bool UPackageTools::UnloadPackages(FUnloadPackageParams & Params)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131622)

Комментарий исходника

```
Helper function that attemps to unload the specified top-level packages.

@param struct containg list of packages that should be unloaded and other behavior params.

@return true if the set of loaded packages was changed
```

<a id="sym-1141240"></a>

## UPackageTools::ReloadPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 132 · prototype

```
bool UPackageTools::ReloadPackages(const TArray<UPackage * > & PackagesToReload)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131623)

Комментарий исходника

```
Helper function that attempts to reload the specified top-level packages.

@param	PackagesToReload	The list of packages that should be reloaded

@return	true if the set of loaded packages was changed
```

<a id="sym-1141241"></a>

## UPackageTools::ReloadPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 144 · prototype

```
bool UPackageTools::ReloadPackages(const TArray<UPackage * > & PackagesToReload,FText & OutErrorMessage,const bool bInteractive=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131624)

Комментарий исходника

```
Helper function that attempts to reload the specified top-level packages.

@param	PackagesToReload	The list of packages that should be reloaded
@param	OutErrorMessage		An error message specifying any problems with reloading packages
@param	bInteractive		Whether the function is allowed to ask the user questions (such as whether to reload dirty packages)

@return	true if the set of loaded packages was changed
```

<a id="sym-1141242"></a>

## UPackageTools::ReloadPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 155 · prototype

```
bool UPackageTools::ReloadPackages(const TArray<UPackage * > & PackagesToReload,FText & OutErrorMessage,const EReloadPackagesInteractionMode InteractionMode=EReloadPackagesInteractionMode::Interactive)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131640)

Комментарий исходника

```
Helper function that attempts to reload the specified top-level packages.

@param	PackagesToReload	The list of packages that should be reloaded
@param	OutErrorMessage		An error message specifying any problems with reloading packages
@param	InteractionMode		Whether the function is allowed to ask the user questions (such as whether to reload dirty packages)

@return	true if the set of loaded packages was changed
```

<a id="sym-1141243"></a>

## UPackageTools::ExportPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 164 · prototype

```
void UPackageTools::ExportPackages(const TArray<UPackage * > & PackagesToExport,FString * ExportPath=NULL,bool bUseProvidedExportPath=false)
```

Комментарий исходника

```
Exports the given packages to files.

@param	PackagesToExport		The set of packages to export.
@param	ExportPath				receives the value of the path the user chose for exporting.
@param	bUseProvidedExportPath	If true and ExportPath is specified, use ExportPath as the user's export path w/o prompting for a directory, where applicable
```

<a id="sym-1141244"></a>

## UPackageTools::DoBulkExport

Source/Editor/UnrealEd/Public/PackageTools.h, строка 176 · prototype

```
FString UPackageTools::DoBulkExport(const TArray<UPackage * > & TopLevelPackages,FString LastExportPath,const TSet<UClass * > * FilteredClasses=NULL,bool bUseProvidedExportPath=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131643)

Комментарий исходника

```
Wrapper method for multiple objects at once.

@param	TopLevelPackages		the packages to be export
@param	LastExportPath			the path that the user last exported assets to
@param	FilteredClasses			if specified, set of classes that should be the only types exported if not exporting to single file
@param	bUseProvidedExportPath	If true, use LastExportPath as the user's export path w/o prompting for a directory, where applicable

@return	the path that the user chose for the export.
```

<a id="sym-1141245"></a>

## UPackageTools::CheckOutRootPackages

Source/Editor/UnrealEd/Public/PackageTools.h, строка 179 · prototype

```
void UPackageTools::CheckOutRootPackages(const TArray<UPackage * > & Packages)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131644)

Комментарий исходника

```
Helper function that attempts to check out the specified top-level packages.
```

<a id="sym-1141246"></a>

## UPackageTools::IsPackagePathExternal

Source/Editor/UnrealEd/Public/PackageTools.h, строка 188 · prototype

```
bool UPackageTools::IsPackagePathExternal(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131645)

Комментарий исходника

```
Checks if the passed in path is in an external directory. I.E Ones not found automatically in the content directory

@param	PackagePath	Path of the package to check, relative or absolute
@return	true if PackagePath points to an external location
```

<a id="sym-1141247"></a>

## UPackageTools::IsPackageExternal

Source/Editor/UnrealEd/Public/PackageTools.h, строка 196 · prototype

```
bool UPackageTools::IsPackageExternal(const UPackage & Package)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131646)

Комментарий исходника

```
Checks if the passed in package's filename is in an external directory. I.E Ones not found automatically in the content directory

@param	Package	The package to check
@return	true if the package points to an external filename
```

<a id="sym-1141248"></a>

## UPackageTools::SavePackagesForObjects

Source/Editor/UnrealEd/Public/PackageTools.h, строка 199 · prototype

```
bool UPackageTools::SavePackagesForObjects(const TArray<UObject * > & ObjectsToSave)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131647)

Комментарий исходника

```
Saves all the dirty packages for the specified objects
```

<a id="sym-1141249"></a>

## UPackageTools::IsSingleAssetPackage

Source/Editor/UnrealEd/Public/PackageTools.h, строка 207 · prototype

```
bool UPackageTools::IsSingleAssetPackage(const FString & Package)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131648)

Комментарий исходника

```
Checks if the package has only one asset which shares its name

@param Package The package to check
@return true if the package has only one asset which shares the name of the package
```

<a id="sym-1141250"></a>

## UPackageTools::SanitizePackageName

Source/Editor/UnrealEd/Public/PackageTools.h, строка 211 · prototype

```
FString UPackageTools::SanitizePackageName(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131649)

Комментарий исходника

```
Replaces all invalid package name characters with _
```

<a id="sym-1141251"></a>

## UPackageTools::PackageNameToFilename

Source/Editor/UnrealEd/Public/PackageTools.h, строка 222 · prototype

```
FString UPackageTools::PackageNameToFilename(const FString & PackageName,const FString & Extension=TEXT (""))
```

[Разбор связанной реализации](symbols-1132.md#sym-1131650)

Комментарий исходника

```
Converts a long package name to a file name.
This can be called on package paths as well, provide no extension in that case.
Will return an empty string if it fails.
@param PackageName Long Package Name
@param Extension Package extension.
@return Package filename, or empty if it failed.
```

<a id="sym-1141252"></a>

## UPackageTools::FilenameToPackageName

Source/Editor/UnrealEd/Public/PackageTools.h, строка 231 · prototype

```
FString UPackageTools::FilenameToPackageName(const FString & Filename)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131651)

Комментарий исходника

```
Tries to convert a given relative or absolute filename to a long package name or path starting with a root like /Game
This works on both package names and directories, and it does not validate that it actually exists on disk.
@param Filename Filename to convert.
@return Resulting long package name if the supplied filename properly maps to a long package root, empty string otherwise.
```

<a id="sym-1141253"></a>

## UPackageTools::FindOrCreatePackageForAssetType

Source/Editor/UnrealEd/Public/PackageTools.h, строка 240 · prototype

```
UPackage * UPackageTools::FindOrCreatePackageForAssetType(const FName LongPackageName,UClass * AssetClass)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131652)

Комментарий исходника

```
Find or create a package at the desired path
If a package already exist but was made for another type of asset,
this function will create another one with a modified unique name
@param LongPackageName The package path in unreal asset path
@param AssetClass The class of asset the package should be for.
```

<a id="sym-1141254"></a>

## UPackageTools::FlushAsyncCompilation

Source/Editor/UnrealEd/Public/PackageTools.h, строка 248 · prototype

```
void UPackageTools::FlushAsyncCompilation(TArrayView<UPackage * const> Packages)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131608)

Комментарий исходника

```
Utility function that gathers all async compilable objects from given packages
and flush them to make sure there is no remaining async work trying to load data
from said packages.
@param Packages List of packages from which to gather compilable assets to flush.
```

<a id="sym-1141255"></a>

## UPackageTools::RestoreStandaloneOnReachableObjects

Source/Editor/UnrealEd/Public/PackageTools.h, строка 251 · prototype

```
void UPackageTools::RestoreStandaloneOnReachableObjects()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131613)

<a id="sym-1141256"></a>

## UPackageTools::HandlePackageReloaded

Source/Editor/UnrealEd/Public/PackageTools.h, строка 253 · prototype

```
void UPackageTools::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131641)

<a id="sym-1141257"></a>

## FPkgInfoReporter::FPkgInfoReporter

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 48 · function

```
FPkgInfoReporter::FPkgInfoReporter()
```

AST · строки 48–50

```
49 Инициализирует — : FPkgInfoReporter(PKGINFO_None, (EPackageInfoDisplayFlags)PKGINFODISPLAY_None, nullptr)
50 Пустое тело функции.
```

<a id="sym-1141258"></a>

## FPkgInfoReporter::FPkgInfoReporter

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 51 · function

```
FPkgInfoReporter::FPkgInfoReporter(uint32 InInfoFlags,bool bInHideOffsets,FLinkerLoad * InLinker=NULL)
```

AST · строки 51–53

```
52 Инициализирует — : FPkgInfoReporter(InInfoFlags, bInHideOffsets ? PKGINFODISPLAY_HideOffsets : PKGINFODISPLAY_None, InLinker)
53 Пустое тело функции.
```

<a id="sym-1141259"></a>

## FPkgInfoReporter::FPkgInfoReporter

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 54 · function

```
FPkgInfoReporter::FPkgInfoReporter(uint32 InInfoFlags,EPackageInfoDisplayFlags InDisplayFlags,FLinkerLoad * InLinker=NULL)
```

AST · строки 54–56

```
55 Инициализирует — : InfoFlags(InInfoFlags), DisplayFlags(InDisplayFlags), Linker(InLinker), PackageCount(0)
56 Пустое тело функции.
```

<a id="sym-1141260"></a>

## FPkgInfoReporter::FPkgInfoReporter

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 57 · function

```
FPkgInfoReporter::FPkgInfoReporter(const FPkgInfoReporter & Other)
```

AST · строки 57–59

```
58 Инициализирует — : InfoFlags(Other.InfoFlags), DisplayFlags(Other.DisplayFlags), Linker(Other.Linker), PackageCount(Other.PackageCount)
59 Пустое тело функции.
```

<a id="sym-1141261"></a>

## FPkgInfoReporter::~FPkgInfoReporter

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 62 · prototype

```
FPkgInfoReporter::~FPkgInfoReporter()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1141262"></a>

## FPkgInfoReporter::GeneratePackageReport

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 69 · prototype

```
void FPkgInfoReporter::GeneratePackageReport(class FLinkerLoad * InLinker=nullptr,FOutputDevice & Out=* GWarn)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1141263"></a>

## FPkgInfoReporter::SetLinker

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 74 · function

```
void FPkgInfoReporter::SetLinker(class FLinkerLoad * NewLinker)
```

Выполняет присваивание Linker из NewLinker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в Linker значение NewLinker
```

<a id="sym-1141264"></a>

## FPkgInfoReporter::IsHideOffsets

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 100 · function

```
bool FPkgInfoReporter::IsHideOffsets() const
```

AST · строки 100–100

```
100 Возвращает (DisplayFlags & PKGINFODISPLAY_HideOffsets) != 0
```

<a id="sym-1141265"></a>

## FPkgInfoReporter::IsHideProcessUnstable

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 101 · function

```
bool FPkgInfoReporter::IsHideProcessUnstable() const
```

AST · строки 101–101

```
101 Возвращает (DisplayFlags & PKGINFODISPLAY_HideProcessUnstable) != 0
```

<a id="sym-1141266"></a>

## FPkgInfoReporter::IsHideSaveUnstable

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 102 · function

```
bool FPkgInfoReporter::IsHideSaveUnstable() const
```

AST · строки 102–102

```
102 Возвращает (DisplayFlags & PKGINFODISPLAY_HideSaveUnstable) != 0
```

<a id="sym-1141267"></a>

## FPkgInfoReporter_Log::GeneratePackageReport

Source/Editor/UnrealEd/Public/PackageUtilityWorkers.h, строка 114 · prototype

```
void FPkgInfoReporter_Log::GeneratePackageReport(class FLinkerLoad * InLinker=nullptr,FOutputDevice & Out=* GWarn)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118009)

Комментарий исходника

```
Writes information about the linker to the log.

@param	InLinker	if specified, changes this reporter's Linker before generating the report.
```

<a id="sym-1141268"></a>

## FPhysicalMaterialMaskImport::ImportMaskTexture

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 20 · prototype

```
void FPhysicalMaterialMaskImport::ImportMaskTexture(UPhysicalMaterialMask * PhysMatMask)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131705)

Комментарий исходника

```
Create physical material mask texture
```

<a id="sym-1141269"></a>

## FPhysicalMaterialMaskImport::ReimportMaskTexture

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 23 · prototype

```
EReimportResult::Type FPhysicalMaterialMaskImport::ReimportMaskTexture(UPhysicalMaterialMask * PhysMatMask)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131706)

Комментарий исходника

```
Reimport physical material mask texture
```

<a id="sym-1141270"></a>

## FPhysicalMaterialMaskImport::ReimportMaskTextureWithNewFile

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 26 · prototype

```
EReimportResult::Type FPhysicalMaterialMaskImport::ReimportMaskTextureWithNewFile(UPhysicalMaterialMask * PhysMatMask)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131707)

Комментарий исходника

```
Reimport physical material mask texture with new file
```

<a id="sym-1141271"></a>

## FPhysicalMaterialMaskImport::OpenMaskFileDialog

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 30 · prototype

```
FString FPhysicalMaterialMaskImport::OpenMaskFileDialog()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131708)

Комментарий исходника

```
Opens file dialog for texture selection
```

<a id="sym-1141272"></a>

## FPhysicalMaterialMaskImport::ImportMaskTextureFile

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 33 · prototype

```
UTexture * FPhysicalMaterialMaskImport::ImportMaskTextureFile(UPhysicalMaterialMask * PhysMatMask,const FString & TextureFilename)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131709)

Комментарий исходника

```
Imports physical material mask texture
```

<a id="sym-1141273"></a>

## FPhysicalMaterialMaskImport::GetSupportedTextureFileTypes

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 36 · prototype

```
void FPhysicalMaterialMaskImport::GetSupportedTextureFileTypes(TArray<FString> & OutFileFormats)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131710)

Комментарий исходника

```
Returns file formats supported for mask texture.
```

<a id="sym-1141274"></a>

## FPhysicalMaterialMaskImport::GetSupportedTextureSourceFormats

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 39 · prototype

```
void FPhysicalMaterialMaskImport::GetSupportedTextureSourceFormats(TArray<ETextureSourceFormat> & OutSourceFormats)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131711)

Комментарий исходника

```
Returns texture source formats supported for mask texture.
```

<a id="sym-1141275"></a>

## FPhysicalMaterialMaskImport::GetFileTypeFilterString

Source/Editor/UnrealEd/Public/PhysicalMaterialMaskImport.h, строка 42 · prototype

```
void FPhysicalMaterialMaskImport::GetFileTypeFilterString(FString & OutFileTypeFilter)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131712)

Комментарий исходника

```
Helper to get dialog file type filter string
```

<a id="sym-1141276"></a>

## UPhysicsAssetGenerationSettings::UPhysicsAssetGenerationSettings

Source/Editor/UnrealEd/Public/PhysicsAssetGenerationSettings.h, строка 15 · function

```
UPhysicsAssetGenerationSettings::UPhysicsAssetGenerationSettings()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1141277"></a>

## FPhysicsManipulationEdModeFactory::OnSelectionChanged

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 16 · prototype

```
void FPhysicsManipulationEdModeFactory::OnSelectionChanged(FEditorModeTools & Tools,UObject * ItemUndergoingChange) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131714)

Комментарий исходника

```
Called when the selection changes in the editor
```

<a id="sym-1141278"></a>

## FPhysicsManipulationEdModeFactory::GetModeInfo

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 19 · prototype

```
FEditorModeInfo FPhysicsManipulationEdModeFactory::GetModeInfo() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131715)

Комментарий исходника

```
Gets the information pertaining to the mode type that this factory creates
```

<a id="sym-1141279"></a>

## FPhysicsManipulationEdModeFactory::CreateMode

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 22 · prototype

```
TSharedRef<FEdMode> FPhysicsManipulationEdModeFactory::CreateMode() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131716)

Комментарий исходника

```
Create a new instance of our mode
```

<a id="sym-1141280"></a>

## FPhysicsManipulationEdMode::FPhysicsManipulationEdMode

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 31 · prototype

```
FPhysicsManipulationEdMode::FPhysicsManipulationEdMode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131717)

<a id="sym-1141281"></a>

## FPhysicsManipulationEdMode::~FPhysicsManipulationEdMode

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 32 · prototype

```
FPhysicsManipulationEdMode::~FPhysicsManipulationEdMode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131718)

<a id="sym-1141282"></a>

## FPhysicsManipulationEdMode::AddReferencedObjects

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 34 · prototype

```
void FPhysicsManipulationEdMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131724)

<a id="sym-1141283"></a>

## FPhysicsManipulationEdMode::GetReferencerName

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 35 · function

```
FString FPhysicsManipulationEdMode::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPhysicsManipulationEdMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("FPhysicsManipulationEdMode")
```

<a id="sym-1141284"></a>

## FPhysicsManipulationEdMode::Enter

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 40 · prototype

```
void FPhysicsManipulationEdMode::Enter()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131719)

<a id="sym-1141285"></a>

## FPhysicsManipulationEdMode::Exit

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 41 · prototype

```
void FPhysicsManipulationEdMode::Exit()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131720)

<a id="sym-1141286"></a>

## FPhysicsManipulationEdMode::InputDelta

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 43 · prototype

```
bool FPhysicsManipulationEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131721)

<a id="sym-1141287"></a>

## FPhysicsManipulationEdMode::StartTracking

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 44 · prototype

```
bool FPhysicsManipulationEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131722)

<a id="sym-1141288"></a>

## FPhysicsManipulationEdMode::EndTracking

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 45 · prototype

```
bool FPhysicsManipulationEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131723)

<a id="sym-1141289"></a>

## FPhysicsManipulationEdMode::ShouldDrawWidget

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 47 · function

```
bool FPhysicsManipulationEdMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1141290"></a>

## FPhysicsManipulationEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Public/PhysicsManipulationMode.h, строка 48 · function

```
bool FPhysicsManipulationEdMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1141291"></a>

## FSlatePlayInEditorInfo::FSlatePlayInEditorInfo

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 28 · function

```
FSlatePlayInEditorInfo::FSlatePlayInEditorInfo()
```

AST · строки 28–30

```
29 Инициализирует — : SlatePlayInEditorWindow(NULL), DestinationSlateViewport(NULL)
30 Пустое тело функции.
```

<a id="sym-1141292"></a>

## FPieLoginStruct::FPieLoginStruct

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 75 · function

```
FPieLoginStruct::FPieLoginStruct(const FPieLoginStruct & InOther)
```

AST · строки 75–83

```
77 Записывает в WorldContextHandle значение InOther.WorldContextHandle
78 Записывает в NextX значение InOther.NextX
79 Записывает в NextY значение InOther.NextY
80 Записывает в PIEStartTime значение InOther.PIEStartTime
81 Записывает в GameInstancePIEParameters значение InOther.GameInstancePIEParameters
82 Записывает в PIEInstanceIndex значение InOther.PIEInstanceIndex
```

<a id="sym-1141293"></a>

## FPieLoginStruct::FPieLoginStruct

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 85 · function

```
FPieLoginStruct::FPieLoginStruct()
```

AST · строки 85–92

```
86 Инициализирует — : WorldContextHandle(NAME_None) , NextX(0) , NextY(0) , PIEStartTime(0) , PIEInstanceIndex(-1)
91 Пустое тело функции.
```

<a id="sym-1141294"></a>

## FRequestPlaySessionParams::FRequestPlaySessionParams

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 130 · function

```
FRequestPlaySessionParams::FRequestPlaySessionParams()
```

AST · строки 130–136

```
131 Инициализирует — : SessionDestination(EPlaySessionDestinationType::InProcess) , WorldType(EPlaySessionWorldType::PlayInEditor) , EditorPlaySettings(nullptr) , bAllowOnlineSubsystem(true)
135 Пустое тело функции.
```

<a id="sym-1141295"></a>

## FRequestPlaySessionParams::HasPlayWorldPlacement

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 199 · function

```
bool FRequestPlaySessionParams::HasPlayWorldPlacement() const
```

AST · строки 199–202

```
201 Возвращает WorldType != EPlaySessionWorldType::SimulateInEditor && StartLocation.IsSet()
```

<a id="sym-1141296"></a>

## FPlayInEditorSessionInfo::FPlayInEditorSessionInfo

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 213 · function

```
FPlayInEditorSessionInfo::FPlayInEditorSessionInfo()
```

AST · строки 213–226

```
214 Инициализирует — : PlayRequestStartTime(0.0) , PlayRequestStartTime_StudioAnalytics(0.0) , PIEInstanceCount(0) , NumViewportInstancesCreated(0) , NumClientInstancesCreated(0) , NumOutstandingPIELogins(0) , bStartedInSpectatorMode(false) , bUsingOnlinePlatform(false) , bAnyBlueprintErrors(false) , bServerWasLaunched(false) , bLateJoinRequested(false)
225 Пустое тело функции.
```

<a id="sym-1141297"></a>

## FPlayInEditorSessionInfo::FWindowSizeAndPos::FWindowSizeAndPos

Source/Editor/UnrealEd/Public/PlayInEditorDataTypes.h, строка 236 · function

```
FPlayInEditorSessionInfo::FWindowSizeAndPos::FWindowSizeAndPos()
```

AST · строки 236–238

```
237 Инициализирует — : Size(0,0) , Position(0,0)
238 Пустое тело функции.
```

<a id="sym-1141298"></a>

## PropertyInfoViewStyle::GetIndentBackgroundColor

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 45 · prototype

```
FSlateColor PropertyInfoViewStyle::GetIndentBackgroundColor(int32 IndentLevel,bool IsHovered)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131919)

Комментарий исходника

```
Used to indent within stylized details tree to achieve a layered effect
see KismetDebugViewStyle::SIndent for usage
@param IndentLevel depth of the tree
@param IsHovered will give a lighter color if this line in the tree is hovered
@return the color to set the indent to
```

<a id="sym-1141299"></a>

## PropertyInfoViewStyle::GetRowBackgroundColor

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 53 · prototype

```
FSlateColor PropertyInfoViewStyle::GetRowBackgroundColor(ITableRow * Row)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131920)

Комментарий исходника

```
calls KismetDebugViewStyle::GetIndentBackgroundColor using the indent level
and hover state of the provided table row
@param Row a table row - likely nested within a tree
@return the color to set the background of the row to
```

<a id="sym-1141300"></a>

## PropertyInfoViewStyle::SIndent::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 68 · function

```
PropertyInfoViewStyle::SIndent::SLATE_BEGIN_ARGS(SIndent)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1141301"></a>

## PropertyInfoViewStyle::SIndent::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 69 · prototype

```
PropertyInfoViewStyle::SIndent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1141302"></a>

## PropertyInfoViewStyle::SIndent::OnPaint

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 74 · prototype

```
int32 PropertyInfoViewStyle::SIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131921)

<a id="sym-1141303"></a>

## PropertyInfoViewStyle::SIndent::GetIndentWidth

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 79 · prototype

```
FOptionalSize PropertyInfoViewStyle::SIndent::GetIndentWidth() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131923)

<a id="sym-1141304"></a>

## PropertyInfoViewStyle::SIndent::GetRowBackgroundColor

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 81 · prototype

```
FSlateColor PropertyInfoViewStyle::SIndent::GetRowBackgroundColor(int32 IndentLevel) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131924)

<a id="sym-1141305"></a>

## PropertyInfoViewStyle::SExpanderArrow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 99 · function

```
PropertyInfoViewStyle::SExpanderArrow::SLATE_BEGIN_ARGS(SExpanderArrow)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1141306"></a>

## PropertyInfoViewStyle::SExpanderArrow::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 100 · prototype

```
PropertyInfoViewStyle::SExpanderArrow::SLATE_ATTRIBUTE(bool,HasChildren)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1141307"></a>

## PropertyInfoViewStyle::SExpanderArrow::GetExpanderVisibility

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 106 · prototype

```
EVisibility PropertyInfoViewStyle::SExpanderArrow::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131926)

<a id="sym-1141308"></a>

## PropertyInfoViewStyle::SExpanderArrow::GetExpanderImage

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 108 · prototype

```
const FSlateBrush * PropertyInfoViewStyle::SExpanderArrow::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131927)

<a id="sym-1141309"></a>

## PropertyInfoViewStyle::SExpanderArrow::OnExpanderClicked

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 110 · prototype

```
FReply PropertyInfoViewStyle::SExpanderArrow::OnExpanderClicked() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131928)

<a id="sym-1141310"></a>

## PropertyInfoViewStyle::STextHighlightOverlay::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 130 · function

```
PropertyInfoViewStyle::STextHighlightOverlay::SLATE_BEGIN_ARGS(STextHighlightOverlay)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1141311"></a>

## PropertyInfoViewStyle::STextHighlightOverlay::SLATE_DEFAULT_SLOT

Source/Editor/UnrealEd/Public/PropertyInfoViewStyle.h, строка 131 · prototype

```
PropertyInfoViewStyle::STextHighlightOverlay::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1141312"></a>

## FReferencedAssets::FReferencedAssets

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 29 · function

```
FReferencedAssets::FReferencedAssets()
```

AST · строки 29–31

```
29 Инициализирует — : Referencer(NULL)
31 Пустое тело функции.
```

<a id="sym-1141313"></a>

## FReferencedAssets::FReferencedAssets

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 36 · function

```
FReferencedAssets::FReferencedAssets(UObject * InReferencer)
```

AST · строки 36–39

```
36 Инициализирует — : Referencer(InReferencer)
38 Пустое тело функции.
```

<a id="sym-1141314"></a>

## operator <<

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 42 · function

```
FArchive & operator <<(FArchive & Ar,FReferencedAssets & Asset)
```

Границы Ctags · строки 42–45

```
44 Возвращает Ar << Asset.Referencer << Asset.AssetList
```

<a id="sym-1141315"></a>

## FFindAssetsArchive::HandleReferencedObject

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 103 · prototype

```
void FFindAssetsArchive::HandleReferencedObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131956)

Комментарий исходника

```
Manually serializes the class and archetype for the specified object so that assets which are referenced
through the object's class/archetype can be differentiated.
```

<a id="sym-1141316"></a>

## FFindAssetsArchive::GetAssetList

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 108 · prototype

```
TSet<TObjectPtr<UObject>> * FFindAssetsArchive::GetAssetList(UObject * Referencer)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131957)

Комментарий исходника

```
Retrieves the referenced assets list for the specified object.
```

<a id="sym-1141317"></a>

## FFindAssetsArchive::FFindAssetsArchive

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 114 · prototype

```
FFindAssetsArchive::FFindAssetsArchive(UObject * InSearch,TSet<UObject * > & OutAssetList,ObjectReferenceGraph * ReferenceGraph=NULL,int32 MaxRecursion=0,bool bIncludeClasses=true,bool bIncludeDefaults=false,bool bReverseReferenceGraph=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131954)

Комментарий исходника

```
Functor that starts the serialization process
```

<a id="sym-1141318"></a>

## FFindAssetsArchive::operator <<

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 129 · prototype

```
FArchive & FFindAssetsArchive::operator <<(class UObject * & Obj)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131955)

Комментарий исходника

```
Adds the object refence to the asset list if it supports thumbnails.
Recursively searches through its references for more assets

@param Obj the object to inspect
```

<a id="sym-1141319"></a>

## FFindReferencedAssets::FFindReferencedAssets

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 137 · prototype

```
FFindReferencedAssets::FFindReferencedAssets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1141320"></a>

## FFindReferencedAssets::~FFindReferencedAssets

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 138 · prototype

```
FFindReferencedAssets::~FFindReferencedAssets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1141321"></a>

## FFindReferencedAssets::AddReferencedObjects

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 141 · prototype

```
void FFindReferencedAssets::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131951)

Комментарий исходника

```
=== FGCObject interface ===
```

<a id="sym-1141322"></a>

## FFindReferencedAssets::GetReferencerName

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 142 · function

```
FString FFindReferencedAssets::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FFindReferencedAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает TEXT("FFindReferencedAssets")
```

<a id="sym-1141323"></a>

## FFindReferencedAssets::ShouldSearchForAssets

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 157 · prototype

```
bool FFindReferencedAssets::ShouldSearchForAssets(const UObject * Object,const TArray<UClass * > & ClassesToIgnore,const TArray<UPackage * > & PackagesToIgnore,bool bIncludeDefaults=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131952)

Комментарий исходника

```
Checks an object to see if it should be included for asset searching

@param Object the object in question
@param ClassesToIgnore the list of classes to skip
@param PackagesToIgnore the list of packages to skip
@param bIncludeDefaults specify true to include content referenced through defaults

@return true if it should be searched, false otherwise
```

<a id="sym-1141324"></a>

## FFindReferencedAssets::BuildAssetList

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 169 · prototype

```
void FFindReferencedAssets::BuildAssetList(UObject * Object,const TArray<UClass * > & IgnoreClasses,const TArray<UPackage * > & IgnorePackages,TSet<UObject * > & ReferencedAssets,bool bIncludeDefaultRefs=false,bool bOnlyDirectReferences=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131953)

Комментарий исходника

```
Returns a list of assets referenced by the specified UObject.
@param Object the object used to build the references
@param IgnoreClasses the list of classes to skip
@param IgnorePackages the list of packages to skip
@param bIncludeDefaultRefs specify true to include content referenced through defaults
@param bOnlyDirectReferences specify true to only include direct references

@return list of assets referenced by the specified UObject.
```

<a id="sym-1141325"></a>

## FFindReferencedAssets::OnEditorMapChange

Source/Editor/UnrealEd/Public/ReferencedAssetsUtils.h, строка 175 · prototype

```
void FFindReferencedAssets::OnEditorMapChange(uint32 Flag)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131950)

Комментарий исходника

```
Listens for MapChange events.  Clears all references to actors in the current level.
```

<a id="sym-1141326"></a>

## SActorEditorContext::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 10 · function

```
SActorEditorContext::SLATE_BEGIN_ARGS(SActorEditorContext)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1141327"></a>

## SActorEditorContext::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 11 · prototype

```
SActorEditorContext::SLATE_ARGUMENT(UWorld *,World)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141328"></a>

## SActorEditorContext::~SActorEditorContext

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 15 · prototype

```
SActorEditorContext::~SActorEditorContext()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131959)

<a id="sym-1141329"></a>

## SActorEditorContext::Tick

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 16 · prototype

```
void SActorEditorContext::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131961)

<a id="sym-1141330"></a>

## SActorEditorContext::IsVisible

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 18 · prototype

```
bool SActorEditorContext::IsVisible(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131969)

<a id="sym-1141331"></a>

## SActorEditorContext::OnEditorMapChange

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 21 · function

```
void SActorEditorContext::OnEditorMapChange(uint32 MapChangeFlags=0)
```

Передаёт управление Rebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Rebuild()
```

<a id="sym-1141332"></a>

## SActorEditorContext::OnActorEditorContextSubsystemChanged

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 22 · prototype

```
void SActorEditorContext::OnActorEditorContextSubsystemChanged()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131960)

<a id="sym-1141333"></a>

## SActorEditorContext::Rebuild

Source/Editor/UnrealEd/Public/SActorEditorContext.h, строка 23 · prototype

```
void SActorEditorContext::Rebuild()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131962)

<a id="sym-1141334"></a>

## SAssetEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 18 · function

```
SAssetEditorViewport::SLATE_BEGIN_ARGS(SAssetEditorViewport)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1141335"></a>

## SAssetEditorViewport::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 22 · prototype

```
SAssetEditorViewport::SLATE_ATTRIBUTE(FVector2D,ViewportSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1141336"></a>

## SAssetEditorViewport::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 23 · prototype

```
SAssetEditorViewport::SLATE_ARGUMENT(TSharedPtr<FEditorViewportClient>,EditorViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141337"></a>

## SAssetEditorViewport::OnSetViewportConfiguration

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 27 · prototype

```
void SAssetEditorViewport::OnSetViewportConfiguration(FName ConfigurationName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131972)

<a id="sym-1141338"></a>

## SAssetEditorViewport::IsViewportConfigurationSet

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 28 · prototype

```
bool SAssetEditorViewport::IsViewportConfigurationSet(FName ConfigurationName) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131973)

<a id="sym-1141339"></a>

## SAssetEditorViewport::GenerateLayoutMenu

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 30 · prototype

```
void SAssetEditorViewport::GenerateLayoutMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131974)

<a id="sym-1141340"></a>

## SAssetEditorViewport::BindCommands

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 33 · prototype

```
void SAssetEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131970)

<a id="sym-1141341"></a>

## SAssetEditorViewport::MakeEditorViewportClient

Source/Editor/UnrealEd/Public/SAssetEditorViewport.h, строка 35 · prototype

```
TSharedRef<FEditorViewportClient> SAssetEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131975)

<a id="sym-1141342"></a>

## SCSVImportOptions::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 55 · function

```
SCSVImportOptions::SLATE_BEGIN_ARGS(SCSVImportOptions)
```

AST · строки 55–60

```
56 Инициализирует — : _WidgetWindow() , _FullPath() , _TempImportDataTable() , _bReimportingCurveTable()
60 Пустое тело функции.
```

<a id="sym-1141343"></a>

## SCSVImportOptions::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 62 · function

```
SCSVImportOptions::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

Границы Ctags · строки 62–73

```
73 Пустое тело функции.
```

<a id="sym-1141344"></a>

## SCSVImportOptions::Construct

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 75 · prototype

```
void SCSVImportOptions::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132004)

<a id="sym-1141345"></a>

## SCSVImportOptions::ShouldImport

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 78 · prototype

```
bool SCSVImportOptions::ShouldImport()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132006)

Комментарий исходника

```
If we should import
```

<a id="sym-1141346"></a>

## SCSVImportOptions::ShouldImportAll

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 81 · prototype

```
bool SCSVImportOptions::ShouldImportAll()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132007)

Комментарий исходника

```
If the current settings should be applied to all items being imported
```

<a id="sym-1141347"></a>

## SCSVImportOptions::GetSelectedRowStruct

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 84 · prototype

```
UScriptStruct * SCSVImportOptions::GetSelectedRowStruct()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132008)

Комментарий исходника

```
Get the row struct we selected
```

<a id="sym-1141348"></a>

## SCSVImportOptions::GetSelectedImportType

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 87 · prototype

```
ECSVImportType SCSVImportOptions::GetSelectedImportType()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132009)

Комментарий исходника

```
Get the import type we selected
```

<a id="sym-1141349"></a>

## SCSVImportOptions::GetSelectedCurveIterpMode

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 90 · prototype

```
ERichCurveInterpMode SCSVImportOptions::GetSelectedCurveIterpMode()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132010)

Комментарий исходника

```
Get the interpolation mode we selected
```

<a id="sym-1141350"></a>

## SCSVImportOptions::GetTableRowOptionVis

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 93 · prototype

```
EVisibility SCSVImportOptions::GetTableRowOptionVis() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132011)

Комментарий исходника

```
Whether to show table row options
```

<a id="sym-1141351"></a>

## SCSVImportOptions::GetCurveTypeVis

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 96 · prototype

```
EVisibility SCSVImportOptions::GetCurveTypeVis() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132012)

Комментарий исходника

```
Whether to show curve type options
```

<a id="sym-1141352"></a>

## SCSVImportOptions::GetDetailsPanelVis

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 99 · prototype

```
EVisibility SCSVImportOptions::GetDetailsPanelVis() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132013)

Комментарий исходника

```
Whether to show details panel
```

<a id="sym-1141353"></a>

## SCSVImportOptions::GetImportTypeText

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 101 · prototype

```
FString SCSVImportOptions::GetImportTypeText(TSharedPtr<ECSVImportType> Type) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132014)

<a id="sym-1141354"></a>

## SCSVImportOptions::MakeImportTypeItemWidget

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 104 · prototype

```
TSharedRef<SWidget> SCSVImportOptions::MakeImportTypeItemWidget(TSharedPtr<ECSVImportType> Type)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132015)

Комментарий исходника

```
Called to create a widget for each struct
```

<a id="sym-1141355"></a>

## SCSVImportOptions::OnImportTypeSelected

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 107 · prototype

```
void SCSVImportOptions::OnImportTypeSelected(TSharedPtr<ECSVImportType> Selection,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132016)

Комментарий исходника

```
Called when import type changes
```

<a id="sym-1141356"></a>

## SCSVImportOptions::OnStructSelected

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 110 · prototype

```
void SCSVImportOptions::OnStructSelected(UScriptStruct * NewStruct)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132017)

Комментарий исходника

```
Called when datatable row is selected
```

<a id="sym-1141357"></a>

## SCSVImportOptions::GetCurveTypeText

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 112 · prototype

```
FString SCSVImportOptions::GetCurveTypeText(CurveInterpModePtr InterpMode) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132018)

<a id="sym-1141358"></a>

## SCSVImportOptions::MakeCurveTypeWidget

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 115 · prototype

```
TSharedRef<SWidget> SCSVImportOptions::MakeCurveTypeWidget(CurveInterpModePtr InterpMode)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132019)

Комментарий исходника

```
Called to create a widget for each curve interpolation enum
```

<a id="sym-1141359"></a>

## SCSVImportOptions::OnImport

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 118 · prototype

```
FReply SCSVImportOptions::OnImport()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132020)

Комментарий исходника

```
Called when 'Apply' button is pressed
```

<a id="sym-1141360"></a>

## SCSVImportOptions::CanImport

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 121 · prototype

```
bool SCSVImportOptions::CanImport() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132021)

Комментарий исходника

```
Do we have all of the data we need to import this asset?
```

<a id="sym-1141361"></a>

## SCSVImportOptions::OnCancel

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 124 · prototype

```
FReply SCSVImportOptions::OnCancel()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132022)

Комментарий исходника

```
Called when 'Cancel' button is pressed
```

<a id="sym-1141362"></a>

## SCSVImportOptions::GetSelectedItemText

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 126 · prototype

```
FText SCSVImportOptions::GetSelectedItemText() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132023)

<a id="sym-1141363"></a>

## SCSVImportOptions::GetSelectedCurveTypeText

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 128 · prototype

```
FText SCSVImportOptions::GetSelectedCurveTypeText() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132024)

<a id="sym-1141364"></a>

## SCSVImportOptions::HandleImport

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 131 · prototype

```
FReply SCSVImportOptions::HandleImport()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132025)

<a id="sym-1141365"></a>

## SCSVImportOptions::OnImportAll

Source/Editor/UnrealEd/Public/SCSVImportOptions.h, строка 132 · prototype

```
FReply SCSVImportOptions::OnImportAll()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132026)

<a id="sym-1141366"></a>

## FGradientStopMark::FGradientStopMark

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 25 · prototype

```
FGradientStopMark::FGradientStopMark()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132047)

<a id="sym-1141367"></a>

## FGradientStopMark::FGradientStopMark

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 26 · prototype

```
FGradientStopMark::FGradientStopMark(float InTime,FKeyHandle InRedKeyHandle,FKeyHandle InGreenKeyHandle,FKeyHandle InBlueKeyHandle,FKeyHandle InAlphaKeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1133.md#sym-1132048)

<a id="sym-1141368"></a>

## FGradientStopMark::operator ==

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 29 · prototype

```
bool FGradientStopMark::operator ==(const FGradientStopMark & Other) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132049)

<a id="sym-1141369"></a>

## FGradientStopMark::IsValid

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 30 · prototype

```
bool FGradientStopMark::IsValid(FCurveOwnerInterface & CurveOwner)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132050)

<a id="sym-1141370"></a>

## FGradientStopMark::IsValidAlphaMark

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 31 · prototype

```
bool FGradientStopMark::IsValidAlphaMark(const TArray<FRichCurveEditInfo> & Curves) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132051)

<a id="sym-1141371"></a>

## FGradientStopMark::IsValidColorMark

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 32 · prototype

```
bool FGradientStopMark::IsValidColorMark(const TArray<FRichCurveEditInfo> & Curves) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132052)

<a id="sym-1141372"></a>

## FGradientStopMark::GetColor

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 33 · prototype

```
FLinearColor FGradientStopMark::GetColor(FCurveOwnerInterface & CurveOwner) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132053)

<a id="sym-1141373"></a>

## FGradientStopMark::GetTime

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 34 · prototype

```
float FGradientStopMark::GetTime(FCurveOwnerInterface & CurveOwner) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132054)

<a id="sym-1141374"></a>

## FGradientStopMark::SetColor

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 35 · prototype

```
void FGradientStopMark::SetColor(const FLinearColor & InColor,FCurveOwnerInterface & CurveOwner)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132055)

<a id="sym-1141375"></a>

## FGradientStopMark::SetTime

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 36 · prototype

```
void FGradientStopMark::SetTime(float NewTime,FCurveOwnerInterface & CurveOwner)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132056)

<a id="sym-1141376"></a>

## SColorGradientEditor::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 50 · function

```
SColorGradientEditor::SLATE_BEGIN_ARGS(SColorGradientEditor)
```

AST · строки 50–57

```
51 Инициализирует — : _ViewMinInput(0.0f) , _ViewMaxInput(0.0f) , _IsEditingEnabled( true ) , _ClampStopsToViewRange( false ) , _WithAlphaChannel( true ) , _DrawColorAndAlphaSeparate( true )
57 Пустое тело функции.
```

<a id="sym-1141377"></a>

## SColorGradientEditor::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 58 · prototype

```
SColorGradientEditor::SLATE_ATTRIBUTE(float,ViewMinInput)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1141378"></a>

## SColorGradientEditor::~SColorGradientEditor

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 69 · prototype

```
SColorGradientEditor::~SColorGradientEditor()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1141379"></a>

## SColorGradientEditor::Construct

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 71 · prototype

```
void SColorGradientEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132059)

<a id="sym-1141380"></a>

## SColorGradientEditor::SupportsKeyboardFocus

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 74 · function

```
bool SColorGradientEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1141381"></a>

## SColorGradientEditor::OnPaint

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 75 · prototype

```
int32 SColorGradientEditor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132060)

<a id="sym-1141382"></a>

## SColorGradientEditor::OnMouseButtonDown

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 76 · prototype

```
FReply SColorGradientEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132061)

<a id="sym-1141383"></a>

## SColorGradientEditor::OnMouseButtonDoubleClick

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 77 · prototype

```
FReply SColorGradientEditor::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132062)

<a id="sym-1141384"></a>

## SColorGradientEditor::OnMouseMove

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 78 · prototype

```
FReply SColorGradientEditor::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132063)

<a id="sym-1141385"></a>

## SColorGradientEditor::OnMouseButtonUp

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 79 · prototype

```
FReply SColorGradientEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132065)

<a id="sym-1141386"></a>

## SColorGradientEditor::OnKeyDown

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 80 · prototype

```
FReply SColorGradientEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132067)

<a id="sym-1141387"></a>

## SColorGradientEditor::OnMouseLeave

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 81 · prototype

```
void SColorGradientEditor::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132068)

<a id="sym-1141388"></a>

## SColorGradientEditor::ComputeDesiredSize

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 82 · prototype

```
FVector2D SColorGradientEditor::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132069)

<a id="sym-1141389"></a>

## SColorGradientEditor::OnMouseCaptureLost

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 83 · prototype

```
void SColorGradientEditor::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132066)

<a id="sym-1141390"></a>

## SColorGradientEditor::SetCurveOwner

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 90 · prototype

```
void SColorGradientEditor::SetCurveOwner(FCurveOwnerInterface * InCurveOwner)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132070)

Комментарий исходника

```
Sets the curve that is being edited by this editor

@param InCurveOwner Interface to the curves to edit
```

<a id="sym-1141391"></a>

## SColorGradientEditor::OpenGradientOptionsMenu

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 98 · prototype

```
void SColorGradientEditor::OpenGradientOptionsMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132071)

Комментарий исходника

```
Opens a context menu with options for how we display the gradient

@param MouseEvent	The mouse event that raised this handler (containing the location and widget path of the click)
```

<a id="sym-1141392"></a>

## SColorGradientEditor::OpenGradientStopContextMenu

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 105 · prototype

```
void SColorGradientEditor::OpenGradientStopContextMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132074)

Комментарий исходника

```
Opens a context menu with options for the selected gradient stop

@param MouseEvent	The mouse event that raised this handler (containing the location and widget path of the click)
```

<a id="sym-1141393"></a>

## SColorGradientEditor::OpenGradientStopColorPicker

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 110 · prototype

```
void SColorGradientEditor::OpenGradientStopColorPicker()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132075)

Комментарий исходника

```
Opens a color picker to change the color of the selected stop
```

<a id="sym-1141394"></a>

## SColorGradientEditor::OnSelectedStopColorChanged

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 117 · prototype

```
void SColorGradientEditor::OnSelectedStopColorChanged(FLinearColor InNewColor)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132076)

Комментарий исходника

```
Called when the selected stop color changes from the color picker

@param InNewColor	The new color
```

<a id="sym-1141395"></a>

## SColorGradientEditor::OnCancelSelectedStopColorChange

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 124 · prototype

```
void SColorGradientEditor::OnCancelSelectedStopColorChange(FLinearColor PreviousColor)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132077)

Комментарий исходника

```
Called when canceling out of the color picker

@param PreviousColor	The color before anything was changed
```

<a id="sym-1141396"></a>

## SColorGradientEditor::OnBeginChangeAlphaValue

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 129 · prototype

```
void SColorGradientEditor::OnBeginChangeAlphaValue()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132078)

Комментарий исходника

```
Called right before a user begins using the slider to change the alpha value of a stop
```

<a id="sym-1141397"></a>

## SColorGradientEditor::OnEndChangeAlphaValue

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 134 · prototype

```
void SColorGradientEditor::OnEndChangeAlphaValue(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132079)

Комментарий исходника

```
Called right after a user ends using the slider to change the alpha value of a stop
```

<a id="sym-1141398"></a>

## SColorGradientEditor::OnAlphaValueChanged

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 139 · prototype

```
void SColorGradientEditor::OnAlphaValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132080)

Комментарий исходника

```
Called when the alpha value of a stop changes
```

<a id="sym-1141399"></a>

## SColorGradientEditor::OnAlphaValueCommitted

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 144 · prototype

```
void SColorGradientEditor::OnAlphaValueCommitted(float NewValue,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132081)

Комментарий исходника

```
Called when the alpha value of a stop changes by typing into the sliders text box
```

<a id="sym-1141400"></a>

## SColorGradientEditor::OnRemoveSelectedGradientStop

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 149 · prototype

```
void SColorGradientEditor::OnRemoveSelectedGradientStop()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132082)

Комментарий исходника

```
Called to remove the selected gradient stop
```

<a id="sym-1141401"></a>

## SColorGradientEditor::OnTimeValueCommited

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 154 · prototype

```
void SColorGradientEditor::OnTimeValueCommited(float NewValue,ETextCommit::Type Type)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132083)

Комментарий исходника

```
Called when the gradient stop time is changed by typing into the text box
```

<a id="sym-1141402"></a>

## SColorGradientEditor::DrawGradientStopMark

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 169 · prototype

```
void SColorGradientEditor::DrawGradientStopMark(const FGradientStopMark & Mark,const FGeometry & Geometry,float XPos,const FLinearColor & Color,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & InClippingRect,ESlateDrawEffect DrawEffects,bool bColor,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132084)

Комментарий исходника

```
Draws a single gradient stop

@param Mark				The stop mark to draw
@param Geometry			The geometry of the area to draw in
@param XPos				The local X location where the stop should be placed at
@param Color				The color of the stop
@param DrawElements		List of draw elements to add to
@param LayerId			The layer to start drawing on
@param InClippingRect	The clipping rect 
@param DrawEffects		Any draw effects to apply
@param bColor			If true RGB of the Color param will be used, otherwise the A value will be used
```

<a id="sym-1141403"></a>

## SColorGradientEditor::GetGradientStopAtPoint

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 178 · prototype

```
FGradientStopMark SColorGradientEditor::GetGradientStopAtPoint(const FVector2D & MousePos,const FGeometry & MyGeometry)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132085)

Комментарий исходника

```
Gets the gradient stop (if any) of at the current mouse position

@param MousePos		The screen space mouse position to check
@param MyGeometry	The geometry that was clicked in
@return				The stop mark at MousePos or invalid if none was found
```

<a id="sym-1141404"></a>

## SColorGradientEditor::GetGradientStopMarks

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 183 · prototype

```
void SColorGradientEditor::GetGradientStopMarks(TArray<FGradientStopMark> & OutColorMarks,TArray<FGradientStopMark> & OutAlphaMarks) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132087)

Комментарий исходника

```
Get all gradient stop marks on the curve
```

<a id="sym-1141405"></a>

## SColorGradientEditor::DeleteStop

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 190 · prototype

```
void SColorGradientEditor::DeleteStop(const FGradientStopMark & InMark)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132088)

Комментарий исходника

```
Removes a gradient stop

@param InMark	The stop to remove
```

<a id="sym-1141406"></a>

## SColorGradientEditor::AddStop

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 199 · prototype

```
FGradientStopMark SColorGradientEditor::AddStop(const FVector2D & Position,const FGeometry & MyGeometry,bool bColorStop,TOptional<FLinearColor> Color)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132089)

Комментарий исходника

```
Adds a gradient stop

@param Position		The position to add the stop at
@param MyGeometry	The geometry of the stop area
@param bColorStop	If true a color stop is added, otherwise an alpha stop is added
```

<a id="sym-1141407"></a>

## SColorGradientEditor::MoveStop

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 207 · prototype

```
void SColorGradientEditor::MoveStop(FGradientStopMark & Mark,float NewTime)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132090)

Комментарий исходника

```
Moves a gradient stop to a new time

@param Mark		The gradient stop to move
@param NewTime	The new time to move to
```

<a id="sym-1141408"></a>

## SColorGradientEditor::ShouldHideStops

Source/Editor/UnrealEd/Public/SColorGradientEditor.h, строка 209 · prototype

```
bool SColorGradientEditor::ShouldHideStops() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132058)

<a id="sym-1141409"></a>

## ICommonEditorViewportToolbarInfoProvider::GetViewportWidget

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 29 · prototype

```
TSharedRef<class SEditorViewport> ICommonEditorViewportToolbarInfoProvider::GetViewportWidget()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1141410"></a>

## ICommonEditorViewportToolbarInfoProvider::GetExtenders

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 33 · prototype

```
TSharedPtr<FExtender> ICommonEditorViewportToolbarInfoProvider::GetExtenders() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1141411"></a>

## ICommonEditorViewportToolbarInfoProvider::OnFloatingButtonClicked

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 36 · prototype

```
void ICommonEditorViewportToolbarInfoProvider::OnFloatingButtonClicked()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1141412"></a>

## CommonEditorViewportUtils::FShowMenuCommand::FShowMenuCommand

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 47 · function

```
CommonEditorViewportUtils::FShowMenuCommand::FShowMenuCommand(TSharedPtr<FUICommandInfo> InShowMenuItem,const FText & InLabelOverride)
```

AST · строки 47–51

```
48 Инициализирует — : ShowMenuItem(InShowMenuItem) , LabelOverride(InLabelOverride)
50 Пустое тело функции.
```

<a id="sym-1141413"></a>

## CommonEditorViewportUtils::FShowMenuCommand::FShowMenuCommand

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 54 · function

```
CommonEditorViewportUtils::FShowMenuCommand::FShowMenuCommand(TSharedPtr<FUICommandInfo> InShowMenuItem)
```

AST · строки 54–57

```
55 Инициализирует — : ShowMenuItem(InShowMenuItem)
56 Пустое тело функции.
```

<a id="sym-1141414"></a>

## CommonEditorViewportUtils::FillShowMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 61 · function

```
void CommonEditorViewportUtils::FillShowMenu(class FMenuBuilder & MenuBuilder,TArray<FShowMenuCommand> MenuCommands,int32 EntryOffset)
```

AST · строки 61–73

```
65 Цикл — for (int32 EntryIndex = 0; EntryIndex < MenuCommands.Num(); ++EntryIndex)
67   Вызывает MenuBuilder.AddMenuEntry(MenuCommands[EntryIndex].ShowMenuItem, NAME_None, MenuCommands[EntryIndex].LabelOverride)
68   Если (EntryIndex == EntryOffset - 1)
70     Вызывает MenuBuilder.AddMenuSeparator()
```

<a id="sym-1141415"></a>

## UCommonViewportToolbarBaseMenuContext::GetPreviewProfileController

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 84 · prototype

```
UE_API TSharedPtr<IPreviewProfileController> UCommonViewportToolbarBaseMenuContext::GetPreviewProfileController() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132094)

<a id="sym-1141416"></a>

## SPreviewSceneProfileSelector::~SPreviewSceneProfileSelector

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 90 · prototype

```
SPreviewSceneProfileSelector::~SPreviewSceneProfileSelector()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1141417"></a>

## SPreviewSceneProfileSelector::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 92 · function

```
SPreviewSceneProfileSelector::SLATE_BEGIN_ARGS(SPreviewSceneProfileSelector)
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-1141418"></a>

## SPreviewSceneProfileSelector::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 94 · prototype

```
SPreviewSceneProfileSelector::SLATE_ARGUMENT(TSharedPtr<IPreviewProfileController>,PreviewProfileController)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141419"></a>

## SPreviewSceneProfileSelector::UpdateAssetViewerProfileList

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 101 · function

```
void SPreviewSceneProfileSelector::UpdateAssetViewerProfileList()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1141420"></a>

## SPreviewSceneProfileSelector::UpdateAssetViewerProfileSelection

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 106 · function

```
void SPreviewSceneProfileSelector::UpdateAssetViewerProfileSelection()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1141421"></a>

## SPreviewSceneProfileSelector::OnSelectionChanged

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 111 · function

```
void SPreviewSceneProfileSelector::OnSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1141422"></a>

## SPreviewSceneProfileSelector::MakeAssetViewerProfileComboBox

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 116 · prototype

```
UE_API TSharedRef<SWidget> SPreviewSceneProfileSelector::MakeAssetViewerProfileComboBox()
```

Комментарий исходника

```
Creates and returns the asset viewer profile combo box.
```

<a id="sym-1141423"></a>

## SPreviewSceneProfileSelector::BuildComboMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 126 · prototype

```
UE_API TSharedRef<SWidget> SPreviewSceneProfileSelector::BuildComboMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132097)

Комментарий исходника

```
Builds the drop-down list for selecting a viewer profile.
```

<a id="sym-1141424"></a>

## SCommonEditorViewportToolbarBase::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 135 · function

```
SCommonEditorViewportToolbarBase::SLATE_BEGIN_ARGS(SCommonEditorViewportToolbarBase)
```

AST · строки 135–138

```
136 Инициализирует — : _AddRealtimeButton(false) , _PreviewProfileController(nullptr)
138 Пустое тело функции.
```

<a id="sym-1141425"></a>

## SCommonEditorViewportToolbarBase::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 140 · prototype

```
SCommonEditorViewportToolbarBase::SLATE_ARGUMENT(bool,AddRealtimeButton)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141426"></a>

## SCommonEditorViewportToolbarBase::Construct

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 146 · prototype

```
void SCommonEditorViewportToolbarBase::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132100)

<a id="sym-1141427"></a>

## SCommonEditorViewportToolbarBase::ConstructScreenPercentageMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 149 · prototype

```
void SCommonEditorViewportToolbarBase::ConstructScreenPercentageMenu(FMenuBuilder & MenuBuilder,class FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132108)

<a id="sym-1141428"></a>

## SCommonEditorViewportToolbarBase::GetPreviewProfileController

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 152 · function

```
const TSharedPtr<IPreviewProfileController> & SCommonEditorViewportToolbarBase::GetPreviewProfileController() const
```

Границы Ctags · строки 152–152

```
152 Возвращает PreviewProfileController
```

<a id="sym-1141429"></a>

## SCommonEditorViewportToolbarBase::GetCameraMenuLabel

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 160 · prototype

```
FText SCommonEditorViewportToolbarBase::GetCameraMenuLabel() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132109)

Комментарий исходника

```
Returns the label for the "Camera" tool bar menu, which changes depending on the viewport type

@return	Label to use for this menu label
```

<a id="sym-1141430"></a>

## SCommonEditorViewportToolbarBase::GetCameraMenuIcon

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 162 · prototype

```
FSlateIcon SCommonEditorViewportToolbarBase::GetCameraMenuIcon() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132110)

<a id="sym-1141431"></a>

## SCommonEditorViewportToolbarBase::GenerateOptionsMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 169 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateOptionsMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132113)

Комментарий исходника

```
Generates the toolbar options menu content 

@return The widget containing the options menu content
```

<a id="sym-1141432"></a>

## SCommonEditorViewportToolbarBase::GenerateCameraMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 176 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateCameraMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132114)

Комментарий исходника

```
Generates the toolbar camera menu content 

@return The widget containing the view menu content
```

<a id="sym-1141433"></a>

## SCommonEditorViewportToolbarBase::GenerateViewMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 183 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateViewMenu() const
```

Комментарий исходника

```
Generates the toolbar view menu content 

@return The widget containing the view menu content
```

<a id="sym-1141434"></a>

## SCommonEditorViewportToolbarBase::GenerateShowMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 190 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132115)

Комментарий исходника

```
Generates the toolbar show menu content 

@return The widget containing the show menu content
```

<a id="sym-1141435"></a>

## SCommonEditorViewportToolbarBase::GetViewModeOptionsVisibility

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 197 · prototype

```
EVisibility SCommonEditorViewportToolbarBase::GetViewModeOptionsVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132111)

Комментарий исходника

```
Returns the initial visibility of the view mode options widget 

@return The visibility value
```

<a id="sym-1141436"></a>

## SCommonEditorViewportToolbarBase::GenerateViewModeOptionsMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 204 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateViewModeOptionsMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132112)

Комментарий исходника

```
Generates the toolbar view param menu content 

@return The widget containing the show menu content
```

<a id="sym-1141437"></a>

## SCommonEditorViewportToolbarBase::OnGetFOVValue

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 207 · prototype

```
float SCommonEditorViewportToolbarBase::OnGetFOVValue() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132119)

Комментарий исходника

```
Called by the FOV slider in the perspective viewport to get the FOV value
```

<a id="sym-1141438"></a>

## SCommonEditorViewportToolbarBase::OnGetFarViewPlaneValue

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 210 · prototype

```
float SCommonEditorViewportToolbarBase::OnGetFarViewPlaneValue() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132122)

Комментарий исходника

```
Called by the far view plane slider in the perspective viewport to get the far view plane value
```

<a id="sym-1141439"></a>

## SCommonEditorViewportToolbarBase::OnFarViewPlaneValueChanged

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 213 · prototype

```
void SCommonEditorViewportToolbarBase::OnFarViewPlaneValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132123)

Комментарий исходника

```
Called when the far view plane slider is adjusted in the perspective viewport
```

<a id="sym-1141440"></a>

## SCommonEditorViewportToolbarBase::OnRealtimeWarningClicked

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 216 · prototype

```
FReply SCommonEditorViewportToolbarBase::OnRealtimeWarningClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132124)

Комментарий исходника

```
Called when we click the realtime warning
```

<a id="sym-1141441"></a>

## SCommonEditorViewportToolbarBase::GetRealtimeWarningVisibility

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 218 · prototype

```
EVisibility SCommonEditorViewportToolbarBase::GetRealtimeWarningVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132125)

Комментарий исходника

```
Called to determine if we should show the realtime warning
```

<a id="sym-1141442"></a>

## SCommonEditorViewportToolbarBase::GenerateFOVMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 224 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateFOVMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132118)

Комментарий исходника

```
@return The widget containing the perspective only FOV window.
```

<a id="sym-1141443"></a>

## SCommonEditorViewportToolbarBase::GenerateFarViewPlaneMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 228 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateFarViewPlaneMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132121)

Комментарий исходника

```
@return The widget containing the far view plane slider.
```

<a id="sym-1141444"></a>

## SCommonEditorViewportToolbarBase::GetCombinedExtenderList

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 231 · prototype

```
TSharedPtr<FExtender> SCommonEditorViewportToolbarBase::GetCombinedExtenderList(TSharedRef<FExtender> MenuExtender) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132126)

Комментарий исходника

```
Merges the extender list from the host with the specified extender and returns the results
```

<a id="sym-1141445"></a>

## SCommonEditorViewportToolbarBase::GetViewMenuExtender

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 234 · prototype

```
TSharedPtr<FExtender> SCommonEditorViewportToolbarBase::GetViewMenuExtender() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132127)

Комментарий исходника

```
Gets the extender for the view menu
```

<a id="sym-1141446"></a>

## SCommonEditorViewportToolbarBase::CreateViewMenuExtensions

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 236 · prototype

```
void SCommonEditorViewportToolbarBase::CreateViewMenuExtensions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132128)

<a id="sym-1141447"></a>

## SCommonEditorViewportToolbarBase::ExtendOptionsMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 239 · prototype

```
void SCommonEditorViewportToolbarBase::ExtendOptionsMenu(FMenuBuilder & OptionsMenuBuilder) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132136)

Комментарий исходника

```
Extension allowing derived classes to add to the options menu.
```

<a id="sym-1141448"></a>

## SCommonEditorViewportToolbarBase::ExtendLeftAlignedToolbarSlots

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 242 · prototype

```
void SCommonEditorViewportToolbarBase::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132137)

Комментарий исходника

```
Extension allowing derived classes to add to left-aligned portion of the toolbar slots.
```

<a id="sym-1141449"></a>

## SCommonEditorViewportToolbarBase::FillShowFlagsMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 244 · prototype

```
void SCommonEditorViewportToolbarBase::FillShowFlagsMenu(class UToolMenu * InMenu) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132117)

<a id="sym-1141450"></a>

## SCommonEditorViewportToolbarBase::GetInfoProvider

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 247 · prototype

```
ICommonEditorViewportToolbarInfoProvider & SCommonEditorViewportToolbarBase::GetInfoProvider() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132129)

Комментарий исходника

```
Returns the info provider for this viewport
```

<a id="sym-1141451"></a>

## SCommonEditorViewportToolbarBase::GetViewportClient

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 250 · prototype

```
class:FEditorViewportClient & SCommonEditorViewportToolbarBase::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132130)

Комментарий исходника

```
Get the viewport client
```

<a id="sym-1141452"></a>

## SCommonEditorViewportToolbarBase::MakeViewMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 253 · prototype

```
TSharedRef<class SEditorViewportViewMenu> SCommonEditorViewportToolbarBase::MakeViewMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132131)

Комментарий исходника

```
Creates the view menu widget (override point for children)
```

<a id="sym-1141453"></a>

## SCommonEditorViewportToolbarBase::GetScalabilityWarningLabel

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 255 · prototype

```
FText SCommonEditorViewportToolbarBase::GetScalabilityWarningLabel() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132132)

<a id="sym-1141454"></a>

## SCommonEditorViewportToolbarBase::GetScalabilityWarningVisibility

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 256 · prototype

```
EVisibility SCommonEditorViewportToolbarBase::GetScalabilityWarningVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132133)

<a id="sym-1141455"></a>

## SCommonEditorViewportToolbarBase::GetScalabilityWarningMenuContent

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 257 · prototype

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GetScalabilityWarningMenuContent() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132134)

<a id="sym-1141456"></a>

## SCommonEditorViewportToolbarBase::GetShowScalabilityMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 258 · function

```
bool SCommonEditorViewportToolbarBase::GetShowScalabilityMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–261

```
260 Возвращает false
```

<a id="sym-1141457"></a>

## SCommonEditorViewportToolbarBase::OnFOVValueChanged

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 263 · prototype

```
void SCommonEditorViewportToolbarBase::OnFOVValueChanged(float NewValue) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132120)

Комментарий исходника

```
Called when the FOV slider is adjusted in the perspective viewport
```

<a id="sym-1141458"></a>

## SCommonEditorViewportToolbarBase::OnScreenPercentageValueChanged

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 266 · prototype

```
void SCommonEditorViewportToolbarBase::OnScreenPercentageValueChanged(int32 NewValue)
```

Комментарий исходника

```
Called when the ScreenPercentage slider is adjusted in the viewport
```

<a id="sym-1141459"></a>

## SCommonEditorViewportToolbarBase::MakeLegacyShowMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 284 · prototype

```
TSharedPtr<SWidget> SCommonEditorViewportToolbarBase::MakeLegacyShowMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132135)

<a id="sym-1141460"></a>

## SCommonEditorViewportToolbarBase::ShouldCreateOptionsMenu

Source/Editor/UnrealEd/Public/SCommonEditorViewportToolbarBase.h, строка 285 · prototype

```
bool SCommonEditorViewportToolbarBase::ShouldCreateOptionsMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132138)

<a id="sym-1141461"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 42 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSubobjectCreated,FSubobjectDataHandle)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubobjectCreated,FSubobjectDataHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1141462"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 44 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(UActorComponent *,FComponentClassSelected,TSubclassOf<UActorComponent>,EComponentCreateAction::Type,UObject *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (UActorComponent *,FComponentClassSelected,TSubclassOf<UActorComponent>,EComponentCreateAction::Type,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1141463"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 45 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FSubobjectDataHandle,FSubobjectClassSelected,TSubclassOf<UActorComponent>,EComponentCreateAction::Type,UObject *)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FSubobjectDataHandle,FSubobjectClassSelected,TSubclassOf<UActorComponent>,EComponentCreateAction::Type,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1141464"></a>

## FComponentEntryCustomizationArgs::FComponentEntryCustomizationArgs

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 61 · function

```
FComponentEntryCustomizationArgs::FComponentEntryCustomizationArgs()
```

AST · строки 61–68

```
62 Инициализирует — : AssetOverride( nullptr ) , ComponentNameOverride() , IconOverrideBrushName( NAME_None ) , SortPriority(0)
66 Пустое тело функции.
```

<a id="sym-1141465"></a>

## FComponentClassComboEntry::FComponentClassComboEntry

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 73 · function

```
FComponentClassComboEntry::FComponentClassComboEntry(const FString & InHeadingText,TSubclassOf<UActorComponent> InComponentClass,bool InIncludedInFilter,EComponentCreateAction::Type InComponentCreateAction,FComponentEntryCustomizationArgs InCustomizationArgs=FComponentEntryCustomizationArgs ())
```

AST · строки 73–82

```
74 Инициализирует — : ComponentClass(InComponentClass) , IconClass(InComponentClass) , ComponentName() , ComponentPath() , HeadingText(InHeadingText) , bIncludedInFilter(InIncludedInFilter) , ComponentCreateAction(InComponentCreateAction) , CustomizationArgs(InCustomizationArgs)
82 Пустое тело функции.
```

<a id="sym-1141466"></a>

## FComponentClassComboEntry::FComponentClassComboEntry

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 84 · function

```
FComponentClassComboEntry::FComponentClassComboEntry(const FString & InHeadingText,const FString & InComponentName,FTopLevelAssetPath InComponentPath,const UClass * InIconClass,bool InIncludedInFilter)
```

AST · строки 84–92

```
85 Инициализирует — : ComponentClass(nullptr) , IconClass(InIconClass) , ComponentName(InComponentName) , ComponentPath(InComponentPath) , HeadingText(InHeadingText) , bIncludedInFilter(InIncludedInFilter) , ComponentCreateAction(EComponentCreateAction::SpawnExistingClass)
92 Пустое тело функции.
```

<a id="sym-1141467"></a>

## FComponentClassComboEntry::FComponentClassComboEntry

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 94 · function

```
FComponentClassComboEntry::FComponentClassComboEntry(const FString & InHeadingText)
```

AST · строки 94–101

```
95 Инициализирует — : ComponentClass(nullptr) , IconClass(nullptr) , ComponentName() , ComponentPath() , HeadingText(InHeadingText) , bIncludedInFilter(false)
101 Пустое тело функции.
```

<a id="sym-1141468"></a>

## FComponentClassComboEntry::FComponentClassComboEntry

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 103 · function

```
FComponentClassComboEntry::FComponentClassComboEntry()
```

AST · строки 103–106

```
104 Инициализирует — : ComponentClass(nullptr) , IconClass(nullptr)
106 Пустое тело функции.
```

<a id="sym-1141469"></a>

## FComponentClassComboEntry::GetComponentClass

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 109 · function

```
TSubclassOf<UActorComponent> FComponentClassComboEntry::GetComponentClass() const
```

AST · строки 109–109

```
109 Возвращает ComponentClass
```

<a id="sym-1141470"></a>

## FComponentClassComboEntry::GetIconClass

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 111 · function

```
const UClass * FComponentClassComboEntry::GetIconClass() const
```

AST · строки 111–111

```
111 Возвращает IconClass
```

<a id="sym-1141471"></a>

## FComponentClassComboEntry::GetHeadingText

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 113 · function

```
const FString & FComponentClassComboEntry::GetHeadingText() const
```

Границы Ctags · строки 113–113

```
113 Возвращает HeadingText
```

<a id="sym-1141472"></a>

## FComponentClassComboEntry::IsHeading

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 115 · function

```
bool FComponentClassComboEntry::IsHeading() const
```

AST · строки 115–118

```
117 Возвращает ((ComponentClass == NULL && ComponentName == FString()) && !HeadingText.IsEmpty())
```

<a id="sym-1141473"></a>

## FComponentClassComboEntry::IsSeparator

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 119 · function

```
bool FComponentClassComboEntry::IsSeparator() const
```

AST · строки 119–122

```
121 Возвращает ((ComponentClass == NULL && ComponentName == FString()) && HeadingText.IsEmpty())
```

<a id="sym-1141474"></a>

## FComponentClassComboEntry::IsClass

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 124 · function

```
bool FComponentClassComboEntry::IsClass() const
```

AST · строки 124–127

```
126 Возвращает (ComponentClass != NULL || ComponentName != FString())
```

<a id="sym-1141475"></a>

## FComponentClassComboEntry::IsIncludedInFilter

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 129 · function

```
bool FComponentClassComboEntry::IsIncludedInFilter() const
```

AST · строки 129–132

```
131 Возвращает bIncludedInFilter
```

<a id="sym-1141476"></a>

## FComponentClassComboEntry::GetComponentNameOverride

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 134 · function

```
const FString & FComponentClassComboEntry::GetComponentNameOverride() const
```

Границы Ctags · строки 134–137

```
136 Возвращает CustomizationArgs.ComponentNameOverride
```

<a id="sym-1141477"></a>

## FComponentClassComboEntry::GetComponentCreateAction

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 139 · function

```
EComponentCreateAction::Type FComponentClassComboEntry::GetComponentCreateAction() const
```

AST · строки 139–142

```
141 Возвращает ComponentCreateAction
```

<a id="sym-1141478"></a>

## FComponentClassComboEntry::GetOnSubobjectCreated

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 144 · function

```
FOnSubobjectCreated & FComponentClassComboEntry::GetOnSubobjectCreated()
```

Границы Ctags · строки 144–147

```
146 Возвращает CustomizationArgs.OnSubobjectCreated
```

<a id="sym-1141479"></a>

## FComponentClassComboEntry::GetClassDisplayName

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 149 · prototype

```
FString FComponentClassComboEntry::GetClassDisplayName() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132139)

<a id="sym-1141480"></a>

## FComponentClassComboEntry::GetClassName

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 150 · prototype

```
FString FComponentClassComboEntry::GetClassName() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132140)

<a id="sym-1141481"></a>

## FComponentClassComboEntry::GetComponentPath

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 151 · function

```
FString FComponentClassComboEntry::GetComponentPath() const
```

Возвращает результат ComponentPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает ComponentPath.ToString()
```

<a id="sym-1141482"></a>

## FComponentClassComboEntry::GetAssetOverride

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 153 · function

```
UObject * FComponentClassComboEntry::GetAssetOverride()
```

Возвращает результат CustomizationArgs.AssetOverride.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает CustomizationArgs.AssetOverride.Get()
```

<a id="sym-1141483"></a>

## FComponentClassComboEntry::GetIconOverrideBrushName

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 158 · function

```
FName FComponentClassComboEntry::GetIconOverrideBrushName() const
```

AST · строки 158–158

```
158 Возвращает CustomizationArgs.IconOverrideBrushName
```

<a id="sym-1141484"></a>

## FComponentClassComboEntry::GetSortPriority

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 160 · function

```
int32 FComponentClassComboEntry::GetSortPriority() const
```

AST · строки 160–160

```
160 Возвращает CustomizationArgs.SortPriority
```

<a id="sym-1141485"></a>

## FComponentClassComboEntry::AddReferencedObjects

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 162 · prototype

```
void FComponentClassComboEntry::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132141)

<a id="sym-1141486"></a>

## FComponentClassComboEntry::OnBlueprintGeneratedClassUnloaded

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 163 · prototype

```
bool FComponentClassComboEntry::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BlueprintGeneratedClass)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132142)

<a id="sym-1141487"></a>

## FComponentClassComboEntry::GetUnloadedBlueprintData

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 166 · function

```
TSharedPtr<IUnloadedBlueprintData> FComponentClassComboEntry::GetUnloadedBlueprintData() const
```

AST · строки 166–166

```
166 Возвращает UnloadedBlueprintData
```

<a id="sym-1141488"></a>

## FComponentClassComboEntry::SetUnloadedBlueprintData

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 169 · function

```
void FComponentClassComboEntry::SetUnloadedBlueprintData(TSharedPtr<IUnloadedBlueprintData> InUnloadedBlueprintData)
```

Выполняет присваивание UnloadedBlueprintData из InUnloadedBlueprintData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в UnloadedBlueprintData значение InUnloadedBlueprintData
```

<a id="sym-1141489"></a>

## SComponentClassCombo::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 194 · function

```
SComponentClassCombo::SLATE_BEGIN_ARGS(SComponentClassCombo)
```

AST · строки 194–196

```
195 Инициализирует — : _IncludeText(true)
196 Пустое тело функции.
```

<a id="sym-1141490"></a>

## SComponentClassCombo::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 198 · prototype

```
SComponentClassCombo::SLATE_ATTRIBUTE(bool,IncludeText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1141491"></a>

## SComponentClassCombo::~SComponentClassCombo

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 207 · prototype

```
SComponentClassCombo::~SComponentClassCombo()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132144)

<a id="sym-1141492"></a>

## SComponentClassCombo::ClearSelection

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 210 · prototype

```
void SComponentClassCombo::ClearSelection()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132145)

Комментарий исходника

```
Clear the current combo list selection
```

<a id="sym-1141493"></a>

## SComponentClassCombo::GetCurrentSearchString

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 212 · prototype

```
FText SComponentClassCombo::GetCurrentSearchString() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132147)

<a id="sym-1141494"></a>

## SComponentClassCombo::OnSearchBoxTextChanged

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 218 · prototype

```
void SComponentClassCombo::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132148)

Комментарий исходника

```
Called when the user changes the text in the search box.
@param InSearchText The new search string.
```

<a id="sym-1141495"></a>

## SComponentClassCombo::OnSearchBoxTextCommitted

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 221 · prototype

```
void SComponentClassCombo::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132149)

Комментарий исходника

```
Callback when the user commits the text in the searchbox
```

<a id="sym-1141496"></a>

## SComponentClassCombo::OnAddComponentSelectionChanged

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 223 · prototype

```
void SComponentClassCombo::OnAddComponentSelectionChanged(FComponentClassComboEntryPtr InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132151)

<a id="sym-1141497"></a>

## SComponentClassCombo::GenerateAddComponentRow

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 225 · prototype

```
TSharedRef<ITableRow> SComponentClassCombo::GenerateAddComponentRow(FComponentClassComboEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132152)

<a id="sym-1141498"></a>

## SComponentClassCombo::UpdateComponentClassList

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 228 · prototype

```
void SComponentClassCombo::UpdateComponentClassList()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132153)

Комментарий исходника

```
Update list of component classes
```

<a id="sym-1141499"></a>

## SComponentClassCombo::GetSanitizedComponentName

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 231 · prototype

```
FString SComponentClassCombo::GetSanitizedComponentName(FComponentClassComboEntryPtr Entry)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132155)

Комментарий исходника

```
Returns a component name without the substring "Component" and sanitized for display
```

<a id="sym-1141500"></a>

## SComponentClassCombo::GenerateFilteredComponentList

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 245 · prototype

```
void SComponentClassCombo::GenerateFilteredComponentList()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132146)

Комментарий исходника

```
Updates the filtered list of component names.
```

<a id="sym-1141501"></a>

## SComponentClassCombo::GetFriendlyComponentName

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 249 · prototype

```
FText SComponentClassCombo::GetFriendlyComponentName(FComponentClassComboEntryPtr Entry) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132154)

<a id="sym-1141502"></a>

## SComponentClassCombo::GetComponentToolTip

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 251 · prototype

```
TSharedRef<SToolTip> SComponentClassCombo::GetComponentToolTip(FComponentClassComboEntryPtr Entry) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132156)

<a id="sym-1141503"></a>

## SComponentClassCombo::IsComponentClassAllowed

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 253 · prototype

```
bool SComponentClassCombo::IsComponentClassAllowed(FComponentClassComboEntryPtr Entry) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132157)

<a id="sym-1141504"></a>

## SComponentClassCombo::GetComponentClassFilterOptions

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 255 · prototype

```
void SComponentClassCombo::GetComponentClassFilterOptions(TArray<TSharedRef<FClassViewerFilterOption>> & OutFilterOptions) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132158)

<a id="sym-1141505"></a>

## SComponentClassCombo::GetFilterOptionsMenuContent

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 257 · prototype

```
TSharedRef<SWidget> SComponentClassCombo::GetFilterOptionsMenuContent()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132159)

<a id="sym-1141506"></a>

## SComponentClassCombo::ToggleFilterOption

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 259 · prototype

```
void SComponentClassCombo::ToggleFilterOption(TSharedRef<FClassViewerFilterOption> FilterOption)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132160)

<a id="sym-1141507"></a>

## SComponentClassCombo::IsFilterOptionEnabled

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 261 · prototype

```
bool SComponentClassCombo::IsFilterOptionEnabled(TSharedRef<FClassViewerFilterOption> FilterOption) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132161)

<a id="sym-1141508"></a>

## SComponentClassCombo::GetFilterOptionsButtonVisibility

Source/Editor/UnrealEd/Public/SComponentClassCombo.h, строка 263 · prototype

```
EVisibility SComponentClassCombo::GetFilterOptionsButtonVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132162)

<a id="sym-1141509"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPathChosen,const FString &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPathChosen,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1141510"></a>

## SCreateAssetFromObject::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 21 · function

```
SCreateAssetFromObject::SLATE_BEGIN_ARGS(SCreateAssetFromObject)
```

AST · строки 21–25

```
22 Инициализирует — : _AssetFilenameSuffix() , _HeadingText() , _CreateButtonText()
25 Пустое тело функции.
```

<a id="sym-1141511"></a>

## SCreateAssetFromObject::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 28 · prototype

```
SCreateAssetFromObject::SLATE_ARGUMENT(FString,AssetFilenameSuffix)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The default suffix to use for the asset filename
```

<a id="sym-1141512"></a>

## SCreateAssetFromObject::OnCreateAssetFromActorClicked

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 52 · prototype

```
FReply SCreateAssetFromObject::OnCreateAssetFromActorClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132165)

Комментарий исходника

```
Callback when the "create asset" button is clicked.
```

<a id="sym-1141513"></a>

## SCreateAssetFromObject::OnSelectAssetPath

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 55 · prototype

```
void SCreateAssetFromObject::OnSelectAssetPath(const FString & Path)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132167)

Комментарий исходника

```
Callback when the selected asset path has changed.
```

<a id="sym-1141514"></a>

## SCreateAssetFromObject::OnCancelCreateAssetFromActor

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 58 · prototype

```
FReply SCreateAssetFromObject::OnCancelCreateAssetFromActor()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132166)

Комментарий исходника

```
Destroys the window when the operation is cancelled.
```

<a id="sym-1141515"></a>

## SCreateAssetFromObject::OnLevelSelectionChanged

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 61 · prototype

```
void SCreateAssetFromObject::OnLevelSelectionChanged(UObject * InObjectSelected)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132168)

Комментарий исходника

```
Callback when level selection has changed, will destroy the window.
```

<a id="sym-1141516"></a>

## SCreateAssetFromObject::OnFilenameChanged

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 64 · prototype

```
void SCreateAssetFromObject::OnFilenameChanged(const FText & InNewName)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132169)

Комментарий исходника

```
Callback when the user changes the filename for the Blueprint
```

<a id="sym-1141517"></a>

## SCreateAssetFromObject::IsCreateAssetFromActorEnabled

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 67 · prototype

```
bool SCreateAssetFromObject::IsCreateAssetFromActorEnabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132170)

Комментарий исходника

```
Callback to see if creating an asset is enabled
```

<a id="sym-1141518"></a>

## SCreateAssetFromObject::RequestDestroyParentWindow

Source/Editor/UnrealEd/Public/SCreateAssetFromObject.h, строка 70 · prototype

```
void SCreateAssetFromObject::RequestDestroyParentWindow()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132164)

Комментарий исходника

```
Rquest to destroy the parent window
```

<a id="sym-1141519"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCurveEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1141520"></a>

## FTrackScaleInfo::FTrackScaleInfo

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 57 · function

```
FTrackScaleInfo::FTrackScaleInfo(float InViewMinInput,float InViewMaxInput,float InViewMinOutput,float InViewMaxOutput,const FVector2f & InWidgetSize)
```

AST · строки 57–70

```
59 Записывает в WidgetSize значение InWidgetSize
61 Записывает в ViewMinInput значение InViewMinInput
62 Записывает в ViewMaxInput значение InViewMaxInput
63 Записывает в ViewInputRange значение ViewMaxInput - ViewMinInput
64 Записывает в PixelsPerInput значение ViewInputRange > 0.f ? ( WidgetSize.X / ViewInputRange ) : 0.f
66 Записывает в ViewMinOutput значение InViewMinOutput
67 Записывает в ViewMaxOutput значение InViewMaxOutput
68 Записывает в ViewOutputRange значение InViewMaxOutput - InViewMinOutput
69 Записывает в PixelsPerOutput значение ViewOutputRange > 0.f ? ( WidgetSize.Y / ViewOutputRange ) : 0.f
```

<a id="sym-1141521"></a>

## FTrackScaleInfo::FTrackScaleInfo

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 73 · function

```
FTrackScaleInfo::FTrackScaleInfo(float InViewMinInput,float InViewMaxInput,float InViewMinOutput,float InViewMaxOutput,const FVector2D InWidgetSize)
```

AST · строки 73–80

```
74 Инициализирует — : FTrackScaleInfo(InViewMinInput , InViewMaxInput , InViewMinOutput , InViewMaxOutput , UE::Slate::CastToVector2f(InWidgetSize))
79 Пустое тело функции.
```

<a id="sym-1141522"></a>

## FTrackScaleInfo::LocalXToInput

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 83 · function

```
float FTrackScaleInfo::LocalXToInput(float ScreenX) const
```

AST · строки 83–86

```
85 Возвращает PixelsPerInput != 0.0f ? (ScreenX/PixelsPerInput) + ViewMinInput : 0.0f
```

<a id="sym-1141523"></a>

## FTrackScaleInfo::InputToLocalX

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 89 · function

```
float FTrackScaleInfo::InputToLocalX(float Input) const
```

AST · строки 89–92

```
91 Возвращает (Input - ViewMinInput) * PixelsPerInput
```

<a id="sym-1141524"></a>

## FTrackScaleInfo::LocalYToOutput

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 95 · function

```
float FTrackScaleInfo::LocalYToOutput(float ScreenY) const
```

AST · строки 95–98

```
97 Возвращает PixelsPerOutput != 0.0f ? (ViewOutputRange + ViewMinOutput) - (ScreenY/PixelsPerOutput) : 0.0f
```

<a id="sym-1141525"></a>

## FTrackScaleInfo::OutputToLocalY

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 101 · function

```
float FTrackScaleInfo::OutputToLocalY(float Output) const
```

AST · строки 101–104

```
103 Возвращает (ViewOutputRange - (Output - ViewMinOutput)) * PixelsPerOutput
```

<a id="sym-1141526"></a>

## FTrackScaleInfo::GetTrackCenterY

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 106 · function

```
float FTrackScaleInfo::GetTrackCenterY() const
```

AST · строки 106–109

```
108 Возвращает (0.5f * WidgetSize.Y)
```

<a id="sym-1141527"></a>

## FCurveViewModel::FCurveViewModel

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 129 · function

```
FCurveViewModel::FCurveViewModel(FRichCurveEditInfo InCurveInfo,FLinearColor InColor,bool bInIsLocked)
```

AST · строки 129–136

```
131 Записывает в CurveInfo значение InCurveInfo
132 Записывает в Color значение InColor
133 Записывает в bIsVisible значение true
134 Записывает в bIsLocked значение bInIsLocked
135 Записывает в bIsSelected значение true
```

<a id="sym-1141528"></a>

## SCurveEditor::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 185 · function

```
SCurveEditor::SLATE_BEGIN_ARGS(SCurveEditor)
```

AST · строки 185–213

```
186 Инициализирует — : _ViewMinInput(0.0f) , _ViewMaxInput(10.0f) , _ViewMinOutput(0.0f) , _ViewMaxOutput(1.0f) , _InputSnap(0.1f) , _OutputSnap(0.05f) , _InputSnappingEnabled(false) , _OutputSnappingEnabled(false) , _ShowTimeInFrames(false) , _TimelineLength(5.0f) , _DesiredSize(FVector2D::ZeroVector) , _DrawCurve(true) , _HideUI(true) , _AllowZoomOutput(true) , _AlwaysDisplayColorCurves(false) , _AlwaysHideGradientEditor(false) , _ZoomToFitVertical(true) , _ZoomToFitHorizontal(true) , _ShowZoomButtons(true) , _XAxisName() , _YAxisName() , _ShowInputGridNumbers(true) , _ShowOutputGridNumbers(true) , _ShowCurveSelector(true) , _GridColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.3f))
212 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1141529"></a>

## SCurveEditor::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 215 · prototype

```
SCurveEditor::SLATE_ATTRIBUTE(float,ViewMinInput)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1141530"></a>

## SCurveEditor::~SCurveEditor

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 252 · prototype

```
SCurveEditor::~SCurveEditor()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132202)

Комментарий исходника

```
Destructor
```

<a id="sym-1141531"></a>

## SCurveEditor::SetCurveOwner

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 255 · prototype

```
void SCurveEditor::SetCurveOwner(FCurveOwnerInterface * InCurveOwner,bool bCanEdit=true)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132226)

Комментарий исходника

```
Set the curve that is being edited by this track widget. Also provide an option to enable/disable editing
```

<a id="sym-1141532"></a>

## SCurveEditor::SetPropertyUtils

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 257 · function

```
void SCurveEditor::SetPropertyUtils(const TSharedPtr<IPropertyUtilities> & InPropertyUtils)
```

Выполняет присваивание PropertyUtilitiesWeak из InPropertyUtils. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в PropertyUtilitiesWeak значение InPropertyUtils
```

<a id="sym-1141533"></a>

## SCurveEditor::RegisterToPropertyChangedEvent

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 262 · prototype

```
void SCurveEditor::RegisterToPropertyChangedEvent(const TSharedPtr<IPropertyHandle> & InRootPropertyHandle)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132227)

<a id="sym-1141534"></a>

## SCurveEditor::SetZoomToFit

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 265 · prototype

```
void SCurveEditor::SetZoomToFit(bool bNewZoomToFitVertical,bool bNewZoomToFitHorizontal)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132228)

Комментарий исходника

```
Set new zoom to fit *
```

<a id="sym-1141535"></a>

## SCurveEditor::GetCurveOwner

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 268 · prototype

```
FCurveOwnerInterface * SCurveEditor::GetCurveOwner() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132231)

Комментарий исходника

```
Get the currently edited curve
```

<a id="sym-1141536"></a>

## SCurveEditor::GetCurveFactory

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 271 · prototype

```
UCurveFactory * SCurveEditor::GetCurveFactory()
```

Комментарий исходника

```
Construct an object of type UCurveFactory and return it's reference
```

<a id="sym-1141537"></a>

## SCurveEditor::CreateCurveObject

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 282 · prototype

```
UObject * SCurveEditor::CreateCurveObject(TSubclassOf<UCurveBase> CurveType,UObject * PackagePtr,FName & AssetName)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132298)

Комментарий исходника

```
Function to create a curve object and return its reference.

@param 1: Type of curve to create
@param 2: Reference to the package in which the asset has to be created
@param 3: Name of asset

@return: Reference to the newly created curve object
```

<a id="sym-1141538"></a>

## SCurveEditor::AddReferencedObjects

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 289 · prototype

```
void SCurveEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132300)

Комментарий исходника

```
Since we create a UFactory object, it needs to be serialized

@param Ar The archive to serialize with
```

<a id="sym-1141539"></a>

## SCurveEditor::GetReferencerName

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 290 · function

```
FString SCurveEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SCurveEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает TEXT("SCurveEditor")
```

<a id="sym-1141540"></a>

## SCurveEditor::GetCommands

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 296 · prototype

```
TSharedPtr<FUICommandList> SCurveEditor::GetCommands()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132301)

Комментарий исходника

```
Gets a list of the commands handled by this control
```

<a id="sym-1141541"></a>

## SCurveEditor::GetAllowAutoFrame

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 299 · function

```
bool SCurveEditor::GetAllowAutoFrame() const
```

AST · строки 299–299

```
299 Возвращает bAllowAutoFrame
```

<a id="sym-1141542"></a>

## SCurveEditor::SetAllowAutoFrame

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 300 · function

```
void SCurveEditor::SetAllowAutoFrame(bool bInAllowAutoFrame)
```

Выполняет присваивание bAllowAutoFrame из bInAllowAutoFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–300

```
300 Записывает в bAllowAutoFrame значение bInAllowAutoFrame
```

<a id="sym-1141543"></a>

## SCurveEditor::GetAutoFrame

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 303 · prototype

```
bool SCurveEditor::GetAutoFrame() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132282)

Комментарий исходника

```
Gets whether autoframe will be invoked (combination of allow auto frame and curve editor auto frame setting)
```

<a id="sym-1141544"></a>

## SCurveEditor::GetCurvesToFit

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 306 · prototype

```
TArray<FRealCurve * > SCurveEditor::GetCurvesToFit() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132283)

Комментарий исходника

```
Get the curves to will be used during a fit operation
```

<a id="sym-1141545"></a>

## SCurveEditor::ZoomToFitHorizontal

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 309 · prototype

```
void SCurveEditor::ZoomToFitHorizontal(const bool bZoomToFitAll=false)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132284)

Комментарий исходника

```
Zoom to fit
```

<a id="sym-1141546"></a>

## SCurveEditor::ZoomToFitVertical

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 310 · prototype

```
void SCurveEditor::ZoomToFitVertical(const bool bZoomToFitAll=false)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132287)

<a id="sym-1141547"></a>

## SCurveEditor::ZoomToFit

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 311 · prototype

```
void SCurveEditor::ZoomToFit(const bool bZoomToFitAll=false)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132289)

<a id="sym-1141548"></a>

## SCurveEditor::SetRequireFocusToZoom

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 314 · prototype

```
void SCurveEditor::SetRequireFocusToZoom(bool bInRequireFocusToZoom)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132229)

Комментарий исходника

```
Set flag that allows scrolling up/down over the widget from the outside without it handling the scroll wheel event
```

<a id="sym-1141549"></a>

## SCurveEditor::OnQueryShowFocus

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 316 · prototype

```
TOptional<bool> SCurveEditor::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132230)

<a id="sym-1141550"></a>

## SCurveEditor::FSelectedCurveKey::FSelectedCurveKey

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 322 · function

```
SCurveEditor::FSelectedCurveKey::FSelectedCurveKey(FRealCurve * InCurve,FKeyHandle InKeyHandle)
```

AST · строки 322–324

```
323 Инициализирует — : Curve(InCurve), KeyHandle(InKeyHandle)
324 Пустое тело функции.
```

<a id="sym-1141551"></a>

## SCurveEditor::FSelectedCurveKey::IsValid

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 327 · function

```
bool SCurveEditor::FSelectedCurveKey::IsValid() const
```

AST · строки 327–330

```
329 Возвращает Curve != NULL && Curve->IsKeyHandleValid(KeyHandle)
```

<a id="sym-1141552"></a>

## SCurveEditor::FSelectedCurveKey::IsSameCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 332 · function

```
bool SCurveEditor::FSelectedCurveKey::IsSameCurve(const FSelectedCurveKey & Key) const
```

Результат определяет оператор == для левого операнда Curve и правого операнда Key.Curve.

AST · строки 332–335

```
334 Возвращает Curve == Key.Curve
```

<a id="sym-1141553"></a>

## SCurveEditor::FSelectedCurveKey::operator ==

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 338 · function

```
bool SCurveEditor::FSelectedCurveKey::operator ==(const FSelectedCurveKey & Other) const
```

AST · строки 338–341

```
340 Возвращает (Curve == Other.Curve) && (KeyHandle == Other.KeyHandle)
```

<a id="sym-1141554"></a>

## SCurveEditor::FSelectedCurveKey::operator !=

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 344 · function

```
bool SCurveEditor::FSelectedCurveKey::operator !=(const FSelectedCurveKey & Other) const
```

AST · строки 344–347

```
346 Возвращает (Curve != Other.Curve) && (KeyHandle != Other.KeyHandle)
```

<a id="sym-1141555"></a>

## SCurveEditor::FSelectedTangent::FSelectedTangent

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 356 · function

```
SCurveEditor::FSelectedTangent::FSelectedTangent()
```

AST · строки 356–358

```
356 Инициализирует — : Key(NULL,FKeyHandle::Invalid()),bIsArrival(false)
357 Пустое тело функции.
```

<a id="sym-1141556"></a>

## SCurveEditor::FSelectedTangent::FSelectedTangent

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 360 · function

```
SCurveEditor::FSelectedTangent::FSelectedTangent(FSelectedCurveKey InKey)
```

AST · строки 360–362

```
360 Инициализирует — : Key(InKey)
361 Пустое тело функции.
```

<a id="sym-1141557"></a>

## SCurveEditor::FSelectedTangent::operator ==

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 365 · function

```
bool SCurveEditor::FSelectedTangent::operator ==(const FSelectedTangent & Other) const
```

AST · строки 365–368

```
367 Возвращает (Key == Other.Key) && (bIsArrival == Other.bIsArrival)
```

<a id="sym-1141558"></a>

## SCurveEditor::FSelectedTangent::IsValid

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 371 · prototype

```
bool SCurveEditor::FSelectedTangent::IsValid() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132331)

Комментарий исходника

```
If this is a valid Curve/Key
```

<a id="sym-1141559"></a>

## SCurveEditor::AddNewKey

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 382 · prototype

```
void SCurveEditor::AddNewKey(FGeometry InMyGeometry,FVector2D ScreenPosition,TSharedPtr<TArray<TSharedPtr<FCurveViewModel>>> CurvesToAddKeysTo,bool bAddKeysInline)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132235)

Комментарий исходника

```
Adds a new key to the curve.
```

<a id="sym-1141560"></a>

## SCurveEditor::IsValidCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 385 · prototype

```
bool SCurveEditor::IsValidCurve(FRealCurve * Curve) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132302)

Комментарий исходника

```
Test if the curve is exists, and if it being displayed on this widget
```

<a id="sym-1141561"></a>

## SCurveEditor::GetCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 388 · prototype

```
FRealCurve * SCurveEditor::GetCurve(int32 CurveIndex) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132232)

Комментарий исходника

```
Util to get a curve by index
```

<a id="sym-1141562"></a>

## SCurveEditor::NewValueEntered

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 391 · prototype

```
void SCurveEditor::NewValueEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

Комментарий исходника

```
Called when new value for a key is entered
```

<a id="sym-1141563"></a>

## SCurveEditor::NewHorizontalGridScaleEntered

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 393 · prototype

```
void SCurveEditor::NewHorizontalGridScaleEntered(const FString & NewText,bool bCommitFromEnter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1141564"></a>

## SCurveEditor::NewVerticalGridScaleEntered

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 394 · prototype

```
void SCurveEditor::NewVerticalGridScaleEntered(const FString & NewText,bool bCommitFromEnter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1141565"></a>

## SCurveEditor::DeleteSelectedKeys

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 397 · prototype

```
void SCurveEditor::DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132233)

Комментарий исходника

```
Called by delete command
```

<a id="sym-1141566"></a>

## SCurveEditor::HitTestKeys

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 400 · prototype

```
FSelectedCurveKey SCurveEditor::HitTestKeys(const FGeometry & InMyGeometry,const FVector2D & HitScreenPosition)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132265)

Комментарий исходника

```
Test a screen space location to find which key was clicked on
```

<a id="sym-1141567"></a>

## SCurveEditor::HitTestCubicTangents

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 403 · prototype

```
FSelectedTangent SCurveEditor::HitTestCubicTangents(const FGeometry & InMyGeometry,const FVector2D & HitScreenPosition)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132311)

Комментарий исходника

```
Test a screen space location to find if any cubic tangents were clicked on
```

<a id="sym-1141568"></a>

## SCurveEditor::GetTangentPoints

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 406 · prototype

```
void SCurveEditor::GetTangentPoints(FTrackScaleInfo & ScaleInfo,const FSelectedCurveKey & Key,FVector2D & Arrive,FVector2D & Leave) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132326)

Комментарий исходника

```
Get screen space tangent positions for a given key
```

<a id="sym-1141569"></a>

## SCurveEditor::GetEditableKeysWithinMarquee

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 409 · prototype

```
TArray<FSelectedCurveKey> SCurveEditor::GetEditableKeysWithinMarquee(const FGeometry & InMyGeometry,FVector2D MarqueeTopLeft,FVector2D MarqueeBottomRight) const
```

Комментарий исходника

```
Get the set of keys within a rectangle in local space
```

<a id="sym-1141570"></a>

## SCurveEditor::GetEditableTangentsWithinMarquee

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 412 · prototype

```
TArray<FSelectedTangent> SCurveEditor::GetEditableTangentsWithinMarquee(const FGeometry & InMyGeometry,FVector2D MarqueeTopLeft,FVector2D MarqueeBottomRight) const
```

Комментарий исходника

```
Get the set of tangents within a rectangle in local space
```

<a id="sym-1141571"></a>

## SCurveEditor::EmptyKeySelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 415 · prototype

```
void SCurveEditor::EmptyKeySelection()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132269)

Комментарий исходника

```
Empty key selection set
```

<a id="sym-1141572"></a>

## SCurveEditor::AddToKeySelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 417 · prototype

```
void SCurveEditor::AddToKeySelection(FSelectedCurveKey Key)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132270)

Комментарий исходника

```
Add a key to the selection set
```

<a id="sym-1141573"></a>

## SCurveEditor::RemoveFromKeySelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 419 · prototype

```
void SCurveEditor::RemoveFromKeySelection(FSelectedCurveKey Key)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132271)

Комментарий исходника

```
Remove a key from the selection set
```

<a id="sym-1141574"></a>

## SCurveEditor::IsKeySelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 421 · prototype

```
bool SCurveEditor::IsKeySelected(FSelectedCurveKey Key) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132272)

Комментарий исходника

```
See if a key is currently selected
```

<a id="sym-1141575"></a>

## SCurveEditor::AreKeysSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 423 · prototype

```
bool SCurveEditor::AreKeysSelected() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132273)

Комментарий исходника

```
See if any keys are selected
```

<a id="sym-1141576"></a>

## SCurveEditor::EmptyTangentSelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 426 · prototype

```
void SCurveEditor::EmptyTangentSelection()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132274)

Комментарий исходника

```
Empty tangent selection set
```

<a id="sym-1141577"></a>

## SCurveEditor::AddToTangentSelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 428 · prototype

```
void SCurveEditor::AddToTangentSelection(FSelectedTangent Tangent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132275)

Комментарий исходника

```
Add a tangent to the selection set
```

<a id="sym-1141578"></a>

## SCurveEditor::RemoveFromTangentSelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 430 · prototype

```
void SCurveEditor::RemoveFromTangentSelection(FSelectedTangent Tangent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132276)

Комментарий исходника

```
Remove a tangent from the selection set
```

<a id="sym-1141579"></a>

## SCurveEditor::IsTangentSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 432 · prototype

```
bool SCurveEditor::IsTangentSelected(FSelectedTangent Tangent) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132277)

Комментарий исходника

```
See if a tangent is currently selected
```

<a id="sym-1141580"></a>

## SCurveEditor::AreTangentsSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 434 · prototype

```
bool SCurveEditor::AreTangentsSelected() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132278)

Комментарий исходника

```
See if any tangents are selected
```

<a id="sym-1141581"></a>

## SCurveEditor::IsTangentVisible

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 437 · prototype

```
bool SCurveEditor::IsTangentVisible(FRichCurve *,FKeyHandle,bool & IsTangentSelected,bool & IsArrivalSelected,bool & IsLeaveSelected) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132279)

Комментарий исходника

```
Is the tangent visible?
```

<a id="sym-1141582"></a>

## SCurveEditor::EmptyAllSelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 440 · prototype

```
void SCurveEditor::EmptyAllSelection()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132280)

Комментарий исходника

```
Empty key and tangent selection set
```

<a id="sym-1141583"></a>

## SCurveEditor::GetKeyValue

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 443 · prototype

```
TOptional<float> SCurveEditor::GetKeyValue(FSelectedCurveKey Key) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132267)

Комментарий исходника

```
Get the value of the desired key as text
```

<a id="sym-1141584"></a>

## SCurveEditor::GetKeyTime

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 445 · prototype

```
TOptional<float> SCurveEditor::GetKeyTime(FSelectedCurveKey Key) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132268)

Комментарий исходника

```
Get the time of the desired key
```

<a id="sym-1141585"></a>

## SCurveEditor::MoveSelectedKeys

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 448 · prototype

```
void SCurveEditor::MoveSelectedKeys(FVector2D Delta)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132266)

Комментарий исходника

```
Move the selected keys
```

<a id="sym-1141586"></a>

## SCurveEditor::IsEditingEnabled

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 451 · prototype

```
bool SCurveEditor::IsEditingEnabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132299)

Комментарий исходника

```
Function to check whether the current track is editable
```

<a id="sym-1141587"></a>

## SCurveEditor::ZoomToFitHorizontalClicked

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 453 · prototype

```
FReply SCurveEditor::ZoomToFitHorizontalClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132285)

<a id="sym-1141588"></a>

## SCurveEditor::ZoomToFitVerticalClicked

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 454 · prototype

```
FReply SCurveEditor::ZoomToFitVerticalClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132288)

<a id="sym-1141589"></a>

## SCurveEditor::ToggleInputSnapping

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 456 · prototype

```
void SCurveEditor::ToggleInputSnapping()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132290)

<a id="sym-1141590"></a>

## SCurveEditor::ToggleOutputSnapping

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 457 · prototype

```
void SCurveEditor::ToggleOutputSnapping()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132291)

<a id="sym-1141591"></a>

## SCurveEditor::IsInputSnappingEnabled

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 458 · prototype

```
bool SCurveEditor::IsInputSnappingEnabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132292)

<a id="sym-1141592"></a>

## SCurveEditor::IsOutputSnappingEnabled

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 459 · prototype

```
bool SCurveEditor::IsOutputSnappingEnabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132293)

<a id="sym-1141593"></a>

## SCurveEditor::ShowTimeInFrames

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 460 · prototype

```
bool SCurveEditor::ShowTimeInFrames() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132294)

<a id="sym-1141594"></a>

## SCurveEditor::OnGetTime

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 462 · prototype

```
TOptional<float> SCurveEditor::OnGetTime() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132250)

<a id="sym-1141595"></a>

## SCurveEditor::OnTimeComitted

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 463 · prototype

```
void SCurveEditor::OnTimeComitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132251)

<a id="sym-1141596"></a>

## SCurveEditor::OnTimeChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 464 · prototype

```
void SCurveEditor::OnTimeChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132252)

<a id="sym-1141597"></a>

## SCurveEditor::OnGetTimeInFrames

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 466 · prototype

```
TOptional<int32> SCurveEditor::OnGetTimeInFrames() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132253)

<a id="sym-1141598"></a>

## SCurveEditor::OnTimeInFramesComitted

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 467 · prototype

```
void SCurveEditor::OnTimeInFramesComitted(int32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132254)

<a id="sym-1141599"></a>

## SCurveEditor::OnTimeInFramesChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 468 · prototype

```
void SCurveEditor::OnTimeInFramesChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132255)

<a id="sym-1141600"></a>

## SCurveEditor::UpdateCurveTimeSingleKey

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 470 · prototype

```
void SCurveEditor::UpdateCurveTimeSingleKey(FSelectedCurveKey Key,float NewTime,bool bSetFromFrame=false)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132256)

<a id="sym-1141601"></a>

## SCurveEditor::UpdateCurveTimeSingleKey

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 471 · prototype

```
void SCurveEditor::UpdateCurveTimeSingleKey(FSelectedCurveKey Key,int32 NewFrame)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132257)

<a id="sym-1141602"></a>

## SCurveEditor::LogAndToastCurveTimeWarning

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 472 · prototype

```
void SCurveEditor::LogAndToastCurveTimeWarning(FRealCurve * Curve)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132258)

<a id="sym-1141603"></a>

## SCurveEditor::OnGetValue

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 474 · prototype

```
TOptional<float> SCurveEditor::OnGetValue() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132259)

<a id="sym-1141604"></a>

## SCurveEditor::OnValueComitted

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 475 · prototype

```
void SCurveEditor::OnValueComitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132260)

<a id="sym-1141605"></a>

## SCurveEditor::OnValueChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 476 · prototype

```
void SCurveEditor::OnValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132261)

<a id="sym-1141606"></a>

## SCurveEditor::OnBeginSliderMovement

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 478 · prototype

```
void SCurveEditor::OnBeginSliderMovement(FText TransactionName)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132262)

<a id="sym-1141607"></a>

## SCurveEditor::OnEndSliderMovement

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 479 · prototype

```
void SCurveEditor::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132263)

<a id="sym-1141608"></a>

## SCurveEditor::OnEndSliderMovement

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 480 · prototype

```
void SCurveEditor::OnEndSliderMovement(int32 NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132264)

<a id="sym-1141609"></a>

## SCurveEditor::GetCurveAreaVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 482 · prototype

```
EVisibility SCurveEditor::GetCurveAreaVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132207)

<a id="sym-1141610"></a>

## SCurveEditor::GetCurveSelectorVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 483 · prototype

```
EVisibility SCurveEditor::GetCurveSelectorVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132208)

<a id="sym-1141611"></a>

## SCurveEditor::GetEditVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 484 · prototype

```
EVisibility SCurveEditor::GetEditVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132209)

<a id="sym-1141612"></a>

## SCurveEditor::GetColorGradientVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 485 · prototype

```
EVisibility SCurveEditor::GetColorGradientVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132210)

<a id="sym-1141613"></a>

## SCurveEditor::GetZoomButtonVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 486 · prototype

```
EVisibility SCurveEditor::GetZoomButtonVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132211)

<a id="sym-1141614"></a>

## SCurveEditor::GetTimeEditVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 487 · prototype

```
EVisibility SCurveEditor::GetTimeEditVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132212)

<a id="sym-1141615"></a>

## SCurveEditor::GetFrameEditVisibility

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 488 · prototype

```
EVisibility SCurveEditor::GetFrameEditVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132213)

<a id="sym-1141616"></a>

## SCurveEditor::GetInputEditEnabled

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 490 · prototype

```
bool SCurveEditor::GetInputEditEnabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132214)

<a id="sym-1141617"></a>

## SCurveEditor::CreateContextMenu

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 493 · prototype

```
void SCurveEditor::CreateContextMenu(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132295)

Комментарий исходника

```
Function to create context menu on mouse right click
```

<a id="sym-1141618"></a>

## SCurveEditor::OnCreateExternalCurveClicked

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 496 · prototype

```
void SCurveEditor::OnCreateExternalCurveClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132296)

Комментарий исходника

```
Callback function called when item is select in the context menu
```

<a id="sym-1141619"></a>

## SCurveEditor::OnShowCurveToggled

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 499 · prototype

```
void SCurveEditor::OnShowCurveToggled()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132297)

Комментарий исходника

```
Called when "Show Curves" is selected from the context menu
```

<a id="sym-1141620"></a>

## SCurveEditor::OnShowGradientToggled

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 502 · function

```
void SCurveEditor::OnShowGradientToggled()
```

AST · строки 502–502

```
502 Записывает в bIsGradientEditorVisible значение !bIsGradientEditorVisible
```

<a id="sym-1141621"></a>

## SCurveEditor::ComputeDesiredSize

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 508 · prototype

```
FVector2D SCurveEditor::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132206)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1141622"></a>

## SCurveEditor::PaintCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 511 · prototype

```
void SCurveEditor::PaintCurve(TSharedPtr<FCurveViewModel> CurveViewModel,const FGeometry & AllottedGeometry,FTrackScaleInfo & ScaleInfo,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects,const FWidgetStyle & InWidgetStyle,bool bAnyCurveViewModelsSelected) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132216)

Комментарий исходника

```
Paint a curve
```

<a id="sym-1141623"></a>

## SCurveEditor::PaintKeys

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 515 · prototype

```
void SCurveEditor::PaintKeys(TSharedPtr<FCurveViewModel> CurveViewModel,FTrackScaleInfo & ScaleInfo,FSlateWindowElementList & OutDrawElements,int32 LayerId,int32 SelectedLayerId,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects,const FWidgetStyle & InWidgetStyle,bool bAnyCurveViewModelsSelected) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132218)

Комментарий исходника

```
Paint the keys that make up a curve
```

<a id="sym-1141624"></a>

## SCurveEditor::PaintTangent

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 518 · prototype

```
void SCurveEditor::PaintTangent(TSharedPtr<FCurveViewModel> CurveViewModel,FTrackScaleInfo & ScaleInfo,FRichCurve * Curve,FKeyHandle KeyHandle,FVector2D KeyLocation,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects,int32 LayerToUse,const FWidgetStyle & InWidgetStyle,bool bTangentSelected,bool bIsArrivalSelected,bool bIsLeaveSelected,bool bAnyCurveViewModelsSelected) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132219)

Комментарий исходника

```
Paint the tangent for a key with cubic curves
```

<a id="sym-1141625"></a>

## SCurveEditor::PaintGridLines

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 522 · prototype

```
void SCurveEditor::PaintGridLines(const FGeometry & AllottedGeometry,FTrackScaleInfo & ScaleInfo,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132222)

Комментарий исходника

```
Paint Grid lines, these make it easier to visualize relative distance
```

<a id="sym-1141626"></a>

## SCurveEditor::PaintMarquee

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 525 · prototype

```
void SCurveEditor::PaintMarquee(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132223)

Комментарий исходника

```
Paints the marquee for selection
```

<a id="sym-1141627"></a>

## SCurveEditor::GetInputNumericEntryBoxDelta

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 528 · prototype

```
float SCurveEditor::GetInputNumericEntryBoxDelta() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132224)

Комментарий исходника

```
Gets the delta value for the input value numeric entry box.
```

<a id="sym-1141628"></a>

## SCurveEditor::GetOutputNumericEntryBoxDelta

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 531 · prototype

```
float SCurveEditor::GetOutputNumericEntryBoxDelta() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132225)

Комментарий исходника

```
Gets the delta value for the output value numeric entry box.
```

<a id="sym-1141629"></a>

## SCurveEditor::OnMouseButtonDown

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 535 · prototype

```
FReply SCurveEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132234)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1141630"></a>

## SCurveEditor::OnMouseButtonUp

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 536 · prototype

```
FReply SCurveEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132237)

<a id="sym-1141631"></a>

## SCurveEditor::OnMouseMove

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 537 · prototype

```
FReply SCurveEditor::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132239)

<a id="sym-1141632"></a>

## SCurveEditor::OnMouseWheel

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 538 · prototype

```
FReply SCurveEditor::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132241)

<a id="sym-1141633"></a>

## SCurveEditor::OnKeyDown

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 539 · prototype

```
FReply SCurveEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132243)

<a id="sym-1141634"></a>

## SCurveEditor::OnMouseCaptureLost

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 540 · prototype

```
void SCurveEditor::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132236)

<a id="sym-1141635"></a>

## SCurveEditor::TryStartDrag

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 544 · prototype

```
void SCurveEditor::TryStartDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132244)

Комментарий исходника

```
Attempts to start a drag operation when the mouse moves.
```

<a id="sym-1141636"></a>

## SCurveEditor::ProcessDrag

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 547 · prototype

```
void SCurveEditor::ProcessDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132247)

Комментарий исходника

```
Processes an ongoing drag operation when the mouse moves.
```

<a id="sym-1141637"></a>

## SCurveEditor::EndDrag

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 550 · prototype

```
void SCurveEditor::EndDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132248)

Комментарий исходника

```
Completes an ongoing drag operation on mouse up.
```

<a id="sym-1141638"></a>

## SCurveEditor::ProcessClick

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 553 · prototype

```
void SCurveEditor::ProcessClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132249)

Комментарий исходника

```
Handles a mouse click operation on mouse up.
```

<a id="sym-1141639"></a>

## SCurveEditor::SupportsKeyboardFocus

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 555 · function

```
bool SCurveEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–558

```
557 Возвращает true
```

<a id="sym-1141640"></a>

## SCurveEditor::ZoomView

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 561 · prototype

```
void SCurveEditor::ZoomView(FVector2D Delta)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132242)

Комментарий исходника

```
Zoom the view.
```

<a id="sym-1141641"></a>

## SCurveEditor::CreateLinesForSegment

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 564 · prototype

```
void SCurveEditor::CreateLinesForSegment(FRealCurve * Curve,ERichCurveInterpMode InterpMode,const TPair<float,float> & Key1_TimeValue,const TPair<float,float> & Key2_TimeValue,TArray<FVector2D> & Points,FTrackScaleInfo & ScaleInfo) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132217)

Комментарий исходника

```
Generates the line(s) for rendering between KeyIndex and the following key.
```

<a id="sym-1141642"></a>

## SCurveEditor::HitTestCurves

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 567 · prototype

```
TSharedPtr<FCurveViewModel> SCurveEditor::HitTestCurves(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132309)

Комментарий исходника

```
Detect if user is clicking on a curve
```

<a id="sym-1141643"></a>

## SCurveEditor::MoveTangents

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 570 · prototype

```
void SCurveEditor::MoveTangents(FTrackScaleInfo & ScaleInfo,FVector2D Delta)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132325)

Комментарий исходника

```
user is moving the tangents
```

<a id="sym-1141644"></a>

## SCurveEditor::CreateCurveSelectionWidget

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 575 · prototype

```
TSharedRef<SWidget> SCurveEditor::CreateCurveSelectionWidget() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132203)

Комментарий исходника

```
Construct widget that allows user to select which curve to edit if tthere are multiple
```

<a id="sym-1141645"></a>

## SCurveEditor::PushWarningMenu

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 578 · prototype

```
void SCurveEditor::PushWarningMenu(FVector2D Position,const FText & Message)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132204)

Комментарий исходника

```
Create context Menu for waring menu
```

<a id="sym-1141646"></a>

## SCurveEditor::PushKeyMenu

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 581 · prototype

```
void SCurveEditor::PushKeyMenu(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132205)

Комментарий исходника

```
Create context Menu for key interpolation settings
```

<a id="sym-1141647"></a>

## SCurveEditor::OnSelectInterpolationMode

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 584 · prototype

```
void SCurveEditor::OnSelectInterpolationMode(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132312)

Комментарий исходника

```
Called when the user selects the interpolation mode
```

<a id="sym-1141648"></a>

## SCurveEditor::IsInterpolationModeSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 586 · prototype

```
bool SCurveEditor::IsInterpolationModeSelected(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132313)

<a id="sym-1141649"></a>

## SCurveEditor::HasRichCurves

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 588 · prototype

```
bool SCurveEditor::HasRichCurves() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132314)

<a id="sym-1141650"></a>

## SCurveEditor::OnFlattenOrStraightenTangents

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 591 · prototype

```
void SCurveEditor::OnFlattenOrStraightenTangents(bool bFlattenTangents)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132315)

Комментарий исходника

```
Flatten or straighten tangents
```

<a id="sym-1141651"></a>

## SCurveEditor::OnBakeCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 594 · prototype

```
void SCurveEditor::OnBakeCurve()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132317)

Комментарий исходника

```
Called when user selects bake or reduce curve
```

<a id="sym-1141652"></a>

## SCurveEditor::OnBakeCurveSampleRateCommitted

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 595 · prototype

```
void SCurveEditor::OnBakeCurveSampleRateCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132318)

<a id="sym-1141653"></a>

## SCurveEditor::OnReduceCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 596 · prototype

```
void SCurveEditor::OnReduceCurve()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132319)

<a id="sym-1141654"></a>

## SCurveEditor::OnReduceCurveToleranceCommitted

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 597 · prototype

```
void SCurveEditor::OnReduceCurveToleranceCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132320)

<a id="sym-1141655"></a>

## SCurveEditor::OnSelectPreInfinityExtrap

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 600 · prototype

```
void SCurveEditor::OnSelectPreInfinityExtrap(ERichCurveExtrapolation Extrapolation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132321)

Комментарий исходника

```
Called when the user selects the extrapolation type
```

<a id="sym-1141656"></a>

## SCurveEditor::IsPreInfinityExtrapSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 601 · prototype

```
bool SCurveEditor::IsPreInfinityExtrapSelected(ERichCurveExtrapolation Extrapolation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132322)

<a id="sym-1141657"></a>

## SCurveEditor::OnSelectPostInfinityExtrap

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 602 · prototype

```
void SCurveEditor::OnSelectPostInfinityExtrap(ERichCurveExtrapolation Extrapolation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132323)

<a id="sym-1141658"></a>

## SCurveEditor::IsPostInfinityExtrapSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 603 · prototype

```
bool SCurveEditor::IsPostInfinityExtrapSelected(ERichCurveExtrapolation Extrapolation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132324)

<a id="sym-1141659"></a>

## SCurveEditor::BeginDragTransaction

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 606 · prototype

```
void SCurveEditor::BeginDragTransaction()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132329)

Комментарий исходника

```
Begin a transaction for dragging a key or tangent
```

<a id="sym-1141660"></a>

## SCurveEditor::EndDragTransaction

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 609 · prototype

```
void SCurveEditor::EndDragTransaction()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132330)

Комментарий исходника

```
End a transaction for dragging a key or tangent
```

<a id="sym-1141661"></a>

## SCurveEditor::CalcGridLineStepDistancePow2

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 612 · prototype

```
float SCurveEditor::CalcGridLineStepDistancePow2(double RawValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132220)

Комментарий исходника

```
Calculate the distance between grid lines: determines next lowest power of 2, works with fractional numbers
```

<a id="sym-1141662"></a>

## SCurveEditor::UndoAction

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 615 · prototype

```
void SCurveEditor::UndoAction()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132332)

Комментарий исходника

```
Perform undo
```

<a id="sym-1141663"></a>

## SCurveEditor::RedoAction

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 617 · prototype

```
void SCurveEditor::RedoAction()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132333)

Комментарий исходника

```
Perform redo
```

<a id="sym-1141664"></a>

## SCurveEditor::RefreshDetailsView

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 620 · prototype

```
void SCurveEditor::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132334)

Комментарий исходника

```
Refresh the Details View and respawn this widget when Curve Data goes stale
```

<a id="sym-1141665"></a>

## SCurveEditor::PostUndo

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 623 · prototype

```
void SCurveEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132339)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1141666"></a>

## SCurveEditor::PostRedo

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 624 · function

```
void SCurveEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 624–624

```
624 Вызывает PostUndo(bSuccess)
```

<a id="sym-1141667"></a>

## SCurveEditor::AreCurvesVisible

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 627 · function

```
bool SCurveEditor::AreCurvesVisible() const
```

AST · строки 627–627

```
627 Возвращает bAlwaysDisplayColorCurves || bAreCurvesVisible.Get()
```

<a id="sym-1141668"></a>

## SCurveEditor::IsGradientEditorVisible

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 628 · function

```
bool SCurveEditor::IsGradientEditorVisible() const
```

AST · строки 628–628

```
628 Возвращает !bAlwaysHideGradientEditor && bIsGradientEditorVisible
```

<a id="sym-1141669"></a>

## SCurveEditor::IsLinearColorCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 629 · prototype

```
bool SCurveEditor::IsLinearColorCurve() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132340)

<a id="sym-1141670"></a>

## SCurveEditor::IsCurveSelectable

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 631 · prototype

```
bool SCurveEditor::IsCurveSelectable(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132310)

<a id="sym-1141671"></a>

## SCurveEditor::SnapLocation

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 633 · prototype

```
FVector2D SCurveEditor::SnapLocation(FVector2D InLocation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132341)

<a id="sym-1141672"></a>

## SCurveEditor::GetIsCurveVisibleToolTip

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 635 · prototype

```
FText SCurveEditor::GetIsCurveVisibleToolTip(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132191)

<a id="sym-1141673"></a>

## SCurveEditor::IsCurveVisible

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 636 · prototype

```
ECheckBoxState SCurveEditor::IsCurveVisible(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132192)

<a id="sym-1141674"></a>

## SCurveEditor::OnCurveIsVisibleChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 637 · prototype

```
void SCurveEditor::OnCurveIsVisibleChanged(ECheckBoxState NewCheckboxState,TSharedPtr<FCurveViewModel> CurveViewModel)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132193)

<a id="sym-1141675"></a>

## SCurveEditor::GetIsCurveLockedToolTip

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 639 · prototype

```
FText SCurveEditor::GetIsCurveLockedToolTip(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132194)

<a id="sym-1141676"></a>

## SCurveEditor::IsCurveLocked

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 640 · prototype

```
ECheckBoxState SCurveEditor::IsCurveLocked(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132195)

<a id="sym-1141677"></a>

## SCurveEditor::OnCurveIsLockedChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 641 · prototype

```
void SCurveEditor::OnCurveIsLockedChanged(ECheckBoxState NewCheckboxState,TSharedPtr<FCurveViewModel> CurveViewModel)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132196)

<a id="sym-1141678"></a>

## SCurveEditor::RemoveCurveKeysFromSelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 643 · prototype

```
void SCurveEditor::RemoveCurveKeysFromSelection(TSharedPtr<FCurveViewModel> CurveViewModel)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132197)

<a id="sym-1141679"></a>

## SCurveEditor::GetCurveToolTipNameText

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 645 · prototype

```
FText SCurveEditor::GetCurveToolTipNameText() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132198)

<a id="sym-1141680"></a>

## SCurveEditor::GetCurveToolTipInputText

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 646 · prototype

```
FText SCurveEditor::GetCurveToolTipInputText() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132199)

<a id="sym-1141681"></a>

## SCurveEditor::GetCurveToolTipOutputText

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 647 · prototype

```
FText SCurveEditor::GetCurveToolTipOutputText() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132200)

<a id="sym-1141682"></a>

## SCurveEditor::GetInputAxisName

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 649 · prototype

```
FText SCurveEditor::GetInputAxisName() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132201)

<a id="sym-1141683"></a>

## SCurveEditor::UpdateCurveToolTip

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 651 · prototype

```
void SCurveEditor::UpdateCurveToolTip(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132240)

<a id="sym-1141684"></a>

## SCurveEditor::GetViewModelForCurve

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 653 · prototype

```
TSharedPtr<FCurveViewModel> SCurveEditor::GetViewModelForCurve(FRealCurve * InCurve)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132342)

<a id="sym-1141685"></a>

## SCurveEditor::OnObjectPropertyChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 655 · prototype

```
void SCurveEditor::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132336)

<a id="sym-1141686"></a>

## SCurveEditor::OnRootPropertyChanged

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 656 · prototype

```
void SCurveEditor::OnRootPropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132337)

<a id="sym-1141687"></a>

## SCurveEditor::HandlePackageReloaded

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 658 · prototype

```
void SCurveEditor::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132338)

<a id="sym-1141688"></a>

## SCurveEditor::SetDefaultOutput

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 663 · prototype

```
void SCurveEditor::SetDefaultOutput(const float MinZoomRange)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132286)

Комментарий исходника

```
Set Default output values when range is too small *
```

<a id="sym-1141689"></a>

## SCurveEditor::GetTimeStep

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 665 · prototype

```
float SCurveEditor::GetTimeStep(FTrackScaleInfo & ScaleInfo) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132221)

Комментарий исходника

```
Get Time Step for vertical line drawing *
```

<a id="sym-1141690"></a>

## SCurveEditor::OnPaint

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 668 · prototype

```
int32 SCurveEditor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132215)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1141691"></a>

## SCurveEditor::SetInputMinMax

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 672 · prototype

```
void SCurveEditor::SetInputMinMax(float NewMin,float NewMax)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132303)

Комментарий исходника

```
Update view range
```

<a id="sym-1141692"></a>

## SCurveEditor::SetOutputMinMax

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 673 · prototype

```
void SCurveEditor::SetOutputMinMax(float NewMin,float NewMax)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132304)

<a id="sym-1141693"></a>

## SCurveEditor::GetSettings

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 676 · function

```
UCurveEditorSettings * SCurveEditor::GetSettings() const
```

AST · строки 676–676

```
676 Возвращает Settings
```

<a id="sym-1141694"></a>

## SCurveEditor::EmptyAllCurveViewModels

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 679 · prototype

```
void SCurveEditor::EmptyAllCurveViewModels()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132305)

Комментарий исходника

```
Empty all the curve view models
```

<a id="sym-1141695"></a>

## SCurveEditor::ClearSelectedCurveViewModels

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 682 · prototype

```
void SCurveEditor::ClearSelectedCurveViewModels()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132306)

Комментарий исходника

```
Clear the selected curve view models
```

<a id="sym-1141696"></a>

## SCurveEditor::SetSelectedCurveViewModel

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 685 · prototype

```
void SCurveEditor::SetSelectedCurveViewModel(FRealCurve * Curve)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132307)

Комментарий исходника

```
Set the selected curve view model that matches the rich curve
```

<a id="sym-1141697"></a>

## SCurveEditor::AnyCurveViewModelsSelected

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 688 · prototype

```
bool SCurveEditor::AnyCurveViewModelsSelected() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132308)

Комментарий исходника

```
Return whether any curve view models are selected
```

<a id="sym-1141698"></a>

## SCurveEditor::ValidateSelection

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 691 · prototype

```
void SCurveEditor::ValidateSelection()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132281)

Комментарий исходника

```
Ensure that selected keys and tangents are still valid
```

<a id="sym-1141699"></a>

## SCurveEditor::GenericTextEntryModeless

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 694 · prototype

```
void SCurveEditor::GenericTextEntryModeless(const FText & DialogText,const FText & DefaultText,FOnTextCommitted OnTextComitted)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132343)

Комментарий исходника

```
Modeless Version of the String Entry Box
```

<a id="sym-1141700"></a>

## SCurveEditor::CloseEntryPopupMenu

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 697 · prototype

```
void SCurveEditor::CloseEntryPopupMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132344)

Комментарий исходника

```
Closes the popup created by GenericTextEntryModeless
```

<a id="sym-1141701"></a>

## SCurveEditor::TimeToFrame

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 700 · prototype

```
int32 SCurveEditor::TimeToFrame(float InTime) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132345)

Комментарий исходника

```
Convert time to frames and vice versa
```

<a id="sym-1141702"></a>

## SCurveEditor::FrameToTime

Source/Editor/UnrealEd/Public/SCurveEditor.h, строка 701 · prototype

```
float SCurveEditor::FrameToTime(int32 InFrame) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132346)

<a id="sym-1141703"></a>

## SEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 31 · function

```
SEditorViewport::SLATE_BEGIN_ARGS(SEditorViewport)
```

AST · строки 31–33

```
32 Инициализирует — : _ViewportSize(SViewport::FArguments::GetDefaultViewportSize())
33 Пустое тело функции.
```

<a id="sym-1141704"></a>

## SEditorViewport::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 34 · prototype

```
SEditorViewport::SLATE_ATTRIBUTE(FVector2D,ViewportSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1141705"></a>

## SEditorViewport::SEditorViewport

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 37 · prototype

```
SLATE_END_ARGS () SEditorViewport::SEditorViewport()
```

Реализация для этой записи пока не установлена.

<a id="sym-1141706"></a>

## SEditorViewport::~SEditorViewport

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 38 · prototype

```
SEditorViewport::~SEditorViewport()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132384)

<a id="sym-1141707"></a>

## SEditorViewport::Construct

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 40 · prototype

```
void SEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132385)

<a id="sym-1141708"></a>

## SEditorViewport::OnKeyDown

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 42 · prototype

```
FReply SEditorViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132388)

<a id="sym-1141709"></a>

## SEditorViewport::SupportsKeyboardFocus

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 43 · prototype

```
bool SEditorViewport::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132389)

<a id="sym-1141710"></a>

## SEditorViewport::OnFocusReceived

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 44 · prototype

```
FReply SEditorViewport::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132390)

<a id="sym-1141711"></a>

## SEditorViewport::Tick

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 45 · prototype

```
void SEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132391)

<a id="sym-1141712"></a>

## SEditorViewport::IsRealtime

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 50 · prototype

```
bool SEditorViewport::IsRealtime() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132418)

Комментарий исходника

```
@return True if the viewport is being updated in realtime
```

<a id="sym-1141713"></a>

## SEditorViewport::IsVisible

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 53 · prototype

```
bool SEditorViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132419)

Комментарий исходника

```
@return True if the viewport is currently visible
```

<a id="sym-1141714"></a>

## SEditorViewport::Invalidate

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 59 · prototype

```
void SEditorViewport::Invalidate()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132417)

Комментарий исходника

```
Invalidates the viewport to ensure it is redrawn during the next tick. 
This is implied every frame while the viewport IsRealtime().
```

<a id="sym-1141715"></a>

## SEditorViewport::OnToggleRealtime

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 62 · prototype

```
void SEditorViewport::OnToggleRealtime()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132406)

Комментарий исходника

```
Toggles realtime on/off for the viewport. Slate tick/paint is ensured when realtime is on.
```

<a id="sym-1141716"></a>

## SEditorViewport::SetRenderDirectlyToWindow

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 69 · prototype

```
void SEditorViewport::SetRenderDirectlyToWindow(const bool bInRenderDirectlyToWindow)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132408)

Комментарий исходника

```
Sets whether this viewport can render directly to the back buffer.  Advanced use only

@param	bInRenderDirectlyToWindow	Whether we should be able to render to the back buffer
```

<a id="sym-1141717"></a>

## SEditorViewport::EnableStereoRendering

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 76 · prototype

```
void SEditorViewport::EnableStereoRendering(const bool bInEnableStereoRendering)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132409)

Комментарий исходника

```
Sets whether stereo rendering is allowed for this viewport.  Advanced use only

@param	bInEnableStereoRendering	Whether stereo rendering should be allowed for this viewport
```

<a id="sym-1141718"></a>

## SEditorViewport::IsCoordSystemActive

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 81 · prototype

```
bool SEditorViewport::IsCoordSystemActive(ECoordSystem CoordSystem) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132434)

Комментарий исходника

```
@return true if the specified coordinate system the active one active
```

<a id="sym-1141719"></a>

## SEditorViewport::OnCycleCoordinateSystem

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 86 · prototype

```
void SEditorViewport::OnCycleCoordinateSystem()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132436)

Комментарий исходника

```
Cycles between world and local coordinate systems
```

<a id="sym-1141720"></a>

## SEditorViewport::GetCommandList

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 89 · function

```
const TSharedPtr<FUICommandList> SEditorViewport::GetCommandList() const
```

AST · строки 89–89

```
89 Возвращает CommandList
```

<a id="sym-1141721"></a>

## SEditorViewport::GetViewportClient

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 91 · function

```
TSharedPtr<FEditorViewportClient> SEditorViewport::GetViewportClient() const
```

AST · строки 91–91

```
91 Возвращает Client
```

<a id="sym-1141722"></a>

## SEditorViewport::GetSceneViewport

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 96 · function

```
TSharedPtr<FSceneViewport> SEditorViewport::GetSceneViewport()
```

AST · строки 96–96

```
96 Возвращает SceneViewport
```

<a id="sym-1141723"></a>

## SEditorViewport::AddOverlayWidget

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 99 · prototype

```
void SEditorViewport::AddOverlayWidget(TSharedRef<SWidget> OverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132392)

Комментарий исходника

```
Adds a widget overlaid over the viewport
```

<a id="sym-1141724"></a>

## SEditorViewport::RemoveOverlayWidget

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 102 · prototype

```
void SEditorViewport::RemoveOverlayWidget(TSharedRef<SWidget> OverlaidWidget)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132393)

Комментарий исходника

```
Removes a widget that was previously overlaid on to this viewport
```

<a id="sym-1141725"></a>

## SEditorViewport::GetTransformToolbarVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 107 · prototype

```
EVisibility SEditorViewport::GetTransformToolbarVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132422)

Комментарий исходника

```
Controls the visibility of the widget transform toolbar, if there is an associated toolbar
```

<a id="sym-1141726"></a>

## SEditorViewport::BuildFixedEV100Menu

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 110 · prototype

```
TSharedRef<SWidget> SEditorViewport::BuildFixedEV100Menu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132423)

Комментарий исходника

```
Build the exposure menu using EV100 settings
```

<a id="sym-1141727"></a>

## SEditorViewport::BuildWireframeMenu

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 113 · prototype

```
TSharedRef<SWidget> SEditorViewport::BuildWireframeMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132424)

Комментарий исходника

```
Build the slider to adjust wireframe opacity
```

<a id="sym-1141728"></a>

## SEditorViewport::ToggleInViewportContextMenu

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 118 · function

```
void SEditorViewport::ToggleInViewportContextMenu()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1141729"></a>

## SEditorViewport::HideInViewportContextMenu

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 119 · function

```
void SEditorViewport::HideInViewportContextMenu()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1141730"></a>

## SEditorViewport::UpdateInViewportMenuLocation

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 120 · prototype

```
void SEditorViewport::UpdateInViewportMenuLocation(const FVector2D InLocation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132425)

<a id="sym-1141731"></a>

## SEditorViewport::CanToggleInViewportContextMenu

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 121 · function

```
bool SEditorViewport::CanToggleInViewportContextMenu()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1141732"></a>

## SEditorViewport::IsPreviewingScreenPercentage

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 123 · prototype

```
bool SEditorViewport::IsPreviewingScreenPercentage() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132455)

<a id="sym-1141733"></a>

## SEditorViewport::TogglePreviewingScreenPercentage

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 124 · prototype

```
void SEditorViewport::TogglePreviewingScreenPercentage()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132456)

<a id="sym-1141734"></a>

## SEditorViewport::OnOpenViewportPerformanceProjectSettings

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 125 · prototype

```
void SEditorViewport::OnOpenViewportPerformanceProjectSettings()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132457)

<a id="sym-1141735"></a>

## SEditorViewport::OnOpenViewportPerformanceEditorPreferences

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 126 · prototype

```
void SEditorViewport::OnOpenViewportPerformanceEditorPreferences()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132458)

<a id="sym-1141736"></a>

## SEditorViewport::GetPreviewProfileController

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 128 · prototype

```
TSharedPtr<IPreviewProfileController> SEditorViewport::GetPreviewProfileController()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132459)

<a id="sym-1141737"></a>

## SEditorViewport::MarkLegacyToolbarChildAsAutomaticallyUpgradable

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 134 · prototype

```
void SEditorViewport::MarkLegacyToolbarChildAsAutomaticallyUpgradable(const TSharedRef<SWidget> & ExpectedChild)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132460)

Комментарий исходника

```
A legacy patch built to allow SCommonEditorViewportToolbarBase to automatically switch to the new viewport style.
This function will go away in the future.
```

<a id="sym-1141738"></a>

## SEditorViewport::GetCurrentFeatureLevelPreviewText

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 142 · prototype

```
FText SEditorViewport::GetCurrentFeatureLevelPreviewText(bool bDrawOnlyLabel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132468)

Комментарий исходника

```
Called to get the shader platform preview text
```

<a id="sym-1141739"></a>

## SEditorViewport::GetCurrentShaderPlatformPreviewText

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 143 · prototype

```
FText SEditorViewport::GetCurrentShaderPlatformPreviewText(bool bDrawOnlyLabel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132469)

<a id="sym-1141740"></a>

## SEditorViewport::GetShaderPlatformHelper

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 146 · prototype

```
EShaderPlatform SEditorViewport::GetShaderPlatformHelper(const ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132463)

Комментарий исходника

```
Helper function that, for some FeatureLevel argument, will retrieve the required shader platform
```

<a id="sym-1141741"></a>

## SEditorViewport::GetCurrentFeatureLevelPreviewTextVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 151 · prototype

```
EVisibility SEditorViewport::GetCurrentFeatureLevelPreviewTextVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132466)

Комментарий исходника

```
@return The visibility of the current shader platform preview text display
```

<a id="sym-1141742"></a>

## SEditorViewport::GetCurrentShaderPlatformPreviewTextVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 152 · prototype

```
EVisibility SEditorViewport::GetCurrentShaderPlatformPreviewTextVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132467)

<a id="sym-1141743"></a>

## SEditorViewport::CanToggleRealtime

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 155 · prototype

```
bool SEditorViewport::CanToggleRealtime() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132407)

Комментарий исходника

```
@return true if realtime can be toggled (it cannot be toggled directly if there is an override in place)
```

<a id="sym-1141744"></a>

## SEditorViewport::BuildFeatureLevelWidget

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 159 · prototype

```
TSharedRef<SWidget> SEditorViewport::BuildFeatureLevelWidget() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132464)

Комментарий исходника

```
call this function to build a 'text' widget that can display the current Shader Platform
```

<a id="sym-1141745"></a>

## SEditorViewport::BuildShaderPlatformWidget

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 160 · prototype

```
TSharedRef<SWidget> SEditorViewport::BuildShaderPlatformWidget() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132465)

<a id="sym-1141746"></a>

## SEditorViewport::OnGetFixedEV100Value

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 166 · prototype

```
float SEditorViewport::OnGetFixedEV100Value() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132426)

Комментарий исходника

```
Called by the fixed EV100 slider to get the fixed EV100 value
```

<a id="sym-1141747"></a>

## SEditorViewport::OnFixedEV100ValueChanged

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 169 · prototype

```
void SEditorViewport::OnFixedEV100ValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132428)

Комментарий исходника

```
Called when fixed EV100 slider is adjusted
```

<a id="sym-1141748"></a>

## SEditorViewport::IsFixedEV100Enabled

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 172 · prototype

```
bool SEditorViewport::IsFixedEV100Enabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132427)

Комментарий исходника

```
Called to know whether the fixed EV100 slider is enabled.
```

<a id="sym-1141749"></a>

## SEditorViewport::OnWireframeOpacityChanged

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 175 · prototype

```
void SEditorViewport::OnWireframeOpacityChanged(float Opacity)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132429)

Комментарий исходника

```
Adjustable wireframe opacity
```

<a id="sym-1141750"></a>

## SEditorViewport::OnGetWireframeOpacity

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 176 · prototype

```
float SEditorViewport::OnGetWireframeOpacity() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132430)

<a id="sym-1141751"></a>

## SEditorViewport::MakeEditorViewportClient

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 178 · prototype

```
TSharedRef<FEditorViewportClient> SEditorViewport::MakeEditorViewportClient()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1141752"></a>

## SEditorViewport::BuildViewportToolbar

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 181 · function

```
TSharedPtr<SWidget> SEditorViewport::BuildViewportToolbar()
```

AST · строки 181–181

```
181 Возвращает TSharedPtr<SWidget>(nullptr)
```

<a id="sym-1141753"></a>

## SEditorViewport::MakeViewportToolbar

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 185 · function

```
TSharedPtr<SWidget> SEditorViewport::MakeViewportToolbar()
```

AST · строки 185–185

```
185 Возвращает TSharedPtr<SWidget>(nullptr)
```

<a id="sym-1141754"></a>

## SEditorViewport::PopulateViewportOverlays

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 188 · function

```
void SEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1141755"></a>

## SEditorViewport::CreatePreviewProfileController

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 190 · function

```
TSharedPtr<IPreviewProfileController> SEditorViewport::CreatePreviewProfileController()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 190–190

```
190 Возвращает nullptr
```

<a id="sym-1141756"></a>

## SEditorViewport::BindCommands

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 192 · prototype

```
void SEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132394)

<a id="sym-1141757"></a>

## SEditorViewport::BindShowCommands

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 193 · prototype

```
void SEditorViewport::BindShowCommands(FUICommandList & OutCommandList)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132395)

<a id="sym-1141758"></a>

## SEditorViewport::OnGetViewportBorderBrush

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 194 · function

```
const FSlateBrush * SEditorViewport::OnGetViewportBorderBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–194

```
194 Возвращает nullptr
```

<a id="sym-1141759"></a>

## SEditorViewport::OnGetViewportBorderColorAndOpacity

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 195 · function

```
FSlateColor SEditorViewport::OnGetViewportBorderColorAndOpacity() const
```

AST · строки 195–195

```
195 Возвращает FLinearColor::Black
```

<a id="sym-1141760"></a>

## SEditorViewport::OnGetViewportContentVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 200 · prototype

```
EVisibility SEditorViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132396)

Комментарий исходника

```
@return The visibility of widgets in the viewport (e.g, menus).  Note this is not the visibility of the scene rendered in the viewport
```

<a id="sym-1141761"></a>

## SEditorViewport::OnGetFocusedViewportIndicatorVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 205 · function

```
EVisibility SEditorViewport::OnGetFocusedViewportIndicatorVisibility() const
```

AST · строки 205–205

```
205 Возвращает EVisibility::Collapsed
```

<a id="sym-1141762"></a>

## SEditorViewport::OnToggleStats

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 208 · prototype

```
void SEditorViewport::OnToggleStats()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132410)

Комментарий исходника

```
UI Command delegate bindings
```

<a id="sym-1141763"></a>

## SEditorViewport::ToggleStatCommand

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 215 · prototype

```
void SEditorViewport::ToggleStatCommand(FString CommandName)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132411)

Комментарий исходника

```
Toggles Stat command visibility in this viewport

@param CommandName				Name of the command
```

<a id="sym-1141764"></a>

## SEditorViewport::IsStatCommandVisible

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 222 · prototype

```
bool SEditorViewport::IsStatCommandVisible(FString CommandName) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132412)

Комментарий исходника

```
Checks if Stat command is visible in this viewport

@param CommandName				Name of the command
```

<a id="sym-1141765"></a>

## SEditorViewport::ToggleShowFlag

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 229 · prototype

```
void SEditorViewport::ToggleShowFlag(uint32 EngineShowFlagIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132413)

Комментарий исходника

```
Toggles a show flag in this viewport

@param EngineShowFlagIndex	the ID to toggle
```

<a id="sym-1141766"></a>

## SEditorViewport::IsShowFlagEnabled

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 237 · prototype

```
bool SEditorViewport::IsShowFlagEnabled(uint32 EngineShowFlagIndex) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132414)

Комментарий исходника

```
Checks if a show flag is enabled in this viewport

@param EngineShowFlagIndex	the ID to check
@return true if the show flag is enabled, false otherwise
```

<a id="sym-1141767"></a>

## SEditorViewport::ChangeExposureSetting

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 240 · prototype

```
void SEditorViewport::ChangeExposureSetting()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132415)

Комментарий исходника

```
Changes the auto exposure setting for this viewport
```

<a id="sym-1141768"></a>

## SEditorViewport::IsExposureSettingSelected

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 243 · prototype

```
bool SEditorViewport::IsExposureSettingSelected() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132416)

Комментарий исходника

```
Checks if auto exposure setting is selected
```

<a id="sym-1141769"></a>

## SEditorViewport::OnScreenCapture

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 245 · prototype

```
void SEditorViewport::OnScreenCapture()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132420)

<a id="sym-1141770"></a>

## SEditorViewport::OnScreenCaptureForProjectThumbnail

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 246 · prototype

```
void SEditorViewport::OnScreenCaptureForProjectThumbnail()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132421)

<a id="sym-1141771"></a>

## SEditorViewport::DoesAllowScreenCapture

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 247 · function

```
bool SEditorViewport::DoesAllowScreenCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 247–247

```
247 Возвращает true
```

<a id="sym-1141772"></a>

## SEditorViewport::OnIncrementPositionGridSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 252 · function

```
void SEditorViewport::OnIncrementPositionGridSize()
```

Границы Ctags · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1141773"></a>

## SEditorViewport::OnDecrementPositionGridSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 253 · function

```
void SEditorViewport::OnDecrementPositionGridSize()
```

Границы Ctags · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1141774"></a>

## SEditorViewport::OnIncrementRotationGridSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 254 · function

```
void SEditorViewport::OnIncrementRotationGridSize()
```

Границы Ctags · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1141775"></a>

## SEditorViewport::OnDecrementRotationGridSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 255 · function

```
void SEditorViewport::OnDecrementRotationGridSize()
```

Границы Ctags · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1141776"></a>

## SEditorViewport::IsWidgetModeActive

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 260 · prototype

```
bool SEditorViewport::IsWidgetModeActive(UE::Widget::EWidgetMode Mode) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132431)

Комментарий исходника

```
@return true if the specified widget mode is active
```

<a id="sym-1141777"></a>

## SEditorViewport::IsTranslateRotateModeVisible

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 265 · prototype

```
bool SEditorViewport::IsTranslateRotateModeVisible() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132432)

Комментарий исходника

```
@return true if the translate/rotate mode widget is visible
```

<a id="sym-1141778"></a>

## SEditorViewport::Is2DModeVisible

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 270 · prototype

```
bool SEditorViewport::Is2DModeVisible() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132433)

Комментарий исходника

```
@return true if the 2d mode widget is visible
```

<a id="sym-1141779"></a>

## SEditorViewport::OnCycleWidgetMode

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 275 · prototype

```
void SEditorViewport::OnCycleWidgetMode()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132435)

Комментарий исходника

```
Moves between widget modes
```

<a id="sym-1141780"></a>

## SEditorViewport::OnIncreaseGizmoSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 280 · prototype

```
void SEditorViewport::OnIncreaseGizmoSize()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132437)

Комментарий исходника

```
Manipulate gizmo size
```

<a id="sym-1141781"></a>

## SEditorViewport::OnDecreaseGizmoSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 281 · prototype

```
void SEditorViewport::OnDecreaseGizmoSize()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132438)

<a id="sym-1141782"></a>

## SEditorViewport::OnResetGizmoSize

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 282 · prototype

```
void SEditorViewport::OnResetGizmoSize()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132439)

<a id="sym-1141783"></a>

## SEditorViewport::OnFocusViewportToSelection

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 287 · function

```
void SEditorViewport::OnFocusViewportToSelection()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1141784"></a>

## SEditorViewport::GetWorld

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 290 · prototype

```
UWorld * SEditorViewport::GetWorld() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132444)

Комментарий исходника

```
Gets the world this viewport is for
```

<a id="sym-1141785"></a>

## SEditorViewport::OnRegisterViewportInteractions

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 297 · function

```
void SEditorViewport::OnRegisterViewportInteractions(UViewportInteractionsBehaviorSource * InBehaviorSource)
```

AST · строки 297–299

```
298 Пустое тело функции.
```

<a id="sym-1141786"></a>

## SEditorViewport::GetModeManagerInteractiveToolsContext

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 305 · function

```
UModeManagerInteractiveToolsContext * SEditorViewport::GetModeManagerInteractiveToolsContext()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 305–308

```
307 Возвращает nullptr
```

<a id="sym-1141787"></a>

## SEditorViewport::OnToggleSurfaceSnap

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 313 · prototype

```
void SEditorViewport::OnToggleSurfaceSnap()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132445)

Комментарий исходника

```
Called when surface snapping has been enabled/disabled
```

<a id="sym-1141788"></a>

## SEditorViewport::OnIsSurfaceSnapEnabled

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 318 · prototype

```
bool SEditorViewport::OnIsSurfaceSnapEnabled()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132446)

Комментарий исходника

```
Called to test whether surface snapping is enabled or not
```

<a id="sym-1141789"></a>

## SEditorViewport::OnToggleRotateToSurfaceNormal

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 323 · prototype

```
void SEditorViewport::OnToggleRotateToSurfaceNormal()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132447)

Комментарий исходника

```
Called when rotation matching surface normal has been enabled/disabled
```

<a id="sym-1141790"></a>

## SEditorViewport::IsRotateToSurfaceNormalEnabled

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 328 · prototype

```
bool SEditorViewport::IsRotateToSurfaceNormalEnabled()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132448)

Комментарий исходника

```
Called to test whether rotation matching surface normal is enabled or not
```

<a id="sym-1141791"></a>

## SEditorViewport::OnToggleDistanceBasedCameraSpeed

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 333 · prototype

```
void SEditorViewport::OnToggleDistanceBasedCameraSpeed()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132449)

Комментарий исходника

```
Called to enable/disable distance-based perspective camera speed scaling
```

<a id="sym-1141792"></a>

## SEditorViewport::IsDistanceBasedCameraSpeedEnabled

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 338 · prototype

```
bool SEditorViewport::IsDistanceBasedCameraSpeedEnabled()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132450)

Комментарий исходника

```
Called to test whether distance-based perspective camera speed scaling is enabled
```

<a id="sym-1141793"></a>

## SEditorViewport::CreateViewportIndicatorWidget

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 344 · prototype

```
TSharedPtr<SWidget> SEditorViewport::CreateViewportIndicatorWidget(const TAttribute<EVisibility> & InVisibility)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132451)

Комментарий исходника

```
Creates a widget showing whether the viewport is active or not
@param InVisibility visibility attribute, can be used to dynamically hide the widget
```

<a id="sym-1141794"></a>

## SEditorViewport::SetAspectRatio

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 346 · prototype

```
void SEditorViewport::SetAspectRatio(float AspectRatioIn)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132452)

<a id="sym-1141795"></a>

## SEditorViewport::SetUsePlatformAspectRatio

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 347 · prototype

```
void SEditorViewport::SetUsePlatformAspectRatio()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132453)

<a id="sym-1141796"></a>

## SEditorViewport::UnsetAspectRatio

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 348 · prototype

```
void SEditorViewport::UnsetAspectRatio()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132454)

<a id="sym-1141797"></a>

## SEditorViewport::EnsureTick

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 383 · prototype

```
EActiveTimerReturnType SEditorViewport::EnsureTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132461)

Комментарий исходника

```
Ensures a Slate tick/paint pass when the viewport is realtime or was invalidated this frame
```

<a id="sym-1141798"></a>

## SEditorViewport::GetActiveBorderVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 386 · prototype

```
EVisibility SEditorViewport::GetActiveBorderVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132462)

Комментарий исходника

```
Gets the visibility of the active viewport border
```

<a id="sym-1141799"></a>

## SEditorViewport::OnFocusAndClipViewportToSelection

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 389 · prototype

```
void SEditorViewport::OnFocusAndClipViewportToSelection()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132397)

Комментарий исходника

```
Called when the user wants to focus the viewport to the current selection and clip the near plane to the bounds of that selection
```

<a id="sym-1141800"></a>

## SEditorViewport::BuildViewportDepthBar

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 394 · prototype

```
TSharedPtr<SWidget> SEditorViewport::BuildViewportDepthBar()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132440)

Комментарий исходника

```
Creates the viewport depth bar and any containing widgets
```

<a id="sym-1141801"></a>

## SEditorViewport::OnToggleUseDepthBar

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 399 · prototype

```
void SEditorViewport::OnToggleUseDepthBar()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132441)

Комментарий исходника

```
Called when enabling or disabling the depth bar.
```

<a id="sym-1141802"></a>

## SEditorViewport::CanUseDepthBar

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 404 · prototype

```
bool SEditorViewport::CanUseDepthBar() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132442)

Комментарий исходника

```
@return True if the depth bar can be enabled.
```

<a id="sym-1141803"></a>

## SEditorViewport::IsDepthBarActive

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 409 · prototype

```
bool SEditorViewport::IsDepthBarActive() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132443)

Комментарий исходника

```
@return True if the depth bar is active
```

<a id="sym-1141804"></a>

## SEditorViewport::OnGetDepthBarVisibility

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 412 · prototype

```
EVisibility SEditorViewport::OnGetDepthBarVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132398)

Комментарий исходника

```
@return The visibility of the viewport depth bar.
```

<a id="sym-1141805"></a>

## SEditorViewport::GetDepthBarMode

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 416 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS SDepthBar::EMode SEditorViewport::GetDepthBarMode() const
```

Комментарий исходника

```
@return The current mode of the depth bar.
```

<a id="sym-1141806"></a>

## SEditorViewport::GetDepthBarSpace

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 419 · prototype

```
TOptional<SDepthBar::FDepthSpace> SEditorViewport::GetDepthBarSpace() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132400)

Комментарий исходника

```
@return The current depth space of the depth bar.
```

<a id="sym-1141807"></a>

## SEditorViewport::GetDepthBarNearPlane

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 423 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS TOptional<double> SEditorViewport::GetDepthBarNearPlane() const
```

Комментарий исходника

```
@return The current near plane for the depth bar.
```

<a id="sym-1141808"></a>

## SEditorViewport::GetDepthBarFarPlane

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 426 · prototype

```
TOptional<double> SEditorViewport::GetDepthBarFarPlane() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132402)

Комментарий исходника

```
@return The current near plane for the depth bar.
```

<a id="sym-1141809"></a>

## SEditorViewport::OnDepthBarNearPlaneChanged

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 429 · prototype

```
void SEditorViewport::OnDepthBarNearPlaneChanged(const TOptional<double> & InNearPlane)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132403)

Комментарий исходника

```
Called to change the depth bar near plane.
```

<a id="sym-1141810"></a>

## SEditorViewport::OnDepthBarFarPlaneChanged

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 432 · prototype

```
void SEditorViewport::OnDepthBarFarPlaneChanged(const TOptional<double> & InFarPlane)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132404)

Комментарий исходника

```
Called to change the depth bar far plane.
```

<a id="sym-1141811"></a>

## SEditorViewport::DismissDepthBar

Source/Editor/UnrealEd/Public/SEditorViewport.h, строка 435 · prototype

```
void SEditorViewport::DismissDepthBar()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132405)

Комментарий исходника

```
Reset the depth bar back to the default state.
```

<a id="sym-1141812"></a>

## SEditorViewportToolBarButton::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SEditorViewportToolBarButton.h, строка 34 · function

```
SEditorViewportToolBarButton::SLATE_BEGIN_ARGS(SEditorViewportToolBarButton)
```

AST · строки 34–39

```
35 Инициализирует — : _ButtonType(EUserInterfaceActionType::Button) , _ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar").ButtonStyle) , _CheckBoxStyle(&FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar").ToggleButton) , _IsChecked(false)
39 Пустое тело функции.
```

<a id="sym-1141813"></a>

## SEditorViewportToolBarButton::SLATE_EVENT

Source/Editor/UnrealEd/Public/SEditorViewportToolBarButton.h, строка 42 · prototype

```
SEditorViewportToolBarButton::SLATE_EVENT(FOnClicked,OnClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the button is clicked
```

<a id="sym-1141814"></a>

## SEditorViewportToolBarButton::OnCheckStateChanged

Source/Editor/UnrealEd/Public/SEditorViewportToolBarButton.h, строка 69 · prototype

```
void SEditorViewportToolBarButton::OnCheckStateChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132486)

Комментарий исходника

```
Called when the button check state changes

@param NewCheckedState	The new state of the check box
```

<a id="sym-1141815"></a>

## SEditorViewportToolBarButton::OnGetButtonImage

Source/Editor/UnrealEd/Public/SEditorViewportToolBarButton.h, строка 76 · prototype

```
const FSlateBrush * SEditorViewportToolBarButton::OnGetButtonImage() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132487)

Комментарий исходника

```
Called when we need to get the image to show in the button

@return The brush defining the image to use
```

<a id="sym-1141816"></a>

## SEditorViewportToolBarButton::OnIsChecked

Source/Editor/UnrealEd/Public/SEditorViewportToolBarButton.h, строка 83 · prototype

```
ECheckBoxState SEditorViewportToolBarButton::OnIsChecked() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132488)

Комментарий исходника

```
Called when we need to get the state of the check box button

@return The state of the check box button
```

<a id="sym-1141817"></a>

## SEditorViewportToolbarMenu::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 45 · function

```
SEditorViewportToolbarMenu::SLATE_BEGIN_ARGS(SEditorViewportToolbarMenu)
```

AST · строки 45–48

```
46 Инициализирует — : _MenuStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.Button")) , _ForegroundColor(FSlateColor::UseStyle())
48 Пустое тело функции.
```

<a id="sym-1141818"></a>

## SEditorViewportToolbarMenu::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 50 · prototype

```
SEditorViewportToolbarMenu::SLATE_ARGUMENT(TSharedPtr<class SViewportToolBar>,ParentToolBar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
We need to know about the toolbar we are in
```

<a id="sym-1141819"></a>

## SEditorViewportToolbarMenu::SLATE_STYLE_ARGUMENT

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 52 · prototype

```
SEditorViewportToolbarMenu::SLATE_STYLE_ARGUMENT(FButtonStyle,MenuStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
Style to use
```

<a id="sym-1141820"></a>

## SEditorViewportToolbarMenu::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 65 · prototype

```
SEditorViewportToolbarMenu::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1141821"></a>

## SEditorViewportToolbarMenu::GetParentToolBar

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 75 · prototype

```
TWeakPtr<class SViewportToolBar> SEditorViewportToolbarMenu::GetParentToolBar() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132494)

Комментарий исходника

```
Returns parent tool bar
```

<a id="sym-1141822"></a>

## SEditorViewportToolbarMenu::IsMenuOpen

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 80 · prototype

```
bool SEditorViewportToolbarMenu::IsMenuOpen() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132495)

Комментарий исходника

```
@return true if this menu is open
```

<a id="sym-1141823"></a>

## SEditorViewportToolbarMenu::OnMenuClicked

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 86 · prototype

```
FReply SEditorViewportToolbarMenu::OnMenuClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132491)

Комментарий исходника

```
Called when the menu button is clicked.  Will toggle the visibility of the menu content
```

<a id="sym-1141824"></a>

## SEditorViewportToolbarMenu::OnMouseEnter

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 92 · prototype

```
void SEditorViewportToolbarMenu::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132492)

Комментарий исходника

```
Called when the mouse enters a menu button.  If there was a menu previously opened
we open this menu automatically
```

<a id="sym-1141825"></a>

## SEditorViewportToolbarMenu::GetLabelIconVisibility

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 94 · prototype

```
EVisibility SEditorViewportToolbarMenu::GetLabelIconVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132493)

<a id="sym-1141826"></a>

## SEditorViewportToolbarMenu::GetFilteredToolTipText

Source/Editor/UnrealEd/Public/SEditorViewportToolBarMenu.h, строка 111 · prototype

```
FText SEditorViewportToolbarMenu::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132490)

Комментарий исходника

```
Called to query the tool tip text for this widget, but will return an empty text for menu bar items
when a menu for that menu bar is already open

@param	ToolTipText	Tool tip text to display, if possible

@return	Tool tip text, or an empty text if filtered out
```

<a id="sym-1141827"></a>

## SEditorViewportViewMenu::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 20 · function

```
SEditorViewportViewMenu::SLATE_BEGIN_ARGS(SEditorViewportViewMenu)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1141828"></a>

## SEditorViewportViewMenu::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 21 · prototype

```
SEditorViewportViewMenu::SLATE_ARGUMENT(TSharedPtr<class FExtender>,MenuExtenders)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141829"></a>

## SEditorViewportViewMenu::GetViewMenuLabel

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 27 · prototype

```
FText SEditorViewportViewMenu::GetViewMenuLabel() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132502)

<a id="sym-1141830"></a>

## SEditorViewportViewMenu::GetViewMenuLabelIcon

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 28 · prototype

```
const FSlateBrush * SEditorViewportViewMenu::GetViewMenuLabelIcon() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132503)

<a id="sym-1141831"></a>

## SEditorViewportViewMenu::FillViewMenu

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 29 · prototype

```
void SEditorViewportViewMenu::FillViewMenu(UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132507)

<a id="sym-1141832"></a>

## SEditorViewportViewMenu::GenerateViewMenuContent

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 32 · prototype

```
TSharedRef<SWidget> SEditorViewportViewMenu::GenerateViewMenuContent() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132506)

<a id="sym-1141833"></a>

## SEditorViewportViewMenu::RegisterMenus

Source/Editor/UnrealEd/Public/SEditorViewportViewMenu.h, строка 33 · prototype

```
void SEditorViewportViewMenu::RegisterMenus() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132504)

<a id="sym-1141834"></a>

## SKeySelector::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 59 · function

```
SKeySelector::SLATE_BEGIN_ARGS(SKeySelector)
```

AST · строки 59–67

```
60 Инициализирует — : _CurrentKey(FKey()) , _TreeViewWidth(300.f) , _TreeViewHeight(400.f) , _Font( FAppStyle::GetFontStyle( TEXT("NormalFont") ) ) , _FilterBlueprintBindable( true ) , _AllowClear( true ) , _AllowKeyChange( true )
67 Пустое тело функции.
```

<a id="sym-1141835"></a>

## SKeySelector::Construct

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 78 · prototype

```
void SKeySelector::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132549)

<a id="sym-1141836"></a>

## SKeySelector::SetEnabledFromKeyStructCustomization

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 81 · function

```
void SKeySelector::SetEnabledFromKeyStructCustomization(bool bIsEnabled)
```

Выполняет присваивание bEnabledFromKeyStructCustomization из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bEnabledFromKeyStructCustomization значение bIsEnabled
```

<a id="sym-1141837"></a>

## SKeySelector::GetSetEnabledFromKeyStructCustomization

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 87 · function

```
bool SKeySelector::GetSetEnabledFromKeyStructCustomization() const
```

AST · строки 87–90

```
89 Возвращает bEnabledFromKeyStructCustomization
```

<a id="sym-1141838"></a>

## SKeySelector::SetDisabledKeySelectorToolTip

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 93 · function

```
void SKeySelector::SetDisabledKeySelectorToolTip(const FText & InToolTip)
```

Выполняет присваивание DisabledSelectorToolTip из InToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в DisabledSelectorToolTip значение InToolTip
```

<a id="sym-1141839"></a>

## SKeySelector::GetDisabledKeySelectorToolTip

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 99 · function

```
FText SKeySelector::GetDisabledKeySelectorToolTip() const
```

AST · строки 99–102

```
101 Возвращает DisabledSelectorToolTip
```

<a id="sym-1141840"></a>

## SKeySelector::GetKeyIconImage

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 106 · prototype

```
const FSlateBrush * SKeySelector::GetKeyIconImage() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132552)

Комментарий исходника

```
Gets the icon for the key being manipulated
```

<a id="sym-1141841"></a>

## SKeySelector::GetKeyIconColor

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 108 · prototype

```
FSlateColor SKeySelector::GetKeyIconColor() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132554)

Комментарий исходника

```
Toggles the icon's color when in listen mode
```

<a id="sym-1141842"></a>

## SKeySelector::GetKeyDescription

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 111 · prototype

```
FText SKeySelector::GetKeyDescription() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132550)

Комментарий исходника

```
Gets a succinct description for the key being manipulated
```

<a id="sym-1141843"></a>

## SKeySelector::GetKeyDescriptionToolTip

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 113 · prototype

```
FText SKeySelector::GetKeyDescriptionToolTip() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132551)

Комментарий исходника

```
Gets a description tooltip for the key being manipulated
```

<a id="sym-1141844"></a>

## SKeySelector::GetKeyTooltip

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 115 · prototype

```
FText SKeySelector::GetKeyTooltip() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132553)

Комментарий исходника

```
Gets a tooltip for the selected key
```

<a id="sym-1141845"></a>

## SKeySelector::GenerateKeyTreeRow

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 121 · prototype

```
TSharedRef<ITableRow> SKeySelector::GenerateKeyTreeRow(FKeyTreeItem InItem,const TSharedRef<STableViewBase> & OwnerTree)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132562)

Комментарий исходника

```
Treeview support functions
```

<a id="sym-1141846"></a>

## SKeySelector::OnKeySelectionChanged

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 122 · prototype

```
void SKeySelector::OnKeySelectionChanged(FKeyTreeItem Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132563)

<a id="sym-1141847"></a>

## SKeySelector::GetKeyChildren

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 123 · prototype

```
void SKeySelector::GetKeyChildren(FKeyTreeItem InItem,TArray<FKeyTreeItem> & OutChildren)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132564)

<a id="sym-1141848"></a>

## SKeySelector::CanChangeKey

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 128 · prototype

```
bool SKeySelector::CanChangeKey() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132565)

Комментарий исходника

```
Returns true if this key selector can actually change the that it's assigned to or not
```

<a id="sym-1141849"></a>

## SKeySelector::GetMenuContent

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 131 · prototype

```
TSharedRef<SWidget> SKeySelector::GetMenuContent()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132566)

Комментарий исходника

```
Gets the Menu Content, setting it up if necessary
```

<a id="sym-1141850"></a>

## SKeySelector::OnFilterTextChanged

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 134 · prototype

```
void SKeySelector::OnFilterTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132567)

Комментарий исходника

```
Key searching support
```

<a id="sym-1141851"></a>

## SKeySelector::OnFilterTextCommitted

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 135 · prototype

```
void SKeySelector::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132568)

<a id="sym-1141852"></a>

## SKeySelector::GetSearchTokens

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 136 · prototype

```
void SKeySelector::GetSearchTokens(const FString & SearchString,TArray<FString> & OutTokens) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132569)

<a id="sym-1141853"></a>

## SKeySelector::GetChildrenMatchingSearch

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 139 · prototype

```
bool SKeySelector::GetChildrenMatchingSearch(const TArray<FString> & SearchTokens,const TArray<FKeyTreeItem> & UnfilteredList,TArray<FKeyTreeItem> & OutFilteredList)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132571)

Комментарий исходника

```
Helper to generate the filtered list of keys, based on the search string matching
```

<a id="sym-1141854"></a>

## SKeySelector::ListenForInput

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 142 · prototype

```
FReply SKeySelector::ListenForInput()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132555)

Комментарий исходника

```
Start listening for the next key press
```

<a id="sym-1141855"></a>

## SKeySelector::ProcessHeardInput

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 144 · prototype

```
FReply SKeySelector::ProcessHeardInput(FKey KeyHeard)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132556)

Комментарий исходника

```
Assigns the heard input as the current key
```

<a id="sym-1141856"></a>

## SKeySelector::SupportsKeyboardFocus

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 146 · function

```
bool SKeySelector::SupportsKeyboardFocus() const
```

AST · строки 146–146

```
146 Возвращает bListenForNextInput
```

<a id="sym-1141857"></a>

## SKeySelector::OnKeyDown

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 149 · prototype

```
FReply SKeySelector::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132557)

Комментарий исходника

```
Input listeners
```

<a id="sym-1141858"></a>

## SKeySelector::OnMouseButtonDown

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 150 · prototype

```
FReply SKeySelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132558)

<a id="sym-1141859"></a>

## SKeySelector::OnMouseWheel

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 151 · prototype

```
FReply SKeySelector::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132559)

<a id="sym-1141860"></a>

## SKeySelector::OnMouseMove

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 152 · prototype

```
FReply SKeySelector::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132560)

<a id="sym-1141861"></a>

## SKeySelector::OnAnalogValueChanged

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 153 · prototype

```
FReply SKeySelector::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132561)

<a id="sym-1141862"></a>

## SKeySelector::GetIconFromKey

Source/Editor/UnrealEd/Public/SKeySelector.h, строка 161 · prototype

```
const FSlateBrush * SKeySelector::GetIconFromKey(FKey Key) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132572)

Комментарий исходника

```
Determine the best icon to represent the given key.

@param Key		The key to get the icon for.
@param returns a brush that best represents the icon
```

<a id="sym-1141863"></a>

## SListViewSelectorDropdownMenu::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SListViewSelectorDropdownMenu.h, строка 20 · function

```
SListViewSelectorDropdownMenu::SLATE_BEGIN_ARGS(SListViewSelectorDropdownMenu)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1141864"></a>

## SListViewSelectorDropdownMenu::Construct

Source/Editor/UnrealEd/Public/SListViewSelectorDropdownMenu.h, строка 29 · function

```
void SListViewSelectorDropdownMenu::Construct(const FArguments & InArgs,TSharedPtr<SSearchBox> InDefaultFocusWidget,TSharedPtr<SListView<ListType>> InTargetListView)
```

AST · строки 29–46

```
31 Вызывает check(InTargetListView.IsValid())
33 Записывает в TargetListView значение InTargetListView
34 Записывает в DefaultFocusWidget значение InDefaultFocusWidget
36 Если (DefaultFocusWidget.IsValid())
39   Вызывает InDefaultFocusWidget->SetOnKeyDownHandler(FOnKeyDown::CreateSP(this, &SListViewSelectorDropdownMenu<ListType>::OnKeyDown))
42 Операция — this->ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1141865"></a>

## SListViewSelectorDropdownMenu::OnKeyDown

Source/Editor/UnrealEd/Public/SListViewSelectorDropdownMenu.h, строка 49 · function

```
FReply SListViewSelectorDropdownMenu::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 49–79

```
51 Объявляет — TSharedPtr< SListView< ListType > > TargetListViewPtr = TargetListView.Pin();
53 Если (KeyEvent.GetKey() == EKeys::Up || KeyEvent.GetKey() == EKeys::Down)
56   Возвращает TargetListViewPtr->OnKeyDown(FindChildGeometry(MyGeometry, TargetListViewPtr.ToSharedRef()), KeyEvent)
58 Иначе
58   Если (KeyEvent.GetKey() == EKeys::Enter)
61     Если (TargetListViewPtr->GetNumItemsSelected() > 0)
63       Вызывает TargetListViewPtr->SetSelection(TargetListViewPtr->GetSelectedItems()[0])
65     Возвращает FReply::Handled()
67   Иначе
67     Если (DefaultFocusWidget.IsValid())
69       Объявляет — TSharedPtr< SWidget > DefaultFocusWidgetPtr = DefaultFocusWidget.Pin();
70       Объявляет — FReply Reply = DefaultFocusWidgetPtr->OnKeyDown(FindChildGeometry(MyGeometry, TargetListViewPtr.ToSharedRef()), KeyEvent);
72       Если (!DefaultFocusWidgetPtr->HasKeyboardFocus())
74         Вызывает Reply.SetUserFocus(DefaultFocusWidgetPtr.ToSharedRef(), EFocusCause::OtherWidgetLostFocus)
76       Возвращает Reply
78 Возвращает FReply::Unhandled()
```

<a id="sym-1141866"></a>

## SScalabilitySettings::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 23 · function

```
SScalabilitySettings::SLATE_BEGIN_ARGS(SScalabilitySettings)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1141867"></a>

## SScalabilitySettings::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 26 · prototype

```
SScalabilitySettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1141868"></a>

## SScalabilitySettings::~SScalabilitySettings

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 31 · prototype

```
SScalabilitySettings::~SScalabilitySettings()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132608)

<a id="sym-1141869"></a>

## SScalabilitySettings::IsPlayInEditor

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 34 · prototype

```
bool SScalabilitySettings::IsPlayInEditor()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132573)

<a id="sym-1141870"></a>

## SScalabilitySettings::GetScreenPercentageFormatArguments

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 35 · prototype

```
FFormatNamedArguments SScalabilitySettings::GetScreenPercentageFormatArguments(const class UGameViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132595)

<a id="sym-1141871"></a>

## SScalabilitySettings::IsGroupQualityLevelSelected

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 38 · prototype

```
ECheckBoxState SScalabilitySettings::IsGroupQualityLevelSelected(const TCHAR * InGroupName,int32 InQualityLevel) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132574)

Комментарий исходника

```
Checks cached quality levels to see if the specified group is at the specified quality level
```

<a id="sym-1141872"></a>

## SScalabilitySettings::OnGroupQualityLevelChanged

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 41 · prototype

```
void SScalabilitySettings::OnGroupQualityLevelChanged(ECheckBoxState NewState,const TCHAR * InGroupName,int32 InQualityLevel)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132575)

Комментарий исходника

```
Callback for when a particular scalability group has its quality level changed
```

<a id="sym-1141873"></a>

## SScalabilitySettings::OnResolutionScaleChanged

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 44 · prototype

```
void SScalabilitySettings::OnResolutionScaleChanged(float InValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132576)

Комментарий исходника

```
Callback for when the resolution scale slider changes
```

<a id="sym-1141874"></a>

## SScalabilitySettings::GetResolutionScale

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 47 · prototype

```
float SScalabilitySettings::GetResolutionScale() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132577)

Комментарий исходника

```
Callback to retrieve current resolution scale
```

<a id="sym-1141875"></a>

## SScalabilitySettings::GetResolutionScaleString

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 50 · prototype

```
FText SScalabilitySettings::GetResolutionScaleString() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132578)

Комментарий исходника

```
Callback to retrieve current resolution scale as a display string
```

<a id="sym-1141876"></a>

## SScalabilitySettings::OnResolutionPresetClicked

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 53 · prototype

```
FReply SScalabilitySettings::OnResolutionPresetClicked(int32 Preset)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132579)

Комментарий исходника

```
Callback for when a resolution preset is clicked
```

<a id="sym-1141877"></a>

## SScalabilitySettings::IsResolutionScaleEditable

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 56 · prototype

```
bool SScalabilitySettings::IsResolutionScaleEditable()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132580)

Комментарий исходника

```
Whether the resolution can be modified.
```

<a id="sym-1141878"></a>

## SScalabilitySettings::MakeButtonWidget

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 59 · prototype

```
TSharedRef<SWidget> SScalabilitySettings::MakeButtonWidget(const FText & InName,const TCHAR * InGroupName,int32 InQualityLevel,const FText & InToolTip)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132581)

Комментарий исходника

```
Makes a button widget for the group quality levels
```

<a id="sym-1141879"></a>

## SScalabilitySettings::MakeHeaderButtonWidget

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 62 · prototype

```
TSharedRef<SWidget> SScalabilitySettings::MakeHeaderButtonWidget(const FText & InName,int32 InQualityLevel,const FText & InToolTip,Scalability::EQualityLevelBehavior Behavior)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132582)

Комментарий исходника

```
Makes a general quality level header button widget
```

<a id="sym-1141880"></a>

## SScalabilitySettings::MakeAutoButtonWidget

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 65 · prototype

```
TSharedRef<SWidget> SScalabilitySettings::MakeAutoButtonWidget()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132583)

Комментарий исходника

```
Makes the auto benchmark button
```

<a id="sym-1141881"></a>

## SScalabilitySettings::MakeDefaultButtonWidget

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 68 · prototype

```
TSharedRef<SWidget> SScalabilitySettings::MakeDefaultButtonWidget()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132584)

Комментарий исходника

```
Makes the default button
```

<a id="sym-1141882"></a>

## SScalabilitySettings::OnHeaderClicked

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 71 · prototype

```
void SScalabilitySettings::OnHeaderClicked(ECheckBoxState CheckState,int32 InQualityLevel,Scalability::EQualityLevelBehavior Behavior)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132586)

Комментарий исходника

```
Callback for when a quality level header button is pressed
```

<a id="sym-1141883"></a>

## SScalabilitySettings::GetHeaderChecked

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 72 · prototype

```
ECheckBoxState SScalabilitySettings::GetHeaderChecked(int32 InQualityLevel,Scalability::EQualityLevelBehavior Behavior) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132587)

<a id="sym-1141884"></a>

## SScalabilitySettings::OnAutoClicked

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 75 · prototype

```
FReply SScalabilitySettings::OnAutoClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132588)

Комментарий исходника

```
Callback for auto benchmark button
```

<a id="sym-1141885"></a>

## SScalabilitySettings::OnDefaultClicked

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 78 · prototype

```
void SScalabilitySettings::OnDefaultClicked(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132589)

Комментарий исходника

```
Callback for default button
```

<a id="sym-1141886"></a>

## SScalabilitySettings::GetDefaultCheckState

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 79 · prototype

```
ECheckBoxState SScalabilitySettings::GetDefaultCheckState() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132590)

<a id="sym-1141887"></a>

## SScalabilitySettings::MakeGridSlot

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 82 · prototype

```
SGridPanel::FSlot::FSlotArguments SScalabilitySettings::MakeGridSlot(int32 InCol,int32 InRow,int32 InColSpan=1,int32 InRowSpan=1)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132591)

Комментарий исходника

```
Create a gridslot for the group quality level with all the required formatting
```

<a id="sym-1141888"></a>

## SScalabilitySettings::IsMonitoringPerformance

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 85 · prototype

```
ECheckBoxState SScalabilitySettings::IsMonitoringPerformance() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132592)

Комментарий исходника

```
Called to get the "Show notification" check box state
```

<a id="sym-1141889"></a>

## SScalabilitySettings::OnMonitorPerformanceChanged

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 88 · prototype

```
void SScalabilitySettings::OnMonitorPerformanceChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132593)

Комментарий исходника

```
Called when the state of the "Show notification" check box changes
```

<a id="sym-1141890"></a>

## SScalabilitySettings::AddButtonsToGrid

Source/Editor/UnrealEd/Public/SScalabilitySettings.h, строка 91 · prototype

```
void SScalabilitySettings::AddButtonsToGrid(int32 X0,int32 Y0,TSharedRef<SGridPanel> ButtonMatrix,const FText * FiveNameArray,int32 ButtonCount,const TCHAR * GroupName,const FText & TooltipShape)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132594)

Комментарий исходника

```
Adds buttons for one settings strip to the grid
```

<a id="sym-1141891"></a>

## FBoneTrackPair::FBoneTrackPair

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 43 · function

```
FBoneTrackPair::FBoneTrackPair(FName InBone1,FName InBone2)
```

AST · строки 43–47

```
44 Инициализирует — : Bone1(InBone1) , Bone2(InBone2)
46 Пустое тело функции.
```

<a id="sym-1141892"></a>

## SBonePairRow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 53 · function

```
SBonePairRow::SLATE_BEGIN_ARGS(SBonePairRow)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1141893"></a>

## SBonePairRow::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 54 · function

```
SBonePairRow::SLATE_ARGUMENT(TSharedPtr<FBoneTrackPair>,BonePair)
```

Границы Ctags · строки 54–67

```
64 Записывает в this->BonePair значение InArgs._BonePair
66 Вызывает SMultiColumnTableRow< TSharedPtr<FBoneTrackPair> >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1141894"></a>

## SBonePairRow::GenerateWidgetForColumn

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 69 · function

```
TSharedRef<SWidget> SBonePairRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 69–104

```
71 Объявляет — TSharedPtr<SBorder> Border1, Border2;
73 Если (ColumnName == TEXT("Curretly Selected"))
75   Возвращает SAssignNew(Border1, SBorder) .Padding(2.f) .Content() [ SNew(STextBlock) .Text(FText::FromName(BonePair->Bone1)) ]
82 Иначе
84   Если (BonePair->Bone2 == NAME_None)
86     Возвращает SAssignNew(Border2, SBorder) .Padding(2.f) .ColorAndOpacity(FLinearColor(1.f, 0.f, 0.f)) .Content() [ SNew(STextBlock) .Text(LOCTEXT("MissingBone", "Missing")) ]
94   Иначе
96     Возвращает SAssignNew(Border2, SBorder) .Padding(2.f) .Content() [ SNew(STextBlock) .Text(FText::FromName(BonePair->Bone2)) ]
```

<a id="sym-1141895"></a>

## SSkeletonWidget::GetSelectedSkeleton

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 113 · function

```
USkeleton * SSkeletonWidget::GetSelectedSkeleton() const
```

AST · строки 113–116

```
115 Возвращает CurSelectedSkeleton
```

<a id="sym-1141896"></a>

## SSkeletonListWidget::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 125 · function

```
SSkeletonListWidget::SLATE_BEGIN_ARGS(SSkeletonListWidget)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1141897"></a>

## SSkeletonListWidget::Construct

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 132 · prototype

```
void SSkeletonListWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132609)

<a id="sym-1141898"></a>

## SSkeletonListWidget::SkeletonSelectionChanged

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 134 · prototype

```
void SSkeletonListWidget::SkeletonSelectionChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132610)

<a id="sym-1141899"></a>

## SSkeletonListWidget::GenerateSkeletonRow

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 136 · function

```
TSharedRef<ITableRow> SSkeletonListWidget::GenerateSkeletonRow(USkeleton * InSkeleton,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 136–145

```
138 Возвращает SNew( STableRow< USkeleton* >, OwnerTable ) . Content() [ SNew(STextBlock) .Text(FText::FromString(InSkeleton->GetFullName())) ]
```

<a id="sym-1141900"></a>

## SSkeletonListWidget::GenerateSkeletonBoneRow

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 148 · function

```
TSharedRef<ITableRow> SSkeletonListWidget::GenerateSkeletonBoneRow(TSharedPtr<FName> InBoneName,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 148–157

```
150 Возвращает SNew( STableRow< TSharedPtr<FName> >, OwnerTable ) . Content() [ SNew(STextBlock) .Text(FText::FromName(*InBoneName)) ]
```

<a id="sym-1141901"></a>

## SSkeletonCompareWidget::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 170 · function

```
SSkeletonCompareWidget::SLATE_BEGIN_ARGS(SSkeletonCompareWidget)
```

AST · строки 170–172

```
171 Инициализирует — : _Object(NULL)
172 Пустое тело функции.
```

<a id="sym-1141902"></a>

## SSkeletonCompareWidget::Construct

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 180 · prototype

```
void SSkeletonCompareWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132611)

<a id="sym-1141903"></a>

## SSkeletonCompareWidget::SkeletonSelectionChanged

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 182 · prototype

```
void SSkeletonCompareWidget::SkeletonSelectionChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132612)

<a id="sym-1141904"></a>

## SSkeletonCompareWidget::GenerateBonePairRow

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 184 · function

```
TSharedRef<ITableRow> SSkeletonCompareWidget::GenerateBonePairRow(TSharedPtr<FBoneTrackPair> InBonePair,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 184–189

```
186 Возвращает SNew( SBonePairRow, OwnerTable ) .BonePair(InBonePair)
```

<a id="sym-1141905"></a>

## SSkeletonSelectorWindow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 200 · function

```
SSkeletonSelectorWindow::SLATE_BEGIN_ARGS(SSkeletonSelectorWindow)
```

AST · строки 200–202

```
201 Инициализирует — : _Object(NULL)
202 Пустое тело функции.
```

<a id="sym-1141906"></a>

## SSkeletonSelectorWindow::Construct

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 208 · prototype

```
void SSkeletonSelectorWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132613)

<a id="sym-1141907"></a>

## SSkeletonSelectorWindow::ConstructWindowFromAnimSet

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 210 · prototype

```
void SSkeletonSelectorWindow::ConstructWindowFromAnimSet(UAnimSet * InAnimSet)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132614)

<a id="sym-1141908"></a>

## SSkeletonSelectorWindow::ConstructWindowFromMesh

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 212 · prototype

```
void SSkeletonSelectorWindow::ConstructWindowFromMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132615)

<a id="sym-1141909"></a>

## SSkeletonSelectorWindow::ConstructWindowFromAnimBlueprint

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 214 · prototype

```
void SSkeletonSelectorWindow::ConstructWindowFromAnimBlueprint(UAnimBlueprint * AnimBlueprint)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132616)

<a id="sym-1141910"></a>

## SSkeletonSelectorWindow::ConstructWindow

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 216 · prototype

```
void SSkeletonSelectorWindow::ConstructWindow()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132617)

<a id="sym-1141911"></a>

## SSkeletonSelectorWindow::ConstructButtons

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 218 · function

```
void SSkeletonSelectorWindow::ConstructButtons(TSharedRef<SVerticalBox> ParentBox)
```

AST · строки 218–246

```
220 Операция — ParentBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .Text(LOCTEXT("Accept", "Accept")) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Raw( this, &SSkeletonSelectorWindow::OnAccept ) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Raw( this, &SSkeletonSelectorWindow::OnCancel ) ] ]
```

<a id="sym-1141912"></a>

## SSkeletonSelectorWindow::OnAccept

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 248 · function

```
FReply SSkeletonSelectorWindow::OnAccept()
```

AST · строки 248–257

```
250 Записывает в SelectedSkeleton значение SkeletonWidget->GetSelectedSkeleton()
252 Если (SelectedSkeleton!=NULL && WidgetWindow.IsValid())
254   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
256 Возвращает FReply::Handled()
```

<a id="sym-1141913"></a>

## SSkeletonSelectorWindow::OnCancel

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 259 · function

```
FReply SSkeletonSelectorWindow::OnCancel()
```

AST · строки 259–266

```
261 Если ( WidgetWindow.IsValid() )
263   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
265 Возвращает FReply::Handled()
```

<a id="sym-1141914"></a>

## SSkeletonSelectorWindow::GetSelectedSkeleton

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 268 · function

```
USkeleton * SSkeletonSelectorWindow::GetSelectedSkeleton()
```

AST · строки 268–271

```
270 Возвращает SelectedSkeleton
```

<a id="sym-1141915"></a>

## SBasePoseViewport::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 284 · function

```
SBasePoseViewport::SLATE_BEGIN_ARGS(SBasePoseViewport)
```

AST · строки 284–285

```
285 Пустое тело функции.
```

<a id="sym-1141916"></a>

## SBasePoseViewport::SBasePoseViewport

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 291 · prototype

```
SBasePoseViewport::SBasePoseViewport()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132631)

<a id="sym-1141917"></a>

## SBasePoseViewport::Construct

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 293 · prototype

```
void SBasePoseViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132629)

<a id="sym-1141918"></a>

## SBasePoseViewport::SetSkeleton

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 294 · prototype

```
void SBasePoseViewport::SetSkeleton(USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132630)

<a id="sym-1141919"></a>

## SBasePoseViewport::MakeEditorViewportClient

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 298 · prototype

```
TSharedRef<FEditorViewportClient> SBasePoseViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132633)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-1141920"></a>

## SBasePoseViewport::IsVisible

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 308 · prototype

```
bool SBasePoseViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132632)

<a id="sym-1141921"></a>

## FDisplayedAssetEntryInfo::Make

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 320 · prototype

```
TSharedRef<FDisplayedAssetEntryInfo> FDisplayedAssetEntryInfo::Make(UObject * InAsset,USkeleton * InNewSkeleton)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132639)

<a id="sym-1141922"></a>

## FDisplayedAssetEntryInfo::FDisplayedAssetEntryInfo

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 324 · function

```
FDisplayedAssetEntryInfo::FDisplayedAssetEntryInfo()
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-1141923"></a>

## FDisplayedAssetEntryInfo::FDisplayedAssetEntryInfo

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 325 · prototype

```
FDisplayedAssetEntryInfo::FDisplayedAssetEntryInfo(UObject * InAsset,USkeleton * InNewSkeleton)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132640)

<a id="sym-1141924"></a>

## SSkeletonBoneRemoval::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 337 · function

```
SSkeletonBoneRemoval::SLATE_BEGIN_ARGS(SSkeletonBoneRemoval)
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-1141925"></a>

## SSkeletonBoneRemoval::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 340 · prototype

```
SSkeletonBoneRemoval::SLATE_ARGUMENT(TArray<FName>,BonesToRemove)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The bones to remove (for list display)
```

<a id="sym-1141926"></a>

## SSkeletonBoneRemoval::OnOk

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 361 · prototype

```
FReply SSkeletonBoneRemoval::OnOk()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132619)

Комментарий исходника

```
Button Handlers
```

<a id="sym-1141927"></a>

## SSkeletonBoneRemoval::OnCancel

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 362 · prototype

```
FReply SSkeletonBoneRemoval::OnCancel()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132620)

<a id="sym-1141928"></a>

## SSkeletonBoneRemoval::CloseWindow

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 365 · prototype

```
void SSkeletonBoneRemoval::CloseWindow()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132621)

Комментарий исходника

```
Handle closing to dialog window
```

<a id="sym-1141929"></a>

## SSkeletonBoneRemoval::GenerateSkeletonBoneRow

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 368 · function

```
TSharedRef<ITableRow> SSkeletonBoneRemoval::GenerateSkeletonBoneRow(TSharedPtr<FName> InBoneName,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 368–377

```
370 Возвращает SNew( STableRow< TSharedPtr<FName> >, OwnerTable ) . Content() [ SNew(STextBlock) .Text(FText::FromName(*InBoneName)) ]
```

<a id="sym-1141930"></a>

## SSkeletonBoneRemoval::ShowModal

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 387 · prototype

```
bool SSkeletonBoneRemoval::ShowModal(const TArray<FName> BonesToRemove,const FText & WarningMessage)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132622)

Комментарий исходника

```
Show Modal window

@param BonesToRemove		List of bones that will be removed
@param WarningMessage	Message to display to the user so they know what is going on

@return true if successfully selected new skeleton
```

<a id="sym-1141931"></a>

## SSelectFolderDlg::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 399 · function

```
SSelectFolderDlg::SLATE_BEGIN_ARGS(SSelectFolderDlg)
```

AST · строки 399–401

```
400 Пустое тело функции.
```

<a id="sym-1141932"></a>

## SSelectFolderDlg::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 403 · function

```
SSelectFolderDlg::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 403–409

```
408 Пустое тело функции.
```

<a id="sym-1141933"></a>

## SSelectFolderDlg::Construct

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 411 · prototype

```
void SSelectFolderDlg::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132634)

<a id="sym-1141934"></a>

## SSelectFolderDlg::ShowModal

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 415 · prototype

```
EAppReturnType::Type SSelectFolderDlg::ShowModal()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132637)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-1141935"></a>

## SSelectFolderDlg::GetAssetPath

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 418 · prototype

```
FString SSelectFolderDlg::GetAssetPath()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132638)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-1141936"></a>

## SSelectFolderDlg::OnPathChange

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 421 · prototype

```
void SSelectFolderDlg::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132635)

<a id="sym-1141937"></a>

## SSelectFolderDlg::OnButtonClick

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 422 · prototype

```
FReply SSelectFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132636)

<a id="sym-1141938"></a>

## SReplaceMissingSkeletonDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 433 · function

```
SReplaceMissingSkeletonDialog::SLATE_BEGIN_ARGS(SReplaceMissingSkeletonDialog)
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-1141939"></a>

## SReplaceMissingSkeletonDialog::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 437 · prototype

```
SReplaceMissingSkeletonDialog::SLATE_ARGUMENT(TArray<TWeakObjectPtr<UObject>>,AnimAssets)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141940"></a>

## SReplaceMissingSkeletonDialog::SReplaceMissingSkeletonDialog

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 442 · function

```
SReplaceMissingSkeletonDialog::SReplaceMissingSkeletonDialog()
```

AST · строки 442–446

```
443 Инициализирует — : UserResponse(EAppReturnType::Cancel) , bWasSkeletonReplaced(false)
445 Пустое тело функции.
```

<a id="sym-1141941"></a>

## SReplaceMissingSkeletonDialog::ShowModal

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 448 · prototype

```
bool SReplaceMissingSkeletonDialog::ShowModal()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132644)

<a id="sym-1141942"></a>

## SReplaceMissingSkeletonDialog::OnSkeletonSelected

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 451 · prototype

```
void SReplaceMissingSkeletonDialog::OnSkeletonSelected(const FAssetData & Replacement)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132642)

<a id="sym-1141943"></a>

## SReplaceMissingSkeletonDialog::OnButtonClick

Source/Editor/UnrealEd/Public/SSkeletonWidget.h, строка 452 · prototype

```
FReply SReplaceMissingSkeletonDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132643)

<a id="sym-1141944"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCamSpeedChanged,int32)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCamSpeedChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1141945"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 23 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCamSpeedScalarChanged,float)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCamSpeedScalarChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1141946"></a>

## STransformViewportToolBar::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 32 · function

```
STransformViewportToolBar::SLATE_BEGIN_ARGS(STransformViewportToolBar)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1141947"></a>

## STransformViewportToolBar::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 33 · prototype

```
STransformViewportToolBar::SLATE_ARGUMENT(TSharedPtr<class SEditorViewport>,Viewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1141948"></a>

## STransformViewportToolBar::MakeTransformToolBar

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 47 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::MakeTransformToolBar(const TSharedPtr<FExtender> InExtenders)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132737)

Комментарий исходника

```
Static: Creates a widget for the main tool bar

@return	New widget
```

<a id="sym-1141949"></a>

## STransformViewportToolBar::GetLocalToWorldIcon

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 50 · prototype

```
FSlateIcon STransformViewportToolBar::GetLocalToWorldIcon() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132752)

<a id="sym-1141950"></a>

## STransformViewportToolBar::GetSurfaceSnappingIcon

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 51 · prototype

```
FSlateIcon STransformViewportToolBar::GetSurfaceSnappingIcon() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1141951"></a>

## STransformViewportToolBar::OnCycleCoordinateSystem

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 54 · prototype

```
FReply STransformViewportToolBar::OnCycleCoordinateSystem()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132751)

Комментарий исходника

```
Callback to toggle between local and world space
```

<a id="sym-1141952"></a>

## STransformViewportToolBar::FillCameraSpeedMenu

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 57 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::FillCameraSpeedMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132750)

Комментарий исходника

```
Camera speed menu construction callback
```

<a id="sym-1141953"></a>

## STransformViewportToolBar::GetCameraSpeedLabel

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 60 · prototype

```
FText STransformViewportToolBar::GetCameraSpeedLabel() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132754)

Комментарий исходника

```
Camera speed Label callback
```

<a id="sym-1141954"></a>

## STransformViewportToolBar::GetCamSpeedSliderPosition

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 63 · prototype

```
float STransformViewportToolBar::GetCamSpeedSliderPosition() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132755)

Комментарий исходника

```
Returns the current camera speed setting
```

<a id="sym-1141955"></a>

## STransformViewportToolBar::OnSetCamSpeed

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 70 · prototype

```
void STransformViewportToolBar::OnSetCamSpeed(float NewValue)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132756)

Комментарий исходника

```
Sets new camera speed 

@Param	NewValue	Value to set camera speed too
```

<a id="sym-1141956"></a>

## STransformViewportToolBar::GetLayer2DLabel

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 77 · prototype

```
FText STransformViewportToolBar::GetLayer2DLabel() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132753)

Комментарий исходника

```
Grid snap label callbacks
```

<a id="sym-1141957"></a>

## STransformViewportToolBar::FillLocationGridSnapMenu

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 80 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::FillLocationGridSnapMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132767)

Комментарий исходника

```
GridSnap menu construction callbacks
```

<a id="sym-1141958"></a>

## STransformViewportToolBar::FillRotationGridSnapMenu

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 81 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::FillRotationGridSnapMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132770)

<a id="sym-1141959"></a>

## STransformViewportToolBar::FillLayer2DSnapMenu

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 82 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::FillLayer2DSnapMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132771)

<a id="sym-1141960"></a>

## STransformViewportToolBar::FillScaleGridSnapMenu

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 83 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::FillScaleGridSnapMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132773)

<a id="sym-1141961"></a>

## STransformViewportToolBar::SetGridSize

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 86 · prototype

```
void STransformViewportToolBar::SetGridSize(int32 InIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132757)

Комментарий исходника

```
Grid snap setting callbacks
```

<a id="sym-1141962"></a>

## STransformViewportToolBar::SetRotationGridSize

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 87 · prototype

```
void STransformViewportToolBar::SetRotationGridSize(int32 InIndex,ERotationGridMode InGridMode)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132758)

<a id="sym-1141963"></a>

## STransformViewportToolBar::SetScaleGridSize

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 88 · prototype

```
void STransformViewportToolBar::SetScaleGridSize(int32 InIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132759)

<a id="sym-1141964"></a>

## STransformViewportToolBar::SetLayer2D

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 89 · prototype

```
void STransformViewportToolBar::SetLayer2D(int32 Layer2DIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132760)

<a id="sym-1141965"></a>

## STransformViewportToolBar::IsGridSizeChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 92 · prototype

```
bool STransformViewportToolBar::IsGridSizeChecked(int32 GridSizeIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132761)

Комментарий исходника

```
Grid snap is checked callbacks for the menu values
```

<a id="sym-1141966"></a>

## STransformViewportToolBar::IsRotationGridSizeChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 93 · prototype

```
bool STransformViewportToolBar::IsRotationGridSizeChecked(int32 GridSizeIndex,ERotationGridMode GridMode)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132762)

<a id="sym-1141967"></a>

## STransformViewportToolBar::IsScaleGridSizeChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 94 · prototype

```
bool STransformViewportToolBar::IsScaleGridSizeChecked(int32 GridSizeIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132763)

<a id="sym-1141968"></a>

## STransformViewportToolBar::IsLayer2DSelected

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 95 · prototype

```
bool STransformViewportToolBar::IsLayer2DSelected(int32 Later2DIndex)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132764)

<a id="sym-1141969"></a>

## STransformViewportToolBar::TogglePreserveNonUniformScale

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 98 · prototype

```
void STransformViewportToolBar::TogglePreserveNonUniformScale()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132765)

Комментарий исходника

```
Callbacks for preserving non-uniform scaling when snapping
```

<a id="sym-1141970"></a>

## STransformViewportToolBar::IsPreserveNonUniformScaleChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 99 · prototype

```
bool STransformViewportToolBar::IsPreserveNonUniformScaleChecked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132766)

<a id="sym-1141971"></a>

## STransformViewportToolBar::MakeSurfaceSnappingButton

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 102 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::MakeSurfaceSnappingButton()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132731)

Комментарий исходника

```
Make the surface snapping toolbar checkbox button
```

<a id="sym-1141972"></a>

## STransformViewportToolBar::GenerateSurfaceSnappingMenu

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 103 · prototype

```
TSharedRef<SWidget> STransformViewportToolBar::GenerateSurfaceSnappingMenu()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132732)

<a id="sym-1141973"></a>

## STransformViewportToolBar::GetSurfaceSnappingForegroundColor

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 104 · prototype

```
FSlateColor STransformViewportToolBar::GetSurfaceSnappingForegroundColor() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132736)

<a id="sym-1141974"></a>

## STransformViewportToolBar::IsLocationGridSnapChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 107 · prototype

```
ECheckBoxState STransformViewportToolBar::IsLocationGridSnapChecked() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132778)

Комментарий исходника

```
Grid Snap checked state callbacks
```

<a id="sym-1141975"></a>

## STransformViewportToolBar::IsRotationGridSnapChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 108 · prototype

```
ECheckBoxState STransformViewportToolBar::IsRotationGridSnapChecked() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132779)

<a id="sym-1141976"></a>

## STransformViewportToolBar::IsLayer2DSnapChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 109 · prototype

```
ECheckBoxState STransformViewportToolBar::IsLayer2DSnapChecked() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132780)

<a id="sym-1141977"></a>

## STransformViewportToolBar::IsScaleGridSnapChecked

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 110 · prototype

```
ECheckBoxState STransformViewportToolBar::IsScaleGridSnapChecked() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132782)

<a id="sym-1141978"></a>

## STransformViewportToolBar::IsLayer2DSnapVisible

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 112 · prototype

```
EVisibility STransformViewportToolBar::IsLayer2DSnapVisible() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132781)

<a id="sym-1141979"></a>

## STransformViewportToolBar::HandleToggleLocationGridSnap

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 115 · prototype

```
void STransformViewportToolBar::HandleToggleLocationGridSnap(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132783)

Комментарий исходника

```
Grid snap toggle handlers
```

<a id="sym-1141980"></a>

## STransformViewportToolBar::HandleToggleRotationGridSnap

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 116 · prototype

```
void STransformViewportToolBar::HandleToggleRotationGridSnap(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132784)

<a id="sym-1141981"></a>

## STransformViewportToolBar::HandleToggleLayer2DSnap

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 117 · prototype

```
void STransformViewportToolBar::HandleToggleLayer2DSnap(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132785)

<a id="sym-1141982"></a>

## STransformViewportToolBar::HandleToggleScaleGridSnap

Source/Editor/UnrealEd/Public/STransformViewportToolbar.h, строка 118 · prototype

```
void STransformViewportToolBar::HandleToggleScaleGridSnap(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132786)

<a id="sym-1141983"></a>

## SViewportToolBar::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 24 · function

```
SViewportToolBar::SLATE_BEGIN_ARGS(SViewportToolBar)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1141984"></a>

## SViewportToolBar::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 25 · prototype

```
SViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1141985"></a>

## SViewportToolBar::GetOpenMenu

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 32 · prototype

```
TWeakPtr<SMenuAnchor> SViewportToolBar::GetOpenMenu() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132788)

Комментарий исходника

```
@return The currently open pull down menu if there is one
```

<a id="sym-1141986"></a>

## SViewportToolBar::SetOpenMenu

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 39 · prototype

```
void SViewportToolBar::SetOpenMenu(TSharedPtr<SMenuAnchor> & NewMenu)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132789)

Комментарий исходника

```
Sets the open menu to a new menu and closes any currently opened one

@param NewMenu The new menu that is opened
```

<a id="sym-1141987"></a>

## SViewportToolBar::IsViewModeSupported

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 43 · prototype

```
bool SViewportToolBar::IsViewModeSupported(EViewModeIndex ViewModeIndex) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132792)

Комментарий исходника

```
@return Whether the given viewmode is supported.
```

<a id="sym-1141988"></a>

## SViewportToolBar::GetCameraMenuLabelFromViewportType

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 54 · prototype

```
FText SViewportToolBar::GetCameraMenuLabelFromViewportType(const ELevelViewportType ViewportType) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132790)

Комментарий исходника

```
Returns the label for the "Camera" tool bar menu based on based viewport type

@param ViewportType	The Viewport type we want the label for

@return	Label to use for this menu label
```

<a id="sym-1141989"></a>

## SViewportToolBar::GetCameraMenuLabelIconFromViewportType

Source/Editor/UnrealEd/Public/SViewportToolBar.h, строка 63 · prototype

```
const FSlateBrush * SViewportToolBar::GetCameraMenuLabelIconFromViewportType(const ELevelViewportType ViewportType) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132791)

Комментарий исходника

```
Returns the label icon for the "Camera" tool bar menu, which changes depending on the viewport type

@param ViewportType	The Viewport type we want the icon for

@return	Label icon to use for this menu label
```

<a id="sym-1141990"></a>

## SViewportToolBarComboMenu::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SViewportToolBarComboMenu.h, строка 35 · function

```
SViewportToolBarComboMenu::SLATE_BEGIN_ARGS(SViewportToolBarComboMenu)
```

AST · строки 35–35

```
35 Инициализирует — : _BlockLocation(EMultiBlockLocation::None), _MinDesiredButtonWidth(-1.0f)
35 Пустое тело функции.
```

<a id="sym-1141991"></a>

## SViewportToolBarComboMenu::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SViewportToolBarComboMenu.h, строка 38 · prototype

```
SViewportToolBarComboMenu::SLATE_ARGUMENT(TSharedPtr<class SViewportToolBar>,ParentToolBar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
We need to know about the toolbar we are in
```

<a id="sym-1141992"></a>

## SViewportToolBarComboMenu::SLATE_EVENT

Source/Editor/UnrealEd/Public/SViewportToolBarComboMenu.h, строка 41 · prototype

```
SViewportToolBarComboMenu::SLATE_EVENT(FOnGetContent,OnGetMenuContent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Content for the drop down menu
```

<a id="sym-1141993"></a>

## SViewportToolBarComboMenu::GetFilteredToolTipText

Source/Editor/UnrealEd/Public/SViewportToolBarComboMenu.h, строка 88 · prototype

```
FText SViewportToolBarComboMenu::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132794)

Комментарий исходника

```
Called to query the tool tip text for this widget, but will return an empty text for toolbar items
when a menu for that toolbar is already open

@param	ToolTipText	Tool tip text to display, if possible

@return	Tool tip text, or an empty text if filtered out
```

<a id="sym-1141994"></a>

## SViewportToolBarComboMenu::OnMenuClicked

Source/Editor/UnrealEd/Public/SViewportToolBarComboMenu.h, строка 94 · prototype

```
FReply SViewportToolBarComboMenu::OnMenuClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132795)

Комментарий исходника

```
Called when the menu button is clicked.  Will toggle the visibility of the menu content
```

<a id="sym-1141995"></a>

## SViewportToolBarComboMenu::OnMouseEnter

Source/Editor/UnrealEd/Public/SViewportToolBarComboMenu.h, строка 100 · prototype

```
void SViewportToolBarComboMenu::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132796)

Комментарий исходника

```
Called when the mouse enters a menu button.  If there was a menu previously opened
we open this menu automatically
```

<a id="sym-1141996"></a>

## SViewportToolBarIconMenu::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SViewportToolBarIconMenu.h, строка 32 · function

```
SViewportToolBarIconMenu::SLATE_BEGIN_ARGS(SViewportToolBarIconMenu)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1141997"></a>

## SViewportToolBarIconMenu::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SViewportToolBarIconMenu.h, строка 35 · prototype

```
SViewportToolBarIconMenu::SLATE_ARGUMENT(TSharedPtr<class SViewportToolBar>,ParentToolBar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
We need to know about the toolbar we are in
```

<a id="sym-1141998"></a>

## SViewportToolBarIconMenu::SLATE_EVENT

Source/Editor/UnrealEd/Public/SViewportToolBarIconMenu.h, строка 38 · prototype

```
SViewportToolBarIconMenu::SLATE_EVENT(FOnGetContent,OnGetMenuContent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Content for the drop down menu
```

<a id="sym-1141999"></a>

## SViewportToolBarIconMenu::OnMenuClicked

Source/Editor/UnrealEd/Public/SViewportToolBarIconMenu.h, строка 62 · prototype

```
FReply SViewportToolBarIconMenu::OnMenuClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132798)

Комментарий исходника

```
Called when the menu button is clicked.  Will toggle the visibility of the menu content
```

<a id="sym-1142000"></a>

## SViewportToolBarIconMenu::OnMouseEnter

Source/Editor/UnrealEd/Public/SViewportToolBarIconMenu.h, строка 68 · prototype

```
void SViewportToolBarIconMenu::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132799)

Комментарий исходника

```
Called when the mouse enters a menu button.  If there was a menu previously opened
we open this menu automatically
```

