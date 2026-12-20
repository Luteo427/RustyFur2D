# Записи 1022001–1023000

[По модулям](README.md) · [Предыдущий том](symbols-1022.md) · [Следующий том](symbols-1024.md)

<a id="sym-1022001"></a>

## FCurveEditorSelection::OnSelectionChanged

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 169 · prototype

```
UE_API FSimpleMulticastDelegate & FCurveEditorSelection::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020726)

Комментарий исходника

```
Invoked when the selection changes.
```

<a id="sym-1022002"></a>

## FCurveEditorSelection::Add

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 176 · prototype

```
UE_API void FCurveEditorSelection::Add(FCurvePointHandle InHandle)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020727)

Комментарий исходника

```
Add a point handle to this selection, changing the selection type if necessary.
```

<a id="sym-1022003"></a>

## FCurveEditorSelection::Add

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 181 · prototype

```
UE_API void FCurveEditorSelection::Add(FCurveModelID CurveID,ECurvePointType PointType,FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020728)

Комментарий исходника

```
Add a key handle to this selection, changing the selection type if necessary.
```

<a id="sym-1022004"></a>

## FCurveEditorSelection::Add

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 186 · prototype

```
UE_API void FCurveEditorSelection::Add(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020729)

Комментарий исходника

```
Add key handles to this selection, changing the selection type if necessary.
```

<a id="sym-1022005"></a>

## FCurveEditorSelection::Replace

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 194 · prototype

```
UE_API void FCurveEditorSelection::Replace(const TMap<FCurveModelID,FKeyHandleSet> & InCurveToSelectedKeys)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020730)

Комментарий исходника

```
Replaces the current key selection in one batched update using prebuilt per-curve key-handle sets.
Curves that are invalid or read-only are skipped using the same validation rules as Add(...).

@param InCurveToSelectedKeys Map of curve IDs to the exact selected keys to apply for each curve.
```

<a id="sym-1022006"></a>

## FCurveEditorSelection::Replace

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 204 · prototype

```
UE_API void FCurveEditorSelection::Replace(const TMap<FCurveModelID,TArray<FKeyHandle>> & InCurveToSelectedKeys,const ECurvePointType InPointType)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020732)

Комментарий исходника

```
Replaces the current key selection in one batched update using raw per-curve key-handle arrays.
Curves that are invalid or read-only are skipped using the same validation rules as Add(...).
All keys supplied for a given curve are associated with InPointType.

@param InCurveToSelectedKeys Map of curve IDs to the selected key handles to apply for each curve.
@param InPointType Point type to assign to every supplied key handle.
```

<a id="sym-1022007"></a>

## FCurveEditorSelection::Toggle

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 211 · prototype

```
UE_API void FCurveEditorSelection::Toggle(FCurvePointHandle InHandle)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020733)

Комментарий исходника

```
Toggle the selection of the specified point handle, changing the selection type if necessary.
```

<a id="sym-1022008"></a>

## FCurveEditorSelection::Toggle

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 216 · prototype

```
UE_API void FCurveEditorSelection::Toggle(FCurveModelID CurveID,ECurvePointType PointType,FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020734)

Комментарий исходника

```
Toggle the selection of the specified key handle, changing the selection type if necessary.
```

<a id="sym-1022009"></a>

## FCurveEditorSelection::Toggle

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 221 · prototype

```
UE_API void FCurveEditorSelection::Toggle(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020735)

Комментарий исходника

```
Toggle the selection of the specified key handles, changing the selection type if necessary.
```

<a id="sym-1022010"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 228 · prototype

```
UE_API void FCurveEditorSelection::Remove(FCurvePointHandle InHandle)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020736)

Комментарий исходника

```
Remove the specified point handle from the selection
```

<a id="sym-1022011"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 233 · prototype

```
UE_API void FCurveEditorSelection::Remove(FCurveModelID CurveID,ECurvePointType PointType,FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020737)

Комментарий исходника

```
Remove the specified key handle from the selection
```

<a id="sym-1022012"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 238 · prototype

```
UE_API void FCurveEditorSelection::Remove(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020738)

Комментарий исходника

```
Remove the specified key handles from the selection
```

<a id="sym-1022013"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 243 · prototype

```
UE_API void FCurveEditorSelection::Remove(FCurveModelID InCurveID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020739)

Комментарий исходника

```
Remove all key handles associated with the specified curve ID from the selection
```

<a id="sym-1022014"></a>

## FCurveEditorSelection::Clear

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 248 · prototype

```
UE_API void FCurveEditorSelection::Clear()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020715)

Комментарий исходника

```
Clear the selection entirely
```

<a id="sym-1022015"></a>

## FCurveEditorSelection::SerializeSelection

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 253 · prototype

```
UE_API void FCurveEditorSelection::SerializeSelection(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020717)

Комментарий исходника

```
Serializes the SerialNumber and CurveToSelectedKeys.
```

<a id="sym-1022016"></a>

## FCurveEditorSelection::IncrementOnSelectionChangedSuppressionCount

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 270 · prototype

```
void FCurveEditorSelection::IncrementOnSelectionChangedSuppressionCount()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020724)

Комментарий исходника

```
Prevents OnSelectionChanged from being Broadcast until a matching call to DecrementOnSelectionChangedSuppressionCount is made.
```

<a id="sym-1022017"></a>

## FCurveEditorSelection::DecrementOnSelectionChangedSuppressionCount

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 272 · prototype

```
void FCurveEditorSelection::DecrementOnSelectionChangedSuppressionCount()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020725)

Комментарий исходника

```
Allows OnSelectionChanged to be Broadcast if the counter reaches 0. Invokes OnSelectionChanged if a change has been made since.
```

<a id="sym-1022018"></a>

## FCurveEditorSelection::AddInternal

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 275 · prototype

```
void FCurveEditorSelection::AddInternal(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys,bool bIncrementSerialNumber=true)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020718)

Комментарий исходника

```
Adds the specified key handles from the selection without validating whether CurveId and Keys exists in the owning curve editor.
```

<a id="sym-1022019"></a>

## FCurveEditorSelection::PostChangesMade

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 278 · prototype

```
void FCurveEditorSelection::PostChangesMade()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020719)

Комментарий исходника

```
Shared logic after some changes have been made.
```

<a id="sym-1022020"></a>

## FCustomColorForChannel::FCustomColorForChannel

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 78 · function

```
FCustomColorForChannel::FCustomColorForChannel()
```

AST · строки 78–78

```
78 Инициализирует — : Object(nullptr), Color(1.0f, 1.0f, 1.0f, 1.0f)
78 Пустое тело функции.
```

<a id="sym-1022021"></a>

## FCustomColorForSpaceSwitch::FCustomColorForSpaceSwitch

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 96 · function

```
FCustomColorForSpaceSwitch::FCustomColorForSpaceSwitch()
```

AST · строки 96–96

```
96 Инициализирует — : Color(1.0f, 1.0f, 1.0f, 1.0f)
96 Пустое тело функции.
```

<a id="sym-1022022"></a>

## UCurveEditorSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 112 · prototype

```
UCurveEditorSettings::DECLARE_MULTICAST_DELEGATE(FOnCustomColorsChanged)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCustomColorsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022023"></a>

## UCurveEditorSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 113 · prototype

```
UCurveEditorSettings::DECLARE_MULTICAST_DELEGATE(FOnAxisSnappingChanged)
```

Явное объявление · строки 113–113

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAxisSnappingChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022024"></a>

## UCurveEditorSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 114 · prototype

```
UCurveEditorSettings::DECLARE_MULTICAST_DELEGATE(FOnShowValueIndicatorsChanged)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnShowValueIndicatorsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022025"></a>

## UCurveEditorSettings::UCurveEditorSettings

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 116 · prototype

```
UE_API UCurveEditorSettings::UCurveEditorSettings()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020749)

<a id="sym-1022026"></a>

## UCurveEditorSettings::AllowMousePan

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 119 · prototype

```
bool UCurveEditorSettings::AllowMousePan(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020750)

Комментарий исходника

```
Get whether the mouse event allows panning or editing
```

<a id="sym-1022027"></a>

## UCurveEditorSettings::AllowMouseEdit

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 120 · prototype

```
bool UCurveEditorSettings::AllowMouseEdit(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020751)

<a id="sym-1022028"></a>

## UCurveEditorSettings::GetAutoFrameCurveEditor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 123 · prototype

```
UE_API bool UCurveEditorSettings::GetAutoFrameCurveEditor() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020752)

Комментарий исходника

```
Gets whether or not the curve editor auto frames the selected curves.
```

<a id="sym-1022029"></a>

## UCurveEditorSettings::SetAutoFrameCurveEditor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 125 · prototype

```
UE_API void UCurveEditorSettings::SetAutoFrameCurveEditor(bool InbAutoFrameCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020753)

Комментарий исходника

```
Sets whether or not the curve editor auto frames the selected curves.
```

<a id="sym-1022030"></a>

## UCurveEditorSettings::GetShowTransportControls

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 128 · prototype

```
UE_API bool UCurveEditorSettings::GetShowTransportControls() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020754)

Комментарий исходника

```
Gets whether or not the curve editor shows the transport controls panel.
```

<a id="sym-1022031"></a>

## UCurveEditorSettings::SetShowTransportControls

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 130 · prototype

```
UE_API void UCurveEditorSettings::SetShowTransportControls(const bool bInShow)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020755)

Комментарий исходника

```
Sets whether or not the curve editor shows the transport controls panel.
```

<a id="sym-1022032"></a>

## UCurveEditorSettings::GetShowBars

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 133 · prototype

```
UE_API bool UCurveEditorSettings::GetShowBars() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020756)

Комментарий исходника

```
Gets whether or not the curve editor shows key bar style curves, like for constraints and spaces.
```

<a id="sym-1022033"></a>

## UCurveEditorSettings::SetShowBars

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 135 · prototype

```
UE_API void UCurveEditorSettings::SetShowBars(bool InShowBars)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020757)

Комментарий исходника

```
Sets whether or not the curve editor shows key bar style curves, like for constraints and spaces.
```

<a id="sym-1022034"></a>

## UCurveEditorSettings::GetFrameInputPadding

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 138 · prototype

```
UE_API int32 UCurveEditorSettings::GetFrameInputPadding() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020758)

Комментарий исходника

```
Gets the number of pixels to pad input framing
```

<a id="sym-1022035"></a>

## UCurveEditorSettings::SetFrameInputPadding

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 140 · prototype

```
UE_API void UCurveEditorSettings::SetFrameInputPadding(int32 InFrameInputPadding)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020759)

Комментарий исходника

```
Sets the number of pixels to pad input framing
```

<a id="sym-1022036"></a>

## UCurveEditorSettings::GetFrameOutputPadding

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 143 · prototype

```
UE_API int32 UCurveEditorSettings::GetFrameOutputPadding() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020760)

Комментарий исходника

```
Gets the number of pixels to pad output framing
```

<a id="sym-1022037"></a>

## UCurveEditorSettings::SetFrameOutputPadding

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 145 · prototype

```
UE_API void UCurveEditorSettings::SetFrameOutputPadding(int32 InFrameOutputPadding)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020761)

Комментарий исходника

```
Sets the number of pixels to pad output framing
```

<a id="sym-1022038"></a>

## UCurveEditorSettings::GetShowBufferedCurves

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 148 · prototype

```
UE_API bool UCurveEditorSettings::GetShowBufferedCurves() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020762)

Комментарий исходника

```
Gets whether or not to show buffered curves in the curve editor.
```

<a id="sym-1022039"></a>

## UCurveEditorSettings::SetShowBufferedCurves

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 150 · prototype

```
UE_API void UCurveEditorSettings::SetShowBufferedCurves(bool InbShowBufferedCurves)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020763)

Комментарий исходника

```
Sets whether or not to show buffered curves in the curve editor.
```

<a id="sym-1022040"></a>

## UCurveEditorSettings::GetCubicAddKeyPrefersUserTangent

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 154 · prototype

```
UE_API bool UCurveEditorSettings::GetCubicAddKeyPrefersUserTangent() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020764)

Комментарий исходника

```
Get whether inserted key will be user tangent when possible.
```

<a id="sym-1022041"></a>

## UCurveEditorSettings::SetCubicAddKeyPrefersUserTangent

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 156 · prototype

```
UE_API void UCurveEditorSettings::SetCubicAddKeyPrefersUserTangent(bool bInCubicAddKeyPrefersUserTangent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020765)

Комментарий исходника

```
Sets wGet whether inserted key will be user tangent when possible.
```

<a id="sym-1022042"></a>

## UCurveEditorSettings::GetShowCurveEditorCurveToolTips

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 159 · prototype

```
UE_API bool UCurveEditorSettings::GetShowCurveEditorCurveToolTips() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020766)

Комментарий исходника

```
Gets whether or not to show curve tool tips in the curve editor.
```

<a id="sym-1022043"></a>

## UCurveEditorSettings::SetShowCurveEditorCurveToolTips

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 161 · prototype

```
UE_API void UCurveEditorSettings::SetShowCurveEditorCurveToolTips(bool InbShowCurveEditorCurveToolTips)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020767)

Комментарий исходника

```
Sets whether or not to show curve tool tips in the curve editor.
```

<a id="sym-1022044"></a>

## UCurveEditorSettings::GetTangentVisibility

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 164 · prototype

```
UE_API ECurveEditorTangentVisibility UCurveEditorSettings::GetTangentVisibility() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020768)

Комментарий исходника

```
Gets the current tangent visibility.
```

<a id="sym-1022045"></a>

## UCurveEditorSettings::SetTangentVisibility

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 166 · prototype

```
UE_API void UCurveEditorSettings::SetTangentVisibility(ECurveEditorTangentVisibility InTangentVisibility)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020769)

Комментарий исходника

```
Sets the current tangent visibility.
```

<a id="sym-1022046"></a>

## UCurveEditorSettings::GetZoomPosition

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 169 · prototype

```
UE_API ECurveEditorZoomPosition UCurveEditorSettings::GetZoomPosition() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020770)

Комментарий исходника

```
Get zoom in/out position (mouse position or current time).
```

<a id="sym-1022047"></a>

## UCurveEditorSettings::SetZoomPosition

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 171 · prototype

```
UE_API void UCurveEditorSettings::SetZoomPosition(ECurveEditorZoomPosition InZoomPosition)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020771)

Комментарий исходника

```
Set zoom in/out position (mouse position or current time).
```

<a id="sym-1022048"></a>

## UCurveEditorSettings::GetSnapAxis

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 174 · prototype

```
UE_API ECurveEditorSnapAxis UCurveEditorSettings::GetSnapAxis() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020772)

Комментарий исходника

```
Get snap axis.
```

<a id="sym-1022049"></a>

## UCurveEditorSettings::SetSnapAxis

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 176 · prototype

```
UE_API void UCurveEditorSettings::SetSnapAxis(ECurveEditorSnapAxis InSnapAxis)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020773)

Комментарий исходника

```
Set snap axis.
```

<a id="sym-1022050"></a>

## UCurveEditorSettings::GetSnapTimeToSelection

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 179 · prototype

```
UE_API bool UCurveEditorSettings::GetSnapTimeToSelection() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020774)

Комментарий исходника

```
Get whether to snap the time to the currently selected key.
```

<a id="sym-1022051"></a>

## UCurveEditorSettings::SetSnapTimeToSelection

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 181 · prototype

```
UE_API void UCurveEditorSettings::SetSnapTimeToSelection(bool bInSnapTimeToSelection)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020775)

Комментарий исходника

```
Set whether to snap the time to the currently selected key.
```

<a id="sym-1022052"></a>

## UCurveEditorSettings::SetSelectionColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 184 · prototype

```
UE_API void UCurveEditorSettings::SetSelectionColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020777)

Комментарий исходника

```
Set the selection color.
```

<a id="sym-1022053"></a>

## UCurveEditorSettings::GetSelectionColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 186 · prototype

```
UE_API FLinearColor UCurveEditorSettings::GetSelectionColor() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020776)

Комментарий исходника

```
Get the selection color.
```

<a id="sym-1022054"></a>

## UCurveEditorSettings::GetCustomColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 189 · prototype

```
UE_API TOptional<FLinearColor> UCurveEditorSettings::GetCustomColor(UClass * InClass,const FString & InPropertyName) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020778)

Комментарий исходника

```
Get custom color for object and property if it exists, if it doesn't the optional won't be set
```

<a id="sym-1022055"></a>

## UCurveEditorSettings::SetCustomColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 191 · prototype

```
UE_API void UCurveEditorSettings::SetCustomColor(UClass * InClass,const FString & InPropertyName,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020779)

Комментарий исходника

```
Set Custom Color for the specified parameters.
```

<a id="sym-1022056"></a>

## UCurveEditorSettings::DeleteCustomColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 193 · prototype

```
UE_API void UCurveEditorSettings::DeleteCustomColor(UClass * InClass,const FString & InPropertyName)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020780)

Комментарий исходника

```
Delete Custom Color for the specified parameters.
```

<a id="sym-1022057"></a>

## UCurveEditorSettings::GetOnCustomColorsChanged

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 196 · function

```
FOnCustomColorsChanged & UCurveEditorSettings::GetOnCustomColorsChanged()
```

Границы Ctags · строки 196–196

```
196 Возвращает OnCustomColorsChangedEvent
```

<a id="sym-1022058"></a>

## UCurveEditorSettings::GetOnAxisSnappingChanged

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 198 · function

```
FOnAxisSnappingChanged & UCurveEditorSettings::GetOnAxisSnappingChanged()
```

Границы Ctags · строки 198–198

```
198 Возвращает OnAxisSnappingChangedEvent
```

<a id="sym-1022059"></a>

## UCurveEditorSettings::OnShowValueIndicatorsChanged

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 200 · function

```
FOnShowValueIndicatorsChanged & UCurveEditorSettings::OnShowValueIndicatorsChanged()
```

Границы Ctags · строки 200–200

```
200 Возвращает OnShowValueIndicatorsChangedEvent
```

<a id="sym-1022060"></a>

## UCurveEditorSettings::GetSpaceSwitchColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 203 · prototype

```
UE_API TOptional<FLinearColor> UCurveEditorSettings::GetSpaceSwitchColor(const FString & InControlName) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020781)

Комментарий исходника

```
Get custom color for space name. Parent and World are reserved names and will be used instead of the specified control name.
```

<a id="sym-1022061"></a>

## UCurveEditorSettings::SetSpaceSwitchColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 205 · prototype

```
UE_API void UCurveEditorSettings::SetSpaceSwitchColor(const FString & InControlName,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020782)

Комментарий исходника

```
Set Custom Space SwitchColor for the specified control name.
```

<a id="sym-1022062"></a>

## UCurveEditorSettings::DeleteSpaceSwitchColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 207 · prototype

```
UE_API void UCurveEditorSettings::DeleteSpaceSwitchColor(const FString & InControlName)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020783)

Комментарий исходника

```
Delete Custom Space Switch Color for the specified control name.
```

<a id="sym-1022063"></a>

## UCurveEditorSettings::GetNextRandomColor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 210 · prototype

```
UE_API FLinearColor UCurveEditorSettings::GetNextRandomColor()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020788)

Комментарий исходника

```
Helper function to get next random linear color
```

<a id="sym-1022064"></a>

## UCurveEditorSettings::GetTreeViewWidth

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 213 · function

```
float UCurveEditorSettings::GetTreeViewWidth() const
```

AST · строки 213–213

```
213 Возвращает TreeViewWidth
```

<a id="sym-1022065"></a>

## UCurveEditorSettings::SetTreeViewWidth

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 215 · prototype

```
UE_API void UCurveEditorSettings::SetTreeViewWidth(float InTreeViewWidth)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020789)

Комментарий исходника

```
Sets the tree view width percentage
```

<a id="sym-1022066"></a>

## UCurveEditorSettings::GetMarqueePointSensitivity

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 218 · function

```
float UCurveEditorSettings::GetMarqueePointSensitivity() const
```

Возвращает результат FMath::Clamp с аргументами MarqueePointSensitivity, 0.f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает FMath::Clamp(MarqueePointSensitivity, 0.f, 1.f)
```

<a id="sym-1022067"></a>

## UCurveEditorSettings::SetMarqueePointSensitivity

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 220 · prototype

```
UE_API void UCurveEditorSettings::SetMarqueePointSensitivity(float InMarqueePointSensitivity)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020790)

Комментарий исходника

```
Sets how sensitive the selection marquee should be when selecting points.
```

<a id="sym-1022068"></a>

## UCurveEditorSettings::GetShowValueIndicators

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 223 · function

```
bool UCurveEditorSettings::GetShowValueIndicators() const
```

AST · строки 223–223

```
223 Возвращает bShowValueIndicators
```

<a id="sym-1022069"></a>

## UCurveEditorSettings::SetShowValueIndicators

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 225 · prototype

```
UE_API void UCurveEditorSettings::SetShowValueIndicators(bool bValue)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020791)

Комментарий исходника

```
Sets whether to draw a value indicator line for the minimum and maximum key in the selected key range.
```

<a id="sym-1022070"></a>

## UCurveEditorSettings::GetScrubTimeStartFromCursor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 228 · prototype

```
UE_API bool UCurveEditorSettings::GetScrubTimeStartFromCursor() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020784)

Комментарий исходника

```
Gets whether or not scrubbing time hot key starts from cursor.
```

<a id="sym-1022071"></a>

## UCurveEditorSettings::SetScrubTimeStartFromCursor

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 230 · prototype

```
UE_API void UCurveEditorSettings::SetScrubTimeStartFromCursor(bool bInValue)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020785)

Комментарий исходника

```
Sets whether or not scrubbing time hot key starts from cursor.
```

<a id="sym-1022072"></a>

## UCurveEditorSettings::GetMiddleMouseButtonAddsKey

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 233 · prototype

```
UE_API bool UCurveEditorSettings::GetMiddleMouseButtonAddsKey() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020786)

Комментарий исходника

```
Gets whether middle mouse button adds a keyframe in the curve editor.
```

<a id="sym-1022073"></a>

## UCurveEditorSettings::SetMiddleMouseButtonAddsKey

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 235 · prototype

```
UE_API void UCurveEditorSettings::SetMiddleMouseButtonAddsKey(bool bInValue)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020787)

Комментарий исходника

```
Sets whether middle mouse button adds a keyframe in the curve editor.
```

<a id="sym-1022074"></a>

## UCurveEditorSettings::PostEditChangeProperty

Source/Editor/CurveEditor/Public/CurveEditorSettings.h, строка 239 · prototype

```
UE_API void UCurveEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020792)

<a id="sym-1022075"></a>

## FCurveSnapMetrics::FCurveSnapMetrics

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 14 · function

```
FCurveSnapMetrics::FCurveSnapMetrics()
```

AST · строки 14–18

```
16 Записывает в bSnapOutputValues значение 0
17 Записывает в bSnapInputValues значение 0
```

<a id="sym-1022076"></a>

## FCurveSnapMetrics::SnapInputSeconds

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 33 · function

```
double FCurveSnapMetrics::SnapInputSeconds(double InputTime) const
```

AST · строки 33–36

```
35 Возвращает bSnapInputValues && InputSnapRate.IsValid() ? (InputTime * InputSnapRate).RoundToFrame() / InputSnapRate : InputTime
```

<a id="sym-1022077"></a>

## FCurveSnapMetrics::SnapOutput

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 39 · function

```
double FCurveSnapMetrics::SnapOutput(double OutputValue) const
```

AST · строки 39–44

```
41 Возвращает bSnapOutputValues && !AllGridLines.IsEmpty() ? *Algo::MinElement(AllGridLines, [OutputValue](double Val1, double Val2) { return FMath::Abs(Val1 - OutputValue) < FMath::Abs(Val2 - OutputValue); } ) : OutputValue
```

<a id="sym-1022078"></a>

## FCurveSnapMetrics::SnapOutput::__anon57fe7e4f0102

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 42 · function

```
FCurveSnapMetrics::SnapOutput::__anon57fe7e4f0102(double Val1, double Val2)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [OutputValue]
42 Возвращает FMath::Abs(Val1 - OutputValue) < FMath::Abs(Val2 - OutputValue)
```

<a id="sym-1022079"></a>

## FCurveEditorAxisSnap::FSnapState::FSnapState

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 58 · function

```
FCurveEditorAxisSnap::FSnapState::FSnapState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Reset()
```

<a id="sym-1022080"></a>

## FCurveEditorAxisSnap::FSnapState::Reset

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 63 · function

```
void FCurveEditorAxisSnap::FSnapState::Reset()
```

AST · строки 63–69

```
65 Записывает в MouseLockVector значение FVector2D::UnitVector
66 Записывает в MousePosOnShiftStart значение FVector2D::ZeroVector
67 Записывает в bHasPassedThreshold значение false
68 Записывает в bHasStartPosition значение false
```

<a id="sym-1022081"></a>

## FCurveEditorAxisSnap::FCurveEditorAxisSnap

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 80 · function

```
FCurveEditorAxisSnap::FCurveEditorAxisSnap()
```

Выполняет присваивание RestrictedAxisList из ECurveEditorSnapAxis::CESA_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в RestrictedAxisList значение ECurveEditorSnapAxis::CESA_None
```

<a id="sym-1022082"></a>

## FCurveEditorAxisSnap::GetSnappedPosition

Source/Editor/CurveEditor/Public/CurveEditorSnapMetrics.h, строка 94 · function

```
FVector2D FCurveEditorAxisSnap::GetSnappedPosition(const FVector2D & InitialPosition,const FVector2D & LastPosition,const FVector2D & CurrentPosition,const FPointerEvent & MouseEvent,FSnapState & InOutSnapState,const bool bIgnoreAxisLock=false)
```

AST · строки 94–152

```
103 Объявляет — FVector2D MouseLockVector = FVector2D::UnitVector;
105 Если (MouseEvent.IsShiftDown())
107   Если (!InOutSnapState.bHasStartPosition)
109     Записывает в InOutSnapState.MousePosOnShiftStart значение LastPosition
110     Записывает в InOutSnapState.bHasStartPosition значение true
113   Если (!InOutSnapState.bHasPassedThreshold)
115     Записывает в InOutSnapState.MouseLockVector значение MouseLockVector
118     Объявляет — const FVector2D DragDelta = CurrentPosition - InOutSnapState.MousePosOnShiftStart;
119     Если (DragDelta.Size() > 0.001f)
121       Записывает в InOutSnapState.bHasPassedThreshold значение true
122       Записывает в InOutSnapState.MouseLockVector значение FVector2D::UnitVector
123       Если (FMath::Abs(DragDelta.X) > FMath::Abs(DragDelta.Y))
125         Записывает в InOutSnapState.MouseLockVector.Y значение 0
127       Иначе
129         Записывает в InOutSnapState.MouseLockVector.X значение 0
134   Записывает в MouseLockVector значение InOutSnapState.MouseLockVector
136 Иначе
139   Вызывает InOutSnapState.Reset()
141   Если (!bIgnoreAxisLock && RestrictedAxisList == ECurveEditorSnapAxis::CESA_X)
143     Записывает в MouseLockVector.Y значение 0
145   Иначе
145     Если (!bIgnoreAxisLock && RestrictedAxisList == ECurveEditorSnapAxis::CESA_Y)
147       Записывает в MouseLockVector.X значение 0
151 Возвращает InitialPosition + (CurrentPosition - InitialPosition) * MouseLockVector
```

<a id="sym-1022083"></a>

## ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(ECurveEditorViewID)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022084"></a>

## FCurveModelID::FCurveModelID

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 53 · function

```
FCurveModelID::FCurveModelID()
```

AST · строки 53–53

```
53 Инициализирует — : ID(0)
53 Пустое тело функции.
```

<a id="sym-1022085"></a>

## FCurveModelID::Unique

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 58 · prototype

```
UE_API FCurveModelID FCurveModelID::Unique()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020510)

Комментарий исходника

```
Generate a new curve model ID
```

<a id="sym-1022086"></a>

## FCurveModelID::IsValid

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 63 · function

```
bool FCurveModelID::IsValid() const
```

Результат определяет оператор != для левого операнда ID и правого операнда 0.

AST · строки 63–63

```
63 Возвращает ID != 0
```

<a id="sym-1022087"></a>

## operator ==

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 68 · function

```
bool operator ==(FCurveModelID A,FCurveModelID B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 68–71

```
70 Возвращает A.ID == B.ID
```

<a id="sym-1022088"></a>

## operator !=

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 76 · function

```
bool operator !=(FCurveModelID A,FCurveModelID B)
```

Результат определяет оператор != для левого операнда A.ID и правого операнда B.ID.

AST · строки 76–79

```
78 Возвращает A.ID != B.ID
```

<a id="sym-1022089"></a>

## operator <

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 84 · function

```
bool operator <(FCurveModelID A,FCurveModelID B)
```

Результат определяет оператор < для левого операнда A.ID и правого операнда B.ID.

AST · строки 84–87

```
86 Возвращает A.ID < B.ID
```

<a id="sym-1022090"></a>

## GetTypeHash

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 92 · function

```
uint32 GetTypeHash(FCurveModelID In)
```

Возвращает результат GetTypeHash с аргументами In.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает GetTypeHash(In.ID)
```

<a id="sym-1022091"></a>

## operator <<

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 100 · function

```
FArchive & operator <<(FArchive & Ar,FCurveModelID & Handle)
```

Границы Ctags · строки 100–104

```
102 Операция — Ar << Handle.ID
103 Возвращает Ar
```

<a id="sym-1022092"></a>

## FCurvePointHandle::FCurvePointHandle

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 120 · function

```
FCurvePointHandle::FCurvePointHandle(FCurveModelID InCurveID,ECurvePointType InPointType,FKeyHandle InKeyHandle)
```

AST · строки 120–122

```
121 Инициализирует — : CurveID(InCurveID), PointType(InPointType), KeyHandle(InKeyHandle)
122 Пустое тело функции.
```

<a id="sym-1022093"></a>

## FCurveEditorTreeItemID::FCurveEditorTreeItemID

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 134 · function

```
FCurveEditorTreeItemID::FCurveEditorTreeItemID()
```

AST · строки 134–136

```
135 Инициализирует — : Value(0)
136 Пустое тело функции.
```

<a id="sym-1022094"></a>

## operator ==

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 138 · function

```
bool operator ==(FCurveEditorTreeItemID A,FCurveEditorTreeItemID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 138–141

```
140 Возвращает A.Value == B.Value
```

<a id="sym-1022095"></a>

## operator !=

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 143 · function

```
bool operator !=(FCurveEditorTreeItemID A,FCurveEditorTreeItemID B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 143–146

```
145 Возвращает A.Value != B.Value
```

<a id="sym-1022096"></a>

## GetTypeHash

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 148 · function

```
uint32 GetTypeHash(FCurveEditorTreeItemID ID)
```

Возвращает результат GetTypeHash с аргументами ID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает GetTypeHash(ID.Value)
```

<a id="sym-1022097"></a>

## FCurveEditorTreeItemID::Invalid

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 153 · function

```
FCurveEditorTreeItemID FCurveEditorTreeItemID::Invalid()
```

Возвращает результат FCurveEditorTreeItemID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FCurveEditorTreeItemID()
```

<a id="sym-1022098"></a>

## FCurveEditorTreeItemID::IsValid

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 158 · function

```
bool FCurveEditorTreeItemID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 158–161

```
160 Возвращает Value != 0
```

<a id="sym-1022099"></a>

## FCurveEditorTreeItemID::GetValue

Source/Editor/CurveEditor/Public/CurveEditorTypes.h, строка 163 · function

```
uint32 FCurveEditorTreeItemID::GetValue() const
```

AST · строки 163–166

```
165 Возвращает Value
```

<a id="sym-1022100"></a>

## FCurveEditorZoomScaleConfig::FCurveEditorZoomScaleConfig

Source/Editor/CurveEditor/Public/CurveEditorZoomScaleConfig.h, строка 76 · function

```
FCurveEditorZoomScaleConfig::FCurveEditorZoomScaleConfig()
```

AST · строки 76–90

```
79 Вызывает HorizontalZoomScale.EditorCurveData.AddKey(0.0, 1.0)
80 Вызывает HorizontalZoomScale.EditorCurveData.AddKey(1.0, 1.0)
81 Записывает в HorizontalZoomScale.EditorCurveData.DefaultValue значение 1.0
83 Записывает в HorizontalZoomScale.EditorCurveData.PostInfinityExtrap значение RCCE_Linear
85 Вызывает VerticalZoomScale.EditorCurveData.AddKey(0.0, 1.0)
86 Вызывает VerticalZoomScale.EditorCurveData.AddKey(1.0, 1.0)
87 Записывает в VerticalZoomScale.EditorCurveData.DefaultValue значение 1.0
89 Записывает в VerticalZoomScale.EditorCurveData.PostInfinityExtrap значение RCCE_Linear
```

<a id="sym-1022101"></a>

## FCurveEditorZoomScaleConfig::GetMouseWheelZoomMultiplierClamped

Source/Editor/CurveEditor/Public/CurveEditorZoomScaleConfig.h, строка 92 · function

```
double FCurveEditorZoomScaleConfig::GetMouseWheelZoomMultiplierClamped() const
```

Возвращает результат FMath::Max с аргументами MouseWheelZoomMultiplier, 0.05. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FMath::Max(MouseWheelZoomMultiplier, 0.05)
```

<a id="sym-1022102"></a>

## FCurveEditorZoomScaleConfig::EvalHorizontalZoom

Source/Editor/CurveEditor/Public/CurveEditorZoomScaleConfig.h, строка 99 · function

```
double FCurveEditorZoomScaleConfig::EvalHorizontalZoom(double InAxisSize) const
```

AST · строки 99–104

```
101 Объявляет — const double Factor = HorizontalZoomScale.EditorCurveData.Eval(InAxisSize);
102 Объявляет — const bool bIsZoomingIn = Factor < 0.f;
103 Возвращает bIsZoomingIn ? FMath::Clamp(Factor, 0.05, 1.f) : FMath::Max(0.05, Factor)
```

<a id="sym-1022103"></a>

## FCurveEditorZoomScaleConfig::EvalVerticalZoom

Source/Editor/CurveEditor/Public/CurveEditorZoomScaleConfig.h, строка 111 · function

```
double FCurveEditorZoomScaleConfig::EvalVerticalZoom(double InAxisSize) const
```

AST · строки 111–116

```
113 Объявляет — const double Factor = VerticalZoomScale.EditorCurveData.Eval(InAxisSize);
114 Объявляет — const bool bIsZoomingIn = Factor < 0.f;
115 Возвращает bIsZoomingIn ? FMath::Clamp(Factor, 0.05, 1.f) : FMath::Max(0.05, Factor)
```

<a id="sym-1022104"></a>

## FCurveModel::FCurveModel

Source/Editor/CurveEditor/Public/CurveModel.h, строка 56 · function

```
FCurveModel::FCurveModel()
```

AST · строки 56–60

```
57 Инициализирует — : Color(0.2f,0.2f,0.2f) , bKeyDrawEnabled(true) , SupportedViews(ECurveEditorViewID::ANY_BUILT_IN)
60 Пустое тело функции.
```

<a id="sym-1022105"></a>

## FCurveModel::~FCurveModel

Source/Editor/CurveEditor/Public/CurveModel.h, строка 62 · function

```
FCurveModel::~FCurveModel()
```

AST · строки 62–65

```
64 Вызывает ensureMsgf(!IsInChangeScope(), TEXT("Change scope was not closed"))
```

<a id="sym-1022106"></a>

## FCurveModel::GetCurve

Source/Editor/CurveEditor/Public/CurveModel.h, строка 70 · prototype

```
const void * FCurveModel::GetCurve() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022107"></a>

## FCurveModel::Modify

Source/Editor/CurveEditor/Public/CurveModel.h, строка 75 · prototype

```
void FCurveModel::Modify()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022108"></a>

## FCurveModel::DrawCurve

Source/Editor/CurveEditor/Public/CurveModel.h, строка 84 · prototype

```
void FCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022109"></a>

## FCurveModel::DrawCurveToCachePool

Source/Editor/CurveEditor/Public/CurveModel.h, строка 95 · function

```
UE::CurveEditor::ICurveEditorCurveCachePool * FCurveModel::DrawCurveToCachePool(const TSharedRef<FCurveEditor> & CurveEditor,const UE::CurveEditor::FCurveDrawParamsHandle & CurveDrawParamsHandle,const FCurveEditorScreenSpace & ScreenSpace)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 95–101

```
100 Возвращает nullptr
```

<a id="sym-1022110"></a>

## FCurveModel::GetKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 104 · function

```
void FCurveModel::GetKeys(const FCurveEditor & CurveEditor,double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

Передаёт управление GetKeys с аргументами MinTime, MaxTime, MinValue, MaxValue, OutKeyHandles. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает GetKeys(MinTime, MaxTime, MinValue, MaxValue, OutKeyHandles)
```

<a id="sym-1022111"></a>

## FCurveModel::GetKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 118 · prototype

```
void FCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022112"></a>

## FCurveModel::GetAllKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 124 · prototype

```
UE_API void FCurveModel::GetAllKeys(TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020805)

Комментарий исходника

```
Gets all keys in the curve.
Prefer this function over GetKeys because it has the potential to be much faster (GetValueRange evaluation can be slow for bezier curves).
```

<a id="sym-1022113"></a>

## FCurveModel::GetAllKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 129 · function

```
TArray<FKeyHandle> FCurveModel::GetAllKeys() const
```

AST · строки 129–129

```
129 Объявляет — TArray<FKeyHandle> Result;
129 Вызывает GetAllKeys(Result)
129 Возвращает Result
```

<a id="sym-1022114"></a>

## FCurveModel::AddKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 138 · prototype

```
void FCurveModel::AddKeys(TArrayView<const FKeyPosition> InPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles=nullptr)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022115"></a>

## FCurveModel::RemoveKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 141 · function

```
void FCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys)
```

Передаёт управление RemoveKeys с аргументами InKeys, 0.0. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает RemoveKeys(InKeys, 0.0)
```

<a id="sym-1022116"></a>

## FCurveModel::RemoveKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 151 · prototype

```
void FCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022117"></a>

## FCurveModel::PutKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 154 · prototype

```
UE_API void FCurveModel::PutKeys(TConstArrayView<FKeyHandle> InKeys,TConstArrayView<FKeyPosition> InKeyPositions,TConstArrayView<FKeyAttributes> InAttributes)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020806)

Комментарий исходника

```
Adds the given keys if they are not yet present, or overwrites their current data if already present.
```

<a id="sym-1022118"></a>

## FCurveModel::ReplaceKeyHandles

Source/Editor/CurveEditor/Public/CurveModel.h, строка 173 · function

```
void FCurveModel::ReplaceKeyHandles(TConstArrayView<FKeyHandle> InCurrentHandles,TConstArrayView<FKeyHandle> InNewHandles)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1022119"></a>

## FCurveModel::GetKeyPositions

Source/Editor/CurveEditor/Public/CurveModel.h, строка 181 · prototype

```
void FCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022120"></a>

## FCurveModel::SetKeyPositions

Source/Editor/CurveEditor/Public/CurveModel.h, строка 189 · prototype

```
void FCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022121"></a>

## FCurveModel::GetKeyDrawInfo

Source/Editor/CurveEditor/Public/CurveModel.h, строка 198 · prototype

```
void FCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022122"></a>

## FCurveModel::GetTimeRange

Source/Editor/CurveEditor/Public/CurveModel.h, строка 205 · prototype

```
void FCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022123"></a>

## FCurveModel::GetValueRange

Source/Editor/CurveEditor/Public/CurveModel.h, строка 211 · prototype

```
void FCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022124"></a>

## FCurveModel::GetValueRange

Source/Editor/CurveEditor/Public/CurveModel.h, строка 220 · function

```
void FCurveModel::GetValueRange(double InMinTime,double InMaxTime,double & MinValue,double & MaxValue) const
```

Передаёт управление GetValueRange с аргументами MinValue, MaxValue. Сам вызов записан как отдельная инструкция.

AST · строки 220–220

```
220 Вызывает GetValueRange(MinValue, MaxValue)
```

<a id="sym-1022125"></a>

## FCurveModel::GetNumKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 226 · prototype

```
int32 FCurveModel::GetNumKeys() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022126"></a>

## FCurveModel::GetNeighboringKeys

Source/Editor/CurveEditor/Public/CurveModel.h, строка 234 · prototype

```
void FCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022127"></a>

## FCurveModel::GetClosestKeysTo

Source/Editor/CurveEditor/Public/CurveModel.h, строка 247 · prototype

```
UE_API void FCurveModel::GetClosestKeysTo(double InTime,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020809)

Комментарий исходника

```
Finds the key before and after InTime.

If there is a key at InTime, then OutPreviousKeyHandle and OutNextKeyHandle are set to the same value. If there are multiple keys at InTime
(stacked), the implementation can return an arbitrary one as long as it is consistent (e.g. always the "first one") provided the internal state
has not changed.

@param InTime The time near which to search for keys
@param OutPreviousKeyHandle The key with time <= InTime that is closest to InTime. Unset if there is no such key.
@param OutNextKeyHandle The key with time >= InTime that is closest to InTime. Unset if there is no such key.
```

<a id="sym-1022128"></a>

## FCurveModel::GetInterpolationMode

Source/Editor/CurveEditor/Public/CurveModel.h, строка 256 · function

```
TPair<ERichCurveInterpMode,ERichCurveTangentMode> FCurveModel::GetInterpolationMode(const double & InTime,ERichCurveInterpMode DefaultInterpolationMode,ERichCurveTangentMode DefaultTangentMode) const
```

AST · строки 256–259

```
258 Возвращает TPair<ERichCurveInterpMode, ERichCurveTangentMode>(DefaultInterpolationMode, DefaultTangentMode)
```

<a id="sym-1022129"></a>

## FCurveModel::Evaluate

Source/Editor/CurveEditor/Public/CurveModel.h, строка 268 · prototype

```
bool FCurveModel::Evaluate(double InTime,double & OutValue) const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022130"></a>

## FCurveModel::GetKeyAttributes

Source/Editor/CurveEditor/Public/CurveModel.h, строка 281 · function

```
void FCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 281–282

```
282 Пустое тело функции.
```

<a id="sym-1022131"></a>

## FCurveModel::GetKeyAttributesIncludingAutoComputed

Source/Editor/CurveEditor/Public/CurveModel.h, строка 296 · function

```
void FCurveModel::GetKeyAttributesIncludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

Передаёт управление GetKeyAttributes с аргументами InKeys, OutAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает GetKeyAttributes(InKeys, OutAttributes)
```

<a id="sym-1022132"></a>

## FCurveModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/CurveEditor/Public/CurveModel.h, строка 314 · function

```
void FCurveModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 314–315

```
315 Пустое тело функции.
```

<a id="sym-1022133"></a>

## FCurveModel::SetKeyAttributes

Source/Editor/CurveEditor/Public/CurveModel.h, строка 323 · function

```
void FCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

AST · строки 323–324

```
324 Пустое тело функции.
```

<a id="sym-1022134"></a>

## FCurveModel::GetCurveAttributes

Source/Editor/CurveEditor/Public/CurveModel.h, строка 331 · function

```
void FCurveModel::GetCurveAttributes(FCurveAttributes & OutAttributes) const
```

AST · строки 331–332

```
332 Пустое тело функции.
```

<a id="sym-1022135"></a>

## FCurveModel::SetCurveAttributes

Source/Editor/CurveEditor/Public/CurveModel.h, строка 339 · function

```
void FCurveModel::SetCurveAttributes(const FCurveAttributes & InAttributes)
```

AST · строки 339–340

```
340 Пустое тело функции.
```

<a id="sym-1022136"></a>

## FCurveModel::GetInputDisplayOffset

Source/Editor/CurveEditor/Public/CurveModel.h, строка 345 · function

```
double FCurveModel::GetInputDisplayOffset() const
```

AST · строки 345–348

```
347 Возвращает 0.0
```

<a id="sym-1022137"></a>

## FCurveModel::GetColor

Source/Editor/CurveEditor/Public/CurveModel.h, строка 353 · function

```
FLinearColor FCurveModel::GetColor() const
```

AST · строки 353–356

```
355 Возвращает IsReadOnly() ? Color.Desaturate(.6f) : Color
```

<a id="sym-1022138"></a>

## FCurveModel::CreateKeyProxies

Source/Editor/CurveEditor/Public/CurveModel.h, строка 366 · function

```
void FCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 366–367

```
367 Пустое тело функции.
```

<a id="sym-1022139"></a>

## FCurveModel::CreateKeyProxies

Source/Editor/CurveEditor/Public/CurveModel.h, строка 370 · function

```
void FCurveModel::CreateKeyProxies(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 370–371

```
371 Пустое тело функции.
```

<a id="sym-1022140"></a>

## FCurveModel::MakeChildCurves

Source/Editor/CurveEditor/Public/CurveModel.h, строка 377 · function

```
void FCurveModel::MakeChildCurves(TArray<TUniquePtr<FCurveModel>> & OutChildCurves) const
```

AST · строки 377–378

```
378 Пустое тело функции.
```

<a id="sym-1022141"></a>

## FCurveModel::CreateBufferedCurveCopy

Source/Editor/CurveEditor/Public/CurveModel.h, строка 387 · function

```
TUniquePtr<IBufferedCurveModel> FCurveModel::CreateBufferedCurveCopy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 387–390

```
389 Возвращает nullptr
```

<a id="sym-1022142"></a>

## FCurveModel::GetCurveTransform

Source/Editor/CurveEditor/Public/CurveModel.h, строка 395 · function

```
FTransform2d FCurveModel::GetCurveTransform() const
```

Возвращает результат FTransform2d без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает FTransform2d()
```

<a id="sym-1022143"></a>

## FCurveModel::IsReadOnly

Source/Editor/CurveEditor/Public/CurveModel.h, строка 403 · function

```
bool FCurveModel::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 403–406

```
405 Возвращает false
```

<a id="sym-1022144"></a>

## FCurveModel::HasDefaultValue

Source/Editor/CurveEditor/Public/CurveModel.h, строка 411 · function

```
bool FCurveModel::HasDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 411–411

```
411 Возвращает false
```

<a id="sym-1022145"></a>

## FCurveModel::GetDefaultValue

Source/Editor/CurveEditor/Public/CurveModel.h, строка 416 · function

```
double FCurveModel::GetDefaultValue() const
```

AST · строки 416–416

```
416 Возвращает 0.0
```

<a id="sym-1022146"></a>

## FCurveModel::GetOwningObject

Source/Editor/CurveEditor/Public/CurveModel.h, строка 421 · function

```
UObject * FCurveModel::GetOwningObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 421–424

```
423 Возвращает nullptr
```

<a id="sym-1022147"></a>

## FCurveModel::HasChangedAndResetTest

Source/Editor/CurveEditor/Public/CurveModel.h, строка 427 · function

```
bool FCurveModel::HasChangedAndResetTest()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 427–430

```
429 Возвращает true
```

<a id="sym-1022148"></a>

## FCurveModel::AllocateAxes

Source/Editor/CurveEditor/Public/CurveModel.h, строка 435 · function

```
void FCurveModel::AllocateAxes(FCurveEditor * InCurveEditor,TSharedPtr<FCurveEditorAxis> & OutHorizontalAxis,TSharedPtr<FCurveEditorAxis> & OutVerticalAxis) const
```

AST · строки 435–437

```
436 Пустое тело функции.
```

<a id="sym-1022149"></a>

## FCurveModel::GetCurveColorObjectAndName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 443 · function

```
void FCurveModel::GetCurveColorObjectAndName(UObject ** OutObject,FString & OutName) const
```

AST · строки 443–447

```
445 Записывает в *OutObject значение GetOwningObject()
446 Записывает в OutName значение GetIntentionName()
```

<a id="sym-1022150"></a>

## FCurveModel::SetKeyAttributes

Source/Editor/CurveEditor/Public/CurveModel.h, строка 451 · prototype

```
UE_API void FCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,const FKeyAttributes & InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020810)

Комментарий исходника

```
Helper function for assigning a the same attributes to a number of keys
```

<a id="sym-1022151"></a>

## FCurveModel::AddKey

Source/Editor/CurveEditor/Public/CurveModel.h, строка 456 · prototype

```
UE_API TOptional<FKeyHandle> FCurveModel::AddKey(const FKeyPosition & NewKeyPosition,const FKeyAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020811)

Комментарий исходника

```
Helper function for adding a single key to this curve
```

<a id="sym-1022152"></a>

## FCurveModel::OnCurveModified

Source/Editor/CurveEditor/Public/CurveModel.h, строка 460 · function

```
FSimpleMulticastDelegate & FCurveModel::OnCurveModified()
```

Границы Ctags · строки 460–463

```
462 Возвращает CurveModifiedDelegate
```

<a id="sym-1022153"></a>

## FCurveModel::OnPostColorChanged

Source/Editor/CurveEditor/Public/CurveModel.h, строка 466 · function

```
FSimpleMulticastDelegate & FCurveModel::OnPostColorChanged()
```

Границы Ctags · строки 466–469

```
468 Возвращает PostColorChangedDelegate
```

<a id="sym-1022154"></a>

## FCurveModel::GetOwningObjectOrOuter

Source/Editor/CurveEditor/Public/CurveModel.h, строка 477 · prototype

```
UE_API UObject * FCurveModel::GetOwningObjectOrOuter(UClass * Class) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020804)

Комментарий исходника

```
Get the owning object of this curve as the specified type, or search its outer chain if it
is not the specified type. Subclasses can override the UClass-taking virtual below to inject
objects (e.g. a directly-stored UMovieSceneSection on time warp curves whose owning getter
is sequence-outered rather than section-outered).
```

<a id="sym-1022155"></a>

## FCurveModel::GetOwningObjectOrOuter

Source/Editor/CurveEditor/Public/CurveModel.h, строка 480 · function

```
T * FCurveModel::GetOwningObjectOrOuter() const
```

AST · строки 480–483

```
482 Возвращает Cast<T>(GetOwningObjectOrOuter(T::StaticClass()))
```

<a id="sym-1022156"></a>

## FCurveModel::GetShortDisplayName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 492 · function

```
FText FCurveModel::GetShortDisplayName() const
```

AST · строки 492–495

```
494 Возвращает ShortDisplayName
```

<a id="sym-1022157"></a>

## FCurveModel::SetShortDisplayName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 500 · function

```
void FCurveModel::SetShortDisplayName(const FText & InDisplayName)
```

Выполняет присваивание ShortDisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 500–503

```
502 Записывает в ShortDisplayName значение InDisplayName
```

<a id="sym-1022158"></a>

## FCurveModel::GetLongDisplayName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 510 · function

```
FText FCurveModel::GetLongDisplayName() const
```

AST · строки 510–519

```
513 Если (LongDisplayName.IsEmptyOrWhitespace())
515   Возвращает GetShortDisplayName()
518 Возвращает LongDisplayName
```

<a id="sym-1022159"></a>

## FCurveModel::SetLongDisplayName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 524 · function

```
void FCurveModel::SetLongDisplayName(const FText & InLongDisplayName)
```

Выполняет присваивание LongDisplayName из InLongDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 524–527

```
526 Записывает в LongDisplayName значение InLongDisplayName
```

<a id="sym-1022160"></a>

## FCurveModel::GetIntentionName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 541 · function

```
FString FCurveModel::GetIntentionName() const
```

AST · строки 541–544

```
543 Возвращает IntentionName
```

<a id="sym-1022161"></a>

## FCurveModel::SetIntentionName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 550 · function

```
void FCurveModel::SetIntentionName(const FString & InIntentionName)
```

Выполняет присваивание IntentionName из InIntentionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–553

```
552 Записывает в IntentionName значение InIntentionName
```

<a id="sym-1022162"></a>

## FCurveModel::SetLongIntentionName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 555 · function

```
void FCurveModel::SetLongIntentionName(const FString & InIntentionName)
```

Выполняет присваивание LongIntentionName из InIntentionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 555–558

```
557 Записывает в LongIntentionName значение InIntentionName
```

<a id="sym-1022163"></a>

## FCurveModel::GetLongIntentionName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 560 · function

```
FString FCurveModel::GetLongIntentionName() const
```

AST · строки 560–563

```
562 Возвращает LongIntentionName
```

<a id="sym-1022164"></a>

## FCurveModel::SetChannelName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 565 · function

```
void FCurveModel::SetChannelName(const FName & InChannelName)
```

Выполняет присваивание ChannelName из InChannelName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 565–568

```
567 Записывает в ChannelName значение InChannelName
```

<a id="sym-1022165"></a>

## FCurveModel::GetChannelName

Source/Editor/CurveEditor/Public/CurveModel.h, строка 570 · function

```
FName FCurveModel::GetChannelName() const
```

AST · строки 570–573

```
572 Возвращает ChannelName
```

<a id="sym-1022166"></a>

## FCurveModel::SetColor

Source/Editor/CurveEditor/Public/CurveModel.h, строка 575 · function

```
void FCurveModel::SetColor(const FLinearColor & InColor)
```

AST · строки 575–579

```
577 Записывает в Color значение InColor
578 Вызывает PostColorChangedDelegate.Broadcast()
```

<a id="sym-1022167"></a>

## FCurveModel::GetDashLength

Source/Editor/CurveEditor/Public/CurveModel.h, строка 584 · function

```
float FCurveModel::GetDashLength() const
```

AST · строки 584–587

```
586 Возвращает DashLengthPx
```

<a id="sym-1022168"></a>

## FCurveModel::SetDashLength

Source/Editor/CurveEditor/Public/CurveModel.h, строка 592 · function

```
void FCurveModel::SetDashLength(float InDashLengthPx)
```

Выполняет присваивание DashLengthPx из InDashLengthPx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в DashLengthPx значение InDashLengthPx
```

<a id="sym-1022169"></a>

## FCurveModel::GetThickness

Source/Editor/CurveEditor/Public/CurveModel.h, строка 600 · function

```
float FCurveModel::GetThickness() const
```

AST · строки 600–603

```
602 Возвращает Thickness
```

<a id="sym-1022170"></a>

## FCurveModel::SetThickness

Source/Editor/CurveEditor/Public/CurveModel.h, строка 608 · function

```
void FCurveModel::SetThickness(float InThickness)
```

Выполняет присваивание Thickness из InThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 608–611

```
610 Записывает в Thickness значение InThickness
```

<a id="sym-1022171"></a>

## FCurveModel::IsKeyDrawEnabled

Source/Editor/CurveEditor/Public/CurveModel.h, строка 616 · function

```
bool FCurveModel::IsKeyDrawEnabled() const
```

Возвращает результат bKeyDrawEnabled.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает bKeyDrawEnabled.Get()
```

<a id="sym-1022172"></a>

## FCurveModel::SetIsKeyDrawEnabled

Source/Editor/CurveEditor/Public/CurveModel.h, строка 624 · function

```
void FCurveModel::SetIsKeyDrawEnabled(TAttribute<bool> bInKeyDrawEnabled)
```

Выполняет присваивание bKeyDrawEnabled из bInKeyDrawEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 624–627

```
626 Записывает в bKeyDrawEnabled значение bInKeyDrawEnabled
```

<a id="sym-1022173"></a>

## FCurveModel::GetSupportedViews

Source/Editor/CurveEditor/Public/CurveModel.h, строка 632 · function

```
ECurveEditorViewID FCurveModel::GetSupportedViews() const
```

AST · строки 632–635

```
634 Возвращает SupportedViews
```

<a id="sym-1022174"></a>

## FCurveModel::InitCurveId

Source/Editor/CurveEditor/Public/CurveModel.h, строка 638 · function

```
void FCurveModel::InitCurveId(FCurveModelID InCurveModelID=FCurveModelID::Unique ())
```

AST · строки 638–644

```
640 Если (ensureAlways(!CurveId))
642   Записывает в CurveId значение InCurveModelID
```

<a id="sym-1022175"></a>

## FCurveModel::GetOrInitId

Source/Editor/CurveEditor/Public/CurveModel.h, строка 647 · function

```
const FCurveModelID & FCurveModel::GetOrInitId()
```

Границы Ctags · строки 647–654

```
649 Если (!CurveId)
651   Вызывает InitCurveId()
653 Возвращает *CurveId
```

<a id="sym-1022176"></a>

## FCurveModel::GetId

Source/Editor/CurveEditor/Public/CurveModel.h, строка 657 · function

```
const TOptional<FCurveModelID> & FCurveModel::GetId() const
```

Границы Ctags · строки 657–657

```
657 Возвращает CurveId
```

<a id="sym-1022177"></a>

## FCurveModel::IsInChangeScope

Source/Editor/CurveEditor/Public/CurveModel.h, строка 703 · function

```
bool FCurveModel::IsInChangeScope() const
```

Результат определяет оператор > для левого операнда ChangeScopeCounter и правого операнда 0.

AST · строки 703–703

```
703 Возвращает ChangeScopeCounter > 0
```

<a id="sym-1022178"></a>

## FCurveModel::OnOpenRootChangeScope

Source/Editor/CurveEditor/Public/CurveModel.h, строка 716 · function

```
void FCurveModel::OnOpenRootChangeScope()
```

AST · строки 716–716

```
716 Пустое тело функции.
```

<a id="sym-1022179"></a>

## FCurveModel::OnCloseRootChangeScope

Source/Editor/CurveEditor/Public/CurveModel.h, строка 718 · function

```
void FCurveModel::OnCloseRootChangeScope()
```

AST · строки 718–718

```
718 Пустое тело функции.
```

<a id="sym-1022180"></a>

## FCurveModel::OpenChangeScope

Source/Editor/CurveEditor/Public/CurveModel.h, строка 744 · prototype

```
void FCurveModel::OpenChangeScope()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020812)

Комментарий исходника

```
Starts a scope of related changes.
This is used by the new undo system to avoid Modify call on the FCurveModel::GetOwningObject().

Every call must be matched by CloseChangeScope.
It's ok to call this multiple times after the scope has been started already.
@see OnOpenRootChangeScope, which is called when the scope is initially started.
```

<a id="sym-1022181"></a>

## FCurveModel::CloseChangeScope

Source/Editor/CurveEditor/Public/CurveModel.h, строка 753 · prototype

```
void FCurveModel::CloseChangeScope()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020813)

Комментарий исходника

```
Closes a scope of related changes.
This is used by the new undo system.

Every call matches a previous call to OpenChangeScope.
It's ok to call this multiple times after the scope has been started already.
@see OnCloseRootChangeScope, which is called when the scope outermost scope is closed.
```

<a id="sym-1022182"></a>

## UCurveEditorBakeFilter::UCurveEditorBakeFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorBakeFilter.h, строка 40 · function

```
UCurveEditorBakeFilter::UCurveEditorBakeFilter()
```

AST · строки 40–49

```
42 Записывает в bUseSeconds значение true
44 Записывает в BakeIntervalInSeconds значение 0.1f
45 Записывает в CustomRangeMinInSeconds значение 0.f
46 Записывает в CustomRangeMaxInSeconds значение 1.f
48 Записывает в BakeInterval значение FFrameNumber(1)
```

<a id="sym-1022183"></a>

## UCurveEditorBakeFilter::InitializeFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorBakeFilter.h, строка 51 · prototype

```
UE_API void UCurveEditorBakeFilter::InitializeFilter_Impl(TSharedRef<FCurveEditor> InCurveEditoro)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020934)

<a id="sym-1022184"></a>

## UCurveEditorBakeFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorBakeFilter.h, строка 52 · prototype

```
UE_API void UCurveEditorBakeFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020936)

<a id="sym-1022185"></a>

## UCurveEditorBakeFilter::CanApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorBakeFilter.h, строка 53 · prototype

```
UE_API bool UCurveEditorBakeFilter::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020935)

<a id="sym-1022186"></a>

## UCurveEditorEulerFilter::UCurveEditorEulerFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorEulerFilter.h, строка 29 · function

```
UCurveEditorEulerFilter::UCurveEditorEulerFilter()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1022187"></a>

## UCurveEditorEulerFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorEulerFilter.h, строка 33 · prototype

```
UE_API void UCurveEditorEulerFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020940)

Комментарий исходника

```
~ Begin UCurveEditorFilterBase Interface
```

<a id="sym-1022188"></a>

## UCurveEditorEulerFilter::CanApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorEulerFilter.h, строка 34 · prototype

```
UE_API bool UCurveEditorEulerFilter::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020941)

<a id="sym-1022189"></a>

## UCurveEditorFilterBase::GetLabel

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 36 · prototype

```
UE_API FText UCurveEditorFilterBase::GetLabel(const TSubclassOf<UCurveEditorFilterBase> & InClass)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020944)

Комментарий исходника

```
@return The value of the UCLASS(meta = (CurveEditorLabel = "value"))
```

<a id="sym-1022190"></a>

## UCurveEditorFilterBase::GetDescription

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 38 · prototype

```
UE_API FText UCurveEditorFilterBase::GetDescription(const TSubclassOf<UCurveEditorFilterBase> & InClass)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020945)

Комментарий исходника

```
@return The value of the UCLASS(meta = (CurveEditorDescription = "value"))
```

<a id="sym-1022191"></a>

## UCurveEditorFilterBase::GetIcon

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 43 · prototype

```
UE_API FSlateIcon UCurveEditorFilterBase::GetIcon(const TSubclassOf<UCurveEditorFilterBase> & InClass)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020946)

Комментарий исходника

```
@return The icon associated with this class. Icons can be overriden in editor styles (e.g. FStarshipEditorStyle) with "ClassIcon.ClassName".
@see FSlateIconFinder::FindIconForClass
```

<a id="sym-1022192"></a>

## UCurveEditorFilterBase::InitializeFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 48 · function

```
void UCurveEditorFilterBase::InitializeFilter(TSharedRef<FCurveEditor> InCurveEditor)
```

Передаёт управление InitializeFilter_Impl с аргументами InCurveEditor. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает InitializeFilter_Impl(InCurveEditor)
```

<a id="sym-1022193"></a>

## UCurveEditorFilterBase::CanApplyFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 56 · function

```
bool UCurveEditorFilterBase::CanApplyFilter(TSharedRef<FCurveEditor> InCurveEditor)
```

Возвращает результат CanApplyFilter_Impl с аргументами InCurveEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает CanApplyFilter_Impl(InCurveEditor)
```

<a id="sym-1022194"></a>

## UCurveEditorFilterBase::ApplyFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 69 · function

```
void UCurveEditorFilterBase::ApplyFilter(TSharedRef<FCurveEditor> InCurveEditor,FCurveModelID InCurve,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 69–75

```
71 Объявляет — TSet<FCurveModelID> InCurves;
72 Вызывает InCurves.Add(InCurve)
74 Вызывает ApplyFilter(InCurveEditor, InCurves, OutKeysToSelect)
```

<a id="sym-1022195"></a>

## UCurveEditorFilterBase::ApplyFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 86 · function

```
void UCurveEditorFilterBase::ApplyFilter(TSharedRef<FCurveEditor> InCurveEditor,FCurveModelID InCurve,TArrayView<FKeyHandle> InKeyHandles,TArray<FKeyHandle> & OutKeysToSelect)
```

AST · строки 86–105

```
88 Объявляет — TMap<FCurveModelID, FKeyHandleSet> KeyMap;
89 Объявляет — FKeyHandleSet& HandleSet = KeyMap.Add(InCurve);
90 Перебор — for (FKeyHandle& Handle : InKeyHandles)
92   Вызывает HandleSet.Add(Handle, ECurvePointType::Key)
95 Объявляет — TMap<FCurveModelID, FKeyHandleSet> OutSelectionMap;
96 Вызывает ApplyFilter(InCurveEditor, KeyMap, OutSelectionMap)
98 Объявляет — FKeyHandleSet& SelectedKeySet = OutSelectionMap.FindOrAdd(InCurve);
99 Вызывает OutKeysToSelect.Reserve(SelectedKeySet.Num())
101 Перебор — for (const FKeyHandle& Handle : SelectedKeySet.AsArray())
103   Вызывает OutKeysToSelect.Add(Handle)
```

<a id="sym-1022196"></a>

## UCurveEditorFilterBase::ApplyFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 116 · function

```
void UCurveEditorFilterBase::ApplyFilter(TSharedRef<FCurveEditor> InCurveEditor,const TSet<FCurveModelID> & InCurves,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 116–133

```
119 Объявляет — TMap<FCurveModelID, FKeyHandleSet> KeysToOperateOn;
120 Перебор — for (FCurveModelID CurveModelID : InCurves)
122   Объявляет — FCurveModel* CurveModel = InCurveEditor->FindCurve(CurveModelID);
123   Вызывает check(CurveModel)
125   Объявляет — FKeyHandleSet& HandleSet = KeysToOperateOn.Add(CurveModelID);
126   Перебор — for (const FKeyHandle& Handle : CurveModel->GetAllKeys())
128     Вызывает HandleSet.Add(Handle, ECurvePointType::Key)
132 Вызывает ApplyFilter(InCurveEditor, KeysToOperateOn, OutKeysToSelect)
```

<a id="sym-1022197"></a>

## UCurveEditorFilterBase::ApplyFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 145 · function

```
void UCurveEditorFilterBase::ApplyFilter(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

Передаёт управление ApplyFilter_Impl с аргументами InCurveEditor, InKeysToOperateOn, OutKeysToSelect. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ApplyFilter_Impl(InCurveEditor, InKeysToOperateOn, OutKeysToSelect)
```

<a id="sym-1022198"></a>

## UCurveEditorFilterBase::InitializeFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 153 · function

```
void UCurveEditorFilterBase::InitializeFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1022199"></a>

## UCurveEditorFilterBase::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 157 · function

```
void UCurveEditorFilterBase::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1022200"></a>

## UCurveEditorFilterBase::CanApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorFilterBase.h, строка 160 · prototype

```
UE_API bool UCurveEditorFilterBase::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020947)

Комментарий исходника

```
Implementation function for determining whether this filter can be applied
```

<a id="sym-1022201"></a>

## FGaussianParams::Reset

Source/Editor/CurveEditor/Public/Filters/CurveEditorGaussianFilter.h, строка 28 · function

```
void FGaussianParams::Reset()
```

Выполняет присваивание KernelWidth из 5. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в KernelWidth значение 5
```

<a id="sym-1022202"></a>

## UCurveEditorGaussianFilter::UCurveEditorGaussianFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorGaussianFilter.h, строка 39 · function

```
UCurveEditorGaussianFilter::UCurveEditorGaussianFilter()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1022203"></a>

## UCurveEditorGaussianFilter::Gaussian

Source/Editor/CurveEditor/Public/Filters/CurveEditorGaussianFilter.h, строка 46 · prototype

```
void UCurveEditorGaussianFilter::Gaussian(FCurveModel * Curve,const FGaussianParams & InParams,const TOptional<FKeyHandleSet> & KeyHandleSet,FKeyHandleSet & OutHandleSet)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020950)

Комментарий исходника

```
@param Curve to perform Gaussian
@param InParams Params to use to peform reduction
@param KeyHandleSet Optional set of keys to operate on, if not set we will operate on all of them
@param OutHandleSet The set of new keys.
```

<a id="sym-1022204"></a>

## UCurveEditorGaussianFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorGaussianFilter.h, строка 49 · prototype

```
void UCurveEditorGaussianFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020951)

<a id="sym-1022205"></a>

## UCurveEditorGaussianFilter::CalculateKernel

Source/Editor/CurveEditor/Public/Filters/CurveEditorGaussianFilter.h, строка 51 · prototype

```
TArray<double> UCurveEditorGaussianFilter::CalculateKernel(int32 KernelWidth)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020948)

<a id="sym-1022206"></a>

## UCurveEditorGaussianFilter::ApplyKernel

Source/Editor/CurveEditor/Public/Filters/CurveEditorGaussianFilter.h, строка 52 · prototype

```
double UCurveEditorGaussianFilter::ApplyKernel(int32 Index,const TArray<double> Kernel,const TArray<FKeyPosition> & KeyPositions)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020949)

<a id="sym-1022207"></a>

## UCurveEditorReduceFilter::UCurveEditorReduceFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorReduceFilter.h, строка 24 · function

```
UCurveEditorReduceFilter::UCurveEditorReduceFilter()
```

AST · строки 24–29

```
26 Записывает в Tolerance значение 0.1f
27 Записывает в bTryRemoveUserSetTangentKeys значение false
28 Записывает в SampleRate значение FFrameRate(120,1)
```

<a id="sym-1022208"></a>

## UCurveEditorReduceFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorReduceFilter.h, строка 32 · prototype

```
void UCurveEditorReduceFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020953)

<a id="sym-1022209"></a>

## FSmartReduceParams::Reset

Source/Editor/CurveEditor/Public/Filters/CurveEditorSmartReduceFilter.h, строка 40 · function

```
void FSmartReduceParams::Reset()
```

AST · строки 40–46

```
42 Записывает в TolerancePercentage значение 5.0
43 Записывает в SampleRate значение FFrameRate(30, 1)
44 Записывает в bDeleteStaticChannels значение false
45 Записывает в bOnlyReduceStaticChannels значение false
```

<a id="sym-1022210"></a>

## UCurveEditorSmartReduceFilter::UCurveEditorSmartReduceFilter

Source/Editor/CurveEditor/Public/Filters/CurveEditorSmartReduceFilter.h, строка 54 · function

```
UCurveEditorSmartReduceFilter::UCurveEditorSmartReduceFilter()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1022211"></a>

## UCurveEditorSmartReduceFilter::SmartReduce

Source/Editor/CurveEditor/Public/Filters/CurveEditorSmartReduceFilter.h, строка 62 · prototype

```
void UCurveEditorSmartReduceFilter::SmartReduce(FCurveModel * Curve,const FSmartReduceParams & InParams,const TOptional<FKeyHandleSet> & KeyHandleSet,const bool bNeedToTestExisting,FKeyHandleSet & OutHandleSet)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020960)

Комментарий исходника

```
@param Curve to perform a reduction that works by finding where values change velocity and then perform a tolerance based bisection on these intervals.
@param InParams Params to use to peform reduction
@param KeyHandleSet Optional set of keys to operate on, if not set we will operate on all of them
@param bNeedToTestExisting If true we will test existing keys for custom tangents so we keep them, if false we don't need to test, for example after a bake
@param OutHandleSet The set of new keys.
```

<a id="sym-1022212"></a>

## UCurveEditorSmartReduceFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorSmartReduceFilter.h, строка 65 · prototype

```
void UCurveEditorSmartReduceFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020961)

<a id="sym-1022213"></a>

## UCurveEditorSmartSnapFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorSmartSnapFilter.h, строка 24 · prototype

```
UE_API void UCurveEditorSmartSnapFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020962)

Комментарий исходника

```
~ Begin UCurveEditorFilterBase Interface
```

<a id="sym-1022214"></a>

## UCurveEditorSmartSnapFilter::CanApplyFilter_Impl

Source/Editor/CurveEditor/Public/Filters/CurveEditorSmartSnapFilter.h, строка 25 · prototype

```
UE_API bool UCurveEditorSmartSnapFilter::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020964)

<a id="sym-1022215"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::FPromotedFilterCommandBinder

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 32 · prototype

```
UE_API UE::CurveEditor::FPromotedFilterCommandBinder::FPromotedFilterCommandBinder(const TSharedRef<FPromotedFilterContainer> & InContainer,const TSharedRef<FUICommandList> & InCommandList,const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020970)

Комментарий исходника

```
@param InContainer Holds the promoted filter commands to bind to. The caller ensures that it outlives the constructed object. 
@param InCommandList The command list to bind commands to.
@param InCurveEditor The curve editor on which the filters will be applied.
```

<a id="sym-1022216"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::~FPromotedFilterCommandBinder

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 37 · prototype

```
UE_API UE::CurveEditor::FPromotedFilterCommandBinder::~FPromotedFilterCommandBinder()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020972)

<a id="sym-1022217"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterAdded

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 48 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterAdded(UCurveEditorFilterBase & InFilter,const TSharedRef<FUICommandInfo> & InCommand) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020974)

<a id="sym-1022218"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterRemoved

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 49 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterRemoved(UCurveEditorFilterBase & InFilter,const TSharedRef<FUICommandInfo> & InCommand) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020975)

<a id="sym-1022219"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::MapAction

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 51 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterCommandBinder::MapAction(UCurveEditorFilterBase & InFilter,const TSharedRef<FUICommandInfo> & InCommand,FUICommandList & CommandListPin) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020976)

<a id="sym-1022220"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::ApplyFilter

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 53 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterCommandBinder::ApplyFilter(UCurveEditorFilterBase * InFilter,TWeakPtr<FUICommandInfo> Command) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020977)

<a id="sym-1022221"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::CanApplyFilter

Source/Editor/CurveEditor/Public/Filters/PromotedFilterCommandBinder.h, строка 54 · prototype

```
UE_API bool UE::CurveEditor::FPromotedFilterCommandBinder::CanApplyFilter(UCurveEditorFilterBase * InFilter,TWeakPtr<FUICommandInfo> Command) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020978)

<a id="sym-1022222"></a>

## UE::CurveEditor::FPromotedFilterContainer::FPromotedFilterContainer

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 43 · prototype

```
UE_API UE::CurveEditor::FPromotedFilterContainer::FPromotedFilterContainer(FName InContextName)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020979)

Комментарий исходника

```
@param InContextName The ID to give the underlying FBindingContext. Must be globally unique.
```

<a id="sym-1022223"></a>

## UE::CurveEditor::FPromotedFilterContainer::~FPromotedFilterContainer

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 44 · prototype

```
UE_API UE::CurveEditor::FPromotedFilterContainer::~FPromotedFilterContainer()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020980)

<a id="sym-1022224"></a>

## UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 47 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder(FToolBarBuilder & InToolBarBuilder,const FMenuEntryResizeParams & InResizeParams={}) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020981)

Комментарий исходника

```
Appends the filters to InToolbarBuilder.
```

<a id="sym-1022225"></a>

## UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 49 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020982)

Комментарий исходника

```
Appends the filters to InMenuBuilder.
```

<a id="sym-1022226"></a>

## UE::CurveEditor::FPromotedFilterContainer::AddInstance

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 55 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterContainer::AddInstance(UCurveEditorFilterBase & InFilter)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020983)

Комментарий исходника

```
Promotes a filter.
For simplicity, each class can only have one instance promoted (e.g. you cannot call AddInstance with two different UCurveEditorEulerFilter instances).
```

<a id="sym-1022227"></a>

## UE::CurveEditor::FPromotedFilterContainer::RemoveInstance

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 58 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterContainer::RemoveInstance(UCurveEditorFilterBase & InFilter)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020985)

Комментарий исходника

```
Removes a filter instance. You can pass in a CDO, too.
```

<a id="sym-1022228"></a>

## UE::CurveEditor::FPromotedFilterContainer::ForEachFilter

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 61 · prototype

```
requires std::is_invocable_v<TCallback,UCurveEditorFilterBase &,const TSharedRef<FUICommandInfo> &> void UE::CurveEditor::FPromotedFilterContainer::ForEachFilter(TCallback && Callback)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022237)

<a id="sym-1022229"></a>

## UE::CurveEditor::FPromotedFilterContainer::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 63 · prototype

```
UE::CurveEditor::FPromotedFilterContainer::DECLARE_MULTICAST_DELEGATE_TwoParams(FFilterDelegate,UCurveEditorFilterBase &,const TSharedRef<FUICommandInfo> &)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FFilterDelegate,UCurveEditorFilterBase &,const TSharedRef<FUICommandInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1022230"></a>

## UE::CurveEditor::FPromotedFilterContainer::OnFilterAdded

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 65 · function

```
FFilterDelegate & UE::CurveEditor::FPromotedFilterContainer::OnFilterAdded()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnFilterAddedDelegate
```

<a id="sym-1022231"></a>

## UE::CurveEditor::FPromotedFilterContainer::OnFilterRemoved

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 67 · function

```
FFilterDelegate & UE::CurveEditor::FPromotedFilterContainer::OnFilterRemoved()
```

Границы Ctags · строки 67–67

```
67 Возвращает OnFilterRemovedDelegate
```

<a id="sym-1022232"></a>

## UE::CurveEditor::FPromotedFilterContainer::AddReferencedObjects

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 70 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020986)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1022233"></a>

## UE::CurveEditor::FPromotedFilterContainer::GetReferencerName

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 71 · function

```
FString UE::CurveEditor::FPromotedFilterContainer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPromotedFilterContainer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает TEXT("FPromotedFilterContainer")
```

<a id="sym-1022234"></a>

## UE::CurveEditor::FPromotedFilterContainer::FFilterData::FFilterData

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 95 · function

```
UE::CurveEditor::FPromotedFilterContainer::FFilterData::FFilterData(UCurveEditorFilterBase & InFilter UE_LIFETIMEBOUND,TSharedRef<FUICommandInfo> InCommand)
```

AST · строки 95–98

```
96 Инициализирует — : FilterInstance(InFilter) , Command(InCommand)
98 Пустое тело функции.
```

<a id="sym-1022235"></a>

## UE::CurveEditor::FPromotedFilterContainer::IndexOf

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 104 · prototype

```
UE_API int32 UE::CurveEditor::FPromotedFilterContainer::IndexOf(const UClass * InFilterClass) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020987)

<a id="sym-1022236"></a>

## UE::CurveEditor::FPromotedFilterContainer::RemoveAtInternal

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 105 · prototype

```
UE_API void UE::CurveEditor::FPromotedFilterContainer::RemoveAtInternal(int32 InIndex)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020989)

<a id="sym-1022237"></a>

## UE::CurveEditor::FPromotedFilterContainer::ForEachFilter

Source/Editor/CurveEditor/Public/Filters/PromotedFilterContainer.h, строка 109 · function

```
requires std::is_invocable_v<TCallback,UCurveEditorFilterBase &,const TSharedRef<FUICommandInfo> &> void UE::CurveEditor::FPromotedFilterContainer::ForEachFilter(TCallback && Callback)
```

AST · строки 109–115

```
111 Перебор — for (const FFilterData& FilterData : PromotedFilters)
113   Вызывает Callback(FilterData.FilterInstance, FilterData.Command)
```

<a id="sym-1022238"></a>

## SCurveEditorFilterPanel::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 24 · function

```
SCurveEditorFilterPanel::SLATE_BEGIN_ARGS(SCurveEditorFilterPanel)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-1022239"></a>

## SCurveEditorFilterPanel::SLATE_END_ARGS

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 27 · prototype

```
SCurveEditorFilterPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1022240"></a>

## SCurveEditorFilterPanel::SetFilterClass

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 30 · prototype

```
UE_API void SCurveEditorFilterPanel::SetFilterClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020993)

<a id="sym-1022241"></a>

## SCurveEditorFilterPanel::OpenDialog

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 34 · prototype

```
UE_API TSharedPtr<SCurveEditorFilterPanel> SCurveEditorFilterPanel::OpenDialog(TSharedPtr<SWindow> RootWindow,TSharedRef<FCurveEditor> InHostCurveEditor,TSubclassOf<UCurveEditorFilterBase> DefaultFilterClass)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020996)

Комментарий исходника

```
Call this to request opening a window containing this panel.
```

<a id="sym-1022242"></a>

## SCurveEditorFilterPanel::CloseDialog

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 37 · prototype

```
UE_API void SCurveEditorFilterPanel::CloseDialog()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020997)

Комментарий исходника

```
Closes the dialog if there is one open.
```

<a id="sym-1022243"></a>

## SCurveEditorFilterPanel::GetDetailsView

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 40 · function

```
TSharedPtr<class IDetailsView> SCurveEditorFilterPanel::GetDetailsView() const
```

AST · строки 40–40

```
40 Возвращает DetailsView
```

<a id="sym-1022244"></a>

## SCurveEditorFilterPanel::OnApplyClicked

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 46 · prototype

```
UE_API FReply SCurveEditorFilterPanel::OnApplyClicked()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020994)

<a id="sym-1022245"></a>

## SCurveEditorFilterPanel::CanApplyFilter

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 47 · prototype

```
UE_API bool SCurveEditorFilterPanel::CanApplyFilter() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020995)

<a id="sym-1022246"></a>

## SCurveEditorFilterPanel::GetCurrentFilterText

Source/Editor/CurveEditor/Public/Filters/SCurveEditorFilterPanel.h, строка 48 · prototype

```
UE_API FText SCurveEditorFilterPanel::GetCurrentFilterText() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020998)

<a id="sym-1022247"></a>

## IBufferedCurveModel::IBufferedCurveModel

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 19 · function

```
IBufferedCurveModel::IBufferedCurveModel(TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 19–25

```
20 Инициализирует — : KeyPositions(MoveTemp(InKeyPositions)) , KeyAttributes(MoveTemp(InKeyAttributes)) , LongDisplayName(InLongDisplayName) , ValueMin(InValueMin) , ValueMax(InValueMax)
25 Пустое тело функции.
```

<a id="sym-1022248"></a>

## IBufferedCurveModel::~IBufferedCurveModel

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 27 · prototype

```
IBufferedCurveModel::~IBufferedCurveModel()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022249"></a>

## IBufferedCurveModel::DrawCurve

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 30 · prototype

```
void IBufferedCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022250"></a>

## IBufferedCurveModel::Evaluate

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 37 · prototype

```
bool IBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022251"></a>

## IBufferedCurveModel::GetKeyPositions

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 44 · function

```
void IBufferedCurveModel::GetKeyPositions(TArray<FKeyPosition> & OutKeyPositions) const
```

Выполняет присваивание OutKeyPositions из KeyPositions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в OutKeyPositions значение KeyPositions
```

<a id="sym-1022252"></a>

## IBufferedCurveModel::GetKeyAttributes

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 51 · function

```
void IBufferedCurveModel::GetKeyAttributes(TArray<FKeyAttributes> & OutKeyAttributes) const
```

Выполняет присваивание OutKeyAttributes из KeyAttributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в OutKeyAttributes значение KeyAttributes
```

<a id="sym-1022253"></a>

## IBufferedCurveModel::GetLongDisplayName

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 56 · function

```
FString IBufferedCurveModel::GetLongDisplayName() const
```

AST · строки 56–56

```
56 Возвращает LongDisplayName
```

<a id="sym-1022254"></a>

## IBufferedCurveModel::GetValueMin

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 59 · function

```
double IBufferedCurveModel::GetValueMin() const
```

AST · строки 59–59

```
59 Возвращает ValueMin
```

<a id="sym-1022255"></a>

## IBufferedCurveModel::GetValueMax

Source/Editor/CurveEditor/Public/IBufferedCurveModel.h, строка 62 · function

```
double IBufferedCurveModel::GetValueMax() const
```

AST · строки 62–62

```
62 Возвращает ValueMax
```

<a id="sym-1022256"></a>

## ICurveEditorBounds::~ICurveEditorBounds

Source/Editor/CurveEditor/Public/ICurveEditorBounds.h, строка 9 · prototype

```
ICurveEditorBounds::~ICurveEditorBounds()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022257"></a>

## ICurveEditorBounds::GetInputBounds

Source/Editor/CurveEditor/Public/ICurveEditorBounds.h, строка 11 · prototype

```
void ICurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022258"></a>

## ICurveEditorBounds::SetInputBounds

Source/Editor/CurveEditor/Public/ICurveEditorBounds.h, строка 12 · prototype

```
void ICurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022259"></a>

## FStaticCurveEditorBounds::GetInputBounds

Source/Editor/CurveEditor/Public/ICurveEditorBounds.h, строка 21 · function

```
void FStaticCurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

AST · строки 21–25

```
23 Записывает в OutMin значение InputMin
24 Записывает в OutMax значение InputMax
```

<a id="sym-1022260"></a>

## FStaticCurveEditorBounds::SetInputBounds

Source/Editor/CurveEditor/Public/ICurveEditorBounds.h, строка 27 · function

```
void FStaticCurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

AST · строки 27–31

```
29 Записывает в InputMin значение InMin
30 Записывает в InputMax значение InMax
```

<a id="sym-1022261"></a>

## UE::CurveEditor::ICurveEditorCurveCachePool::DrawCachedCurves

Source/Editor/CurveEditor/Public/ICurveEditorCurveCachePool.h, строка 16 · prototype

```
void UE::CurveEditor::ICurveEditorCurveCachePool::DrawCachedCurves(TWeakPtr<const FCurveEditor> WeakCurveEditor)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022262"></a>

## ICurveEditorDragOperation::ICurveEditorDragOperation

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 29 · function

```
ICurveEditorDragOperation::ICurveEditorDragOperation()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1022263"></a>

## ICurveEditorDragOperation::~ICurveEditorDragOperation

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 32 · prototype

```
ICurveEditorDragOperation::~ICurveEditorDragOperation()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022264"></a>

## ICurveEditorDragOperation::MouseButtonDown

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 37 · prototype

```
void ICurveEditorDragOperation::MouseButtonDown(FVector2D InitialPosition,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020917)

Комментарий исходника

```
Mouse button down
```

<a id="sym-1022265"></a>

## ICurveEditorDragOperation::MouseButtonUp

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 43 · prototype

```
void ICurveEditorDragOperation::MouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020918)

Комментарий исходника

```
Mouse button up
```

<a id="sym-1022266"></a>

## ICurveEditorDragOperation::BeginDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 48 · prototype

```
void ICurveEditorDragOperation::BeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020919)

Комментарий исходника

```
Begin this drag operation with the specified initial and current positions
```

<a id="sym-1022267"></a>

## ICurveEditorDragOperation::Drag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 53 · prototype

```
void ICurveEditorDragOperation::Drag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020920)

Комментарий исходника

```
Continue this drag operation with the specified initial and current positions
```

<a id="sym-1022268"></a>

## ICurveEditorDragOperation::FinishedPointerInput

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 56 · prototype

```
void ICurveEditorDragOperation::FinishedPointerInput()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020921)

Комментарий исходника

```
Process any mouse input that this drag operation may have accumulated.
```

<a id="sym-1022269"></a>

## ICurveEditorDragOperation::MouseWheel

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 61 · prototype

```
FReply ICurveEditorDragOperation::MouseWheel(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020922)

Комментарий исходника

```
Potentially Evaluate a MouseWheel event which occcured during this drag operation
```

<a id="sym-1022270"></a>

## ICurveEditorDragOperation::EndDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 66 · prototype

```
void ICurveEditorDragOperation::EndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020923)

Комментарий исходника

```
Finish this drag operation with the specified initial and current positions
```

<a id="sym-1022271"></a>

## ICurveEditorDragOperation::Paint

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 71 · prototype

```
void ICurveEditorDragOperation::Paint(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020924)

Комментарий исходника

```
Paint this drag operation onto the specified layer
```

<a id="sym-1022272"></a>

## ICurveEditorDragOperation::CancelDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 76 · prototype

```
void ICurveEditorDragOperation::CancelDrag()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020925)

Комментарий исходника

```
Cancel this drag operation
```

<a id="sym-1022273"></a>

## ICurveEditorDragOperation::OnMouseButtonDown

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 81 · function

```
void ICurveEditorDragOperation::OnMouseButtonDown(FVector2D InitialPosition,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-1022274"></a>

## ICurveEditorDragOperation::OnMouseButtonUp

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 85 · function

```
void ICurveEditorDragOperation::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-1022275"></a>

## ICurveEditorDragOperation::OnBeginDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 89 · function

```
void ICurveEditorDragOperation::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-1022276"></a>

## ICurveEditorDragOperation::OnDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 93 · function

```
void ICurveEditorDragOperation::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 93–94

```
94 Пустое тело функции.
```

<a id="sym-1022277"></a>

## ICurveEditorDragOperation::OnFinishedPointerInput

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 97 · function

```
void ICurveEditorDragOperation::OnFinishedPointerInput()
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1022278"></a>

## ICurveEditorDragOperation::OnMouseWheel

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 101 · function

```
FReply ICurveEditorDragOperation::OnMouseWheel(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FReply::Unhandled()
```

<a id="sym-1022279"></a>

## ICurveEditorDragOperation::OnEndDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 107 · function

```
void ICurveEditorDragOperation::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-1022280"></a>

## ICurveEditorDragOperation::OnPaint

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 111 · function

```
void ICurveEditorDragOperation::OnPaint(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId)
```

AST · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-1022281"></a>

## ICurveEditorDragOperation::OnCancelDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 115 · function

```
void ICurveEditorDragOperation::OnCancelDrag()
```

AST · строки 115–116

```
116 Пустое тело функции.
```

<a id="sym-1022282"></a>

## ICurveEditorKeyDragOperation::Initialize

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 132 · prototype

```
void ICurveEditorKeyDragOperation::Initialize(FCurveEditor * InCurveEditor,const TOptional<FCurvePointHandle> & CardinalPoint)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020926)

Комментарий исходника

```
Initialize this drag operation using the specified curve editor pointer and an optional cardinal point
@param InCurveEditor       Curve editor pointer. Guaranteed to persist for the lifetime of this drag.
@param CardinalPoint       The point that should be considered the origin of this drag.
```

<a id="sym-1022283"></a>

## ICurveEditorKeyDragOperation::OnInitialize

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 137 · function

```
void ICurveEditorKeyDragOperation::OnInitialize(FCurveEditor * InCurveEditor,const TOptional<FCurvePointHandle> & CardinalPoint)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1022284"></a>

## FCurveEditorDelayedDrag::FCurveEditorDelayedDrag

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 161 · function

```
FCurveEditorDelayedDrag::FCurveEditorDelayedDrag(FVector2D InInitialPosition,FKey InEffectiveKey)
```

AST · строки 161–165

```
162 Инициализирует — : FDelayedDrag(InInitialPosition, InEffectiveKey)
164 Вызывает SetTriggerScaleFactor(0.1f)
```

<a id="sym-1022285"></a>

## FCurveEditorDelayedDrag::Cancel

Source/Editor/CurveEditor/Public/ICurveEditorDragOperation.h, строка 168 · function

```
void FCurveEditorDelayedDrag::Cancel()
```

AST · строки 168–181

```
170 Если (DragImpl)
172   Вызывает DragImpl->CancelDrag()
173   Вызывает DragImpl.Reset()
176 Если (Transaction)
178   Вызывает Transaction->Cancel()
179   Вызывает Transaction.Reset()
```

<a id="sym-1022286"></a>

## ICurveEditorExtension::~ICurveEditorExtension

Source/Editor/CurveEditor/Public/ICurveEditorExtension.h, строка 12 · prototype

```
ICurveEditorExtension::~ICurveEditorExtension()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022287"></a>

## ICurveEditorExtension::BindCommands

Source/Editor/CurveEditor/Public/ICurveEditorExtension.h, строка 19 · prototype

```
void ICurveEditorExtension::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022288"></a>

## ICurveEditorExtension::MakeToolbarExtender

Source/Editor/CurveEditor/Public/ICurveEditorExtension.h, строка 26 · function

```
TSharedPtr<FExtender> ICurveEditorExtension::MakeToolbarExtender(const TSharedRef<FUICommandList> & InCommandList)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-1022289"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<ICurveEditorExtension>,FOnCreateCurveEditorExtension,TWeakPtr<FCurveEditor>)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ICurveEditorExtension>,FOnCreateCurveEditorExtension,TWeakPtr<FCurveEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1022290"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TUniquePtr<ICurveEditorToolExtension>,FOnCreateCurveEditorToolExtension,TWeakPtr<FCurveEditor>)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (TUniquePtr<ICurveEditorToolExtension>,FOnCreateCurveEditorToolExtension,TWeakPtr<FCurveEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1022291"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SCurveEditorView>,FOnCreateCurveEditorView,TWeakPtr<FCurveEditor>)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SCurveEditorView>,FOnCreateCurveEditorView,TWeakPtr<FCurveEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1022292"></a>

## FCurveEditorInitParams::FCurveEditorInitParams

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 36 · function

```
FCurveEditorInitParams::FCurveEditorInitParams()
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-1022293"></a>

## ICurveEditorModule::Get

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 60 · function

```
ICurveEditorModule & ICurveEditorModule::Get()
```

Границы Ctags · строки 60–63

```
62 Возвращает FModuleManager::Get().GetModuleChecked<ICurveEditorModule>("CurveEditor")
```

<a id="sym-1022294"></a>

## ICurveEditorModule::IsAvailable

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 64 · function

```
bool ICurveEditorModule::IsAvailable()
```

AST · строки 64–67

```
66 Возвращает FModuleManager::Get().IsModuleLoaded("CurveEditor")
```

<a id="sym-1022295"></a>

## ICurveEditorModule::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 69 · prototype

```
ICurveEditorModule::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FExtender>,FCurveEditorMenuExtender,const TSharedRef<FUICommandList>)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FCurveEditorMenuExtender,const TSharedRef<FUICommandList>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1022296"></a>

## ICurveEditorModule::~ICurveEditorModule

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 70 · prototype

```
ICurveEditorModule::~ICurveEditorModule()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022297"></a>

## ICurveEditorModule::RegisterEditorExtension

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 72 · prototype

```
FDelegateHandle ICurveEditorModule::RegisterEditorExtension(FOnCreateCurveEditorExtension InOnCreateCurveEditorExtension)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022298"></a>

## ICurveEditorModule::UnregisterEditorExtension

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 73 · prototype

```
void ICurveEditorModule::UnregisterEditorExtension(FDelegateHandle InHandle)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022299"></a>

## ICurveEditorModule::RegisterToolExtension

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 75 · prototype

```
FDelegateHandle ICurveEditorModule::RegisterToolExtension(FOnCreateCurveEditorToolExtension InOnCreateCurveEditorToolExtension)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022300"></a>

## ICurveEditorModule::UnregisterToolExtension

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 76 · prototype

```
void ICurveEditorModule::UnregisterToolExtension(FDelegateHandle InHandle)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022301"></a>

## ICurveEditorModule::RegisterView

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 85 · prototype

```
ECurveEditorViewID ICurveEditorModule::RegisterView(FOnCreateCurveEditorView InCreateViewDelegate)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022302"></a>

## ICurveEditorModule::UnregisterView

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 92 · prototype

```
void ICurveEditorModule::UnregisterView(ECurveEditorViewID InViewID)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022303"></a>

## ICurveEditorModule::GetAllToolBarMenuExtenders

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 94 · prototype

```
TArray<FCurveEditorMenuExtender> & ICurveEditorModule::GetAllToolBarMenuExtenders()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022304"></a>

## ICurveEditorModule::GetEditorExtensions

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 96 · prototype

```
TArrayView<const FOnCreateCurveEditorExtension> ICurveEditorModule::GetEditorExtensions() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022305"></a>

## ICurveEditorModule::GetToolExtensions

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 97 · prototype

```
TArrayView<const FOnCreateCurveEditorToolExtension> ICurveEditorModule::GetToolExtensions() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022306"></a>

## ICurveEditorModule::GetGlobalToolbarPromotedFilters

Source/Editor/CurveEditor/Public/ICurveEditorModule.h, строка 102 · prototype

```
TSharedPtr<UE::CurveEditor::FPromotedFilterContainer> ICurveEditorModule::GetGlobalToolbarPromotedFilters() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022307"></a>

## FCurveEditorToolID::Unique

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 28 · function

```
FCurveEditorToolID FCurveEditorToolID::Unique()
```

AST · строки 28–35

```
30 Объявляет — static uint32 CurrentID = 1;
32 Объявляет — FCurveEditorToolID ID;
33 Записывает в ID.ID значение CurrentID++
34 Возвращает ID
```

<a id="sym-1022308"></a>

## FCurveEditorToolID::Unset

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 37 · function

```
FCurveEditorToolID FCurveEditorToolID::Unset()
```

AST · строки 37–42

```
39 Объявляет — FCurveEditorToolID ID;
40 Записывает в ID.ID значение -1
41 Возвращает ID
```

<a id="sym-1022309"></a>

## operator ==

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 47 · function

```
bool operator ==(FCurveEditorToolID A,FCurveEditorToolID B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 47–50

```
49 Возвращает A.ID == B.ID
```

<a id="sym-1022310"></a>

## operator !=

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 55 · function

```
bool operator !=(FCurveEditorToolID A,FCurveEditorToolID B)
```

Результат определяет оператор != для левого операнда A.ID и правого операнда B.ID.

AST · строки 55–58

```
57 Возвращает A.ID != B.ID
```

<a id="sym-1022311"></a>

## GetTypeHash

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 63 · function

```
uint32 GetTypeHash(FCurveEditorToolID In)
```

Возвращает результат GetTypeHash с аргументами In.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetTypeHash(In.ID)
```

<a id="sym-1022312"></a>

## FCurveEditorToolID::FCurveEditorToolID

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 69 · function

```
FCurveEditorToolID::FCurveEditorToolID()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1022313"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 75 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnOptionsRefresh)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOptionsRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022314"></a>

## ICurveEditorToolExtension::ICurveEditorToolExtension

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 86 · function

```
ICurveEditorToolExtension::ICurveEditorToolExtension()
```

AST · строки 86–89

```
87 Инициализирует — : ToolID(FCurveEditorToolID::Unset())
88 Пустое тело функции.
```

<a id="sym-1022315"></a>

## ICurveEditorToolExtension::~ICurveEditorToolExtension

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 91 · prototype

```
ICurveEditorToolExtension::~ICurveEditorToolExtension()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022316"></a>

## ICurveEditorToolExtension::OnPaint

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 94 · prototype

```
void ICurveEditorToolExtension::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022317"></a>

## ICurveEditorToolExtension::Tick

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 95 · function

```
void ICurveEditorToolExtension::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1022318"></a>

## ICurveEditorToolExtension::OnKeyDown

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 96 · function

```
FReply ICurveEditorToolExtension::OnKeyDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FReply::Unhandled()
```

<a id="sym-1022319"></a>

## ICurveEditorToolExtension::OnKeyUp

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 97 · function

```
FReply ICurveEditorToolExtension::OnKeyUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FReply::Unhandled()
```

<a id="sym-1022320"></a>

## ICurveEditorToolExtension::OnMouseButtonDown

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 98 · function

```
FReply ICurveEditorToolExtension::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FReply::Unhandled()
```

<a id="sym-1022321"></a>

## ICurveEditorToolExtension::OnMouseButtonUp

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 99 · function

```
FReply ICurveEditorToolExtension::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает FReply::Unhandled()
```

<a id="sym-1022322"></a>

## ICurveEditorToolExtension::OnMouseMove

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 100 · function

```
FReply ICurveEditorToolExtension::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает FReply::Unhandled()
```

<a id="sym-1022323"></a>

## ICurveEditorToolExtension::OnMouseButtonDoubleClick

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 101 · function

```
FReply ICurveEditorToolExtension::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает FReply::Unhandled()
```

<a id="sym-1022324"></a>

## ICurveEditorToolExtension::OnFinishedPointerInput

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 102 · function

```
void ICurveEditorToolExtension::OnFinishedPointerInput()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1022325"></a>

## ICurveEditorToolExtension::OnFocusLost

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 103 · function

```
void ICurveEditorToolExtension::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1022326"></a>

## ICurveEditorToolExtension::GetToolOptions

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 104 · function

```
TSharedPtr<FStructOnScope> ICurveEditorToolExtension::GetToolOptions() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 104–104

```
104 Возвращает nullptr
```

<a id="sym-1022327"></a>

## ICurveEditorToolExtension::OnToolOptionsUpdated

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 105 · function

```
void ICurveEditorToolExtension::OnToolOptionsUpdated(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1022328"></a>

## ICurveEditorToolExtension::OnToolActivated

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 112 · prototype

```
void ICurveEditorToolExtension::OnToolActivated()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022329"></a>

## ICurveEditorToolExtension::OnToolDeactivated

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 118 · prototype

```
void ICurveEditorToolExtension::OnToolDeactivated()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022330"></a>

## ICurveEditorToolExtension::BindCommands

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 125 · function

```
void ICurveEditorToolExtension::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1022331"></a>

## ICurveEditorToolExtension::SetToolID

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 134 · function

```
void ICurveEditorToolExtension::SetToolID(const FCurveEditorToolID InToolID)
```

Выполняет присваивание ToolID из InToolID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в ToolID значение InToolID
```

<a id="sym-1022332"></a>

## ICurveEditorToolExtension::GetLabel

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 140 · prototype

```
FText ICurveEditorToolExtension::GetLabel() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022333"></a>

## ICurveEditorToolExtension::GetDescription

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 142 · prototype

```
FText ICurveEditorToolExtension::GetDescription() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022334"></a>

## ICurveEditorToolExtension::GetIcon

Source/Editor/CurveEditor/Public/ICurveEditorToolExtension.h, строка 144 · prototype

```
FSlateIcon ICurveEditorToolExtension::GetIcon() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022335"></a>

## UE::CurveEditor::TInvertedCurveModel::TInvertedCurveModel

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 16 · prototype

```
UE::CurveEditor::TInvertedCurveModel::TInvertedCurveModel(TArg &&...Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1022336"></a>

## UE::CurveEditor::TInvertedCurveModel::DrawCurve

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 18 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022337"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeys

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 19 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022338"></a>

## UE::CurveEditor::TInvertedCurveModel::AddKeys

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 20 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::AddKeys(TArrayView<const FKeyPosition> InPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1022339"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyPositions

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 21 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022340"></a>

## UE::CurveEditor::TInvertedCurveModel::SetKeyPositions

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 22 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

Реализация для этой записи пока не установлена.

<a id="sym-1022341"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyDrawInfo

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 23 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022342"></a>

## UE::CurveEditor::TInvertedCurveModel::GetValueRange

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 24 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022343"></a>

## UE::CurveEditor::TInvertedCurveModel::Evaluate

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 25 · prototype

```
bool UE::CurveEditor::TInvertedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022344"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 26 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022345"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesIncludingAutoComputed

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 27 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesIncludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022346"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 28 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022347"></a>

## UE::CurveEditor::TInvertedCurveModel::SetKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 29 · prototype

```
void UE::CurveEditor::TInvertedCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

Реализация для этой записи пока не установлена.

<a id="sym-1022348"></a>

## UE::CurveEditor::TInvertedCurveModel::CreateBufferedCurveCopy

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 30 · prototype

```
TUniquePtr<IBufferedCurveModel> UE::CurveEditor::TInvertedCurveModel::CreateBufferedCurveCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1022349"></a>

## UE::CurveEditor::Private::InvertKeyPosition

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 38 · function

```
FKeyPosition UE::CurveEditor::Private::InvertKeyPosition(const FKeyPosition & KeyPosition)
```

Возвращает результат FKeyPosition с аргументами KeyPosition.InputValue, -KeyPosition.OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FKeyPosition(KeyPosition.InputValue, -KeyPosition.OutputValue)
```

<a id="sym-1022350"></a>

## UE::CurveEditor::Private::InvertKeyPositions

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 44 · function

```
void UE::CurveEditor::Private::InvertKeyPositions(const InT & Input,OutT && Output)
```

AST · строки 44–50

```
46 Вызывает Algo::Transform(Input, Output, [](const FKeyPosition& KeyPosition) { return InvertKeyPosition(KeyPosition); })
```

<a id="sym-1022351"></a>

## UE::CurveEditor::Private::InvertKeyPositions::__anon7b7881f10102

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 47 · function

```
UE::CurveEditor::Private::InvertKeyPositions::__anon7b7881f10102(const FKeyPosition& KeyPosition)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает InvertKeyPosition(KeyPosition)
```

<a id="sym-1022352"></a>

## UE::CurveEditor::Private::InvertKeyPositions

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 52 · function

```
void UE::CurveEditor::Private::InvertKeyPositions(TArrayView<FKeyPosition> Output)
```

AST · строки 52–58

```
54 Цикл — for (int32 Index = 0; Index < Output.Num(); ++Index)
56   Записывает в Output[Index] значение InvertKeyPosition(Output[Index])
```

<a id="sym-1022353"></a>

## UE::CurveEditor::Private::InvertTangent

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 60 · function

```
float UE::CurveEditor::Private::InvertTangent(float Tangent)
```

AST · строки 60–64

```
62 Объявляет — const float Angle = FMath::Atan(Tangent);
63 Возвращает FMath::Tan(-Angle)
```

<a id="sym-1022354"></a>

## UE::CurveEditor::Private::InvertKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 66 · function

```
FKeyAttributes UE::CurveEditor::Private::InvertKeyAttributes(FKeyAttributes Attributes)
```

AST · строки 66–77

```
68 Если (Attributes.HasArriveTangent())
70   Вызывает Attributes.SetArriveTangent(InvertTangent(Attributes.GetArriveTangent()))
72 Если (Attributes.HasLeaveTangent())
74   Вызывает Attributes.SetLeaveTangent(InvertTangent(Attributes.GetLeaveTangent()))
76 Возвращает Attributes
```

<a id="sym-1022355"></a>

## UE::CurveEditor::Private::InvertKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 80 · function

```
void UE::CurveEditor::Private::InvertKeyAttributes(const InT & Input,OutT && Output)
```

AST · строки 80–86

```
82 Вызывает Algo::Transform(Input, Output, [](const FKeyAttributes& Attributes) { return InvertKeyAttributes(Attributes); })
```

<a id="sym-1022356"></a>

## UE::CurveEditor::Private::InvertKeyAttributes::__anon7b7881f10202

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 83 · function

```
UE::CurveEditor::Private::InvertKeyAttributes::__anon7b7881f10202(const FKeyAttributes& Attributes)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает InvertKeyAttributes(Attributes)
```

<a id="sym-1022357"></a>

## UE::CurveEditor::Private::InvertKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 88 · function

```
void UE::CurveEditor::Private::InvertKeyAttributes(TArrayView<FKeyAttributes> Output)
```

AST · строки 88–94

```
90 Цикл — for (int32 Index = 0; Index < Output.Num(); ++Index)
92   Записывает в Output[Index] значение InvertKeyAttributes(Output[Index])
```

<a id="sym-1022358"></a>

## UE::CurveEditor::Private::CopyAndInvertKeyPositionsFromBuffer

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 96 · function

```
TArray<FKeyPosition> UE::CurveEditor::Private::CopyAndInvertKeyPositionsFromBuffer(const IBufferedCurveModel & RealBuffer)
```

AST · строки 96–102

```
98 Объявляет — TArray<FKeyPosition> KeyPositions;
99 Вызывает RealBuffer.GetKeyPositions(KeyPositions)
100 Вызывает InvertKeyPositions(KeyPositions)
101 Возвращает KeyPositions
```

<a id="sym-1022359"></a>

## UE::CurveEditor::Private::CopyAndInvertKeyAttributesFromBuffer

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 104 · function

```
TArray<FKeyAttributes> UE::CurveEditor::Private::CopyAndInvertKeyAttributesFromBuffer(const IBufferedCurveModel & RealBuffer)
```

AST · строки 104–110

```
106 Объявляет — TArray<FKeyAttributes> KeyPositions;
107 Вызывает RealBuffer.GetKeyAttributes(KeyPositions)
108 Вызывает InvertKeyAttributes(KeyPositions)
109 Возвращает KeyPositions
```

<a id="sym-1022360"></a>

## UE::CurveEditor::TInvertedCurveModel::TInvertedCurveModel

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 115 · function

```
requires std::is_base_of_v<FCurveModel,TBase> UE::CurveEditor::TInvertedCurveModel::TInvertedCurveModel(TArg &&...Arg)
```

AST · строки 115–117

```
116 Инициализирует — : TBase(Forward<TArg>(Arg)...)
117 Пустое тело функции.
```

<a id="sym-1022361"></a>

## UE::CurveEditor::TInvertedCurveModel::DrawCurve

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 120 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 120–129

```
124 Вызывает TBase::DrawCurve(CurveEditor, ScreenSpace, InterpolatingPoints)
125 Цикл — for (int32 Index = 0; Index < InterpolatingPoints.Num(); ++Index)
127   Записывает в InterpolatingPoints[Index].Value значение -InterpolatingPoints[Index].Value
```

<a id="sym-1022362"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeys

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 132 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 132–137

```
134 Объявляет — const double AdjustedMin = FMath::Min(-MinValue, -MaxValue);
135 Объявляет — const double AdjustedMax = FMath::Max(-MinValue, -MaxValue);
136 Вызывает TBase::GetKeys(MinTime, MaxTime, AdjustedMin, AdjustedMax, OutKeyHandles)
```

<a id="sym-1022363"></a>

## UE::CurveEditor::TInvertedCurveModel::AddKeys

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 140 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::AddKeys(TArrayView<const FKeyPosition> InPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 140–149

```
144 Объявляет — TArray<FKeyPosition> InvertedCopy;
145 Объявляет — TArray<FKeyAttributes> InvertedAttributes;
146 Вызывает Private::InvertKeyPositions(InPositions, InvertedCopy)
147 Вызывает Private::InvertKeyAttributes(InAttributes, InvertedAttributes)
148 Вызывает TBase::AddKeys(InvertedCopy, InvertedAttributes, OutKeyHandles)
```

<a id="sym-1022364"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyPositions

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 152 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 152–156

```
154 Вызывает TBase::GetKeyPositions(InKeys, OutKeyPositions)
155 Вызывает Private::InvertKeyPositions(OutKeyPositions)
```

<a id="sym-1022365"></a>

## UE::CurveEditor::TInvertedCurveModel::SetKeyPositions

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 159 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 159–166

```
163 Объявляет — TArray<FKeyPosition> InvertedCopy;
164 Вызывает Private::InvertKeyPositions(InKeyPositions, InvertedCopy)
165 Вызывает TBase::SetKeyPositions(InKeys, InvertedCopy, ChangeType)
```

<a id="sym-1022366"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyDrawInfo

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 169 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

Передаёт управление TBase::GetKeyDrawInfo с аргументами PointType, InKeyHandle, OutDrawInfo. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает TBase::GetKeyDrawInfo(PointType, InKeyHandle, OutDrawInfo)
```

<a id="sym-1022367"></a>

## UE::CurveEditor::TInvertedCurveModel::GetValueRange

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 175 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 175–181

```
177 Объявляет — double RealMin, RealMax;
178 Вызывает TBase::GetValueRange(RealMin, RealMax)
179 Записывает в MinValue значение FMath::Min(-RealMin, -RealMax)
180 Записывает в MaxValue значение FMath::Max(-RealMin, -RealMax)
```

<a id="sym-1022368"></a>

## UE::CurveEditor::TInvertedCurveModel::Evaluate

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 184 · function

```
requires std::is_base_of_v<FCurveModel,TBase> bool UE::CurveEditor::TInvertedCurveModel::Evaluate(double InTime,double & OutValue) const
```

AST · строки 184–192

```
186 Если (TBase::Evaluate(InTime, OutValue))
188   Записывает в OutValue значение -OutValue
189   Возвращает true
191 Возвращает true
```

<a id="sym-1022369"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 195 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 195–199

```
197 Вызывает TBase::GetKeyAttributes(InKeys, OutAttributes)
198 Вызывает Private::InvertKeyAttributes(OutAttributes)
```

<a id="sym-1022370"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesIncludingAutoComputed

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 202 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesIncludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 202–206

```
204 Вызывает TBase::GetKeyAttributesIncludingAutoComputed(InKeys, OutAttributes)
205 Вызывает Private::InvertKeyAttributes(OutAttributes)
```

<a id="sym-1022371"></a>

## UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 209 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 209–213

```
211 Вызывает TBase::GetKeyAttributesExcludingAutoComputed(InKeys, OutAttributes)
212 Вызывает Private::InvertKeyAttributes(OutAttributes)
```

<a id="sym-1022372"></a>

## UE::CurveEditor::TInvertedCurveModel::SetKeyAttributes

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 216 · function

```
requires std::is_base_of_v<FCurveModel,TBase> void UE::CurveEditor::TInvertedCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 216–223

```
220 Объявляет — TArray<FKeyAttributes> InvertedAttributes;
221 Вызывает Private::InvertKeyAttributes(InAttributes, InvertedAttributes)
222 Вызывает TBase::SetKeyAttributes(InKeys, InvertedAttributes, ChangeType)
```

<a id="sym-1022373"></a>

## UE::CurveEditor::TInvertedCurveModel::CreateBufferedCurveCopy

Source/Editor/CurveEditor/Public/InvertedCurveModel.h, строка 226 · function

```
requires std::is_base_of_v<FCurveModel,TBase> TUniquePtr<IBufferedCurveModel> UE::CurveEditor::TInvertedCurveModel::CreateBufferedCurveCopy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 226–230

```
229 Возвращает nullptr
```

<a id="sym-1022374"></a>

## FKeyBarCurveModel::FKeyBarCurveModel

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 35 · prototype

```
UE_API FKeyBarCurveModel::FKeyBarCurveModel()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020999)

<a id="sym-1022375"></a>

## FKeyBarCurveModel::~FKeyBarCurveModel

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 36 · prototype

```
UE_API FKeyBarCurveModel::~FKeyBarCurveModel()
```

[Разбор связанной реализации](symbols-1021.md#sym-1021000)

<a id="sym-1022376"></a>

## FKeyBarCurveModel::GetCurve

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 38 · function

```
const void * FKeyBarCurveModel::GetCurve() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 38–38

```
38 Возвращает nullptr
```

<a id="sym-1022377"></a>

## FKeyBarCurveModel::Modify

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 39 · function

```
void FKeyBarCurveModel::Modify()
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1022378"></a>

## FKeyBarCurveModel::DrawCurve

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 40 · function

```
void FKeyBarCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1022379"></a>

## FKeyBarCurveModel::GetKeys

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 41 · function

```
void FKeyBarCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1022380"></a>

## FKeyBarCurveModel::AddKeys

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 42 · function

```
void FKeyBarCurveModel::AddKeys(TArrayView<const FKeyPosition> InPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles=nullptr)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1022381"></a>

## FKeyBarCurveModel::RemoveKeys

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 43 · function

```
void FKeyBarCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1022382"></a>

## FKeyBarCurveModel::GetKeyPositions

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 44 · function

```
void FKeyBarCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1022383"></a>

## FKeyBarCurveModel::SetKeyPositions

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 45 · function

```
void FKeyBarCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,const EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1022384"></a>

## FKeyBarCurveModel::GetKeyDrawInfo

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 46 · function

```
void FKeyBarCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1022385"></a>

## FKeyBarCurveModel::GetTimeRange

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 47 · function

```
void FKeyBarCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1022386"></a>

## FKeyBarCurveModel::GetValueRange

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 48 · function

```
void FKeyBarCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

Границы Ctags · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1022387"></a>

## FKeyBarCurveModel::GetNumKeys

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 49 · function

```
int32 FKeyBarCurveModel::GetNumKeys() const
```

AST · строки 49–49

```
49 Возвращает 0
```

<a id="sym-1022388"></a>

## FKeyBarCurveModel::GetNeighboringKeys

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 50 · function

```
void FKeyBarCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1022389"></a>

## FKeyBarCurveModel::Evaluate

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 51 · function

```
bool FKeyBarCurveModel::Evaluate(double InTime,double & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1022390"></a>

## FKeyBarCurveModel::BuildContextMenu

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 57 · function

```
void FKeyBarCurveModel::BuildContextMenu(const FCurveEditor & CurveEditor,FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint)
```

Границы Ctags · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1022391"></a>

## FKeyBarCurveModel::FindRanges

Source/Editor/CurveEditor/Public/KeyBarCurveModel.h, строка 73 · function

```
TArray<FKeyBarCurveModel::FBarRange> FKeyBarCurveModel::FindRanges()
```

AST · строки 73–77

```
75 Объявляет — TArray<FKeyBarCurveModel::FBarRange> Temp;
76 Возвращает Temp
```

<a id="sym-1022392"></a>

## UE::CurveEditor::FCurveChangeListener::FCurveChangeListener

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 22 · prototype

```
UE_API UE::CurveEditor::FCurveChangeListener::FCurveChangeListener(const TSharedRef<FCurveEditor> & InCurveEditor,TArray<FCurveModelID> InCurvesToListenTo)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021030)

<a id="sym-1022393"></a>

## UE::CurveEditor::FCurveChangeListener::~FCurveChangeListener

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 23 · prototype

```
UE_API UE::CurveEditor::FCurveChangeListener::~FCurveChangeListener()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021031)

<a id="sym-1022394"></a>

## UE::CurveEditor::FCurveChangeListener::ResubscribeTo

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 26 · prototype

```
UE_API void UE::CurveEditor::FCurveChangeListener::ResubscribeTo(TArray<FCurveModelID> InNewCurvesToSubscribeTo)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021032)

Комментарий исходника

```
Changes the curves to subscribe to.
```

<a id="sym-1022395"></a>

## UE::CurveEditor::FCurveChangeListener::MakeForAllCurves

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 29 · prototype

```
UE_API FCurveChangeListener UE::CurveEditor::FCurveChangeListener::MakeForAllCurves(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021033)

Комментарий исходника

```
@return Change listener that subscribes to all FCurveModels on InCurveEditor.
```

<a id="sym-1022396"></a>

## UE::CurveEditor::FCurveChangeListener::MakeForSelectedCurves

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 31 · prototype

```
UE_API FCurveChangeListener UE::CurveEditor::FCurveChangeListener::MakeForSelectedCurves(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021034)

Комментарий исходника

```
@return Change listener that subscribed only to the FCurveModels CURRENTLY selected.
```

<a id="sym-1022397"></a>

## UE::CurveEditor::FCurveChangeListener::OnCurveModified

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 33 · function

```
FSimpleMulticastDelegate & UE::CurveEditor::FCurveChangeListener::OnCurveModified()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnCurveModifiedDelegate
```

<a id="sym-1022398"></a>

## UE::CurveEditor::FCurveChangeListener::HandleCurveModified

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 45 · function

```
void UE::CurveEditor::FCurveChangeListener::HandleCurveModified() const
```

Передаёт управление OnCurveModifiedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает OnCurveModifiedDelegate.Broadcast()
```

<a id="sym-1022399"></a>

## UE::CurveEditor::FCurveChangeListener::SubscribeToCurves

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 47 · prototype

```
void UE::CurveEditor::FCurveChangeListener::SubscribeToCurves()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021035)

<a id="sym-1022400"></a>

## UE::CurveEditor::FCurveChangeListener::UnsubscribeFromCurves

Source/Editor/CurveEditor/Public/Misc/CurveChangeListener.h, строка 48 · prototype

```
void UE::CurveEditor::FCurveChangeListener::UnsubscribeFromCurves()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021036)

<a id="sym-1022401"></a>

## UE::CurveEditor::InputState::Initialize

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 20 · prototype

```
void UE::CurveEditor::InputState::Initialize()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021074)

Комментарий исходника

```
Initializes the shared input state processor used to track scrub chords across Slate widgets.
```

<a id="sym-1022402"></a>

## UE::CurveEditor::InputState::Shutdown

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 23 · prototype

```
void UE::CurveEditor::InputState::Shutdown()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021075)

Комментарий исходника

```
Shuts down the shared input state processor and clears any tracked scrub state.
```

<a id="sym-1022403"></a>

## UE::CurveEditor::InputState::IsChordPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 31 · prototype

```
UE_API bool UE::CurveEditor::InputState::IsChordPressed(const FInputChord & InChord,const FModifierKeysState & InModifierKeys)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021076)

Комментарий исходника

```
Returns whether the specified input chord is currently pressed.
@param InChord The chord to test.
@param InModifierKeys The modifier key state to evaluate against the chord.
@return True if the chord key is pressed and its modifiers match, otherwise false.
```

<a id="sym-1022404"></a>

## UE::CurveEditor::InputState::IsCommandPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 38 · prototype

```
UE_API bool UE::CurveEditor::InputState::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021077)

Комментарий исходника

```
Returns whether any active chord for the specified command is currently pressed.
@param InCommandInfo The command whose active chords should be tested.
@return True if an active chord for the command is currently pressed, otherwise false.
```

<a id="sym-1022405"></a>

## UE::CurveEditor::InputState::IsCommandPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 46 · prototype

```
UE_API bool UE::CurveEditor::InputState::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021078)

Комментарий исходника

```
Returns whether the specified key event matches any active chord for the command.
@param InCommandInfo The command whose active chords should be tested.
@param InKeyEvent The key event to evaluate against the command's active chords.
@return True if the key event matches an active chord for the command, otherwise false.
```

<a id="sym-1022406"></a>

## UE::CurveEditor::InputState::IsScrubTimeCommandPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 54 · prototype

```
UE_API bool UE::CurveEditor::InputState::IsScrubTimeCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021079)

Комментарий исходника

```
Returns whether scrub time should currently be treated as active for the specified command.
This includes both the live command chord state and any latched scrub state tracked across widget handoff.
@param InCommandInfo The scrub command whose active chords should be tested.
@return True if scrub time is currently active for the command, otherwise false.
```

<a id="sym-1022407"></a>

## UE::CurveEditor::InputState::SetCommandPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 62 · prototype

```
UE_API void UE::CurveEditor::InputState::SetCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKey & InKey,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021081)

Комментарий исходника

```
Explicitly updates the tracked pressed state for any active command chord that uses the specified key.
@param InCommandInfo The command whose active chords should be tested.
@param InKey The key whose pressed state should be updated.
@param bInPressed True if the key is now pressed, false if it is released.
```

<a id="sym-1022408"></a>

## UE::CurveEditor::InputState::SetCommandPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 71 · prototype

```
UE_API void UE::CurveEditor::InputState::SetCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FModifierKeysState & InModifierKeys,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021083)

Комментарий исходника

```
Explicitly updates the tracked pressed state for any active command chord whose modifiers match the provided modifier state.
@param InCommandInfo The command whose active chords should be tested.
@param InModifierKeys The modifier key state to evaluate against the command's active chords.
@param bInPressed True if matching chord keys should be treated as pressed, false otherwise.
```

<a id="sym-1022409"></a>

## UE::CurveEditor::InputState::SetCommandPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 80 · prototype

```
UE_API void UE::CurveEditor::InputState::SetCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FViewport * InViewport,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021085)

Комментарий исходника

```
Explicitly updates the tracked pressed state for any active command chord whose key is currently down in the specified viewport.
@param InCommandInfo The command whose active chords should be tested.
@param InViewport The viewport whose key state should be queried.
@param bInPressed True if matching chord keys should be treated as pressed, false otherwise.
```

<a id="sym-1022410"></a>

## UE::CurveEditor::InputState::SetKeyPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 88 · prototype

```
UE_API void UE::CurveEditor::InputState::SetKeyPressed(const FKey & InKey,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021087)

Комментарий исходника

```
Explicitly updates the tracked pressed state for a non-modifier key.
@param InKey The key whose pressed state should be updated.
@param bInPressed True if the key is now pressed, false if it is released.
```

<a id="sym-1022411"></a>

## UE::CurveEditor::InputState::SetScrubTimeKeyPressed

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 95 · prototype

```
UE_API void UE::CurveEditor::InputState::SetScrubTimeKeyPressed(const FKey & InKey,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021088)

Комментарий исходника

```
Explicitly updates the latched scrub-time state for a key participating in a scrub interaction.
@param InKey The key whose scrub-time pressed state should be updated.
@param bInPressed True if the key should be considered active for scrub time, false otherwise.
```

<a id="sym-1022412"></a>

## UE::CurveEditor::InputState::IsScrubTimeActive

Source/Editor/CurveEditor/Public/Misc/InputState.h, строка 101 · prototype

```
UE_API bool UE::CurveEditor::InputState::IsScrubTimeActive()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021089)

Комментарий исходника

```
Returns whether scrub time is currently latched as active.
@return True if scrub time is active, otherwise false.
```

<a id="sym-1022413"></a>

## UE::CurveEditor::ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/Misc/KeyPasteArgs.h, строка 35 · prototype

```
UE::CurveEditor::ENUM_CLASS_FLAGS(ECurveEditorPasteFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022414"></a>

## UE::CurveEditor::MirrorOnMidpoint

Source/Editor/CurveEditor/Public/Misc/Mirror/MirrorUtils.h, строка 23 · prototype

```
requires std::is_invocable_v<TCallback,TConstArrayView<FKeyHandle>,const FCurveModelID &,double,double,double> void UE::CurveEditor::MirrorOnMidpoint(const TMap<FCurveModelID,TArray<FKeyHandle,TArrayAllocator>,TMapAllocator> & InKeysToMirror,FCurveEditor & InCurveEditor,TCallback && InProcess)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022419)

<a id="sym-1022415"></a>

## UE::CurveEditor::FCurveBounds::Delta

Source/Editor/CurveEditor/Public/Misc/Mirror/MirrorUtils.h, строка 34 · function

```
double UE::CurveEditor::FCurveBounds::Delta() const
```

AST · строки 34–34

```
34 Возвращает Max - Min
```

<a id="sym-1022416"></a>

## UE::CurveEditor::FindMinMaxHeight

Source/Editor/CurveEditor/Public/Misc/Mirror/MirrorUtils.h, строка 37 · prototype

```
FCurveBounds UE::CurveEditor::FindMinMaxHeight(TConstArrayView<FKeyHandle> InKeys,const FCurveModel & InCurveModel)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021090)

Комментарий исходника

```
@return Find the min and max height values.
```

<a id="sym-1022417"></a>

## UE::CurveEditor::MirrorKeyPositions

Source/Editor/CurveEditor/Public/Misc/Mirror/MirrorUtils.h, строка 54 · prototype

```
void UE::CurveEditor::MirrorKeyPositions(TConstArrayView<FKeyHandle> InKeysToMirror,const FCurveModelID & InCurveId,double InBottomHeight,double InTopHeight,double InMirrorHeight,FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021091)

Комментарий исходника

```
Recomputes the key position OutputValues as if the points were mirrored accross an imaginary x-axis aligned mirror edge.
The mirror Edge is positioned between the top and bottom edge.

@note This function only recalculates key positions. Tangents must be set separately.

@param InKeysToMirror Keys located between BottomHeight and TopHeight, whose tangents will be recomputed.
@param InCurveId The curve the keys belong to
@param InBottomHeight The height of the bottom edge.
@param InTopHeight The height of the top edge.
@param InMirrorHeight The height of the imaginary x-axis-aligned mirror edge across which tangents are mirrored.
@param InCurveEditor Reference to the curve editor used to set key attributes.
```

<a id="sym-1022418"></a>

## UE::CurveEditor::MirrorTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/MirrorUtils.h, строка 73 · prototype

```
void UE::CurveEditor::MirrorTangents(TConstArrayView<FKeyHandle> InKeysToMirror,const FCurveModelID & InCurveId,double InBottomHeight,double InTopHeight,double InMirrorHeight,FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021092)

Комментарий исходника

```
Recomputes the tangents of specified keys as if the points were mirrored across an imaginary x-axis aligned mirror edge.
The mirror edge is positioned between the top and bottom edges.

@note This function only recalculates tangents. Key positions must be set separately.

@param InKeysToMirror Keys located between BottomHeight and TopHeight, whose tangents will be recomputed.
@param InCurveId The curve the keys belong to
@param InBottomHeight The height of the bottom edge.
@param InTopHeight The height of the top edge.
@param InMirrorHeight The height of the imaginary x-axis-aligned mirror edge across which tangents are mirrored.
@param InCurveEditor Reference to the curve editor used to set key attributes.
```

<a id="sym-1022419"></a>

## UE::CurveEditor::MirrorOnMidpoint

Source/Editor/CurveEditor/Public/Misc/Mirror/MirrorUtils.h, строка 84 · function

```
requires std::is_invocable_v<TCallback,TConstArrayView<FKeyHandle>,const FCurveModelID &,double,double,double> void UE::CurveEditor::MirrorOnMidpoint(const TMap<FCurveModelID,TArray<FKeyHandle,TArrayAllocator>,TMapAllocator> & InKeysToMirror,FCurveEditor & InCurveEditor,TCallback && InProcess)
```

AST · строки 84–97

```
88 Перебор — for (const TPair<FCurveModelID, TArray<FKeyHandle>>& Pair : InKeysToMirror)
90   Если (const FCurveModel* Model = InCurveEditor.FindCurve(Pair.Key))
92     Объявляет — const auto[Min, Max] = FindMinMaxHeight(Pair.Value, *Model);
93     Объявляет — const double Midpoint = Min + (Max - Min) * 0.5;
94     Вызывает InProcess(Pair.Value, Pair.Key, Min, Max, Midpoint)
```

<a id="sym-1022420"></a>

## UE::CurveEditor::FMirrorableTangentInfo::HasData

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 28 · function

```
bool UE::CurveEditor::FMirrorableTangentInfo::HasData() const
```

AST · строки 28–28

```
28 Возвращает !MirrorableKeys.IsEmpty()
```

<a id="sym-1022421"></a>

## UE::CurveEditor::FMirrorableTangentInfo::operator bool

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 29 · function

```
UE::CurveEditor::FMirrorableTangentInfo::operator bool() const
```

Возвращает результат HasData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает HasData()
```

<a id="sym-1022422"></a>

## UE::CurveEditor::FilterMirrorableTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 33 · prototype

```
FMirrorableTangentInfo UE::CurveEditor::FilterMirrorableTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021093)

Комментарий исходника

```
@return Information you can use to FCurveTangentMirrorData.
```

<a id="sym-1022423"></a>

## UE::CurveEditor::FCurveTangentMirrorData::FCurveTangentMirrorData

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 50 · function

```
UE::CurveEditor::FCurveTangentMirrorData::FCurveTangentMirrorData(TUniformMirrorSolver<FVector2D> InTangentSolver,TArray<FKeyHandle> InKeys,TArray<FKeyAttributes> InInitialAttributes)
```

AST · строки 50–57

```
51 Инициализирует — : TangentSolver(MoveTemp(InTangentSolver)) , KeyHandles(MoveTemp(InKeys)) , AttributesToSet(MoveTemp(InInitialAttributes))
55 Вызывает check(TangentSolver.NumValues() == KeyHandles.Num() && KeyHandles.Num() == AttributesToSet.Num())
56 Вызывает ensureMsgf(TangentSolver.NumValues() != 0, TEXT("Pointless construction"))
```

<a id="sym-1022424"></a>

## UE::CurveEditor::FCurveTangentMirrorData::FCurveTangentMirrorData

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 59 · function

```
UE::CurveEditor::FCurveTangentMirrorData::FCurveTangentMirrorData(FMirrorableTangentInfo InInfo,double InStartHeight,double InMirrorMidpoint,const FVector2D & InMidpointOffset=FVector2D::ZeroVector)
```

AST · строки 59–66

```
62 Инициализирует — : FCurveTangentMirrorData( TUniformMirrorSolver<FVector2D>(InStartHeight, InMirrorMidpoint, MoveTemp(InInfo.Tangents), MoveTemp(InInfo.KeyHeights), InMidpointOffset), MoveTemp(InInfo.MirrorableKeys), MoveTemp(InInfo.InitialAttributes) )
66 Пустое тело функции.
```

<a id="sym-1022425"></a>

## UE::CurveEditor::RecomputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 71 · prototype

```
void UE::CurveEditor::RecomputeMirroringParallel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,FCurveTangentMirrorData & InCurveData,double InMirrorValue)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022427)

Комментарий исходника

```
Mirrors the tangents stores in InCurveData.
```

<a id="sym-1022426"></a>

## UE::CurveEditor::RecomputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 79 · prototype

```
requires std::is_invocable_r_v<FVector2D,TCallback,int32,const FVector2D &> void UE::CurveEditor::RecomputeMirroringParallel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,FCurveTangentMirrorData & InCurveData,double InMirrorValue,TCallback && InPostProcessTangents)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022429)

Комментарий исходника

```
Mirrors the tangents stores in InCurveData.
This version accepts a callback for post-processing, which is useful for e.g. applying a falloff to the interpolated values.
```

<a id="sym-1022427"></a>

## UE::CurveEditor::RecomputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 87 · function

```
void UE::CurveEditor::RecomputeMirroringParallel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,FCurveTangentMirrorData & InCurveData,double InMirrorValue)
```

AST · строки 87–96

```
91 Вызывает RecomputeMirroringParallel(InCurveEditor, InCurveId, InCurveData, InMirrorValue, [](int32, const FVector2D& Interpolated) { return Interpolated; })
```

<a id="sym-1022428"></a>

## UE::CurveEditor::RecomputeMirroringParallel::__anon87bad69b0102

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 93 · function

```
UE::CurveEditor::RecomputeMirroringParallel::__anon87bad69b0102(int32, const FVector2D& Interpolated)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает Interpolated
```

<a id="sym-1022429"></a>

## UE::CurveEditor::RecomputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 100 · function

```
requires std::is_invocable_r_v<FVector2D,TCallback,int32,const FVector2D &> void UE::CurveEditor::RecomputeMirroringParallel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,FCurveTangentMirrorData & InCurveData,double InMirrorValue,TCallback && InPostProcessTangents)
```

AST · строки 100–129

```
105 Объявляет — FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
106 Если (!CurveModel)
108   Завершает вызов без значения
111 Вызывает InCurveData.TangentSolver.ComputeMirroringParallel(InMirrorValue, [&InCurveData, &InPostProcessTangents](int32 KeyIndex, const FVector2D& InterpolatedTangents) { // KeyIndex is an index to the Tangents and Heights arrays we passed to TangentSolver's constructor. // KeysToMirror was constructed in such a way that it coincides with those arrays. FKeyAttributes& Attributes = InCurveData.AttributesToSet[KeyIndex]; const FVector2D Tangents = InPostProcessTangents(KeyIndex, InterpolatedTangents); if (Attributes.HasArriveTangent()) { Attributes.SetArriveTangent(Tangents.X); } if (Attributes.HasLeaveTangent()) { Attributes.SetLeaveTangent(Tangents.Y); } })
128 Вызывает CurveModel->SetKeyAttributes(InCurveData.KeyHandles, InCurveData.AttributesToSet)
```

<a id="sym-1022430"></a>

## UE::CurveEditor::RecomputeMirroringParallel::__anon87bad69b0202

Source/Editor/CurveEditor/Public/Misc/Mirror/MultiCurveMirrorUtils.h, строка 112 · function

```
UE::CurveEditor::RecomputeMirroringParallel::__anon87bad69b0202(int32 KeyIndex, const FVector2D& InterpolatedTangents)
```

Лямбда AST · строки 112–126

```
111 Захват лямбды — [&InCurveData, &InPostProcessTangents]
115 Объявляет — FKeyAttributes& Attributes = InCurveData.AttributesToSet[KeyIndex];
117 Объявляет — const FVector2D Tangents = InPostProcessTangents(KeyIndex, InterpolatedTangents);
118 Если (Attributes.HasArriveTangent())
120   Вызывает Attributes.SetArriveTangent(Tangents.X)
122 Если (Attributes.HasLeaveTangent())
124   Вызывает Attributes.SetLeaveTangent(Tangents.Y)
```

<a id="sym-1022431"></a>

## UE::CurveEditor::FPositionMirrorSolver::FPositionMirrorSolver

Source/Editor/CurveEditor/Public/Misc/Mirror/PositionMirrorSolver.h, строка 46 · prototype

```
UE_API UE::CurveEditor::FPositionMirrorSolver::FPositionMirrorSolver(FCurveEditor & InCurveEditor UE_LIFETIMEBOUND,double InStartY,double InMiddlePointY)
```

Комментарий исходника

```
InStartY and InMiddlePointY define two imaginary, x-axis aligned lines.
All keys added must be between or on these two lines for the mirroring to work as expected.

@param InCurveEditor Used to get and set tangent values
@param InStartY The height of the line that is moved. It determines how the tangents are interpolated.
@param InMiddlePointY The height of the line on which the points are moved.
```

<a id="sym-1022432"></a>

## UE::CurveEditor::FPositionMirrorSolver::AddKeyPositions

Source/Editor/CurveEditor/Public/Misc/Mirror/PositionMirrorSolver.h, строка 62 · prototype

```
UE_API bool UE::CurveEditor::FPositionMirrorSolver::AddKeyPositions(const FCurveModelID & InCurveId,TArray<FKeyHandle> InKeys,TArray<FKeyPosition> InPositions={})
```

[Разбор связанной реализации](symbols-1022.md#sym-1021095)

Комментарий исходника

```
Adds key positions that are to be mirrored.

InStartY and InMiddlePointY define two imaginary, x-axis aligned lines.
All keys must be between or on these two lines for the mirroring to work as expected.

@param InCurveId The curve that all keys lie on
@param InKeys The keys whose tangents to recompute
@param InPositions The positions of the keys, if you have them already (optimization). If not, pass in empty and the key positions are determined.
@return Whether any of the keys can be interpolated (only user specified tangents can be interpolated).
```

<a id="sym-1022433"></a>

## UE::CurveEditor::FPositionMirrorSolver::OnMoveEdge

Source/Editor/CurveEditor/Public/Misc/Mirror/PositionMirrorSolver.h, строка 65 · prototype

```
UE_API void UE::CurveEditor::FPositionMirrorSolver::OnMoveEdge(double InDraggedEdgeHeight)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021097)

Комментарий исходника

```
Recomputes the tangents angles and updates the key attributes.
```

<a id="sym-1022434"></a>

## UE::CurveEditor::FPositionMirrorSolver::FCachedCurveData::FCachedCurveData

Source/Editor/CurveEditor/Public/Misc/Mirror/PositionMirrorSolver.h, строка 84 · function

```
UE::CurveEditor::FPositionMirrorSolver::FCachedCurveData::FCachedCurveData(TUniformMirrorSolver<double> InTangentSolver,TArray<FKeyHandle> InKeys,TArray<FKeyPosition> InPositions)
```

AST · строки 84–88

```
85 Инициализирует — : TangentSolver(MoveTemp(InTangentSolver)) , KeyHandles(MoveTemp(InKeys)) , PositionsToSet(MoveTemp(InPositions))
88 Пустое тело функции.
```

<a id="sym-1022435"></a>

## UE::CurveEditor::FKeyNeighborData::Choose

Source/Editor/CurveEditor/Public/Misc/Mirror/SingleKeyMirrorData.h, строка 32 · function

```
TOptional<double> UE::CurveEditor::FKeyNeighborData::Choose(ESide InSide) const
```

AST · строки 32–32

```
32 Возвращает InSide == ESide::Left ? LeftKeyHeight : RightKeyHeight
```

<a id="sym-1022436"></a>

## UE::CurveEditor::FKeyNeighborData::IsEmpty

Source/Editor/CurveEditor/Public/Misc/Mirror/SingleKeyMirrorData.h, строка 35 · function

```
bool UE::CurveEditor::FKeyNeighborData::IsEmpty() const
```

AST · строки 35–35

```
35 Возвращает !LeftKeyHeight && !RightKeyHeight
```

<a id="sym-1022437"></a>

## UE::CurveEditor::FSingleKeyMirrorData::GetKeyHandle

Source/Editor/CurveEditor/Public/Misc/Mirror/SingleKeyMirrorData.h, строка 58 · function

```
FKeyHandle UE::CurveEditor::FSingleKeyMirrorData::GetKeyHandle() const
```

AST · строки 58–58

```
58 Возвращает CenterKey
```

<a id="sym-1022438"></a>

## UE::CurveEditor::FSingleKeyMirrorData::FSingleKeyMirrorData

Source/Editor/CurveEditor/Public/Misc/Mirror/SingleKeyMirrorData.h, строка 60 · function

```
UE::CurveEditor::FSingleKeyMirrorData::FSingleKeyMirrorData(FKeyHandle InCenterKey,const FKeyNeighborData & InNeighborData,FCurveTangentMirrorData InTangentMirrorData,ESide InAnchorPoint,double InInitialDistanceToAnchorPoint)
```

AST · строки 60–70

```
65 Инициализирует — : CenterKey(InCenterKey) , NeighborData(InNeighborData) , TangentMirrorData(MoveTemp(InTangentMirrorData)) , AnchorKeySide(InAnchorPoint) , InitialDistanceToAnchorPoint(InInitialDistanceToAnchorPoint)
70 Пустое тело функции.
```

<a id="sym-1022439"></a>

## UE::CurveEditor::FTangentMirrorSolver::FTangentMirrorSolver

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 50 · prototype

```
UE::CurveEditor::FTangentMirrorSolver::FTangentMirrorSolver(double InStartY,double InMiddlePointY)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022443)

Комментарий исходника

```
InStartY and InMiddlePointY define two imaginary, x-axis aligned lines.
All keys added must be between or on these two lines for the mirroring to work as expected.

@param InStartY The height of the line that is moved. It determines how the tangents are interpolated.
@param InMiddlePointY The height of the line on which the points are moved.
```

<a id="sym-1022440"></a>

## UE::CurveEditor::FTangentMirrorSolver::AddTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 65 · prototype

```
bool UE::CurveEditor::FTangentMirrorSolver::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022444)

Комментарий исходника

```
Adds tangents that are be mirrored.

InStartY and InMiddlePointY define two imaginary, x-axis aligned lines.
All keys must be between or on these two lines for the mirroring to work as expected.

@param InCurveEditor Used to get and set tangent values
@param InCurveId The curve that all keys lie on
@param InKeys The keys whose tangents to recompute
@return Whether any of the keys can be interpolated (only user specified tangents can be interpolated).
```

<a id="sym-1022441"></a>

## UE::CurveEditor::FTangentMirrorSolver::AddTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 74 · prototype

```
requires std::is_invocable_v<TProcessCallback,const FMirrorableTangentInfo &> bool UE::CurveEditor::FTangentMirrorSolver::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys,TProcessCallback && InProcessTangentInfo)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022446)

Комментарий исходника

```
Version that allows you to do additional processing for the tangents.

For example,  you may want to compute falloff values for each key. In that case, you probably want to manually iterate CurveData and use the
version of RecomputeMirroringParallel that allows you to interpolate tangent values further.
```

<a id="sym-1022442"></a>

## UE::CurveEditor::FTangentMirrorSolver::OnMoveEdge

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 79 · prototype

```
void UE::CurveEditor::FTangentMirrorSolver::OnMoveEdge(const FCurveEditor & InCurveEditor,double InDraggedEdgeHeight)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022447)

Комментарий исходника

```
Recomputes the tangents angles and updates the key attributes.
```

<a id="sym-1022443"></a>

## UE::CurveEditor::FTangentMirrorSolver::FTangentMirrorSolver

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 85 · function

```
UE::CurveEditor::FTangentMirrorSolver::FTangentMirrorSolver(double InStartY,double InMiddlePointY)
```

AST · строки 85–88

```
86 Инициализирует — : StartY(InStartY) , MiddlePointY(InMiddlePointY)
88 Пустое тело функции.
```

<a id="sym-1022444"></a>

## UE::CurveEditor::FTangentMirrorSolver::AddTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 90 · function

```
bool UE::CurveEditor::FTangentMirrorSolver::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

AST · строки 90–93

```
92 Возвращает AddTangents(InCurveEditor, InCurveId, InKeys, [](const FMirrorableTangentInfo&){})
```

<a id="sym-1022445"></a>

## UE::CurveEditor::FTangentMirrorSolver::AddTangents::__anon9c2986460102

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 92 · function

```
UE::CurveEditor::FTangentMirrorSolver::AddTangents::__anon9c2986460102(const FMirrorableTangentInfo&)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Пустое тело функции.
```

<a id="sym-1022446"></a>

## UE::CurveEditor::FTangentMirrorSolver::AddTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 96 · function

```
requires std::is_invocable_v<TProcessCallback,const FMirrorableTangentInfo &> bool UE::CurveEditor::FTangentMirrorSolver::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys,TProcessCallback && InProcessTangentInfo)
```

AST · строки 96–111

```
100 Объявляет — FMirrorableTangentInfo TangentInfo = FilterMirrorableTangents(InCurveEditor, InCurveId, InKeys);
101 Если (TangentInfo)
103   Вызывает InProcessTangentInfo(TangentInfo)
104   Вызывает CurveData.Add( InCurveId, FCurveTangentMirrorData(MoveTemp(TangentInfo), StartY, MiddlePointY) )
108   Возвращает true
110 Возвращает false
```

<a id="sym-1022447"></a>

## UE::CurveEditor::FTangentMirrorSolver::OnMoveEdge

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentMirrorSolver.h, строка 113 · function

```
void UE::CurveEditor::FTangentMirrorSolver::OnMoveEdge(const FCurveEditor & InCurveEditor,double InDraggedEdgeHeight)
```

AST · строки 113–119

```
115 Перебор — for (TPair<FCurveModelID, FCurveTangentMirrorData>& Pair : CurveData)
117   Вызывает RecomputeMirroringParallel(InCurveEditor, Pair.Key, Pair.Value, InDraggedEdgeHeight)
```

<a id="sym-1022448"></a>

## UE::CurveEditor::FTangentSelectionFlattener::FTangentSelectionFlattener

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSelectionFlattener.h, строка 26 · prototype

```
UE::CurveEditor::FTangentSelectionFlattener::FTangentSelectionFlattener()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022449"></a>

## UE::CurveEditor::FTangentSelectionFlattener::FTangentSelectionFlattener

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSelectionFlattener.h, строка 27 · function

```
UE::CurveEditor::FTangentSelectionFlattener::FTangentSelectionFlattener(const FCurveEditor & InCurveEditor)
```

Передаёт управление ResetFromSelection с аргументами InCurveEditor. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает ResetFromSelection(InCurveEditor)
```

<a id="sym-1022450"></a>

## UE::CurveEditor::FTangentSelectionFlattener::ResetFromSelection

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSelectionFlattener.h, строка 30 · prototype

```
UE_API bool UE::CurveEditor::FTangentSelectionFlattener::ResetFromSelection(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021100)

Комментарий исходника

```
Inits the tangent data from the curve editor's selection.
```

<a id="sym-1022451"></a>

## UE::CurveEditor::FTangentSelectionFlattener::AddTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSelectionFlattener.h, строка 33 · prototype

```
UE_API bool UE::CurveEditor::FTangentSelectionFlattener::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021101)

Комментарий исходника

```
@return Whether any interpolatable tangents were added (only tangents that are RCTM_User or RCTM_Break).
```

<a id="sym-1022452"></a>

## UE::CurveEditor::FTangentSelectionFlattener::ComputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSelectionFlattener.h, строка 40 · prototype

```
UE_API void UE::CurveEditor::FTangentSelectionFlattener::ComputeMirroringParallel(const FCurveEditor & InCurveEditor,bool bTopHasCrossedBottomEdge=false)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021102)

Комментарий исходника

```
Call in response to the keys having moved. Recomputes user specified tangents and flattens them.
@param InCurveEditor Used to update key positions
@param bTopHasCrossedBottomEdge If since this was initialized, the top edge has moved across the bottom edge.
```

<a id="sym-1022453"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::FTangentSingleKeyFlattener

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSingleKeyFlattener.h, строка 41 · prototype

```
UE::CurveEditor::FTangentSingleKeyFlattener::FTangentSingleKeyFlattener()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022454"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::ResetFromSelection

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSingleKeyFlattener.h, строка 44 · prototype

```
UE_API bool UE::CurveEditor::FTangentSingleKeyFlattener::ResetFromSelection(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021111)

Комментарий исходника

```
Inits the tangent data from the curve editor's selection.
```

<a id="sym-1022455"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::AddTangents

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSingleKeyFlattener.h, строка 51 · prototype

```
UE_API bool UE::CurveEditor::FTangentSingleKeyFlattener::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021112)

Комментарий исходника

```
Searches the range for exactly 1 key that has user specified tangents and adds the key as blend info.
If there are more than 1 such keys, nothing happens.
@return Whether any data was added.
```

<a id="sym-1022456"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::ComputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/TangentSingleKeyFlattener.h, строка 58 · prototype

```
UE_API void UE::CurveEditor::FTangentSingleKeyFlattener::ComputeMirroringParallel(const FCurveEditor & InCurveEditor,ESide InKeyToMirrorTo)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021113)

Комментарий исходника

```
Recomputes the keys's tangents based on where on their vertical distance to the specified neighboring keys.
@param InCurveEditor Used to update key positions
@param InKeyToMirrorTo The neighboring key to use as pivot for mirror computation.
```

<a id="sym-1022457"></a>

## UE::CurveEditor::TUniformMirrorSolver::TUniformMirrorSolver

Source/Editor/CurveEditor/Public/Misc/Mirror/UniformMirrorSolver.h, строка 34 · function

```
UE::CurveEditor::TUniformMirrorSolver::TUniformMirrorSolver(double StartY,double MiddlePointY,TArray<TNumeric> InInterpolatedValues,TArray<double> InKeyHeights,TNumeric InMiddlePointBaseValue=TNumeric (0))
```

AST · строки 34–44

```
37 Инициализирует — : StartY(StartY) , MiddlePointY(MiddlePointY) , InitialValues(MoveTemp(InInterpolatedValues)) , InitialKeyHeights(MoveTemp(InKeyHeights)) , MiddlePointBaseValue(InMiddlePointBaseValue)
43 Вызывает check(InitialValues.Num() == InitialKeyHeights.Num())
```

<a id="sym-1022458"></a>

## UE::CurveEditor::TUniformMirrorSolver::ComputeMirroringParallel

Source/Editor/CurveEditor/Public/Misc/Mirror/UniformMirrorSolver.h, строка 52 · function

```
requires std::is_invocable_v<TCallback,int32,const TNumeric &> void UE::CurveEditor::TUniformMirrorSolver::ComputeMirroringParallel(double InNewHeight,TCallback && InProcessTangent) const
```

AST · строки 52–62

```
54 Объявляет — const int32 Num = InitialValues.Num();
55 Объявляет — const double Alpha = (InNewHeight - MiddlePointY) / (StartY - MiddlePointY);
56 Вызывает ParallelFor(Num, [this, Alpha, &InProcessTangent](int32 Index) { const TNumeric InitialTangent = InitialValues[Index]; const TNumeric NewValue = InitialTangent * Alpha + MiddlePointBaseValue; InProcessTangent(Index, NewValue); })
```

<a id="sym-1022459"></a>

## UE::CurveEditor::TUniformMirrorSolver::ComputeMirroringParallel::__anon5f3d25950102

Source/Editor/CurveEditor/Public/Misc/Mirror/UniformMirrorSolver.h, строка 57 · function

```
UE::CurveEditor::TUniformMirrorSolver::ComputeMirroringParallel::__anon5f3d25950102(int32 Index)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [this, Alpha, &InProcessTangent]
58 Объявляет — const TNumeric InitialTangent = InitialValues[Index];
59 Объявляет — const TNumeric NewValue = InitialTangent * Alpha + MiddlePointBaseValue;
60 Вызывает InProcessTangent(Index, NewValue)
```

<a id="sym-1022460"></a>

## UE::CurveEditor::TUniformMirrorSolver::NumValues

Source/Editor/CurveEditor/Public/Misc/Mirror/UniformMirrorSolver.h, строка 64 · function

```
int32 UE::CurveEditor::TUniformMirrorSolver::NumValues() const
```

Возвращает результат InitialValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает InitialValues.Num()
```

<a id="sym-1022461"></a>

## UE::CurveEditor::MakeResizeParams

Source/Editor/CurveEditor/Public/Misc/ResizeParamUtils.h, строка 17 · prototype

```
FMenuEntryResizeParams UE::CurveEditor::MakeResizeParams(FStringView UISpecifier,const ISlateStyle & Style=FAppStyle::Get ())
```

[Разбор связанной реализации](symbols-1023.md#sym-1022462)

Комментарий исходника

```
Looks up the CurveEditor.AllowClipping.[UISpecifier] and CurveEditor.ClipPriority.[UISpecifier] from the given style.
@return Resizing params to use for the toolbar item.
```

<a id="sym-1022462"></a>

## UE::CurveEditor::MakeResizeParams

Source/Editor/CurveEditor/Public/Misc/ResizeParamUtils.h, строка 22 · function

```
FMenuEntryResizeParams UE::CurveEditor::MakeResizeParams(FStringView UISpecifier,const ISlateStyle & Style)
```

AST · строки 22–44

```
25 Объявляет — constexpr float UnsetValue = -4200000.f;
27 Объявляет — const FString AllowClippingString = FString::Printf(TEXT("CurveEditor.AllowClipping.%s"), UISpecifier.GetData());
28 Объявляет — const float AllowClipping_Style = Style.GetFloat(*AllowClippingString, nullptr, UnsetValue);
29 Объявляет — const bool bAllowClipping = AllowClipping_Style == UnsetValue ? FMenuEntryResizeParams::DefaultAllowClipping : AllowClipping_Style >= 1.f;
33 Объявляет — const FString ClipPriorityString = FString::Printf(TEXT("CurveEditor.ClipPriority.%s"), UISpecifier.GetData());
34 Объявляет — const float ClipPriority_Style = Style.GetFloat(*ClipPriorityString, nullptr, UnsetValue);
35 Объявляет — const float ClipPriority = ClipPriority_Style == UnsetValue ? FMenuEntryResizeParams::DefaultClippingPriority : ClipPriority_Style;
39 Вызывает ensureAlwaysMsgf(AllowClipping_Style != UnsetValue, TEXT("Specifier %s is not mapped in the style!"), UISpecifier.GetData())
41 Вызывает ensureAlwaysMsgf(ClipPriority_Style != UnsetValue, TEXT("Specifier %s is not mapped in the style!"), UISpecifier.GetData())
43 Возвращает { .ClippingPriority = ClipPriority, .AllowClipping = bAllowClipping }
```

<a id="sym-1022463"></a>

## UE::CurveEditor::FSuppressibleEventBroadcaster::IncrementSuppressionCount

Source/Editor/CurveEditor/Public/Misc/SuppressibleEventBroadcaster.h, строка 21 · function

```
void UE::CurveEditor::FSuppressibleEventBroadcaster::IncrementSuppressionCount()
```

AST · строки 21–24

```
23 Операция — ++SuppressionCount
```

<a id="sym-1022464"></a>

## UE::CurveEditor::FSuppressibleEventBroadcaster::DecrementSuppressionCount

Source/Editor/CurveEditor/Public/Misc/SuppressibleEventBroadcaster.h, строка 26 · function

```
void UE::CurveEditor::FSuppressibleEventBroadcaster::DecrementSuppressionCount()
```

AST · строки 26–40

```
28 Если (!ensure(SuppressionCount > 0))
30   Завершает вызов без значения
33 Операция — --SuppressionCount
35 Если (SuppressionCount == 0 && bWasEventSuppressed)
37   Записывает в bWasEventSuppressed значение false
38   Вызывает Broadcast()
```

<a id="sym-1022465"></a>

## UE::CurveEditor::FSuppressibleEventBroadcaster::Broadcast

Source/Editor/CurveEditor/Public/Misc/SuppressibleEventBroadcaster.h, строка 42 · function

```
void UE::CurveEditor::FSuppressibleEventBroadcaster::Broadcast()
```

AST · строки 42–53

```
44 Если (SuppressionCount == 0)
46   Записывает в bWasEventSuppressed значение false
47   Вызывает Event.Broadcast()
49 Иначе
51   Записывает в bWasEventSuppressed значение true
```

<a id="sym-1022466"></a>

## UE::CurveEditor::FSuppressibleEventBroadcaster::OnChanged

Source/Editor/CurveEditor/Public/Misc/SuppressibleEventBroadcaster.h, строка 56 · function

```
FSimpleMulticastDelegate & UE::CurveEditor::FSuppressibleEventBroadcaster::OnChanged()
```

Границы Ctags · строки 56–56

```
56 Возвращает Event
```

<a id="sym-1022467"></a>

## UE::CurveEditor::FCurveEditorCommandChange::FCurveEditorCommandChange

Source/Editor/CurveEditor/Public/Modification/CurveEditorCommandChange.h, строка 19 · function

```
UE::CurveEditor::FCurveEditorCommandChange::FCurveEditorCommandChange(TSharedPtr<FCurveEditor> InCurveEditor)
```

AST · строки 19–21

```
20 Инициализирует — : WeakCurveEditor(MoveTemp(InCurveEditor))
21 Пустое тело функции.
```

<a id="sym-1022468"></a>

## UE::CurveEditor::FCurveEditorCommandChange::HasExpired

Source/Editor/CurveEditor/Public/Modification/CurveEditorCommandChange.h, строка 24 · prototype

```
UE_API bool UE::CurveEditor::FCurveEditorCommandChange::HasExpired(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021129)

Комментарий исходника

```
~ Begin FChange Interface
```

<a id="sym-1022469"></a>

## UE::CurveEditor::FCurveEditorCommandChange::ToString

Source/Editor/CurveEditor/Public/Modification/CurveEditorCommandChange.h, строка 25 · prototype

```
UE_API FString UE::CurveEditor::FCurveEditorCommandChange::ToString() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021130)

<a id="sym-1022470"></a>

## UE::CurveEditor::FCurveEditorCommandChange::GetCurveEditor

Source/Editor/CurveEditor/Public/Modification/CurveEditorCommandChange.h, строка 31 · prototype

```
TSharedPtr<FCurveEditor> UE::CurveEditor::FCurveEditorCommandChange::GetCurveEditor() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021131)

Комментарий исходника

```
@return The curve editor associated with Object.
```

<a id="sym-1022471"></a>

## UE::CurveEditor::ComputeDiff

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 19 · prototype

```
FGenericCurveChangeData UE::CurveEditor::ComputeDiff(const FCurveEditor & InCurveEditor,const ECurveChangeFlags InOperations,const FCurvesSnapshot & InSnapshot)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021145)

Комментарий исходника

```
@return FGenericCurveChangeData containing what has changed for the data saved in InSnapshot.
```

<a id="sym-1022472"></a>

## UE::CurveEditor::ProcessChanges

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 24 · prototype

```
void UE::CurveEditor::ProcessChanges(const FCurveEditor & InCurveEditor,const ECurveChangeFlags InOperations,const FCurvesSnapshot & InSnapshot,IMultiCurveChangeVisitor & InChangeVisitor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021146)

Комментарий исходника

```
Computes what has changed for the data saved in InSnapshot and passes those changes to IMultiCurveChangeVisitor to perform any processing.
```

<a id="sym-1022473"></a>

## UE::CurveEditor::FCurveChangeDiff::FCurveChangeDiff

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 45 · function

```
UE::CurveEditor::FCurveChangeDiff::FCurveChangeDiff(TWeakPtr<FCurveEditor> InCurveEditor,FCurvesSnapshot InSnapshot,ECurveChangeFlags InOps=ECurveChangeFlags::All)
```

AST · строки 45–49

```
46 Инициализирует — : WeakCurveEditor(MoveTemp(InCurveEditor)) , Operations(InOps) , Snapshot(MoveTemp(InSnapshot))
49 Пустое тело функции.
```

<a id="sym-1022474"></a>

## UE::CurveEditor::FCurveChangeDiff::FCurveChangeDiff

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 51 · function

```
UE::CurveEditor::FCurveChangeDiff::FCurveChangeDiff(FCurvesSnapshotBuilder InBuilder)
```

AST · строки 51–53

```
52 Инициализирует — : FCurveChangeDiff(InBuilder.WeakCurveEditor, MoveTemp(InBuilder.Snapshot), InBuilder.CapturedDataFlags)
53 Пустое тело функции.
```

<a id="sym-1022475"></a>

## UE::CurveEditor::FCurveChangeDiff::ComputeDiff

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 56 · prototype

```
FGenericCurveChangeData UE::CurveEditor::FCurveChangeDiff::ComputeDiff() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021148)

Комментарий исходника

```
Computes what has changed on the given curves.
```

<a id="sym-1022476"></a>

## UE::CurveEditor::FCurveChangeDiff::ProcessDiffs

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 59 · prototype

```
void UE::CurveEditor::FCurveChangeDiff::ProcessDiffs(IMultiCurveChangeVisitor & InChangeBuilder) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021149)

Комментарий исходника

```
Passes all changes to the given instance.
```

<a id="sym-1022477"></a>

## UE::CurveEditor::FCurveChangeDiff::GetSnapshot

Source/Editor/CurveEditor/Public/Modification/Keys/CurveChangeDiff.h, строка 62 · function

```
const FCurvesSnapshot & UE::CurveEditor::FCurveChangeDiff::GetSnapshot() const
```

Границы Ctags · строки 62–62

```
62 Возвращает Snapshot
```

<a id="sym-1022478"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::FCurvesSnapshotBuilder

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 27 · function

```
UE::CurveEditor::FCurvesSnapshotBuilder::FCurvesSnapshotBuilder(TWeakPtr<FCurveEditor> InCurveEditor,ECurveChangeFlags InOps=ECurveChangeFlags::All)
```

AST · строки 27–32

```
30 Инициализирует — : WeakCurveEditor(MoveTemp(InCurveEditor)) , CapturedDataFlags(InOps)
32 Пустое тело функции.
```

<a id="sym-1022479"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::FCurvesSnapshotBuilder

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 35 · function

```
UE::CurveEditor::FCurvesSnapshotBuilder::FCurvesSnapshotBuilder(TWeakPtr<FCurveEditor> InCurveEditor,const FCurveModelID & InCurveId,ECurveChangeFlags InOps=ECurveChangeFlags::All)
```

AST · строки 35–41

```
38 Инициализирует — : FCurvesSnapshotBuilder(MoveTemp(InCurveEditor), InOps)
40 Вызывает TrackCurve(InCurveId)
```

<a id="sym-1022480"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::FCurvesSnapshotBuilder

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 44 · function

```
UE::CurveEditor::FCurvesSnapshotBuilder::FCurvesSnapshotBuilder(TWeakPtr<FCurveEditor> InCurveEditor,const TRangeType & InRangeType,ECurveChangeFlags InOps=ECurveChangeFlags::All)
```

AST · строки 44–50

```
47 Инициализирует — : FCurvesSnapshotBuilder(MoveTemp(InCurveEditor), InOps)
49 Вызывает TrackCurves(InRangeType)
```

<a id="sym-1022481"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 53 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve(const FCurveModelID & InCurveId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021152)

Комментарий исходника

```
Tracks all keys on InCurveModel.
```

<a id="sym-1022482"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 54 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves(TConstArrayView<FCurveModelID> InCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021153)

<a id="sym-1022483"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 55 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves(const TSet<FCurveModelID> & InCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021154)

<a id="sym-1022484"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 57 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves(const TMap<FCurveModelID,T> & InCurveMapping)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022489)

<a id="sym-1022485"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 60 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve(const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> Keys)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021155)

Комментарий исходника

```
Tracks only the specified keys. Incompatible with EKeyChangeOperationFlags::AddKeys.
```

<a id="sym-1022486"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedKeys

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 63 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedKeys()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021156)

Комментарий исходника

```
Tracks all curves that are selected: adds only their selected keys. Incompatible with EKeyChangeOperationFlags::AddKeys.
```

<a id="sym-1022487"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedCurves

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 65 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedCurves()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021157)

Комментарий исходника

```
Tracks all curves that are selected: adds all keys of those curves.
```

<a id="sym-1022488"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackAllCurves

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 68 · prototype

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackAllCurves()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021158)

Комментарий исходника

```
Tracks all curves.
```

<a id="sym-1022489"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves

Source/Editor/CurveEditor/Public/Modification/Keys/CurvesSnapshotBuilder.h, строка 72 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves(const TMap<FCurveModelID,T> & InCurveMapping)
```

Границы Ctags · строки 72–79

```
74 Перебор — for (const TPair<FCurveModelID, T>& Pair : InCurveMapping)
76   Вызывает TrackCurve(Pair.Key)
78 Возвращает *this
```

<a id="sym-1022490"></a>

## UE::CurveEditor::FAddKeysChangeData::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/AddKeysChangeData.h, строка 17 · function

```
bool UE::CurveEditor::FAddKeysChangeData::HasChanges() const
```

AST · строки 17–17

```
17 Возвращает !SavedCurveState.IsEmpty()
```

<a id="sym-1022491"></a>

## UE::CurveEditor::FAddKeysChangeData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/AddKeysChangeData.h, строка 18 · function

```
UE::CurveEditor::FAddKeysChangeData::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает HasChanges()
```

<a id="sym-1022492"></a>

## UE::CurveEditor::FAddKeysChangeData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/AddKeysChangeData.h, строка 19 · function

```
SIZE_T UE::CurveEditor::FAddKeysChangeData::GetAllocatedSize() const
```

Возвращает результат FCurveKeyData::GetAllocatedSize с аргументами SavedCurveState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FCurveKeyData::GetAllocatedSize(SavedCurveState)
```

<a id="sym-1022493"></a>

## UE::CurveEditor::FAddKeysChangeData::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/AddKeysChangeData.h, строка 22 · function

```
void UE::CurveEditor::FAddKeysChangeData::Shrink()
```

AST · строки 22–29

```
24 Вызывает SavedCurveState.Shrink()
25 Перебор — for (TPair<FCurveModelID, FCurveKeyData>& Pair : SavedCurveState)
27   Вызывает Pair.Value.Shrink()
```

<a id="sym-1022494"></a>

## UE::CurveEditor::FCurveAttributeChangeData_PerCurve::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveAttributeChangeData.h, строка 17 · function

```
bool UE::CurveEditor::FCurveAttributeChangeData_PerCurve::HasChanges() const
```

Результат определяет оператор != для левого операнда BeforeChange и правого операнда AfterChange.

AST · строки 17–17

```
17 Возвращает BeforeChange != AfterChange
```

<a id="sym-1022495"></a>

## UE::CurveEditor::FCurveAttributeChangeData_PerCurve::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveAttributeChangeData.h, строка 18 · function

```
UE::CurveEditor::FCurveAttributeChangeData_PerCurve::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает HasChanges()
```

<a id="sym-1022496"></a>

## UE::CurveEditor::FCurveAttributeChangeData::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveAttributeChangeData.h, строка 29 · function

```
bool UE::CurveEditor::FCurveAttributeChangeData::HasChanges() const
```

AST · строки 29–29

```
29 Возвращает !ChangeData.IsEmpty()
```

<a id="sym-1022497"></a>

## UE::CurveEditor::FCurveAttributeChangeData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveAttributeChangeData.h, строка 30 · function

```
UE::CurveEditor::FCurveAttributeChangeData::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает HasChanges()
```

<a id="sym-1022498"></a>

## UE::CurveEditor::FCurveAttributeChangeData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveAttributeChangeData.h, строка 31 · function

```
SIZE_T UE::CurveEditor::FCurveAttributeChangeData::GetAllocatedSize() const
```

Возвращает результат ChangeData.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает ChangeData.GetAllocatedSize()
```

<a id="sym-1022499"></a>

## UE::CurveEditor::FCurveKeyData::HasKeyPositions

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 37 · function

```
bool UE::CurveEditor::FCurveKeyData::HasKeyPositions() const
```

AST · строки 37–37

```
37 Возвращает !KeyPositions.IsEmpty()
```

<a id="sym-1022500"></a>

## UE::CurveEditor::FCurveKeyData::HasKeyAttributes

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 38 · function

```
bool UE::CurveEditor::FCurveKeyData::HasKeyAttributes() const
```

AST · строки 38–38

```
38 Возвращает !KeyAttributes.IsEmpty()
```

<a id="sym-1022501"></a>

## UE::CurveEditor::FCurveKeyData::HasData

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 40 · function

```
bool UE::CurveEditor::FCurveKeyData::HasData() const
```

AST · строки 40–40

```
40 Возвращает !KeyHandles.IsEmpty()
```

<a id="sym-1022502"></a>

## UE::CurveEditor::FCurveKeyData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 41 · function

```
UE::CurveEditor::FCurveKeyData::operator bool() const
```

Возвращает результат HasData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает HasData()
```

<a id="sym-1022503"></a>

## UE::CurveEditor::FCurveKeyData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 43 · function

```
SIZE_T UE::CurveEditor::FCurveKeyData::GetAllocatedSize() const
```

AST · строки 43–43

```
43 Возвращает KeyHandles.GetAllocatedSize() + KeyPositions.GetAllocatedSize() + KeyAttributes.GetAllocatedSize()
```

<a id="sym-1022504"></a>

## UE::CurveEditor::FCurveKeyData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 46 · function

```
SIZE_T UE::CurveEditor::FCurveKeyData::GetAllocatedSize(const TMap<T,FCurveKeyData> & InMapping)
```

AST · строки 46–52

```
48 Возвращает Algo::TransformAccumulate(InMapping, [](const TPair<FCurveModelID, FCurveKeyData>& Pair) { return Pair.Value.GetAllocatedSize(); }, 0)
```

<a id="sym-1022505"></a>

## UE::CurveEditor::FCurveKeyData::GetAllocatedSize::__anonb20319190102

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 49 · function

```
UE::CurveEditor::FCurveKeyData::GetAllocatedSize::__anonb20319190102(const TPair<FCurveModelID, FCurveKeyData>& Pair)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает Pair.Value.GetAllocatedSize()
```

<a id="sym-1022506"></a>

## UE::CurveEditor::FCurveKeyData::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 55 · function

```
void UE::CurveEditor::FCurveKeyData::Shrink()
```

AST · строки 55–60

```
57 Вызывает KeyHandles.Shrink()
58 Вызывает KeyPositions.Shrink()
59 Вызывает KeyAttributes.Shrink()
```

<a id="sym-1022507"></a>

## UE::CurveEditor::FCurveKeyDataMap::FCurveKeyDataMap

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 69 · prototype

```
UE::CurveEditor::FCurveKeyDataMap::FCurveKeyDataMap()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022508"></a>

## UE::CurveEditor::FCurveKeyDataMap::FCurveKeyDataMap

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 70 · function

```
UE::CurveEditor::FCurveKeyDataMap::FCurveKeyDataMap(TMap<FCurveModelID,FCurveKeyData> SavedCurveState)
```

AST · строки 70–70

```
70 Инициализирует — : SavedCurveState(MoveTemp(SavedCurveState))
70 Пустое тело функции.
```

<a id="sym-1022509"></a>

## UE::CurveEditor::FCurveKeyDataMap::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurveKeyDataMap.h, строка 72 · function

```
SIZE_T UE::CurveEditor::FCurveKeyDataMap::GetAllocatedSize() const
```

Возвращает результат FCurveKeyData::GetAllocatedSize с аргументами SavedCurveState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает FCurveKeyData::GetAllocatedSize(SavedCurveState)
```

<a id="sym-1022510"></a>

## UE::CurveEditor::FCurveDiffingData::HasCurveAttributes

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 25 · function

```
bool UE::CurveEditor::FCurveDiffingData::HasCurveAttributes() const
```

Возвращает результат CurveAttributes.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает CurveAttributes.IsSet()
```

<a id="sym-1022511"></a>

## UE::CurveEditor::FCurveDiffingData::HasData

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 27 · function

```
bool UE::CurveEditor::FCurveDiffingData::HasData() const
```

AST · строки 27–27

```
27 Возвращает FCurveKeyData::HasData() || CurveAttributes.IsSet()
```

<a id="sym-1022512"></a>

## UE::CurveEditor::FCurveDiffingData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 28 · function

```
UE::CurveEditor::FCurveDiffingData::operator bool() const
```

Возвращает результат FCurveDiffingData::HasData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает FCurveDiffingData::HasData()
```

<a id="sym-1022513"></a>

## UE::CurveEditor::FCurveDiffingData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 30 · function

```
SIZE_T UE::CurveEditor::FCurveDiffingData::GetAllocatedSize() const
```

AST · строки 30–30

```
30 Возвращает FCurveKeyData::GetAllocatedSize() + sizeof(CurveAttributes)
```

<a id="sym-1022514"></a>

## UE::CurveEditor::FCurveDiffingData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 33 · function

```
SIZE_T UE::CurveEditor::FCurveDiffingData::GetAllocatedSize(const TMap<T,FCurveDiffingData> & InMapping)
```

AST · строки 33–39

```
35 Возвращает Algo::TransformAccumulate(InMapping, [](const TPair<FCurveModelID, FCurveDiffingData>& Pair) { return Pair.Value.GetAllocatedSize(); }, 0)
```

<a id="sym-1022515"></a>

## UE::CurveEditor::FCurveDiffingData::GetAllocatedSize::__anon2b7aa67b0102

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 36 · function

```
UE::CurveEditor::FCurveDiffingData::GetAllocatedSize::__anon2b7aa67b0102(const TPair<FCurveModelID, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает Pair.Value.GetAllocatedSize()
```

<a id="sym-1022516"></a>

## UE::CurveEditor::FCurvesSnapshot::FCurvesSnapshot

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 53 · prototype

```
UE::CurveEditor::FCurvesSnapshot::FCurvesSnapshot()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022517"></a>

## UE::CurveEditor::FCurvesSnapshot::FCurvesSnapshot

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 54 · function

```
UE::CurveEditor::FCurvesSnapshot::FCurvesSnapshot(TMap<FCurveModelID,FCurveDiffingData> InCurveData)
```

AST · строки 54–54

```
54 Инициализирует — : CurveData(MoveTemp(InCurveData))
54 Пустое тело функции.
```

<a id="sym-1022518"></a>

## UE::CurveEditor::FCurvesSnapshot::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/CurvesSnapshot.h, строка 56 · function

```
SIZE_T UE::CurveEditor::FCurvesSnapshot::GetAllocatedSize() const
```

Возвращает результат FCurveDiffingData::GetAllocatedSize с аргументами CurveData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает FCurveDiffingData::GetAllocatedSize(CurveData)
```

<a id="sym-1022519"></a>

## UE::CurveEditor::FGenericCurveChangeData::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/GenericCurveChangeData.h, строка 22 · function

```
bool UE::CurveEditor::FGenericCurveChangeData::HasChanges() const
```

AST · строки 22–22

```
22 Возвращает MoveKeysData.HasChanges() || AddKeysData.HasChanges() || RemoveKeysData.HasChanges() || KeyAttributeData.HasChanges() || CurveAttributeData.HasChanges()
```

<a id="sym-1022520"></a>

## UE::CurveEditor::FGenericCurveChangeData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/GenericCurveChangeData.h, строка 23 · function

```
UE::CurveEditor::FGenericCurveChangeData::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает HasChanges()
```

<a id="sym-1022521"></a>

## UE::CurveEditor::FGenericCurveChangeData::NumChangeTypes

Source/Editor/CurveEditor/Public/Modification/Keys/Data/GenericCurveChangeData.h, строка 26 · function

```
int32 UE::CurveEditor::FGenericCurveChangeData::NumChangeTypes() const
```

AST · строки 26–33

```
28 Возвращает static_cast<int32>(MoveKeysData.HasChanges()) + static_cast<int32>(AddKeysData.HasChanges()) + static_cast<int32>(RemoveKeysData.HasChanges()) + static_cast<int32>(KeyAttributeData.HasChanges()) + static_cast<int32>(CurveAttributeData.HasChanges())
```

<a id="sym-1022522"></a>

## UE::CurveEditor::FGenericCurveChangeData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/GenericCurveChangeData.h, строка 34 · function

```
SIZE_T UE::CurveEditor::FGenericCurveChangeData::GetAllocatedSize() const
```

AST · строки 34–41

```
36 Возвращает MoveKeysData.GetAllocatedSize() + AddKeysData.GetAllocatedSize() + RemoveKeysData.GetAllocatedSize() + KeyAttributeData.GetAllocatedSize() + CurveAttributeData.GetAllocatedSize()
```

<a id="sym-1022523"></a>

## UE::CurveEditor::FGenericCurveChangeData::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/GenericCurveChangeData.h, строка 44 · function

```
void UE::CurveEditor::FGenericCurveChangeData::Shrink()
```

AST · строки 44–50

```
46 Вызывает MoveKeysData.Shrink()
47 Вызывает AddKeysData.Shrink()
48 Вызывает RemoveKeysData.Shrink()
49 Вызывает KeyAttributeData.Shrink()
```

<a id="sym-1022524"></a>

## UE::CurveEditor::FKeyAttributeChangeData_PerCurve::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 29 · function

```
bool UE::CurveEditor::FKeyAttributeChangeData_PerCurve::HasChanges() const
```

AST · строки 29–29

```
29 Возвращает !Handles.IsEmpty()
```

<a id="sym-1022525"></a>

## UE::CurveEditor::FKeyAttributeChangeData_PerCurve::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 30 · function

```
UE::CurveEditor::FKeyAttributeChangeData_PerCurve::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает HasChanges()
```

<a id="sym-1022526"></a>

## UE::CurveEditor::FKeyAttributeChangeData_PerCurve::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 31 · function

```
SIZE_T UE::CurveEditor::FKeyAttributeChangeData_PerCurve::GetAllocatedSize() const
```

AST · строки 31–31

```
31 Возвращает Handles.GetAllocatedSize() + BeforeChange.GetAllocatedSize() + AfterChange.GetAllocatedSize()
```

<a id="sym-1022527"></a>

## UE::CurveEditor::FKeyAttributeChangeData_PerCurve::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 34 · function

```
void UE::CurveEditor::FKeyAttributeChangeData_PerCurve::Shrink()
```

AST · строки 34–39

```
36 Вызывает Handles.Shrink()
37 Вызывает BeforeChange.Shrink()
38 Вызывает AfterChange.Shrink()
```

<a id="sym-1022528"></a>

## UE::CurveEditor::FKeyAttributeChangeData::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 47 · function

```
bool UE::CurveEditor::FKeyAttributeChangeData::HasChanges() const
```

AST · строки 47–47

```
47 Возвращает !ChangedCurves.IsEmpty()
```

<a id="sym-1022529"></a>

## UE::CurveEditor::FKeyAttributeChangeData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 48 · function

```
UE::CurveEditor::FKeyAttributeChangeData::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает HasChanges()
```

<a id="sym-1022530"></a>

## UE::CurveEditor::FKeyAttributeChangeData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 49 · function

```
SIZE_T UE::CurveEditor::FKeyAttributeChangeData::GetAllocatedSize() const
```

AST · строки 49–56

```
51 Возвращает ChangedCurves.GetAllocatedSize() + Algo::TransformAccumulate(ChangedCurves, [](const TPair<FCurveModelID, FKeyAttributeChangeData_PerCurve>& Pair) { return Pair.Value.GetAllocatedSize(); }, 0)
```

<a id="sym-1022531"></a>

## UE::CurveEditor::FKeyAttributeChangeData::GetAllocatedSize::__anon169e1cf00102

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 53 · function

```
UE::CurveEditor::FKeyAttributeChangeData::GetAllocatedSize::__anon169e1cf00102(const TPair<FCurveModelID, FKeyAttributeChangeData_PerCurve>& Pair)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает Pair.Value.GetAllocatedSize()
```

<a id="sym-1022532"></a>

## UE::CurveEditor::FKeyAttributeChangeData::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/KeyAttributeChangeData.h, строка 59 · function

```
void UE::CurveEditor::FKeyAttributeChangeData::Shrink()
```

AST · строки 59–66

```
61 Вызывает ChangedCurves.Shrink()
62 Перебор — for (TPair<FCurveModelID, FKeyAttributeChangeData_PerCurve>& Pair : ChangedCurves)
64   Вызывает Pair.Value.Shrink()
```

<a id="sym-1022533"></a>

## UE::CurveEditor::FMoveKeysChangeData_PerCurve::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 25 · function

```
bool UE::CurveEditor::FMoveKeysChangeData_PerCurve::HasChanges() const
```

AST · строки 25–25

```
25 Возвращает !Handles.IsEmpty()
```

<a id="sym-1022534"></a>

## UE::CurveEditor::FMoveKeysChangeData_PerCurve::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 26 · function

```
UE::CurveEditor::FMoveKeysChangeData_PerCurve::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает HasChanges()
```

<a id="sym-1022535"></a>

## UE::CurveEditor::FMoveKeysChangeData_PerCurve::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 27 · function

```
SIZE_T UE::CurveEditor::FMoveKeysChangeData_PerCurve::GetAllocatedSize() const
```

AST · строки 27–27

```
27 Возвращает Handles.GetAllocatedSize() + Translations.GetAllocatedSize()
```

<a id="sym-1022536"></a>

## UE::CurveEditor::FMoveKeysChangeData_PerCurve::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 30 · function

```
void UE::CurveEditor::FMoveKeysChangeData_PerCurve::Shrink()
```

AST · строки 30–34

```
32 Вызывает Handles.Shrink()
33 Вызывает Translations.Shrink()
```

<a id="sym-1022537"></a>

## UE::CurveEditor::FMoveKeysChangeData::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 46 · function

```
bool UE::CurveEditor::FMoveKeysChangeData::HasChanges() const
```

AST · строки 46–46

```
46 Возвращает !ChangedCurves.IsEmpty()
```

<a id="sym-1022538"></a>

## UE::CurveEditor::FMoveKeysChangeData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 47 · function

```
UE::CurveEditor::FMoveKeysChangeData::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает HasChanges()
```

<a id="sym-1022539"></a>

## UE::CurveEditor::FMoveKeysChangeData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 48 · function

```
SIZE_T UE::CurveEditor::FMoveKeysChangeData::GetAllocatedSize() const
```

AST · строки 48–55

```
50 Возвращает ChangedCurves.GetAllocatedSize() + Algo::TransformAccumulate(ChangedCurves, [](const TPair<FCurveModelID, FMoveKeysChangeData_PerCurve>& Pair) { return Pair.Value.GetAllocatedSize(); }, 0)
```

<a id="sym-1022540"></a>

## UE::CurveEditor::FMoveKeysChangeData::GetAllocatedSize::__anonef8cf1e60102

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 52 · function

```
UE::CurveEditor::FMoveKeysChangeData::GetAllocatedSize::__anonef8cf1e60102(const TPair<FCurveModelID, FMoveKeysChangeData_PerCurve>& Pair)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает Pair.Value.GetAllocatedSize()
```

<a id="sym-1022541"></a>

## UE::CurveEditor::FMoveKeysChangeData::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/MoveKeysChangeData.h, строка 58 · function

```
void UE::CurveEditor::FMoveKeysChangeData::Shrink()
```

AST · строки 58–65

```
60 Вызывает ChangedCurves.Shrink()
61 Перебор — for (TPair<FCurveModelID, FMoveKeysChangeData_PerCurve>& Pair : ChangedCurves)
63   Вызывает Pair.Value.Shrink()
```

<a id="sym-1022542"></a>

## UE::CurveEditor::FRemoveKeysChangeData::HasChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Data/RemoveKeysChangeData.h, строка 19 · function

```
bool UE::CurveEditor::FRemoveKeysChangeData::HasChanges() const
```

AST · строки 19–19

```
19 Возвращает !SavedCurveState.IsEmpty()
```

<a id="sym-1022543"></a>

## UE::CurveEditor::FRemoveKeysChangeData::operator bool

Source/Editor/CurveEditor/Public/Modification/Keys/Data/RemoveKeysChangeData.h, строка 20 · function

```
UE::CurveEditor::FRemoveKeysChangeData::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–20

```
20 Возвращает HasChanges()
```

<a id="sym-1022544"></a>

## UE::CurveEditor::FRemoveKeysChangeData::GetAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/Data/RemoveKeysChangeData.h, строка 21 · function

```
SIZE_T UE::CurveEditor::FRemoveKeysChangeData::GetAllocatedSize() const
```

Возвращает результат FCurveKeyData::GetAllocatedSize с аргументами SavedCurveState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FCurveKeyData::GetAllocatedSize(SavedCurveState)
```

<a id="sym-1022545"></a>

## UE::CurveEditor::FRemoveKeysChangeData::Shrink

Source/Editor/CurveEditor/Public/Modification/Keys/Data/RemoveKeysChangeData.h, строка 24 · function

```
void UE::CurveEditor::FRemoveKeysChangeData::Shrink()
```

AST · строки 24–31

```
26 Вызывает SavedCurveState.Shrink()
27 Перебор — for (TPair<FCurveModelID, FCurveKeyData>& Pair : SavedCurveState)
29   Вызывает Pair.Value.Shrink()
```

<a id="sym-1022546"></a>

## UE::CurveEditor::IMultiCurveChangeVisitor::ProcessChange

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/IMultiCurveChangeVisitor.h, строка 36 · prototype

```
void UE::CurveEditor::IMultiCurveChangeVisitor::ProcessChange(const FCurveModelID & InCurveModel,TFunctionRef<void (ISingleCurveChangeVisitor &)> InProcessCallback)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022547"></a>

## UE::CurveEditor::IMultiCurveChangeVisitor::PreProcessChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/IMultiCurveChangeVisitor.h, строка 39 · function

```
void UE::CurveEditor::IMultiCurveChangeVisitor::PreProcessChanges()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1022548"></a>

## UE::CurveEditor::IMultiCurveChangeVisitor::PostProcessChanges

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/IMultiCurveChangeVisitor.h, строка 41 · function

```
void UE::CurveEditor::IMultiCurveChangeVisitor::PostProcessChanges()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1022549"></a>

## UE::CurveEditor::IMultiCurveChangeVisitor::~IMultiCurveChangeVisitor

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/IMultiCurveChangeVisitor.h, строка 43 · prototype

```
UE::CurveEditor::IMultiCurveChangeVisitor::~IMultiCurveChangeVisitor()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022550"></a>

## UE::CurveEditor::ISingleCurveChangeVisitor::ProcessMoveKeys

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/ISingleCurveChangeVisitor.h, строка 22 · function

```
void UE::CurveEditor::ISingleCurveChangeVisitor::ProcessMoveKeys(FMoveKeysChangeData_PerCurve && InData)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1022551"></a>

## UE::CurveEditor::ISingleCurveChangeVisitor::ProcessAddKeys

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/ISingleCurveChangeVisitor.h, строка 25 · function

```
void UE::CurveEditor::ISingleCurveChangeVisitor::ProcessAddKeys(FCurveKeyData && InData)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1022552"></a>

## UE::CurveEditor::ISingleCurveChangeVisitor::ProcessRemoveKeys

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/ISingleCurveChangeVisitor.h, строка 28 · function

```
void UE::CurveEditor::ISingleCurveChangeVisitor::ProcessRemoveKeys(FCurveKeyData && InData)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1022553"></a>

## UE::CurveEditor::ISingleCurveChangeVisitor::ProcessKeyAttributesChange

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/ISingleCurveChangeVisitor.h, строка 31 · function

```
void UE::CurveEditor::ISingleCurveChangeVisitor::ProcessKeyAttributesChange(FKeyAttributeChangeData_PerCurve && InData)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1022554"></a>

## UE::CurveEditor::ISingleCurveChangeVisitor::ProcessCurveAttributesChange

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/ISingleCurveChangeVisitor.h, строка 34 · function

```
void UE::CurveEditor::ISingleCurveChangeVisitor::ProcessCurveAttributesChange(FCurveAttributeChangeData_PerCurve && InData)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1022555"></a>

## UE::CurveEditor::ISingleCurveChangeVisitor::~ISingleCurveChangeVisitor

Source/Editor/CurveEditor/Public/Modification/Keys/Diff/ISingleCurveChangeVisitor.h, строка 36 · prototype

```
UE::CurveEditor::ISingleCurveChangeVisitor::~ISingleCurveChangeVisitor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022556"></a>

## UE::CurveEditor::ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/Modification/Keys/ECurveChangeFlags.h, строка 40 · prototype

```
UE::CurveEditor::ENUM_CLASS_FLAGS(ECurveChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022557"></a>

## UE::CurveEditor::GenericCurveChange::ApplyChange

Source/Editor/CurveEditor/Public/Modification/Keys/GenericCurveChangeUtils.h, строка 19 · prototype

```
UE_API void UE::CurveEditor::GenericCurveChange::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FGenericCurveChangeData & InDeltaChange,const double InCurrentSliderPos=0)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021195)

Комментарий исходника

```
Applies InDeltaChange to InCurves (redo).
```

<a id="sym-1022558"></a>

## UE::CurveEditor::GenericCurveChange::RevertChange

Source/Editor/CurveEditor/Public/Modification/Keys/GenericCurveChangeUtils.h, строка 23 · prototype

```
UE_API void UE::CurveEditor::GenericCurveChange::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FGenericCurveChangeData & InDeltaChange,const double InCurrentSliderPos=0)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021196)

Комментарий исходника

```
Reverts InDeltaChange from InCurves (undo).
```

<a id="sym-1022559"></a>

## UE::CurveEditor::GenericCurveChange::ApplyChange

Source/Editor/CurveEditor/Public/Modification/Keys/GenericCurveChangeUtils.h, строка 28 · prototype

```
UE_API void UE::CurveEditor::GenericCurveChange::ApplyChange(const FCurveEditor & InCurveEditor,const FGenericCurveChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021197)

Комментарий исходника

```
Applies InDeltaChange to InCurveEditor (redo).
```

<a id="sym-1022560"></a>

## UE::CurveEditor::GenericCurveChange::RevertChange

Source/Editor/CurveEditor/Public/Modification/Keys/GenericCurveChangeUtils.h, строка 30 · prototype

```
UE_API void UE::CurveEditor::GenericCurveChange::RevertChange(const FCurveEditor & InCurveEditor,const FGenericCurveChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021198)

Комментарий исходника

```
Reverts InDeltaChange from InCurveEditor (undo).
```

<a id="sym-1022561"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::TCurvesSnapshotPerfInfo

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 22 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::TCurvesSnapshotPerfInfo(const TMap<T,FCurveDiffingData> & InMap UE_LIFETIMEBOUND)
```

AST · строки 22–22

```
22 Инициализирует — : Data(InMap)
22 Пустое тело функции.
```

<a id="sym-1022562"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::TCurvesSnapshotPerfInfo

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 23 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::TCurvesSnapshotPerfInfo(const FCurvesSnapshot & InSnapshot UE_LIFETIMEBOUND)
```

AST · строки 23–23

```
23 Инициализирует — : Data(InSnapshot.CurveData)
23 Пустое тело функции.
```

<a id="sym-1022563"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetTotalAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 25 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetTotalAllocatedSize() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022574)

<a id="sym-1022564"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumKeys

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 27 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::NumKeys() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022576)

<a id="sym-1022565"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumPositions

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 28 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::NumPositions() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022578)

<a id="sym-1022566"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumAttributes

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 29 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::NumAttributes() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022580)

<a id="sym-1022567"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Keys

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 31 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Keys() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022582)

<a id="sym-1022568"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Positions

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 32 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Positions() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022584)

<a id="sym-1022569"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Attributes

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 33 · prototype

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Attributes() const
```

[Разбор связанной реализации](symbols-1023.md#sym-1022586)

<a id="sym-1022570"></a>

## UE::CurveEditor::ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 48 · prototype

```
UE::CurveEditor::ENUM_CLASS_FLAGS(ECurvesSnapshotPerfFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022571"></a>

## UE::CurveEditor::DumpSnapshotPerfData

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 52 · prototype

```
FString UE::CurveEditor::DumpSnapshotPerfData(const TCurvesSnapshotPerfInfo<T> InData,ECurvesSnapshotPerfFlags InFlags=ECurvesSnapshotPerfFlags::All)
```

[Разбор связанной реализации](symbols-1023.md#sym-1022588)

Комментарий исходника

```
Converts the specified info into a string.
```

<a id="sym-1022572"></a>

## UE::CurveEditor::DumpSnapshotPerfData

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 55 · function

```
FString UE::CurveEditor::DumpSnapshotPerfData(const TMap<T,FCurveDiffingData> & InMap,ECurvesSnapshotPerfFlags InFlags=ECurvesSnapshotPerfFlags::All)
```

AST · строки 55–58

```
57 Возвращает DumpSnapshotPerfData(TCurvesSnapshotPerfInfo<T>(InMap), InFlags)
```

<a id="sym-1022573"></a>

## UE::CurveEditor::DumpSnapshotPerfData

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 59 · function

```
FString UE::CurveEditor::DumpSnapshotPerfData(const FCurvesSnapshot & InSnapshot,ECurvesSnapshotPerfFlags InFlags=ECurvesSnapshotPerfFlags::All)
```

Возвращает результат DumpSnapshotPerfData с аргументами InSnapshot.CurveData, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает DumpSnapshotPerfData(InSnapshot.CurveData, InFlags)
```

<a id="sym-1022574"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetTotalAllocatedSize

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 68 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetTotalAllocatedSize() const
```

AST · строки 68–74

```
70 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.GetAllocatedSize(); }, 0)
```

<a id="sym-1022575"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetTotalAllocatedSize::__anon4c64aabf0102

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 71 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::GetTotalAllocatedSize::__anon4c64aabf0102(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Возвращает Pair.Value.GetAllocatedSize()
```

<a id="sym-1022576"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumKeys

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 77 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::NumKeys() const
```

AST · строки 77–83

```
79 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.KeyHandles.Num(); }, 0)
```

<a id="sym-1022577"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumKeys::__anon4c64aabf0202

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 80 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::NumKeys::__anon4c64aabf0202(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает Pair.Value.KeyHandles.Num()
```

<a id="sym-1022578"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumPositions

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 86 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::NumPositions() const
```

AST · строки 86–92

```
88 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.KeyPositions.Num(); }, 0)
```

<a id="sym-1022579"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumPositions::__anon4c64aabf0302

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 89 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::NumPositions::__anon4c64aabf0302(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает Pair.Value.KeyPositions.Num()
```

<a id="sym-1022580"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumAttributes

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 95 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::NumAttributes() const
```

AST · строки 95–101

```
97 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.KeyAttributes.Num(); }, 0)
```

<a id="sym-1022581"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::NumAttributes::__anon4c64aabf0402

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 98 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::NumAttributes::__anon4c64aabf0402(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает Pair.Value.KeyAttributes.Num()
```

<a id="sym-1022582"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Keys

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 104 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Keys() const
```

AST · строки 104–110

```
106 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.KeyHandles.GetAllocatedSize(); }, 0)
```

<a id="sym-1022583"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Keys::__anon4c64aabf0502

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 107 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Keys::__anon4c64aabf0502(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает Pair.Value.KeyHandles.GetAllocatedSize()
```

<a id="sym-1022584"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Positions

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 113 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Positions() const
```

AST · строки 113–119

```
115 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.KeyPositions.GetAllocatedSize(); }, 0)
```

<a id="sym-1022585"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Positions::__anon4c64aabf0602

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 116 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Positions::__anon4c64aabf0602(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — []
117 Возвращает Pair.Value.KeyPositions.GetAllocatedSize()
```

<a id="sym-1022586"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Attributes

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 122 · function

```
SIZE_T UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Attributes() const
```

AST · строки 122–128

```
124 Возвращает Algo::TransformAccumulate(Data, [](const TPair<T, FCurveDiffingData>& Pair) { return Pair.Value.KeyAttributes.GetAllocatedSize(); }, 0)
```

<a id="sym-1022587"></a>

## UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Attributes::__anon4c64aabf0702

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 125 · function

```
UE::CurveEditor::TCurvesSnapshotPerfInfo::GetAllocatedSize_Attributes::__anon4c64aabf0702(const TPair<T, FCurveDiffingData>& Pair)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — []
126 Возвращает Pair.Value.KeyAttributes.GetAllocatedSize()
```

<a id="sym-1022588"></a>

## UE::CurveEditor::DumpSnapshotPerfData

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 131 · function

```
FString UE::CurveEditor::DumpSnapshotPerfData(const TCurvesSnapshotPerfInfo<T> InData,ECurvesSnapshotPerfFlags InFlags)
```

AST · строки 131–172

```
133 Объявляет — TStringBuilder<256> Buffer;
134 Объявляет — bool bNeedsSeparator = false;
135 Объявляет — const auto AddSeparator = [&bNeedsSeparator, &Buffer] { if (!bNeedsSeparator) { bNeedsSeparator = true; } else { Buffer << TEXT(", "); } };
147 Если (EnumHasAnyFlags(InFlags, ECurvesSnapshotPerfFlags::TotalAllocatedSize))
149   Вызывает AddSeparator()
150   Операция — Buffer << TEXT("Total Size: ") << *FText::AsMemory(InData.GetTotalAllocatedSize()).ToString()
153 Если (EnumHasAnyFlags(InFlags, ECurvesSnapshotPerfFlags::Keys))
155   Вызывает AddSeparator()
156   Операция — Buffer << InData.NumKeys() << TEXT(" keys (") << *FText::AsMemory(InData.GetAllocatedSize_Keys()).ToString() << TEXT(")")
159 Если (EnumHasAnyFlags(InFlags, ECurvesSnapshotPerfFlags::Keys))
161   Вызывает AddSeparator()
162   Операция — Buffer << InData.NumKeys() << TEXT(" positions (") << *FText::AsMemory(InData.GetAllocatedSize_Positions()).ToString() << TEXT(")")
165 Если (EnumHasAnyFlags(InFlags, ECurvesSnapshotPerfFlags::Keys))
167   Вызывает AddSeparator()
168   Операция — Buffer << InData.NumKeys() << TEXT(" attributes (") << *FText::AsMemory(InData.GetAllocatedSize_Attributes()).ToString() << TEXT(")")
171 Возвращает FString(Buffer.ToString())
```

<a id="sym-1022589"></a>

## UE::CurveEditor::DumpSnapshotPerfData::__anon4c64aabf0802

Source/Editor/CurveEditor/Public/Modification/Keys/SnapshotPerfDebugUtils.h, строка 136 · function

```
UE::CurveEditor::DumpSnapshotPerfData::__anon4c64aabf0802
```

Лямбда AST · строки 136–145

```
135 Захват лямбды — [&bNeedsSeparator, &Buffer]
137 Если (!bNeedsSeparator)
139   Записывает в bNeedsSeparator значение true
141 Иначе
143   Операция — Buffer << TEXT(", ")
```

<a id="sym-1022590"></a>

## UE::CurveEditor::FCurveMetaDataIdentifiers::FCurveMetaDataIdentifiers

Source/Editor/CurveEditor/Public/Modification/Resolution/CurveMetaDataIdentifiers.h, строка 36 · function

```
UE::CurveEditor::FCurveMetaDataIdentifiers::FCurveMetaDataIdentifiers(const FCurveModel & InCurveModel)
```

AST · строки 36–43

```
37 Инициализирует — : Owner(InCurveModel.GetOwningObject()) , ShortDisplayName(InCurveModel.GetShortDisplayName()) , LongDisplayName(InCurveModel.GetLongDisplayName()) , IntentionName(InCurveModel.GetIntentionName()) , LongIntentionName(InCurveModel.GetLongIntentionName()) , ChannelName(InCurveModel.GetChannelName())
43 Пустое тело функции.
```

<a id="sym-1022591"></a>

## UE::CurveEditor::operator ==

Source/Editor/CurveEditor/Public/Modification/Resolution/CurveMetaDataIdentifiers.h, строка 45 · function

```
bool UE::CurveEditor::operator ==(const FCurveMetaDataIdentifiers & Left,const FCurveMetaDataIdentifiers & Right)
```

AST · строки 45–53

```
47 Возвращает Left.Owner == Right.Owner && Left.ChannelName == Right.ChannelName && Left.IntentionName == Right.IntentionName && Left.LongIntentionName == Right.LongIntentionName && Left.ShortDisplayName.EqualTo(Right.ShortDisplayName) && Left.LongDisplayName.EqualTo(Right.LongDisplayName)
```

<a id="sym-1022592"></a>

## UE::CurveEditor::operator !=

Source/Editor/CurveEditor/Public/Modification/Resolution/CurveMetaDataIdentifiers.h, строка 54 · function

```
bool UE::CurveEditor::operator !=(const FCurveMetaDataIdentifiers & Left,const FCurveMetaDataIdentifiers & Right)
```

AST · строки 54–57

```
56 Возвращает !(Left == Right)
```

<a id="sym-1022593"></a>

## UE::CurveEditor::FCurveModelLookUpArgs::FCurveModelLookUpArgs

Source/Editor/CurveEditor/Public/Modification/Resolution/CurveModelLookUpInfo.h, строка 29 · function

```
UE::CurveEditor::FCurveModelLookUpArgs::FCurveModelLookUpArgs(const FCurveEditor & CurveEditor,const FCurveModelID & CurveID)
```

AST · строки 29–30

```
29 Инициализирует — : CurveEditor(CurveEditor), CurveID(CurveID)
30 Пустое тело функции.
```

<a id="sym-1022594"></a>

## UE::CurveEditor::FCurveModelLookUpArgs::GetCurveMetaData

Source/Editor/CurveEditor/Public/Modification/Resolution/CurveModelLookUpInfo.h, строка 33 · prototype

```
const FCurveMetaDataIdentifiers * UE::CurveEditor::FCurveModelLookUpArgs::GetCurveMetaData() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021255)

Комментарий исходника

```
@return Metadata information the curve had when it was last added FCurveEditor::AddCurve.
```

<a id="sym-1022595"></a>

## UE::CurveEditor::FTransactionManager::FTransactionManager

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 25 · prototype

```
UE_API UE::CurveEditor::FTransactionManager::FTransactionManager(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021294)

<a id="sym-1022596"></a>

## UE::CurveEditor::FTransactionManager::AppendCurveChange

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 28 · prototype

```
void UE::CurveEditor::FTransactionManager::AppendCurveChange(UObject * InObject,FGenericCurveChangeData InChange,const FText & InDescription=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021295)

Комментарий исходника

```
Appends a changes made to curves. It is associated with the current transaction.
```

<a id="sym-1022597"></a>

## UE::CurveEditor::FTransactionManager::AppendCurveChange

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 34 · prototype

```
void UE::CurveEditor::FTransactionManager::AppendCurveChange(FGenericCurveChangeData InChange,const FText & InDescription=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021296)

Комментарий исходника

```
Appends a changes made to curves. It is associated with the current transaction. 
Use this version when there is no UObject the change can be associated with - otherwise use the UObject overload.
```

<a id="sym-1022598"></a>

## UE::CurveEditor::FTransactionManager::AppendChange

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 46 · prototype

```
UE_API void UE::CurveEditor::FTransactionManager::AppendChange(UObject * InObject,TUniquePtr<FCurveEditorCommandChange> InChange,const FText & InDescription=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021297)

Комментарий исходника

```
Appends a change to the current transaction and associates it with an UObject.

You should prefer this overload whenever possible because it causes the object's package's dirty flag to be saved and restore by the undo system.
Example: If you're modifying a FCurveModel, you'd pass in FCurveModel::GetOwningObject.

@param InObject The object being modified
@param InChange The change to associate with the currently open transaction
@param InDescription Description of the change
```

<a id="sym-1022599"></a>

## UE::CurveEditor::FTransactionManager::AppendChange

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 59 · prototype

```
UE_API void UE::CurveEditor::FTransactionManager::AppendChange(TUniquePtr<FCurveEditorCommandChange> InChange,const FText & InDescription=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021298)

Комментарий исходника

```
Appends a change to the current transaction.
Use this version when there is no UObject the change can be associated with - otherwise use the UObject overload.

The transaction can consist of multiple changes, e.g.
- system 1 may move keys, and
- system 2 could coniditonally snap the keys to full frames after checking that the user has toggled auto-snapping

@param InChange The change to associate with the currently open transaction
@param InDescription Description of the change
```

<a id="sym-1022600"></a>

## UE::CurveEditor::FTransactionManager::DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 61 · prototype

```
UE::CurveEditor::FTransactionManager::DECLARE_MULTICAST_DELEGATE(FOnCommandAppended)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommandAppended). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022601"></a>

## UE::CurveEditor::FTransactionManager::OnCommandAppended

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 63 · function

```
FOnCommandAppended & UE::CurveEditor::FTransactionManager::OnCommandAppended()
```

Границы Ctags · строки 63–63

```
63 Возвращает OnCommandAppendedDelegate
```

<a id="sym-1022602"></a>

## UE::CurveEditor::FTransactionManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 65 · function

```
UE::CurveEditor::FTransactionManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCurvesChanged,const FGenericCurveChangeData &)
```

Границы Ctags · строки 65–67

```
67 Возвращает OnCurvesChangedDelegate
```

<a id="sym-1022603"></a>

## UE::CurveEditor::FTransactionManager::AddReferencedObjects

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 70 · prototype

```
UE_API void UE::CurveEditor::FTransactionManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021299)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1022604"></a>

## UE::CurveEditor::FTransactionManager::GetReferencerName

Source/Editor/CurveEditor/Public/Modification/TransactionManager.h, строка 71 · prototype

```
UE_API FString UE::CurveEditor::FTransactionManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021300)

<a id="sym-1022605"></a>

## UE::CurveEditor::FScopedChangeBase::FScopedChangeBase

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedChangeBase.h, строка 27 · prototype

```
UE::CurveEditor::FScopedChangeBase::FScopedChangeBase(TWeakPtr<FCurveEditor> InCurveEditor,const FText & InDescription)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021311)

<a id="sym-1022606"></a>

## UE::CurveEditor::FScopedChangeBase::Cancel

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedChangeBase.h, строка 30 · function

```
void UE::CurveEditor::FScopedChangeBase::Cancel()
```

Выполняет присваивание bIsCancelled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bIsCancelled значение true
```

<a id="sym-1022607"></a>

## UE::CurveEditor::FScopedChangeBase::IsCancelled

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedChangeBase.h, строка 40 · prototype

```
bool UE::CurveEditor::FScopedChangeBase::IsCancelled() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021312)

Комментарий исходника

```
Whether the change should be appended.
```

<a id="sym-1022608"></a>

## UE::CurveEditor::FScopedChangeBase::TryAppendCommand

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedChangeBase.h, строка 43 · prototype

```
void UE::CurveEditor::FScopedChangeBase::TryAppendCommand(TUniquePtr<FCurveEditorCommandChange> InCommand) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021313)

Комментарий исходника

```
Appends the change if it is not cancelled.
```

<a id="sym-1022609"></a>

## UE::CurveEditor::ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedCurveChange.h, строка 25 · prototype

```
UE::CurveEditor::ENUM_CLASS_FLAGS(EScopedKeyChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022610"></a>

## UE::CurveEditor::FScopedCurveChange::FScopedCurveChange

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedCurveChange.h, строка 117 · prototype

```
UE::CurveEditor::FScopedCurveChange::FScopedCurveChange(TWeakPtr<FCurveEditor> InCurveEditor,FCurveChangeDiff InKeyChangeDiff,const FText & InDescription,EScopedKeyChangeFlags InFlags)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021315)

Комментарий исходника

```
@param InCurveEditor The curve
@param InKeyChangeDiff Contains the data that is supposed to be diffed against
@param InDescription Optional description that will be used for the transaction title. This title does not matter if you have a surrounding FScopedTransaction.
@param InFlags Extra flags to affect the behaviour of the change
```

<a id="sym-1022611"></a>

## UE::CurveEditor::FScopedCurveChange::FScopedCurveChange

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedCurveChange.h, строка 121 · prototype

```
UE::CurveEditor::FScopedCurveChange::FScopedCurveChange(FCurvesSnapshotBuilder InDataToDiff,const FText & InDescription=FText::GetEmpty (),EScopedKeyChangeFlags InFlags=EScopedKeyChangeFlags::Default)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021318)

<a id="sym-1022612"></a>

## UE::CurveEditor::FScopedCurveChange::~FScopedCurveChange

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedCurveChange.h, строка 125 · prototype

```
UE::CurveEditor::FScopedCurveChange::~FScopedCurveChange()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021319)

<a id="sym-1022613"></a>

## UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedCurveChange.h, строка 145 · prototype

```
void UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021320)

<a id="sym-1022614"></a>

## UE::CurveEditor::ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedSelectionChange.h, строка 32 · prototype

```
UE::CurveEditor::ENUM_CLASS_FLAGS(EScopedSelectionChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022615"></a>

## UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedSelectionChange.h, строка 53 · prototype

```
UE_API UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange(TWeakPtr<FCurveEditor> InCurveEditor,EScopedSelectionChangeFlags InFlags=EScopedSelectionChangeFlags::Default)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021323)

<a id="sym-1022616"></a>

## UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedSelectionChange.h, строка 56 · prototype

```
UE_API UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange(TWeakPtr<FCurveEditor> InCurveEditor,const FText & InDescription,EScopedSelectionChangeFlags=EScopedSelectionChangeFlags::Default)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021324)

<a id="sym-1022617"></a>

## UE::CurveEditor::FScopedSelectionChange::~FScopedSelectionChange

Source/Editor/CurveEditor/Public/Modification/Utils/ScopedSelectionChange.h, строка 61 · prototype

```
UE_API UE::CurveEditor::FScopedSelectionChange::~FScopedSelectionChange()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021325)

<a id="sym-1022618"></a>

## FRichCurveEditorModel::FRichCurveEditorModel

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 36 · prototype

```
UE_API FRichCurveEditorModel::FRichCurveEditorModel(UObject * InOwner)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021332)

<a id="sym-1022619"></a>

## FRichCurveEditorModel::GetCurve

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 38 · prototype

```
UE_API const void * FRichCurveEditorModel::GetCurve() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021333)

<a id="sym-1022620"></a>

## FRichCurveEditorModel::Modify

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 40 · prototype

```
UE_API void FRichCurveEditorModel::Modify()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021334)

<a id="sym-1022621"></a>

## FRichCurveEditorModel::DrawCurve

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 42 · prototype

```
UE_API void FRichCurveEditorModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021338)

<a id="sym-1022622"></a>

## FRichCurveEditorModel::GetKeys

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 43 · prototype

```
UE_API void FRichCurveEditorModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021339)

<a id="sym-1022623"></a>

## FRichCurveEditorModel::GetKeyDrawInfo

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 44 · prototype

```
UE_API void FRichCurveEditorModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021340)

<a id="sym-1022624"></a>

## FRichCurveEditorModel::GetKeyPositions

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 46 · prototype

```
UE_API void FRichCurveEditorModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021341)

<a id="sym-1022625"></a>

## FRichCurveEditorModel::SetKeyPositions

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 47 · prototype

```
UE_API void FRichCurveEditorModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021342)

<a id="sym-1022626"></a>

## FRichCurveEditorModel::GetKeyAttributes

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 49 · prototype

```
UE_API void FRichCurveEditorModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021343)

<a id="sym-1022627"></a>

## FRichCurveEditorModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 50 · prototype

```
UE_API void FRichCurveEditorModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021344)

<a id="sym-1022628"></a>

## FRichCurveEditorModel::SetKeyAttributes

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 51 · prototype

```
UE_API void FRichCurveEditorModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021345)

<a id="sym-1022629"></a>

## FRichCurveEditorModel::GetCurveAttributes

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 53 · prototype

```
UE_API void FRichCurveEditorModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021346)

<a id="sym-1022630"></a>

## FRichCurveEditorModel::SetCurveAttributes

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 54 · prototype

```
UE_API void FRichCurveEditorModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021347)

<a id="sym-1022631"></a>

## FRichCurveEditorModel::GetTimeRange

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 55 · prototype

```
UE_API void FRichCurveEditorModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021350)

<a id="sym-1022632"></a>

## FRichCurveEditorModel::GetValueRange

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 56 · prototype

```
UE_API void FRichCurveEditorModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021351)

<a id="sym-1022633"></a>

## FRichCurveEditorModel::GetNumKeys

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 57 · prototype

```
UE_API int32 FRichCurveEditorModel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021352)

<a id="sym-1022634"></a>

## FRichCurveEditorModel::GetNeighboringKeys

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 58 · prototype

```
UE_API void FRichCurveEditorModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021353)

<a id="sym-1022635"></a>

## FRichCurveEditorModel::GetInterpolationMode

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 59 · prototype

```
UE_API TPair<ERichCurveInterpMode,ERichCurveTangentMode> FRichCurveEditorModel::GetInterpolationMode(const double & InTime,ERichCurveInterpMode DefaultInterpolationMode,ERichCurveTangentMode DefaultTangentMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021354)

<a id="sym-1022636"></a>

## FRichCurveEditorModel::Evaluate

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 61 · prototype

```
UE_API bool FRichCurveEditorModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021336)

<a id="sym-1022637"></a>

## FRichCurveEditorModel::AddKeys

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 62 · prototype

```
UE_API void FRichCurveEditorModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021335)

<a id="sym-1022638"></a>

## FRichCurveEditorModel::RemoveKeys

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 63 · prototype

```
UE_API void FRichCurveEditorModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021337)

<a id="sym-1022639"></a>

## FRichCurveEditorModel::CreateKeyProxies

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 65 · prototype

```
UE_API void FRichCurveEditorModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021348)

<a id="sym-1022640"></a>

## FRichCurveEditorModel::CreateBufferedCurveCopy

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 67 · prototype

```
UE_API TUniquePtr<IBufferedCurveModel> FRichCurveEditorModel::CreateBufferedCurveCopy() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021349)

<a id="sym-1022641"></a>

## FRichCurveEditorModel::GetOwningObject

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 69 · function

```
UObject * FRichCurveEditorModel::GetOwningObject() const
```

Возвращает результат WeakOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает WeakOwner.Get()
```

<a id="sym-1022642"></a>

## FRichCurveEditorModel::SetClampInputRange

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 72 · function

```
void FRichCurveEditorModel::SetClampInputRange(TAttribute<TRange<double>> InClampInputRange)
```

Выполняет присваивание ClampInputRange из InClampInputRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в ClampInputRange значение InClampInputRange
```

<a id="sym-1022643"></a>

## FRichCurveEditorModel::IsValid

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 76 · prototype

```
bool FRichCurveEditorModel::IsValid() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022644"></a>

## FRichCurveEditorModel::GetRichCurve

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 79 · prototype

```
FRichCurve & FRichCurveEditorModel::GetRichCurve()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022645"></a>

## FRichCurveEditorModel::GetReadOnlyRichCurve

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 80 · prototype

```
const FRichCurve & FRichCurveEditorModel::GetReadOnlyRichCurve() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022646"></a>

## FRichCurveEditorModelRaw::FRichCurveEditorModelRaw

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 93 · prototype

```
UE_API FRichCurveEditorModelRaw::FRichCurveEditorModelRaw(FRichCurve * InRichCurve,UObject * InOwner)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021355)

<a id="sym-1022647"></a>

## FRichCurveEditorModelRaw::IsReadOnly

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 95 · prototype

```
UE_API bool FRichCurveEditorModelRaw::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021356)

<a id="sym-1022648"></a>

## FRichCurveEditorModelRaw::SetIsReadOnly

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 97 · prototype

```
UE_API void FRichCurveEditorModelRaw::SetIsReadOnly(TAttribute<bool> InReadOnlyAttribute)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021357)

<a id="sym-1022649"></a>

## FRichCurveEditorModelRaw::IsValid

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 100 · function

```
bool FRichCurveEditorModelRaw::IsValid() const
```

Результат определяет оператор != для левого операнда RichCurve и правого операнда nullptr.

AST · строки 100–100

```
100 Возвращает RichCurve != nullptr
```

<a id="sym-1022650"></a>

## FRichCurveEditorModelRaw::GetRichCurve

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 101 · prototype

```
UE_API FRichCurve & FRichCurveEditorModelRaw::GetRichCurve()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021358)

<a id="sym-1022651"></a>

## FRichCurveEditorModelRaw::GetReadOnlyRichCurve

Source/Editor/CurveEditor/Public/RichCurveEditorModel.h, строка 102 · prototype

```
UE_API const FRichCurve & FRichCurveEditorModelRaw::GetReadOnlyRichCurve() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021359)

<a id="sym-1022652"></a>

## SCurveEditorPanel::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 63 · function

```
SCurveEditorPanel::SLATE_BEGIN_ARGS(SCurveEditorPanel)
```

AST · строки 63–66

```
64 Инициализирует — : _GridLineTint(FLinearColor(0.1f, 0.1f, 0.1f, 1.f)) , _MinimumViewPanelHeight(300.0f)
66 Пустое тело функции.
```

<a id="sym-1022653"></a>

## SCurveEditorPanel::SLATE_ATTRIBUTE

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 69 · prototype

```
SCurveEditorPanel::SLATE_ATTRIBUTE(FLinearColor,GridLineTint)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Color to draw grid lines
```

<a id="sym-1022654"></a>

## SCurveEditorPanel::~SCurveEditorPanel

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 89 · prototype

```
UE_API SCurveEditorPanel::~SCurveEditorPanel()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021366)

<a id="sym-1022655"></a>

## SCurveEditorPanel::Construct

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 94 · prototype

```
UE_API void SCurveEditorPanel::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021367)

Комментарий исходника

```
Construct a new curve editor panel widget
```

<a id="sym-1022656"></a>

## SCurveEditorPanel::GetCommands

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 99 · function

```
TSharedPtr<FUICommandList> SCurveEditorPanel::GetCommands() const
```

AST · строки 99–102

```
101 Возвращает CommandList
```

<a id="sym-1022657"></a>

## SCurveEditorPanel::GetKeyDetailsView

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 107 · function

```
TSharedPtr<class SCurveKeyDetailPanel> SCurveEditorPanel::GetKeyDetailsView() const
```

AST · строки 107–110

```
109 Возвращает KeyDetailsView
```

<a id="sym-1022658"></a>

## SCurveEditorPanel::GetFilterPanel

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 115 · function

```
TSharedPtr<class SCurveEditorFilterPanel> SCurveEditorPanel::GetFilterPanel() const
```

AST · строки 115–118

```
117 Возвращает FilterPanel
```

<a id="sym-1022659"></a>

## SCurveEditorPanel::GetToolPropertiesPanel

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 123 · function

```
TSharedPtr<class SCurveEditorToolProperties> SCurveEditorPanel::GetToolPropertiesPanel() const
```

AST · строки 123–126

```
125 Возвращает ToolPropertiesPanel
```

<a id="sym-1022660"></a>

## SCurveEditorPanel::AddView

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 128 · prototype

```
UE_API void SCurveEditorPanel::AddView(TSharedRef<SCurveEditorView> ViewToAdd)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021381)

<a id="sym-1022661"></a>

## SCurveEditorPanel::RemoveView

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 130 · prototype

```
UE_API void SCurveEditorPanel::RemoveView(TSharedRef<SCurveEditorView> ViewToRemove)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021382)

<a id="sym-1022662"></a>

## SCurveEditorPanel::GetToolbarExtender

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 136 · prototype

```
UE_API TSharedPtr<FExtender> SCurveEditorPanel::GetToolbarExtender()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021423)

Комментарий исходника

```
This returns an extender which is pre-configured with the standard set of Toolbar Icons. Implementers of SCurveEditorPanel should use this
to generate the icons and then add any additional context-specific icons (such as save buttons in the Asset Editor) to ensure that the Curve
Editor has a consistent set (and order) of icons across all usages.
```

<a id="sym-1022663"></a>

## SCurveEditorPanel::GetScrollPanelGeometry

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 139 · prototype

```
UE_API const FGeometry & SCurveEditorPanel::GetScrollPanelGeometry() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021420)

Комментарий исходника

```
Access the cached geometry of the outer scroll panel that contains this panel's views
```

<a id="sym-1022664"></a>

## SCurveEditorPanel::GetViewContainerGeometry

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 142 · prototype

```
UE_API const FGeometry & SCurveEditorPanel::GetViewContainerGeometry() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021421)

Комментарий исходника

```
Access the cached geometry of container housing all this panel's views
```

<a id="sym-1022665"></a>

## SCurveEditorPanel::GetViews

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 145 · prototype

```
UE_API TArrayView<const TSharedPtr<SCurveEditorView>> SCurveEditorPanel::GetViews() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021368)

Комментарий исходника

```
Get all the views stored in this panel.
```

<a id="sym-1022666"></a>

## SCurveEditorPanel::GetGridLineTint

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 148 · function

```
FLinearColor SCurveEditorPanel::GetGridLineTint() const
```

Возвращает результат GridLineTintAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает GridLineTintAttribute.Get()
```

<a id="sym-1022667"></a>

## SCurveEditorPanel::ScrollBy

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 151 · prototype

```
UE_API void SCurveEditorPanel::ScrollBy(float Amount)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021369)

Комментарий исходника

```
Scroll this panel's view scroll box vertically by the specified amount
```

<a id="sym-1022668"></a>

## SCurveEditorPanel::FindViews

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 160 · function

```
TMultiMap<FCurveModelID,TSharedRef<SCurveEditorView>>::TConstKeyIterator SCurveEditorPanel::FindViews(TRetainedRef<FCurveModelID> InCurveID)
```

AST · строки 160–163

```
162 Возвращает CurveViews.CreateConstKeyIterator(InCurveID.Get())
```

<a id="sym-1022669"></a>

## SCurveEditorPanel::RemoveCurveFromViews

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 168 · prototype

```
UE_API void SCurveEditorPanel::RemoveCurveFromViews(FCurveModelID InCurveID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021379)

Комментарий исходника

```
Remove the specified curve from all views it is currently displayed on.
```

<a id="sym-1022670"></a>

## SCurveEditorPanel::GetViewMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 171 · function

```
ECurveEditorViewID SCurveEditorPanel::GetViewMode() const
```

AST · строки 171–171

```
171 Возвращает DefaultViewID
```

<a id="sym-1022671"></a>

## SCurveEditorPanel::PostUndo

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 174 · prototype

```
UE_API void SCurveEditorPanel::PostUndo()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021380)

Комментарий исходника

```
Undo occurred, invalidate or update internal structures
```

<a id="sym-1022672"></a>

## SCurveEditorPanel::ResetMinMaxes

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 177 · prototype

```
UE_API void SCurveEditorPanel::ResetMinMaxes()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021378)

Комментарий исходника

```
Reset Stored Min/Max's
```

<a id="sym-1022673"></a>

## SCurveEditorPanel::UpdateAxisSnapping

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 180 · prototype

```
UE_API void SCurveEditorPanel::UpdateAxisSnapping()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021376)

Комментарий исходника

```
Update the axis snapping based on the settings.
```

<a id="sym-1022674"></a>

## SCurveEditorPanel::FilterClassChanged

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 184 · prototype

```
UE_API void SCurveEditorPanel::FilterClassChanged()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021419)

<a id="sym-1022675"></a>

## SCurveEditorPanel::EnablePendingFocusOnHovering

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 187 · prototype

```
UE_API void SCurveEditorPanel::EnablePendingFocusOnHovering(const bool InEnabled)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021411)

Комментарий исходника

```
Enable/disable pending focus
```

<a id="sym-1022676"></a>

## SCurveEditorPanel::OnPostRebuildCurveViews

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 190 · function

```
FSimpleMulticastDelegate & SCurveEditorPanel::OnPostRebuildCurveViews()
```

Границы Ctags · строки 190–190

```
190 Возвращает OnPostRebuildCurveViewsDelegate
```

<a id="sym-1022677"></a>

## SCurveEditorPanel::Tick

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 194 · prototype

```
UE_API void SCurveEditorPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021377)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1022678"></a>

## SCurveEditorPanel::SupportsKeyboardFocus

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 198 · function

```
bool SCurveEditorPanel::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-1022679"></a>

## SCurveEditorPanel::OnKeyDown

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 199 · prototype

```
UE_API FReply SCurveEditorPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021408)

<a id="sym-1022680"></a>

## SCurveEditorPanel::OnMouseEnter

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 200 · prototype

```
UE_API void SCurveEditorPanel::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021409)

<a id="sym-1022681"></a>

## SCurveEditorPanel::OnMouseLeave

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 201 · prototype

```
UE_API void SCurveEditorPanel::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021410)

<a id="sym-1022682"></a>

## SCurveEditorPanel::CombineEditorExtensions

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 204 · prototype

```
UE_API TSharedPtr<FExtender> SCurveEditorPanel::CombineEditorExtensions() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021424)

Комментарий исходника

```
@return Extender combining all ICurveEditorModule::GetAllToolBarMenuExtenders and the owning FCurveEditor's ICurveEditorExtensions.
```

<a id="sym-1022683"></a>

## SCurveEditorPanel::BuildToolbar

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 206 · prototype

```
UE_API void SCurveEditorPanel::BuildToolbar(FToolBarBuilder & InToolBarBuilder,TSharedPtr<FExtender> InBaseExtender)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021425)

Комментарий исходника

```
Adds all base curve editor UI elements to ToolbarBuilder.
```

<a id="sym-1022684"></a>

## SCurveEditorPanel::MakeTimeSnapMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 208 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeTimeSnapMenu()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021428)

<a id="sym-1022685"></a>

## SCurveEditorPanel::GetTimeSnapMenuTooltip

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 209 · prototype

```
UE_API FText SCurveEditorPanel::GetTimeSnapMenuTooltip() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021431)

<a id="sym-1022686"></a>

## SCurveEditorPanel::MakeGridSpacingMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 211 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeGridSpacingMenu()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021432)

<a id="sym-1022687"></a>

## SCurveEditorPanel::MakeAxisSnapMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 212 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeAxisSnapMenu()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021435)

<a id="sym-1022688"></a>

## SCurveEditorPanel::IsInlineEditPanelEditable

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 214 · prototype

```
UE_API bool SCurveEditorPanel::IsInlineEditPanelEditable() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021436)

<a id="sym-1022689"></a>

## SCurveEditorPanel::ShouldInstructionOverlayBeVisible

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 215 · prototype

```
UE_API EVisibility SCurveEditorPanel::ShouldInstructionOverlayBeVisible() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021437)

<a id="sym-1022690"></a>

## SCurveEditorPanel::MakeToolsComboMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 219 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeToolsComboMenu(TSharedPtr<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021438)

<a id="sym-1022691"></a>

## SCurveEditorPanel::GetCurrentToolLabel

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 220 · prototype

```
UE_API FText SCurveEditorPanel::GetCurrentToolLabel() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021439)

<a id="sym-1022692"></a>

## SCurveEditorPanel::GetCurrentToolDescription

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 221 · prototype

```
UE_API FText SCurveEditorPanel::GetCurrentToolDescription() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021440)

<a id="sym-1022693"></a>

## SCurveEditorPanel::GetCurrentToolIcon

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 222 · prototype

```
UE_API FSlateIcon SCurveEditorPanel::GetCurrentToolIcon() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021441)

<a id="sym-1022694"></a>

## SCurveEditorPanel::MakeTangentModeMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 227 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeTangentModeMenu()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021389)

Комментарий исходника

```
Tangent mode toolbar combo button
```

<a id="sym-1022695"></a>

## SCurveEditorPanel::GetTangentModeLabel

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 228 · prototype

```
UE_API FText SCurveEditorPanel::GetTangentModeLabel() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021390)

<a id="sym-1022696"></a>

## SCurveEditorPanel::GetTangentModeTooltip

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 229 · prototype

```
UE_API FText SCurveEditorPanel::GetTangentModeTooltip() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021391)

<a id="sym-1022697"></a>

## SCurveEditorPanel::GetTangentModeIcon

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 230 · prototype

```
UE_API FSlateIcon SCurveEditorPanel::GetTangentModeIcon() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021392)

<a id="sym-1022698"></a>

## SCurveEditorPanel::DetermineTangentMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 247 · prototype

```
UE_API ETangentModeComboState SCurveEditorPanel::DetermineTangentMode() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021393)

<a id="sym-1022699"></a>

## SCurveEditorPanel::GetSplitterVisibility

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 254 · prototype

```
UE_API EVisibility SCurveEditorPanel::GetSplitterVisibility() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021394)

Комментарий исходника

```
Get the visibility for the value splitter control
```

<a id="sym-1022700"></a>

## SCurveEditorPanel::UpdateTime

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 257 · prototype

```
UE_API void SCurveEditorPanel::UpdateTime()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021387)

Комментарий исходника

```
~ Event bindings
```

<a id="sym-1022701"></a>

## SCurveEditorPanel::UpdateEditBox

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 258 · prototype

```
UE_API void SCurveEditorPanel::UpdateEditBox()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021388)

<a id="sym-1022702"></a>

## SCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 261 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu(TSharedPtr<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021412)

Комментарий исходника

```
Creates the drop-down list you see when changing Curve View options.
```

<a id="sym-1022703"></a>

## SCurveEditorPanel::MakeCurvesMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 263 · prototype

```
UE_API TSharedRef<SWidget> SCurveEditorPanel::MakeCurvesMenu(TSharedPtr<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021413)

Комментарий исходника

```
Creates the drop-down for changing curves on a whole.
```

<a id="sym-1022704"></a>

## SCurveEditorPanel::AddPreInfinityToMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 264 · prototype

```
UE_API void SCurveEditorPanel::AddPreInfinityToMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021414)

<a id="sym-1022705"></a>

## SCurveEditorPanel::AddPostInfinityToMenu

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 265 · prototype

```
UE_API void SCurveEditorPanel::AddPostInfinityToMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021415)

<a id="sym-1022706"></a>

## SCurveEditorPanel::GetCurveExtrapolationPreIcon

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 266 · prototype

```
UE_API FSlateIcon SCurveEditorPanel::GetCurveExtrapolationPreIcon() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021416)

<a id="sym-1022707"></a>

## SCurveEditorPanel::GetCurveExtrapolationPostIcon

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 267 · prototype

```
UE_API FSlateIcon SCurveEditorPanel::GetCurveExtrapolationPostIcon() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021417)

<a id="sym-1022708"></a>

## SCurveEditorPanel::ShowCurveFilterUI

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 270 · prototype

```
UE_API void SCurveEditorPanel::ShowCurveFilterUI(TSubclassOf<UCurveEditorFilterBase> FilterClass)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021418)

Комментарий исходника

```
Creates the Curve Editor Filter UI and pre-populates it with the specified class.
```

<a id="sym-1022709"></a>

## SCurveEditorPanel::BindCommands

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 277 · prototype

```
void SCurveEditorPanel::BindCommands()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021370)

Комментарий исходника

```
Bind command mappings for this widget
```

<a id="sym-1022710"></a>

## SCurveEditorPanel::HandleSetKeyAttributesCommand

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 280 · prototype

```
void SCurveEditorPanel::HandleSetKeyAttributesCommand(FKeyAttributes InKeyAttributes,FText InDescription)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021395)

Комментарий исходника

```
Assign new attributes to the currently selected keys
```

<a id="sym-1022711"></a>

## SCurveEditorPanel::SetKeyAttributesOnSelection

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 282 · prototype

```
void SCurveEditorPanel::SetKeyAttributesOnSelection(const FKeyAttributes & InKeyAttributes,const FText & InDescription) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021396)

Комментарий исходника

```
Sets the key attributes on all selected keys.
```

<a id="sym-1022712"></a>

## SCurveEditorPanel::SetKeyAttributesOnAllCurves

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 284 · prototype

```
void SCurveEditorPanel::SetKeyAttributesOnAllCurves(const FKeyAttributes & InKeyAttributes,const FText & InDescription) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021397)

Комментарий исходника

```
Sets the key attributes on all keys.
```

<a id="sym-1022713"></a>

## SCurveEditorPanel::SetCurveAttributes

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 289 · prototype

```
void SCurveEditorPanel::SetCurveAttributes(FCurveAttributes CurveAttributes,FText Description)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021398)

Комментарий исходника

```
Assign new curve attributes to all visible curves
```

<a id="sym-1022714"></a>

## SCurveEditorPanel::CompareCommonInterpolationMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 292 · prototype

```
bool SCurveEditorPanel::CompareCommonInterpolationMode(ERichCurveInterpMode InterpMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021399)

Комментарий исходника

```
Compare all the currently selected keys' interp modes against the specified interp mode
```

<a id="sym-1022715"></a>

## SCurveEditorPanel::CompareCommonTangentMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 295 · prototype

```
bool SCurveEditorPanel::CompareCommonTangentMode(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021400)

Комментарий исходника

```
Compare all the currently selected keys' tangent modes against the specified tangent mode
```

<a id="sym-1022716"></a>

## SCurveEditorPanel::CompareCommonTangentWeightMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 298 · prototype

```
bool SCurveEditorPanel::CompareCommonTangentWeightMode(ERichCurveInterpMode InterpMode,ERichCurveTangentWeightMode TangentWeightMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021401)

Комментарий исходника

```
Compare all the currently selected keys' tangent modes against the specified tangent mode
```

<a id="sym-1022717"></a>

## SCurveEditorPanel::CompareCommonPreExtrapolationMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 301 · prototype

```
bool SCurveEditorPanel::CompareCommonPreExtrapolationMode(ERichCurveExtrapolation PreExtrapolationMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021402)

Комментарий исходника

```
Compare all the visible curves' pre-extrapolation modes against the specified extrapolation mode
```

<a id="sym-1022718"></a>

## SCurveEditorPanel::CompareCommonPostExtrapolationMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 304 · prototype

```
bool SCurveEditorPanel::CompareCommonPostExtrapolationMode(ERichCurveExtrapolation PostExtrapolationMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021403)

Комментарий исходника

```
Compare all the visible curves' post-extrapolation modes against the specified extrapolation mode
```

<a id="sym-1022719"></a>

## SCurveEditorPanel::ToggleWeightedTangents

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 309 · prototype

```
UE_API void SCurveEditorPanel::ToggleWeightedTangents()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021404)

Комментарий исходника

```
Toggle weighted tangents on the current selection
```

<a id="sym-1022720"></a>

## SCurveEditorPanel::CanToggleWeightedTangents

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 314 · prototype

```
UE_API bool SCurveEditorPanel::CanToggleWeightedTangents() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021405)

Комментарий исходника

```
Check whether we can toggle weighted tangents on the current selection
```

<a id="sym-1022721"></a>

## SCurveEditorPanel::CanSetKeyInterpolation

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 319 · prototype

```
UE_API bool SCurveEditorPanel::CanSetKeyInterpolation() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021406)

Комментарий исходника

```
Check whether or not we can set a key interpolation on the current selection. If no keys are selected, you can't set an interpolation!
```

<a id="sym-1022722"></a>

## SCurveEditorPanel::SetAxisSnapping

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 322 · prototype

```
UE_API void SCurveEditorPanel::SetAxisSnapping(ECurveEditorSnapAxis)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021375)

Комментарий исходника

```
Sets the axis snapping to the specified value. Only supports X, Y and None.
```

<a id="sym-1022723"></a>

## SCurveEditorPanel::GetCurveEditor

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 325 · function

```
TSharedPtr<FCurveEditor> SCurveEditorPanel::GetCurveEditor() const
```

AST · строки 325–325

```
325 Возвращает CurveEditor
```

<a id="sym-1022724"></a>

## SCurveEditorPanel::GetColumnFillCoefficient

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 327 · function

```
float SCurveEditorPanel::GetColumnFillCoefficient(int32 ColumnIndex) const
```

AST · строки 327–331

```
329 Вызывает ensure(ColumnIndex == 0 || ColumnIndex == 1)
330 Возвращает ColumnFillCoefficients[ColumnIndex]
```

<a id="sym-1022725"></a>

## SCurveEditorPanel::OnColumnFillCoefficientChanged

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 334 · prototype

```
UE_API void SCurveEditorPanel::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021443)

Комментарий исходника

```
Called when a column fill percentage is changed by a splitter slot.
```

<a id="sym-1022726"></a>

## SCurveEditorPanel::OnSplitterFinishedResizing

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 336 · prototype

```
UE_API void SCurveEditorPanel::OnSplitterFinishedResizing()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021442)

<a id="sym-1022727"></a>

## SCurveEditorPanel::CreateViewOfType

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 348 · prototype

```
UE_API TSharedPtr<SCurveEditorView> SCurveEditorPanel::CreateViewOfType(FCurveModelID CurveModelID,ECurveEditorViewID ViewTypeID,bool bPinned)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021383)

Комментарий исходника

```
Create a new view for a model of the specified type, and add the curve to the view

@param CurveModelID The ID of the curve we're creating a view for
@param ViewTypeID   The ID of the view we'd like to create
@param bPinned      Whether the view should be pinned or not
@return A new view or nullptr if one could not be created
```

<a id="sym-1022728"></a>

## SCurveEditorPanel::SetViewMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 397 · prototype

```
UE_API void SCurveEditorPanel::SetViewMode(const ECurveEditorViewID NewViewMode)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021373)

Комментарий исходника

```
Sets the View Mode for the UI to the specified mode. This will destroy and re-create all views, but leave additional pinned views unmodified.
```

<a id="sym-1022729"></a>

## SCurveEditorPanel::CompareViewMode

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 400 · prototype

```
UE_API bool SCurveEditorPanel::CompareViewMode(const ECurveEditorViewID InViewMode) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021374)

Комментарий исходника

```
Compare if our current view mode matches the specified one. Utility function for the UI.
```

<a id="sym-1022730"></a>

## SCurveEditorPanel::RebuildCurveViews

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 403 · prototype

```
UE_API void SCurveEditorPanel::RebuildCurveViews()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021384)

Комментарий исходника

```
Rebuild the Curve Views layout to match the currently specified View Mode.
```

<a id="sym-1022731"></a>

## SCurveEditorPanel::OnCurveEditorToolChanged

Source/Editor/CurveEditor/Public/SCurveEditorPanel.h, строка 406 · prototype

```
UE_API void SCurveEditorPanel::OnCurveEditorToolChanged(FCurveEditorToolID InToolId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021386)

Комментарий исходника

```
Reconstructs the properties widget on tool switch
```

<a id="sym-1022732"></a>

## SCurveEditorToolProperties::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 22 · function

```
SCurveEditorToolProperties::SLATE_BEGIN_ARGS(SCurveEditorToolProperties)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1022733"></a>

## SCurveEditorToolProperties::SCurveEditorToolProperties

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 27 · function

```
SLATE_END_ARGS () SCurveEditorToolProperties::SCurveEditorToolProperties()
```

AST · строки 27–27

```
27 Инициализирует — : ToolId(FCurveEditorToolID::Unset())
27 Пустое тело функции.
```

<a id="sym-1022734"></a>

## SCurveEditorToolProperties::Construct

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 29 · prototype

```
UE_API void SCurveEditorToolProperties::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor,FCurveEditorToolID ToolId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021444)

<a id="sym-1022735"></a>

## SCurveEditorToolProperties::OnToolChanged

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 35 · prototype

```
UE_API void SCurveEditorToolProperties::OnToolChanged(FCurveEditorToolID NewToolId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021445)

Комментарий исходника

```
Called when the curve editor tool changes
Sets the new tool ID and rebuilds the details view
```

<a id="sym-1022736"></a>

## SCurveEditorToolProperties::GetStructureDetailsView

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 38 · function

```
TSharedPtr<class IStructureDetailsView> SCurveEditorToolProperties::GetStructureDetailsView() const
```

AST · строки 38–38

```
38 Возвращает DetailsView
```

<a id="sym-1022737"></a>

## SCurveEditorToolProperties::RebuildProperties

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 46 · prototype

```
UE_API void SCurveEditorToolProperties::RebuildProperties()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021446)

Комментарий исходника

```
Rebuilds details view
Called either by the tool itself when it's properties change or when the curve editor tool changes
```

<a id="sym-1022738"></a>

## SCurveEditorToolProperties::OnFinishedChangingProperties

Source/Editor/CurveEditor/Public/SCurveEditorToolProperties.h, строка 52 · prototype

```
UE_API void SCurveEditorToolProperties::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021447)

Комментарий исходника

```
Called when the user enters in a new value for one of the properties
Calls OnToolOptionsUpdated on the current tool
```

<a id="sym-1022739"></a>

## FCurveEditorViewAxisID::FCurveEditorViewAxisID

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 43 · function

```
FCurveEditorViewAxisID::FCurveEditorViewAxisID()
```

AST · строки 43–45

```
44 Инициализирует — : Index(std::numeric_limits<uint8>::max())
45 Пустое тело функции.
```

<a id="sym-1022740"></a>

## FCurveEditorViewAxisID::FCurveEditorViewAxisID

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 46 · function

```
FCurveEditorViewAxisID::FCurveEditorViewAxisID(uint8 InIndex)
```

AST · строки 46–50

```
47 Инициализирует — : Index(InIndex)
49 Вызывает check(InIndex < std::numeric_limits<uint8>::max())
```

<a id="sym-1022741"></a>

## FCurveEditorViewAxisID::operator bool

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 52 · function

```
FCurveEditorViewAxisID::operator bool() const
```

Границы Ctags · строки 52–55

```
54 Возвращает Index != std::numeric_limits<uint8>::max()
```

<a id="sym-1022742"></a>

## GetTypeHash

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 57 · function

```
uint32 GetTypeHash(FCurveEditorViewAxisID In)
```

Возвращает результат GetTypeHash с аргументами In.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GetTypeHash(In.Index)
```

<a id="sym-1022743"></a>

## operator ==

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 62 · function

```
bool operator ==(FCurveEditorViewAxisID A,FCurveEditorViewAxisID B)
```

Результат определяет оператор == для левого операнда A.Index и правого операнда B.Index.

AST · строки 62–65

```
64 Возвращает A.Index == B.Index
```

<a id="sym-1022744"></a>

## operator !=

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 67 · function

```
bool operator !=(FCurveEditorViewAxisID A,FCurveEditorViewAxisID B)
```

Результат определяет оператор != для левого операнда A.Index и правого операнда B.Index.

AST · строки 67–70

```
69 Возвращает A.Index != B.Index
```

<a id="sym-1022745"></a>

## operator <

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 72 · function

```
bool operator <(FCurveEditorViewAxisID A,FCurveEditorViewAxisID B)
```

Результат определяет оператор < для левого операнда A.Index и правого операнда B.Index.

AST · строки 72–75

```
74 Возвращает A.Index < B.Index
```

<a id="sym-1022746"></a>

## FCurveEditorViewAxisID::operator int32

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 79 · function

```
FCurveEditorViewAxisID::operator int32() const
```

Границы Ctags · строки 79–83

```
81 Вызывает check(Index != std::numeric_limits<uint8>::max())
82 Возвращает Index
```

<a id="sym-1022747"></a>

## FCurveEditorViewAxisID::operator =

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 85 · function

```
FCurveEditorViewAxisID & FCurveEditorViewAxisID::operator =(int32 InIndex)
```

Границы Ctags · строки 85–90

```
87 Вызывает check(InIndex >= 0 && InIndex < 255)
88 Записывает в Index значение static_cast<uint8>(InIndex)
89 Возвращает *this
```

<a id="sym-1022748"></a>

## SCurveEditorView::SCurveEditorView

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 127 · prototype

```
UE_API SCurveEditorView::SCurveEditorView()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021448)

Комментарий исходника

```
Default constructor
```

<a id="sym-1022749"></a>

## SCurveEditorView::~SCurveEditorView

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 128 · prototype

```
UE_API SCurveEditorView::~SCurveEditorView()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021449)

<a id="sym-1022750"></a>

## SCurveEditorView::GetViewSpace

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 133 · prototype

```
UE_API FCurveEditorScreenSpace SCurveEditorView::GetViewSpace() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021454)

Комментарий исходника

```
Get the default screen space ultility that defines this view's input, output and pixel metrics
```

<a id="sym-1022751"></a>

## SCurveEditorView::GetViewSpace

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 138 · prototype

```
UE_API FCurveEditorScreenSpace SCurveEditorView::GetViewSpace(const FName & InHorizontalAxis,const FName & InVerticalAxis) const
```

Комментарий исходника

```
Get the screen space ultility that defines this view's input, output and pixel metrics for the specified axis combination
```

<a id="sym-1022752"></a>

## SCurveEditorView::GetCurveSpace

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 144 · prototype

```
UE_API FCurveEditorScreenSpace SCurveEditorView::GetCurveSpace(FCurveModelID CurveID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021455)

Комментарий исходника

```
Get the screen space ultility that defines the specified curves's input, output and pixel metrics.
The resulting struct defines the transformation from this view's widget pixel space to the curve input/output space
```

<a id="sym-1022753"></a>

## SCurveEditorView::GetViewToCurveTransform

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 147 · prototype

```
UE_API FTransform2d SCurveEditorView::GetViewToCurveTransform(FCurveModelID CurveID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021456)

Комментарий исходника

```
@return The transform used to translate view space (absolute key coordinates) to the curve space (e.g. 0-1 range in normalized view).
```

<a id="sym-1022754"></a>

## SCurveEditorView::GetHorizontalAxisSpace

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 152 · prototype

```
UE_API FCurveEditorScreenSpaceH SCurveEditorView::GetHorizontalAxisSpace(FCurveEditorViewAxisID ID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021457)

Комментарий исходника

```
Retrieve the horizontal screen-space information for the specified axis
```

<a id="sym-1022755"></a>

## SCurveEditorView::GetVerticalAxisSpace

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 157 · prototype

```
UE_API FCurveEditorScreenSpaceV SCurveEditorView::GetVerticalAxisSpace(FCurveEditorViewAxisID ID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021458)

Комментарий исходника

```
Retrieve the vertical screen-space information for the specified axis
```

<a id="sym-1022756"></a>

## SCurveEditorView::GetAxisForCurve

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 162 · prototype

```
UE_API FCurveEditorViewAxisID SCurveEditorView::GetAxisForCurve(FCurveModelID CurveID,ECurveEditorAxisOrientation AxisOrientation) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021459)

Комментарий исходника

```
Retrueve the axis ID assigned to the specified curve and orientation
```

<a id="sym-1022757"></a>

## SCurveEditorView::GetAxis

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 167 · prototype

```
UE_API TSharedPtr<FCurveEditorAxis> SCurveEditorView::GetAxis(FCurveEditorViewAxisID ID,ECurveEditorAxisOrientation AxisOrientation) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021460)

Комментарий исходника

```
Retrueve the axis associated with the specified ID and orientation
```

<a id="sym-1022758"></a>

## SCurveEditorView::ShouldAutoSize

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 172 · function

```
bool SCurveEditorView::ShouldAutoSize() const
```

AST · строки 172–175

```
174 Возвращает bAutoSize
```

<a id="sym-1022759"></a>

## SCurveEditorView::IsInteractive

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 180 · function

```
bool SCurveEditorView::IsInteractive() const
```

AST · строки 180–183

```
182 Возвращает bInteractive
```

<a id="sym-1022760"></a>

## SCurveEditorView::HasCapacity

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 188 · function

```
bool SCurveEditorView::HasCapacity() const
```

AST · строки 188–191

```
190 Возвращает MaximumCapacity == 0 || CurveInfoByID.Num() < MaximumCapacity
```

<a id="sym-1022761"></a>

## SCurveEditorView::NumCurves

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 196 · function

```
int32 SCurveEditorView::NumCurves() const
```

Возвращает результат CurveInfoByID.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает CurveInfoByID.Num()
```

<a id="sym-1022762"></a>

## SCurveEditorView::GetInputBounds

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 204 · prototype

```
UE_API void SCurveEditorView::GetInputBounds(double & OutInputMin,double & OutInputMax) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021453)

Комментарий исходника

```
Retrieve this view's input bounds, accounting for any offsets or padding from the outer container
```

<a id="sym-1022763"></a>

## SCurveEditorView::GetOutputMin

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 209 · function

```
double SCurveEditorView::GetOutputMin() const
```

AST · строки 209–212

```
211 Возвращает OutputMin
```

<a id="sym-1022764"></a>

## SCurveEditorView::GetOutputMax

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 217 · function

```
double SCurveEditorView::GetOutputMax() const
```

AST · строки 217–220

```
219 Возвращает OutputMax
```

<a id="sym-1022765"></a>

## SCurveEditorView::SetOutputBounds

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 225 · prototype

```
UE_API void SCurveEditorView::SetOutputBounds(double InOutputMin,double InOutputMax,FCurveEditorViewAxisID AxisID=FCurveEditorViewAxisID ())
```

[Разбор связанной реализации](symbols-1022.md#sym-1021472)

Комментарий исходника

```
Set this view's output bounds
```

<a id="sym-1022766"></a>

## SCurveEditorView::SetInputBounds

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 230 · prototype

```
UE_API void SCurveEditorView::SetInputBounds(double InInputMin,double InInputMax,FCurveEditorViewAxisID AxisID=FCurveEditorViewAxisID ())
```

[Разбор связанной реализации](symbols-1022.md#sym-1021473)

Комментарий исходника

```
Set this view's input bounds
```

<a id="sym-1022767"></a>

## SCurveEditorView::Zoom

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 237 · prototype

```
UE_API void SCurveEditorView::Zoom(const FVector2D & Amount)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021474)

Комментарий исходника

```
Zoom this view in or out around its center point

@param Amount       The amount to zoom by horizontally and vertically as a factor of the current size
```

<a id="sym-1022768"></a>

## SCurveEditorView::ZoomAround

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 246 · prototype

```
UE_API void SCurveEditorView::ZoomAround(const FVector2D & Amount,double InputOrigin,double OutputOrigin)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021475)

Комментарий исходника

```
Zoom this view in or out around the specified point

@param Amount       The amount to zoom by horizontally and vertically as a factor of the current size
@param TimeOrigin   The time origin to zoom around
@param ValueOrigin  The value origin to zoom around
```

<a id="sym-1022769"></a>

## SCurveEditorView::CheckCacheAndInvalidateIfNeeded

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 249 · prototype

```
UE_API void SCurveEditorView::CheckCacheAndInvalidateIfNeeded()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021479)

Комментарий исходника

```
This should be called every tick by an owning widget, to see if the cache is valid, which will then recreate it and invalidate widget
```

<a id="sym-1022770"></a>

## SCurveEditorView::UpdateViewToTransformCurves

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 252 · function

```
void SCurveEditorView::UpdateViewToTransformCurves()
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1022771"></a>

## SCurveEditorView::UpdateViewToTransformCurves

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 255 · function

```
void SCurveEditorView::UpdateViewToTransformCurves(double InputMin,double InputMax)
```

Границы Ctags · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1022772"></a>

## SCurveEditorView::FrameVertical

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 258 · prototype

```
UE_API void SCurveEditorView::FrameVertical(double InOutputMin,double InOutputMax,FCurveEditorViewAxisID AxisID=FCurveEditorViewAxisID ())
```

[Разбор связанной реализации](symbols-1022.md#sym-1021468)

Комментарий исходника

```
Frame the view vertially by the input and output bounds, peformaing any custom clipping as needed
```

<a id="sym-1022773"></a>

## SCurveEditorView::FrameHorizontal

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 261 · prototype

```
UE_API void SCurveEditorView::FrameHorizontal(double InInputMin,double InInputMax,FCurveEditorViewAxisID AxisID=FCurveEditorViewAxisID ())
```

[Разбор связанной реализации](symbols-1022.md#sym-1021469)

Комментарий исходника

```
Frame the view horizontall by the input and output bounds, peformaing any custom clipping as needed
```

<a id="sym-1022774"></a>

## SCurveEditorView::GetCurveEditor

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 264 · prototype

```
UE_API TSharedPtr<FCurveEditor> SCurveEditorView::GetCurveEditor() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021470)

Комментарий исходника

```
Returns the cure editor associated with this view, or nullptr if the view is not specific to a curve editor
```

<a id="sym-1022775"></a>

## SCurveEditorView::OnCurveHasChangedExternally

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 267 · prototype

```
UE::CurveEditor::FOnCurveHasChangedExternally & SCurveEditorView::OnCurveHasChangedExternally()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021471)

Комментарий исходника

```
Invoked when we detect that a curve needs to be redrawn, i.e. when FCurveModel::HasChangedAndResetTest returns true.
```

<a id="sym-1022776"></a>

## SCurveEditorView::GetPointsWithinWidgetRange

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 278 · function

```
bool SCurveEditorView::GetPointsWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 278–279

```
279 Возвращает false
```

<a id="sym-1022777"></a>

## SCurveEditorView::GetCurveWithinWidgetRange

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 288 · function

```
bool SCurveEditorView::GetCurveWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–289

```
289 Возвращает false
```

<a id="sym-1022778"></a>

## SCurveEditorView::GetPointsThenCurveWithinWidgetRange

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 300 · function

```
bool SCurveEditorView::GetPointsThenCurveWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

AST · строки 300–303

```
302 Возвращает GetPointsWithinWidgetRange(WidgetRectangle, OutPoints) || GetCurveWithinWidgetRange(WidgetRectangle, OutPoints)
```

<a id="sym-1022779"></a>

## SCurveEditorView::GetHoveredCurve

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 308 · function

```
TOptional<FCurveModelID> SCurveEditorView::GetHoveredCurve() const
```

AST · строки 308–308

```
308 Возвращает TOptional<FCurveModelID>()
```

<a id="sym-1022780"></a>

## SCurveEditorView::BindCommands

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 313 · function

```
void SCurveEditorView::BindCommands()
```

AST · строки 313–314

```
314 Пустое тело функции.
```

<a id="sym-1022781"></a>

## SCurveEditorView::OnCurveListChanged

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 320 · function

```
void SCurveEditorView::OnCurveListChanged()
```

AST · строки 320–321

```
321 Пустое тело функции.
```

<a id="sym-1022782"></a>

## SCurveEditorView::IsTimeSnapEnabled

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 326 · function

```
bool SCurveEditorView::IsTimeSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–329

```
328 Возвращает true
```

<a id="sym-1022783"></a>

## SCurveEditorView::IsValueSnapEnabled

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 334 · function

```
bool SCurveEditorView::IsValueSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 334–337

```
336 Возвращает true
```

<a id="sym-1022784"></a>

## SCurveEditorView::GetGridLinesX

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 339 · function

```
void SCurveEditorView::GetGridLinesX(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels=nullptr) const
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-1022785"></a>

## SCurveEditorView::GetGridLinesY

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 340 · function

```
void SCurveEditorView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels=nullptr) const
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1022786"></a>

## SCurveEditorView::RefreshRetainer

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 343 · prototype

```
UE_API void SCurveEditorView::RefreshRetainer()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021478)

Комментарий исходника

```
Request a new render from the retainer widget
```

<a id="sym-1022787"></a>

## SCurveEditorView::UpdateCustomAxes

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 346 · prototype

```
UE_API void SCurveEditorView::UpdateCustomAxes()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021463)

Комментарий исходника

```
Update the custom axes if necessary
```

<a id="sym-1022788"></a>

## SCurveEditorView::InitCurveEditorReference

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 351 · prototype

```
UE_API void SCurveEditorView::InitCurveEditorReference(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021466)

Комментарий исходника

```
Inits this view with the curve editor and sets up required callbacks.
```

<a id="sym-1022789"></a>

## SCurveEditorView::GetCurveDrawParams

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 355 · prototype

```
UE_API void SCurveEditorView::GetCurveDrawParams(TArray<FCurveDrawParams> & OutDrawParams)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021476)

Комментарий исходника

```
Gets info about the curves being drawn. Converts actual curves into an abstract series of lines/points/handles/etc.
```

<a id="sym-1022790"></a>

## SCurveEditorView::GetCurveDrawParam

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 359 · prototype

```
UE_API void SCurveEditorView::GetCurveDrawParam(TSharedPtr<FCurveEditor> & CurveEditor,const FCurveModelID & ModelID,FCurveModel * CurveModel,FCurveDrawParams & OutDrawParam) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021477)

Комментарий исходника

```
Gets curve draw params  get the cache by calling a single curve
```

<a id="sym-1022791"></a>

## SCurveEditorView::UpdateCurveViewTransformsFromModels

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 362 · prototype

```
UE_API void SCurveEditorView::UpdateCurveViewTransformsFromModels()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021452)

Комментарий исходника

```
Update all the curve view transforms from curve models
```

<a id="sym-1022792"></a>

## SCurveEditorView::ComputeDesiredSize

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 365 · prototype

```
UE_API FVector2D SCurveEditorView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021450)

Комментарий исходника

```
~SWidget interface
```

<a id="sym-1022793"></a>

## SCurveEditorView::Tick

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 366 · prototype

```
UE_API void SCurveEditorView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021451)

<a id="sym-1022794"></a>

## SCurveEditorView::AddCurve

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 374 · prototype

```
UE_API void SCurveEditorView::AddCurve(FCurveModelID CurveID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021461)

Комментарий исходника

```
Add a curve to this view
```

<a id="sym-1022795"></a>

## SCurveEditorView::RemoveCurve

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 377 · prototype

```
UE_API void SCurveEditorView::RemoveCurve(FCurveModelID CurveID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021462)

Комментарий исходника

```
Add a curve from this view
```

<a id="sym-1022796"></a>

## SCurveEditorView::GetHorizontalAxisInfo

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 451 · function

```
FAxisInfo & SCurveEditorView::GetHorizontalAxisInfo(FCurveEditorViewAxisID ID)
```

Границы Ctags · строки 451–455

```
453 Вызывает check(ID)
454 Возвращает CustomHorizontalAxes[ID]
```

<a id="sym-1022797"></a>

## SCurveEditorView::GetVerticalAxisInfo

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 456 · function

```
FAxisInfo & SCurveEditorView::GetVerticalAxisInfo(FCurveEditorViewAxisID ID)
```

Границы Ctags · строки 456–460

```
458 Вызывает check(ID)
459 Возвращает CustomVerticalAxes[ID]
```

<a id="sym-1022798"></a>

## SCurveEditorView::SetRetainerWidget

Source/Editor/CurveEditor/Public/SCurveEditorView.h, строка 511 · function

```
void SCurveEditorView::SetRetainerWidget(TSharedPtr<SRetainerWidget> & InWidget)
```

Выполняет присваивание RetainerWidget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–514

```
513 Записывает в RetainerWidget значение InWidget
```

<a id="sym-1022799"></a>

## SCurveKeyDetailPanel::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/SCurveKeyDetailPanel.h, строка 23 · function

```
SCurveKeyDetailPanel::SLATE_BEGIN_ARGS(SCurveKeyDetailPanel)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1022800"></a>

## SCurveKeyDetailPanel::SLATE_END_ARGS

Source/Editor/CurveEditor/Public/SCurveKeyDetailPanel.h, строка 26 · prototype

```
SCurveKeyDetailPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1022801"></a>

## SCurveKeyDetailPanel::GetPropertyRowGenerator

Source/Editor/CurveEditor/Public/SCurveKeyDetailPanel.h, строка 29 · function

```
TSharedPtr<IPropertyRowGenerator> SCurveKeyDetailPanel::GetPropertyRowGenerator() const
```

AST · строки 29–29

```
29 Возвращает PropertyRowGenerator
```

<a id="sym-1022802"></a>

## SCurveKeyDetailPanel::PropertyRowsRefreshed

Source/Editor/CurveEditor/Public/SCurveKeyDetailPanel.h, строка 32 · prototype

```
UE_API void SCurveKeyDetailPanel::PropertyRowsRefreshed()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021537)

<a id="sym-1022803"></a>

## SCurveKeyDetailPanel::ConstructChildLayout

Source/Editor/CurveEditor/Public/SCurveKeyDetailPanel.h, строка 33 · prototype

```
UE_API void SCurveKeyDetailPanel::ConstructChildLayout(TSharedPtr<SWidget> TimeWidget,TSharedPtr<SWidget> ValueWidget)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021538)

<a id="sym-1022804"></a>

## SCurveViewerPanel::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/SCurveViewerPanel.h, строка 31 · function

```
SCurveViewerPanel::SLATE_BEGIN_ARGS(SCurveViewerPanel)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1022805"></a>

## SCurveViewerPanel::SLATE_ATTRIBUTE

Source/Editor/CurveEditor/Public/SCurveViewerPanel.h, строка 33 · prototype

```
SCurveViewerPanel::SLATE_ATTRIBUTE(float,CurveThickness)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1022806"></a>

## SCurveViewerPanel::GetCachedDrawParams

Source/Editor/CurveEditor/Public/SCurveViewerPanel.h, строка 45 · function

```
const TArray<FCurveDrawParams> & SCurveViewerPanel::GetCachedDrawParams() const
```

Границы Ctags · строки 45–48

```
47 Возвращает CachedDrawParams
```

<a id="sym-1022807"></a>

## SCurveViewerPanel::OnPaint

Source/Editor/CurveEditor/Public/SCurveViewerPanel.h, строка 52 · prototype

```
UE_API int32 SCurveViewerPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021541)

<a id="sym-1022808"></a>

## SCurveViewerPanel::Tick

Source/Editor/CurveEditor/Public/SCurveViewerPanel.h, строка 53 · prototype

```
UE_API void SCurveViewerPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021540)

<a id="sym-1022809"></a>

## SCurveViewerPanel::DrawCurves

Source/Editor/CurveEditor/Public/SCurveViewerPanel.h, строка 60 · prototype

```
UE_API void SCurveViewerPanel::DrawCurves(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021542)

Комментарий исходника

```
Draw curve data
```

<a id="sym-1022810"></a>

## SGridLineSpacingList::DECLARE_DELEGATE_OneParam

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 26 · prototype

```
SGridLineSpacingList::DECLARE_DELEGATE_OneParam(FOnValueChanged,TOptional<float>)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,TOptional<float>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1022811"></a>

## SGridLineSpacingList::FNamedValue::FNamedValue

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 37 · function

```
SGridLineSpacingList::FNamedValue::FNamedValue(TOptional<float> InValue,FText InName,FText InDescription)
```

AST · строки 37–42

```
39 Записывает в Value значение InValue
40 Записывает в Name значение InName
41 Записывает в Description значение InDescription
```

<a id="sym-1022812"></a>

## SGridLineSpacingList::FNamedValue::GetValue

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 44 · function

```
TOptional<float> SGridLineSpacingList::FNamedValue::GetValue() const
```

AST · строки 44–47

```
46 Возвращает Value
```

<a id="sym-1022813"></a>

## SGridLineSpacingList::FNamedValue::GetName

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 49 · function

```
FText SGridLineSpacingList::FNamedValue::GetName() const
```

AST · строки 49–52

```
51 Возвращает Name
```

<a id="sym-1022814"></a>

## SGridLineSpacingList::FNamedValue::GetDescription

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 54 · function

```
FText SGridLineSpacingList::FNamedValue::GetDescription() const
```

AST · строки 54–57

```
56 Возвращает Description
```

<a id="sym-1022815"></a>

## SGridLineSpacingList::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 66 · function

```
SGridLineSpacingList::SLATE_BEGIN_ARGS(SGridLineSpacingList)
```

AST · строки 66–70

```
67 Инициализирует — : _DropDownValues() , _MinDesiredValueWidth( 40) , _bShowNamedValue(true)
70 Пустое тело функции.
```

<a id="sym-1022816"></a>

## SGridLineSpacingList::SLATE_ARGUMENT

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 73 · function

```
SGridLineSpacingList::SLATE_ARGUMENT(TArray<FNamedValue>,DropDownValues)
```

Границы Ctags · строки 73–126

```
89 Записывает в DropDownValues значение InArgs._DropDownValues
90 Записывает в Value значение InArgs._Value
91 Записывает в OnValueChanged значение InArgs._OnValueChanged
93 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
96 Если (InArgs._HeaderText.IsSet())
98   Вызывает MenuBuilder.BeginSection("Header", InArgs._HeaderText.Get())
101 Перебор — for (const FNamedValue& NamedValue : DropDownValues)
103   Вызывает AddMenuEntry(MenuBuilder, NamedValue)
107 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) .Padding(FMargin(8, 0, 0, 0)) [ SNew(SEditableTextBox) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text(this, &SGridLineSpacingList::GetValueText) .OnTextCommitted(this, &SGridLineSpacingList::ValueTextCommitted) .MinDesiredWidth(InArgs._MinDesiredValueWidth) ], NSLOCTEXT("SNumericList", "CustomNumberDisplayLabel", "Custom") )
122 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1022817"></a>

## SGridLineSpacingList::AddMenuEntry

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 129 · function

```
void SGridLineSpacingList::AddMenuEntry(FMenuBuilder & MenuBuilder,const FNamedValue & Info)
```

AST · строки 129–143

```
131 Вызывает MenuBuilder.AddMenuEntry( Info.GetName(), Info.GetDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SGridLineSpacingList::SetValue, Info.GetValue()), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SGridLineSpacingList::IsSameValue, Info.GetValue()) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1022818"></a>

## SGridLineSpacingList::IsSameValue

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 145 · function

```
bool SGridLineSpacingList::IsSameValue(TOptional<float> InValue) const
```

AST · строки 145–148

```
147 Возвращает Value.Get() == InValue
```

<a id="sym-1022819"></a>

## SGridLineSpacingList::GetValueText

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 151 · function

```
FText SGridLineSpacingList::GetValueText() const
```

AST · строки 151–165

```
153 Если (bShowNamedValue.Get())
155   Перебор — for ( FNamedValue DropDownValue : DropDownValues )
157     Если (Value.Get() == DropDownValue.GetValue())
159       Возвращает DropDownValue.GetName()
164 Возвращает FText::FromString(LexToSanitizedString(Value.Get() ? Value.Get().GetValue() : 0.0f))
```

<a id="sym-1022820"></a>

## SGridLineSpacingList::ValueTextCommitted

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 167 · function

```
void SGridLineSpacingList::ValueTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 167–175

```
169 Если (InNewText.IsNumeric())
171   Объявляет — TOptional<float> NewValue = 0.0f;
172   Вызывает TTypeFromString<float>::FromString(NewValue.GetValue(), *InNewText.ToString())
173   Вызывает OnValueChanged.ExecuteIfBound(NewValue)
```

<a id="sym-1022821"></a>

## SGridLineSpacingList::SetValue

Source/Editor/CurveEditor/Public/SGridLineSpacingList.h, строка 177 · function

```
void SGridLineSpacingList::SetValue(TOptional<float> InValue)
```

AST · строки 177–181

```
179 Вызывает FSlateApplication::Get().ClearKeyboardFocus( EFocusCause::Cleared )
180 Вызывает OnValueChanged.ExecuteIfBound(InValue)
```

<a id="sym-1022822"></a>

## UE::CurveEditor::FScopedSelectionChangeEventSuppression::FScopedSelectionChangeEventSuppression

Source/Editor/CurveEditor/Public/Selection/ScopedSelectionChangeEventSuppression.h, строка 40 · prototype

```
UE_API UE::CurveEditor::FScopedSelectionChangeEventSuppression::FScopedSelectionChangeEventSuppression(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021543)

<a id="sym-1022823"></a>

## UE::CurveEditor::FScopedSelectionChangeEventSuppression::~FScopedSelectionChangeEventSuppression

Source/Editor/CurveEditor/Public/Selection/ScopedSelectionChangeEventSuppression.h, строка 41 · prototype

```
UE_API UE::CurveEditor::FScopedSelectionChangeEventSuppression::~FScopedSelectionChangeEventSuppression()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021544)

<a id="sym-1022824"></a>

## ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 47 · prototype

```
ENUM_CLASS_FLAGS(ECurveEditorTreeFilterState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1022825"></a>

## FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 54 · prototype

```
UE_API FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard(FCurveEditorTree * InTree)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021565)

<a id="sym-1022826"></a>

## FScopedCurveEditorTreeEventGuard::~FScopedCurveEditorTreeEventGuard

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 55 · prototype

```
UE_API FScopedCurveEditorTreeEventGuard::~FScopedCurveEditorTreeEventGuard()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021568)

<a id="sym-1022827"></a>

## FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 57 · prototype

```
UE_API FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard(FScopedCurveEditorTreeEventGuard && RHS)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021566)

<a id="sym-1022828"></a>

## FScopedCurveEditorTreeEventGuard::operator =

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 58 · prototype

```
UE_API FScopedCurveEditorTreeEventGuard & FScopedCurveEditorTreeEventGuard::operator =(FScopedCurveEditorTreeEventGuard && RHS)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021567)

<a id="sym-1022829"></a>

## FCurveEditorTreeDelegate::Broadcast

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 82 · prototype

```
void FCurveEditorTreeDelegate::Broadcast()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021564)

Комментарий исходника

```
Broadcast this delegate provided it is not re-entrant
```

<a id="sym-1022830"></a>

## FCurveEditorTreeItem::GetID

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 134 · function

```
FCurveEditorTreeItemID FCurveEditorTreeItem::GetID() const
```

AST · строки 134–137

```
136 Возвращает ThisID
```

<a id="sym-1022831"></a>

## FCurveEditorTreeItem::GetParentID

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 140 · function

```
FCurveEditorTreeItemID FCurveEditorTreeItem::GetParentID() const
```

AST · строки 140–143

```
142 Возвращает ParentID
```

<a id="sym-1022832"></a>

## FCurveEditorTreeItem::GetChildren

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 150 · function

```
TArrayView<const FCurveEditorTreeItemID> FCurveEditorTreeItem::GetChildren() const
```

AST · строки 150–153

```
152 Возвращает Children.ChildIDs
```

<a id="sym-1022833"></a>

## FCurveEditorTreeItem::GetUniquePathName

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 158 · function

```
const TOptional<FString> & FCurveEditorTreeItem::GetUniquePathName() const
```

Границы Ctags · строки 158–158

```
158 Возвращает UniquePathName
```

<a id="sym-1022834"></a>

## FCurveEditorTreeItem::SetUniquePathName

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 163 · function

```
void FCurveEditorTreeItem::SetUniquePathName(const TOptional<FString> & InName)
```

Выполняет присваивание UniquePathName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в UniquePathName значение InName
```

<a id="sym-1022835"></a>

## FCurveEditorTreeItem::GetItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 169 · function

```
TSharedPtr<ICurveEditorTreeItem> FCurveEditorTreeItem::GetItem() const
```

AST · строки 169–172

```
171 Возвращает StrongItemImpl.IsValid() ? StrongItemImpl : WeakItemImpl.Pin()
```

<a id="sym-1022836"></a>

## FCurveEditorTreeItem::SetWeakItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 177 · function

```
void FCurveEditorTreeItem::SetWeakItem(TWeakPtr<ICurveEditorTreeItem> InItem)
```

AST · строки 177–181

```
179 Записывает в WeakItemImpl значение InItem
180 Записывает в StrongItemImpl значение nullptr
```

<a id="sym-1022837"></a>

## FCurveEditorTreeItem::SetStrongItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 186 · function

```
void FCurveEditorTreeItem::SetStrongItem(TSharedPtr<ICurveEditorTreeItem> InItem)
```

AST · строки 186–190

```
188 Записывает в WeakItemImpl значение nullptr
189 Записывает в StrongItemImpl значение InItem
```

<a id="sym-1022838"></a>

## FCurveEditorTreeItem::GetCurves

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 195 · function

```
TArrayView<const FCurveModelID> FCurveEditorTreeItem::GetCurves() const
```

AST · строки 195–198

```
197 Возвращает Curves
```

<a id="sym-1022839"></a>

## FCurveEditorTreeItem::GetOrCreateCurves

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 203 · prototype

```
UE_API TArrayView<const FCurveModelID> FCurveEditorTreeItem::GetOrCreateCurves(FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021561)

Комментарий исходника

```
Retrieve all the curves for this tree item, creating them through ICurveEditorTreeItem::CreateCurveModels if there are none
```

<a id="sym-1022840"></a>

## FCurveEditorTreeItem::DestroyCurves

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 208 · prototype

```
UE_API void FCurveEditorTreeItem::DestroyCurves(FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021562)

Комментарий исходника

```
Destroy any previously constructed curve models that this tree item owns
```

<a id="sym-1022841"></a>

## FCurveEditorTreeItem::DestroyUnpinnedCurves

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 213 · prototype

```
UE_API void FCurveEditorTreeItem::DestroyUnpinnedCurves(FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021563)

Комментарий исходника

```
Destroy any previously constructed unpinned curve models that this tree item owns
```

<a id="sym-1022842"></a>

## FCurveEditorFilterStates::Reset

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 244 · function

```
void FCurveEditorFilterStates::Reset()
```

AST · строки 244–249

```
246 Вызывает FilterStates.Reset()
247 Записывает в NumMatched значение 0
248 Записывает в NumMatchedImplicitly значение 0
```

<a id="sym-1022843"></a>

## FCurveEditorFilterStates::GetNumMatched

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 251 · function

```
int32 FCurveEditorFilterStates::GetNumMatched() const
```

AST · строки 251–254

```
253 Возвращает NumMatched
```

<a id="sym-1022844"></a>

## FCurveEditorFilterStates::GetNumMatchedImplicitly

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 256 · function

```
int32 FCurveEditorFilterStates::GetNumMatchedImplicitly() const
```

AST · строки 256–259

```
258 Возвращает NumMatchedImplicitly
```

<a id="sym-1022845"></a>

## FCurveEditorFilterStates::Get

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 265 · function

```
ECurveEditorTreeFilterState FCurveEditorFilterStates::Get(FCurveEditorTreeItemID ItemID) const
```

AST · строки 265–275

```
267 Если (!bIsActive)
270   Возвращает ECurveEditorTreeFilterState::Match
273 Объявляет — const ECurveEditorTreeFilterState* State = FilterStates.Find(ItemID);
274 Возвращает State ? *State : ECurveEditorTreeFilterState::NoMatch
```

<a id="sym-1022846"></a>

## FCurveEditorFilterStates::ForEachItemState

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 278 · function

```
void FCurveEditorFilterStates::ForEachItemState(CallableT Callable) const
```

Передаёт управление Algo::ForEach с аргументами FilterStates, Callable. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Algo::ForEach(FilterStates, Callable)
```

<a id="sym-1022847"></a>

## FCurveEditorFilterStates::SetFilterState

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 286 · function

```
void FCurveEditorFilterStates::SetFilterState(FCurveEditorTreeItemID ItemID,ECurveEditorTreeFilterState NewState)
```

AST · строки 286–318

```
288 Объявляет — const ECurveEditorTreeFilterState* Existing = FilterStates.Find(ItemID);
289 Если (Existing)
291   Если ((*Existing & ECurveEditorTreeFilterState::Match) != ECurveEditorTreeFilterState::NoMatch)
293     Операция — --NumMatched
295   Иначе
295     Если ((*Existing & ECurveEditorTreeFilterState::MatchBitMask) != ECurveEditorTreeFilterState::NoMatch)
297       Операция — --NumMatchedImplicitly
301 Если ((NewState & ECurveEditorTreeFilterState::MatchBitMask) == ECurveEditorTreeFilterState::NoMatch)
303   Вызывает FilterStates.Remove(ItemID)
305 Иначе
307   Вызывает FilterStates.Add(ItemID, NewState)
309   Если ((NewState & ECurveEditorTreeFilterState::Match) != ECurveEditorTreeFilterState::NoMatch)
311     Операция — ++NumMatched
313   Иначе
315     Операция — ++NumMatchedImplicitly
```

<a id="sym-1022848"></a>

## FCurveEditorFilterStates::IsActive

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 323 · function

```
bool FCurveEditorFilterStates::IsActive() const
```

AST · строки 323–326

```
325 Возвращает bIsActive
```

<a id="sym-1022849"></a>

## FCurveEditorFilterStates::Activate

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 331 · function

```
void FCurveEditorFilterStates::Activate()
```

Выполняет присваивание bIsActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в bIsActive значение true
```

<a id="sym-1022850"></a>

## FCurveEditorFilterStates::Deactivate

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 339 · function

```
void FCurveEditorFilterStates::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в bIsActive значение false
```

<a id="sym-1022851"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 359 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCurveEditorToggleExpansionState,bool)
```

Явное объявление · строки 359–359

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurveEditorToggleExpansionState,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1022852"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 360 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnCurveEditorExpandAllNodes)
```

Явное объявление · строки 360–360

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurveEditorExpandAllNodes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022853"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 361 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnCurveEditorCollapseAllNodes)
```

Явное объявление · строки 361–361

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurveEditorCollapseAllNodes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1022854"></a>

## FCurveEditorTree::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 372 · prototype

```
FCurveEditorTree::DECLARE_DELEGATE_RetVal_TwoParams(bool,FTreeItemSortPredicate,const ICurveEditorTreeItem *,const ICurveEditorTreeItem *)
```

Явное объявление · строки 372–372

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTreeItemSortPredicate,const ICurveEditorTreeItem *,const ICurveEditorTreeItem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1022855"></a>

## FCurveEditorTree::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 374 · prototype

```
FCurveEditorTree::DECLARE_DELEGATE_RetVal_TwoParams(bool,FCurveTreeItemSortPredicate,const FCurveEditorTreeItem &,const FCurveEditorTreeItem &)
```

Явное объявление · строки 374–374

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCurveTreeItemSortPredicate,const FCurveEditorTreeItem &,const FCurveEditorTreeItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1022856"></a>

## FCurveEditorTree::FCurveEditorTree

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 379 · prototype

```
UE_API FCurveEditorTree::FCurveEditorTree()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021569)

<a id="sym-1022857"></a>

## FCurveEditorTree::GetItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 384 · prototype

```
UE_API FCurveEditorTreeItem & FCurveEditorTree::GetItem(FCurveEditorTreeItemID ItemID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021570)

Комментарий исходника

```
Retrieve an item from its ID, assuming it is definitely valid
```

<a id="sym-1022858"></a>

## FCurveEditorTree::GetItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 389 · prototype

```
UE_API const FCurveEditorTreeItem & FCurveEditorTree::GetItem(FCurveEditorTreeItemID ItemID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021571)

Комментарий исходника

```
Retrieve an item from its ID, assuming it is definitely valid
```

<a id="sym-1022859"></a>

## FCurveEditorTree::FindItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 394 · prototype

```
UE_API FCurveEditorTreeItem * FCurveEditorTree::FindItem(FCurveEditorTreeItemID ItemID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021572)

Комментарий исходника

```
Retrieve an item from its ID or nullptr if the ID is not valid
```

<a id="sym-1022860"></a>

## FCurveEditorTree::FindItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 399 · prototype

```
UE_API const FCurveEditorTreeItem * FCurveEditorTree::FindItem(FCurveEditorTreeItemID ItemID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021573)

Комментарий исходника

```
Retrieve an item from its ID or nullptr if the ID is not valid
```

<a id="sym-1022861"></a>

## FCurveEditorTree::GetRootItems

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 404 · prototype

```
UE_API const TArray<FCurveEditorTreeItemID> & FCurveEditorTree::GetRootItems() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021574)

Комментарий исходника

```
Retrieve this curve editor's root items irrespective of filter state
```

<a id="sym-1022862"></a>

## FCurveEditorTree::GetAllItems

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 409 · prototype

```
UE_API const TMap<FCurveEditorTreeItemID,FCurveEditorTreeItem> & FCurveEditorTree::GetAllItems() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021575)

Комментарий исходника

```
Retrieve all the items stored in this tree irrespective of filter state
```

<a id="sym-1022863"></a>

## FCurveEditorTree::AddItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 416 · prototype

```
UE_API FCurveEditorTreeItem * FCurveEditorTree::AddItem(FCurveEditorTreeItemID ParentID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021576)

Комментарий исходника

```
Add a new empty item to the tree

@param ParentID The ID of the desired parent for the new item, or FCurveEditorTreeItemID::Invalid for root nodes
```

<a id="sym-1022864"></a>

## FCurveEditorTree::RemoveItem

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 424 · prototype

```
UE_API void FCurveEditorTree::RemoveItem(FCurveEditorTreeItemID ItemID,FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021577)

Комментарий исходника

```
Remove an item and all its children from this tree, destroying any curves it may have created.

@param ItemID The ID of the item to remove
@param CurveEditor (required) Pointer to the curve editor that owns this tree to remove curves from
```

<a id="sym-1022865"></a>

## FCurveEditorTree::RunFilters

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 429 · prototype

```
UE_API void FCurveEditorTree::RunFilters()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021584)

Комментарий исходника

```
Run all the filters on this tree, updating filter state for all tree items
```

<a id="sym-1022866"></a>

## FCurveEditorTree::AddFilter

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 436 · prototype

```
UE_API void FCurveEditorTree::AddFilter(TWeakPtr<FCurveEditorTreeFilter> NewFilter)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021585)

Комментарий исходника

```
Add a new filter to this tree. Does not run the filter (and thus update any tree views) until RunFilters is called.

@param NewFilter The new filter to add to this tree
```

<a id="sym-1022867"></a>

## FCurveEditorTree::RemoveFilter

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 443 · prototype

```
UE_API void FCurveEditorTree::RemoveFilter(TWeakPtr<FCurveEditorTreeFilter> FilterToRemove)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021586)

Комментарий исходника

```
Remove an existing filter from this tree. Does not re-run the filters (and thus update any tree views) until RunFilters is called.

@param FilterToRemove The filter to remove from this tree
```

<a id="sym-1022868"></a>

## FCurveEditorTree::GetFilters

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 448 · prototype

```
UE_API TArrayView<const TWeakPtr<FCurveEditorTreeFilter>> FCurveEditorTree::GetFilters() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021588)

Комментарий исходника

```
Direct access to all current filters (potentially including expired ones)
```

<a id="sym-1022869"></a>

## FCurveEditorTree::ClearFilters

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 453 · prototype

```
UE_API void FCurveEditorTree::ClearFilters()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021589)

Комментарий исходника

```
Clear all filters from the tree
```

<a id="sym-1022870"></a>

## FCurveEditorTree::FindFilterByType

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 461 · prototype

```
UE_API const FCurveEditorTreeFilter * FCurveEditorTree::FindFilterByType(ECurveEditorTreeFilterType Type) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021587)

Комментарий исходника

```
Attempt to locate a filter by its type

@param Type The type of the filter to find
@return A pointer to the filter, or nullptr if one could not be found
```

<a id="sym-1022871"></a>

## FCurveEditorTree::SetSortPredicate

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 467 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void FCurveEditorTree::SetSortPredicate(FTreeItemSortPredicate InSortPredicate)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021592)

<a id="sym-1022872"></a>

## FCurveEditorTree::SetSortPredicate

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 471 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FCurveEditorTree::SetSortPredicate(FCurveTreeItemSortPredicate InSortPredicate)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021594)

Комментарий исходника

```
Sets a predicate which will be used to sort tree items after they're been marked as needing sort.
```

<a id="sym-1022873"></a>

## FCurveEditorTree::SortTreeItems

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 476 · prototype

```
UE_API void FCurveEditorTree::SortTreeItems()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021595)

Комментарий исходника

```
Sorts all tree items which have been marked for sorting if the sort predicate has been set.
```

<a id="sym-1022874"></a>

## FCurveEditorTree::SetDirectSelection

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 482 · prototype

```
UE_API void FCurveEditorTree::SetDirectSelection(TArray<FCurveEditorTreeItemID> && TreeItems,FCurveEditor * InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021598)

Комментарий исходника

```
Inform this tree that the specified tree item IDs have been directly selected on the UI.
@note: This populates both implicit and explicit selection state for the supplied items and any children/parents
```

<a id="sym-1022875"></a>

## FCurveEditorTree::RemoveFromSelection

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 487 · prototype

```
UE_API void FCurveEditorTree::RemoveFromSelection(TArrayView<const FCurveEditorTreeItemID> TreeItems,FCurveEditor * InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021599)

Комментарий исходника

```
Removes tree items from the current selection.
```

<a id="sym-1022876"></a>

## FCurveEditorTree::GetSelection

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 492 · prototype

```
UE_API const TMap<FCurveEditorTreeItemID,ECurveEditorTreeSelectionState> & FCurveEditorTree::GetSelection() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021603)

Комментарий исходника

```
Access the selection state for this tree. Items that are neither implicitly or explicitly selected are not present in the map.
```

<a id="sym-1022877"></a>

## FCurveEditorTree::GetSelectionState

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 497 · prototype

```
UE_API ECurveEditorTreeSelectionState FCurveEditorTree::GetSelectionState(FCurveEditorTreeItemID InTreeItemID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021604)

Комментарий исходника

```
Check a specific tree item's selection state
```

<a id="sym-1022878"></a>

## FCurveEditorTree::GetFilterStates

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 502 · prototype

```
UE_API const FCurveEditorFilterStates & FCurveEditorTree::GetFilterStates() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021590)

Комментарий исходника

```
Access the filter state for this tree. Items that are neither implicitly or explicitly filtered-in are not present in the map.
```

<a id="sym-1022879"></a>

## FCurveEditorTree::GetFilterState

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 507 · prototype

```
UE_API ECurveEditorTreeFilterState FCurveEditorTree::GetFilterState(FCurveEditorTreeItemID InTreeItemID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021591)

Комментарий исходника

```
Check a specific tree item's filter state
```

<a id="sym-1022880"></a>

## FCurveEditorTree::ScopedEventGuard

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 513 · function

```
FScopedCurveEditorTreeEventGuard FCurveEditorTree::ScopedEventGuard()
```

Возвращает результат FScopedCurveEditorTreeEventGuard с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает FScopedCurveEditorTreeEventGuard(this)
```

<a id="sym-1022881"></a>

## FCurveEditorTree::Compact

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 521 · prototype

```
UE_API void FCurveEditorTree::Compact()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021579)

Комментарий исходника

```
Compact the memory used by this tree (does not modify any meaningful state)
```

<a id="sym-1022882"></a>

## FCurveEditorTree::ToggleExpansionState

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 526 · prototype

```
UE_API void FCurveEditorTree::ToggleExpansionState(bool bRecursive)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021580)

Комментарий исходника

```
Toggle the expansion state of the selected nodes or all nodes if none selected
```

<a id="sym-1022883"></a>

## FCurveEditorTree::ExpandAllNodes

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 529 · prototype

```
UE_API void FCurveEditorTree::ExpandAllNodes()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021581)

Комментарий исходника

```
Expand all nodes in the tree
```

<a id="sym-1022884"></a>

## FCurveEditorTree::CollapseAllNodes

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 532 · prototype

```
UE_API void FCurveEditorTree::CollapseAllNodes()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021582)

Комментарий исходника

```
Collapse all nodes in the tree
```

<a id="sym-1022885"></a>

## FCurveEditorTree::GetToggleExpansionState

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 534 · function

```
FOnCurveEditorToggleExpansionState & FCurveEditorTree::GetToggleExpansionState()
```

Границы Ctags · строки 534–537

```
536 Возвращает ToggleExpansionStateDelegate
```

<a id="sym-1022886"></a>

## FCurveEditorTree::GetOnExpandAllNodes

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 539 · function

```
FOnCurveEditorExpandAllNodes & FCurveEditorTree::GetOnExpandAllNodes()
```

Границы Ctags · строки 539–542

```
541 Возвращает ExpandAllNodesDelegate
```

<a id="sym-1022887"></a>

## FCurveEditorTree::GetOnCollapseAllNodes

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 544 · function

```
FOnCurveEditorCollapseAllNodes & FCurveEditorTree::GetOnCollapseAllNodes()
```

Границы Ctags · строки 544–547

```
546 Возвращает CollapseAllNodesDelegate
```

<a id="sym-1022888"></a>

## FCurveEditorTree::GetCachedExpandedItems

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 552 · prototype

```
UE_API TArray<FCurveEditorTreeItemID> FCurveEditorTree::GetCachedExpandedItems() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021601)

Комментарий исходника

```
Get cached expanded items
```

<a id="sym-1022889"></a>

## FCurveEditorTree::SetItemExpansion

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 557 · prototype

```
UE_API void FCurveEditorTree::SetItemExpansion(FCurveEditorTreeItemID InTreeItemID,bool bInExpansion)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021602)

Комментарий исходника

```
Set Item expansion state
```

<a id="sym-1022890"></a>

## FCurveEditorTree::IsDoingDirectSelection

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 562 · function

```
bool FCurveEditorTree::IsDoingDirectSelection() const
```

AST · строки 562–565

```
564 Возвращает bIsDoingDirectSelection
```

<a id="sym-1022891"></a>

## FCurveEditorTree::RecreateModelsFromExistingSelection

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 570 · prototype

```
UE_API void FCurveEditorTree::RecreateModelsFromExistingSelection(FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021600)

Комментарий исходника

```
Recreate the curve models from the existing selection, this may be needed in case of a setting change.
```

<a id="sym-1022892"></a>

## FCurveEditorTree::RemoveChildrenRecursive

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 575 · prototype

```
UE_API void FCurveEditorTree::RemoveChildrenRecursive(TArray<FCurveEditorTreeItemID> && Children,FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021578)

Комментарий исходника

```
Recursively removes children without removing them from the parent (assuming the parent is also being removed)
```

<a id="sym-1022893"></a>

## FCurveEditorTree::PerformFilterPass

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 585 · prototype

```
UE_API ECurveEditorTreeFilterState FCurveEditorTree::PerformFilterPass(TArrayView<const FCurveEditorTreeFilter * const> FilterPtrs,TArrayView<const FCurveEditorTreeItemID> ItemsToFilter,ECurveEditorTreeFilterState InheritedState)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021583)

Комментарий исходника

```
Run the specified filters over the specified items and their recursive children, storing the results in this instance's FilterStates struct.

@param FilterPtrs     Array of non-null pointers to filters to use. Items are considered matched if they match any filter in this array.
@param ItemsToFilter  Array item IDs to filter
@param InheritedState The filter state for each item to receive if it does not directly match a filter (either ECurveEditorTreeFilterState::NoMatch or ECurveEditorTreeFilterState::InheritedChild)
@return Raised state flags which should be applied to parents of the filtered items.
```

<a id="sym-1022894"></a>

## FCurveEditorTree::SortTreeItems

Source/Editor/CurveEditor/Public/Tree/CurveEditorTree.h, строка 590 · prototype

```
UE_API void FCurveEditorTree::SortTreeItems(FSortedCurveEditorTreeItems & TreeItemIDsToSort)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021596)

Комментарий исходника

```
Recursively sorts the tree item ids using the sort predicate.
```

<a id="sym-1022895"></a>

## FCurveEditorTreeFilter::FCurveEditorTreeFilter

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 44 · function

```
FCurveEditorTreeFilter::FCurveEditorTreeFilter(ECurveEditorTreeFilterType InFilterType,int32 InFilterPass)
```

AST · строки 44–48

```
45 Инициализирует — : FilterType(InFilterType) , FilterPass(InFilterPass) , bExpandToMatchedItems(true)
48 Пустое тело функции.
```

<a id="sym-1022896"></a>

## FCurveEditorTreeFilter::~FCurveEditorTreeFilter

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 50 · prototype

```
FCurveEditorTreeFilter::~FCurveEditorTreeFilter()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022897"></a>

## FCurveEditorTreeFilter::GetType

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 55 · function

```
ECurveEditorTreeFilterType FCurveEditorTreeFilter::GetType() const
```

AST · строки 55–58

```
57 Возвращает FilterType
```

<a id="sym-1022898"></a>

## FCurveEditorTreeFilter::GetFilterPass

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 63 · function

```
int32 FCurveEditorTreeFilter::GetFilterPass() const
```

AST · строки 63–66

```
65 Возвращает FilterPass
```

<a id="sym-1022899"></a>

## FCurveEditorTreeFilter::ShouldExpandOnMatch

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 71 · function

```
bool FCurveEditorTreeFilter::ShouldExpandOnMatch() const
```

AST · строки 71–74

```
73 Возвращает bExpandToMatchedItems
```

<a id="sym-1022900"></a>

## FCurveEditorTreeFilter::RegisterFilterType

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 84 · prototype

```
UE_API ECurveEditorTreeFilterType FCurveEditorTreeFilter::RegisterFilterType()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021607)

Комментарий исходника

```
Register a new filter type that is passed to ICurveEditorTreeItem::Filter

@param InTreeItem The tree item to test
@return true if the item matches the filter, false otherwise
```

<a id="sym-1022901"></a>

## FCurveEditorTreeTextFilterToken::Match

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 104 · function

```
bool FCurveEditorTreeTextFilterToken::Match(const TCHAR * InString) const
```

AST · строки 104–107

```
106 Возвращает FCString::Stristr(InString, *Token) != nullptr
```

<a id="sym-1022902"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::FMatchResult

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 120 · function

```
FCurveEditorTreeTextFilterTerm::FMatchResult::FMatchResult()
```

AST · строки 120–122

```
121 Инициализирует — : bMatched(false)
122 Пустое тело функции.
```

<a id="sym-1022903"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::FMatchResult

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 125 · function

```
FCurveEditorTreeTextFilterTerm::FMatchResult::FMatchResult(TArrayView<const FCurveEditorTreeTextFilterToken> InRemainingTokens)
```

AST · строки 125–128

```
126 Инициализирует — : RemainingTokens(InRemainingTokens) , bMatched(true)
128 Пустое тело функции.
```

<a id="sym-1022904"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::Match

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 131 · prototype

```
FMatchResult FCurveEditorTreeTextFilterTerm::FMatchResult::Match(FStringView InString) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021605)

Комментарий исходника

```
Match another string against the remaining tokens for this result
```

<a id="sym-1022905"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::IsAnyMatch

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 134 · function

```
bool FCurveEditorTreeTextFilterTerm::FMatchResult::IsAnyMatch() const
```

AST · строки 134–137

```
136 Возвращает bMatched
```

<a id="sym-1022906"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::IsPartialMatch

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 139 · function

```
bool FCurveEditorTreeTextFilterTerm::FMatchResult::IsPartialMatch() const
```

AST · строки 139–142

```
141 Возвращает bMatched && RemainingTokens.Num() > 0
```

<a id="sym-1022907"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::IsTotalMatch

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 144 · function

```
bool FCurveEditorTreeTextFilterTerm::FMatchResult::IsTotalMatch() const
```

AST · строки 144–147

```
146 Возвращает bMatched && RemainingTokens.Num() == 0
```

<a id="sym-1022908"></a>

## FCurveEditorTreeTextFilterTerm::Match

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 158 · prototype

```
FMatchResult FCurveEditorTreeTextFilterTerm::Match(FStringView InString) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021606)

Комментарий исходника

```
Match a string against these tokens
```

<a id="sym-1022909"></a>

## FCurveEditorTreeTextFilter::FCurveEditorTreeTextFilter

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 175 · function

```
FCurveEditorTreeTextFilter::FCurveEditorTreeTextFilter()
```

AST · строки 175–177

```
176 Инициализирует — : FCurveEditorTreeFilter(ECurveEditorTreeFilterType::Text, DefaultPass)
177 Пустое тело функции.
```

<a id="sym-1022910"></a>

## FCurveEditorTreeTextFilter::AssignFromText

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 184 · prototype

```
UE_API void FCurveEditorTreeTextFilter::AssignFromText(const FString & FilterString)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021608)

Комментарий исходника

```
Assign a new filter string to this filter, resetting any previous filter terms

@param FilterString   The new filter string that should be parsed into this filter
```

<a id="sym-1022911"></a>

## FCurveEditorTreeTextFilter::IsEmpty

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 189 · function

```
bool FCurveEditorTreeTextFilter::IsEmpty() const
```

AST · строки 189–192

```
191 Возвращает ChildToParentFilterTerms.Num() == 0
```

<a id="sym-1022912"></a>

## FCurveEditorTreeTextFilter::GetTerms

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeFilter.h, строка 198 · function

```
TArrayView<const FCurveEditorTreeTextFilterTerm> FCurveEditorTreeTextFilter::GetTerms() const
```

AST · строки 198–201

```
200 Возвращает ChildToParentFilterTerms
```

<a id="sym-1022913"></a>

## TListTypeTraits::NullableType::NullableType

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 16 · function

```
TListTypeTraits::NullableType::NullableType(TYPE_OF_NULLPTR)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1022914"></a>

## TListTypeTraits::NullableType::NullableType

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 17 · function

```
TListTypeTraits::NullableType::NullableType(FCurveEditorTreeItemID Other)
```

AST · строки 17–17

```
17 Инициализирует — : FCurveEditorTreeItemID(Other)
17 Пустое тело функции.
```

<a id="sym-1022915"></a>

## TListTypeTraits::AddReferencedObjects

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 25 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<FCurveEditorTreeItemID> &,TSet<FCurveEditorTreeItemID> &,TMap<const U *,FCurveEditorTreeItemID> &)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1022916"></a>

## TListTypeTraits::IsPtrValid

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 27 · function

```
bool TListTypeTraits::IsPtrValid(NullableType InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает InPtr.IsValid()
```

<a id="sym-1022917"></a>

## TListTypeTraits::ResetPtr

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 32 · function

```
void TListTypeTraits::ResetPtr(NullableType & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в InPtr значение nullptr
```

<a id="sym-1022918"></a>

## TListTypeTraits::MakeNullPtr

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 37 · function

```
NullableType TListTypeTraits::MakeNullPtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–40

```
39 Возвращает nullptr
```

<a id="sym-1022919"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 42 · function

```
FCurveEditorTreeItemID TListTypeTraits::NullableItemTypeConvertToItemType(NullableType InPtr)
```

AST · строки 42–45

```
44 Возвращает InPtr
```

<a id="sym-1022920"></a>

## TListTypeTraits::DebugDump

Source/Editor/CurveEditor/Public/Tree/CurveEditorTreeTraits.h, строка 47 · function

```
FString TListTypeTraits::DebugDump(FCurveEditorTreeItemID InPtr)
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("%d"), InPtr.GetValue())
```

<a id="sym-1022921"></a>

## ICurveEditorTreeItem::~ICurveEditorTreeItem

Source/Editor/CurveEditor/Public/Tree/ICurveEditorTreeItem.h, строка 29 · prototype

```
ICurveEditorTreeItem::~ICurveEditorTreeItem()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1022922"></a>

## ICurveEditorTreeItem::GenerateCurveEditorTreeWidget

Source/Editor/CurveEditor/Public/Tree/ICurveEditorTreeItem.h, строка 40 · prototype

```
TSharedPtr<SWidget> ICurveEditorTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022923"></a>

## ICurveEditorTreeItem::CreateCurveModels

Source/Editor/CurveEditor/Public/Tree/ICurveEditorTreeItem.h, строка 47 · prototype

```
void ICurveEditorTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1022924"></a>

## ICurveEditorTreeItem::PassesFilter

Source/Editor/CurveEditor/Public/Tree/ICurveEditorTreeItem.h, строка 55 · function

```
bool ICurveEditorTreeItem::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1022925"></a>

## ICurveEditorTreeItem::FColumnNames::FColumnNames

Source/Editor/CurveEditor/Public/Tree/ICurveEditorTreeItem.h, строка 67 · prototype

```
ICurveEditorTreeItem::FColumnNames::FColumnNames()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021609)

<a id="sym-1022926"></a>

## SCurveEditorTree::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 36 · function

```
SCurveEditorTree::SLATE_BEGIN_ARGS(SCurveEditorTree)
```

AST · строки 36–38

```
37 Инициализирует — : _SelectColumnWidth(24.f)
38 Пустое тело функции.
```

<a id="sym-1022927"></a>

## SCurveEditorTree::SLATE_ARGUMENT

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 39 · prototype

```
SCurveEditorTree::SLATE_ARGUMENT(float,SelectColumnWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1022928"></a>

## SCurveEditorTree::GetSourceItems

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 47 · function

```
const TArray<FCurveEditorTreeItemID> & SCurveEditorTree::GetSourceItems() const
```

Границы Ctags · строки 47–47

```
47 Возвращает RootItems
```

<a id="sym-1022929"></a>

## SCurveEditorTree::GenerateRow

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 49 · prototype

```
UE_API TSharedRef<ITableRow> SCurveEditorTree::GenerateRow(FCurveEditorTreeItemID ItemID,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021622)

<a id="sym-1022930"></a>

## SCurveEditorTree::GetTreeItemChildren

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 51 · prototype

```
UE_API void SCurveEditorTree::GetTreeItemChildren(FCurveEditorTreeItemID Parent,TArray<FCurveEditorTreeItemID> & OutChildren)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021623)

<a id="sym-1022931"></a>

## SCurveEditorTree::OnKeyDown

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 55 · prototype

```
UE_API FReply SCurveEditorTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021621)

<a id="sym-1022932"></a>

## SCurveEditorTree::OnTreeSelectionChanged

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 60 · prototype

```
UE_API void SCurveEditorTree::OnTreeSelectionChanged(FCurveEditorTreeItemID,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021624)

<a id="sym-1022933"></a>

## SCurveEditorTree::SetItemExpansionRecursive

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 62 · prototype

```
UE_API void SCurveEditorTree::SetItemExpansionRecursive(FCurveEditorTreeItemID Model,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021626)

<a id="sym-1022934"></a>

## SCurveEditorTree::OnExpansionChanged

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 64 · prototype

```
UE_API void SCurveEditorTree::OnExpansionChanged(FCurveEditorTreeItemID Model,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021625)

<a id="sym-1022935"></a>

## SCurveEditorTree::RefreshTree

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 66 · prototype

```
UE_API void SCurveEditorTree::RefreshTree()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021615)

<a id="sym-1022936"></a>

## SCurveEditorTree::RefreshTreeWidgetSelection

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 68 · prototype

```
UE_API void SCurveEditorTree::RefreshTreeWidgetSelection()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021617)

<a id="sym-1022937"></a>

## SCurveEditorTree::ToggleExpansionState

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 70 · prototype

```
UE_API void SCurveEditorTree::ToggleExpansionState(bool bRecursive)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021618)

<a id="sym-1022938"></a>

## SCurveEditorTree::ExpandAllNodes

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 72 · prototype

```
UE_API void SCurveEditorTree::ExpandAllNodes()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021619)

<a id="sym-1022939"></a>

## SCurveEditorTree::CollapseAllNodes

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 74 · prototype

```
UE_API void SCurveEditorTree::CollapseAllNodes()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021620)

<a id="sym-1022940"></a>

## SCurveEditorTree::FindVisibleSelectionProxy

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTree.h, строка 76 · prototype

```
UE_API FCurveEditorTreeItemID SCurveEditorTree::FindVisibleSelectionProxy(const FCurveEditorTreeItemID InItemID) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021627)

<a id="sym-1022941"></a>

## SCurveEditorTreeFilterStatusBar::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 19 · function

```
SCurveEditorTreeFilterStatusBar::SLATE_BEGIN_ARGS(SCurveEditorTreeFilterStatusBar)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1022942"></a>

## SCurveEditorTreeFilterStatusBar::SLATE_END_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 20 · prototype

```
SCurveEditorTreeFilterStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1022943"></a>

## SCurveEditorTreeFilterStatusBar::Tick

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 25 · prototype

```
UE_API void SCurveEditorTreeFilterStatusBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021633)

<a id="sym-1022944"></a>

## SCurveEditorTreeFilterStatusBar::ShowStatusBar

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 27 · prototype

```
UE_API void SCurveEditorTreeFilterStatusBar::ShowStatusBar()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021634)

<a id="sym-1022945"></a>

## SCurveEditorTreeFilterStatusBar::HideStatusBar

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 28 · prototype

```
UE_API void SCurveEditorTreeFilterStatusBar::HideStatusBar()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021635)

<a id="sym-1022946"></a>

## SCurveEditorTreeFilterStatusBar::FadeOutStatusBar

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 29 · prototype

```
UE_API void SCurveEditorTreeFilterStatusBar::FadeOutStatusBar()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021636)

<a id="sym-1022947"></a>

## SCurveEditorTreeFilterStatusBar::GetVisibilityFromFilter

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 34 · prototype

```
UE_API EVisibility SCurveEditorTreeFilterStatusBar::GetVisibilityFromFilter() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021630)

Комментарий исходника

```
Request the visibility of the clear hyperlink widget based on whether there's a filter active or not
```

<a id="sym-1022948"></a>

## SCurveEditorTreeFilterStatusBar::UpdateText

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 37 · prototype

```
UE_API void SCurveEditorTreeFilterStatusBar::UpdateText()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021631)

Комментарий исходника

```
Update the filter text to represent the current filter states in the tree
```

<a id="sym-1022949"></a>

## SCurveEditorTreeFilterStatusBar::ClearFilters

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeFilterStatusBar.h, строка 40 · prototype

```
UE_API void SCurveEditorTreeFilterStatusBar::ClearFilters()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021629)

Комментарий исходника

```
Clear all the filters in the tree - called as a result of the user clicking on the 'clear' hyperlink
```

<a id="sym-1022950"></a>

## SCurveEditorTreePin::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 23 · function

```
SCurveEditorTreePin::SLATE_BEGIN_ARGS(SCurveEditorTreePin)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1022951"></a>

## SCurveEditorTreePin::SLATE_END_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 24 · prototype

```
SCurveEditorTreePin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1022952"></a>

## SCurveEditorTreePin::TogglePinned

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 30 · prototype

```
UE_API FReply SCurveEditorTreePin::TogglePinned()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021638)

<a id="sym-1022953"></a>

## SCurveEditorTreePin::GetPinBrush

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 31 · prototype

```
UE_API const FSlateBrush * SCurveEditorTreePin::GetPinBrush() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021645)

<a id="sym-1022954"></a>

## SCurveEditorTreePin::IsPinnedRecursive

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 33 · prototype

```
UE_API bool SCurveEditorTreePin::IsPinnedRecursive(FCurveEditorTreeItemID InTreeItem,FCurveEditor * CurveEditor) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021641)

<a id="sym-1022955"></a>

## SCurveEditorTreePin::PinRecursive

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 35 · prototype

```
UE_API void SCurveEditorTreePin::PinRecursive(FCurveEditorTreeItemID InTreeItem,FCurveEditor * CurveEditor) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021639)

<a id="sym-1022956"></a>

## SCurveEditorTreePin::UnpinRecursive

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 37 · prototype

```
UE_API void SCurveEditorTreePin::UnpinRecursive(FCurveEditorTreeItemID InTreeItem,FCurveEditor * CurveEditor,TArray<FCurveEditorTreeItemID> & OutUnpinnedItems) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021640)

<a id="sym-1022957"></a>

## SCurveEditorTreePin::GetPinVisibility

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreePin.h, строка 39 · prototype

```
UE_API EVisibility SCurveEditorTreePin::GetPinVisibility() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021644)

<a id="sym-1022958"></a>

## SCurveEditorTreeSelect::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeSelect.h, строка 22 · function

```
SCurveEditorTreeSelect::SLATE_BEGIN_ARGS(SCurveEditorTreeSelect)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1022959"></a>

## SCurveEditorTreeSelect::SLATE_END_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeSelect.h, строка 23 · prototype

```
SCurveEditorTreeSelect::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1022960"></a>

## SCurveEditorTreeSelect::SelectAll

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeSelect.h, строка 29 · prototype

```
UE_API FReply SCurveEditorTreeSelect::SelectAll()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021647)

<a id="sym-1022961"></a>

## SCurveEditorTreeSelect::GetSelectBrush

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeSelect.h, строка 31 · prototype

```
UE_API const FSlateBrush * SCurveEditorTreeSelect::GetSelectBrush() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021649)

<a id="sym-1022962"></a>

## SCurveEditorTreeSelect::GetSelectVisibility

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeSelect.h, строка 33 · prototype

```
UE_API EVisibility SCurveEditorTreeSelect::GetSelectVisibility() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021648)

<a id="sym-1022963"></a>

## SCurveEditorTreeTextFilter::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 23 · function

```
SCurveEditorTreeTextFilter::SLATE_BEGIN_ARGS(SCurveEditorTreeTextFilter)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1022964"></a>

## SCurveEditorTreeTextFilter::SLATE_END_ARGS

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 24 · prototype

```
SCurveEditorTreeTextFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1022965"></a>

## SCurveEditorTreeTextFilter::OnFocusReceived

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 29 · prototype

```
UE_API FReply SCurveEditorTreeTextFilter::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021654)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1022966"></a>

## SCurveEditorTreeTextFilter::SupportsKeyboardFocus

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 30 · function

```
bool SCurveEditorTreeTextFilter::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1022967"></a>

## SCurveEditorTreeTextFilter::CreateSearchBox

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 34 · prototype

```
UE_API void SCurveEditorTreeTextFilter::CreateSearchBox()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021651)

<a id="sym-1022968"></a>

## SCurveEditorTreeTextFilter::OnTreeFilterListChanged

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 35 · prototype

```
UE_API void SCurveEditorTreeTextFilter::OnTreeFilterListChanged()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021652)

<a id="sym-1022969"></a>

## SCurveEditorTreeTextFilter::OnFilterTextChanged

Source/Editor/CurveEditor/Public/Tree/SCurveEditorTreeTextFilter.h, строка 36 · prototype

```
UE_API void SCurveEditorTreeTextFilter::OnFilterTextChanged(const FText & FilterText)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021653)

<a id="sym-1022970"></a>

## SCurveEditorViewAbsolute::Construct

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewAbsolute.h, строка 19 · prototype

```
UE_API void SCurveEditorViewAbsolute::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021655)

<a id="sym-1022971"></a>

## SCurveEditorViewNormalized::Construct

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 30 · prototype

```
UE_API void SCurveEditorViewNormalized::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021656)

<a id="sym-1022972"></a>

## SCurveEditorViewNormalized::IsValueSnapEnabled

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 33 · function

```
bool SCurveEditorViewNormalized::IsValueSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1022973"></a>

## SCurveEditorViewNormalized::UpdateViewToTransformCurves

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 35 · prototype

```
UE_API void SCurveEditorViewNormalized::UpdateViewToTransformCurves(double InputMin,double InputMax)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021664)

<a id="sym-1022974"></a>

## SCurveEditorViewNormalized::FrameVertical

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 37 · prototype

```
UE_API void SCurveEditorViewNormalized::FrameVertical(double InOutputMin,double InOutputMax,FCurveEditorViewAxisID AxisID=FCurveEditorViewAxisID ())
```

[Разбор связанной реализации](symbols-1022.md#sym-1021660)

<a id="sym-1022975"></a>

## SCurveEditorViewNormalized::OnCurveListChanged

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 39 · prototype

```
void SCurveEditorViewNormalized::OnCurveListChanged()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021661)

<a id="sym-1022976"></a>

## SCurveEditorViewNormalized::PostUndo

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 43 · prototype

```
void SCurveEditorViewNormalized::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021662)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-1022977"></a>

## SCurveEditorViewNormalized::PostRedo

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 44 · prototype

```
void SCurveEditorViewNormalized::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021663)

<a id="sym-1022978"></a>

## SCurveEditorViewNormalized::Tick

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 48 · prototype

```
UE_API void SCurveEditorViewNormalized::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021666)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1022979"></a>

## SCurveEditorViewNormalized::OnMouseButtonUp

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 49 · prototype

```
UE_API FReply SCurveEditorViewNormalized::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021667)

<a id="sym-1022980"></a>

## SCurveEditorViewNormalized::PaintView

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 52 · prototype

```
UE_API void SCurveEditorViewNormalized::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021659)

<a id="sym-1022981"></a>

## SCurveEditorViewNormalized::DrawBufferedCurves

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 54 · prototype

```
UE_API void SCurveEditorViewNormalized::DrawBufferedCurves(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021658)

<a id="sym-1022982"></a>

## SCurveEditorViewNormalized::InternalUpdateViewToTransformCurves

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 57 · prototype

```
UE_API void SCurveEditorViewNormalized::InternalUpdateViewToTransformCurves()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021668)

Комментарий исходника

```
Helper to call UpdateViewToTransformCurves from internal methods
```

<a id="sym-1022983"></a>

## SCurveEditorViewNormalized::ClampToTimeController

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 63 · prototype

```
UE_API void SCurveEditorViewNormalized::ClampToTimeController(double & OutMin,double & OutMax) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021669)

Комментарий исходника

```
Limits OutMin and OutMax to the time controller playback range, i.e. OutMin >= TimeController's min and OutMax <= TimeController's max.
This corresponds green, left and red, right horizontal lines on the frame ruler.
```

<a id="sym-1022984"></a>

## SCurveEditorViewNormalized::RecomputeViewToCurveTransform

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewNormalized.h, строка 67 · prototype

```
void SCurveEditorViewNormalized::RecomputeViewToCurveTransform(const TSharedRef<FCurveEditor> & CurveEditor,FCurveModelID CurveID,FCurveInfo & CurveInfo)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021665)

Комментарий исходника

```
Recomputes a single curve's ViewToCurveTransform from its current value range.
```

<a id="sym-1022985"></a>

## SCurveEditorViewStacked::Construct

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 29 · prototype

```
UE_API void SCurveEditorViewStacked::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021670)

<a id="sym-1022986"></a>

## SCurveEditorViewStacked::IsValueSnapEnabled

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 32 · function

```
bool SCurveEditorViewStacked::IsValueSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1022987"></a>

## SCurveEditorViewStacked::UpdateViewToTransformCurves

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 34 · prototype

```
UE_API void SCurveEditorViewStacked::UpdateViewToTransformCurves(double InputMin,double InputMax)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021678)

<a id="sym-1022988"></a>

## SCurveEditorViewStacked::Tick

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 38 · prototype

```
UE_API void SCurveEditorViewStacked::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021679)

<a id="sym-1022989"></a>

## SCurveEditorViewStacked::ComputeDesiredSize

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 39 · prototype

```
UE_API FVector2D SCurveEditorViewStacked::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021671)

<a id="sym-1022990"></a>

## SCurveEditorViewStacked::PaintView

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 41 · prototype

```
UE_API void SCurveEditorViewStacked::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021673)

<a id="sym-1022991"></a>

## SCurveEditorViewStacked::GetGridLinesY

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 42 · prototype

```
UE_API void SCurveEditorViewStacked::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels=nullptr) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021672)

<a id="sym-1022992"></a>

## SCurveEditorViewStacked::DrawViewGrids

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 44 · prototype

```
UE_API void SCurveEditorViewStacked::DrawViewGrids(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021674)

<a id="sym-1022993"></a>

## SCurveEditorViewStacked::DrawLabels

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 45 · prototype

```
UE_API void SCurveEditorViewStacked::DrawLabels(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021675)

<a id="sym-1022994"></a>

## SCurveEditorViewStacked::DrawBufferedCurves

Source/Editor/CurveEditor/Public/Views/SCurveEditorViewStacked.h, строка 46 · prototype

```
UE_API void SCurveEditorViewStacked::DrawBufferedCurves(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021677)

<a id="sym-1022995"></a>

## SInteractiveCurveEditorView::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 89 · function

```
SInteractiveCurveEditorView::SLATE_BEGIN_ARGS(SInteractiveCurveEditorView)
```

AST · строки 89–93

```
90 Инициализирует — : _BackgroundTint(FLinearColor::White) , _MaximumCapacity(0) , _AutoSize(true)
93 Пустое тело функции.
```

<a id="sym-1022996"></a>

## SInteractiveCurveEditorView::SLATE_ARGUMENT

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 95 · prototype

```
SInteractiveCurveEditorView::SLATE_ARGUMENT(FLinearColor,BackgroundTint)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1022997"></a>

## SInteractiveCurveEditorView::GetGridLinesX

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 107 · prototype

```
UE_API void SInteractiveCurveEditorView::GetGridLinesX(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels=nullptr) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021684)

<a id="sym-1022998"></a>

## SInteractiveCurveEditorView::GetGridLinesY

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 108 · prototype

```
UE_API void SInteractiveCurveEditorView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels=nullptr) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021685)

<a id="sym-1022999"></a>

## SInteractiveCurveEditorView::BuildContextMenu

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 110 · prototype

```
UE_API void SInteractiveCurveEditorView::BuildContextMenu(FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurveID)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021724)

<a id="sym-1023000"></a>

## SInteractiveCurveEditorView::GetPointsWithinWidgetRange

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 115 · prototype

```
UE_API bool SInteractiveCurveEditorView::GetPointsWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021700)

Комментарий исходника

```
~SCurveEditorView Interface
```

