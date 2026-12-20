# Записи 1112001–1113000

[По модулям](README.md) · [Предыдущий том](symbols-1112.md) · [Следующий том](symbols-1114.md)

<a id="sym-1112001"></a>

## FWidgetBlueprintEditor::InvalidatePreview

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 117 · prototype

```
UE_API void FWidgetBlueprintEditor::InvalidatePreview(bool bViewOnly=false)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111070)

Комментарий исходника

```
Causes the preview to be destroyed and a new one to be created next tick
```

<a id="sym-1112002"></a>

## FWidgetBlueprintEditor::RefreshPreview

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 120 · prototype

```
UE_API void FWidgetBlueprintEditor::RefreshPreview()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111123)

Комментарий исходника

```
Immediately rebuilds the preview widget.
```

<a id="sym-1112003"></a>

## FWidgetBlueprintEditor::GetReferenceFromTemplate

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 123 · prototype

```
UE_API FWidgetReference FWidgetBlueprintEditor::GetReferenceFromTemplate(UWidget * TemplateWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111114)

Комментарий исходника

```
Creates a widget reference using the template.
```

<a id="sym-1112004"></a>

## FWidgetBlueprintEditor::GetReferenceFromPreview

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 126 · prototype

```
UE_API FWidgetReference FWidgetBlueprintEditor::GetReferenceFromPreview(UWidget * PreviewWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111115)

Комментарий исходника

```
Creates a widget reference using the preview.  Which is used to lookup the stable template pointer.
```

<a id="sym-1112005"></a>

## FWidgetBlueprintEditor::GetSequencer

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 129 · prototype

```
UE_API TSharedPtr<ISequencer> & FWidgetBlueprintEditor::GetSequencer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111116)

Комментарий исходника

```
@return The currently active sequencer used to create widget animations
```

<a id="sym-1112006"></a>

## FWidgetBlueprintEditor::GetTabSequencer

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 132 · prototype

```
UE_API TSharedPtr<ISequencer> & FWidgetBlueprintEditor::GetTabSequencer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111118)

Комментарий исходника

```
@return The sequencer used to create widget animations
```

<a id="sym-1112007"></a>

## FWidgetBlueprintEditor::GetDrawerSequencer

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 135 · prototype

```
UE_API TSharedPtr<ISequencer> & FWidgetBlueprintEditor::GetDrawerSequencer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111119)

Комментарий исходника

```
@return The sequencer used to create widget animations in drawer
```

<a id="sym-1112008"></a>

## FWidgetBlueprintEditor::DockInLayoutClicked

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 138 · prototype

```
UE_API void FWidgetBlueprintEditor::DockInLayoutClicked()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111120)

Комментарий исходника

```
Callback to dock anim tab into layout
```

<a id="sym-1112009"></a>

## FWidgetBlueprintEditor::ChangeViewedAnimation

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 141 · prototype

```
UE_API void FWidgetBlueprintEditor::ChangeViewedAnimation(UWidgetAnimation & InAnimationToView)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111121)

Комментарий исходника

```
Changes the currently viewed animation in Sequencer to the new one
```

<a id="sym-1112010"></a>

## FWidgetBlueprintEditor::GetCurrentAnimation

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 144 · function

```
UWidgetAnimation * FWidgetBlueprintEditor::GetCurrentAnimation()
```

Возвращает результат CurrentAnimation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает CurrentAnimation.Get()
```

<a id="sym-1112011"></a>

## FWidgetBlueprintEditor::RefreshCurrentAnimation

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 147 · prototype

```
UE_API const UWidgetAnimation * FWidgetBlueprintEditor::RefreshCurrentAnimation()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111079)

Комментарий исходника

```
Updates the current animation if it is invalid
```

<a id="sym-1112012"></a>

## FWidgetBlueprintEditor::SelectWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 150 · prototype

```
UE_API void FWidgetBlueprintEditor::SelectWidgets(const TSet<FWidgetReference> & Widgets,bool bAppendOrToggle)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111062)

Комментарий исходника

```
Sets the currently selected set of widgets
```

<a id="sym-1112013"></a>

## FWidgetBlueprintEditor::SelectObjects

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 153 · prototype

```
UE_API void FWidgetBlueprintEditor::SelectObjects(const TSet<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111063)

Комментарий исходника

```
Sets the currently selected set of objects
```

<a id="sym-1112014"></a>

## FWidgetBlueprintEditor::IsBindingSelected

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 156 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsBindingSelected(const FMovieSceneBinding & InBinding)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111064)

Комментарий исходника

```
Called to determine whether a binding is selected in the tree view
```

<a id="sym-1112015"></a>

## FWidgetBlueprintEditor::SetSelectedNamedSlot

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 159 · prototype

```
UE_API void FWidgetBlueprintEditor::SetSelectedNamedSlot(TOptional<FNamedSlotSelection> SelectedNamedSlot)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111065)

Комментарий исходника

```
Sets the selected named slot
```

<a id="sym-1112016"></a>

## FWidgetBlueprintEditor::CleanSelection

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 162 · prototype

```
UE_API void FWidgetBlueprintEditor::CleanSelection()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111066)

Комментарий исходника

```
Removes removed widgets from the selection set.
```

<a id="sym-1112017"></a>

## FWidgetBlueprintEditor::GetSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 165 · prototype

```
UE_API const TSet<FWidgetReference> & FWidgetBlueprintEditor::GetSelectedWidgets() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111067)

Комментарий исходника

```
@return The selected set of widgets
```

<a id="sym-1112018"></a>

## FWidgetBlueprintEditor::GetSelectedNamedSlot

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 168 · prototype

```
UE_API TOptional<FNamedSlotSelection> FWidgetBlueprintEditor::GetSelectedNamedSlot() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111069)

Комментарий исходника

```
@return The selected named slot
```

<a id="sym-1112019"></a>

## FWidgetBlueprintEditor::GetSelectedObjects

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 171 · prototype

```
UE_API const TSet<TWeakObjectPtr<UObject>> & FWidgetBlueprintEditor::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111068)

Комментарий исходника

```
@return The selected set of Objects
```

<a id="sym-1112020"></a>

## FWidgetBlueprintEditor::GetSelectedTemplate

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 174 · function

```
const TWeakObjectPtr<UClass> FWidgetBlueprintEditor::GetSelectedTemplate() const
```

AST · строки 174–174

```
174 Возвращает SelectedTemplate
```

<a id="sym-1112021"></a>

## FWidgetBlueprintEditor::GetSelectedUserWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 177 · function

```
const FAssetData FWidgetBlueprintEditor::GetSelectedUserWidget() const
```

AST · строки 177–177

```
177 Возвращает SelectedUserWidget
```

<a id="sym-1112022"></a>

## FWidgetBlueprintEditor::SetSelectedTemplate

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 180 · function

```
void FWidgetBlueprintEditor::SetSelectedTemplate(TWeakObjectPtr<UClass> TemplateClass)
```

Выполняет присваивание SelectedTemplate из TemplateClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в SelectedTemplate значение TemplateClass
```

<a id="sym-1112023"></a>

## FWidgetBlueprintEditor::SetSelectedUserWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 183 · function

```
void FWidgetBlueprintEditor::SetSelectedUserWidget(FAssetData InSelectedUserWidget)
```

Выполняет присваивание SelectedUserWidget из InSelectedUserWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в SelectedUserWidget значение InSelectedUserWidget
```

<a id="sym-1112024"></a>

## FWidgetBlueprintEditor::GetWidgetToolbarBuilder

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 185 · function

```
TSharedPtr<class FWidgetBlueprintEditorToolbar> FWidgetBlueprintEditor::GetWidgetToolbarBuilder()
```

AST · строки 185–185

```
185 Возвращает WidgetToolbar
```

<a id="sym-1112025"></a>

## FWidgetBlueprintEditor::MigrateFromChain

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 188 · prototype

```
UE_API void FWidgetBlueprintEditor::MigrateFromChain(const FPropertyChangedEvent * PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged,bool bIsModify)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111092)

Комментарий исходника

```
Migrate a property change from the preview GUI to the template GUI.
```

<a id="sym-1112026"></a>

## FWidgetBlueprintEditor::DECLARE_EVENT

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 191 · function

```
FWidgetBlueprintEditor::DECLARE_EVENT(FWidgetBlueprintEditor,FOnWidgetBlueprintTransaction)
```

Границы Ctags · строки 191–192

```
192 Возвращает OnWidgetBlueprintTransaction
```

<a id="sym-1112027"></a>

## FWidgetBlueprintEditor::CreateSequencerTabWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 195 · prototype

```
UE_API TSharedRef<SWidget> FWidgetBlueprintEditor::CreateSequencerTabWidget()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111095)

Комментарий исходника

```
Creates a sequencer widget
```

<a id="sym-1112028"></a>

## FWidgetBlueprintEditor::CreateSequencerDrawerWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 198 · prototype

```
UE_API TSharedRef<SWidget> FWidgetBlueprintEditor::CreateSequencerDrawerWidget()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111096)

Комментарий исходника

```
Creates a sequencer widget, for anim drawer
```

<a id="sym-1112029"></a>

## FWidgetBlueprintEditor::OnGetWidgetAnimSequencer

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 201 · prototype

```
UE_API TSharedRef<SWidget> FWidgetBlueprintEditor::OnGetWidgetAnimSequencer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111097)

Комментарий исходника

```
Gets sequencer widget, for anim drawer
```

<a id="sym-1112030"></a>

## FWidgetBlueprintEditor::AddExternalEditorWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 204 · prototype

```
UE_API void FWidgetBlueprintEditor::AddExternalEditorWidget(FName ID,TSharedRef<SWidget> InExternalWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111098)

Комментарий исходника

```
Adds external widget whose lifetime should be managed by this editor
```

<a id="sym-1112031"></a>

## FWidgetBlueprintEditor::RemoveExternalEditorWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 207 · prototype

```
UE_API int32 FWidgetBlueprintEditor::RemoveExternalEditorWidget(FName ID)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111099)

Комментарий исходника

```
Removes external widget whose lifetime should be managed by this editor
```

<a id="sym-1112032"></a>

## FWidgetBlueprintEditor::GetExternalEditorWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 210 · prototype

```
UE_API TSharedPtr<SWidget> FWidgetBlueprintEditor::GetExternalEditorWidget(FName ID)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111100)

Комментарий исходника

```
Gets external widget whose lifetime should be managed by this editor, NullWidget if not found
```

<a id="sym-1112033"></a>

## FWidgetBlueprintEditor::ToggleAnimDrawer

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 213 · prototype

```
UE_API void FWidgetBlueprintEditor::ToggleAnimDrawer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111101)

Комментарий исходника

```
Toggles Anim Drawer, only used for keyboard shortcut
```

<a id="sym-1112034"></a>

## FWidgetBlueprintEditor::NotifyWidgetAnimListChanged

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 216 · prototype

```
UE_API void FWidgetBlueprintEditor::NotifyWidgetAnimListChanged()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111102)

Комментарий исходника

```
Callback for when widget animation list has been updated
```

<a id="sym-1112035"></a>

## FWidgetBlueprintEditor::OnWidgetAnimSequencerOpened

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 219 · prototype

```
UE_API void FWidgetBlueprintEditor::OnWidgetAnimSequencerOpened(FName StatusBarWithDrawerName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111103)

<a id="sym-1112036"></a>

## FWidgetBlueprintEditor::OnWidgetAnimSequencerDismissed

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 222 · prototype

```
UE_API void FWidgetBlueprintEditor::OnWidgetAnimSequencerDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111104)

<a id="sym-1112037"></a>

## FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerOpened

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 225 · prototype

```
UE_API void FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerOpened(FName StatusBarWithDrawerName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111105)

Комментарий исходника

```
Callback for anim drawer opening
```

<a id="sym-1112038"></a>

## FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerDismissed

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 228 · prototype

```
UE_API void FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111106)

Комментарий исходника

```
Callback for anim drawer closing
```

<a id="sym-1112039"></a>

## FWidgetBlueprintEditor::OnWidgetAnimTabSequencerClosed

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 231 · prototype

```
UE_API void FWidgetBlueprintEditor::OnWidgetAnimTabSequencerClosed(TSharedRef<SDockTab> ClosedTab)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111107)

Комментарий исходника

```
Callback for anim tab closing
```

<a id="sym-1112040"></a>

## FWidgetBlueprintEditor::OnWidgetAnimTabSequencerOpened

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 234 · prototype

```
UE_API void FWidgetBlueprintEditor::OnWidgetAnimTabSequencerOpened()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111108)

Комментарий исходника

```
Callback for anim tab opening
```

<a id="sym-1112041"></a>

## FWidgetBlueprintEditor::SetHoveredWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 240 · prototype

```
UE_API void FWidgetBlueprintEditor::SetHoveredWidget(FWidgetReference & InHoveredWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111133)

Комментарий исходника

```
The widget we're now hovering over in any particular context, allows multiple views to 
synchronize feedback on where that widget is in their representation.
```

<a id="sym-1112042"></a>

## FWidgetBlueprintEditor::ClearHoveredWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 242 · prototype

```
UE_API void FWidgetBlueprintEditor::ClearHoveredWidget()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111132)

<a id="sym-1112043"></a>

## FWidgetBlueprintEditor::GetHoveredWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 245 · prototype

```
UE_API const FWidgetReference & FWidgetBlueprintEditor::GetHoveredWidget() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111134)

Комментарий исходника

```
@return The widget that is currently being hovered over (either in the designer or hierarchy)
```

<a id="sym-1112044"></a>

## FWidgetBlueprintEditor::AddPostDesignerLayoutAction

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 247 · prototype

```
UE_API void FWidgetBlueprintEditor::AddPostDesignerLayoutAction(TFunction<void ()> Action)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111135)

<a id="sym-1112045"></a>

## FWidgetBlueprintEditor::OnEnteringDesigner

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 249 · prototype

```
UE_API void FWidgetBlueprintEditor::OnEnteringDesigner()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111136)

<a id="sym-1112046"></a>

## FWidgetBlueprintEditor::GetQueuedDesignerActions

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 251 · prototype

```
UE_API TArray<TFunction<void ()>> & FWidgetBlueprintEditor::GetQueuedDesignerActions()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111137)

<a id="sym-1112047"></a>

## FWidgetBlueprintEditor::GetCurrentDesignerFlags

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 254 · prototype

```
UE_API EWidgetDesignFlags FWidgetBlueprintEditor::GetCurrentDesignerFlags() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111138)

Комментарий исходника

```
Get the current designer flags that are in effect for the current user widget we're editing.
```

<a id="sym-1112048"></a>

## FWidgetBlueprintEditor::GetShowDashedOutlines

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 256 · prototype

```
UE_API bool FWidgetBlueprintEditor::GetShowDashedOutlines() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111139)

<a id="sym-1112049"></a>

## FWidgetBlueprintEditor::SetShowDashedOutlines

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 257 · prototype

```
UE_API void FWidgetBlueprintEditor::SetShowDashedOutlines(bool Value)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111140)

<a id="sym-1112050"></a>

## FWidgetBlueprintEditor::GetIsRespectingLocks

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 259 · prototype

```
UE_API bool FWidgetBlueprintEditor::GetIsRespectingLocks() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111141)

<a id="sym-1112051"></a>

## FWidgetBlueprintEditor::SetIsRespectingLocks

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 260 · prototype

```
UE_API void FWidgetBlueprintEditor::SetIsRespectingLocks(bool Value)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111142)

<a id="sym-1112052"></a>

## FWidgetBlueprintEditor::GetPaletteViewModel

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 262 · function

```
TSharedPtr<FPaletteViewModel> FWidgetBlueprintEditor::GetPaletteViewModel()
```

AST · строки 262–262

```
262 Возвращает PaletteViewModel
```

<a id="sym-1112053"></a>

## FWidgetBlueprintEditor::GetLibraryViewModel

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 263 · function

```
TSharedPtr<FLibraryViewModel> FWidgetBlueprintEditor::GetLibraryViewModel()
```

AST · строки 263–263

```
263 Возвращает LibraryViewModel
```

<a id="sym-1112054"></a>

## FWidgetBlueprintEditor::CreateEditorModeManager

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 265 · prototype

```
UE_API void FWidgetBlueprintEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111143)

<a id="sym-1112055"></a>

## FWidgetBlueprintEditor::GetPreviewMode

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 268 · function

```
TSharedPtr<UE::UMG::Editor::FPreviewMode> FWidgetBlueprintEditor::GetPreviewMode() const
```

AST · строки 268–268

```
268 Возвращает PreviewMode
```

<a id="sym-1112056"></a>

## FWidgetBlueprintEditor::InitalizeExtenders

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 308 · prototype

```
UE_API void FWidgetBlueprintEditor::InitalizeExtenders()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111034)

<a id="sym-1112057"></a>

## FWidgetBlueprintEditor::CreateMenuExtender

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 309 · prototype

```
UE_API TSharedPtr<FExtender> FWidgetBlueprintEditor::CreateMenuExtender()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111035)

<a id="sym-1112058"></a>

## FWidgetBlueprintEditor::FillFileMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 310 · prototype

```
UE_API void FWidgetBlueprintEditor::FillFileMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111036)

<a id="sym-1112059"></a>

## FWidgetBlueprintEditor::FillAssetMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 311 · prototype

```
UE_API void FWidgetBlueprintEditor::FillAssetMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111037)

<a id="sym-1112060"></a>

## FWidgetBlueprintEditor::BindToolkitCommands

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 312 · prototype

```
UE_API void FWidgetBlueprintEditor::BindToolkitCommands()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111041)

<a id="sym-1112061"></a>

## FWidgetBlueprintEditor::TakeSnapshot

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 314 · prototype

```
UE_API void FWidgetBlueprintEditor::TakeSnapshot()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111044)

<a id="sym-1112062"></a>

## FWidgetBlueprintEditor::CaptureThumbnail

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 315 · prototype

```
UE_API void FWidgetBlueprintEditor::CaptureThumbnail()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111045)

<a id="sym-1112063"></a>

## FWidgetBlueprintEditor::ClearThumbnail

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 316 · prototype

```
UE_API void FWidgetBlueprintEditor::ClearThumbnail()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111046)

<a id="sym-1112064"></a>

## FWidgetBlueprintEditor::IsImageUsedAsThumbnail

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 317 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsImageUsedAsThumbnail()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111047)

<a id="sym-1112065"></a>

## FWidgetBlueprintEditor::IsPreviewWidgetInitialized

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 318 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsPreviewWidgetInitialized()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111048)

<a id="sym-1112066"></a>

## FWidgetBlueprintEditor::CustomizeWidgetCompileOptions

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 320 · prototype

```
UE_API void FWidgetBlueprintEditor::CustomizeWidgetCompileOptions(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111038)

<a id="sym-1112067"></a>

## FWidgetBlueprintEditor::AddCreateCompileTabSubMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 322 · prototype

```
UE_API void FWidgetBlueprintEditor::AddCreateCompileTabSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111039)

<a id="sym-1112068"></a>

## FWidgetBlueprintEditor::AddDismissCompileTabSubMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 323 · prototype

```
UE_API void FWidgetBlueprintEditor::AddDismissCompileTabSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111040)

<a id="sym-1112069"></a>

## FWidgetBlueprintEditor::SetDismissOnCompileSetting

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 324 · prototype

```
UE_API void FWidgetBlueprintEditor::SetDismissOnCompileSetting(EDisplayOnCompile InDismissOnCompile)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111056)

<a id="sym-1112070"></a>

## FWidgetBlueprintEditor::SetCreateOnCompileSetting

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 325 · prototype

```
UE_API void FWidgetBlueprintEditor::SetCreateOnCompileSetting(EDisplayOnCompile InCreateOnCompile)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111055)

<a id="sym-1112071"></a>

## FWidgetBlueprintEditor::IsDismissOnCompileSet

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 326 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsDismissOnCompileSet(EDisplayOnCompile InDismissOnCompile)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111058)

<a id="sym-1112072"></a>

## FWidgetBlueprintEditor::IsCreateOnCompileSet

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 327 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsCreateOnCompileSet(EDisplayOnCompile InCreateOnCompile)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111057)

<a id="sym-1112073"></a>

## FWidgetBlueprintEditor::OpenCreateNativeBaseClassDialog

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 329 · prototype

```
UE_API void FWidgetBlueprintEditor::OpenCreateNativeBaseClassDialog()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111059)

<a id="sym-1112074"></a>

## FWidgetBlueprintEditor::OnCreateNativeBaseClassSuccessfully

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 330 · prototype

```
UE_API void FWidgetBlueprintEditor::OnCreateNativeBaseClassSuccessfully(const FString & InClassName,const FString & InClassPath,const FString & InModuleName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111060)

<a id="sym-1112075"></a>

## FWidgetBlueprintEditor::CreateSequencerWidgetInternal

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 331 · prototype

```
UE_API TSharedPtr<ISequencer> FWidgetBlueprintEditor::CreateSequencerWidgetInternal()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111117)

<a id="sym-1112076"></a>

## FWidgetBlueprintEditor::RegisterApplicationModes

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 334 · prototype

```
UE_API void FWidgetBlueprintEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,bool bNewlyCreated=false)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111061)

Комментарий исходника

```
~ Begin FBlueprintEditor interface
```

<a id="sym-1112077"></a>

## FWidgetBlueprintEditor::GetGraphAppearance

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 335 · prototype

```
UE_API FGraphAppearanceInfo FWidgetBlueprintEditor::GetGraphAppearance(class UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111130)

<a id="sym-1112078"></a>

## FWidgetBlueprintEditor::GetDefaultSchemaClass

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 336 · prototype

```
UE_API TSubclassOf<UEdGraphSchema> FWidgetBlueprintEditor::GetDefaultSchemaClass() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111131)

<a id="sym-1112079"></a>

## FWidgetBlueprintEditor::CanDeleteSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 340 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanDeleteSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111073)

<a id="sym-1112080"></a>

## FWidgetBlueprintEditor::DeleteSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 341 · prototype

```
UE_API void FWidgetBlueprintEditor::DeleteSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111074)

<a id="sym-1112081"></a>

## FWidgetBlueprintEditor::CanCopySelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 343 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanCopySelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111075)

<a id="sym-1112082"></a>

## FWidgetBlueprintEditor::CopySelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 344 · prototype

```
UE_API void FWidgetBlueprintEditor::CopySelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111076)

<a id="sym-1112083"></a>

## FWidgetBlueprintEditor::CanPasteWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 346 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanPasteWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111080)

<a id="sym-1112084"></a>

## FWidgetBlueprintEditor::PasteWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 347 · prototype

```
UE_API void FWidgetBlueprintEditor::PasteWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111081)

<a id="sym-1112085"></a>

## FWidgetBlueprintEditor::CanCutSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 349 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanCutSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111077)

<a id="sym-1112086"></a>

## FWidgetBlueprintEditor::CutSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 350 · prototype

```
UE_API void FWidgetBlueprintEditor::CutSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111078)

<a id="sym-1112087"></a>

## FWidgetBlueprintEditor::CanDuplicateSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 352 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanDuplicateSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111082)

<a id="sym-1112088"></a>

## FWidgetBlueprintEditor::DuplicateSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 353 · prototype

```
UE_API void FWidgetBlueprintEditor::DuplicateSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111083)

<a id="sym-1112089"></a>

## FWidgetBlueprintEditor::OnFindWidgetReferences

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 355 · prototype

```
UE_API void FWidgetBlueprintEditor::OnFindWidgetReferences(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111084)

<a id="sym-1112090"></a>

## FWidgetBlueprintEditor::CanFindWidgetReferences

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 356 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanFindWidgetReferences() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111085)

<a id="sym-1112091"></a>

## FWidgetBlueprintEditor::CanCreateNativeBaseClass

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 359 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanCreateNativeBaseClass() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111086)

Комментарий исходника

```
Is creating a native base class for the current widget blueprint allowed
```

<a id="sym-1112092"></a>

## FWidgetBlueprintEditor::IsCreateNativeBaseClassVisible

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 362 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsCreateNativeBaseClassVisible() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111087)

Комментарий исходника

```
Whether menu to create a native base class is visible
```

<a id="sym-1112093"></a>

## FWidgetBlueprintEditor::OnBlueprintChangedImpl

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 366 · prototype

```
UE_API void FWidgetBlueprintEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled=false)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111071)

Комментарий исходника

```
Called whenever the blueprint is structurally changed.
```

<a id="sym-1112094"></a>

## FWidgetBlueprintEditor::OnObjectsReplaced

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 369 · prototype

```
UE_API void FWidgetBlueprintEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111072)

Комментарий исходника

```
Called when objects need to be swapped out for new versions, like after a blueprint recompile.
```

<a id="sym-1112095"></a>

## FWidgetBlueprintEditor::DestroyPreview

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 372 · prototype

```
UE_API void FWidgetBlueprintEditor::DestroyPreview()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111128)

Комментарий исходника

```
Destroy the current preview GUI object
```

<a id="sym-1112096"></a>

## FWidgetBlueprintEditor::UpdatePreview

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 375 · prototype

```
UE_API void FWidgetBlueprintEditor::UpdatePreview(UBlueprint * InBlueprint,bool bInForceFullUpdate)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111129)

Комментарий исходника

```
Tick the current preview GUI object
```

<a id="sym-1112097"></a>

## FWidgetBlueprintEditor::OnGetAnimationAddMenuContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 378 · prototype

```
UE_API void FWidgetBlueprintEditor::OnGetAnimationAddMenuContent(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111148)

Комментарий исходника

```
Populates the sequencer add menu.
```

<a id="sym-1112098"></a>

## FWidgetBlueprintEditor::OnBuildCustomContextMenuForGuid

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 382 · prototype

```
UE_API void FWidgetBlueprintEditor::OnBuildCustomContextMenuForGuid(FMenuBuilder & MenuBuilder,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111152)

Комментарий исходника

```
Populates sequencer menu when added with objects. Used to handle case where widget is deleted so it's 
Object * is null.
```

<a id="sym-1112099"></a>

## FWidgetBlueprintEditor::OnGetAnimationAddMenuContentAllWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 385 · prototype

```
UE_API void FWidgetBlueprintEditor::OnGetAnimationAddMenuContentAllWidgets(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111149)

Комментарий исходника

```
Populates the sequencer add submenu for the big list of widgets.
```

<a id="sym-1112100"></a>

## FWidgetBlueprintEditor::AddObjectToAnimation

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 388 · prototype

```
UE_API void FWidgetBlueprintEditor::AddObjectToAnimation(UObject * ObjectToAnimate)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111150)

Комментарий исходника

```
Adds the supplied UObject to the current animation.
```

<a id="sym-1112101"></a>

## FWidgetBlueprintEditor::GetAddTrackSequencerExtender

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 391 · prototype

```
UE_API TSharedRef<FExtender> FWidgetBlueprintEditor::GetAddTrackSequencerExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111151)

Комментарий исходника

```
Gets the extender to use for sequencers context sensitive menus and toolbars.
```

<a id="sym-1112102"></a>

## FWidgetBlueprintEditor::ExtendSequencerAddTrackMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 394 · prototype

```
UE_API void FWidgetBlueprintEditor::ExtendSequencerAddTrackMenu(FMenuBuilder & AddTrackMenuBuilder,const TArray<UObject * > ContextObjects)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111153)

Комментарий исходника

```
Extends the sequencer add track menu.
```

<a id="sym-1112103"></a>

## FWidgetBlueprintEditor::AddWidgetsToTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 397 · prototype

```
UE_API void FWidgetBlueprintEditor::AddWidgetsToTrack(const TArray<FWidgetReference> Widgets,FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111154)

Комментарий исходника

```
Binds additional widgets to a track of the same type
```

<a id="sym-1112104"></a>

## FWidgetBlueprintEditor::RemoveWidgetsFromTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 400 · prototype

```
UE_API void FWidgetBlueprintEditor::RemoveWidgetsFromTrack(const TArray<FWidgetReference> Widgets,FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111155)

Комментарий исходника

```
Unbind widgets from a track
```

<a id="sym-1112105"></a>

## FWidgetBlueprintEditor::RemoveAllWidgetsFromTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 403 · prototype

```
UE_API void FWidgetBlueprintEditor::RemoveAllWidgetsFromTrack(FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111156)

Комментарий исходника

```
Remove all bindings from a track
```

<a id="sym-1112106"></a>

## FWidgetBlueprintEditor::RemoveMissingWidgetsFromTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 406 · prototype

```
UE_API void FWidgetBlueprintEditor::RemoveMissingWidgetsFromTrack(FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111157)

Комментарий исходника

```
Remove any missing bindings from a track
```

<a id="sym-1112107"></a>

## FWidgetBlueprintEditor::ReplaceTrackWithWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 409 · prototype

```
UE_API void FWidgetBlueprintEditor::ReplaceTrackWithWidgets(const TArray<FWidgetReference> Widgets,FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111158)

Комментарий исходника

```
Replace current widget bindings on a track with new widget bindings
```

<a id="sym-1112108"></a>

## FWidgetBlueprintEditor::CanAddDynamicPossessionMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 412 · prototype

```
UE_API bool FWidgetBlueprintEditor::CanAddDynamicPossessionMenu()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111159)

Комментарий исходника

```
Dynamic binding
```

<a id="sym-1112109"></a>

## FWidgetBlueprintEditor::AddDynamicPossessionMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 413 · prototype

```
UE_API void FWidgetBlueprintEditor::AddDynamicPossessionMenu(FMenuBuilder & MenuBuilder,FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111160)

<a id="sym-1112110"></a>

## FWidgetBlueprintEditor::AddSlotTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 416 · prototype

```
UE_API void FWidgetBlueprintEditor::AddSlotTrack(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111163)

Комментарий исходника

```
Add an animation track for the supplied slot to the current animation.
```

<a id="sym-1112111"></a>

## FWidgetBlueprintEditor::AddSlotTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 419 · function

```
void FWidgetBlueprintEditor::AddSlotTrack(TObjectPtr<UPanelSlot> Slot)
```

AST · строки 419–419

```
419 Возвращает AddSlotTrack(Slot.Get())
```

<a id="sym-1112112"></a>

## FWidgetBlueprintEditor::AddMaterialTrack

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 422 · prototype

```
UE_API void FWidgetBlueprintEditor::AddMaterialTrack(UWidget * Widget,TArray<FProperty * > MaterialPropertyPath,FText MaterialPropertyDisplayName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111164)

Комментарий исходника

```
Add an animation track for the supplied material property path to the current animation.
```

<a id="sym-1112113"></a>

## FWidgetBlueprintEditor::OnMovieSceneDataChanged

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 425 · prototype

```
UE_API void FWidgetBlueprintEditor::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111165)

Комментарий исходника

```
Handler which is called whenever sequencer movie scene data changes.
```

<a id="sym-1112114"></a>

## FWidgetBlueprintEditor::OnMovieSceneBindingsPasted

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 428 · prototype

```
UE_API void FWidgetBlueprintEditor::OnMovieSceneBindingsPasted(const TArray<FMovieSceneBinding> & BindingsPasted)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111166)

Комментарий исходника

```
Handler which is called whenever sequencer binding is pasted.
```

<a id="sym-1112115"></a>

## FWidgetBlueprintEditor::SyncSelectedWidgetsWithSequencerSelection

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 431 · prototype

```
UE_API void FWidgetBlueprintEditor::SyncSelectedWidgetsWithSequencerSelection(TArray<FGuid> ObjectGuids)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111167)

Комментарий исходника

```
Fire off when sequencer selection changed
```

<a id="sym-1112116"></a>

## FWidgetBlueprintEditor::SyncSequencerSelectionToSelectedWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 434 · prototype

```
UE_API void FWidgetBlueprintEditor::SyncSequencerSelectionToSelectedWidgets()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111168)

Комментарий исходника

```
Tell sequencer the selected widgets changed
```

<a id="sym-1112117"></a>

## FWidgetBlueprintEditor::SyncSequencersMovieSceneData

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 437 · prototype

```
UE_API void FWidgetBlueprintEditor::SyncSequencersMovieSceneData()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111169)

Комментарий исходника

```
Tell sequencers movie data changed
```

<a id="sym-1112118"></a>

## FWidgetBlueprintEditor::GetAnimationPlaybackContext

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 440 · function

```
UObject * FWidgetBlueprintEditor::GetAnimationPlaybackContext() const
```

Возвращает результат GetPreview без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает GetPreview()
```

<a id="sym-1112119"></a>

## FWidgetBlueprintEditor::GetAnimationEventContexts

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 443 · function

```
TArray<UObject * > FWidgetBlueprintEditor::GetAnimationEventContexts() const
```

AST · строки 443–443

```
443 Объявляет — TArray<UObject*> EventContexts;
443 Вызывает EventContexts.Add(GetPreview())
443 Возвращает EventContexts
```

<a id="sym-1112120"></a>

## FWidgetBlueprintEditor::UpdateTrackName

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 446 · prototype

```
UE_API void FWidgetBlueprintEditor::UpdateTrackName(FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111170)

Комментарий исходника

```
Update the name of a track to reflect changes in bindings
```

<a id="sym-1112121"></a>

## FWidgetBlueprintEditor::OnFinishedChangingDynamicBindingProperties

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 449 · prototype

```
UE_API void FWidgetBlueprintEditor::OnFinishedChangingDynamicBindingProperties(const FPropertyChangedEvent & ChangeEvent,TSharedPtr<FStructOnScope> ValueStruct,FGuid ObjectId)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111161)

Комментарий исходника

```
Called after changing dynamic binding properties
```

<a id="sym-1112122"></a>

## FWidgetBlueprintEditor::OnDebugObjectAccess

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 452 · prototype

```
void FWidgetBlueprintEditor::OnDebugObjectAccess(UObject * DebugObject)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111162)

Комментарий исходника

```
If editing the matching widget blueprint, sets the blueprint's current debug instance to the given object.
```

<a id="sym-1112123"></a>

## FWidgetBlueprintEditorUtils::VerifyWidgetRename

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 45 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::VerifyWidgetRename(TSharedRef<class FWidgetBlueprintEditor> BlueprintEditor,FWidgetReference Widget,const FText & NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111189)

<a id="sym-1112124"></a>

## FWidgetBlueprintEditorUtils::RenameWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 47 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::RenameWidget(TSharedRef<class FWidgetBlueprintEditor> BlueprintEditor,const FName & OldObjectName,const FString & NewDisplayName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111194)

<a id="sym-1112125"></a>

## FWidgetBlueprintEditorUtils::ReplaceDesiredFocus

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 49 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ReplaceDesiredFocus(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111192)

<a id="sym-1112126"></a>

## FWidgetBlueprintEditorUtils::ReplaceDesiredFocus

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 50 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ReplaceDesiredFocus(UWidgetBlueprint * Blueprint,const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111193)

<a id="sym-1112127"></a>

## FWidgetBlueprintEditorUtils::SetDesiredFocus

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 52 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::SetDesiredFocus(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,const FName DesiredFocusWidgetName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111190)

<a id="sym-1112128"></a>

## FWidgetBlueprintEditorUtils::SetDesiredFocus

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 53 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::SetDesiredFocus(UWidgetBlueprint * Blueprint,const FName & DesiredFocusWidgetName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111191)

<a id="sym-1112129"></a>

## FWidgetBlueprintEditorUtils::CreateWidgetContextMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 55 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::CreateWidgetContextMenu(FMenuBuilder & MenuBuilder,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,FVector2D TargetLocation)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111195)

<a id="sym-1112130"></a>

## FWidgetBlueprintEditorUtils::CopyWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 57 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::CopyWidgets(UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111225)

<a id="sym-1112131"></a>

## FWidgetBlueprintEditorUtils::PasteWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 59 · prototype

```
UE_API TArray<UWidget * > FWidgetBlueprintEditorUtils::PasteWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,FWidgetReference ParentWidget,FName SlotName,FVector2D PasteLocation)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111235)

<a id="sym-1112132"></a>

## FWidgetBlueprintEditorUtils::ReplaceWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 73 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ReplaceWidgets(UWidgetBlueprint * BP,TSet<UWidget * > Widgets,UClass * WidgetClass,EReplaceWidgetNamingMethod NewWidgetNamingMethod)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111223)

<a id="sym-1112133"></a>

## FWidgetBlueprintEditorUtils::DeleteWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 76 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::DeleteWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets,bool bSilentDelete=false)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111198)

<a id="sym-1112134"></a>

## FWidgetBlueprintEditorUtils::DeleteWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 85 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::DeleteWidgets(UWidgetBlueprint * BP,TSet<UWidget * > Widgets,EDeleteWidgetWarningType WarningType)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111199)

<a id="sym-1112135"></a>

## FWidgetBlueprintEditorUtils::CutWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 87 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::CutWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111224)

<a id="sym-1112136"></a>

## FWidgetBlueprintEditorUtils::DuplicateWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 89 · prototype

```
UE_API TArray<UWidget * > FWidgetBlueprintEditorUtils::DuplicateWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111227)

<a id="sym-1112137"></a>

## FWidgetBlueprintEditorUtils::CreateUserWidgetFromBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 91 · prototype

```
UE_API UUserWidget * FWidgetBlueprintEditorUtils::CreateUserWidgetFromBlueprint(UObject * Outer,UWidgetBlueprint * BP,const FCreateWidgetFromBlueprintParams & Params)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111228)

<a id="sym-1112138"></a>

## FWidgetBlueprintEditorUtils::DestroyUserWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 94 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::DestroyUserWidget(UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111229)

Комментарий исходника

```
Performs cleanup on the specified UserWidget.
```

<a id="sym-1112139"></a>

## FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 96 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked(TSet<FWidgetReference> SelectedWidgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111230)

<a id="sym-1112140"></a>

## FWidgetBlueprintEditorUtils::CanPasteWidgetsExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 98 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::CanPasteWidgetsExtension(TSet<FWidgetReference> SelectedWidgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111231)

<a id="sym-1112141"></a>

## FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 100 · prototype

```
UE_API UWidget * FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(UWidgetBlueprint * Blueprint,UWidgetTree * RootWidgetTree,TSharedPtr<FDragDropOperation> & DragDropOp)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111232)

<a id="sym-1112142"></a>

## FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 102 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp,FText & OutFailureText)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111233)

<a id="sym-1112143"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetProperty

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 104 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsBindWidgetProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111244)

<a id="sym-1112144"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetProperty

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 105 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsBindWidgetProperty(const FProperty * InProperty,bool & bIsOptional)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111245)

<a id="sym-1112145"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 107 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111246)

<a id="sym-1112146"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 108 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(const FProperty * InProperty,bool & bIsOptional)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111247)

<a id="sym-1112147"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 117 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const UClass * WidgetClass)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111264)

<a id="sym-1112148"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 119 · prototype

```
UE_API TValueOrError<FUsableWidgetClassResult,void> FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const FAssetData & WidgetAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1112149"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 121 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const UClass * WidgetClass,TSharedRef<FWidgetBlueprintEditor> InCurrentActiveBlueprintEditor)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111266)

<a id="sym-1112150"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 122 · prototype

```
UE_API TValueOrError<FUsableWidgetClassResult,void> FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const FAssetData & WidgetAsset,TSharedRef<FWidgetBlueprintEditor> InCurrentActiveBlueprintEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1112151"></a>

## FWidgetBlueprintEditorUtils::ExportWidgetsToText

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 124 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ExportWidgetsToText(TArray<UWidget * > WidgetsToExport,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111234)

<a id="sym-1112152"></a>

## FWidgetBlueprintEditorUtils::ImportWidgetsFromText

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 126 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ImportWidgetsFromText(UWidgetBlueprint * BP,const FString & TextToImport,TSet<UWidget * > & ImportedWidgetSet,TMap<FName,UWidgetSlotPair * > & PastedExtraSlotData)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111240)

<a id="sym-1112153"></a>

## FWidgetBlueprintEditorUtils::ExportPropertiesToText

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 129 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ExportPropertiesToText(UObject * Object,TMap<FName,FString> & ExportedProperties)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111241)

Комментарий исходника

```
Exports the individual properties of an object to text and stores them in a map.
```

<a id="sym-1112154"></a>

## FWidgetBlueprintEditorUtils::ImportPropertiesFromText

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 132 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ImportPropertiesFromText(UObject * Object,const TMap<FName,FString> & ExportedProperties)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111242)

Комментарий исходника

```
Attempts to import any property in the map and apply it to a property with the same name on the object.
```

<a id="sym-1112155"></a>

## FWidgetBlueprintEditorUtils::DoesClipboardTextContainWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 134 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::DoesClipboardTextContainWidget(UWidgetBlueprint * BP)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111243)

<a id="sym-1112156"></a>

## FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 136 · prototype

```
UE_API TScriptInterface<INamedSlotInterface> FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(UWidget * WidgetTemplate,UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111205)

<a id="sym-1112157"></a>

## FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 138 · prototype

```
UE_API UWidget * FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent(UWidget * WidgetTemplate,UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111206)

<a id="sym-1112158"></a>

## FWidgetBlueprintEditorUtils::FindAllAncestorNamedSlotHostWidgetsForContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 140 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::FindAllAncestorNamedSlotHostWidgetsForContent(TArray<FWidgetReference> & OutSlotHostWidgets,UWidget * WidgetTemplate,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111208)

<a id="sym-1112159"></a>

## FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 142 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent(UWidget * WidgetTemplate,TScriptInterface<INamedSlotInterface> NamedSlotHost)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111209)

<a id="sym-1112160"></a>

## FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 144 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent(UWidget * WidgetTemplate,TScriptInterface<INamedSlotInterface> NamedSlotHost,UWidget * NewContentWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111210)

<a id="sym-1112161"></a>

## FWidgetBlueprintEditorUtils::FindLatestWidgetTree

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 146 · prototype

```
UE_API UWidgetTree * FWidgetBlueprintEditorUtils::FindLatestWidgetTree(UWidgetBlueprint * Blueprint,UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111270)

<a id="sym-1112162"></a>

## FWidgetBlueprintEditorUtils::UpdateHittestGrid

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 148 · prototype

```
UE_API int32 FWidgetBlueprintEditorUtils::UpdateHittestGrid(FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,float Scale,FVector2D DrawSize,float DeltaTime)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111271)

<a id="sym-1112163"></a>

## FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 150 · prototype

```
UE_API TTuple<FVector2D,FVector2D> FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize(UUserWidget * UserWidget,FVector2D DesiredSize,FVector2D PreviewSize,EDesignPreviewSizeMode ThumbnailSizeMode,TOptional<FVector2D> ThumbnailCustomSize)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111272)

<a id="sym-1112164"></a>

## FWidgetBlueprintEditorUtils::GetWidgetPreviewDPIScale

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 152 · prototype

```
UE_API float FWidgetBlueprintEditorUtils::GetWidgetPreviewDPIScale(UUserWidget * UserWidget,FVector2D PreviewSize)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111273)

<a id="sym-1112165"></a>

## FWidgetBlueprintEditorUtils::ConvertThumbnailSizeModeToDesignerSizeMode

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 154 · prototype

```
UE_API EDesignPreviewSizeMode FWidgetBlueprintEditorUtils::ConvertThumbnailSizeModeToDesignerSizeMode(EThumbnailPreviewSizeMode ThumbnailSizeMode,UUserWidget * WidgetInstance)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111275)

<a id="sym-1112166"></a>

## FWidgetBlueprintEditorUtils::GetWidgetPreviewUnScaledCustomSize

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 156 · prototype

```
UE_API FVector2D FWidgetBlueprintEditorUtils::GetWidgetPreviewUnScaledCustomSize(FVector2D DesiredSize,UUserWidget * UserWidget,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode=EThumbnailPreviewSizeMode::MatchDesignerMode)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111274)

<a id="sym-1112167"></a>

## FWidgetBlueprintEditorUtils::GetThumbnailImageScaleAndOffset

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 158 · prototype

```
UE_API TTuple<float,FVector2D> FWidgetBlueprintEditorUtils::GetThumbnailImageScaleAndOffset(FVector2D WidgetSize,FVector2D ThumbnailSize)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111282)

<a id="sym-1112168"></a>

## FWidgetBlueprintEditorUtils::SetTextureAsAssetThumbnail

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 160 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::SetTextureAsAssetThumbnail(UWidgetBlueprint * WidgetBlueprint,UTexture2D * ThumbnailTexture)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111283)

<a id="sym-1112169"></a>

## FWidgetBlueprintEditorUtils::GetPaletteCategory

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 162 · prototype

```
UE_API FText FWidgetBlueprintEditorUtils::GetPaletteCategory(const TSubclassOf<UWidget> Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111284)

<a id="sym-1112170"></a>

## FWidgetBlueprintEditorUtils::GetPaletteCategory

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 163 · prototype

```
UE_API FText FWidgetBlueprintEditorUtils::GetPaletteCategory(const FAssetData & WidgetAsset,const TSubclassOf<UWidget> NativeClass)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111285)

<a id="sym-1112171"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 165 · prototype

```
UE_API TOptional<FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(UUserWidget * WidgetInstance,FRenderTarget * RenderTarget2D,FVector2D ThumbnailSize,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode=EThumbnailPreviewSizeMode::MatchDesignerMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1112172"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 167 · prototype

```
UE_API TOptional<FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(UUserWidget * WidgetInstance,UTextureRenderTarget2D * RenderTarget2D,FVector2D ThumbnailSize,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1112173"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTarget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 169 · prototype

```
UE_API TOptional<FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTarget(UUserWidget * WidgetInstance,UTextureRenderTarget2D * RenderTarget2D)
```

Реализация для этой записи пока не установлена.

<a id="sym-1112174"></a>

## FWidgetBlueprintEditorUtils::GetRelevantMutableSettings

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 171 · prototype

```
UE_API UWidgetEditingProjectSettings * FWidgetBlueprintEditorUtils::GetRelevantMutableSettings(TWeakPtr<FWidgetBlueprintEditor> CurrentEditor)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111277)

<a id="sym-1112175"></a>

## FWidgetBlueprintEditorUtils::GetRelevantSettings

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 172 · prototype

```
UE_API const UWidgetEditingProjectSettings * FWidgetBlueprintEditorUtils::GetRelevantSettings(TWeakPtr<FWidgetBlueprintEditor> CurrentEditor)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111278)

<a id="sym-1112176"></a>

## FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 174 · prototype

```
UE_API UWidgetBlueprint * FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(const UWidget * Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111286)

<a id="sym-1112177"></a>

## FWidgetBlueprintEditorUtils::ResolveWidgetTemplates

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 176 · prototype

```
UE_API TSet<UWidget * > FWidgetBlueprintEditorUtils::ResolveWidgetTemplates(const TSet<FWidgetReference> & Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111287)

<a id="sym-1112178"></a>

## FWidgetBlueprintEditorUtils::CopyWidgetsInternal

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 180 · prototype

```
UE_API FString FWidgetBlueprintEditorUtils::CopyWidgetsInternal(UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111226)

<a id="sym-1112179"></a>

## FWidgetBlueprintEditorUtils::PasteWidgetsInternal

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 182 · prototype

```
UE_API TArray<UWidget * > FWidgetBlueprintEditorUtils::PasteWidgetsInternal(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,const FString & TextToImport,FWidgetReference ParentWidget,FName SlotName,FVector2D PasteLocation,bool bForceSibling,bool & TransactionSuccesful)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111237)

<a id="sym-1112180"></a>

## FWidgetBlueprintEditorUtils::DisplayPasteWarningAndEarlyExit

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 184 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::DisplayPasteWarningAndEarlyExit()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111236)

<a id="sym-1112181"></a>

## FWidgetBlueprintEditorUtils::ExecuteOpenSelectedWidgetsForEdit

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 186 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ExecuteOpenSelectedWidgetsForEdit(TSet<FWidgetReference> SelectedWidgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111196)

<a id="sym-1112182"></a>

## FWidgetBlueprintEditorUtils::FindAndRemoveNamedSlotContent

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 188 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::FindAndRemoveNamedSlotContent(UWidget * WidgetTemplate,UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111211)

<a id="sym-1112183"></a>

## FWidgetBlueprintEditorUtils::CanOpenSelectedWidgetsForEdit

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 190 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::CanOpenSelectedWidgetsForEdit(TSet<FWidgetReference> SelectedWidgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111197)

<a id="sym-1112184"></a>

## FWidgetBlueprintEditorUtils::BuildWrapWithMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 192 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::BuildWrapWithMenu(FMenuBuilder & Menu,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111212)

<a id="sym-1112185"></a>

## FWidgetBlueprintEditorUtils::BuildReplaceWithMenu

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 194 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::BuildReplaceWithMenu(FMenuBuilder & Menu,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111215)

<a id="sym-1112186"></a>

## FWidgetBlueprintEditorUtils::ReplaceWidgetWithSelectedTemplate

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 196 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::ReplaceWidgetWithSelectedTemplate(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,FWidgetReference Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111221)

<a id="sym-1112187"></a>

## FWidgetBlueprintEditorUtils::CanBeReplacedWithTemplate

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 198 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::CanBeReplacedWithTemplate(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,FWidgetReference Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111222)

<a id="sym-1112188"></a>

## FWidgetBlueprintEditorUtils::FindNextValidName

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 200 · prototype

```
UE_API FString FWidgetBlueprintEditorUtils::FindNextValidName(UWidgetTree * WidgetTree,const FString & Name)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111269)

<a id="sym-1112189"></a>

## FWidgetBlueprintEditorUtils::FindUsedVariablesForWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 202 · prototype

```
UE_API void FWidgetBlueprintEditorUtils::FindUsedVariablesForWidgets(const TSet<UWidget * > & Widgets,const UWidgetBlueprint * BP,TArray<UWidget * > & UsedVariables,TArray<FText> & WidgetNames,bool bIncludeVariablesOnChildren)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111202)

<a id="sym-1112190"></a>

## FWidgetBlueprintEditorUtils::ShouldContinueDeleteOperation

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 204 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::ShouldContinueDeleteOperation(UWidgetBlueprint * BP,const TArray<FText> & WidgetNames)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111203)

<a id="sym-1112191"></a>

## FWidgetBlueprintEditorUtils::ShouldContinueReplaceOperation

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 206 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::ShouldContinueReplaceOperation(UWidgetBlueprint * BP,const TArray<FText> & WidgetNames)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111204)

<a id="sym-1112192"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetInternal

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 208 · prototype

```
UE_API TOptional<FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetInternal(UUserWidget * WidgetInstance,FRenderTarget * RenderTarget2D,UTextureRenderTarget2D * TextureRenderTarget,FVector2D ThumbnailSize,bool bIsForThumbnail,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2347](symbols-1112.md#sym-1111276) · [строка 2378](symbols-1112.md#sym-1111279) · [строка 2383](symbols-1112.md#sym-1111280)

<a id="sym-1112193"></a>

## FWidgetBlueprintEditorUtils::IsDesiredFocusWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 210 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsDesiredFocusWidget(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidget * Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111219)

<a id="sym-1112194"></a>

## FWidgetBlueprintEditorUtils::IsDesiredFocusWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 211 · prototype

```
UE_API bool FWidgetBlueprintEditorUtils::IsDesiredFocusWidget(UWidgetBlueprint * Blueprint,UWidget * Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111220)

<a id="sym-1112195"></a>

## FWidgetBlueprintEditorUtils::ProcessImportedText

Source/Editor/UMGEditor/Public/WidgetBlueprintEditorUtils.h, строка 213 · prototype

```
UE_API FWidgetObjectTextFactory FWidgetBlueprintEditorUtils::ProcessImportedText(UWidgetBlueprint * BP,const FString & TextToImport,UPackage * & TempPackage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111239)

<a id="sym-1112196"></a>

## UWidgetBlueprintExtension::RequestExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 30 · function

```
ExtensionType * UWidgetBlueprintExtension::RequestExtension(UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 30–33

```
32 Возвращает CastChecked<ExtensionType>(RequestExtension(InWidgetBlueprint, ExtensionType::StaticClass()))
```

<a id="sym-1112197"></a>

## UWidgetBlueprintExtension::RequestExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 39 · prototype

```
UE_API UWidgetBlueprintExtension * UWidgetBlueprintExtension::RequestExtension(UWidgetBlueprint * InWidgetBlueprint,TSubclassOf<UWidgetBlueprintExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111290)

Комментарий исходника

```
Request an WidgetBlueprintExtension for an WidgetBlueprint.
@note It is illegal to perform this operation once compilation has commenced, use GetExtension instead.
```

<a id="sym-1112198"></a>

## UWidgetBlueprintExtension::GetExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 43 · function

```
ExtensionType * UWidgetBlueprintExtension::GetExtension(const UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 43–46

```
45 Возвращает Cast<ExtensionType>(GetExtension(InWidgetBlueprint, ExtensionType::StaticClass()))
```

<a id="sym-1112199"></a>

## UWidgetBlueprintExtension::GetExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 49 · prototype

```
UE_API UWidgetBlueprintExtension * UWidgetBlueprintExtension::GetExtension(const UWidgetBlueprint * InWidgetBlueprint,TSubclassOf<UWidgetBlueprintExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111291)

Комментарий исходника

```
Get an already-requested extension for an WidgetBlueprint.
```

<a id="sym-1112200"></a>

## UWidgetBlueprintExtension::GetExtensions

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 52 · prototype

```
UE_API TArray<UWidgetBlueprintExtension * > UWidgetBlueprintExtension::GetExtensions(const UWidgetBlueprint * InWidgetBlueprint)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111292)

Комментарий исходника

```
Get all subsystems currently present on an WidgetBlueprint
```

<a id="sym-1112201"></a>

## UWidgetBlueprintExtension::ForEachExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 56 · function

```
void UWidgetBlueprintExtension::ForEachExtension(const UWidgetBlueprint * InWidgetBlueprint,Predicate Pred)
```

AST · строки 56–65

```
58 Перебор — for (const TObjectPtr<UBlueprintExtension>& BlueprintExtension : InWidgetBlueprint->GetExtensions())
60   Если (UWidgetBlueprintExtension* WidgetBlueprintExtension = Cast<UWidgetBlueprintExtension>(BlueprintExtension))
62     Вызывает Pred(WidgetBlueprintExtension)
```

<a id="sym-1112202"></a>

## UWidgetBlueprintExtension::GetWidgetBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 68 · prototype

```
UE_API UWidgetBlueprint * UWidgetBlueprintExtension::GetWidgetBlueprint() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111293)

Комментарий исходника

```
Get the WidgetBlueprint that hosts this extension
```

<a id="sym-1112203"></a>

## UWidgetBlueprintExtension::FindDiffs

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 71 · function

```
void UWidgetBlueprintExtension::FindDiffs(const UWidgetBlueprint * OwningBlueprint,const UWidgetBlueprint * OtherBlueprint,FDiffResults & Results) const
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1112204"></a>

## UWidgetBlueprintExtension::GatherWidgetMemberReferences

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 81 · function

```
void UWidgetBlueprintExtension::GatherWidgetMemberReferences(FName WidgetVariableName,const UClass * WidgetClass,TSet<FName> & OutReferencedProperties,TSet<FName> & OutReferencedFunctions) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1112205"></a>

## UWidgetBlueprintExtension::HandleBeginCompilation

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 89 · function

```
void UWidgetBlueprintExtension::HandleBeginCompilation(FWidgetBlueprintCompilerContext & InCreationContext)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1112206"></a>

## UWidgetBlueprintExtension::HandleCreateFunctionList

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 91 · function

```
void UWidgetBlueprintExtension::HandleCreateFunctionList(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & InCreationContext)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1112207"></a>

## UWidgetBlueprintExtension::HandleCleanAndSanitizeClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 92 · function

```
void UWidgetBlueprintExtension::HandleCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1112208"></a>

## UWidgetBlueprintExtension::HandleSaveSubObjectsFromCleanAndSanitizeClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 93 · function

```
TArray<UObject * > UWidgetBlueprintExtension::HandleSaveSubObjectsFromCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean)
```

AST · строки 93–93

```
93 Возвращает TArray<UObject*>()
```

<a id="sym-1112209"></a>

## UWidgetBlueprintExtension::HandlePopulateGeneratedVariables

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 94 · function

```
void UWidgetBlueprintExtension::HandlePopulateGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1112210"></a>

## UWidgetBlueprintExtension::HandleCreateClassVariablesFromBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 95 · function

```
void UWidgetBlueprintExtension::HandleCreateClassVariablesFromBlueprint(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1112211"></a>

## UWidgetBlueprintExtension::HandleCopyTermDefaultsToDefaultObject

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 96 · function

```
void UWidgetBlueprintExtension::HandleCopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1112212"></a>

## UWidgetBlueprintExtension::HandleFinishCompilingClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 97 · function

```
void UWidgetBlueprintExtension::HandleFinishCompilingClass(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1112213"></a>

## UWidgetBlueprintExtension::HandleValidateGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 98 · function

```
bool UWidgetBlueprintExtension::HandleValidateGeneratedClass(UWidgetBlueprintGeneratedClass * Class)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-1112214"></a>

## UWidgetBlueprintExtension::HandleEndCompilation

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 104 · function

```
void UWidgetBlueprintExtension::HandleEndCompilation()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1112215"></a>

## UWidgetBlueprintExtension::BeginCompilation

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 110 · function

```
void UWidgetBlueprintExtension::BeginCompilation(FWidgetBlueprintCompilerContext & InCreationContext)
```

Передаёт управление HandleBeginCompilation с аргументами InCreationContext. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает HandleBeginCompilation(InCreationContext)
```

<a id="sym-1112216"></a>

## UWidgetBlueprintExtension::CreateFunctionList

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 115 · function

```
void UWidgetBlueprintExtension::CreateFunctionList(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & InCreationContext)
```

Передаёт управление HandleCreateFunctionList с аргументами InCreationContext. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает HandleCreateFunctionList(InCreationContext)
```

<a id="sym-1112217"></a>

## UWidgetBlueprintExtension::CleanAndSanitizeClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 120 · function

```
void UWidgetBlueprintExtension::CleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

Передаёт управление HandleCleanAndSanitizeClass с аргументами ClassToClean, OldCDO. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает HandleCleanAndSanitizeClass(ClassToClean, OldCDO)
```

<a id="sym-1112218"></a>

## UWidgetBlueprintExtension::SaveSubObjectsFromCleanAndSanitizeClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 125 · function

```
TArray<UObject * > UWidgetBlueprintExtension::SaveSubObjectsFromCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean)
```

Возвращает результат HandleSaveSubObjectsFromCleanAndSanitizeClass с аргументами ClassToClean. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает HandleSaveSubObjectsFromCleanAndSanitizeClass(ClassToClean)
```

<a id="sym-1112219"></a>

## UWidgetBlueprintExtension::PopulateGeneratedVariables

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 130 · function

```
void UWidgetBlueprintExtension::PopulateGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

Передаёт управление HandlePopulateGeneratedVariables с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает HandlePopulateGeneratedVariables(Context)
```

<a id="sym-1112220"></a>

## UWidgetBlueprintExtension::CreateClassVariablesFromBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 135 · function

```
void UWidgetBlueprintExtension::CreateClassVariablesFromBlueprint(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

Передаёт управление HandleCreateClassVariablesFromBlueprint с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает HandleCreateClassVariablesFromBlueprint(Context)
```

<a id="sym-1112221"></a>

## UWidgetBlueprintExtension::CopyTermDefaultsToDefaultObject

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 140 · function

```
void UWidgetBlueprintExtension::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

Передаёт управление HandleCopyTermDefaultsToDefaultObject с аргументами DefaultObject. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает HandleCopyTermDefaultsToDefaultObject(DefaultObject)
```

<a id="sym-1112222"></a>

## UWidgetBlueprintExtension::FinishCompilingClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 145 · function

```
void UWidgetBlueprintExtension::FinishCompilingClass(UWidgetBlueprintGeneratedClass * Class)
```

Передаёт управление HandleFinishCompilingClass с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает HandleFinishCompilingClass(Class)
```

<a id="sym-1112223"></a>

## UWidgetBlueprintExtension::ValidateGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 150 · function

```
bool UWidgetBlueprintExtension::ValidateGeneratedClass(UWidgetBlueprintGeneratedClass * Class)
```

Возвращает результат HandleValidateGeneratedClass с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает HandleValidateGeneratedClass(Class)
```

<a id="sym-1112224"></a>

## UWidgetBlueprintExtension::EndCompilation

Source/Editor/UMGEditor/Public/WidgetBlueprintExtension.h, строка 155 · function

```
void UWidgetBlueprintExtension::EndCompilation()
```

Передаёт управление HandleEndCompilation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает HandleEndCompilation()
```

<a id="sym-1112225"></a>

## FWidgetBlueprintOperationUtils::CreateWidgetBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 41 · prototype

```
UE_API UWidgetBlueprint * FWidgetBlueprintOperationUtils::CreateWidgetBlueprint(UObject * InParent,FName Name,EBlueprintType BlueprintType,TSubclassOf<UUserWidget> ParentClass,TSubclassOf<UWidget> RootWidgetClass=nullptr,FName CallingContext=NAME_None,bool bRegisterAndCompile=true)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111308)

Комментарий исходника

```
Lower-level overload that creates a Widget Blueprint directly into InParent with the given Name.
Intended for asset factories that have already resolved the package and name.

@param InParent            Package or outer object to create the blueprint in.
@param Name                Name for the blueprint UObject.
@param BlueprintType       Type of blueprint (typically BPTYPE_Normal).
@param ParentClass         The parent UUserWidget class.
@param RootWidgetClass     Optional root panel widget class. Pass null to leave the root unset.
@param CallingContext      Opaque context name passed to FKismetEditorUtilities (used for analytics).
@param bRegisterAndCompile When true (default), marks the package dirty, registers missing GUIDs,
                           compiles the blueprint, and notifies the asset registry. Pass false when
                           the calling framework (e.g. UFactory) already handles these steps.
```

<a id="sym-1112226"></a>

## FWidgetBlueprintOperationUtils::AddWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 49 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::AddWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * NewWidget,UWidget * ParentWidget,int32 ChildIndex,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111311)

Комментарий исходника

```
Adds a widget to the blueprint's widget tree.
- If ParentWidget is null and the tree has no root, sets the new widget as the root.
- Otherwise adds to ParentWidget at ChildIndex.
Returns true on success, false on failure (OutErrorMessage will contain details).
```

<a id="sym-1112227"></a>

## FWidgetBlueprintOperationUtils::CanAddToParent

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 52 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::CanAddToParent(UWidgetBlueprint * WidgetBlueprint,UWidget * ParentWidget,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111309)

Комментарий исходника

```
Returns true if a widget can be added to the specified parent in the given blueprint.
```

<a id="sym-1112228"></a>

## FWidgetBlueprintOperationUtils::CreateWidgetFromAsset

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 55 · prototype

```
UE_API UWidget * FWidgetBlueprintOperationUtils::CreateWidgetFromAsset(UWidgetBlueprint * WidgetBlueprint,const FAssetData & AssetData,UWidgetTree * RootWidgetTree,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111310)

Комментарий исходника

```
Creates a widget instance based on the class of the asset.
```

<a id="sym-1112229"></a>

## FWidgetBlueprintOperationUtils::IsParentChildCycleFree

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 58 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::IsParentChildCycleFree(UWidgetBlueprint * WidgetBlueprint,UWidget * ChildWidget,UWidget * ParentWidget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111312)

Комментарий исходника

```
Returns true if making ChildWidget a child of ParentWidget would not create a cycle in the widget hierarchy.
```

<a id="sym-1112230"></a>

## FWidgetBlueprintOperationUtils::MoveWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 64 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::MoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,UPanelWidget * NewParent,int32 ChildIndex,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111314)

Комментарий исходника

```
Moves a widget to a new parent panel at the specified child index (-1 appends).
Returns true on success.
```

<a id="sym-1112231"></a>

## FWidgetBlueprintOperationUtils::RemoveWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 70 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::RemoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111315)

Комментарий исходника

```
Removes a widget and all of its children from the blueprint's widget tree.
Returns true if the widget was found and removed.
```

<a id="sym-1112232"></a>

## FWidgetBlueprintOperationUtils::RenameWidget

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 76 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::RenameWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,const FString & NewDisplayName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111316)

Комментарий исходника

```
Renames a widget in the blueprint.
Returns true on success.
```

<a id="sym-1112233"></a>

## FWidgetBlueprintOperationUtils::VerifyWidgetRename

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 79 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::VerifyWidgetRename(UWidgetBlueprint * WidgetBlueprint,UWidget * TemplateWidget,const FText & NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111322)

Комментарий исходника

```
Validates that a widget can be renamed to NewName. Returns true if the rename is valid; fills OutErrorMessage on failure.
```

<a id="sym-1112234"></a>

## FWidgetBlueprintOperationUtils::ToggleWidgetAsVariable

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 82 · prototype

```
UE_API void FWidgetBlueprintOperationUtils::ToggleWidgetAsVariable(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,bool bIsVariable,bool bMarkBlueprintModified=true)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111318)

Комментарий исходника

```
Sets the bIsVariable flag on a widget.
```

<a id="sym-1112235"></a>

## FWidgetBlueprintOperationUtils::BindToEventProperty

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 88 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::BindToEventProperty(UWidgetBlueprint * WidgetBlueprint,FName EventName,FName PropertyName,UClass * PropertyClass,bool bShouldJumpToNode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111319)

Комментарий исходника

```
Adds a Blueprint event handler graph node bound to a widget's multicast delegate event,
equivalent to clicking an event button on a widget variable in the Details panel.
```

<a id="sym-1112236"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetWithTemplate

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 109 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::ReplaceWidgetWithTemplate(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,TSubclassOf<UWidget> TemplateClass,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111323)

Комментарий исходника

```
Replaces a widget instance in the blueprint's widget tree with a new instance created from a
different template widget class. Performs hard validations (params, widget identity in the
tree, circular blueprint reference, BindWidget contract on the parent class chain, panel
rules and child-capacity for panel-to-panel swaps) and aborts without mutating on failure.
On success, references to compatible members on the new class are retargeted; references to
members that don't exist on the new class are left pointing at the old class so the user
sees them as orphaned in the graph.

Panel handling: if WidgetToReplace is a panel with children, TemplateClass must also be a
panel widget that can hold every existing child. Slot properties are preserved across the
move where the new slot accepts them.

@param WidgetBlueprint    The widget blueprint containing the widget to replace.
@param WidgetToReplace    The widget instance to replace (must be in WidgetBlueprint's tree).
@param TemplateClass      The widget class to create the replacement from.
@param OutErrorMessage    Filled on failure with a description of what went wrong.
@return true on success, false on hard failure (no side effects on failure).
```

<a id="sym-1112237"></a>

## FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 115 · prototype

```
UE_API void FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111324)

Комментарий исходника

```
Removes a widget instance that was freshly added to the tree. Use RemoveWidget for any delete operations after a widget has been added.
RemoveTransientWidgetFromTree assumes the widget has no references. RemoveWidget is a complete version that cleans all references.
```

<a id="sym-1112238"></a>

## FWidgetBlueprintOperationUtils::AddUIComponent

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 121 · prototype

```
UE_API UWidget * FWidgetBlueprintOperationUtils::AddUIComponent(UWidgetBlueprint * WidgetBlueprint,UClass * ComponentClass,FName WidgetName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111325)

Комментарий исходника

```
Adds a UI component of the given class to the named widget.
Returns the UWidget the component was added to.
```

<a id="sym-1112239"></a>

## FWidgetBlueprintOperationUtils::RemoveUIComponent

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 127 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::RemoveUIComponent(UWidgetBlueprint * WidgetBlueprint,UClass * ComponentClass,FName WidgetName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111326)

Комментарий исходника

```
Removes a UI component of the given class from the named widget.
Returns true on success.
```

<a id="sym-1112240"></a>

## FWidgetBlueprintOperationUtils::MoveUIComponent

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 133 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::MoveUIComponent(UWidgetBlueprint * WidgetBlueprint,UClass * ComponentClassToMove,UClass * RelativeToComponentClass,FName WidgetName,bool bMoveAfter,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111327)

Комментарий исходника

```
Moves a UI component before or after another component on the same widget.
Returns true on success.
```

<a id="sym-1112241"></a>

## FWidgetBlueprintOperationUtils::DoesPropertyExistInClass

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 142 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::DoesPropertyExistInClass(UClass * Class,FProperty * Property,FText & OutError)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111306)

Комментарий исходника

```
Returns true if Class declares (or inherits) a property with Property's name and a compatible
type. On failure OutError is populated with the reason ("no member of that name on the new
class" vs "name exists but the type is incompatible"). On success OutError is left untouched.
Used both internally by FixupWidgetBlueprintReferences and by higher layers (e.g. UMG toolset)
that need to audit member compatibility ahead of a widget replacement.
```

<a id="sym-1112242"></a>

## FWidgetBlueprintOperationUtils::DoesFunctionExistInClass

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 150 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::DoesFunctionExistInClass(UClass * Class,UFunction * Function,FText & OutError)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111307)

Комментарий исходника

```
Returns true if Class declares (or inherits) a function with Function's name and a signature
compatible with Function. On failure OutError is populated with the reason ("no function of
that name on the new class" vs "name exists but the signature is incompatible"). On success
OutError is left untouched.
```

<a id="sym-1112243"></a>

## FWidgetBlueprintOperationUtils::WrapWidgets

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 156 · prototype

```
UE_API TArray<UWidget * > FWidgetBlueprintOperationUtils::WrapWidgets(UWidgetBlueprint * BP,TArray<UWidget * > Widgets,UClass * WidgetClass)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111328)

Комментарий исходника

```
Wraps selected widgets in a new parent widget of the specified class.
Returns the newly created wrapper widget(s).
```

<a id="sym-1112244"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 167 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111329)

Комментарий исходника

```
Replaces a single-child panel widget with its child, preserving named-slot host wiring and
parent linkage. The widget to replace must be a UPanelWidget with exactly one child.

@param WidgetBlueprint    The widget blueprint containing the panel widget.
@param WidgetToReplace    The panel widget (must be a UPanelWidget with exactly one child and in WidgetBlueprint's tree).
@param OutErrorMessage    Filled on failure with a description of what went wrong.
@return true on success, false if validation failed (no side effects on failure).
```

<a id="sym-1112245"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 183 · prototype

```
UE_API bool FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,FName NamedSlot,FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType DeleteWarningType,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111330)

Комментарий исходника

```
Replaces a host widget with the content of one of its named slots, preserving parent
linkage and root-widget wiring. Validates inputs and aborts without side effects on failure.

@param WidgetBlueprint    The widget blueprint containing the host widget.
@param WidgetToReplace    The host widget (must implement INamedSlotInterface and be in WidgetBlueprint's tree).
@param NamedSlot          The slot whose content will replace WidgetToReplace.
@param OutErrorMessage    Filled on failure with a description of what went wrong.
@param DeleteWarningType  Controls whether the user is prompted when the replaced host
                          is referenced as a Blueprint variable. Defaults to DeleteSilently
                          (suitable for headless / toolset callers); the editor menu path
                          passes WarnAndAskUser.
@return true on success, false if validation failed (no side effects on failure).
```

<a id="sym-1112246"></a>

## FWidgetBlueprintOperationUtils::WalkWidgetTree

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 198 · prototype

```
UE_API void FWidgetBlueprintOperationUtils::WalkWidgetTree(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget,int32 MaxDepth,TFunctionRef<void (const UWidget * Widget,int32 Depth,FName SlotName)> Visitor)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111331)

Комментарий исходника

```
Depth-first walk of a widget tree. Calls Visitor once per widget in order.
Handles panel children and named slot content. Cycle-safe.

@param WidgetBlueprint  Blueprint to traverse.
@param StartWidget      nullptr = walk from root widget.
@param MaxDepth         -1 = no limit; 0 = StartWidget only; N = N levels of descent.
@param Visitor          Called per widget: (Widget, Depth, SlotName).
                        Depth is 0 at StartWidget. SlotName is NAME_None for panel
                        children; the named slot name for named slot content.
```

<a id="sym-1112247"></a>

## FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 209 · prototype

```
UE_API int32 FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget=nullptr)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111332)

Комментарий исходника

```
Returns the maximum depth of the widget tree from StartWidget.
A leaf = 0; a node with one level of children = 1.
Returns -1 if WidgetBlueprint or its WidgetTree is null.
```

<a id="sym-1112248"></a>

## FWidgetBlueprintOperationUtils::FixupWidgetBlueprintReferences

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 214 · prototype

```
void FWidgetBlueprintOperationUtils::FixupWidgetBlueprintReferences(UWidgetBlueprint * WidgetBlueprint,UClass * OldClass,UClass * NewWidgetClass,FName VariableName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111320)

<a id="sym-1112249"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetsWithTemplateClass

Source/Editor/UMGEditor/Public/WidgetBlueprintOperationUtils.h, строка 216 · prototype

```
bool FWidgetBlueprintOperationUtils::ReplaceWidgetsWithTemplateClass(UWidgetBlueprint * BP,TSet<UWidget * > Widgets,TSharedPtr<FWidgetTemplateClass> TemplateClass,FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod NewWidgetNamingMethod)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111321)

<a id="sym-1112250"></a>

## UWidgetBlueprintThumbnailRenderer::UWidgetBlueprintThumbnailRenderer

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 21 · prototype

```
UE_API UWidgetBlueprintThumbnailRenderer::UWidgetBlueprintThumbnailRenderer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111340)

<a id="sym-1112251"></a>

## UWidgetBlueprintThumbnailRenderer::~UWidgetBlueprintThumbnailRenderer

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 22 · prototype

```
UE_API UWidgetBlueprintThumbnailRenderer::~UWidgetBlueprintThumbnailRenderer()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111341)

<a id="sym-1112252"></a>

## UWidgetBlueprintThumbnailRenderer::CanVisualizeAsset

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 25 · prototype

```
UE_API bool UWidgetBlueprintThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111342)

Комментарий исходника

```
~ Begin UThumbnailRenderer Object
```

<a id="sym-1112253"></a>

## UWidgetBlueprintThumbnailRenderer::Draw

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 26 · prototype

```
UE_API void UWidgetBlueprintThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111343)

<a id="sym-1112254"></a>

## UWidgetBlueprintThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 27 · prototype

```
UE_API EThumbnailRenderFrequency UWidgetBlueprintThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111344)

<a id="sym-1112255"></a>

## UWidgetBlueprintThumbnailRenderer::OnBlueprintUnloaded

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 31 · prototype

```
UE_API void UWidgetBlueprintThumbnailRenderer::OnBlueprintUnloaded(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111345)

<a id="sym-1112256"></a>

## UWidgetBlueprintThumbnailRenderer::FWidgetBlueprintThumbnailPoolDeleter::operator ()

Source/Editor/UMGEditor/Public/WidgetBlueprintThumbnailRenderer.h, строка 36 · prototype

```
void UWidgetBlueprintThumbnailRenderer::FWidgetBlueprintThumbnailPoolDeleter::operator ()(FWidgetBlueprintThumbnailPool * Pointer)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111339)

<a id="sym-1112257"></a>

## UWidgetCompilerRule::UWidgetCompilerRule

Source/Editor/UMGEditor/Public/WidgetCompilerRule.h, строка 26 · prototype

```
UE_API UWidgetCompilerRule::UWidgetCompilerRule()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111346)

<a id="sym-1112258"></a>

## UWidgetCompilerRule::ExecuteRule

Source/Editor/UMGEditor/Public/WidgetCompilerRule.h, строка 28 · prototype

```
UE_API void UWidgetCompilerRule::ExecuteRule(UWidgetBlueprint * WidgetBlueprint,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111347)

<a id="sym-1112259"></a>

## UWidgetEditingProjectSettings::UWidgetEditingProjectSettings

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 130 · prototype

```
UE_API UWidgetEditingProjectSettings::UWidgetEditingProjectSettings()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110633)

<a id="sym-1112260"></a>

## UWidgetEditingProjectSettings::PostInitProperties

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 132 · prototype

```
UE_API void UWidgetEditingProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110645)

<a id="sym-1112261"></a>

## UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintTick

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 237 · prototype

```
UE_API bool UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintTick(const class UWidgetBlueprint * WidgetBlueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110634)

<a id="sym-1112262"></a>

## UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintPaint

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 238 · prototype

```
UE_API bool UWidgetEditingProjectSettings::CompilerOption_AllowBlueprintPaint(const class UWidgetBlueprint * WidgetBlueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110635)

<a id="sym-1112263"></a>

## UWidgetEditingProjectSettings::CompilerOption_PropertyBindingRule

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 239 · prototype

```
UE_API EPropertyBindingPermissionLevel UWidgetEditingProjectSettings::CompilerOption_PropertyBindingRule(const class UWidgetBlueprint * WidgetBlueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110636)

<a id="sym-1112264"></a>

## UWidgetEditingProjectSettings::CompilerOption_Rules

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 240 · prototype

```
UE_API TArray<UWidgetCompilerRule * > UWidgetEditingProjectSettings::CompilerOption_Rules(const class UWidgetBlueprint * WidgetBlueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110637)

<a id="sym-1112265"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteCategories

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 243 · prototype

```
UE_API FNamePermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteCategories()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110639)

Комментарий исходника

```
Get the permission list that controls which categories are exposed in config palette filtering
```

<a id="sym-1112266"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteCategories

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 244 · prototype

```
UE_API const FNamePermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteCategories() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110640)

<a id="sym-1112267"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteWidgets

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 247 · prototype

```
UE_API FPathPermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteWidgets()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110641)

Комментарий исходника

```
Get the permission list that controls which widgets are exposed in config palette filtering
```

<a id="sym-1112268"></a>

## UWidgetEditingProjectSettings::GetAllowedPaletteWidgets

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 248 · prototype

```
UE_API const FPathPermissionList & UWidgetEditingProjectSettings::GetAllowedPaletteWidgets() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110642)

<a id="sym-1112269"></a>

## UWidgetEditingProjectSettings::GetFirstCompilerOption

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 252 · function

```
ReturnType UWidgetEditingProjectSettings::GetFirstCompilerOption(const class UWidgetBlueprint * WidgetBlueprint,T FWidgetCompilerOptions::* OptionMember,ReturnType bDefaultValue) const
```

AST · строки 252–260

```
254 Объявляет — ReturnType bValue = bDefaultValue;
255 Вызывает GetCompilerOptionsForWidget(WidgetBlueprint, [&bValue, OptionMember](const FWidgetCompilerOptions& Options) { bValue = Options.*OptionMember; return true; })
259 Возвращает bValue
```

<a id="sym-1112270"></a>

## UWidgetEditingProjectSettings::GetFirstCompilerOption::__anonafbe392e0102

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 255 · function

```
UWidgetEditingProjectSettings::GetFirstCompilerOption::__anonafbe392e0102(const FWidgetCompilerOptions& Options)
```

Лямбда AST · строки 255–258

```
255 Захват лямбды — [&bValue, OptionMember]
256 Записывает в bValue значение Options.*OptionMember
257 Возвращает true
```

<a id="sym-1112271"></a>

## UWidgetEditingProjectSettings::GetCompilerOptionsForWidget

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 262 · prototype

```
UE_API void UWidgetEditingProjectSettings::GetCompilerOptionsForWidget(const class UWidgetBlueprint * WidgetBlueprint,TFunctionRef<bool (const FWidgetCompilerOptions &)> Operator) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110643)

<a id="sym-1112272"></a>

## UWidgetEditingProjectSettings::PerformUpgradeStepForVersion

Source/Editor/UMGEditor/Public/WidgetEditingProjectSettings.h, строка 265 · prototype

```
UE_API void UWidgetEditingProjectSettings::PerformUpgradeStepForVersion(int32 ForVersion)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110646)

<a id="sym-1112273"></a>

## FWidgetHandle::FWidgetHandle

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 19 · prototype

```
UE_API FWidgetHandle::FWidgetHandle(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111357)

<a id="sym-1112274"></a>

## FWidgetReference::FWidgetReference

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 33 · prototype

```
UE_API FWidgetReference::FWidgetReference()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111358)

<a id="sym-1112275"></a>

## FWidgetReference::IsValid

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 36 · prototype

```
UE_API bool FWidgetReference::IsValid() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111360)

Комментарий исходника

```
@returns true if both the template and the preview pointers are valid.
```

<a id="sym-1112276"></a>

## FWidgetReference::GetTemplate

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 39 · prototype

```
UE_API UWidget * FWidgetReference::GetTemplate() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111361)

Комментарий исходника

```
@returns The template widget.  This is the widget that is serialized to disk
```

<a id="sym-1112277"></a>

## FWidgetReference::GetPreview

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 42 · prototype

```
UE_API UWidget * FWidgetReference::GetPreview() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111362)

Комментарий исходника

```
@returns the preview widget.  This is the transient representation of the template.  Constantly being destroyed and recreated.  Do not cache this pointer.
```

<a id="sym-1112278"></a>

## FWidgetReference::GetPreviewSlate

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 45 · function

```
TSharedPtr<SWidget> FWidgetReference::GetPreviewSlate() const
```

AST · строки 45–53

```
47 Если ( IsValid() )
49   Возвращает GetPreview()->GetCachedWidget()
52 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1112279"></a>

## FWidgetReference::GetWidgetEditor

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 55 · function

```
TSharedPtr<FWidgetBlueprintEditor> FWidgetReference::GetWidgetEditor() const
```

Возвращает результат WidgetEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает WidgetEditor.Pin()
```

<a id="sym-1112280"></a>

## FWidgetReference::operator ==

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 58 · function

```
bool FWidgetReference::operator ==(const FWidgetReference & Other) const
```

AST · строки 58–66

```
60 Если ( TemplateHandle.IsValid() && Other.TemplateHandle.IsValid() )
62   Возвращает TemplateHandle->Widget.Get() == Other.TemplateHandle->Widget.Get()
65 Возвращает false
```

<a id="sym-1112281"></a>

## FWidgetReference::operator !=

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 69 · function

```
bool FWidgetReference::operator !=(const FWidgetReference & Other) const
```

AST · строки 69–72

```
71 Возвращает !operator==( Other )
```

<a id="sym-1112282"></a>

## FWidgetReference::FWidgetReference

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 75 · prototype

```
UE_API FWidgetReference::FWidgetReference(TSharedPtr<FWidgetBlueprintEditor> WidgetEditor,TSharedPtr<FWidgetHandle> TemplateHandle)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111359)

<a id="sym-1112283"></a>

## FWidgetReference::OnObjectsReplaced

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 77 · prototype

```
UE_API void FWidgetReference::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1112284"></a>

## GetTypeHash

Source/Editor/UMGEditor/Public/WidgetReference.h, строка 85 · function

```
uint32 GetTypeHash(const struct FWidgetReference & WidgetRef)
```

AST · строки 85–88

```
87 Возвращает ::GetTypeHash(reinterpret_cast<void*>( WidgetRef.GetTemplate() ))
```

<a id="sym-1112285"></a>

## FWidgetTemplate::FWidgetTemplate

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 29 · prototype

```
UE_API FWidgetTemplate::FWidgetTemplate()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110733)

Комментарий исходника

```
Constructor
```

<a id="sym-1112286"></a>

## FWidgetTemplate::~FWidgetTemplate

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 30 · prototype

```
FWidgetTemplate::~FWidgetTemplate()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112287"></a>

## FWidgetTemplate::GetCategory

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 33 · prototype

```
FText FWidgetTemplate::GetCategory() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112288"></a>

## FWidgetTemplate::Create

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 36 · prototype

```
UWidget * FWidgetTemplate::Create(class UWidgetTree * Tree)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112289"></a>

## FWidgetTemplate::GetIcon

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 39 · function

```
const FSlateBrush * FWidgetTemplate::GetIcon() const
```

AST · строки 39–43

```
41 Объявляет — static FSlateNoResource NullBrush;
42 Возвращает &NullBrush
```

<a id="sym-1112290"></a>

## FWidgetTemplate::GetToolTip

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 46 · prototype

```
TSharedRef<IToolTip> FWidgetTemplate::GetToolTip() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112291"></a>

## FWidgetTemplate::GetFilterStrings

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 49 · function

```
void FWidgetTemplate::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 49–49

```
49 Вызывает OutStrings.Add(Name.ToString())
```

<a id="sym-1112292"></a>

## FWidgetTemplate::OnDoubleClicked

Source/Editor/UMGEditor/Public/WidgetTemplate.h, строка 52 · function

```
FReply FWidgetTemplate::OnDoubleClicked()
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает FReply::Unhandled()
```

<a id="sym-1112293"></a>

## FUndoHistoryEditorModule::StartupModule

Source/Editor/UndoHistoryEditor/Private/UndoHistoryEditorModule.cpp, строка 22 · function

```
void FUndoHistoryEditorModule::StartupModule()
```

AST · строки 22–29

```
24 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(UndoHistoryTabName, FOnSpawnTab::CreateRaw(this, &FUndoHistoryEditorModule::HandleSpawnSettingsTab)) .SetDisplayName(NSLOCTEXT("FUndoHistoryModule", "UndoHistoryTabTitle", "Undo History")) .SetTooltipText(NSLOCTEXT("FUndoHistoryModule", "UndoHistoryTooltipText", "Open the Undo History tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "UndoHistory.TabIcon")) .SetAutoGenerateMenuEntry(false)
```

<a id="sym-1112294"></a>

## FUndoHistoryEditorModule::ShutdownModule

Source/Editor/UndoHistoryEditor/Private/UndoHistoryEditorModule.cpp, строка 31 · function

```
void FUndoHistoryEditorModule::ShutdownModule()
```

AST · строки 31–34

```
33 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(UndoHistoryTabName)
```

<a id="sym-1112295"></a>

## FUndoHistoryEditorModule::ExecuteOpenUndoHistory

Source/Editor/UndoHistoryEditor/Private/UndoHistoryEditorModule.cpp, строка 36 · function

```
void FUndoHistoryEditorModule::ExecuteOpenUndoHistory()
```

AST · строки 36–39

```
38 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(UndoHistoryTabName)
```

<a id="sym-1112296"></a>

## FUndoHistoryEditorModule::HandleSpawnSettingsTab

Source/Editor/UndoHistoryEditor/Private/UndoHistoryEditorModule.cpp, строка 44 · function

```
TSharedRef<SDockTab> FUndoHistoryEditorModule::HandleSpawnSettingsTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 44–52

```
46 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SUndoHistory) ];
51 Возвращает DockTab
```

<a id="sym-1112297"></a>

## IMPLEMENT_MODULE

Source/Editor/UndoHistoryEditor/Private/UndoHistoryEditorModule.cpp, строка 55 · prototype

```
IMPLEMENT_MODULE(FUndoHistoryEditorModule,UndoHistoryEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1112298"></a>

## SUndoHistory::FTransactionInfo::GetTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 24 · function

```
const FTransaction * SUndoHistory::FTransactionInfo::GetTransaction() const
```

Границы Ctags · строки 24–31

```
26 Если (GEditor && GEditor->Trans)
28   Возвращает GEditor->Trans->GetTransaction(QueueIndex)
30 Возвращает nullptr
```

<a id="sym-1112299"></a>

## SUndoHistory::Construct

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SUndoHistory::Construct(const FArguments & InArgs)
```

AST · строки 37–219

```
39 Записывает в LastActiveTransactionIndex значение INDEX_NONE
41 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(Splitter, SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(2.0f)) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 4.0f, 0.0f ) [ SNew( SImage ) .Image( FAppStyle::GetBrush( "LevelEditor.Tabs.Details" ) ) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("TransactionHistoryLabel", "Transactions")) ] ] + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4.0f, 1.0f)) [ SAssignNew(UndoListView, SListView<TSharedPtr<FTransactionInfo> >) .ListItemsSource(&UndoList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SUndoHistory::HandleUndoListGenerateRow) .OnMouseButtonDoubleClick(this, &SUndoHistory::HandleUndoListJumpToTransaction) .OnSelectionChanged(this, &SUndoHistory::HandleUndoListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("Title") .FillWidth(80.0f) + SHeaderRow::Column("UndoBarrierButton") .FixedWidth(50.0f) + SHeaderRow::Column("JumpToButton") .FixedWidth(50.0f) ) ] ] ] + SSplitter::Slot() .Value(0.4f) [ SNew(SVerticalBox) .Visibility(this, &SUndoHistory::HandleUndoHistoryDetailsVisibility) +SVerticalBox::Slot() .Padding(FMargin(2.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 4.0f, 0.0f ) [ SNew(SImage) .Image(FAppStyle::GetBrush( "LevelEditor.Tabs.Details" )) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("TransactionDetailsLabel", "Transaction Details")) ] ] +SVerticalBox::Slot() [ SAssignNew(UndoDetailsView, SUndoHistoryDetails) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .ToolTipText(LOCTEXT("UndoBufferFullToolTip", "The undo buffer has reached its maximum capacity, transactions will be deleted from the top.")) .Text(FText::FromString(FString(TEXT("\xf071 "))) /*fa-exclamation-triangle*/) .ColorAndOpacity(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Danger").Normal.TintColor) .Visibility(this, &SUndoHistory::HandleUndoWarningVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // Undo size SNew(STextBlock) .Text(this, &SUndoHistory::HandleUndoSizeTextBlockText) ] + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .HAlign(HAlign_Left) [ // Discard history button SAssignNew(DiscardButton, SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .OnClicked(this, &SUndoHistory::HandleDiscardHistoryButtonClicked) .ToolTipText(LOCTEXT("DiscardHistoryButtonToolTip", "Discard the Undo History.")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SComboButton) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .OnGetMenuContent(this, &SUndoHistory::GetViewButtonContent) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage).Image(FAppStyle::GetBrush("GenericViewButton")) ] ] ] ] ]
211 Вызывает ReloadUndoList()
213 Если (GEditor != nullptr && GEditor->Trans != nullptr)
215   Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
216   Вызывает TransBuffer->OnUndoBufferChanged().AddRaw(this, &SUndoHistory::OnUndoBufferChanged)
217   Вызывает TransBuffer->OnTransactionStateChanged().AddRaw(this, &SUndoHistory::OnTransactionStateChanged)
```

<a id="sym-1112300"></a>

## SUndoHistory::~SUndoHistory

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 222 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SUndoHistory::~SUndoHistory()
```

AST · строки 222–230

```
224 Если (GEditor != nullptr && GEditor->Trans != nullptr)
226   Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
227   Вызывает TransBuffer->OnUndoBufferChanged().RemoveAll(this)
228   Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
```

<a id="sym-1112301"></a>

## SUndoHistory::OnUndoBufferChanged

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 232 · function

```
void SUndoHistory::OnUndoBufferChanged()
```

AST · строки 232–239

```
234 Если (!IsEngineExitRequested())
236   Вызывает ReloadUndoList()
237   Вызывает SelectLastTransaction()
```

<a id="sym-1112302"></a>

## SUndoHistory::OnTransactionStateChanged

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 242 · function

```
void SUndoHistory::OnTransactionStateChanged(const FTransactionContext & TransactionContext,ETransactionStateEventType TransactionState)
```

AST · строки 242–248

```
244 Если (TransactionState == ETransactionStateEventType::TransactionFinalized)
246   Вызывает SelectLastTransaction()
```

<a id="sym-1112303"></a>

## SUndoHistory::Tick

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 250 · function

```
void SUndoHistory::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 250–268

```
253 Если (GEditor == nullptr || GEditor->Trans == nullptr)
255   Вызывает ReloadUndoList()
257 Иначе
257   Если (GEditor != nullptr && GEditor->Trans != nullptr)
260     Объявляет — int32 ActiveTransactionIndex = GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount() - 1;
262     Если (UndoList.IsValidIndex(ActiveTransactionIndex) && (ActiveTransactionIndex != LastActiveTransactionIndex))
264       Вызывает UndoListView->SetSelection(UndoList[ActiveTransactionIndex])
265       Записывает в LastActiveTransactionIndex значение ActiveTransactionIndex
```

<a id="sym-1112304"></a>

## SUndoHistory::ReloadUndoList

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 274 · function

```
void SUndoHistory::ReloadUndoList()
```

AST · строки 274–289

```
276 Вызывает UndoList.Empty()
278 Если ((GEditor == nullptr) || (GEditor->Trans == nullptr))
280   Завершает вызов без значения
283 Цикл — for (int32 QueueIndex = 0; QueueIndex < GEditor->Trans->GetQueueLength(); ++QueueIndex)
285   Вызывает UndoList.Add(MakeShared<FTransactionInfo>(QueueIndex))
288 Вызывает UndoListView->RequestListRefresh()
```

<a id="sym-1112305"></a>

## SUndoHistory::SelectLastTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 291 · function

```
void SUndoHistory::SelectLastTransaction()
```

AST · строки 291–311

```
293 Если (GEditor != nullptr && GEditor->Trans != nullptr)
295   Записывает в LastActiveTransactionIndex значение GEditor->Trans->GetQueueLength() - 1
296   Если (UndoList.IsValidIndex(LastActiveTransactionIndex))
298     Объявляет — const TSharedPtr<FTransactionInfo>& TransactionInfo = UndoList[LastActiveTransactionIndex];
299     Объявляет — const FTransaction* InnerTransaction = TransactionInfo.IsValid() ? TransactionInfo->GetTransaction() : nullptr;
300     Если (InnerTransaction)
302       Вызывает UndoListView->SetSelection(TransactionInfo)
303       Вызывает UndoDetailsView->SetSelectedTransaction(InnerTransaction->GetHistoricDiff())
306   Иначе
308     Вызывает UndoDetailsView->Reset()
```

<a id="sym-1112306"></a>

## SUndoHistory::HandleDiscardHistoryButtonClicked

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 317 · function

```
FReply SUndoHistory::HandleDiscardHistoryButtonClicked()
```

AST · строки 317–327

```
319 Если ((GEditor != nullptr) && (GEditor->Trans != nullptr))
321   Вызывает GEditor->Trans->Reset(LOCTEXT("DiscardHistoryReason", "Discard undo history."))
322   Вызывает ReloadUndoList()
323   Вызывает UndoDetailsView->Reset()
326 Возвращает FReply::Handled()
```

<a id="sym-1112307"></a>

## SUndoHistory::HandleUndoListGenerateRow

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 330 · function

```
TSharedRef<ITableRow> SUndoHistory::HandleUndoListGenerateRow(TSharedPtr<FTransactionInfo> TransactionInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 330–340

```
332 Возвращает SNew(SUndoHistoryTableRow, OwnerTable) .OnGotoTransactionClicked(this, &SUndoHistory::HandleGoToTransaction) .OnUndoBarrierButtonClicked(this, &SUndoHistory::HandleUndoBarrierButtonClicked) .IsApplied(this, &SUndoHistory::HandleUndoListRowIsApplied, TransactionInfo->QueueIndex) .IsCurrentUndoBarrier(this, &SUndoHistory::HandleIsCurrentUndoBarrier, TransactionInfo->QueueIndex) .IsLastTransactionIndex(this, &SUndoHistory::HandleIsLastTransactionIndex, TransactionInfo->QueueIndex) .QueueIndex(TransactionInfo->QueueIndex) .Transaction(TransactionInfo->GetTransaction())
```

<a id="sym-1112308"></a>

## SUndoHistory::HandleGoToTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 342 · function

```
void SUndoHistory::HandleGoToTransaction(const FGuid & TargetTransactionId)
```

AST · строки 342–357

```
344 Объявляет — TSharedPtr<FTransactionInfo>* Transaction = UndoList.FindByPredicate([TargetTransactionId](TSharedPtr<FTransactionInfo> TransactionInfo) { if (const FTransaction* InnerTransaction = TransactionInfo->GetTransaction()) { return InnerTransaction->GetId() == TargetTransactionId; } return false; });
353 Если (Transaction != nullptr)
355   Вызывает HandleUndoListJumpToTransaction(*Transaction)
```

<a id="sym-1112309"></a>

## SUndoHistory::HandleGoToTransaction::__anon7ad392550102

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 345 · function

```
SUndoHistory::HandleGoToTransaction::__anon7ad392550102(TSharedPtr<FTransactionInfo> TransactionInfo)
```

Лямбда AST · строки 345–351

```
344 Захват лямбды — [TargetTransactionId]
346 Если (const FTransaction* InnerTransaction = TransactionInfo->GetTransaction())
348   Возвращает InnerTransaction->GetId() == TargetTransactionId
350 Возвращает false
```

<a id="sym-1112310"></a>

## SUndoHistory::HandleIsCurrentUndoBarrier

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 359 · function

```
bool SUndoHistory::HandleIsCurrentUndoBarrier(int32 InQueueIndex) const
```

AST · строки 359–367

```
361 Если ((GEditor == nullptr) || (GEditor->Trans == nullptr))
363   Возвращает false
366 Возвращает InQueueIndex == GEditor->Trans->GetCurrentUndoBarrier() - 1
```

<a id="sym-1112311"></a>

## SUndoHistory::HandleIsLastTransactionIndex

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 369 · function

```
bool SUndoHistory::HandleIsLastTransactionIndex(int32 InQueueIndex) const
```

AST · строки 369–377

```
371 Если ((GEditor == nullptr) || (GEditor->Trans == nullptr))
373   Возвращает false
376 Возвращает InQueueIndex == (GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount() - 1)
```

<a id="sym-1112312"></a>

## SUndoHistory::HandleUndoBarrierButtonClicked

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 379 · function

```
void SUndoHistory::HandleUndoBarrierButtonClicked(int32 InQueueIndex)
```

AST · строки 379–389

```
381 Если (HandleIsCurrentUndoBarrier(InQueueIndex))
383   Вызывает GEditor->Trans->RemoveUndoBarrier()
385 Иначе
385   Если (HandleIsLastTransactionIndex(InQueueIndex))
387     Вызывает GEditor->Trans->SetUndoBarrier()
```

<a id="sym-1112313"></a>

## SUndoHistory::HandleUndoListRowIsApplied

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 391 · function

```
bool SUndoHistory::HandleUndoListRowIsApplied(int32 QueueIndex) const
```

AST · строки 391–399

```
393 Если ((GEditor == nullptr) || (GEditor->Trans == nullptr))
395   Возвращает false
398 Возвращает (QueueIndex < (GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount()))
```

<a id="sym-1112314"></a>

## SUndoHistory::HandleUndoListSelectionChanged

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 402 · function

```
void SUndoHistory::HandleUndoListSelectionChanged(TSharedPtr<FTransactionInfo> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 402–422

```
404 Если (!InItem.IsValid() || (GEditor == nullptr) || (GEditor->Trans == nullptr))
406   Завершает вызов без значения
409 Если (const FTransaction* InnerTransaction = InItem->GetTransaction())
411   Вызывает UndoDetailsView->SetSelectedTransaction(InnerTransaction->GetHistoricDiff())
414 Если (SelectInfo == ESelectInfo::OnMouseClick || SelectInfo == ESelectInfo::Direct)
417   Вызывает UndoListView->Private_SetItemSelection(InItem, true, false)
418   Вызывает UndoListView->RequestScrollIntoView(InItem)
```

<a id="sym-1112315"></a>

## SUndoHistory::HandleUndoListJumpToTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 424 · function

```
void SUndoHistory::HandleUndoListJumpToTransaction(TSharedPtr<FTransactionInfo> InItem)
```

AST · строки 424–472

```
426 Если (!InItem.IsValid() || (GEditor == nullptr) || (GEditor->Trans == nullptr))
428   Завершает вызов без значения
431 Записывает в LastActiveTransactionIndex значение GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount() - 1
433 Объявляет — const int32 RemainingUndoRedo = FMath::Abs(InItem->QueueIndex - LastActiveTransactionIndex);
435 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(RemainingUndoRedo), LOCTEXT("ReplayingTransactions", "Replaying Transactions..."));
436 Вызывает SlowTask.MakeDialogDelayed(0.5f)
438 Объявляет — const auto ProgressLambda = [&SlowTask](const int32 InTransactionIndex) { const FTransaction* Transaction = GEditor->Trans->GetTransaction(InTransactionIndex); if (Transaction) { SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("ReplayingTransactionFmt", "Replaying {0}"), Transaction->GetTitle())); } };
448 Цикл с условием — while (InItem->QueueIndex > LastActiveTransactionIndex)
450   Если (!GEditor->Trans->Redo())
452     Выходит из ближайшего цикла или switch — break;
455   Вызывает ProgressLambda(LastActiveTransactionIndex)
456   Операция — ++LastActiveTransactionIndex
459 Цикл с условием — while (InItem->QueueIndex < LastActiveTransactionIndex)
461   Если (!GEditor->Trans->Undo())
463     Выходит из ближайшего цикла или switch — break;
466   Вызывает ProgressLambda(LastActiveTransactionIndex)
467   Операция — --LastActiveTransactionIndex
470 Вызывает UndoListView->RequestScrollIntoView(InItem)
471 Вызывает UndoListView->SetSelection(InItem)
```

<a id="sym-1112316"></a>

## SUndoHistory::HandleUndoListJumpToTransaction::__anon7ad392550202

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 439 · function

```
SUndoHistory::HandleUndoListJumpToTransaction::__anon7ad392550202(const int32 InTransactionIndex)
```

Лямбда AST · строки 439–446

```
438 Захват лямбды — [&SlowTask]
440 Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(InTransactionIndex);
442 Если (Transaction)
444   Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("ReplayingTransactionFmt", "Replaying {0}"), Transaction->GetTitle()))
```

<a id="sym-1112317"></a>

## SUndoHistory::HandleUndoHistoryDetailsVisibility

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 475 · function

```
EVisibility SUndoHistory::HandleUndoHistoryDetailsVisibility() const
```

AST · строки 475–478

```
477 Возвращает IsShowingTransactionDetails() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1112318"></a>

## SUndoHistory::HandleUndoSizeTextBlockText

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 480 · function

```
FText SUndoHistory::HandleUndoSizeTextBlockText() const
```

AST · строки 480–488

```
482 Если ((GEditor == nullptr) || (GEditor->Trans == nullptr))
484   Возвращает FText::GetEmpty()
487 Возвращает FText::Format(LOCTEXT("TransactionCountF", "{0} {0}|plural(one=Transaction,other=Transactions) ({1})"), FText::AsNumber(UndoList.Num()), FText::AsMemory(GEditor->Trans->GetUndoSize()))
```

<a id="sym-1112319"></a>

## SUndoHistory::HandleUndoWarningVisibility

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 490 · function

```
EVisibility SUndoHistory::HandleUndoWarningVisibility() const
```

AST · строки 490–500

```
492 Если ((GEditor == nullptr) || (GEditor->Trans == nullptr))
494   Возвращает EVisibility::Collapsed
497 Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
499 Возвращает TransBuffer->GetUndoSize() > TransBuffer->MaxMemory ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1112320"></a>

## SUndoHistory::GetViewButtonContent

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 502 · function

```
TSharedRef<SWidget> SUndoHistory::GetViewButtonContent() const
```

AST · строки 502–524

```
504 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
506 Вызывает MenuBuilder.BeginSection("AssetThumbnails", LOCTEXT("ShowHeading", "Show"))
508 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleShowTransactionDetails", "Show transactions details."), LOCTEXT("ToggleShowTransactionDetailsToolTip", "When enabled, display additional information about transactions."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<SUndoHistory*>(this), &SUndoHistory::ToggleShowTransactionDetails), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SUndoHistory::IsShowingTransactionDetails) ), NAME_None, EUserInterfaceActionType::ToggleButton )
521 Вызывает MenuBuilder.EndSection()
523 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1112321"></a>

## SUndoHistory::ToggleShowTransactionDetails

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 527 · function

```
void SUndoHistory::ToggleShowTransactionDetails()
```

AST · строки 527–533

```
529 Объявляет — const bool bEnableFlag = !IsShowingTransactionDetails();
531 Объявляет — UUndoHistorySettings* Settings = GetMutableDefault<UUndoHistorySettings>();
532 Записывает в Settings->bShowTransactionDetails значение bEnableFlag
```

<a id="sym-1112322"></a>

## SUndoHistory::IsShowingTransactionDetails

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.cpp, строка 535 · function

```
bool SUndoHistory::IsShowingTransactionDetails() const
```

AST · строки 535–538

```
537 Возвращает GetDefault<UUndoHistorySettings>()->bShowTransactionDetails
```

<a id="sym-1112323"></a>

## SUndoHistory::FTransactionInfo::FTransactionInfo

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 28 · function

```
SUndoHistory::FTransactionInfo::FTransactionInfo(int32 InQueueIndex)
```

AST · строки 28–30

```
29 Инициализирует — : QueueIndex(InQueueIndex)
30 Пустое тело функции.
```

<a id="sym-1112324"></a>

## SUndoHistory::FTransactionInfo::GetTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 32 · prototype

```
const FTransaction * SUndoHistory::FTransactionInfo::GetTransaction() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112298)

<a id="sym-1112325"></a>

## SUndoHistory::SLATE_BEGIN_ARGS

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 37 · function

```
SUndoHistory::SLATE_BEGIN_ARGS(SUndoHistory)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1112326"></a>

## SUndoHistory::~SUndoHistory

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 40 · prototype

```
SLATE_END_ARGS () SUndoHistory::~SUndoHistory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1112327"></a>

## SUndoHistory::Construct

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 47 · prototype

```
void SUndoHistory::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-1112328"></a>

## SUndoHistory::Tick

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 50 · prototype

```
void SUndoHistory::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112303)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1112329"></a>

## SUndoHistory::ReloadUndoList

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 58 · prototype

```
void SUndoHistory::ReloadUndoList()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112304)

Комментарий исходника

```
Reloads the list of undo transactions.
```

<a id="sym-1112330"></a>

## SUndoHistory::OnUndoBufferChanged

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 59 · prototype

```
void SUndoHistory::OnUndoBufferChanged()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112301)

<a id="sym-1112331"></a>

## SUndoHistory::OnTransactionStateChanged

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 60 · prototype

```
void SUndoHistory::OnTransactionStateChanged(const FTransactionContext & TransactionContext,ETransactionStateEventType TransactionState)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112302)

<a id="sym-1112332"></a>

## SUndoHistory::SelectLastTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 65 · prototype

```
void SUndoHistory::SelectLastTransaction()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112305)

Комментарий исходника

```
Select the last transaction in the undo history.
```

<a id="sym-1112333"></a>

## SUndoHistory::HandleDiscardHistoryButtonClicked

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 68 · prototype

```
FReply SUndoHistory::HandleDiscardHistoryButtonClicked()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112306)

Комментарий исходника

```
Callback for clicking the 'Discard History' button.
```

<a id="sym-1112334"></a>

## SUndoHistory::HandleUndoListGenerateRow

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 71 · prototype

```
TSharedRef<ITableRow> SUndoHistory::HandleUndoListGenerateRow(TSharedPtr<FTransactionInfo> TransactionInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112307)

Комментарий исходника

```
Callback for generating a row widget for the message list view.
```

<a id="sym-1112335"></a>

## SUndoHistory::HandleGoToTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 74 · prototype

```
void SUndoHistory::HandleGoToTransaction(const FGuid & TargetTransactionId)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112308)

Комментарий исходника

```
Callback for when a user wants to jump to a certain transaction.
```

<a id="sym-1112336"></a>

## SUndoHistory::HandleIsCurrentUndoBarrier

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 77 · prototype

```
bool SUndoHistory::HandleIsCurrentUndoBarrier(int32 InQueueIndex) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112310)

Комментарий исходника

```
Callback for checking if the given index is the current undo barrier index.
```

<a id="sym-1112337"></a>

## SUndoHistory::HandleIsLastTransactionIndex

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 80 · prototype

```
bool SUndoHistory::HandleIsLastTransactionIndex(int32 InQueueIndex) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112311)

Комментарий исходника

```
Callback for checking if the given index is the last active transaction.
```

<a id="sym-1112338"></a>

## SUndoHistory::HandleUndoBarrierButtonClicked

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 83 · prototype

```
void SUndoHistory::HandleUndoBarrierButtonClicked(int32 InQueueIndex)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112312)

Комментарий исходника

```
Callback for when a user clicks to add or remove an undo barrier.
```

<a id="sym-1112339"></a>

## SUndoHistory::HandleUndoListRowIsApplied

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 86 · prototype

```
bool SUndoHistory::HandleUndoListRowIsApplied(int32 QueueIndex) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112313)

Комментарий исходника

```
Callback for checking whether the specified undo list row transaction is applied.
```

<a id="sym-1112340"></a>

## SUndoHistory::HandleUndoListSelectionChanged

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 89 · prototype

```
void SUndoHistory::HandleUndoListSelectionChanged(TSharedPtr<FTransactionInfo> TransactionInfo,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112314)

Комментарий исходника

```
Callback for selecting a message in the message list view.
```

<a id="sym-1112341"></a>

## SUndoHistory::HandleUndoSizeTextBlockText

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 92 · prototype

```
FText SUndoHistory::HandleUndoSizeTextBlockText() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112318)

Комментарий исходника

```
Callback for getting the undo size text.
```

<a id="sym-1112342"></a>

## SUndoHistory::HandleUndoWarningVisibility

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 95 · prototype

```
EVisibility SUndoHistory::HandleUndoWarningVisibility() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112319)

Комментарий исходника

```
Callback for getting the right undo size text color.
```

<a id="sym-1112343"></a>

## SUndoHistory::HandleUndoListJumpToTransaction

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 98 · prototype

```
void SUndoHistory::HandleUndoListJumpToTransaction(TSharedPtr<FTransactionInfo> InItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112315)

Комментарий исходника

```
Callback for clicking on a transaction to display details.
```

<a id="sym-1112344"></a>

## SUndoHistory::HandleUndoHistoryDetailsVisibility

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 101 · prototype

```
EVisibility SUndoHistory::HandleUndoHistoryDetailsVisibility() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112317)

Комментарий исходника

```
Callback to handle UndoHistoryDetails visibility.
```

<a id="sym-1112345"></a>

## SUndoHistory::GetViewButtonContent

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 104 · prototype

```
TSharedRef<SWidget> SUndoHistory::GetViewButtonContent() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112320)

Комментарий исходника

```
Callback for getting the view button's content.
```

<a id="sym-1112346"></a>

## SUndoHistory::ToggleShowTransactionDetails

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 107 · prototype

```
void SUndoHistory::ToggleShowTransactionDetails()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112321)

Комментарий исходника

```
Toggle visibility of the transaction details section.
```

<a id="sym-1112347"></a>

## SUndoHistory::IsShowingTransactionDetails

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistory.h, строка 110 · prototype

```
bool SUndoHistory::IsShowingTransactionDetails() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112322)

Комментарий исходника

```
Whether the transaction details section should be displayed.
```

<a id="sym-1112348"></a>

## SUndoHistoryTableRow::SLATE_BEGIN_ARGS

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 42 · function

```
SUndoHistoryTableRow::SLATE_BEGIN_ARGS(SUndoHistoryTableRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1112349"></a>

## SUndoHistoryTableRow::Construct

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 59 · function

```
void SUndoHistoryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 59–86

```
61 Записывает в IsApplied значение InArgs._IsApplied
62 Записывает в IsCurrentUndoBarrier значение InArgs._IsCurrentUndoBarrier
63 Записывает в IsLastTransactionIndex значение InArgs._IsLastTransactionIndex
64 Записывает в QueueIndex значение InArgs._QueueIndex
65 Записывает в OnGotoTransactionClicked значение InArgs._OnGotoTransactionClicked
66 Записывает в OnUndoBarrierButtonClicked значение InArgs._OnUndoBarrierButtonClicked
68 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
71 Объявляет — UObject* ContextObject = nullptr;
72 Если (InArgs._Transaction)
74   Записывает в TransactionId значение InArgs._Transaction->GetId()
75   Записывает в ContextObject значение InArgs._Transaction->GetContext().PrimaryObject
76   Записывает в Title значение InArgs._Transaction->GetTitle()
77   Записывает в Description значение InArgs._Transaction->GetDescription()
80 Если (ContextObject != nullptr)
82   Записывает в Title значение FText::Format(LOCTEXT("UndoHistoryTableRowTitleF", "{0} [{1}]"), InArgs._Transaction->GetTitle(), FText::FromString(ContextObject->GetFName().ToString()))
85 Вызывает SMultiColumnTableRow<TSharedPtr<int32> >::Construct(Args, InOwnerTableView)
```

<a id="sym-1112350"></a>

## SUndoHistoryTableRow::GenerateWidgetForColumn

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 91 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SUndoHistoryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 91–123

```
93 Если (ColumnName == "JumpToButton")
95   Возвращает SNew(SPositiveActionButton) .ToolTipText(LOCTEXT("JumpToTransactionTooltip", "Jump to this transaction")) .Icon(FAppStyle::GetBrush("Icons.CircleArrowRight")) .OnClicked_Lambda([this]() { OnGotoTransactionClicked.ExecuteIfBound(TransactionId); return FReply::Handled(); }) .Visibility_Lambda([this]() { return this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; })
101 Иначе
101   Если (ColumnName == "Title")
103     Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(Title) .ToolTipText(Description) .ColorAndOpacity(this, &SUndoHistoryTableRow::HandleTitleTextColorAndOpacity) ]
113   Иначе
113     Если (ColumnName == "UndoBarrierButton")
115       Возвращает SNew(SNegativeActionButton) .ToolTipText_Lambda( [this]() { if (IsCurrentUndoBarrier.Get()) { return LOCTEXT("RemoveUndoBarrierTooltip", "Remove Undo Barrier"); } return LOCTEXT("SetUndoBarrierTooltip", "Set Undo Barrier"); }) .Icon(FAppStyle::GetBrush("Icons.PlusCircle")) .OnClicked_Lambda([this]() { OnUndoBarrierButtonClicked.ExecuteIfBound(QueueIndex); return FReply::Handled(); }) .Visibility_Lambda([this]() { return (GEditor && (!GEditor->PlayWorld || GEditor->bIsSimulatingInEditor)) && this->IsHovered() && (IsCurrentUndoBarrier.Get() || IsLastTransactionIndex.Get()) ? EVisibility::Visible : EVisibility::Hidden; })
122 Возвращает SNullWidget::NullWidget
```

<a id="sym-1112351"></a>

## SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0102

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 98 · function

```
SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0102()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Вызывает OnGotoTransactionClicked.ExecuteIfBound(TransactionId)
98 Возвращает FReply::Handled()
```

<a id="sym-1112352"></a>

## SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0202

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 99 · function

```
SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0202()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1112353"></a>

## SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0302

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 116 · function

```
SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0302()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Если (IsCurrentUndoBarrier.Get())
116   Возвращает LOCTEXT("RemoveUndoBarrierTooltip", "Remove Undo Barrier")
116 Возвращает LOCTEXT("SetUndoBarrierTooltip", "Set Undo Barrier")
```

<a id="sym-1112354"></a>

## SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0402

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 118 · function

```
SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0402()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Вызывает OnUndoBarrierButtonClicked.ExecuteIfBound(QueueIndex)
118 Возвращает FReply::Handled()
```

<a id="sym-1112355"></a>

## SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0502

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 119 · function

```
SUndoHistoryTableRow::GenerateWidgetForColumn::__anond5890f1a0502()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Возвращает (GEditor && (!GEditor->PlayWorld || GEditor->bIsSimulatingInEditor)) && this->IsHovered() && (IsCurrentUndoBarrier.Get() || IsLastTransactionIndex.Get()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1112356"></a>

## SUndoHistoryTableRow::HandleTitleTextColorAndOpacity

Source/Editor/UndoHistoryEditor/Private/Widgets/SUndoHistoryTableRow.h, строка 129 · function

```
FSlateColor SUndoHistoryTableRow::HandleTitleTextColorAndOpacity() const
```

AST · строки 129–137

```
131 Если (IsApplied.Get())
133   Возвращает FSlateColor::UseForeground()
136 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-1112357"></a>

## IUndoHistoryEditorModule::Get

Source/Editor/UndoHistoryEditor/Public/IUndoHistoryEditorModule.h, строка 15 · function

```
IUndoHistoryEditorModule & IUndoHistoryEditorModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked<IUndoHistoryEditorModule>("UndoHistoryEditor")
```

<a id="sym-1112358"></a>

## IUndoHistoryEditorModule::ExecuteOpenUndoHistory

Source/Editor/UndoHistoryEditor/Public/IUndoHistoryEditorModule.h, строка 20 · prototype

```
void IUndoHistoryEditorModule::ExecuteOpenUndoHistory()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112359"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 26 · function

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FActorLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 26–29

```
28 Возвращает ELocatorFragmentEditorType::Absolute
```

<a id="sym-1112360"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 31 · function

```
bool UE::UniversalObjectLocator::FActorLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 31–57

```
33 Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag;
35 Если (DragOperation->IsOfType<FSceneOutlinerDragDropOp>())
37   Объявляет — FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(DragOperation.Get());
38   Записывает в ActorDrag значение SceneOutlinerOp->GetSubOp<FActorDragDropOp>()
40 Иначе
40   Если (DragOperation->IsOfType<FActorDragDropOp>())
42     Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(DragOperation)
45 Если (ActorDrag)
47   Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : ActorDrag->Actors)
49     Если (WeakActor.Get())
51       Возвращает true
56 Возвращает false
```

<a id="sym-1112361"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 59 · function

```
UObject * UE::UniversalObjectLocator::FActorLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 59–85

```
61 Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag;
63 Если (DragOperation->IsOfType<FSceneOutlinerDragDropOp>())
65   Объявляет — FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(DragOperation.Get());
66   Записывает в ActorDrag значение SceneOutlinerOp->GetSubOp<FActorDragDropOp>()
68 Иначе
68   Если (DragOperation->IsOfType<FActorDragDropOp>())
70     Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(DragOperation)
73 Если (ActorDrag)
75   Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : ActorDrag->Actors)
77     Если (AActor* Actor = WeakActor.Get())
79       Возвращает Actor
84 Возвращает nullptr
```

<a id="sym-1112362"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 87 · function

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FActorLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

AST · строки 87–111

```
89 Объявляет — AActor* InitialActor = GetActor(InParameters.Handle);
90 Объявляет — const bool bAllowClear = true;
91 Объявляет — const bool bAllowPickingLevelInstanceContent = true;
92 Объявляет — const bool bDontDisplayUseSelected = false;
93 Объявляет — const FOnActorSelected OnActorSelected = FOnActorSelected::CreateSP(this, &FActorLocatorEditor::OnSetActor, TWeakPtr<IFragmentEditorHandle>(InParameters.Handle));
94 Объявляет — const FOnShouldFilterActor OnShouldFilterActor = FOnShouldFilterActor::CreateLambda([](const AActor*){ return true; });
96 Возвращает SNew(SBox) .MinDesiredWidth(400.0f) .MaxDesiredWidth(400.0f) [ PropertyCustomizationHelpers::MakeActorPickerWithMenu( InitialActor, bAllowClear, bAllowPickingLevelInstanceContent, OnShouldFilterActor, OnActorSelected, FSimpleDelegate(), FSimpleDelegate(), bDontDisplayUseSelected) ]
```

<a id="sym-1112363"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::MakeEditUI::__anone4deb6c40102

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 94 · function

```
UE::UniversalObjectLocator::FActorLocatorEditor::MakeEditUI::__anone4deb6c40102(const AActor*)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает true
```

<a id="sym-1112364"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetActor

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 113 · function

```
AActor * UE::UniversalObjectLocator::FActorLocatorEditor::GetActor(TWeakPtr<IFragmentEditorHandle> InWeakHandle) const
```

AST · строки 113–125

```
115 Если (TSharedPtr<IFragmentEditorHandle> Handle = InWeakHandle.Pin())
117   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Handle->GetFragment();
118   Если (const FActorLocatorFragment* Payload = Fragment.GetPayloadAs(FActorLocatorFragment::FragmentType))
120     Возвращает Cast<AActor>(Payload->Path.ResolveObject())
124 Возвращает nullptr
```

<a id="sym-1112365"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 127 · function

```
FText UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 127–149

```
129 Если (InFragment != nullptr)
131   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FActorLocatorFragment::FragmentType)
132   Объявляет — const FActorLocatorFragment* Payload = InFragment->GetPayloadAs(FActorLocatorFragment::FragmentType);
133   Если (Payload)
135     Объявляет — const FString& SubPathString = Payload->Path.GetSubPathString();
136     Если (!SubPathString.IsEmpty())
138       Объявляет — FStringView LevelStringView, ActorStringView;
139       Вызывает UE::String::SplitLast(SubPathString, TEXT("."), LevelStringView, ActorStringView)
140       Если (!ActorStringView.IsEmpty())
142         Возвращает FText::FromStringView(ActorStringView)
148 Возвращает LOCTEXT("ExternalActorLocatorName", "Actor")
```

<a id="sym-1112366"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 151 · function

```
FText UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 151–165

```
153 Если (InFragment != nullptr)
155   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FActorLocatorFragment::FragmentType)
156   Объявляет — const FActorLocatorFragment* Payload = InFragment->GetPayloadAs(FActorLocatorFragment::FragmentType);
157   Если (Payload && Payload->Path.IsValid())
159     Объявляет — static const FTextFormat TextFormat(LOCTEXT("ExternalActorLocatorTooltipFormat", "A reference to actor {0}"));
160     Возвращает FText::Format(TextFormat, FText::FromString(Payload->Path.ToString()))
164 Возвращает LOCTEXT("ExternalActorLocatorTooltip", "An actor reference")
```

<a id="sym-1112367"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 167 · function

```
FSlateIcon UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 167–170

```
169 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Actor")
```

<a id="sym-1112368"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 172 · function

```
UClass * UE::UniversalObjectLocator::FActorLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 172–180

```
174 Если (UClass* Class = ILocatorFragmentEditor::ResolveClass(InFragment, InContext))
176   Возвращает Class
179 Возвращает AActor::StaticClass()
```

<a id="sym-1112369"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::OnSetActor

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 182 · function

```
void UE::UniversalObjectLocator::FActorLocatorEditor::OnSetActor(AActor * InActor,TWeakPtr<IFragmentEditorHandle> InWeakHandle)
```

AST · строки 182–194

```
184 Объявляет — TSharedPtr<IFragmentEditorHandle> Handle = InWeakHandle.Pin();
185 Если (!Handle)
187   Завершает вызов без значения
190 Объявляет — FUniversalObjectLocatorFragment NewFragment(FActorLocatorFragment::FragmentType);
191 Объявляет — FActorLocatorFragment* Payload = NewFragment.GetPayloadAs(FActorLocatorFragment::FragmentType);
192 Записывает в Payload->Path значение InActor
193 Вызывает Handle->SetValue(NewFragment)
```

<a id="sym-1112370"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.cpp, строка 196 · function

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FActorLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 196–200

```
198 Объявляет — FUniversalObjectLocatorFragment NewFragment(FActorLocatorFragment::FragmentType);
199 Возвращает NewFragment
```

<a id="sym-1112371"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 19 · prototype

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FActorLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112359)

<a id="sym-1112372"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 21 · prototype

```
bool UE::UniversalObjectLocator::FActorLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112360)

<a id="sym-1112373"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 23 · prototype

```
UObject * UE::UniversalObjectLocator::FActorLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112361)

<a id="sym-1112374"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 25 · prototype

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FActorLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112362)

<a id="sym-1112375"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 27 · prototype

```
FText UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112365)

<a id="sym-1112376"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 29 · prototype

```
FText UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112366)

<a id="sym-1112377"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 31 · prototype

```
FSlateIcon UE::UniversalObjectLocator::FActorLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112367)

<a id="sym-1112378"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 33 · prototype

```
UClass * UE::UniversalObjectLocator::FActorLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112368)

<a id="sym-1112379"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 35 · prototype

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FActorLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112370)

<a id="sym-1112380"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::GetActor

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 39 · prototype

```
AActor * UE::UniversalObjectLocator::FActorLocatorEditor::GetActor(TWeakPtr<IFragmentEditorHandle> InWeakHandle) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112364)

<a id="sym-1112381"></a>

## UE::UniversalObjectLocator::FActorLocatorEditor::OnSetActor

Source/Editor/UniversalObjectLocatorEditor/Private/ActorLocatorEditor.h, строка 41 · prototype

```
void UE::UniversalObjectLocator::FActorLocatorEditor::OnSetActor(AActor * InActor,TWeakPtr<IFragmentEditorHandle> InWeakHandle)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112369)

<a id="sym-1112382"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::SLATE_BEGIN_ARGS

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 30 · function

```
UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::SLATE_BEGIN_ARGS(SAnimInstanceLocatorEditorUI)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1112383"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::SLATE_END_ARGS

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 31 · function

```
UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::SLATE_END_ARGS()
```

Границы Ctags · строки 31–71

```
35 Записывает в WeakHandle значение InHandle
37 Объявляет — const bool bCloseAfterSelection = true;
38 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
40 Объявляет — FCanExecuteAction AlwaysExecute = FCanExecuteAction::CreateLambda([]{ return true; });
42 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Menu_AnimInstanceLabel", "Anim Instance"), LOCTEXT("Menu_AnimInstanceTooltip", "Bind to the Anim Instance on the selected component"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimInstanceLocatorEditorUI::ChangeType, EAnimInstanceLocatorFragmentType::AnimInstance), AlwaysExecute, FIsActionChecked::CreateSP(this, &SAnimInstanceLocatorEditorUI::CompareCurrentType, EAnimInstanceLocatorFragmentType::AnimInstance) ), NAME_None, EUserInterfaceActionType::RadioButton )
54 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Menu_PPAnimInstanceLabel", "Post Process Anim Instance"), LOCTEXT("Menu_PPAnimInstanceTooltip", "Bind to the Post Process Anim Instance on the selected component"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimInstanceLocatorEditorUI::ChangeType, EAnimInstanceLocatorFragmentType::PostProcessAnimInstance), AlwaysExecute, FIsActionChecked::CreateSP(this, &SAnimInstanceLocatorEditorUI::CompareCurrentType, EAnimInstanceLocatorFragmentType::PostProcessAnimInstance) ), NAME_None, EUserInterfaceActionType::RadioButton )
67 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1112384"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::SLATE_END_ARGS::__anond53ce4c50102

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 40 · function

```
UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::SLATE_END_ARGS::__anond53ce4c50102
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает true
```

<a id="sym-1112385"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::GetCurrentAnimInstanceTypeText

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 74 · function

```
FText UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::GetCurrentAnimInstanceTypeText() const
```

AST · строки 74–87

```
76 Объявляет — TOptional<EAnimInstanceLocatorFragmentType> CommonType = GetCurrentType();
77 Если (!CommonType)
79   Возвращает LOCTEXT("AnimInstanceMixedLabel", "None")
82 Если (CommonType.GetValue() == EAnimInstanceLocatorFragmentType::AnimInstance)
84   Возвращает LOCTEXT("AnimInstanceLabel", "Anim Instance")
86 Возвращает LOCTEXT("PostProcessAnimInstanceLabel", "Post Process Anim Instance")
```

<a id="sym-1112386"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::ChangeType

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 89 · function

```
void UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::ChangeType(EAnimInstanceLocatorFragmentType InType)
```

AST · строки 89–99

```
91 Объявляет — TSharedPtr<IFragmentEditorHandle> Handle = WeakHandle.Pin();
92 Если (Handle)
94   Объявляет — FUniversalObjectLocatorFragment Fragment(FAnimInstanceLocatorFragment::FragmentType);
95   Объявляет — FAnimInstanceLocatorFragment* Payload = Fragment.GetPayloadAs(FAnimInstanceLocatorFragment::FragmentType);
96   Записывает в Payload->Type значение InType
97   Вызывает Handle->SetValue(Fragment)
```

<a id="sym-1112387"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::CompareCurrentType

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 101 · function

```
bool UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::CompareCurrentType(EAnimInstanceLocatorFragmentType InType) const
```

AST · строки 101–105

```
103 Объявляет — TOptional<EAnimInstanceLocatorFragmentType> Type = GetCurrentType();
104 Возвращает Type.IsSet() && InType == Type.GetValue()
```

<a id="sym-1112388"></a>

## UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::GetCurrentType

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 107 · function

```
TOptional<EAnimInstanceLocatorFragmentType> UE::UniversalObjectLocator::SAnimInstanceLocatorEditorUI::GetCurrentType() const
```

AST · строки 107–122

```
109 Объявляет — TOptional<EAnimInstanceLocatorFragmentType> Type;
111 Объявляет — TSharedPtr<IFragmentEditorHandle> Handle = WeakHandle.Pin();
112 Если (Handle)
114   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Handle->GetFragment();
115   Если (const FAnimInstanceLocatorFragment* Payload = Fragment.GetPayloadAs(FAnimInstanceLocatorFragment::FragmentType))
117     Записывает в Type значение Payload->Type
121 Возвращает Type
```

<a id="sym-1112389"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 127 · function

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 127–130

```
129 Возвращает ELocatorFragmentEditorType::Relative
```

<a id="sym-1112390"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 132 · function

```
bool UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 132–158

```
134 Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag;
136 Если (DragOperation->IsOfType<FSceneOutlinerDragDropOp>())
138   Объявляет — FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(DragOperation.Get());
139   Записывает в ActorDrag значение SceneOutlinerOp->GetSubOp<FActorDragDropOp>()
141 Иначе
141   Если (DragOperation->IsOfType<FActorDragDropOp>())
143     Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(DragOperation)
146 Если (ActorDrag)
148   Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : ActorDrag->Actors)
150     Если (WeakActor.Get())
152       Возвращает true
157 Возвращает false
```

<a id="sym-1112391"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 160 · function

```
UObject * UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 160–186

```
162 Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag;
164 Если (DragOperation->IsOfType<FSceneOutlinerDragDropOp>())
166   Объявляет — FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(DragOperation.Get());
167   Записывает в ActorDrag значение SceneOutlinerOp->GetSubOp<FActorDragDropOp>()
169 Иначе
169   Если (DragOperation->IsOfType<FActorDragDropOp>())
171     Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(DragOperation)
174 Если (ActorDrag)
176   Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : ActorDrag->Actors)
178     Если (AActor* Actor = WeakActor.Get())
180       Возвращает Actor
185 Возвращает nullptr
```

<a id="sym-1112392"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 188 · function

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает результат SNew с аргументами SAnimInstanceLocatorEditorUI, InParameters.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает SNew(SAnimInstanceLocatorEditorUI, InParameters.Handle)
```

<a id="sym-1112393"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 193 · function

```
FText UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 193–212

```
195 Если (InFragment != nullptr)
197   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimInstanceLocatorFragment::FragmentType)
198   Объявляет — const FAnimInstanceLocatorFragment* AnimInstanceLocatorFragment = InFragment->GetPayloadAs(FAnimInstanceLocatorFragment::FragmentType);
199   Если (AnimInstanceLocatorFragment)
201     Если (AnimInstanceLocatorFragment->Type == EAnimInstanceLocatorFragmentType::AnimInstance)
203       Возвращает LOCTEXT("AnimInstanceLocatorLabel", "Anim Instance")
205     Иначе
207       Возвращает LOCTEXT("PostProcessInstanceLocatorLabel", "Post-process Anim Instance")
211 Возвращает LOCTEXT("AnimInstanceLocatorLabel", "Anim Instance")
```

<a id="sym-1112394"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 214 · function

```
FText UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 214–234

```
216 Если (InFragment != nullptr)
218   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimInstanceLocatorFragment::FragmentType)
219   Объявляет — const FAnimInstanceLocatorFragment* AnimInstanceLocatorFragment = InFragment->GetPayloadAs(FAnimInstanceLocatorFragment::FragmentType);
220   Если (AnimInstanceLocatorFragment)
222     Если (AnimInstanceLocatorFragment->Type == EAnimInstanceLocatorFragmentType::AnimInstance)
224       Возвращает LOCTEXT("AnimInstanceLocatorTooltip", "A reference to an Anim Instance")
226     Иначе
228       Возвращает LOCTEXT("PostProcessInstanceLocatorTooltip", "A reference to a Post-process Anim Instance")
233 Возвращает LOCTEXT("AnimInstanceLocatorTooltip", "A reference to an Anim Instance")
```

<a id="sym-1112395"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 236 · function

```
FSlateIcon UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 236–239

```
238 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimBlueprint")
```

<a id="sym-1112396"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 241 · function

```
UClass * UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 241–257

```
243 Если (UClass* Class = ILocatorFragmentEditor::ResolveClass(InFragment, InContext))
245   Возвращает Class
248 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InContext))
250   Если (SkeletalMeshComponent->AnimClass != nullptr)
252     Возвращает SkeletalMeshComponent->AnimClass
256 Возвращает UAnimInstance::StaticClass()
```

<a id="sym-1112397"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.cpp, строка 259 · function

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 259–263

```
261 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimInstanceLocatorFragment::FragmentType);
262 Возвращает NewFragment
```

<a id="sym-1112398"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 14 · prototype

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112389)

<a id="sym-1112399"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 16 · prototype

```
bool UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112390)

<a id="sym-1112400"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 18 · prototype

```
UObject * UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112391)

<a id="sym-1112401"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 20 · prototype

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112392)

<a id="sym-1112402"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 22 · prototype

```
FText UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112393)

<a id="sym-1112403"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 24 · prototype

```
FText UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112394)

<a id="sym-1112404"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 26 · prototype

```
FSlateIcon UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112395)

<a id="sym-1112405"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 28 · prototype

```
UClass * UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112396)

<a id="sym-1112406"></a>

## UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Private/AnimInstanceLocatorEditor.h, строка 30 · prototype

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FAnimInstanceLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112397)

<a id="sym-1112407"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 26 · function

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FAssetLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 26–29

```
28 Возвращает ELocatorFragmentEditorType::Absolute
```

<a id="sym-1112408"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 31 · function

```
bool UE::UniversalObjectLocator::FAssetLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 31–45

```
33 Объявляет — TSharedPtr<FAssetDragDropOp> ActorDrag;
35 Если (DragOperation->IsOfType<FAssetDragDropOp>())
37   Объявляет — TSharedPtr<FAssetDragDropOp> AssetDrag = StaticCastSharedPtr<FAssetDragDropOp>(DragOperation);
38   Если (AssetDrag->GetAssets().Num() == 1)
40     Возвращает true
44 Возвращает false
```

<a id="sym-1112409"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 47 · function

```
UObject * UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 47–61

```
49 Объявляет — TSharedPtr<FAssetDragDropOp> ActorDrag;
51 Если (DragOperation->IsOfType<FAssetDragDropOp>())
53   Объявляет — TSharedPtr<FAssetDragDropOp> AssetDrag = StaticCastSharedPtr<FAssetDragDropOp>(DragOperation);
54   Если (AssetDrag->GetAssets().Num() == 1)
56     Возвращает AssetDrag->GetAssets()[0].FastGetAsset(true)
60 Возвращает nullptr
```

<a id="sym-1112410"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 63 · function

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FAssetLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

AST · строки 63–90

```
65 Объявляет — FAssetData InitialAsset = GetAsset(InParameters.Handle);
66 Объявляет — const bool bAllowClear = true;
67 Объявляет — const bool bAllowCopyPaste = true;
68 Объявляет — const TArray<const UClass*> AllowedClasses = { UObject::StaticClass() };
69 Объявляет — const FOnShouldFilterAsset OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([](const FAssetData&){ return false; });
70 Объявляет — const FOnAssetSelected OnAssetSelected = FOnAssetSelected::CreateSP(this, &FAssetLocatorEditor::OnSetAsset, TWeakPtr<IFragmentEditorHandle>(InParameters.Handle));
72 Возвращает SNew(SBox) .MinDesiredWidth(400.0f) .MaxDesiredWidth(400.0f) [ PropertyCustomizationHelpers::MakeAssetPickerWithMenu( InitialAsset, bAllowClear, bAllowCopyPaste, AllowedClasses, TArray<const UClass*>(), TArray<UFactory*>(), OnShouldFilterAsset, OnAssetSelected, FSimpleDelegate(), nullptr, TArray<FAssetData>()) ]
```

<a id="sym-1112411"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::MakeEditUI::__anon1d2b762b0102

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 69 · function

```
UE::UniversalObjectLocator::FAssetLocatorEditor::MakeEditUI::__anon1d2b762b0102(const FAssetData&)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Возвращает false
```

<a id="sym-1112412"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetAsset

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 92 · function

```
FAssetData UE::UniversalObjectLocator::FAssetLocatorEditor::GetAsset(TWeakPtr<IFragmentEditorHandle> InWeakHandle) const
```

AST · строки 92–105

```
94 Если (TSharedPtr<IFragmentEditorHandle> Handle = InWeakHandle.Pin())
96   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Handle->GetFragment();
97   Если (const FAssetLocatorFragment* Payload = Fragment.GetPayloadAs(FAssetLocatorFragment::FragmentType))
99     Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
100     Возвращает AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(Payload->Path))
104 Возвращает FAssetData()
```

<a id="sym-1112413"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 107 · function

```
FText UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 107–120

```
109 Если (InFragment != nullptr)
111   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAssetLocatorFragment::FragmentType)
112   Объявляет — const FAssetLocatorFragment* Payload = InFragment->GetPayloadAs(FAssetLocatorFragment::FragmentType);
113   Если (Payload)
115     Возвращает FText::FromName(Payload->Path.GetAssetName())
119 Возвращает LOCTEXT("AssetLocatorName", "Asset")
```

<a id="sym-1112414"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 122 · function

```
FText UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 122–136

```
124 Если (InFragment != nullptr)
126   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAssetLocatorFragment::FragmentType)
127   Объявляет — const FAssetLocatorFragment* Payload = InFragment->GetPayloadAs(FAssetLocatorFragment::FragmentType);
128   Если (Payload)
130     Объявляет — static const FTextFormat TextFormat(LOCTEXT("AssetLocatorTooltipFormat", "A reference to asset {0}"));
131     Возвращает FText::Format(TextFormat, FText::FromString(Payload->Path.ToString()))
135 Возвращает LOCTEXT("AssetLocatorTooltip", "An asset reference")
```

<a id="sym-1112415"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 138 · function

```
FSlateIcon UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 138–153

```
140 Если (InFragment != nullptr)
142   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAssetLocatorFragment::FragmentType)
143   Объявляет — const FAssetLocatorFragment* Payload = InFragment->GetPayloadAs(FAssetLocatorFragment::FragmentType);
144   Если (Payload)
146     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
147     Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(Payload->Path));
148     Возвращает FSlateIconFinder::FindIconForClass(AssetData.GetClass())
152 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Object")
```

<a id="sym-1112416"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 155 · function

```
UClass * UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 155–163

```
157 Если (UClass* Class = ILocatorFragmentEditor::ResolveClass(InFragment, InContext))
159   Возвращает Class
162 Возвращает UObject::StaticClass()
```

<a id="sym-1112417"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::OnSetAsset

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 165 · function

```
void UE::UniversalObjectLocator::FAssetLocatorEditor::OnSetAsset(const FAssetData & InNewAsset,TWeakPtr<IFragmentEditorHandle> InWeakHandle)
```

AST · строки 165–177

```
167 Если (TSharedPtr<IFragmentEditorHandle> Handle = InWeakHandle.Pin())
170   Объявляет — UObject* Object = InNewAsset.FastGetAsset(true);
172   Объявляет — FUniversalObjectLocatorFragment NewFragment(FAssetLocatorFragment::FragmentType);
173   Объявляет — FAssetLocatorFragment* Payload = NewFragment.GetPayloadAs(FAssetLocatorFragment::FragmentType);
174   Записывает в Payload->Path значение FTopLevelAssetPath(Object)
175   Вызывает Handle->SetValue(NewFragment)
```

<a id="sym-1112418"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.cpp, строка 179 · function

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FAssetLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 179–183

```
181 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAssetLocatorFragment::FragmentType);
182 Возвращает NewFragment
```

<a id="sym-1112419"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 17 · prototype

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FAssetLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112407)

<a id="sym-1112420"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 19 · prototype

```
bool UE::UniversalObjectLocator::FAssetLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112408)

<a id="sym-1112421"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 21 · prototype

```
UObject * UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112409)

<a id="sym-1112422"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 23 · prototype

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FAssetLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112410)

<a id="sym-1112423"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 25 · prototype

```
FText UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112413)

<a id="sym-1112424"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 27 · prototype

```
FText UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112414)

<a id="sym-1112425"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 29 · prototype

```
FSlateIcon UE::UniversalObjectLocator::FAssetLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112415)

<a id="sym-1112426"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 31 · prototype

```
UClass * UE::UniversalObjectLocator::FAssetLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112416)

<a id="sym-1112427"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 33 · prototype

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FAssetLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112418)

<a id="sym-1112428"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::GetAsset

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 36 · prototype

```
FAssetData UE::UniversalObjectLocator::FAssetLocatorEditor::GetAsset(TWeakPtr<IFragmentEditorHandle> InWeakHandle) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112412)

<a id="sym-1112429"></a>

## UE::UniversalObjectLocator::FAssetLocatorEditor::OnSetAsset

Source/Editor/UniversalObjectLocatorEditor/Private/AssetLocatorEditor.h, строка 38 · prototype

```
void UE::UniversalObjectLocator::FAssetLocatorEditor::OnSetAsset(const FAssetData & InNewObject,TWeakPtr<IFragmentEditorHandle> InWeakHandle)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112417)

<a id="sym-1112430"></a>

## UE::UniversalObjectLocator::FFragmentItem::GetFragment

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 49 · function

```
const FUniversalObjectLocatorFragment & UE::UniversalObjectLocator::FFragmentItem::GetFragment() const
```

Границы Ctags · строки 49–60

```
51 Объявляет — static const FUniversalObjectLocatorFragment EmptyFragment;
53 Объявляет — const FUniversalObjectLocator* Value = GetLocatorValue();
54 Если (Value == nullptr || !Value->Fragments.IsValidIndex(FragmentIndex))
56   Возвращает EmptyFragment
59 Возвращает Value->Fragments[FragmentIndex]
```

<a id="sym-1112431"></a>

## UE::UniversalObjectLocator::FFragmentItem::GetContextClass

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 62 · function

```
const UClass * UE::UniversalObjectLocator::FFragmentItem::GetContextClass() const
```

Возвращает результат WeakContextClass.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает WeakContextClass.Get()
```

<a id="sym-1112432"></a>

## UE::UniversalObjectLocator::FFragmentItem::GetResolvedClass

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 67 · function

```
const UClass * UE::UniversalObjectLocator::FFragmentItem::GetResolvedClass() const
```

Возвращает результат WeakResolvedClass.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает WeakResolvedClass.Get()
```

<a id="sym-1112433"></a>

## UE::UniversalObjectLocator::FFragmentItem::SetValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 72 · function

```
void UE::UniversalObjectLocator::FFragmentItem::SetValue(const FUniversalObjectLocatorFragment & InNewValue)
```

AST · строки 72–99

```
74 Если (!IsFragmentValid())
76   Завершает вызов без значения
79 Объявляет — FScopedTransaction Transaction(LOCTEXT("EditLocatorFragmentTransaction", "Edit Locator Fragment"));
81 Вызывает PropertyHandle->NotifyPreChange()
83 Вызывает PropertyHandle->EnumerateRawData([this, &InNewValue](void* RawData, int32 Index, int32 Num){ FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData); if(Reference != nullptr && Reference->Fragments.IsValidIndex(FragmentIndex)) { Reference->Fragments[FragmentIndex] = InNewValue; } return true; })
92 Если (TSharedPtr<FUniversalObjectLocatorCustomization> Customization = WeakCustomization.Pin())
94   Вызывает Customization->TrimAbsoluteFragments()
97 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
98 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1112434"></a>

## UE::UniversalObjectLocator::FFragmentItem::SetValue::__anon59b7f0cd0102

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 83 · function

```
UE::UniversalObjectLocator::FFragmentItem::SetValue::__anon59b7f0cd0102(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 83–90

```
83 Захват лямбды — [this, &InNewValue]
84 Объявляет — FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData);
85 Если (Reference != nullptr && Reference->Fragments.IsValidIndex(FragmentIndex))
87   Записывает в Reference->Fragments[FragmentIndex] значение InNewValue
89 Возвращает true
```

<a id="sym-1112435"></a>

## UE::UniversalObjectLocator::FFragmentItem::IsFragmentValid

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 103 · function

```
bool UE::UniversalObjectLocator::FFragmentItem::IsFragmentValid() const
```

AST · строки 103–107

```
105 Объявляет — const FUniversalObjectLocator* Value = GetLocatorValue();
106 Возвращает Value != nullptr && Value->Fragments.IsValidIndex(FragmentIndex)
```

<a id="sym-1112436"></a>

## UE::UniversalObjectLocator::FFragmentItem::GetLocatorValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 110 · function

```
const FUniversalObjectLocator * UE::UniversalObjectLocator::FFragmentItem::GetLocatorValue() const
```

AST · строки 110–128

```
112 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
114   Возвращает nullptr
117 Объявляет — const FUniversalObjectLocator* Value = nullptr;
118 Вызывает PropertyHandle->EnumerateConstRawData( [&Value](const void* Data, int32 DataIndex, int32 Num) { Value = static_cast<const FUniversalObjectLocator*>(Data); // Instances whose owning object has gone away enumerate a null address, so keep looking for a valid one return Value == nullptr; } )
127 Возвращает Value
```

<a id="sym-1112437"></a>

## UE::UniversalObjectLocator::FFragmentItem::GetLocatorValue::__anon59b7f0cd0202

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 120 · function

```
UE::UniversalObjectLocator::FFragmentItem::GetLocatorValue::__anon59b7f0cd0202(const void* Data, int32 DataIndex, int32 Num)
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — [&Value]
121 Записывает в Value значение static_cast<const FUniversalObjectLocator*>(Data)
123 Возвращает Value == nullptr
```

<a id="sym-1112438"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::MakeInstance

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 156 · function

```
TSharedRef<IPropertyTypeCustomization> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::MakeInstance()
```

AST · строки 156–159

```
158 Возвращает MakeShared<FUniversalObjectLocatorCustomization>()
```

<a id="sym-1112439"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 161 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 161–280

```
163 Записывает в PropertyHandle значение StructPropertyHandle
164 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
166 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
168 Записывает в InitOptions.bShowHeaderRow значение false
171 Объявляет — FUniversalObjectLocatorEditorModule& EditorModule = FModuleManager::Get().LoadModuleChecked<FUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
173 Если (PropertyHandle->HasMetaData("LocatorContext"))
175   Объявляет — const FString& EditorContext = PropertyHandle->GetMetaData("LocatorContext");
176   Объявляет — FName EditorContextName(*EditorContext);
177   Если (const TSharedPtr<ILocatorFragmentEditorContext> FoundContext = EditorModule.LocatorEditorContexts.FindRef(EditorContextName))
179     Если (WeakContext.Get() == nullptr)
181       Записывает в WeakContext значение FoundContext->GetContext(PropertyHandle.ToSharedRef().Get())
182       Если (UObject* Context = WeakContext.Get())
184         Если (Context->IsA<UClass>())
186           Записывает в WeakContextClass значение Cast<UClass>(Context)
188         Иначе
190           Записывает в WeakContextClass значение Context->GetClass()
195     Перебор — for (TPair<FName, TSharedPtr<ILocatorFragmentEditor>> Pair : EditorModule.LocatorEditors)
197       Если (Pair.Value->IsAllowedInContext(EditorContextName) && FoundContext->IsFragmentAllowed(Pair.Key))
199         Вызывает ApplicableLocators.Add(Pair.Key, Pair.Value)
204 Иначе
206   Объявляет — TArray<FString> AllowedTypes;
207   Если (PropertyHandle->HasMetaData("AllowedLocators"))
209     Объявляет — const FString& AllowedLocatorsNames = PropertyHandle->GetMetaData("AllowedLocators");
210     Вызывает UE::String::ParseTokens(AllowedLocatorsNames, TEXT(','), [&AllowedTypes](FStringView InToken) { AllowedTypes.Add(FString(InToken)); }, UE::String::EParseTokensOptions::SkipEmpty | UE::String::EParseTokensOptions::Trim)
216   Перебор — for (TPair<FName, TSharedPtr<ILocatorFragmentEditor>> Pair : EditorModule.LocatorEditors)
218     Если ((AllowedTypes.Num() == 0 || AllowedTypes.Contains(Pair.Key.ToString())) && Pair.Value->IsAllowedInContext(NAME_None))
220       Вызывает ApplicableLocators.Add(Pair.Key, Pair.Value)
224   Объявляет — TArray<UObject*> OuterObjects;
225   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
226   Записывает в WeakContext значение OuterObjects.Num() ? OuterObjects[0] : nullptr
227   Записывает в WeakContextClass значение OuterObjects.Num() ? OuterObjects[0]->GetClass() : UObject::StaticClass()
230 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(400.0f) [ SAssignNew(RootWidget, SBorder) .ToolTipText_Lambda([this]() { FTextBuilder TextBuilder; TextBuilder.AppendLine(PropertyHandle->GetProperty()->GetDisplayNameText()); if(GetCachedData().PropertyValue.IsSet()) { TStringBuilder<256> StringBuilder; GetCachedData().PropertyValue.GetValue().ToString(StringBuilder); TextBuilder.AppendLine(FText::FromStringView(StringBuilder)); } else { TArray<UObject*> Objects; PropertyHandle->GetOuterObjects(Objects); if(Objects.Num() > 1) { TextBuilder.AppendLine(LOCTEXT("MultipleValues", "Multiple Values")); } else { TextBuilder.AppendLine(LOCTEXT("NoValues", "None")); } } return TextBuilder.ToText(); }) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton").ButtonStyle.Normal) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SAssignNew(WrapBox, SWrapBox) .UseAllottedSize(true) ] ]
274 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this]() { RequestRebuild(); }))
279 Вызывает RequestRebuild()
```

<a id="sym-1112440"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader::__anon59b7f0cd0302

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 211 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader::__anon59b7f0cd0302(FStringView InToken)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [&AllowedTypes]
212 Вызывает AllowedTypes.Add(FString(InToken))
```

<a id="sym-1112441"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader::__anon59b7f0cd0402

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 240 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader::__anon59b7f0cd0402()
```

Лямбда AST · строки 240–265

```
239 Захват лямбды — [this]
241 Объявляет — FTextBuilder TextBuilder;
242 Вызывает TextBuilder.AppendLine(PropertyHandle->GetProperty()->GetDisplayNameText())
244 Если (GetCachedData().PropertyValue.IsSet())
246   Объявляет — TStringBuilder<256> StringBuilder;
247   Вызывает GetCachedData().PropertyValue.GetValue().ToString(StringBuilder)
248   Вызывает TextBuilder.AppendLine(FText::FromStringView(StringBuilder))
250 Иначе
252   Объявляет — TArray<UObject*> Objects;
253   Вызывает PropertyHandle->GetOuterObjects(Objects)
254   Если (Objects.Num() > 1)
256     Вызывает TextBuilder.AppendLine(LOCTEXT("MultipleValues", "Multiple Values"))
258   Иначе
260     Вызывает TextBuilder.AppendLine(LOCTEXT("NoValues", "None"))
264 Возвращает TextBuilder.ToText()
```

<a id="sym-1112442"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader::__anon59b7f0cd0502

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 275 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader::__anon59b7f0cd0502()
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [this]
276 Вызывает RequestRebuild()
```

<a id="sym-1112443"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeChildren

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 282 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 282–291

```
284 Если (TSharedPtr<IDetailsView> DetailsView = StructBuilder.GetParentCategory().GetParentLayout().GetDetailsViewSharedPtr())
286   Вызывает DetailsView->OnFinishedChangingProperties().AddSPLambda(this, [this](const FPropertyChangedEvent&) { RequestRebuild(); })
```

<a id="sym-1112444"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeChildren::__anon59b7f0cd0602

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 287 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeChildren::__anon59b7f0cd0602(const FPropertyChangedEvent&)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает RequestRebuild()
```

<a id="sym-1112445"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RequestRebuild

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 293 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RequestRebuild()
```

AST · строки 293–306

```
295 Если (!bRebuildRequested)
297   Записывает в bRebuildRequested значение true
299   Вызывает RootWidget->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSPLambda(this, [this](double, float) { Rebuild(); bRebuildRequested = false; return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1112446"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RequestRebuild::__anon59b7f0cd0702

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 300 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RequestRebuild::__anon59b7f0cd0702(double, float)
```

Лямбда AST · строки 300–304

```
299 Захват лямбды — [this]
301 Вызывает Rebuild()
302 Записывает в bRebuildRequested значение false
303 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1112447"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::Rebuild

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 308 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::Rebuild()
```

AST · строки 308–457

```
310 Вызывает Fragments.Reset()
312 Объявляет — const FUniversalObjectLocator* CommonValue = GetCommonPropertyValue();
313 Если (CommonValue)
316   Объявляет — UClass* CurrentContextClass = WeakContextClass.Get();
317   Цикл — for(int32 FragmentIndex = 0; FragmentIndex < CommonValue->Fragments.Num(); ++FragmentIndex)
319     Объявляет — const FUniversalObjectLocatorFragment& Fragment = CommonValue->Fragments[FragmentIndex];
320     Объявляет — TSharedRef<FFragmentItem> NewItem = MakeShared<FFragmentItem>();
321     Записывает в NewItem->FragmentIndex значение FragmentIndex
322     Записывает в NewItem->FragmentType значение Fragment.GetFragmentTypeHandle()
323     Записывает в NewItem->LocatorEditorType значение Fragment.GetFragmentType() ? Fragment.GetFragmentType()->PrimaryEditorType : NAME_None
324     Записывает в NewItem->LocatorEditor значение ApplicableLocators.FindRef(NewItem->LocatorEditorType)
325     Записывает в NewItem->PropertyHandle значение PropertyHandle
326     Записывает в NewItem->WeakCustomization значение SharedThis(this)
327     Записывает в NewItem->bIsTail значение FragmentIndex == CommonValue->Fragments.Num() - 1
329     Записывает в NewItem->WeakContextClass значение CurrentContextClass
330     Если (NewItem->LocatorEditor.IsValid())
333       Объявляет — FUniversalObjectLocator PartialUol;
334       Цикл — for(int32 PartialFragmentIndex = 0; PartialFragmentIndex < FragmentIndex; ++PartialFragmentIndex)
336         Вызывает PartialUol.Fragments.Add(CommonValue->Fragments[PartialFragmentIndex])
339       Объявляет — FResolveResult Result = PartialUol.Resolve(FResolveParams(GetContext()));
340       Записывает в CurrentContextClass значение NewItem->LocatorEditor->ResolveClass(Fragment, Result.SyncGet().Object)
341       Записывает в NewItem->WeakResolvedClass значение CurrentContextClass
343     Иначе
345       Записывает в CurrentContextClass значение nullptr
348     Вызывает Fragments.Add(NewItem)
353 Вызывает CachedData.PropertyValue.Reset()
355 Вызывает WrapBox->ClearChildren()
357 Перебор — for(TSharedRef<FFragmentItem> FragmentItem : Fragments)
359   Объявляет — TWeakPtr<FFragmentItem> WeakFragmentItem = FragmentItem;
361   Операция — WrapBox->AddSlot() .Padding(0.0f, 0.0f, 1.0f, 0.0f) [ SNew(SDropTarget) .OnAllowDrop(this, &FUniversalObjectLocatorCustomization::HandleIsDragAllowed, WeakFragmentItem) .OnDropped(this, &FUniversalObjectLocatorCustomization::HandleDrop, WeakFragmentItem) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ToolTipText(LOCTEXT("SeperatorTooltip", "Edit this fragment")) .HasDownArrow(false) .OnGetMenuContent(this, &FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList, WeakFragmentItem) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronRight")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ToolTipText(this, &FUniversalObjectLocatorCustomization::GetFragmentTooltipText, WeakFragmentItem) .HasDownArrow(false) .OnGetMenuContent(this, &FUniversalObjectLocatorCustomization::GetFragmentTypeWidget, WeakFragmentItem) .ButtonContent() [ SNew(SBox) .MinDesiredHeight(16.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MaxDesiredWidth(16.0f) .MaxDesiredHeight(16.0f) [ SNew(SImage) .Image(this, &FUniversalObjectLocatorCustomization::GetFragmentIcon, WeakFragmentItem) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Text(this, &FUniversalObjectLocatorCustomization::GetFragmentText, WeakFragmentItem) ] ] ] ] ] ]
426 Операция — WrapBox->AddSlot() [ SNew(SDropTarget) .OnAllowDrop(this, &FUniversalObjectLocatorCustomization::HandleIsDragAllowed, TWeakPtr<FFragmentItem>()) .OnDropped(this, &FUniversalObjectLocatorCustomization::HandleDrop, TWeakPtr<FFragmentItem>()) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ToolTipText(LOCTEXT("SeperatorAddFragmentTooltip", "Add a fragment to this locator")) .HasDownArrow(false) .OnGetMenuContent(this, &FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList, TWeakPtr<FFragmentItem>()) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronRight")) ] ] ]
445 Объявляет — TArray<UObject*> Objects;
446 Вызывает PropertyHandle->GetOuterObjects(Objects)
447 Если (CommonValue == nullptr && Objects.Num() > 1)
449   Операция — WrapBox->AddSlot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) ]
```

<a id="sym-1112448"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::TrimAbsoluteFragments

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 459 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::TrimAbsoluteFragments()
```

AST · строки 459–485

```
463 Вызывает PropertyHandle->EnumerateRawData([this](void* RawData, int32 Index, int32 Num){ FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData); for(int32 FragmentIndex = 0; FragmentIndex < Reference->Fragments.Num(); ++FragmentIndex) { const FUniversalObjectLocatorFragment& Fragment = Reference->Fragments[FragmentIndex]; if(TSharedPtr<ILocatorFragmentEditor> LocatorEditor = ApplicableLocators.FindRef(Fragment.GetFragmentType()->PrimaryEditorType)) { if(LocatorEditor->GetLocatorFragmentEditorType() == ELocatorFragmentEditorType::Absolute) { if(FragmentIndex != 0) { // Absolute fragments always trim fragments before them Reference->Fragments.RemoveAt(0, FragmentIndex); break; } } } } return true; })
```

<a id="sym-1112449"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::TrimAbsoluteFragments::__anon59b7f0cd0802

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 463 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::TrimAbsoluteFragments::__anon59b7f0cd0802(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 463–484

```
463 Захват лямбды — [this]
464 Объявляет — FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData);
466 Цикл — for(int32 FragmentIndex = 0; FragmentIndex < Reference->Fragments.Num(); ++FragmentIndex)
468   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Reference->Fragments[FragmentIndex];
469   Если (TSharedPtr<ILocatorFragmentEditor> LocatorEditor = ApplicableLocators.FindRef(Fragment.GetFragmentType()->PrimaryEditorType))
471     Если (LocatorEditor->GetLocatorFragmentEditorType() == ELocatorFragmentEditorType::Absolute)
473       Если (FragmentIndex != 0)
476         Вызывает Reference->Fragments.RemoveAt(0, FragmentIndex)
477         Выходит из ближайшего цикла или switch — break;
483 Возвращает true
```

<a id="sym-1112450"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetSingleObject

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 487 · function

```
UObject * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetSingleObject() const
```

AST · строки 487–490

```
489 Возвращает GetCachedData().WeakObject.Get()
```

<a id="sym-1112451"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 492 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetValue(FUniversalObjectLocator && InNewValue)
```

AST · строки 492–515

```
494 Объявляет — FScopedTransaction Transaction(LOCTEXT("EditLocatorTransaction", "Edit Locator"));
496 Вызывает PropertyHandle->NotifyPreChange()
498 Вызывает PropertyHandle->EnumerateRawData([&InNewValue](void* RawData, int32 Index, int32 Num){ FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData); if (Index == Num-1) { *Reference = MoveTemp(InNewValue); } else { *Reference = InNewValue; } return true; })
511 Вызывает TrimAbsoluteFragments()
513 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
514 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1112452"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetValue::__anon59b7f0cd0902

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 498 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetValue::__anon59b7f0cd0902(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 498–509

```
498 Захват лямбды — [&InNewValue]
499 Объявляет — FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData);
500 Если (Index == Num-1)
502   Записывает в *Reference значение MoveTemp(InNewValue)
504 Иначе
506   Записывает в *Reference значение InNewValue
508 Возвращает true
```

<a id="sym-1112453"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetPathToObject

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 517 · function

```
FString UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetPathToObject() const
```

AST · строки 517–520

```
519 Возвращает GetCachedData().ObjectPath
```

<a id="sym-1112454"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetProperty

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 522 · function

```
TSharedPtr<IPropertyHandle> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetProperty() const
```

AST · строки 522–525

```
524 Возвращает PropertyHandle
```

<a id="sym-1112455"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 527 · function

```
TSharedRef<SWidget> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList(TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

AST · строки 527–624

```
529 Операция — struct FMenuData { TSharedPtr<ILocatorFragmentEditor> LocatorEditor; FText DisplayText; FText DisplayTooltip; FSlateIcon DisplayIcon; FName LocatorEditorType; }
538 Объявляет — TArray<FMenuData> MenuData;
540 Перебор — for (TPair<FName, TSharedPtr<ILocatorFragmentEditor>> Pair : ApplicableLocators)
542   Вызывает MenuData.Add(FMenuData{ Pair.Value, Pair.Value->GetDisplayText(), Pair.Value->GetDisplayTooltip(), Pair.Value->GetDisplayIcon(), Pair.Key })
551 Если (MenuData.Num() == 0)
554   Возвращает SNullWidget::NullWidget
557 Вызывает Algo::SortBy(MenuData, &FMenuData::DisplayText, FText::FSortPredicate(ETextComparisonLevel::Default))
559 Объявляет — const bool bCloseAfterSelection = true;
560 Объявляет — const bool bCloseSelfOnly = true;
561 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, nullptr, bCloseSelfOnly);
563 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
564 Если (FragmentItem.IsValid() && FragmentItem->FragmentIndex == 0)
566   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearFragmentsLabel", "Clear Fragments"), LOCTEXT("ClearFragmentsTooltip", "Remove all locator fragments"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FUniversalObjectLocatorCustomization::ClearFragments) ), NAME_None, EUserInterfaceActionType::Button )
578 Объявляет — const bool bIsTail = !FragmentItem.IsValid();
579 Если (!bIsTail)
581   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveFragmentLabel", "Remove Fragment"), LOCTEXT("RemoveFragmentTooltip", "Remove this locator fragment"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FUniversalObjectLocatorCustomization::RemoveFragment, InWeakFragmentItem) ), NAME_None, EUserInterfaceActionType::Button )
593 Объявляет — FCanExecuteAction AlwaysExecute = FCanExecuteAction::CreateLambda([]{ return true; });
595 Объявляет — const FText SectionLabel = bIsTail ? LOCTEXT("AddFragmentTypeHeader", "Add a new locator fragment") : LOCTEXT("ChangeFragmentTypeHeader", "Change this locator fragment type");
598 Вызывает MenuBuilder.BeginSection(NAME_None, SectionLabel)
599 Перебор — for (const FMenuData& Item : MenuData)
602   Объявляет — const bool bIsAfterFirstFragment = (FragmentItem.IsValid() && FragmentItem->FragmentIndex != 0) || (bIsTail && Fragments.Num() != 0);
603   Если (bIsAfterFirstFragment && Item.LocatorEditor->GetLocatorFragmentEditorType() == ELocatorFragmentEditorType::Absolute)
605     Переходит к следующей итерации — continue;
608   Вызывает MenuBuilder.AddMenuEntry( Item.DisplayText, Item.DisplayTooltip, Item.DisplayIcon, FUIAction( FExecuteAction::CreateSP(this, &FUniversalObjectLocatorCustomization::ChangeEditorType, TWeakPtr<ILocatorFragmentEditor>(Item.LocatorEditor), InWeakFragmentItem), AlwaysExecute, FIsActionChecked::CreateSP(this, &FUniversalObjectLocatorCustomization::CompareCurrentEditorType, TWeakPtr<ILocatorFragmentEditor>(Item.LocatorEditor), InWeakFragmentItem) ), NAME_None, bIsTail ? EUserInterfaceActionType::Button : EUserInterfaceActionType::RadioButton )
621 Вызывает MenuBuilder.EndSection()
623 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1112456"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList::__anon59b7f0cd0a02

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 593 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList::__anon59b7f0cd0a02
```

Лямбда AST · строки 593–593

```
593 Захват лямбды — []
593 Возвращает true
```

<a id="sym-1112457"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ChangeEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 626 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ChangeEditorType(TWeakPtr<ILocatorFragmentEditor> InNewLocatorEditor,TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

AST · строки 626–663

```
628 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
630 Объявляет — const FText TransactionText = !FragmentItem.IsValid() ? LOCTEXT("AddFragmentTransaction", "Add Locator Fragment") : LOCTEXT("ChangeLocatorFragmentTypeTransaction", "Change Locator Fragment Type");
633 Объявляет — FScopedTransaction Transaction(TransactionText);
635 Вызывает PropertyHandle->NotifyPreChange()
637 Вызывает PropertyHandle->EnumerateRawData( [InNewLocatorEditor, this, &FragmentItem](void* Data, int32 DataIndex, int32 Num) { if (TSharedPtr<ILocatorFragmentEditor> LocatorEditor = InNewLocatorEditor.Pin()) { FUniversalObjectLocator* Ref = static_cast<FUniversalObjectLocator*>(Data); if(FragmentItem.IsValid() && Ref->Fragments.IsValidIndex(FragmentItem->FragmentIndex)) { // Trim the remaining fragments beyond this one Ref->Fragments.RemoveAt(FragmentItem->FragmentIndex, Ref->Fragments.Num() - FragmentItem->FragmentIndex); Ref->AddFragment(LocatorEditor->MakeDefaultLocatorFragment()); } else { Ref->AddFragment(LocatorEditor->MakeDefaultLocatorFragment()); } } return true; } )
659 Вызывает TrimAbsoluteFragments()
661 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
662 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1112458"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ChangeEditorType::__anon59b7f0cd0b02

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 639 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ChangeEditorType::__anon59b7f0cd0b02(void* Data, int32 DataIndex, int32 Num)
```

Лямбда AST · строки 639–656

```
638 Захват лямбды — [InNewLocatorEditor, this, &FragmentItem]
640 Если (TSharedPtr<ILocatorFragmentEditor> LocatorEditor = InNewLocatorEditor.Pin())
642   Объявляет — FUniversalObjectLocator* Ref = static_cast<FUniversalObjectLocator*>(Data);
643   Если (FragmentItem.IsValid() && Ref->Fragments.IsValidIndex(FragmentItem->FragmentIndex))
646     Вызывает Ref->Fragments.RemoveAt(FragmentItem->FragmentIndex, Ref->Fragments.Num() - FragmentItem->FragmentIndex)
647     Вызывает Ref->AddFragment(LocatorEditor->MakeDefaultLocatorFragment())
649   Иначе
651     Вызывает Ref->AddFragment(LocatorEditor->MakeDefaultLocatorFragment())
655 Возвращает true
```

<a id="sym-1112459"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RemoveFragment

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 665 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RemoveFragment(TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

AST · строки 665–693

```
667 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
668 Если (!FragmentItem.IsValid())
670   Завершает вызов без значения
673 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveLocatorFragmentTransaction", "Remove Locator Fragment"));
675 Вызывает PropertyHandle->NotifyPreChange()
677 Вызывает PropertyHandle->EnumerateRawData( [this, &FragmentItem](void* Data, int32 DataIndex, int32 Num) { FUniversalObjectLocator* Ref = static_cast<FUniversalObjectLocator*>(Data); if(FragmentItem.IsValid() && Ref->Fragments.IsValidIndex(FragmentItem->FragmentIndex)) { Ref->Fragments.RemoveAt(FragmentItem->FragmentIndex); } return true; } )
689 Вызывает TrimAbsoluteFragments()
691 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
692 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1112460"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RemoveFragment::__anon59b7f0cd0c02

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 679 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RemoveFragment::__anon59b7f0cd0c02(void* Data, int32 DataIndex, int32 Num)
```

Лямбда AST · строки 679–686

```
678 Захват лямбды — [this, &FragmentItem]
680 Объявляет — FUniversalObjectLocator* Ref = static_cast<FUniversalObjectLocator*>(Data);
681 Если (FragmentItem.IsValid() && Ref->Fragments.IsValidIndex(FragmentItem->FragmentIndex))
683   Вызывает Ref->Fragments.RemoveAt(FragmentItem->FragmentIndex)
685 Возвращает true
```

<a id="sym-1112461"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ClearFragments

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 695 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ClearFragments()
```

AST · строки 695–712

```
697 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearLocatorFragmentsTransaction", "Clear Locator Fragments"));
699 Вызывает PropertyHandle->NotifyPreChange()
701 Вызывает PropertyHandle->EnumerateRawData( [this](void* Data, int32 DataIndex, int32 Num) { FUniversalObjectLocator* Ref = static_cast<FUniversalObjectLocator*>(Data); Ref->Reset(); return true; } )
710 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
711 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1112462"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ClearFragments::__anon59b7f0cd0d02

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 703 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ClearFragments::__anon59b7f0cd0d02(void* Data, int32 DataIndex, int32 Num)
```

Лямбда AST · строки 703–707

```
702 Захват лямбды — [this]
704 Объявляет — FUniversalObjectLocator* Ref = static_cast<FUniversalObjectLocator*>(Data);
705 Вызывает Ref->Reset()
706 Возвращает true
```

<a id="sym-1112463"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CompareCurrentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 714 · function

```
bool UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CompareCurrentEditorType(TWeakPtr<ILocatorFragmentEditor> InNewLocatorEditor,TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

AST · строки 714–723

```
716 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
717 Если (!FragmentItem.IsValid())
719   Возвращает false
722 Возвращает FragmentItem->LocatorEditor == InNewLocatorEditor.Pin()
```

<a id="sym-1112464"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentText

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 725 · function

```
FText UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentText(TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

AST · строки 725–758

```
727 Объявляет — const FText NoneText = LOCTEXT("NoValues", "None");
728 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
729 Если (!FragmentItem.IsValid())
731   Возвращает NoneText
734 Если (FragmentItem->DisplayText.IsSet())
736   Возвращает FragmentItem->DisplayText.GetValue()
739 Если (FragmentItem->LocatorEditor.IsValid())
741   Если (!FragmentItem->IsFragmentValid())
744     Возвращает NoneText
747   Записывает в FragmentItem->DisplayText значение FragmentItem->LocatorEditor->GetDisplayText(&FragmentItem->GetFragment())
748   Возвращает FragmentItem->DisplayText.GetValue()
751 Если (FragmentItem->LocatorEditorType != NAME_None)
753   Записывает в FragmentItem->DisplayText значение FText::FromName(FragmentItem->LocatorEditorType)
754   Возвращает FragmentItem->DisplayText.GetValue()
757 Возвращает NoneText
```

<a id="sym-1112465"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTooltipText

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 760 · function

```
FText UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTooltipText(TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

AST · строки 760–794

```
763 Объявляет — const FText NoneText = LOCTEXT("NoValues", "None");
764 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
765 Если (!FragmentItem.IsValid() || bRebuildRequested)
767   Возвращает NoneText
770 Если (FragmentItem->TooltipText.IsSet())
772   Возвращает FragmentItem->TooltipText.GetValue()
775 Если (FragmentItem->LocatorEditor.IsValid())
777   Если (!FragmentItem->IsFragmentValid())
780     Возвращает NoneText
783   Записывает в FragmentItem->TooltipText значение FragmentItem->LocatorEditor->GetDisplayTooltip(&FragmentItem->GetFragment())
784   Возвращает FragmentItem->TooltipText.GetValue()
787 Если (FragmentItem->LocatorEditorType != NAME_None)
789   Записывает в FragmentItem->TooltipText значение FText::FromName(FragmentItem->LocatorEditorType)
790   Возвращает FragmentItem->TooltipText.GetValue()
793 Возвращает NoneText
```

<a id="sym-1112466"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentIcon

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 796 · function

```
const FSlateBrush * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentIcon(TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

AST · строки 796–826

```
798 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
799 Если (!FragmentItem.IsValid())
801   Возвращает nullptr
804 Если (FragmentItem->Icon.IsSet())
806   Возвращает FragmentItem->Icon.GetValue()
809 Если (FragmentItem->LocatorEditorType != NAME_None)
811   Если (const TSharedPtr<ILocatorFragmentEditor>* FoundLocator = ApplicableLocators.Find(FragmentItem->LocatorEditorType))
813     Вызывает check(FoundLocator->IsValid())
814     Если (!FragmentItem->IsFragmentValid())
817       Возвращает nullptr
820     Записывает в FragmentItem->Icon значение FoundLocator->Get()->GetDisplayIcon(&FragmentItem->GetFragment()).GetIcon()
821     Возвращает FragmentItem->Icon.GetValue()
825 Возвращает nullptr
```

<a id="sym-1112467"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTypeWidget

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 828 · function

```
TSharedRef<SWidget> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTypeWidget(TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

AST · строки 828–853

```
830 Объявляет — TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin();
831 Если (!FragmentItem.IsValid())
833   Возвращает SNullWidget::NullWidget
836 Объявляет — FUniversalObjectLocatorEditorModule& Module = FModuleManager::Get().LoadModuleChecked<FUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
837 Объявляет — TSharedPtr<ILocatorFragmentEditor> LocatorEditor = ApplicableLocators.FindRef(FragmentItem->LocatorEditorType);
838 Если (LocatorEditor)
840   Объявляет — TSharedPtr<SWidget> EditUI = LocatorEditor->MakeEditUI({ SharedThis(const_cast<FUniversalObjectLocatorCustomization*>(this)), FragmentItem.ToSharedRef() });
841   Если (EditUI)
843     Возвращает SNew(SBox) .Padding(5.0f) [ EditUI.ToSharedRef() ]
852 Возвращает SNullWidget::NullWidget
```

<a id="sym-1112468"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleIsDragAllowed

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 855 · function

```
bool UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleIsDragAllowed(TSharedPtr<FDragDropOperation> InDragOperation,TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

AST · строки 855–878

```
857 Если (TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin())
860   Если (FragmentItem->LocatorEditor.IsValid() && FragmentItem->LocatorEditor->IsDragSupported(InDragOperation, nullptr))
862     Возвращает true
865 Иначе
868   Перебор — for (TPair<FName, TSharedPtr<ILocatorFragmentEditor>> Pair : ApplicableLocators)
870     Если (Pair.Value->IsDragSupported(InDragOperation, nullptr))
872       Возвращает true
877 Возвращает false
```

<a id="sym-1112469"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleDrop

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 880 · function

```
FReply UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleDrop(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

AST · строки 880–986

```
882 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = DragDropEvent.GetOperation();
884 Если (TSharedPtr<FFragmentItem> FragmentItem = InWeakFragmentItem.Pin())
886   Если (!FragmentItem->LocatorEditor.IsValid())
888     Возвращает FReply::Unhandled()
892   Объявляет — UObject* ResolvedObject = FragmentItem->LocatorEditor->ResolveDragOperation(DragOperation, nullptr);
893   Если (!ResolvedObject)
895     Возвращает FReply::Unhandled()
898   Объявляет — FScopedTransaction Transaction(LOCTEXT("EditLocatorTransaction", "Edit Locator"));
900   Вызывает PropertyHandle->NotifyPreChange()
902   Объявляет — TArray<void*> RawData;
903   Вызывает PropertyHandle->AccessRawData(RawData)
904   Перебор — for (void* Ptr : RawData)
906     Объявляет — FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(Ptr);
907     Если (Reference->Fragments.IsValidIndex(FragmentItem->FragmentIndex))
910       Вызывает Reference->Fragments.RemoveAt(FragmentItem->FragmentIndex, Reference->Fragments.Num() - FragmentItem->FragmentIndex)
913       Объявляет — UObject* Context = nullptr;
914       Если (Reference->Fragments.Num() > 0)
916         Объявляет — FResolveResult Result = Reference->Resolve(GetContext());
917         Объявляет — FResolveResultData ResultData = Result.SyncGet();
918         Записывает в Context значение ResultData.Object
920       Иначе
922         Записывает в Context значение GetContext()
924       Вызывает Reference->AddFragment(ResolvedObject, Context, nullptr)
928   Вызывает TrimAbsoluteFragments()
930   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
931   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
933   Возвращает FReply::Handled()
935 Иначе
938   Объявляет — UObject* ResolvedObject = nullptr;
940   Перебор — for (TPair<FName, TSharedPtr<ILocatorFragmentEditor>> Pair : ApplicableLocators)
942     Записывает в ResolvedObject значение Pair.Value->ResolveDragOperation(DragOperation, nullptr)
943     Если (ResolvedObject)
945       Выходит из ближайшего цикла или switch — break;
949   Если (!ResolvedObject)
951     Возвращает FReply::Unhandled()
954   Объявляет — FScopedTransaction Transaction(LOCTEXT("EditLocatorTransaction", "Edit Locator"));
956   Вызывает PropertyHandle->NotifyPreChange()
958   Объявляет — TArray<void*> RawData;
959   Вызывает PropertyHandle->AccessRawData(RawData)
960   Перебор — for (void* Ptr : RawData)
962     Объявляет — FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(Ptr);
965     Объявляет — UObject* Context = nullptr;
966     Если (Reference->Fragments.Num() > 0)
968       Объявляет — FResolveResult Result = Reference->Resolve(GetContext());
969       Объявляет — FResolveResultData ResultData = Result.SyncGet();
970       Записывает в Context значение ResultData.Object
972     Иначе
974       Записывает в Context значение GetContext()
976     Вызывает Reference->AddFragment(ResolvedObject, Context, nullptr)
979   Вызывает TrimAbsoluteFragments()
981   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
982   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
984   Возвращает FReply::Handled()
```

<a id="sym-1112470"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetActor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 988 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetActor(AActor * NewObject)
```

AST · строки 988–999

```
990 Объявляет — FUniversalObjectLocator NewRef(NewObject);
992 Объявляет — TArray<void*> RawData;
993 Вызывает PropertyHandle->AccessRawData(RawData)
994 Перебор — for (void* Ptr : RawData)
996   Объявляет — FUniversalObjectLocator* Reference = static_cast<FUniversalObjectLocator*>(RawData[0]);
997   Записывает в *Reference значение NewRef
```

<a id="sym-1112471"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 1001 · function

```
FUniversalObjectLocator * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue()
```

AST · строки 1001–1005

```
1003 Объявляет — const FUniversalObjectLocator* ConstValue = static_cast<const FUniversalObjectLocatorCustomization*>(this)->GetCommonPropertyValue();
1004 Возвращает const_cast<FUniversalObjectLocator*>(ConstValue)
```

<a id="sym-1112472"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 1007 · function

```
const FUniversalObjectLocator * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue() const
```

AST · строки 1007–1027

```
1009 Объявляет — TOptional<const FUniversalObjectLocator*> CommonValue;
1010 Вызывает PropertyHandle->EnumerateConstRawData( [&CommonValue](const void* Data, int32 DataIndex, int32 Num) { if(!CommonValue.IsSet() && Data != nullptr) { CommonValue = static_cast<const FUniversalObjectLocator*>(Data); } else if(Data == nullptr || *CommonValue.GetValue() != *static_cast<const FUniversalObjectLocator*>(Data)) { CommonValue = nullptr; return false; } return true; } )
1026 Возвращает CommonValue.Get(nullptr)
```

<a id="sym-1112473"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue::__anon59b7f0cd0e02

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 1012 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue::__anon59b7f0cd0e02(const void* Data, int32 DataIndex, int32 Num)
```

Лямбда AST · строки 1012–1023

```
1011 Захват лямбды — [&CommonValue]
1013 Если (!CommonValue.IsSet() && Data != nullptr)
1015   Записывает в CommonValue значение static_cast<const FUniversalObjectLocator*>(Data)
1017 Иначе
1017   Если (Data == nullptr || *CommonValue.GetValue() != *static_cast<const FUniversalObjectLocator*>(Data))
1019     Записывает в CommonValue значение nullptr
1020     Возвращает false
1022 Возвращает true
```

<a id="sym-1112474"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCachedData

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.cpp, строка 1029 · function

```
const FUniversalObjectLocatorCustomization::FCachedData & UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCachedData() const
```

Границы Ctags · строки 1029–1071

```
1031 Объявляет — bool bNeedsUpdate = false;
1032 Если (!CachedData.PropertyValue.IsSet())
1034   Если (const FUniversalObjectLocator* CommonValue = GetCommonPropertyValue())
1036     Если (!CachedData.PropertyValue.IsSet() || *CommonValue != CachedData.PropertyValue.GetValue())
1038       Записывает в CachedData.PropertyValue значение *CommonValue
1039       Записывает в bNeedsUpdate значение true
1042   Иначе
1042     Если (CachedData.PropertyValue.IsSet())
1044       Вызывает CachedData.PropertyValue.Reset()
1045       Записывает в bNeedsUpdate значение true
1049 Если (bNeedsUpdate)
1051   Если (CachedData.PropertyValue.IsSet())
1053     Записывает в CachedData.WeakObject значение CachedData.PropertyValue->SyncFind()
1055   Иначе
1057     Записывает в CachedData.WeakObject значение nullptr
1060   Если (UObject* Resolved = CachedData.WeakObject.Get())
1062     Записывает в CachedData.ObjectPath значение FSoftObjectPath(Resolved).ToString()
1064   Иначе
1066     Вызывает CachedData.ObjectPath.Empty()
1070 Возвращает CachedData
```

<a id="sym-1112475"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::MakeInstance

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 41 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112438)

<a id="sym-1112476"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 43 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112439)

<a id="sym-1112477"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeChildren

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 44 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112443)

<a id="sym-1112478"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetContext

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 46 · function

```
UObject * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetContext() const
```

Возвращает результат WeakContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает WeakContext.Get()
```

<a id="sym-1112479"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetSingleObject

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 47 · prototype

```
UObject * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetSingleObject() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112450)

<a id="sym-1112480"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetPathToObject

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 48 · prototype

```
FString UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetPathToObject() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112453)

<a id="sym-1112481"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 49 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetValue(FUniversalObjectLocator && InNewValue)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112451)

<a id="sym-1112482"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetProperty

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 50 · prototype

```
TSharedPtr<IPropertyHandle> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetProperty() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112454)

<a id="sym-1112483"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::PostUndo

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 63 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::PostUndo(bool bSuccess)
```

Передаёт управление Rebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает Rebuild()
```

<a id="sym-1112484"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::PostRedo

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 64 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::PostRedo(bool bSuccess)
```

Передаёт управление Rebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает Rebuild()
```

<a id="sym-1112485"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RequestRebuild

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 66 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RequestRebuild()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112445)

<a id="sym-1112486"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::Rebuild

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 67 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::Rebuild()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112447)

<a id="sym-1112487"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::TrimAbsoluteFragments

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 69 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::TrimAbsoluteFragments()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112448)

<a id="sym-1112488"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 71 · prototype

```
TSharedRef<SWidget> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetUserExposedFragmentTypeList(TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112455)

<a id="sym-1112489"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentText

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 72 · prototype

```
FText UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentText(TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112464)

<a id="sym-1112490"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTooltipText

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 73 · prototype

```
FText UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTooltipText(TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112465)

<a id="sym-1112491"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentIcon

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 74 · prototype

```
const FSlateBrush * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentIcon(TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112466)

<a id="sym-1112492"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTypeWidget

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 76 · prototype

```
TSharedRef<SWidget> UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetFragmentTypeWidget(TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112467)

<a id="sym-1112493"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleIsDragAllowed

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 78 · prototype

```
bool UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleIsDragAllowed(TSharedPtr<FDragDropOperation> InDragOperation,TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112468)

<a id="sym-1112494"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleDrop

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 79 · prototype

```
FReply UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::HandleDrop(const FGeometry & InGeometry,const FDragDropEvent & InDropEvent,TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112469)

<a id="sym-1112495"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetActor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 81 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::SetActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112470)

<a id="sym-1112496"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCachedData

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 83 · prototype

```
const FCachedData & UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCachedData() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 489](symbols-1113.md#sym-1112450) · [строка 519](symbols-1113.md#sym-1112453)

<a id="sym-1112497"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 85 · prototype

```
FUniversalObjectLocator * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112471)

<a id="sym-1112498"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 86 · prototype

```
const FUniversalObjectLocator * UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::GetCommonPropertyValue() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112472)

<a id="sym-1112499"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ChangeEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 88 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ChangeEditorType(TWeakPtr<ILocatorFragmentEditor> InNewLocatorEditor,TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112457)

<a id="sym-1112500"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CompareCurrentEditorType

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 89 · prototype

```
bool UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::CompareCurrentEditorType(TWeakPtr<ILocatorFragmentEditor> InNewLocatorEditor,TWeakPtr<FFragmentItem> InWeakFragmentItem) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112463)

<a id="sym-1112501"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RemoveFragment

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 91 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::RemoveFragment(TWeakPtr<FFragmentItem> InWeakFragmentItem)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112459)

<a id="sym-1112502"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ClearFragments

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorCustomization.h, строка 92 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::ClearFragments()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112461)

<a id="sym-1112503"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditor.cpp, строка 8 · function

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

AST с фрагментами · строки 8–13

```
10 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MakeEditUI(InParameters.Customization);
12 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1112504"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeDefaultLocator

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditor.cpp, строка 15 · function

```
FUniversalObjectLocator UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeDefaultLocator() const
```

Возвращает результат FUniversalObjectLocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FUniversalObjectLocator()
```

<a id="sym-1112505"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditor.cpp, строка 20 · function

```
UClass * UE::UniversalObjectLocator::ILocatorFragmentEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 20–25

```
22 Объявляет — const FResolveParams ResolveParams(InContext);
23 Объявляет — UObject* Object = InFragment.Resolve(ResolveParams).SyncGet().Object;
24 Возвращает Object != nullptr ? Object->GetClass() : nullptr
```

<a id="sym-1112506"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::StartupModule

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 19 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::StartupModule()
```

AST · строки 19–33

```
21 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
22 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("UniversalObjectLocator", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::UniversalObjectLocator::FUniversalObjectLocatorCustomization::MakeInstance))
26 Вызывает RegisterLocatorEditor("Actor", MakeShared<FActorLocatorEditor>())
27 Вызывает RegisterLocatorEditor("AnimInstance", MakeShared<FAnimInstanceLocatorEditor>())
28 Вызывает RegisterLocatorEditor("Asset", MakeShared<FAssetLocatorEditor>())
31 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
32 Вызывает MessageLogModule.RegisterLogListing("UOL", NSLOCTEXT("UOL", "UOLMessageLabel", "Universal Object Locator"))
```

<a id="sym-1112507"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::ShutdownModule

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 35 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::ShutdownModule()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1112508"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 39 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterLocatorEditor(FName Name,TSharedPtr<ILocatorFragmentEditor> LocatorEditor)
```

Передаёт управление LocatorEditors.Add с аргументами Name, LocatorEditor. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает LocatorEditors.Add(Name, LocatorEditor)
```

<a id="sym-1112509"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 44 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterLocatorEditor(FName Name)
```

Передаёт управление LocatorEditors.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает LocatorEditors.Remove(Name)
```

<a id="sym-1112510"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::FindLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 49 · function

```
TSharedPtr<ILocatorFragmentEditor> UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::FindLocatorEditor(FName Name)
```

Возвращает результат LocatorEditors.FindRef с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LocatorEditors.FindRef(Name)
```

<a id="sym-1112511"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterEditorContext

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 54 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterEditorContext(FName Name,TSharedPtr<ILocatorFragmentEditorContext> LocatorEditorContext)
```

Передаёт управление LocatorEditorContexts.Add с аргументами Name, LocatorEditorContext. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает LocatorEditorContexts.Add(Name, LocatorEditorContext)
```

<a id="sym-1112512"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterEditorContext

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 59 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterEditorContext(FName Name)
```

Передаёт управление LocatorEditorContexts.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает LocatorEditorContexts.Remove(Name)
```

<a id="sym-1112513"></a>

## IMPLEMENT_MODULE

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.cpp, строка 66 · prototype

```
IMPLEMENT_MODULE(UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule,UniversalObjectLocatorEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1112514"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::StartupModule

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 21 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112506)

<a id="sym-1112515"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::ShutdownModule

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 23 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1113.md#sym-1112507)

<a id="sym-1112516"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 25 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterLocatorEditor(FName LocatorName,TSharedPtr<ILocatorFragmentEditor> LocatorEditor)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112508)

<a id="sym-1112517"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 27 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterLocatorEditor(FName LocatorName)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112509)

<a id="sym-1112518"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::FindLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 29 · prototype

```
TSharedPtr<ILocatorFragmentEditor> UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::FindLocatorEditor(FName Name)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112510)

<a id="sym-1112519"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterEditorContext

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 31 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::RegisterEditorContext(FName Name,TSharedPtr<ILocatorFragmentEditorContext> LocatorEditorContext)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112511)

<a id="sym-1112520"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterEditorContext

Source/Editor/UniversalObjectLocatorEditor/Private/UniversalObjectLocatorEditorModule.h, строка 33 · prototype

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorEditorModule::UnregisterEditorContext(FName Name)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112512)

<a id="sym-1112521"></a>

## UE::UniversalObjectLocator::IFragmentEditorHandle::~IFragmentEditorHandle

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 20 · prototype

```
UE::UniversalObjectLocator::IFragmentEditorHandle::~IFragmentEditorHandle()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112522"></a>

## UE::UniversalObjectLocator::IFragmentEditorHandle::GetFragment

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 23 · prototype

```
const FUniversalObjectLocatorFragment & UE::UniversalObjectLocator::IFragmentEditorHandle::GetFragment() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112523"></a>

## UE::UniversalObjectLocator::IFragmentEditorHandle::GetContextClass

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 26 · prototype

```
const UClass * UE::UniversalObjectLocator::IFragmentEditorHandle::GetContextClass() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112524"></a>

## UE::UniversalObjectLocator::IFragmentEditorHandle::GetResolvedClass

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 29 · prototype

```
const UClass * UE::UniversalObjectLocator::IFragmentEditorHandle::GetResolvedClass() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112525"></a>

## UE::UniversalObjectLocator::IFragmentEditorHandle::SetValue

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 32 · prototype

```
void UE::UniversalObjectLocator::IFragmentEditorHandle::SetValue(const FUniversalObjectLocatorFragment & InNewValue)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112526"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::~IUniversalObjectLocatorCustomization

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 38 · prototype

```
UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::~IUniversalObjectLocatorCustomization()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112527"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetContext

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 40 · prototype

```
UObject * UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetContext() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112528"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetSingleObject

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 41 · prototype

```
UObject * UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetSingleObject() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112529"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetPathToObject

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 42 · prototype

```
FString UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetPathToObject() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112530"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::SetValue

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 43 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::SetValue(FUniversalObjectLocator && InNewValue)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112531"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetProperty

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorCustomization.h, строка 45 · prototype

```
TSharedPtr<IPropertyHandle> UE::UniversalObjectLocator::IUniversalObjectLocatorCustomization::GetProperty() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112532"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::RegisterLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorEditorModule.h, строка 23 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::RegisterLocatorEditor(FName Name,TSharedPtr<ILocatorFragmentEditor> LocatorEditor)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112533"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::UnregisterLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorEditorModule.h, строка 27 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::UnregisterLocatorEditor(FName Name)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112534"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::FindLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorEditorModule.h, строка 31 · prototype

```
TSharedPtr<ILocatorFragmentEditor> UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::FindLocatorEditor(FName Name)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112535"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::RegisterEditorContext

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorEditorModule.h, строка 36 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::RegisterEditorContext(FName Name,TSharedPtr<ILocatorFragmentEditorContext> LocatorEditorContext)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112536"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::UnregisterEditorContext

Source/Editor/UniversalObjectLocatorEditor/Public/IUniversalObjectLocatorEditorModule.h, строка 40 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule::UnregisterEditorContext(FName Name)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112537"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::~ILocatorFragmentEditor

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 38 · prototype

```
UE::UniversalObjectLocator::ILocatorFragmentEditor::~ILocatorFragmentEditor()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112538"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetLocatorFragmentEditorType

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 42 · prototype

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::ILocatorFragmentEditor::GetLocatorFragmentEditorType() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112539"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::IsAllowedInContext

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 47 · function

```
bool UE::UniversalObjectLocator::ILocatorFragmentEditor::IsAllowedInContext(FName InContextName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1112540"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::IsDragSupported

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 53 · prototype

```
bool UE::UniversalObjectLocator::ILocatorFragmentEditor::IsDragSupported(TSharedPtr<FDragDropOperation> InDragOperation,UObject * InContext) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112541"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::ResolveDragOperation

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 59 · prototype

```
UObject * UE::UniversalObjectLocator::ILocatorFragmentEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> InDragOperation,UObject * InContext) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112542"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 74 · prototype

```
UE_API TSharedPtr<SWidget> UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-1113.md#sym-1112503)

Комментарий исходника

```
Make the editor UI for this fragment (displayed in a context menu)
@param InParameters     Parameters used to create the UI
@return the editing widget
```

<a id="sym-1112543"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeEditUI

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 77 · function

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeEditUI(TSharedPtr<IUniversalObjectLocatorCustomization> Customization)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–77

```
77 Возвращает nullptr
```

<a id="sym-1112544"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::CustomizeChildren

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 80 · function

```
void UE::UniversalObjectLocator::ILocatorFragmentEditor::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1112545"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 85 · function

```
FText UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayText() const
```

Возвращает результат GetDisplayText с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GetDisplayText(nullptr)
```

<a id="sym-1112546"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayText

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 86 · prototype

```
FText UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112547"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 91 · function

```
FText UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayTooltip() const
```

Возвращает результат GetDisplayTooltip с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GetDisplayTooltip(nullptr)
```

<a id="sym-1112548"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayTooltip

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 92 · prototype

```
FText UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112549"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 97 · function

```
FSlateIcon UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayIcon() const
```

Возвращает результат GetDisplayIcon с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает GetDisplayIcon(nullptr)
```

<a id="sym-1112550"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayIcon

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 98 · prototype

```
FSlateIcon UE::UniversalObjectLocator::ILocatorFragmentEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112551"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::ResolveClass

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 104 · prototype

```
UE_API UClass * UE::UniversalObjectLocator::ILocatorFragmentEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112505)

Комментарий исходника

```
Resolve the output class of a fragment at edit time
@param InFragment       The fragment to resolve the class of
@param InContext        The context to resolve the class against
@return the class that was resolved from the fragment
```

<a id="sym-1112552"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeDefaultLocatorFragment

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 108 · prototype

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeDefaultLocatorFragment() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112553"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeDefaultLocator

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditor.h, строка 111 · prototype

```
UE_API FUniversalObjectLocator UE::UniversalObjectLocator::ILocatorFragmentEditor::MakeDefaultLocator() const
```

[Разбор связанной реализации](symbols-1113.md#sym-1112504)

<a id="sym-1112554"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditorContext::~ILocatorFragmentEditorContext

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditorContext.h, строка 16 · prototype

```
UE::UniversalObjectLocator::ILocatorFragmentEditorContext::~ILocatorFragmentEditorContext()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112555"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditorContext::GetContext

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditorContext.h, строка 19 · prototype

```
UObject * UE::UniversalObjectLocator::ILocatorFragmentEditorContext::GetContext(const IPropertyHandle & InPropertyHandle) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1112556"></a>

## UE::UniversalObjectLocator::ILocatorFragmentEditorContext::IsFragmentAllowed

Source/Editor/UniversalObjectLocatorEditor/Public/UniversalObjectLocatorEditorContext.h, строка 22 · function

```
bool UE::UniversalObjectLocator::ILocatorFragmentEditorContext::IsFragmentAllowed(FName InFragmentName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1112557"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogActorFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1112558"></a>

## UActorFactory::CreateActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 65 · prototype

```
AActor * UActorFactory::CreateActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams=FActorSpawnParameters ())
```

[Разбор связанной реализации](symbols-1127.md#sym-1126709)

Комментарий исходника

```
Called to actual create an actor with the supplied transform (scale is ignored), using the properties in the ActorFactory
```

<a id="sym-1112559"></a>

## UActorFactory::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 67 · prototype

```
bool UActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126696)

<a id="sym-1112560"></a>

## UActorFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 70 · function

```
FText UActorFactory::GetDisplayName() const
```

AST · строки 70–70

```
70 Возвращает DisplayName
```

<a id="sym-1112561"></a>

## UActorFactory::GetDefaultActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 73 · prototype

```
AActor * UActorFactory::GetDefaultActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126697)

Комментарий исходника

```
Initialize NewActorClass if necessary, and return default actor for that class.
```

<a id="sym-1112562"></a>

## UActorFactory::GetDefaultActorClass

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 76 · prototype

```
UClass * UActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126698)

Комментарий исходника

```
Initialize NewActorClass if necessary, and return that class.
```

<a id="sym-1112563"></a>

## UActorFactory::GetAssetFromActorInstance

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 83 · prototype

```
UObject * UActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126699)

Комментарий исходника

```
Given an instance of an actor, find the wrapped asset object which can be used to create a valid FAssetData.
 Returns nullptr if the given ActorInstance is not valid for this factory.
 Override this function if the factory actor is a different class than the asset data's class which this factory operates on.
 For example, if this is the static mesh actor factory, the class of the asset data is UStaticMesh, but the actor factory's class is AStaticMeshActor
```

<a id="sym-1112564"></a>

## UActorFactory::AlignObjectToSurfaceNormal

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 86 · prototype

```
FQuat UActorFactory::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation=FQuat::Identity) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126700)

Комментарий исходника

```
Return a quaternion which aligns this actor type to the specified surface normal
```

<a id="sym-1112565"></a>

## UActorFactory::CanPlaceElementsFromAssetData

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 89 · prototype

```
bool UActorFactory::CanPlaceElementsFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126701)

Комментарий исходника

```
Begin IAssetFactoryInterface Interface
```

<a id="sym-1112566"></a>

## UActorFactory::PrePlaceAsset

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 90 · prototype

```
bool UActorFactory::PrePlaceAsset(FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126702)

<a id="sym-1112567"></a>

## UActorFactory::PlaceAsset

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 91 · prototype

```
TArray<FTypedElementHandle> UActorFactory::PlaceAsset(const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126703)

<a id="sym-1112568"></a>

## UActorFactory::PostPlaceAsset

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 92 · prototype

```
void UActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126704)

<a id="sym-1112569"></a>

## UActorFactory::GetAssetDataFromElementHandle

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 93 · prototype

```
FAssetData UActorFactory::GetAssetDataFromElementHandle(const FTypedElementHandle & InHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126705)

<a id="sym-1112570"></a>

## UActorFactory::BeginPlacement

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 94 · prototype

```
void UActorFactory::BeginPlacement(const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126706)

<a id="sym-1112571"></a>

## UActorFactory::EndPlacement

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 95 · prototype

```
void UActorFactory::EndPlacement(TArrayView<const FTypedElementHandle> InPlacedElements,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126707)

<a id="sym-1112572"></a>

## UActorFactory::FactorySettingsObjectForPlacement

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 96 · prototype

```
UInstancedPlacemenClientSettings * UActorFactory::FactorySettingsObjectForPlacement(const FAssetData & InAssetData,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126708)

<a id="sym-1112573"></a>

## UActorFactory::CreateBrushForVolumeActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 99 · prototype

```
void UActorFactory::CreateBrushForVolumeActor(AVolume * NewActor,UBrushBuilder * BrushBuilder)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126795)

<a id="sym-1112574"></a>

## UActorFactory::ValidateSpawnActorLevel

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 104 · prototype

```
ULevel * UActorFactory::ValidateSpawnActorLevel(ULevel * InLevel,const FActorSpawnParameters & InSpawnParams) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126710)

Комментарий исходника

```
Validates the input params for SpawnActor and returns the appropriate level to use depending on whether InLevel and/or InSpawnParams.OverrideLevel is passed :
```

<a id="sym-1112575"></a>

## UActorFactory::PreSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 106 · prototype

```
bool UActorFactory::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126711)

<a id="sym-1112576"></a>

## UActorFactory::SpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 108 · prototype

```
AActor * UActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126712)

<a id="sym-1112577"></a>

## UActorFactory::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 111 · prototype

```
void UActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126713)

Комментарий исходника

```
Subclasses may implement this to modify the actor after it has been spawned
```

<a id="sym-1112578"></a>

## UActorFactory::GetDefaultActorLabel

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 117 · prototype

```
FString UActorFactory::GetDefaultActorLabel(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126714)

Комментарий исходника

```
Get the default label that should be used for the actor spawned by the given asset (does not include any numeric suffix).
For classes or BPs that inherit from AActor this will defer to AActor::GetDefaultActorLabel, and for everything else it will use the asset name.
```

<a id="sym-1112579"></a>

## FindActorAlignmentRotation

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactory.h, строка 120 · prototype

```
FQuat FindActorAlignmentRotation(const FQuat & InActorRotation,const FVector & InModelAxis,const FVector & InWorldNormal,FQuat * OutDeltaRotation=nullptr)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126694)

<a id="sym-1112580"></a>

## UActorFactoryAmbientSound::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAmbientSound.h, строка 24 · prototype

```
void UActorFactoryAmbientSound::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126761)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112581"></a>

## UActorFactoryAmbientSound::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAmbientSound.h, строка 25 · prototype

```
bool UActorFactoryAmbientSound::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126760)

<a id="sym-1112582"></a>

## UActorFactoryAmbientSound::GetAssetFromActorInstance

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAmbientSound.h, строка 26 · prototype

```
UObject * UActorFactoryAmbientSound::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126762)

<a id="sym-1112583"></a>

## UActorFactoryAmbientSound::CanImportAmbientSounds

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAmbientSound.h, строка 29 · prototype

```
bool UActorFactoryAmbientSound::CanImportAmbientSounds()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126763)

<a id="sym-1112584"></a>

## UActorFactoryAnimationAsset::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAnimationAsset.h, строка 22 · prototype

```
void UActorFactoryAnimationAsset::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126742)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112585"></a>

## UActorFactoryAnimationAsset::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAnimationAsset.h, строка 23 · prototype

```
bool UActorFactoryAnimationAsset::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126740)

<a id="sym-1112586"></a>

## UActorFactoryAnimationAsset::GetAssetFromActorInstance

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAnimationAsset.h, строка 24 · prototype

```
UObject * UActorFactoryAnimationAsset::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126743)

<a id="sym-1112587"></a>

## UActorFactoryAnimationAsset::GetSkeletalMeshFromAsset

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryAnimationAsset.h, строка 27 · prototype

```
USkeletalMesh * UActorFactoryAnimationAsset::GetSkeletalMeshFromAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126741)

<a id="sym-1112588"></a>

## UActorFactoryBasicShape::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBasicShape.h, строка 19 · prototype

```
bool UActorFactoryBasicShape::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126721)

<a id="sym-1112589"></a>

## UActorFactoryBasicShape::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBasicShape.h, строка 20 · prototype

```
void UActorFactoryBasicShape::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126722)

<a id="sym-1112590"></a>

## UActorFactoryBlueprint::PreSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBlueprint.h, строка 20 · prototype

```
bool UActorFactoryBlueprint::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126773)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112591"></a>

## UActorFactoryBlueprint::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBlueprint.h, строка 21 · prototype

```
void UActorFactoryBlueprint::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126774)

<a id="sym-1112592"></a>

## UActorFactoryBlueprint::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBlueprint.h, строка 22 · prototype

```
bool UActorFactoryBlueprint::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126770)

<a id="sym-1112593"></a>

## UActorFactoryBlueprint::GetDefaultActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBlueprint.h, строка 23 · prototype

```
AActor * UActorFactoryBlueprint::GetDefaultActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126771)

<a id="sym-1112594"></a>

## UActorFactoryBlueprint::GetDefaultActorClass

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBlueprint.h, строка 24 · prototype

```
UClass * UActorFactoryBlueprint::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126772)

<a id="sym-1112595"></a>

## UActorFactoryBoxVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBoxVolume.h, строка 20 · prototype

```
bool UActorFactoryBoxVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126797)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112596"></a>

## UActorFactoryBoxVolume::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryBoxVolume.h, строка 21 · prototype

```
void UActorFactoryBoxVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126798)

<a id="sym-1112597"></a>

## UActorFactoryCharacter::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryCharacter.h, строка 19 · prototype

```
bool UActorFactoryCharacter::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126756)

<a id="sym-1112598"></a>

## UActorFactoryClass::PreSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryClass.h, строка 22 · prototype

```
bool UActorFactoryClass::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126767)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112599"></a>

## UActorFactoryClass::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryClass.h, строка 23 · prototype

```
bool UActorFactoryClass::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126765)

<a id="sym-1112600"></a>

## UActorFactoryClass::GetDefaultActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryClass.h, строка 24 · prototype

```
AActor * UActorFactoryClass::GetDefaultActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126766)

<a id="sym-1112601"></a>

## UActorFactoryClass::SpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryClass.h, строка 28 · prototype

```
AActor * UActorFactoryClass::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126768)

<a id="sym-1112602"></a>

## UActorFactoryCylinderVolume::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryCylinderVolume.h, строка 20 · prototype

```
void UActorFactoryCylinderVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126803)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112603"></a>

## UActorFactoryDeferredDecal::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryDeferredDecal.h, строка 23 · prototype

```
void UActorFactoryDeferredDecal::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126725)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112604"></a>

## UActorFactoryDeferredDecal::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryDeferredDecal.h, строка 24 · prototype

```
bool UActorFactoryDeferredDecal::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126724)

<a id="sym-1112605"></a>

## UActorFactoryDeferredDecal::GetMaterial

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryDeferredDecal.h, строка 28 · prototype

```
UMaterialInterface * UActorFactoryDeferredDecal::GetMaterial(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126726)

<a id="sym-1112606"></a>

## UActorFactoryEmitter::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryEmitter.h, строка 20 · prototype

```
void UActorFactoryEmitter::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126730)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112607"></a>

## UActorFactoryEmitter::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryEmitter.h, строка 21 · prototype

```
bool UActorFactoryEmitter::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126729)

<a id="sym-1112608"></a>

## UActorFactoryEmitter::GetAssetFromActorInstance

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryEmitter.h, строка 22 · prototype

```
UObject * UActorFactoryEmitter::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126731)

<a id="sym-1112609"></a>

## UActorFactoryEmptyActor::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryEmptyActor.h, строка 26 · prototype

```
bool UActorFactoryEmptyActor::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126753)

<a id="sym-1112610"></a>

## UActorFactoryEmptyActor::SpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryEmptyActor.h, строка 29 · prototype

```
AActor * UActorFactoryEmptyActor::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126754)

<a id="sym-1112611"></a>

## UActorFactoryInteractiveFoliage::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryInteractiveFoliage.h, строка 20 · function

```
bool UActorFactoryInteractiveFoliage::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1112612"></a>

## UActorFactoryPawn::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryPawn.h, строка 19 · prototype

```
bool UActorFactoryPawn::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126758)

<a id="sym-1112613"></a>

## UActorFactoryPhysicsAsset::PreSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryPhysicsAsset.h, строка 20 · prototype

```
bool UActorFactoryPhysicsAsset::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126737)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112614"></a>

## UActorFactoryPhysicsAsset::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryPhysicsAsset.h, строка 21 · prototype

```
void UActorFactoryPhysicsAsset::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126738)

<a id="sym-1112615"></a>

## UActorFactoryPhysicsAsset::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryPhysicsAsset.h, строка 22 · prototype

```
bool UActorFactoryPhysicsAsset::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126736)

<a id="sym-1112616"></a>

## UActorFactoryPointLight::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryPointLight.h, строка 18 · prototype

```
void UActorFactoryPointLight::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126813)

<a id="sym-1112617"></a>

## UActorFactoryRectLight::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryRectLight.h, строка 18 · prototype

```
void UActorFactoryRectLight::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126814)

<a id="sym-1112618"></a>

## UActorFactoryRuntimeVirtualTextureVolume::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryRuntimeVirtualTextureVolume.h, строка 16 · prototype

```
void UActorFactoryRuntimeVirtualTextureVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126809)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112619"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(USkeletalMesh *,FGetSkeletalMeshFromAssetDelegate,const FAssetData &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (USkeletalMesh *,FGetSkeletalMeshFromAssetDelegate,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1112620"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 16 · prototype

```
DECLARE_DELEGATE_TwoParams(FPostSkeletalMeshActorSpawnedDelegate,AActor *,UObject *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostSkeletalMeshActorSpawnedDelegate,AActor *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1112621"></a>

## UActorFactorySkeletalMesh::RegisterDelegatesForAssetClass

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 27 · prototype

```
void UActorFactorySkeletalMesh::RegisterDelegatesForAssetClass(UClass * InAssetClass,FGetSkeletalMeshFromAssetDelegate GetSkeletalMeshFromAssetDelegate,FPostSkeletalMeshActorSpawnedDelegate PostSkeletalMeshActorSpawnedDelegate)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126749)

Комментарий исходника

```
Adds support for customizing the actor spawning given a set of delegates.
```

<a id="sym-1112622"></a>

## UActorFactorySkeletalMesh::UnregisterDelegatesForAssetClass

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 36 · prototype

```
void UActorFactorySkeletalMesh::UnregisterDelegatesForAssetClass(UClass * InAssetClass)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126750)

Комментарий исходника

```
Removes the registered customization for actor spawning
```

<a id="sym-1112623"></a>

## UActorFactorySkeletalMesh::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 41 · prototype

```
void UActorFactorySkeletalMesh::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126747)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112624"></a>

## UActorFactorySkeletalMesh::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 42 · prototype

```
bool UActorFactorySkeletalMesh::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126745)

<a id="sym-1112625"></a>

## UActorFactorySkeletalMesh::AlignObjectToSurfaceNormal

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 43 · prototype

```
FQuat UActorFactorySkeletalMesh::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126748)

<a id="sym-1112626"></a>

## UActorFactorySkeletalMesh::GetSkeletalMeshFromAsset

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySkeletalMesh.h, строка 46 · prototype

```
USkeletalMesh * UActorFactorySkeletalMesh::GetSkeletalMeshFromAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126746)

<a id="sym-1112627"></a>

## UActorFactorySphereVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySphereVolume.h, строка 20 · prototype

```
bool UActorFactorySphereVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126800)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112628"></a>

## UActorFactorySphereVolume::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySphereVolume.h, строка 21 · prototype

```
void UActorFactorySphereVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126801)

<a id="sym-1112629"></a>

## UActorFactorySpotLight::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactorySpotLight.h, строка 18 · prototype

```
void UActorFactorySpotLight::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126815)

<a id="sym-1112630"></a>

## UActorFactoryStaticMesh::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryStaticMesh.h, строка 20 · prototype

```
bool UActorFactoryStaticMesh::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126716)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112631"></a>

## UActorFactoryStaticMesh::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryStaticMesh.h, строка 21 · prototype

```
void UActorFactoryStaticMesh::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126717)

<a id="sym-1112632"></a>

## UActorFactoryStaticMesh::GetAssetFromActorInstance

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryStaticMesh.h, строка 22 · prototype

```
UObject * UActorFactoryStaticMesh::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126718)

<a id="sym-1112633"></a>

## UActorFactoryStaticMesh::AlignObjectToSurfaceNormal

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryStaticMesh.h, строка 23 · prototype

```
FQuat UActorFactoryStaticMesh::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126719)

<a id="sym-1112634"></a>

## UActorFactoryVectorFieldVolume::PostSpawnActor

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryVectorFieldVolume.h, строка 20 · prototype

```
void UActorFactoryVectorFieldVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126794)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1112635"></a>

## UActorFactoryVectorFieldVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryVectorFieldVolume.h, строка 21 · prototype

```
bool UActorFactoryVectorFieldVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126793)

<a id="sym-1112636"></a>

## UActorFactoryVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Classes/ActorFactories/ActorFactoryVolume.h, строка 18 · function

```
bool UActorFactoryVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 18–31

```
20 Если (UActorFactory::CanCreateActorFrom(AssetData, OutErrorMsg))
22   Возвращает true
25 Если (AssetData.IsValid() && !AssetData.IsInstanceOf(AVolume::StaticClass()))
27   Возвращает false
30 Возвращает true
```

<a id="sym-1112637"></a>

## UAnalyticsPrivacySettings::GetToggleCategoryAndPropertyNames

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 43 · prototype

```
void UAnalyticsPrivacySettings::GetToggleCategoryAndPropertyNames(FName & OutCategory,FName & OutProperty) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116212)

Комментарий исходника

```
BEGIN IImportantToggleSettingInterface
```

<a id="sym-1112638"></a>

## UAnalyticsPrivacySettings::GetFalseStateLabel

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 44 · prototype

```
FText UAnalyticsPrivacySettings::GetFalseStateLabel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116213)

<a id="sym-1112639"></a>

## UAnalyticsPrivacySettings::GetFalseStateTooltip

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 45 · prototype

```
FText UAnalyticsPrivacySettings::GetFalseStateTooltip() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116214)

<a id="sym-1112640"></a>

## UAnalyticsPrivacySettings::GetFalseStateDescription

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 46 · prototype

```
FText UAnalyticsPrivacySettings::GetFalseStateDescription() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116215)

<a id="sym-1112641"></a>

## UAnalyticsPrivacySettings::GetTrueStateLabel

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 47 · prototype

```
FText UAnalyticsPrivacySettings::GetTrueStateLabel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116216)

<a id="sym-1112642"></a>

## UAnalyticsPrivacySettings::GetTrueStateTooltip

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 48 · prototype

```
FText UAnalyticsPrivacySettings::GetTrueStateTooltip() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116217)

<a id="sym-1112643"></a>

## UAnalyticsPrivacySettings::GetTrueStateDescription

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 49 · prototype

```
FText UAnalyticsPrivacySettings::GetTrueStateDescription() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116218)

<a id="sym-1112644"></a>

## UAnalyticsPrivacySettings::GetAdditionalInfoUrl

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 50 · prototype

```
FString UAnalyticsPrivacySettings::GetAdditionalInfoUrl() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116219)

<a id="sym-1112645"></a>

## UAnalyticsPrivacySettings::GetAdditionalInfoUrlLabel

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 51 · prototype

```
FText UAnalyticsPrivacySettings::GetAdditionalInfoUrlLabel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116220)

<a id="sym-1112646"></a>

## UAnalyticsPrivacySettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 56 · prototype

```
void UAnalyticsPrivacySettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116221)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1112647"></a>

## UAnalyticsPrivacySettings::OnSendFullUsageDataChanged

Source/Editor/UnrealEd/Classes/Analytics/AnalyticsPrivacySettings.h, строка 59 · prototype

```
void UAnalyticsPrivacySettings::OnSendFullUsageDataChanged()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116222)

<a id="sym-1112648"></a>

## UCrashReportsPrivacySettings::GetToggleCategoryAndPropertyNames

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 30 · prototype

```
void UCrashReportsPrivacySettings::GetToggleCategoryAndPropertyNames(FName & OutCategory,FName & OutProperty) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116224)

Комментарий исходника

```
BEGIN IImportantToggleSettingInterface
```

<a id="sym-1112649"></a>

## UCrashReportsPrivacySettings::GetFalseStateLabel

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 31 · prototype

```
FText UCrashReportsPrivacySettings::GetFalseStateLabel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116225)

<a id="sym-1112650"></a>

## UCrashReportsPrivacySettings::GetFalseStateTooltip

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 32 · prototype

```
FText UCrashReportsPrivacySettings::GetFalseStateTooltip() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116226)

<a id="sym-1112651"></a>

## UCrashReportsPrivacySettings::GetFalseStateDescription

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 33 · prototype

```
FText UCrashReportsPrivacySettings::GetFalseStateDescription() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116227)

<a id="sym-1112652"></a>

## UCrashReportsPrivacySettings::GetTrueStateLabel

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 34 · prototype

```
FText UCrashReportsPrivacySettings::GetTrueStateLabel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116228)

<a id="sym-1112653"></a>

## UCrashReportsPrivacySettings::GetTrueStateTooltip

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 35 · prototype

```
FText UCrashReportsPrivacySettings::GetTrueStateTooltip() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116229)

<a id="sym-1112654"></a>

## UCrashReportsPrivacySettings::GetTrueStateDescription

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 36 · prototype

```
FText UCrashReportsPrivacySettings::GetTrueStateDescription() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116230)

<a id="sym-1112655"></a>

## UCrashReportsPrivacySettings::GetAdditionalInfoUrl

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 37 · prototype

```
FString UCrashReportsPrivacySettings::GetAdditionalInfoUrl() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116231)

<a id="sym-1112656"></a>

## UCrashReportsPrivacySettings::GetAdditionalInfoUrlLabel

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 38 · prototype

```
FText UCrashReportsPrivacySettings::GetAdditionalInfoUrlLabel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116232)

<a id="sym-1112657"></a>

## UCrashReportsPrivacySettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Analytics/CrashReportsPrivacySettings.h, строка 43 · prototype

```
void UCrashReportsPrivacySettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116233)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1112658"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal(FText,FGetExtendedViewportText)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetExtendedViewportText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1112659"></a>

## DECLARE_DELEGATE

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 19 · prototype

```
DECLARE_DELEGATE(FOnDebugForceLODChanged)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDebugForceLODChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1112660"></a>

## FSelectedSocketInfo::FSelectedSocketInfo

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FSelectedSocketInfo::FSelectedSocketInfo()
```

AST · строки 27–32

```
28 Инициализирует — : Socket(nullptr) , bSocketIsOnSkeleton( false )
30 Пустое тело функции.
```

<a id="sym-1112661"></a>

## FSelectedSocketInfo::FSelectedSocketInfo

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 35 · function

```
FSelectedSocketInfo::FSelectedSocketInfo(class USkeletalMeshSocket * InSocket,bool bInSocketIsOnSkeleton)
```

AST · строки 35–40

```
36 Инициализирует — : Socket( InSocket ) , bSocketIsOnSkeleton( bInSocketIsOnSkeleton )
38 Пустое тело функции.
```

<a id="sym-1112662"></a>

## FSelectedSocketInfo::IsValid

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 42 · function

```
bool FSelectedSocketInfo::IsValid() const
```

Результат определяет оператор != для левого операнда Socket и правого операнда nullptr.

AST · строки 42–45

```
44 Возвращает Socket != nullptr
```

<a id="sym-1112663"></a>

## FSelectedSocketInfo::Reset

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 47 · function

```
void FSelectedSocketInfo::Reset()
```

Выполняет присваивание Socket из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Socket значение nullptr
```

<a id="sym-1112664"></a>

## FDebugSkelMeshDynamicData::FDebugSkelMeshDynamicData

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 108 · prototype

```
FDebugSkelMeshDynamicData::FDebugSkelMeshDynamicData(UDebugSkelMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116314)

<a id="sym-1112665"></a>

## FDebugSkelMeshSceneProxyCommon::GetDynamicMeshElements

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 136 · prototype

```
void FDebugSkelMeshSceneProxyCommon::GetDynamicMeshElements(const FPrimitiveSceneProxy * SceneProxy,const FSkeletalMeshObject * MeshObject,const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116307)

<a id="sym-1112666"></a>

## FDebugSkelMeshSceneProxy::FDebugSkelMeshSceneProxy

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 147 · prototype

```
FDebugSkelMeshSceneProxy::FDebugSkelMeshSceneProxy(const UDebugSkelMeshComponent * InComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,FLinearColor InWireframeOverlayColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116308)

<a id="sym-1112667"></a>

## FDebugSkelMeshSceneProxy::~FDebugSkelMeshSceneProxy

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 148 · prototype

```
FDebugSkelMeshSceneProxy::~FDebugSkelMeshSceneProxy()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112668"></a>

## FDebugSkelMeshSceneProxy::GetDynamicMeshElements

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 149 · prototype

```
void FDebugSkelMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116310)

<a id="sym-1112669"></a>

## FDebugSkelMeshSceneProxy::GetTypeHash

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 150 · prototype

```
SIZE_T FDebugSkelMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116309)

<a id="sym-1112670"></a>

## FDebugSkelMeshSceneProxy::GetAllocatedSize

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 152 · function

```
SIZE_T FDebugSkelMeshSceneProxy::GetAllocatedSize() const
```

Возвращает результат FSkeletalMeshSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FSkeletalMeshSceneProxy::GetAllocatedSize()
```

<a id="sym-1112671"></a>

## FDebugSkelMeshSceneProxy::GetMemoryFootprint

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 157 · function

```
uint32 FDebugSkelMeshSceneProxy::GetMemoryFootprint() const
```

AST · строки 157–160

```
159 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1112672"></a>

## FDebugSkelMeshSceneProxyNanite::FDebugSkelMeshSceneProxyNanite

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 166 · prototype

```
FDebugSkelMeshSceneProxyNanite::FDebugSkelMeshSceneProxyNanite(const Nanite::FMaterialAudit & Materials,const UDebugSkelMeshComponent * InComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,FLinearColor InWireframeOverlayColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116311)

<a id="sym-1112673"></a>

## FDebugSkelMeshSceneProxyNanite::~FDebugSkelMeshSceneProxyNanite

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 167 · prototype

```
FDebugSkelMeshSceneProxyNanite::~FDebugSkelMeshSceneProxyNanite()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1112674"></a>

## FDebugSkelMeshSceneProxyNanite::GetDynamicMeshElements

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 168 · prototype

```
void FDebugSkelMeshSceneProxyNanite::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116313)

<a id="sym-1112675"></a>

## FDebugSkelMeshSceneProxyNanite::GetTypeHash

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 169 · prototype

```
SIZE_T FDebugSkelMeshSceneProxyNanite::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116312)

<a id="sym-1112676"></a>

## FDebugSkelMeshSceneProxyNanite::GetAllocatedSize

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 171 · function

```
SIZE_T FDebugSkelMeshSceneProxyNanite::GetAllocatedSize() const
```

Возвращает результат Nanite::FSkinnedSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает Nanite::FSkinnedSceneProxy::GetAllocatedSize()
```

<a id="sym-1112677"></a>

## FDebugSkelMeshSceneProxyNanite::GetMemoryFootprint

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 176 · function

```
uint32 FDebugSkelMeshSceneProxyNanite::GetMemoryFootprint() const
```

AST · строки 176–179

```
178 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1112678"></a>

## UDebugSkelMeshComponent::GetBoneColor

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 387 · prototype

```
FLinearColor UDebugSkelMeshComponent::GetBoneColor(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116243)

Комментарий исходника

```
Palettized semi randomized colors for multi-color bone display
```

<a id="sym-1112679"></a>

## UDebugSkelMeshComponent::SetDebugForcedLOD

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 390 · prototype

```
void UDebugSkelMeshComponent::SetDebugForcedLOD(int32 InNewForcedLOD)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116244)

Комментарий исходника

```
Helper method that sets the forced lod
```

<a id="sym-1112680"></a>

## UDebugSkelMeshComponent::CalcBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 393 · prototype

```
FBoxSphereBounds UDebugSkelMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116245)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1112681"></a>

## UDebugSkelMeshComponent::CreateSceneProxy

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 397 · prototype

```
FPrimitiveSceneProxy * UDebugSkelMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116264)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1112682"></a>

## UDebugSkelMeshComponent::ShouldRenderSelected

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 403 · prototype

```
bool UDebugSkelMeshComponent::ShouldRenderSelected() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116265)

Комментарий исходника

```
engine only draw bounds IF selected
@todo fix this properly
this isn't really the best way to do this, but for now
we'll just mark as selected
```

<a id="sym-1112683"></a>

## UDebugSkelMeshComponent::ShouldCPUSkin

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 407 · prototype

```
bool UDebugSkelMeshComponent::ShouldCPUSkin() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116274)

Комментарий исходника

```
~ Begin SkinnedMeshComponent Interface
```

<a id="sym-1112684"></a>

## UDebugSkelMeshComponent::ShouldNaniteSkin

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 408 · prototype

```
bool UDebugSkelMeshComponent::ShouldNaniteSkin()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116275)

<a id="sym-1112685"></a>

## UDebugSkelMeshComponent::PostInitMeshObject

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 409 · prototype

```
void UDebugSkelMeshComponent::PostInitMeshObject(class FSkeletalMeshObject * MeshObject)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116276)

<a id="sym-1112686"></a>

## UDebugSkelMeshComponent::RefreshBoneTransforms

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 410 · prototype

```
void UDebugSkelMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=NULL)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116285)

<a id="sym-1112687"></a>

## UDebugSkelMeshComponent::GetLODBias

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 411 · function

```
int32 UDebugSkelMeshComponent::GetLODBias() const
```

AST · строки 411–411

```
411 Возвращает 0
```

<a id="sym-1112688"></a>

## UDebugSkelMeshComponent::InitAnim

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 415 · prototype

```
void UDebugSkelMeshComponent::InitAnim(bool bForceReinit)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116269)

Комментарий исходника

```
~ Begin SkeletalMeshComponent Interface
```

<a id="sym-1112689"></a>

## UDebugSkelMeshComponent::IsWindEnabled

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 416 · function

```
bool UDebugSkelMeshComponent::IsWindEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 416–416

```
416 Возвращает true
```

<a id="sym-1112690"></a>

## UDebugSkelMeshComponent::OnClearAnimScriptInstance

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 417 · prototype

```
void UDebugSkelMeshComponent::OnClearAnimScriptInstance()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116270)

<a id="sym-1112691"></a>

## UDebugSkelMeshComponent::SetSkeletalMesh

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 418 · prototype

```
void UDebugSkelMeshComponent::SetSkeletalMesh(USkeletalMesh * InSkelMesh,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116271)

<a id="sym-1112692"></a>

## UDebugSkelMeshComponent::PostInitProperties

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 422 · prototype

```
void UDebugSkelMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116272)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1112693"></a>

## UDebugSkelMeshComponent::IsPreviewOn

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 426 · prototype

```
bool UDebugSkelMeshComponent::IsPreviewOn() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116266)

Комментарий исходника

```
return true if currently preview animation asset is on
```

<a id="sym-1112694"></a>

## UDebugSkelMeshComponent::GetPreviewText

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 429 · prototype

```
FString UDebugSkelMeshComponent::GetPreviewText() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116267)

Комментарий исходника

```
@todo document
```

<a id="sym-1112695"></a>

## UDebugSkelMeshComponent::EnablePreview

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 433 · prototype

```
void UDebugSkelMeshComponent::EnablePreview(bool bEnable,class UAnimationAsset * PreviewAsset)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116273)

Комментарий исходника

```
@todo anim : you still need to give asset, so that we know which one to disable
we can disable per asset, so that if some other window disabled before me, I don't accidently turn it off
```

<a id="sym-1112696"></a>

## UDebugSkelMeshComponent::CreatePreviewInstance

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 436 · prototype

```
TObjectPtr<UAnimPreviewInstance> UDebugSkelMeshComponent::CreatePreviewInstance()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116268)

Комментарий исходника

```
Create the preview instance to use (default UAnimPreviewInstance)
```

<a id="sym-1112697"></a>

## UDebugSkelMeshComponent::ShowReferencePose

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 440 · prototype

```
void UDebugSkelMeshComponent::ShowReferencePose(bool bRefPose)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116305)

Комментарий исходника

```
reference pose for this component
we don't want to use default refpose because you still want to move joint when this mode is on
```

<a id="sym-1112698"></a>

## UDebugSkelMeshComponent::IsReferencePoseShown

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 441 · prototype

```
bool UDebugSkelMeshComponent::IsReferencePoseShown() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116306)

<a id="sym-1112699"></a>

## UDebugSkelMeshComponent::OnMirrorDataTableChanged

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 444 · prototype

```
void UDebugSkelMeshComponent::OnMirrorDataTableChanged()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116277)

Комментарий исходника

```
Called when mirror data table changes on anim instance.
```

<a id="sym-1112700"></a>

## UDebugSkelMeshComponent::SetShowBoneWeight

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 450 · prototype

```
void UDebugSkelMeshComponent::SetShowBoneWeight(bool bNewShowBoneWeight)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116278)

Комментарий исходника

```
Update material information depending on color render mode 
Refresh/replace materials
```

<a id="sym-1112701"></a>

## UDebugSkelMeshComponent::SetShowMorphTargetVerts

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 456 · prototype

```
void UDebugSkelMeshComponent::SetShowMorphTargetVerts(bool bNewShowMorphTargetVerts)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116283)

Комментарий исходника

```
Update material information depending on color render mode
Refresh/replace materials
```

<a id="sym-1112702"></a>

## UDebugSkelMeshComponent::IsUsingInGameBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 461 · prototype

```
bool UDebugSkelMeshComponent::IsUsingInGameBounds() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116247)

Комментарий исходника

```
Does it use in-game bounds or bounds calculated from bones
```

<a id="sym-1112703"></a>

## UDebugSkelMeshComponent::UseInGameBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 466 · prototype

```
void UDebugSkelMeshComponent::UseInGameBounds(bool bUseInGameBounds)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116248)

Комментарий исходника

```
Set to use in-game bounds or bounds calculated from bones
```

<a id="sym-1112704"></a>

## UDebugSkelMeshComponent::IsUsingPreSkinnedBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 471 · prototype

```
bool UDebugSkelMeshComponent::IsUsingPreSkinnedBounds() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116249)

Комментарий исходника

```
Does it use pre-skinned bounds
```

<a id="sym-1112705"></a>

## UDebugSkelMeshComponent::UsePreSkinnedBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 476 · prototype

```
void UDebugSkelMeshComponent::UsePreSkinnedBounds(bool bUsePreSkinnedBounds)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116250)

Комментарий исходника

```
Set to use pre-skinned bounds
```

<a id="sym-1112706"></a>

## UDebugSkelMeshComponent::CheckIfBoundsAreCorrrect

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 481 · prototype

```
bool UDebugSkelMeshComponent::CheckIfBoundsAreCorrrect()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116251)

Комментарий исходника

```
Test if in-game bounds are as big as preview bounds
```

<a id="sym-1112707"></a>

## UDebugSkelMeshComponent::CalcGameBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 484 · prototype

```
FBoxSphereBounds UDebugSkelMeshComponent::CalcGameBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116246)

Комментарий исходника

```
Get the in-game bounds of the skeleton mesh
```

<a id="sym-1112708"></a>

## UDebugSkelMeshComponent::ConsumeRootMotion

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 489 · prototype

```
void UDebugSkelMeshComponent::ConsumeRootMotion(const FVector & FloorMin,const FVector & FloorMax)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116253)

Комментарий исходника

```
Update components position based on animation root motion
```

<a id="sym-1112709"></a>

## UDebugSkelMeshComponent::SetShowClothProperty

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 492 · prototype

```
void UDebugSkelMeshComponent::SetShowClothProperty(bool bState)
```

Комментарий исходника

```
Sets the flag used to determine whether or not the current active cloth sim mesh should be rendered
```

<a id="sym-1112710"></a>

## UDebugSkelMeshComponent::IsProcessingRootMotion

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 495 · prototype

```
bool UDebugSkelMeshComponent::IsProcessingRootMotion() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116254)

Комментарий исходника

```
Whether we are processing root motion or not
```

<a id="sym-1112711"></a>

## UDebugSkelMeshComponent::GetRequestedProcessRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 498 · prototype

```
EProcessRootMotionMode UDebugSkelMeshComponent::GetRequestedProcessRootMotionMode() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116256)

Комментарий исходника

```
Gets requested process root motion mode, can differ from GetProcessRootMotionMode() if the current asset does not support root motion.
```

<a id="sym-1112712"></a>

## UDebugSkelMeshComponent::GetProcessRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 501 · prototype

```
EProcessRootMotionMode UDebugSkelMeshComponent::GetProcessRootMotionMode() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116255)

Комментарий исходника

```
Gets process root motion mode
```

<a id="sym-1112713"></a>

## UDebugSkelMeshComponent::SetProcessRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 504 · prototype

```
void UDebugSkelMeshComponent::SetProcessRootMotionMode(EProcessRootMotionMode Mode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116260)

Комментарий исходника

```
Sets process root motion mode, the request may be ignored if current asset does not support the mode. Note: disabling root motion preview resets transform.
```

<a id="sym-1112714"></a>

## UDebugSkelMeshComponent::SetVisualizeRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 507 · function

```
void UDebugSkelMeshComponent::SetVisualizeRootMotionMode(EVisualizeRootMotionMode Mode)
```

Выполняет присваивание VisualizeRootMotionMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 507–507

```
507 Записывает в VisualizeRootMotionMode значение Mode
```

<a id="sym-1112715"></a>

## UDebugSkelMeshComponent::IsVisualizeRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 508 · function

```
bool UDebugSkelMeshComponent::IsVisualizeRootMotionMode(EVisualizeRootMotionMode Mode) const
```

Результат определяет оператор == для левого операнда VisualizeRootMotionMode и правого операнда Mode.

AST · строки 508–508

```
508 Возвращает VisualizeRootMotionMode == Mode
```

<a id="sym-1112716"></a>

## UDebugSkelMeshComponent::GetVisualizeRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 509 · function

```
EVisualizeRootMotionMode UDebugSkelMeshComponent::GetVisualizeRootMotionMode() const
```

AST · строки 509–509

```
509 Возвращает VisualizeRootMotionMode
```

<a id="sym-1112717"></a>

## UDebugSkelMeshComponent::CanUseProcessRootMotionMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 512 · prototype

```
bool UDebugSkelMeshComponent::CanUseProcessRootMotionMode(EProcessRootMotionMode Mode) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116259)

Комментарий исходника

```
Whether the supplied root motion mode can be used for the current asset
```

<a id="sym-1112718"></a>

## UDebugSkelMeshComponent::DoesCurrentAssetHaveRootMotion

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 515 · prototype

```
bool UDebugSkelMeshComponent::DoesCurrentAssetHaveRootMotion() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116257)

Комментарий исходника

```
Whether the current asset or animation blueprint is using root motion
```

<a id="sym-1112719"></a>

## UDebugSkelMeshComponent::SetShowNotificationVisualizations

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 518 · function

```
void UDebugSkelMeshComponent::SetShowNotificationVisualizations(const bool bShow)
```

Выполняет присваивание bShowNotificationVisualizations из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 518–518

```
518 Записывает в bShowNotificationVisualizations значение bShow
```

<a id="sym-1112720"></a>

## UDebugSkelMeshComponent::IsNotificationVisualizationsEnabled

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 519 · function

```
bool UDebugSkelMeshComponent::IsNotificationVisualizationsEnabled() const
```

AST · строки 519–519

```
519 Возвращает bShowNotificationVisualizations
```

<a id="sym-1112721"></a>

## UDebugSkelMeshComponent::IsRootMotionVisualizationsEnabled

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 521 · function

```
bool UDebugSkelMeshComponent::IsRootMotionVisualizationsEnabled() const
```

Результат определяет оператор != для левого операнда VisualizeRootMotionMode и правого операнда EVisualizeRootMotionMode::None.

AST · строки 521–521

```
521 Возвращает VisualizeRootMotionMode != EVisualizeRootMotionMode::None
```

<a id="sym-1112722"></a>

## UDebugSkelMeshComponent::SetShowAssetUserDataVisualizations

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 524 · function

```
void UDebugSkelMeshComponent::SetShowAssetUserDataVisualizations(const bool bShow)
```

Выполняет присваивание bShowAssetUserDataVisualizations из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 524–524

```
524 Записывает в bShowAssetUserDataVisualizations значение bShow
```

<a id="sym-1112723"></a>

## UDebugSkelMeshComponent::IsAssetUserDataVisualizationsEnabled

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 525 · function

```
bool UDebugSkelMeshComponent::IsAssetUserDataVisualizationsEnabled() const
```

AST · строки 525–525

```
525 Возвращает bShowAssetUserDataVisualizations
```

<a id="sym-1112724"></a>

## UDebugSkelMeshComponent::IsTrackingAttachedLOD

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 528 · prototype

```
bool UDebugSkelMeshComponent::IsTrackingAttachedLOD() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116263)

Комментарий исходника

```
Whether the current LOD of the debug mesh is being synced with the attached (preview) mesh instance.
```

<a id="sym-1112725"></a>

## UDebugSkelMeshComponent::SetWireframeMeshOverlayColor

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 531 · function

```
void UDebugSkelMeshComponent::SetWireframeMeshOverlayColor(FLinearColor Color)
```

Выполняет присваивание WireframeMeshOverlayColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–531

```
531 Записывает в WireframeMeshOverlayColor значение Color
```

<a id="sym-1112726"></a>

## UDebugSkelMeshComponent::GetWireframeMeshOverlayColor

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 534 · function

```
FLinearColor UDebugSkelMeshComponent::GetWireframeMeshOverlayColor() const
```

AST · строки 534–534

```
534 Возвращает WireframeMeshOverlayColor
```

<a id="sym-1112727"></a>

## UDebugSkelMeshComponent::FAnimNotifyErrors::FAnimNotifyErrors

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 541 · function

```
UDebugSkelMeshComponent::FAnimNotifyErrors::FAnimNotifyErrors(UObject * InSourceNotify)
```

AST · строки 541–543

```
542 Инициализирует — : SourceNotify(InSourceNotify)
543 Пустое тело функции.
```

<a id="sym-1112728"></a>

## UDebugSkelMeshComponent::ReportAnimNotifyError

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 548 · prototype

```
void UDebugSkelMeshComponent::ReportAnimNotifyError(const FText & Error,UObject * InSourceNotify)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116286)

<a id="sym-1112729"></a>

## UDebugSkelMeshComponent::ClearAnimNotifyErrors

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 549 · prototype

```
void UDebugSkelMeshComponent::ClearAnimNotifyErrors(UObject * InSourceNotify)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116287)

<a id="sym-1112730"></a>

## UDebugSkelMeshComponent::RegisterExtendedViewportTextDelegate

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 555 · prototype

```
FDelegateHandle UDebugSkelMeshComponent::RegisterExtendedViewportTextDelegate(const FGetExtendedViewportText & InDelegate)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116288)

Комментарий исходника

```
Extended viewport text delegate handling. Registering a delegate allows external
objects to place custom text in the anim tools viewports.
```

<a id="sym-1112731"></a>

## UDebugSkelMeshComponent::UnregisterExtendedViewportTextDelegate

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 556 · prototype

```
void UDebugSkelMeshComponent::UnregisterExtendedViewportTextDelegate(const FDelegateHandle & InDelegateHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116289)

<a id="sym-1112732"></a>

## UDebugSkelMeshComponent::GetExtendedViewportTextDelegates

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 557 · function

```
const TArray<FGetExtendedViewportText> & UDebugSkelMeshComponent::GetExtendedViewportTextDelegates() const
```

Границы Ctags · строки 557–557

```
557 Возвращает ExtendedViewportTextDelegates
```

<a id="sym-1112733"></a>

## UDebugSkelMeshComponent::RegisterOnDebugForceLODChangedDelegate

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 559 · prototype

```
FDelegateHandle UDebugSkelMeshComponent::RegisterOnDebugForceLODChangedDelegate(const FOnDebugForceLODChanged & InDelegate)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116291)

<a id="sym-1112734"></a>

## UDebugSkelMeshComponent::UnregisterOnDebugForceLODChangedDelegate

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 560 · prototype

```
void UDebugSkelMeshComponent::UnregisterOnDebugForceLODChangedDelegate()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116292)

<a id="sym-1112735"></a>

## UDebugSkelMeshComponent::DisableAllBodiesSimulatePhysics

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 573 · function

```
void UDebugSkelMeshComponent::DisableAllBodiesSimulatePhysics()
```

AST · строки 573–582

```
575 Цикл — for (int32 BodyIdx = 0; BodyIdx < Bodies.Num(); ++BodyIdx)
577   Если (FBodyInstance* BodyInst = Bodies[BodyIdx])
579     Вызывает BodyInst->SetInstanceSimulatePhysics(false)
```

<a id="sym-1112736"></a>

## UDebugSkelMeshComponent::ToggleClothSectionsVisibility

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 589 · prototype

```
void UDebugSkelMeshComponent::ToggleClothSectionsVisibility(bool bShowOnlyClothSections)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116293)

Комментарий исходника

```
toggle visibility between cloth sections and non-cloth sections for all LODs
if bShowOnlyClothSections is true, shows only cloth sections. On the other hand, 
if bShowOnlyClothSections is false, hides only cloth sections.
```

<a id="sym-1112737"></a>

## UDebugSkelMeshComponent::RestoreClothSectionsVisibility

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 591 · prototype

```
void UDebugSkelMeshComponent::RestoreClothSectionsVisibility()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116294)

Комментарий исходника

```
Restore all section visibilities to original states for all LODs
```

<a id="sym-1112738"></a>

## UDebugSkelMeshComponent::GetMutableClothingSimulation

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 599 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IClothingSimulation * UDebugSkelMeshComponent::GetMutableClothingSimulation()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116303)

<a id="sym-1112739"></a>

## UDebugSkelMeshComponent::CheckClothTeleport

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 603 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDebugSkelMeshComponent::CheckClothTeleport()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116297)

Комментарий исходника

```
to avoid clothing reset while modifying properties in Persona
```

<a id="sym-1112740"></a>

## UDebugSkelMeshComponent::SetMeshSectionVisibilityForCloth

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 615 · prototype

```
void UDebugSkelMeshComponent::SetMeshSectionVisibilityForCloth(FGuid InClothGuid,bool bVisibility)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116295)

Комментарий исходника

```
Find a section using a clothing asset with the given GUID and set its visiblity
```

<a id="sym-1112741"></a>

## UDebugSkelMeshComponent::ResetMeshSectionVisibility

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 619 · prototype

```
void UDebugSkelMeshComponent::ResetMeshSectionVisibility()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116296)

Комментарий исходника

```
fixes up the disabled flags so clothing is enabled and originals are disabled as
ToggleMeshSectionForCloth will make these get out of sync
```

<a id="sym-1112742"></a>

## UDebugSkelMeshComponent::GenSpaceBases

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 626 · prototype

```
void UDebugSkelMeshComponent::GenSpaceBases(TArray<FTransform> & OutSpaceBases)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116284)

Комментарий исходника

```
Helper function to generate space bases for current frame
```

<a id="sym-1112743"></a>

## UDebugSkelMeshComponent::EnableOverlayMaterial

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 629 · prototype

```
void UDebugSkelMeshComponent::EnableOverlayMaterial(bool bEnable)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116279)

Комментарий исходника

```
Helper function to enable overlay material
```

<a id="sym-1112744"></a>

## UDebugSkelMeshComponent::RebuildCachedClothBounds

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 632 · prototype

```
void UDebugSkelMeshComponent::RebuildCachedClothBounds()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116304)

Комментарий исходника

```
Rebuilds the cloth bounds for the asset.
```

<a id="sym-1112745"></a>

## UDebugSkelMeshComponent::SetProcessRootMotionModeInternal

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 634 · prototype

```
void UDebugSkelMeshComponent::SetProcessRootMotionModeInternal(EProcessRootMotionMode Mode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116261)

<a id="sym-1112746"></a>

## UDebugSkelMeshComponent::ResetRootTransform

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 636 · prototype

```
void UDebugSkelMeshComponent::ResetRootTransform()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116262)

<a id="sym-1112747"></a>

## UDebugSkelMeshComponent::ShouldRunClothTick

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 640 · prototype

```
bool UDebugSkelMeshComponent::ShouldRunClothTick() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116280)

Комментарий исходника

```
Overridden to support single clothing ticks
```

<a id="sym-1112748"></a>

## UDebugSkelMeshComponent::SendRenderDynamicData_Concurrent

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 642 · prototype

```
void UDebugSkelMeshComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116281)

<a id="sym-1112749"></a>

## UDebugSkelMeshComponent::SetTurnTableMode

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 647 · prototype

```
void UDebugSkelMeshComponent::SetTurnTableMode(EPersonaTurnTableMode::Type NewMode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116298)

Комментарий исходника

```
Set TurnTableMode and reset the turntable rotation if needed.
```

<a id="sym-1112750"></a>

## UDebugSkelMeshComponent::TickComponent

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 654 · prototype

```
void UDebugSkelMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116299)

<a id="sym-1112751"></a>

## UDebugSkelMeshComponent::RefreshSelectedClothingSkinnedPositions

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 656 · prototype

```
void UDebugSkelMeshComponent::RefreshSelectedClothingSkinnedPositions()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116300)

<a id="sym-1112752"></a>

## UDebugSkelMeshComponent::CanOverrideCollisionProfile

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 658 · function

```
bool UDebugSkelMeshComponent::CanOverrideCollisionProfile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 658–658

```
658 Возвращает true
```

<a id="sym-1112753"></a>

## UDebugSkelMeshComponent::GetUsedMaterials

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 660 · prototype

```
void UDebugSkelMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116302)

<a id="sym-1112754"></a>

## UDebugSkelMeshComponent::SetCustomDefaultPose

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 665 · function

```
void UDebugSkelMeshComponent::SetCustomDefaultPose()
```

Границы Ctags · строки 665–665

```
665 Пустое тело функции.
```

<a id="sym-1112755"></a>

## UDebugSkelMeshComponent::GetReferenceSkeleton

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 670 · function

```
const FReferenceSkeleton & UDebugSkelMeshComponent::GetReferenceSkeleton() const
```

Границы Ctags · строки 670–679

```
672 Если (GetSkeletalMeshAsset())
674   Возвращает GetSkeletalMeshAsset()->GetRefSkeleton()
677 Объявляет — static FReferenceSkeleton EmptySkeleton;
678 Возвращает EmptySkeleton
```

<a id="sym-1112756"></a>

## UDebugSkelMeshComponent::GetDrawBoneIndices

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 684 · function

```
const TArray<FBoneIndexType> & UDebugSkelMeshComponent::GetDrawBoneIndices() const
```

Границы Ctags · строки 684–687

```
686 Возвращает RequiredBones
```

<a id="sym-1112757"></a>

## UDebugSkelMeshComponent::GetNumDrawTransform

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 689 · function

```
int32 UDebugSkelMeshComponent::GetNumDrawTransform() const
```

Возвращает результат GetNumComponentSpaceTransforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает GetNumComponentSpaceTransforms()
```

<a id="sym-1112758"></a>

## UDebugSkelMeshComponent::GetDrawTransform

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 696 · function

```
FTransform UDebugSkelMeshComponent::GetDrawTransform(int32 BoneIndex) const
```

AST · строки 696–705

```
698 Объявляет — const TArray<FTransform>& SpaceTransforms = GetComponentSpaceTransforms();
699 Если (SpaceTransforms.IsValidIndex(BoneIndex))
701   Возвращает SpaceTransforms[BoneIndex]
704 Возвращает FTransform::Identity
```

<a id="sym-1112759"></a>

## UDebugSkelMeshComponent::IsDisplayingNaniteFallback

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 708 · function

```
bool UDebugSkelMeshComponent::IsDisplayingNaniteFallback() const
```

AST · строки 708–711

```
710 Возвращает bDisplayNaniteFallback
```

<a id="sym-1112760"></a>

## UDebugSkelMeshComponent::SetDisplayNaniteFallback

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 714 · function

```
void UDebugSkelMeshComponent::SetDisplayNaniteFallback(bool bValue)
```

AST · строки 714–721

```
716 Если (bValue != bDisplayNaniteFallback)
718   Записывает в bDisplayNaniteFallback значение bValue
719   Вызывает MarkRenderStateDirty()
```

<a id="sym-1112761"></a>

## FScopedSuspendAlternateSkinWeightPreview::FScopedSuspendAlternateSkinWeightPreview

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 741 · prototype

```
FScopedSuspendAlternateSkinWeightPreview::FScopedSuspendAlternateSkinWeightPreview(class USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116315)

Комментарий исходника

```
This constructor suspend the alternate skinning preview for all editor component that use the specified skeletalmesh
Parameters:
@param InSkeletalMesh - SkeletalMesh use to know which preview component we have to suspend the alternate skinning preview.
```

<a id="sym-1112762"></a>

## FScopedSuspendAlternateSkinWeightPreview::~FScopedSuspendAlternateSkinWeightPreview

Source/Editor/UnrealEd/Classes/Animation/DebugSkelMeshComponent.h, строка 746 · prototype

```
FScopedSuspendAlternateSkinWeightPreview::~FScopedSuspendAlternateSkinWeightPreview()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116316)

Комментарий исходника

```
This destructor put back the preview alternate skinning
```

<a id="sym-1112763"></a>

## UEditorAnimBaseObj::InitFromAnim

Source/Editor/UnrealEd/Classes/Animation/EditorAnimBaseObj.h, строка 28 · prototype

```
void UEditorAnimBaseObj::InitFromAnim(UAnimSequenceBase * AnimObjectIn,FOnAnimObjectChange OnChange)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116318)

<a id="sym-1112764"></a>

## UEditorAnimBaseObj::ApplyChangesToMontage

Source/Editor/UnrealEd/Classes/Animation/EditorAnimBaseObj.h, строка 29 · prototype

```
bool UEditorAnimBaseObj::ApplyChangesToMontage()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116319)

<a id="sym-1112765"></a>

## UEditorAnimBaseObj::PreEditChange

Source/Editor/UnrealEd/Classes/Animation/EditorAnimBaseObj.h, строка 35 · prototype

```
void UEditorAnimBaseObj::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116320)

<a id="sym-1112766"></a>

## UEditorAnimBaseObj::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Animation/EditorAnimBaseObj.h, строка 37 · prototype

```
void UEditorAnimBaseObj::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116321)

<a id="sym-1112767"></a>

## UEditorAnimBaseObj::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Classes/Animation/EditorAnimBaseObj.h, строка 39 · function

```
bool UEditorAnimBaseObj::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1112768"></a>

## UEditorAnimCompositeSegment::InitAnimSegment

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCompositeSegment.h, строка 32 · prototype

```
void UEditorAnimCompositeSegment::InitAnimSegment(int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116323)

<a id="sym-1112769"></a>

## UEditorAnimCompositeSegment::ApplyChangesToMontage

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCompositeSegment.h, строка 33 · prototype

```
bool UEditorAnimCompositeSegment::ApplyChangesToMontage()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116325)

<a id="sym-1112770"></a>

## UEditorAnimCompositeSegment::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCompositeSegment.h, строка 35 · prototype

```
void UEditorAnimCompositeSegment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116324)

<a id="sym-1112771"></a>

## UEditorAnimCompositeSegment::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCompositeSegment.h, строка 36 · prototype

```
bool UEditorAnimCompositeSegment::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116326)

<a id="sym-1112772"></a>

## UEditorAnimCurveBoneLinks::Initialize

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCurveBoneLinks.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEditorAnimCurveBoneLinks::Initialize(const TWeakPtr<class IEditableSkeleton> InEditableSkeleton,const FSmartName & InCurveName,FOnAnimCurveBonesChange OnChangeIn)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116328)

<a id="sym-1112773"></a>

## UEditorAnimCurveBoneLinks::Initialize

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCurveBoneLinks.h, строка 32 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEditorAnimCurveBoneLinks::Initialize(UAnimCurveMetaData * InAnimCurveMetaData,const FName & InCurveName,FOnAnimCurveBonesChange OnChangeIn)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116329)

<a id="sym-1112774"></a>

## UEditorAnimCurveBoneLinks::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCurveBoneLinks.h, строка 51 · prototype

```
void UEditorAnimCurveBoneLinks::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116331)

<a id="sym-1112775"></a>

## UEditorAnimCurveBoneLinks::Refresh

Source/Editor/UnrealEd/Classes/Animation/EditorAnimCurveBoneLinks.h, строка 54 · prototype

```
void UEditorAnimCurveBoneLinks::Refresh(const FName & InCurveName,const TArray<FBoneReference> & CurrentLinks,uint8 InMaxLOD)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116330)

Комментарий исходника

```
refresh current Connected Bones data
```

<a id="sym-1112776"></a>

## UEditorAnimSegment::InitAnimSegment

Source/Editor/UnrealEd/Classes/Animation/EditorAnimSegment.h, строка 33 · prototype

```
void UEditorAnimSegment::InitAnimSegment(int32 AnimSlotIndex,int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116333)

<a id="sym-1112777"></a>

## UEditorAnimSegment::ApplyChangesToMontage

Source/Editor/UnrealEd/Classes/Animation/EditorAnimSegment.h, строка 34 · prototype

```
bool UEditorAnimSegment::ApplyChangesToMontage()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116335)

<a id="sym-1112778"></a>

## UEditorAnimSegment::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Animation/EditorAnimSegment.h, строка 36 · prototype

```
void UEditorAnimSegment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116334)

<a id="sym-1112779"></a>

## UEditorAnimSegment::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Classes/Animation/EditorAnimSegment.h, строка 37 · prototype

```
bool UEditorAnimSegment::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116336)

<a id="sym-1112780"></a>

## UEditorCompositeSection::InitSection

Source/Editor/UnrealEd/Classes/Animation/EditorCompositeSection.h, строка 29 · prototype

```
void UEditorCompositeSection::InitSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116339)

<a id="sym-1112781"></a>

## UEditorCompositeSection::ApplyChangesToMontage

Source/Editor/UnrealEd/Classes/Animation/EditorCompositeSection.h, строка 30 · prototype

```
bool UEditorCompositeSection::ApplyChangesToMontage()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116340)

<a id="sym-1112782"></a>

## UEditorNotifyObject::InitialiseNotify

Source/Editor/UnrealEd/Classes/Animation/EditorNotifyObject.h, строка 24 · prototype

```
void UEditorNotifyObject::InitialiseNotify(const FAnimNotifyEvent & InNotify)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116343)

Комментарий исходника

```
Set up the editor object
@param InNotify		The notify to modify
```

<a id="sym-1112783"></a>

## UEditorNotifyObject::ApplyChangesToMontage

Source/Editor/UnrealEd/Classes/Animation/EditorNotifyObject.h, строка 27 · prototype

```
bool UEditorNotifyObject::ApplyChangesToMontage()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116342)

Комментарий исходника

```
Copy changes made to the event object back to the montage asset
```

<a id="sym-1112784"></a>

## UEditorNotifyObject::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Classes/Animation/EditorNotifyObject.h, строка 28 · prototype

```
bool UEditorNotifyObject::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116344)

<a id="sym-1112785"></a>

## UEditorNotifyObject::TryToCacheNotifyName

Source/Editor/UnrealEd/Classes/Animation/EditorNotifyObject.h, строка 38 · prototype

```
bool UEditorNotifyObject::TryToCacheNotifyName()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116345)

Комментарий исходника

```
Query and cache the generated notify name.
@return true if the name changed from previous cached value.
```

<a id="sym-1112786"></a>

## UEditorParentPlayerListObj::InitialiseFromBlueprint

Source/Editor/UnrealEd/Classes/Animation/EditorParentPlayerListObj.h, строка 20 · prototype

```
void UEditorParentPlayerListObj::InitialiseFromBlueprint(UAnimBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116350)

Комментарий исходника

```
Build a possible list of overrides from a blueprint and pull in any existing overrides.
```

<a id="sym-1112787"></a>

## UEditorParentPlayerListObj::AddOverridableNode

Source/Editor/UnrealEd/Classes/Animation/EditorParentPlayerListObj.h, строка 23 · prototype

```
FAnimParentNodeAssetOverride & UEditorParentPlayerListObj::AddOverridableNode(UAnimGraphNode_Base * Node)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116348)

Комментарий исходника

```
Adds an overridable node to the possible override list.
```

<a id="sym-1112788"></a>

## UEditorParentPlayerListObj::GetVisualNodeFromGuid

Source/Editor/UnrealEd/Classes/Animation/EditorParentPlayerListObj.h, строка 26 · prototype

```
UAnimGraphNode_Base * UEditorParentPlayerListObj::GetVisualNodeFromGuid(FGuid InGuid) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116353)

Комментарий исходника

```
Gets a pointer to a U-node from the stored GUID for that node.
```

<a id="sym-1112789"></a>

## UEditorParentPlayerListObj::ApplyOverrideToBlueprint

Source/Editor/UnrealEd/Classes/Animation/EditorParentPlayerListObj.h, строка 29 · prototype

```
void UEditorParentPlayerListObj::ApplyOverrideToBlueprint(FAnimParentNodeAssetOverride & Override)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116351)

Комментарий исходника

```
Pushes an override into the blueprint we're editing.
```

<a id="sym-1112790"></a>

## UEditorParentPlayerListObj::GetBlueprint

Source/Editor/UnrealEd/Classes/Animation/EditorParentPlayerListObj.h, строка 32 · prototype

```
const UAnimBlueprint * UEditorParentPlayerListObj::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116354)

Комментарий исходника

```
Get the current blueprint
```

<a id="sym-1112791"></a>

## UConeBuilder::UConeBuilder

Source/Editor/UnrealEd/Classes/Builders/ConeBuilder.h, строка 24 · prototype

```
UConeBuilder::UConeBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124218)

<a id="sym-1112792"></a>

## UConeBuilder::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Builders/ConeBuilder.h, строка 58 · prototype

```
void UConeBuilder::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124221)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1112793"></a>

## UConeBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/ConeBuilder.h, строка 62 · prototype

```
bool UConeBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124222)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112794"></a>

## UConeBuilder::BuildCone

Source/Editor/UnrealEd/Classes/Builders/ConeBuilder.h, строка 66 · prototype

```
void UConeBuilder::BuildCone(int32 Direction,bool InAlignToSide,int32 InSides,float InZ,float Radius,FName Item)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124220)

Комментарий исходника

```
@todo document
```

<a id="sym-1112795"></a>

## UCubeBuilder::UCubeBuilder

Source/Editor/UnrealEd/Classes/Builders/CubeBuilder.h, строка 24 · prototype

```
UCubeBuilder::UCubeBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124223)

<a id="sym-1112796"></a>

## UCubeBuilder::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Builders/CubeBuilder.h, строка 55 · prototype

```
void UCubeBuilder::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124226)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1112797"></a>

## UCubeBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/CubeBuilder.h, строка 59 · prototype

```
bool UCubeBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124227)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112798"></a>

## UCubeBuilder::BuildCube

Source/Editor/UnrealEd/Classes/Builders/CubeBuilder.h, строка 63 · prototype

```
void UCubeBuilder::BuildCube(int32 Direction,float dx,float dy,float dz,bool _tessellated)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124225)

Комментарий исходника

```
@todo document
```

<a id="sym-1112799"></a>

## UCurvedStairBuilder::UCurvedStairBuilder

Source/Editor/UnrealEd/Classes/Builders/CurvedStairBuilder.h, строка 24 · prototype

```
UCurvedStairBuilder::UCurvedStairBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124228)

<a id="sym-1112800"></a>

## UCurvedStairBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/CurvedStairBuilder.h, строка 59 · prototype

```
bool UCurvedStairBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124231)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112801"></a>

## UCurvedStairBuilder::BuildCurvedStair

Source/Editor/UnrealEd/Classes/Builders/CurvedStairBuilder.h, строка 63 · prototype

```
void UCurvedStairBuilder::BuildCurvedStair(int32 Direction)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124230)

Комментарий исходника

```
@todo document
```

<a id="sym-1112802"></a>

## UCylinderBuilder::UCylinderBuilder

Source/Editor/UnrealEd/Classes/Builders/CylinderBuilder.h, строка 29 · prototype

```
UCylinderBuilder::UCylinderBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124232)

<a id="sym-1112803"></a>

## UCylinderBuilder::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Builders/CylinderBuilder.h, строка 59 · prototype

```
void UCylinderBuilder::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124235)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1112804"></a>

## UCylinderBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/CylinderBuilder.h, строка 63 · prototype

```
bool UCylinderBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124236)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112805"></a>

## UCylinderBuilder::BuildCylinder

Source/Editor/UnrealEd/Classes/Builders/CylinderBuilder.h, строка 67 · prototype

```
void UCylinderBuilder::BuildCylinder(int32 Direction,bool InAlignToSide,int32 InSides,float InZ,float Radius)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124234)

Комментарий исходника

```
@todo document
```

<a id="sym-1112806"></a>

## UEditorBrushBuilder::UEditorBrushBuilder

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 20 · prototype

```
UEditorBrushBuilder::UEditorBrushBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124202)

<a id="sym-1112807"></a>

## UEditorBrushBuilder::BeginBrush

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 23 · prototype

```
void UEditorBrushBuilder::BeginBrush(bool InMergeCoplanars,FName InLayer)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124203)

Комментарий исходника

```
UBrushBuilder interface
```

<a id="sym-1112808"></a>

## UEditorBrushBuilder::EndBrush

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 24 · prototype

```
bool UEditorBrushBuilder::EndBrush(UWorld * InWorld,ABrush * InBrush)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124204)

<a id="sym-1112809"></a>

## UEditorBrushBuilder::GetVertexCount

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 25 · prototype

```
int32 UEditorBrushBuilder::GetVertexCount() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124205)

<a id="sym-1112810"></a>

## UEditorBrushBuilder::GetVertex

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 26 · prototype

```
FVector UEditorBrushBuilder::GetVertex(int32 i) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124206)

<a id="sym-1112811"></a>

## UEditorBrushBuilder::GetPolyCount

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 27 · prototype

```
int32 UEditorBrushBuilder::GetPolyCount() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124207)

<a id="sym-1112812"></a>

## UEditorBrushBuilder::BadParameters

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 28 · prototype

```
bool UEditorBrushBuilder::BadParameters(const FText & msg)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124208)

<a id="sym-1112813"></a>

## UEditorBrushBuilder::Vertexv

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 29 · prototype

```
int32 UEditorBrushBuilder::Vertexv(FVector v)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124209)

<a id="sym-1112814"></a>

## UEditorBrushBuilder::Vertex3f

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 30 · prototype

```
int32 UEditorBrushBuilder::Vertex3f(float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124210)

<a id="sym-1112815"></a>

## UEditorBrushBuilder::Poly3i

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 31 · prototype

```
void UEditorBrushBuilder::Poly3i(int32 Direction,int32 i,int32 j,int32 k,FName ItemName=NAME_None,bool bIsTwoSidedNonSolid=false)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124211)

<a id="sym-1112816"></a>

## UEditorBrushBuilder::Poly4i

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 32 · prototype

```
void UEditorBrushBuilder::Poly4i(int32 Direction,int32 i,int32 j,int32 k,int32 l,FName ItemName=NAME_None,bool bIsTwoSidedNonSolid=false)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124212)

<a id="sym-1112817"></a>

## UEditorBrushBuilder::PolyBegin

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 33 · prototype

```
void UEditorBrushBuilder::PolyBegin(int32 Direction,FName ItemName=NAME_None)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124213)

<a id="sym-1112818"></a>

## UEditorBrushBuilder::Polyi

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 34 · prototype

```
void UEditorBrushBuilder::Polyi(int32 i)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124214)

<a id="sym-1112819"></a>

## UEditorBrushBuilder::PolyEnd

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 35 · prototype

```
void UEditorBrushBuilder::PolyEnd()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124215)

<a id="sym-1112820"></a>

## UEditorBrushBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 36 · prototype

```
bool UEditorBrushBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124216)

<a id="sym-1112821"></a>

## UEditorBrushBuilder::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Builders/EditorBrushBuilder.h, строка 39 · prototype

```
void UEditorBrushBuilder::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124217)

Комментарий исходника

```
UObject interface
```

<a id="sym-1112822"></a>

## ULinearStairBuilder::ULinearStairBuilder

Source/Editor/UnrealEd/Classes/Builders/LinearStairBuilder.h, строка 24 · prototype

```
ULinearStairBuilder::ULinearStairBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124237)

<a id="sym-1112823"></a>

## ULinearStairBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/LinearStairBuilder.h, строка 51 · prototype

```
bool ULinearStairBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124239)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112824"></a>

## USheetBuilder::USheetBuilder

Source/Editor/UnrealEd/Classes/Builders/SheetBuilder.h, строка 33 · prototype

```
USheetBuilder::USheetBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124240)

<a id="sym-1112825"></a>

## USheetBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/SheetBuilder.h, строка 55 · prototype

```
bool USheetBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124242)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112826"></a>

## USpiralStairBuilder::USpiralStairBuilder

Source/Editor/UnrealEd/Classes/Builders/SpiralStairBuilder.h, строка 24 · prototype

```
USpiralStairBuilder::USpiralStairBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124243)

<a id="sym-1112827"></a>

## USpiralStairBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/SpiralStairBuilder.h, строка 67 · prototype

```
bool USpiralStairBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124246)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112828"></a>

## USpiralStairBuilder::BuildCurvedStair

Source/Editor/UnrealEd/Classes/Builders/SpiralStairBuilder.h, строка 71 · prototype

```
void USpiralStairBuilder::BuildCurvedStair(int32 Direction)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124245)

Комментарий исходника

```
@todo document
```

<a id="sym-1112829"></a>

## UTetrahedronBuilder::UTetrahedronBuilder

Source/Editor/UnrealEd/Classes/Builders/TetrahedronBuilder.h, строка 24 · prototype

```
UTetrahedronBuilder::UTetrahedronBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124247)

<a id="sym-1112830"></a>

## UTetrahedronBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/TetrahedronBuilder.h, строка 39 · prototype

```
bool UTetrahedronBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124251)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112831"></a>

## UTetrahedronBuilder::Extrapolate

Source/Editor/UnrealEd/Classes/Builders/TetrahedronBuilder.h, строка 43 · prototype

```
void UTetrahedronBuilder::Extrapolate(int32 a,int32 b,int32 c,int32 Count,float InRadius)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124249)

Комментарий исходника

```
@todo document
```

<a id="sym-1112832"></a>

## UTetrahedronBuilder::BuildTetrahedron

Source/Editor/UnrealEd/Classes/Builders/TetrahedronBuilder.h, строка 46 · prototype

```
void UTetrahedronBuilder::BuildTetrahedron(float R,int32 InSphereExtrapolation)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124250)

Комментарий исходника

```
@todo document
```

<a id="sym-1112833"></a>

## UVolumetricBuilder::UVolumetricBuilder

Source/Editor/UnrealEd/Classes/Builders/VolumetricBuilder.h, строка 24 · prototype

```
UVolumetricBuilder::UVolumetricBuilder(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124252)

<a id="sym-1112834"></a>

## UVolumetricBuilder::Build

Source/Editor/UnrealEd/Classes/Builders/VolumetricBuilder.h, строка 40 · prototype

```
bool UVolumetricBuilder::Build(UWorld * InWorld,ABrush * InBrush=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124255)

Комментарий исходника

```
~ Begin UBrushBuilder Interface
```

<a id="sym-1112835"></a>

## UVolumetricBuilder::BuildVolumetric

Source/Editor/UnrealEd/Classes/Builders/VolumetricBuilder.h, строка 44 · prototype

```
void UVolumetricBuilder::BuildVolumetric(int32 Direction,int32 InNumSheets,float InZ,float InRadius)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124254)

Комментарий исходника

```
@todo document
```

<a id="sym-1112836"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAssetRegUtil,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1112837"></a>

## UAssetRegUtilCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 27 · prototype

```
int32 UAssetRegUtilCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116962)

<a id="sym-1112838"></a>

## UAssetRegUtilCommandlet::RecursivelyGrabDependencies

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 35 · prototype

```
void UAssetRegUtilCommandlet::RecursivelyGrabDependencies(TArray<FSortableDependencyEntry> & OutSortableDependencies,const int32 & DepSet,int32 & DepOrder,int32 DepHierarchy,TSet<FName> & ProcessedFiles,const TSet<FName> & OriginalSet,const FName & FilePath,const FName & PackageFName,const TArray<FTopLevelAssetPath> & FilterByClass)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116953)

<a id="sym-1112839"></a>

## UAssetRegUtilCommandlet::ReorderOrderFile

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 38 · prototype

```
void UAssetRegUtilCommandlet::ReorderOrderFile(const FString & OrderFilePath,const FString & ReorderFileOutPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116954)

<a id="sym-1112840"></a>

## UAssetRegUtilCommandlet::GeneratePartiallyUpdatedOrderFile

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 40 · prototype

```
bool UAssetRegUtilCommandlet::GeneratePartiallyUpdatedOrderFile(const FString & OldOrderFilePath,const FString & NewOrderFilePath,const FString & OutOrderFilePath,const float PatchSizePerfBalanceFactor)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116961)

Комментарий исходника

```
Generate a new FOO which only takes partial update from new FOO files with input of an old FOO file and a new FOO file
```

<a id="sym-1112841"></a>

## UAssetRegUtilCommandlet::MergeOrderFiles

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 42 · prototype

```
bool UAssetRegUtilCommandlet::MergeOrderFiles(TMap<FString,int64> & NewOrderMap,TMap<FString,int64> & PrevOrderMap)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116955)

<a id="sym-1112842"></a>

## UAssetRegUtilCommandlet::GenerateOrderFile

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 43 · prototype

```
bool UAssetRegUtilCommandlet::GenerateOrderFile(TMap<FString,int64> & OutputOrderMap,const FString & ReorderFileOutPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116957)

<a id="sym-1112843"></a>

## UAssetRegUtilCommandlet::LoadOrderFiles

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 48 · prototype

```
bool UAssetRegUtilCommandlet::LoadOrderFiles(const FString & OrderFilePath,TSet<FName> & OrderFiles)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116960)

<a id="sym-1112844"></a>

## UAssetRegUtilCommandlet::LoadOrderFile

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 49 · prototype

```
bool UAssetRegUtilCommandlet::LoadOrderFile(const FString & OrderFilePath,TMap<FString,int64> & OrderMap)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116959)

<a id="sym-1112845"></a>

## UAssetRegistryDumpCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/AssetRegUtilCommandlet.h, строка 57 · prototype

```
int32 UAssetRegistryDumpCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116964)

<a id="sym-1112846"></a>

## UAssetSizeQueryCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/AssetSizeQueryCommandlet.h, строка 17 · prototype

```
int32 UAssetSizeQueryCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117073)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-1112847"></a>

## UAudioMixerCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/AudioMixerCommandlet.h, строка 19 · prototype

```
int32 UAudioMixerCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117107)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112848"></a>

## UAudioMixerCommandlet::PrintUsage

Source/Editor/UnrealEd/Classes/Commandlets/AudioMixerCommandlet.h, строка 22 · prototype

```
void UAudioMixerCommandlet::PrintUsage() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117106)

<a id="sym-1112849"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIteratePackagesCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category should be accessible by derived classes
```

<a id="sym-1112850"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 24 · prototype

```
DECLARE_DELEGATE_TwoParams(FBaseIteratePackagesCommandletActorCallback,AActor *,bool &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FBaseIteratePackagesCommandletActorCallback,AActor *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1112851"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FBaseIteratePackagesCommandletObjectCallback,UObject *,bool &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FBaseIteratePackagesCommandletObjectCallback,UObject *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1112852"></a>

## UBaseIteratePackagesCommandlet::InitializeParameters

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 199 · prototype

```
int32 UBaseIteratePackagesCommandlet::InitializeParameters(const TArray<FString> & Tokens,TArray<FString> & MapPathNames)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117110)

Комментарий исходника

```
Evaluates the command-line to determine which maps to check.  By default all maps are checked
Provides child classes with a chance to initialize any variables, parse the command line, etc.

@param	Tokens			the list of tokens that were passed to the commandlet
@param	MapPathNames	receives the list of path names for the maps that will be checked.

@return	0 to indicate that the commandlet should continue; otherwise, the error code that should be returned by Main()
```

<a id="sym-1112853"></a>

## UBaseIteratePackagesCommandlet::InitializePackageNames

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 201 · function

```
void UBaseIteratePackagesCommandlet::InitializePackageNames(const TArray<FString> & Tokens,TArray<FString> & MapPathNames,bool & bExplicitPackages)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1112854"></a>

## UBaseIteratePackagesCommandlet::ParseSourceControlOptions

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 203 · prototype

```
void UBaseIteratePackagesCommandlet::ParseSourceControlOptions(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117111)

<a id="sym-1112855"></a>

## UBaseIteratePackagesCommandlet::OnAddResaveOnDemandPackage

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 205 · prototype

```
void UBaseIteratePackagesCommandlet::OnAddResaveOnDemandPackage(FName SystemName,FName PackageName)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117112)

<a id="sym-1112856"></a>

## UBaseIteratePackagesCommandlet::LoadAndSaveOnePackage

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 208 · prototype

```
void UBaseIteratePackagesCommandlet::LoadAndSaveOnePackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117117)

Комментарий исходника

```
Loads and saves a single package
```

<a id="sym-1112857"></a>

## UBaseIteratePackagesCommandlet::FilterActorDesc

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 211 · function

```
bool UBaseIteratePackagesCommandlet::FilterActorDesc(const FWorldPartitionActorDesc *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 211–211

```
211 Возвращает true
```

<a id="sym-1112858"></a>

## UBaseIteratePackagesCommandlet::ShouldSkipPackage

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 214 · prototype

```
bool UBaseIteratePackagesCommandlet::ShouldSkipPackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117116)

Комментарий исходника

```
Checks to see if a package should be skipped
```

<a id="sym-1112859"></a>

## UBaseIteratePackagesCommandlet::DeleteOnePackage

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 217 · prototype

```
void UBaseIteratePackagesCommandlet::DeleteOnePackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117123)

Комментарий исходника

```
Deletes a single package
```

<a id="sym-1112860"></a>

## UBaseIteratePackagesCommandlet::PerformPreloadOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 226 · prototype

```
void UBaseIteratePackagesCommandlet::PerformPreloadOperations(FLinkerLoad * PackageLinker,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117126)

Комментарий исходника

```
Allow the commandlet to perform any operations on the export/import table of the package before all objects in the package are loaded.

@param	PackageLinker	the linker for the package about to be loaded
@param	bSavePackage	[in]	indicates whether the package is currently going to be saved
						[out]	set to true to resave the package
```

<a id="sym-1112861"></a>

## UBaseIteratePackagesCommandlet::PerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 235 · function

```
void UBaseIteratePackagesCommandlet::PerformAdditionalOperations(class UObject * Object,bool & bSavePackage)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1112862"></a>

## UBaseIteratePackagesCommandlet::PerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 244 · function

```
void UBaseIteratePackagesCommandlet::PerformAdditionalOperations(class UPackage * Package,bool & bSavePackage)
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1112863"></a>

## UBaseIteratePackagesCommandlet::PerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 253 · function

```
void UBaseIteratePackagesCommandlet::PerformAdditionalOperations(class UWorld * World,bool & bSavePackage)
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1112864"></a>

## UBaseIteratePackagesCommandlet::PerformWorldBuilderAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 255 · function

```
void UBaseIteratePackagesCommandlet::PerformWorldBuilderAdditionalOperations(class AActor * Actor,bool & bSavePackage)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1112865"></a>

## UBaseIteratePackagesCommandlet::PerformWorldBuilderAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 256 · function

```
void UBaseIteratePackagesCommandlet::PerformWorldBuilderAdditionalOperations(class UObject * Object,bool & bSavePackage)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1112866"></a>

## UBaseIteratePackagesCommandlet::WorldBuilderFailedLoadingActor

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 259 · function

```
void UBaseIteratePackagesCommandlet::WorldBuilderFailedLoadingActor(const FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1112867"></a>

## UBaseIteratePackagesCommandlet::WorldBuilderFailedLoadingActor

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 260 · function

```
void UBaseIteratePackagesCommandlet::WorldBuilderFailedLoadingActor(const FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1112868"></a>

## UBaseIteratePackagesCommandlet::PostPerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 262 · function

```
void UBaseIteratePackagesCommandlet::PostPerformAdditionalOperations(class UPackage * Package)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1112869"></a>

## UBaseIteratePackagesCommandlet::PostProcessPackages

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 270 · function

```
void UBaseIteratePackagesCommandlet::PostProcessPackages()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1112870"></a>

## UBaseIteratePackagesCommandlet::CleanClassesFromContentPackages

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 279 · prototype

```
bool UBaseIteratePackagesCommandlet::CleanClassesFromContentPackages(class UPackage * Package)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117132)

Комментарий исходника

```
Removes any UClass exports from packages which aren't script packages.

@param	Package			the package that is currently being processed

@return	true to resave the package
```

<a id="sym-1112871"></a>

## UBaseIteratePackagesCommandlet::GetChangelistDescription

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 282 · prototype

```
FText UBaseIteratePackagesCommandlet::GetChangelistDescription() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117125)

Комментарий исходника

```
Get the changelist description to use if automatically checking packages out
```

<a id="sym-1112872"></a>

## UBaseIteratePackagesCommandlet::CheckoutFile

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 284 · prototype

```
bool UBaseIteratePackagesCommandlet::CheckoutFile(const FString & Filename,bool bAddFile=false,bool bIgnoreAlreadyCheckedOut=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117127)

<a id="sym-1112873"></a>

## UBaseIteratePackagesCommandlet::RevertFile

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 285 · prototype

```
bool UBaseIteratePackagesCommandlet::RevertFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117128)

<a id="sym-1112874"></a>

## UBaseIteratePackagesCommandlet::CanCheckoutFile

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 286 · prototype

```
bool UBaseIteratePackagesCommandlet::CanCheckoutFile(const FString & Filename,FString & CheckedOutUser)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117129)

<a id="sym-1112875"></a>

## UBaseIteratePackagesCommandlet::CheckoutAndSavePackage

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 287 · prototype

```
void UBaseIteratePackagesCommandlet::CheckoutAndSavePackage(UPackage * Package,TArray<FString> & SublevelFilenames,bool bIgnoreAlreadyCheckedOut=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117130)

<a id="sym-1112876"></a>

## UBaseIteratePackagesCommandlet::CheckInFiles

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 288 · prototype

```
void UBaseIteratePackagesCommandlet::CheckInFiles(const TArray<FString> & InFilesToSubmit,const FText & InDescription) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117131)

<a id="sym-1112877"></a>

## UBaseIteratePackagesCommandlet::CreateTempFilename

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 295 · prototype

```
FString UBaseIteratePackagesCommandlet::CreateTempFilename()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117134)

Комментарий исходника

```
Creates and returns a unique filename in the temporary file directory.

@return	A unique temporary filename
```

<a id="sym-1112878"></a>

## UBaseIteratePackagesCommandlet::GetTempFilesDirectory

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 303 · prototype

```
FString UBaseIteratePackagesCommandlet::GetTempFilesDirectory()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117136)

Комментарий исходника

```
Returns the path of the directory we use to store all temporary files for
this commandlet.

@return Path to the temporary file directory
```

<a id="sym-1112879"></a>

## UBaseIteratePackagesCommandlet::CleanTempFiles

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 308 · prototype

```
void UBaseIteratePackagesCommandlet::CleanTempFiles()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117135)

Комментарий исходника

```
Delete the remaining files in the temporary files directory for the commandlet.
```

<a id="sym-1112880"></a>

## UBaseIteratePackagesCommandlet::VerboseMessage

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 311 · prototype

```
void UBaseIteratePackagesCommandlet::VerboseMessage(const FString & Message)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117133)

Комментарий исходника

```
Print out a message only if running in very verbose mode
```

<a id="sym-1112881"></a>

## UBaseIteratePackagesCommandlet::ParseResaveOnDemandSystems

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 314 · prototype

```
TSet<FName> UBaseIteratePackagesCommandlet::ParseResaveOnDemandSystems()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117114)

Комментарий исходника

```
Parse commandline to decide whether resaveondemand is activated for the given system.
```

<a id="sym-1112882"></a>

## UBaseIteratePackagesCommandlet::SavePackages

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 318 · prototype

```
void UBaseIteratePackagesCommandlet::SavePackages(const TArray<UPackage * > & PackagesToSave)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117113)

<a id="sym-1112883"></a>

## UBaseIteratePackagesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/BaseIteratePackagesCommandlet.h, строка 322 · prototype

```
int32 UBaseIteratePackagesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117124)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112884"></a>

## UChunkAssignerCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ChunkAssignerCommandlet.h, строка 23 · prototype

```
int32 UChunkAssignerCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117146)

<a id="sym-1112885"></a>

## UCompileShadersTestBedCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/CompileShadersTestBedCommandlet.h, строка 15 · prototype

```
int32 UCompileShadersTestBedCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117197)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112886"></a>

## UCompressAnimationsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/CompressAnimationsCommandlet.h, строка 15 · prototype

```
int32 UCompressAnimationsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118015)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112887"></a>

## UConvertLevelsToExternalActorsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 18 · prototype

```
int32 UConvertLevelsToExternalActorsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117264)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112888"></a>

## UConvertLevelsToExternalActorsCommandlet::LoadLevel

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 22 · prototype

```
ULevel * UConvertLevelsToExternalActorsCommandlet::LoadLevel(const FString & LevelToLoad) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117254)

<a id="sym-1112889"></a>

## UConvertLevelsToExternalActorsCommandlet::GetSubLevelsToConvert

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 23 · prototype

```
void UConvertLevelsToExternalActorsCommandlet::GetSubLevelsToConvert(ULevel * MainLevel,TSet<ULevel * > & SubLevels,bool bRecursive)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117255)

<a id="sym-1112890"></a>

## UConvertLevelsToExternalActorsCommandlet::CheckExternalActors

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 25 · prototype

```
bool UConvertLevelsToExternalActorsCommandlet::CheckExternalActors(const FString & Level,bool bRepair)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117256)

<a id="sym-1112891"></a>

## UConvertLevelsToExternalActorsCommandlet::UseSourceControl

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 27 · function

```
bool UConvertLevelsToExternalActorsCommandlet::UseSourceControl() const
```

Результат определяет оператор != для левого операнда SourceControlProvider и правого операнда nullptr.

AST · строки 27–27

```
27 Возвращает SourceControlProvider != nullptr
```

<a id="sym-1112892"></a>

## UConvertLevelsToExternalActorsCommandlet::GetSourceControlProvider

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 28 · function

```
ISourceControlProvider & UConvertLevelsToExternalActorsCommandlet::GetSourceControlProvider()
```

Границы Ctags · строки 28–28

```
28 Вызывает check(UseSourceControl())
28 Возвращает *SourceControlProvider
```

<a id="sym-1112893"></a>

## UConvertLevelsToExternalActorsCommandlet::AddPackageToSourceControl

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 29 · prototype

```
bool UConvertLevelsToExternalActorsCommandlet::AddPackageToSourceControl(UPackage * Package)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117260)

<a id="sym-1112894"></a>

## UConvertLevelsToExternalActorsCommandlet::CheckoutPackage

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 30 · prototype

```
bool UConvertLevelsToExternalActorsCommandlet::CheckoutPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117262)

<a id="sym-1112895"></a>

## UConvertLevelsToExternalActorsCommandlet::SavePackage

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 31 · prototype

```
bool UConvertLevelsToExternalActorsCommandlet::SavePackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117261)

<a id="sym-1112896"></a>

## UConvertLevelsToExternalActorsCommandlet::DeleteFile

Source/Editor/UnrealEd/Classes/Commandlets/ConvertLevelsToExternalActorsCommandlet.h, строка 32 · prototype

```
bool UConvertLevelsToExternalActorsCommandlet::DeleteFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117263)

<a id="sym-1112897"></a>

## UCookCommandlet::CookOnTheFly

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 80 · prototype

```
bool UCookCommandlet::CookOnTheFly(FGuid InstanceId,int32 Port,int32 Timeout=180,bool bForceClose=false,const TArray<ITargetPlatform * > & TargetPlatforms=TArray<ITargetPlatform * > ())
```

[Разбор связанной реализации](symbols-1118.md#sym-1117269)

Комментарий исходника

```
Cook on the fly routing for the commandlet

@param  BindAnyPort					Whether to bind on any port or the default port.
@param  Timeout						Length of time to wait for connections before attempting to close
@param  bForceClose					Whether or not the server should always shutdown after a timeout or after a user disconnects
@param  TargetPlatforms				The list of platforms that should be initialized at startup.  Other platforms will be initialized when first requested

@return true on success, false otherwise.
```

<a id="sym-1112898"></a>

## UCookCommandlet::CookByTheBook

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 83 · prototype

```
bool UCookCommandlet::CookByTheBook(const TArray<ITargetPlatform * > & Platforms)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117271)

Комментарий исходника

```
Cooks for specified targets
```

<a id="sym-1112899"></a>

## UCookCommandlet::CookAsCookWorker

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 85 · prototype

```
bool UCookCommandlet::CookAsCookWorker()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117280)

<a id="sym-1112900"></a>

## UCookCommandlet::ConditionalCollectGarbage

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 88 · prototype

```
void UCookCommandlet::ConditionalCollectGarbage(uint32 TickResults,UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117281)

Комментарий исходника

```
Collect garbage if the cooker's TickResults requested it
```

<a id="sym-1112901"></a>

## UCookCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 94 · prototype

```
int32 UCookCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117270)

<a id="sym-1112902"></a>

## UCookCommandlet::RunCookByTheBookList

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 99 · prototype

```
void UCookCommandlet::RunCookByTheBookList(UCookOnTheFlyServer * CookOnTheFlyServer,void * StartupOptionsAsVoid,ECookByTheBookOptions CookOptions)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117274)

<a id="sym-1112903"></a>

## UCookCommandlet::RunCookByTheBookCook

Source/Editor/UnrealEd/Classes/Commandlets/CookCommandlet.h, строка 101 · prototype

```
void UCookCommandlet::RunCookByTheBookCook(UCookOnTheFlyServer * CookOnTheFlyServer,void * StartupOptionsAsVoid,ECookByTheBookOptions CookOptions)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117275)

<a id="sym-1112904"></a>

## UCookGlobalShadersCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/CookGlobalShadersCommandlet.h, строка 20 · prototype

```
int32 UCookGlobalShadersCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117287)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112905"></a>

## UCookGlobalShadersCommandlet::CookGlobalShaders

Source/Editor/UnrealEd/Classes/Commandlets/CookGlobalShadersCommandlet.h, строка 36 · prototype

```
void UCookGlobalShadersCommandlet::CookGlobalShaders() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117284)

Комментарий исходника

```
Cook, deploy and reload global shaders
```

<a id="sym-1112906"></a>

## UCookGlobalShadersCommandlet::HandleDirectoryChanged

Source/Editor/UnrealEd/Classes/Commandlets/CookGlobalShadersCommandlet.h, строка 39 · prototype

```
void UCookGlobalShadersCommandlet::HandleDirectoryChanged(const TArray<FFileChangeData> & InFileChangeDatas)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117285)

Комментарий исходника

```
Callback when a shader source directory changes.
```

<a id="sym-1112907"></a>

## UCookGlobalShadersCommandlet::CookGlobalShadersOnDirectoriesChanges

Source/Editor/UnrealEd/Classes/Commandlets/CookGlobalShadersCommandlet.h, строка 42 · prototype

```
void UCookGlobalShadersCommandlet::CookGlobalShadersOnDirectoriesChanges()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117286)

Комментарий исходника

```
Issues CookGlobalShaders() automatically when a change is detected to shader source directories.
```

<a id="sym-1112908"></a>

## UCookGlobalShadersDeviceHelperBase::CopyFilesToDevice

Source/Editor/UnrealEd/Classes/Commandlets/CookGlobalShadersCommandlet.h, строка 51 · function

```
bool UCookGlobalShadersDeviceHelperBase::CopyFilesToDevice(class ITargetDevice * Device,const TArray<TPair<FString,FString>> & FilesToCopy) const
```

AST · строки 51–51

```
51 Вызывает check(false)
51 Возвращает false
```

<a id="sym-1112909"></a>

## UCookGlobalShadersDeviceHelperStaged::CopyFilesToDevice

Source/Editor/UnrealEd/Classes/Commandlets/CookGlobalShadersCommandlet.h, строка 59 · prototype

```
bool UCookGlobalShadersDeviceHelperStaged::CopyFilesToDevice(class ITargetDevice * Device,const TArray<TPair<FString,FString>> & FilesToCopy) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117283)

<a id="sym-1112910"></a>

## UCookShadersCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/CookShadersCommandlet.h, строка 16 · prototype

```
int32 UCookShadersCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117293)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112911"></a>

## UCopyNaniteFallbackSettingsToRayTracingProxyCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/CopyNaniteFallbackSettingsToRayTracingProxyCommandlet.h, строка 16 · prototype

```
int32 UCopyNaniteFallbackSettingsToRayTracingProxyCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117298)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112912"></a>

## UDDCCleanupCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DDCCleanupCommandlet.h, строка 15 · prototype

```
int32 UDDCCleanupCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117299)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112913"></a>

## UDebugShaderCompileJobCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DebugShaderCompileJobCommandlet.h, строка 15 · prototype

```
int32 UDebugShaderCompileJobCommandlet::Main(const FString & Params)
```

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112914"></a>

## UDerivedDataCacheCommandlet::UDerivedDataCacheCommandlet

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 29 · prototype

```
UDerivedDataCacheCommandlet::UDerivedDataCacheCommandlet(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117314)

<a id="sym-1112915"></a>

## UDerivedDataCacheCommandlet::~UDerivedDataCacheCommandlet

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 30 · prototype

```
UDerivedDataCacheCommandlet::~UDerivedDataCacheCommandlet()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117315)

<a id="sym-1112916"></a>

## UDerivedDataCacheCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 33 · prototype

```
int32 UDerivedDataCacheCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117326)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112917"></a>

## UDerivedDataCacheCommandlet::MaybeMarkPackageAsAlreadyLoaded

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 71 · prototype

```
void UDerivedDataCacheCommandlet::MaybeMarkPackageAsAlreadyLoaded(UPackage * Package)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117317)

<a id="sym-1112918"></a>

## UDerivedDataCacheCommandlet::CacheLoadedPackages

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 73 · prototype

```
void UDerivedDataCacheCommandlet::CacheLoadedPackages(UPackage * CurrentPackage,uint8 PackageFilter,TSet<FName> & OutNewProcessedPackages)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117321)

<a id="sym-1112919"></a>

## UDerivedDataCacheCommandlet::CacheWorldPackages

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 74 · prototype

```
void UDerivedDataCacheCommandlet::CacheWorldPackages(UWorld * World,uint8 PackageFilter,TSet<FName> & OutNewProcessedPackages)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117324)

<a id="sym-1112920"></a>

## UDerivedDataCacheCommandlet::ProcessCachingObjects

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 75 · prototype

```
bool UDerivedDataCacheCommandlet::ProcessCachingObjects()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117322)

<a id="sym-1112921"></a>

## UDerivedDataCacheCommandlet::FinishCachingObjects

Source/Editor/UnrealEd/Classes/Commandlets/DerivedDataCacheCommandlet.h, строка 76 · prototype

```
void UDerivedDataCacheCommandlet::FinishCachingObjects()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117323)

<a id="sym-1112922"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDiffAssets,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1112923"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::FChangeInfo

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 51 · function

```
UDiffAssetRegistriesCommandlet::FChangeInfo::FChangeInfo()
```

AST · строки 51–57

```
53 Записывает в Adds значение AddedBytes = 0
54 Записывает в Changes значение ChangedBytes = 0
55 Записывает в Deletes значение DeletedBytes = 0
56 Записывает в Unchanged значение UnchangedBytes = 0
```

<a id="sym-1112924"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::GetChangePercentage

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 59 · function

```
float UDiffAssetRegistriesCommandlet::FChangeInfo::GetChangePercentage() const
```

AST · строки 59–62

```
61 Возвращает GetTotalChangeSize() / (float)GetTotalSize()
```

<a id="sym-1112925"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::GetTotalChangeCount

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 64 · function

```
int64 UDiffAssetRegistriesCommandlet::FChangeInfo::GetTotalChangeCount() const
```

AST · строки 64–67

```
66 Возвращает Adds + Changes
```

<a id="sym-1112926"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::GetTotalChangeSize

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 69 · function

```
int64 UDiffAssetRegistriesCommandlet::FChangeInfo::GetTotalChangeSize() const
```

AST · строки 69–72

```
71 Возвращает AddedBytes + ChangedBytes
```

<a id="sym-1112927"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::GetTotalSize

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 74 · function

```
int64 UDiffAssetRegistriesCommandlet::FChangeInfo::GetTotalSize() const
```

AST · строки 74–77

```
76 Возвращает GetTotalChangeSize() + UnchangedBytes
```

<a id="sym-1112928"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::GetChangeFlags

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 79 · function

```
int32 UDiffAssetRegistriesCommandlet::FChangeInfo::GetChangeFlags() const
```

AST · строки 79–99

```
81 Объявляет — int32 Flags = int32(EChangeFlags::ChangeFlagsNone);
83 Если (Adds > 0)
85   Обновляет Flags операцией |= с int32(EChangeFlags::ChangeFlagsAdd)
88 Если (Changes > 0)
90   Обновляет Flags операцией |= с int32(EChangeFlags::ChangeFlagsEdit)
93 Если (Deletes > 0)
95   Обновляет Flags операцией |= с int32(EChangeFlags::ChangeFlagsDelete)
98 Возвращает Flags
```

<a id="sym-1112929"></a>

## UDiffAssetRegistriesCommandlet::FChangeInfo::operator +=

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 101 · function

```
const FChangeInfo & UDiffAssetRegistriesCommandlet::FChangeInfo::operator +=(const FChangeInfo & Rhs)
```

Границы Ctags · строки 101–113

```
103 Обновляет Adds операцией += с Rhs.Adds
104 Обновляет AddedBytes операцией += с Rhs.AddedBytes
105 Обновляет Changes операцией += с Rhs.Changes
106 Обновляет ChangedBytes операцией += с Rhs.ChangedBytes
107 Обновляет Deletes операцией += с Rhs.Deletes
108 Обновляет DeletedBytes операцией += с Rhs.DeletedBytes
109 Обновляет Unchanged операцией += с Rhs.Unchanged
110 Обновляет UnchangedBytes операцией += с Rhs.UnchangedBytes
112 Возвращает *this
```

<a id="sym-1112930"></a>

## UDiffAssetRegistriesCommandlet::FDeterminismInfo::AddDirect

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 126 · function

```
void UDiffAssetRegistriesCommandlet::FDeterminismInfo::AddDirect(const FChangeInfo & Rhs)
```

AST · строки 126–130

```
128 Обновляет DirectSize операцией += с Rhs.GetTotalChangeSize()
129 Обновляет DirectCount операцией += с Rhs.GetTotalChangeCount()
```

<a id="sym-1112931"></a>

## UDiffAssetRegistriesCommandlet::FDeterminismInfo::AddIndirect

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 132 · function

```
void UDiffAssetRegistriesCommandlet::FDeterminismInfo::AddIndirect(const FChangeInfo & Rhs)
```

AST · строки 132–136

```
134 Обновляет IndirectSize операцией += с Rhs.GetTotalChangeSize()
135 Обновляет IndirectCount операцией += с Rhs.GetTotalChangeCount()
```

<a id="sym-1112932"></a>

## UDiffAssetRegistriesCommandlet::UDiffAssetRegistriesCommandlet

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 149 · function

```
UDiffAssetRegistriesCommandlet::UDiffAssetRegistriesCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 149–153

```
150 Инициализирует — : Super(ObjectInitializer)
152 Записывает в LogToConsole значение true
```

<a id="sym-1112933"></a>

## UDiffAssetRegistriesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 156 · prototype

```
int32 UDiffAssetRegistriesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117337)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-1112934"></a>

## UDiffAssetRegistriesCommandlet::DiffAssetRegistries

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 160 · prototype

```
void UDiffAssetRegistriesCommandlet::DiffAssetRegistries(const FString & OldPath,const FString & NewPath,bool bUseSourceGuid,bool bEnginePackagesOnly)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117360)

Комментарий исходника

```
do the export without creating a commandlet
```

<a id="sym-1112935"></a>

## UDiffAssetRegistriesCommandlet::ConsistencyCheck

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 161 · prototype

```
void UDiffAssetRegistriesCommandlet::ConsistencyCheck(const FString & OldPath,const FString & NewPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117340)

<a id="sym-1112936"></a>

## UDiffAssetRegistriesCommandlet::RecordAdd

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 164 · prototype

```
void UDiffAssetRegistriesCommandlet::RecordAdd(FName InAssetPath,const FAssetPackageData & InNewData)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117345)

<a id="sym-1112937"></a>

## UDiffAssetRegistriesCommandlet::RecordEdit

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 165 · prototype

```
void UDiffAssetRegistriesCommandlet::RecordEdit(FName InAssetPath,const FAssetPackageData & InNewData,const FAssetPackageData & InOldData)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117346)

<a id="sym-1112938"></a>

## UDiffAssetRegistriesCommandlet::RecordDelete

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 166 · prototype

```
void UDiffAssetRegistriesCommandlet::RecordDelete(FName InAssetPath,const FAssetPackageData & InOldData)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117347)

<a id="sym-1112939"></a>

## UDiffAssetRegistriesCommandlet::RecordNoChange

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 167 · prototype

```
void UDiffAssetRegistriesCommandlet::RecordNoChange(FName InAssetPath,const FAssetPackageData & InData)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117348)

<a id="sym-1112940"></a>

## UDiffAssetRegistriesCommandlet::GetClassName

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 169 · prototype

```
FName UDiffAssetRegistriesCommandlet::GetClassName(FAssetRegistryState & InRegistryState,FName InAssetPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117343)

<a id="sym-1112941"></a>

## UDiffAssetRegistriesCommandlet::GetAssetChunks

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 171 · prototype

```
TArray<int32> UDiffAssetRegistriesCommandlet::GetAssetChunks(FAssetRegistryState & InRegistryState,FName InAssetPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117344)

<a id="sym-1112942"></a>

## UDiffAssetRegistriesCommandlet::IsInRelevantChunk

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 173 · prototype

```
bool UDiffAssetRegistriesCommandlet::IsInRelevantChunk(FAssetRegistryState & InRegistryState,FName InAssetPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117342)

<a id="sym-1112943"></a>

## UDiffAssetRegistriesCommandlet::LogChangedFiles

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 175 · prototype

```
void UDiffAssetRegistriesCommandlet::LogChangedFiles(FArchive * CSVFile,const FString & OldPath,const FString & NewPath)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1344](symbols-1118.md#sym-1117360)

<a id="sym-1112944"></a>

## UDiffAssetRegistriesCommandlet::SummarizeDeterminism

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 177 · prototype

```
void UDiffAssetRegistriesCommandlet::SummarizeDeterminism()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117349)

<a id="sym-1112945"></a>

## UDiffAssetRegistriesCommandlet::PopulateChangelistMap

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 179 · prototype

```
void UDiffAssetRegistriesCommandlet::PopulateChangelistMap(const FString & Branch,const FString & CL,bool bEnginePackages)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117336)

<a id="sym-1112946"></a>

## UDiffAssetRegistriesCommandlet::FillChangelists

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 180 · prototype

```
void UDiffAssetRegistriesCommandlet::FillChangelists(FString Branch,FString CL,FString BasePath,FString AssetPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117339)

<a id="sym-1112947"></a>

## UDiffAssetRegistriesCommandlet::LaunchP4

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetRegistriesCommandlet.h, строка 181 · prototype

```
bool UDiffAssetRegistriesCommandlet::LaunchP4(const FString & Args,TArray<FString> & Output,int32 & OutReturnCode) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117361)

<a id="sym-1112948"></a>

## UDiffAssetsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetsCommandlet.h, строка 19 · function

```
int32 UDiffAssetsCommandlet::Main(const FString & Params)
```

AST · строки 19–22

```
21 Возвращает !ExportFilesToTextAndDiff(Params)
```

<a id="sym-1112949"></a>

## UDiffAssetsCommandlet::ExportFilesToTextAndDiff

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetsCommandlet.h, строка 32 · prototype

```
bool UDiffAssetsCommandlet::ExportFilesToTextAndDiff(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117364)

Комментарий исходника

```
The meat of the commandlet, this can be called from the editor
Format of commandline is as follow
File1.uasset File2.uasset -DiffCmd="C:/Program Files/Araxis/Araxis Merge/AraxisP4Diff.exe {1} {2}"
@param Params		Command line
@return				true if success
```

<a id="sym-1112950"></a>

## UDiffAssetsCommandlet::CopyFileToTempLocation

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetsCommandlet.h, строка 39 · prototype

```
bool UDiffAssetsCommandlet::CopyFileToTempLocation(FString & InOutFilename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117365)

Комментарий исходника

```
Copies a uasset file or map to a temp location so it can be loaded without disruption to anything 
@param InOutFilename		Both input and output. The original filename as input, output as the temp filename
@return					true if success
```

<a id="sym-1112951"></a>

## UDiffAssetsCommandlet::LoadFile

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetsCommandlet.h, строка 47 · prototype

```
bool UDiffAssetsCommandlet::LoadFile(const FString & Filename,TArray<UObject * > & LoadedObjects)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117366)

Комментарий исходника

```
Loads a uasset file or map and provides a sorted list of contained objects (but not subobjects as those will get exported anyway)
@param Filename			File to load
@param LoadedObjects		Sorted list of objects
@return					true if success
```

<a id="sym-1112952"></a>

## UDiffAssetsCommandlet::ExportFile

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetsCommandlet.h, строка 55 · prototype

```
bool UDiffAssetsCommandlet::ExportFile(const FString & Filename,const TArray<UObject * > & LoadedObjects)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117367)

Комментарий исходника

```
Loads a uasset file or map and provides a sorted list of contained objects (but not subobjects as those will get exported anyway)
@param Filename			Name to save the text export as
@param LoadedObjects		List of objects to export
@return					true if success
```

<a id="sym-1112953"></a>

## UDiffAssetsCommandlet::ExportFilesToTextAndDiff

Source/Editor/UnrealEd/Classes/Commandlets/DiffAssetsCommandlet.h, строка 64 · prototype

```
bool UDiffAssetsCommandlet::ExportFilesToTextAndDiff(const FString & Filename1,const FString & Filename2,const FString & DiffCommand)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117368)

Комментарий исходника

```
Runs an external diff utility
@param Filename1		First filename
@param Filename1		Second filename
@param DiffCommand	Diff command, with {1} {2} in it....for example: C:/Program Files/Araxis/Araxis Merge/AraxisP4Diff.exe {1} {2}
@return				true if success
```

<a id="sym-1112954"></a>

## UDiffCookCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 36 · prototype

```
int32 UDiffCookCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117371)

<a id="sym-1112955"></a>

## UDiffCookCommandlet::FPackageData::HasExtension

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 66 · prototype

```
bool UDiffCookCommandlet::FPackageData::HasExtension(EPackageExtension Extension) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117409)

<a id="sym-1112956"></a>

## UDiffCookCommandlet::FPackageData::SetHasExtension

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 67 · prototype

```
void UDiffCookCommandlet::FPackageData::SetHasExtension(EPackageExtension Extension,bool bValue)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117410)

<a id="sym-1112957"></a>

## UDiffCookCommandlet::FPackageDiffResult::FPackageDiffResult

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 106 · prototype

```
UDiffCookCommandlet::FPackageDiffResult::FPackageDiffResult(FName InPackageName=NAME_None,EPackageDiffResult InResult=EPackageDiffResult::Error,EPackageExtension InExtension=EPackageExtension::Count,int64 InOffset=1,int64 InCombinedOffset=-1)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117411)

<a id="sym-1112958"></a>

## UDiffCookCommandlet::Shutdown

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 117 · prototype

```
void UDiffCookCommandlet::Shutdown()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117372)

Комментарий исходника

```
Like a destructor, but called at the end of Main.
```

<a id="sym-1112959"></a>

## UDiffCookCommandlet::InitializePlugins

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 122 · prototype

```
void UDiffCookCommandlet::InitializePlugins()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117376)

Комментарий исходника

```
Read information about plugins from the current project running the commandlet. In some cases this information
is necessary to interpret the data in a cooked depot.
```

<a id="sym-1112960"></a>

## UDiffCookCommandlet::TryParseCommandLine

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 123 · prototype

```
bool UDiffCookCommandlet::TryParseCommandLine(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117373)

<a id="sym-1112961"></a>

## UDiffCookCommandlet::TryLoadDepots

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 125 · prototype

```
bool UDiffCookCommandlet::TryLoadDepots()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117377)

Комментарий исходника

```
Load all information about each cooked depot we will compare, including package lists.
```

<a id="sym-1112962"></a>

## UDiffCookCommandlet::TryLoadDepotSummaries

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 130 · prototype

```
bool UDiffCookCommandlet::TryLoadDepotSummaries()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117378)

Комментарий исходника

```
Load the non-package data from each cooked depot we will compare. This is relatively quick since we do not have
to scan the disk for package lists.
```

<a id="sym-1112963"></a>

## UDiffCookCommandlet::LoadDepotPackageLists

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 132 · prototype

```
void UDiffCookCommandlet::LoadDepotPackageLists()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117381)

Комментарий исходника

```
Load package lists for each cooked depot we will compare. Scans the disk, can be slow.
```

<a id="sym-1112964"></a>

## UDiffCookCommandlet::LoadDepotContentRoots

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 134 · prototype

```
void UDiffCookCommandlet::LoadDepotContentRoots(FCookedDepot & Depot)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117385)

Комментарий исходника

```
Find all of the /Engine, /Game, and /<PluginName> mount points in the depot. Scans the disk, can be slow.
```

<a id="sym-1112965"></a>

## UDiffCookCommandlet::TryConstructFilterLists

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 139 · prototype

```
bool UDiffCookCommandlet::TryConstructFilterLists()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117384)

Комментарий исходника

```
Convert commandline arguments for -package= (and any other filters). Has to be done after loading depots and
might fail, because it interprets the data using packagelist information from the depots.
```

<a id="sym-1112966"></a>

## UDiffCookCommandlet::DiffDepotAsBinary

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 146 · prototype

```
FDiffResult UDiffCookCommandlet::DiffDepotAsBinary()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117389)

Комментарий исходника

```
Compares the two depots as sets of binary files, without any interpretation of the bytes within each file. 
All the extensions for a package are grouped together, and it does apply a little reasoning about the
relationships between recognized extensions.
Returns a diffresult that lists just the differences.
```

<a id="sym-1112967"></a>

## UDiffCookCommandlet::PrintSummary

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 148 · prototype

```
void UDiffCookCommandlet::PrintSummary(FDiffResult & Diff)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117392)

Комментарий исходника

```
Print summary information about the diffed depots, without listing any per-package results.
```

<a id="sym-1112968"></a>

## UDiffCookCommandlet::PrintPackageDiffs

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 150 · prototype

```
void UDiffCookCommandlet::PrintPackageDiffs(FDiffResult & Diff)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117393)

Комментарий исходника

```
Print per-package results about the diffed depots.
```

<a id="sym-1112969"></a>

## UDiffCookCommandlet::TryConvertCookPathToLongPackageName

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 152 · prototype

```
bool UDiffCookCommandlet::TryConvertCookPathToLongPackageName(FCookedDepot & Depot,FStringView CookPath,FString & OutLongPackageName)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117396)

Комментарий исходника

```
FPackageName::TryConvertFilenameToLongPackageName, but for a cooked depot.
```

<a id="sym-1112970"></a>

## UDiffCookCommandlet::TryConvertLongPackageNameToCookPath

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 155 · prototype

```
bool UDiffCookCommandlet::TryConvertLongPackageNameToCookPath(FCookedDepot & Depot,FStringView LongPackageName,EPackageExtension Extension,FString & OutCookPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117397)

Комментарий исходника

```
FPackageName::TryConvertLongPackageNameToFilename, but for a cooked depot.
```

<a id="sym-1112971"></a>

## UDiffCookCommandlet::GetFileNameForExtension

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 162 · prototype

```
FString * UDiffCookCommandlet::GetFileNameForExtension(UDiffCookCommandlet::FPackageData & PackageData,FString & Buffer,EPackageExtension Extension)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117401)

Комментарий исходника

```
If the give PackageData was found during LoadDepotPackageLists to have the given extension, return
a pointer to a string for the cookpath to package's file for that extension. Returns &Buffer if the,
file exists, otherwise returns nullptr.
```

<a id="sym-1112972"></a>

## UDiffCookCommandlet::FindContentRootsFromDepotTree

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 165 · prototype

```
TArray<FString> UDiffCookCommandlet::FindContentRootsFromDepotTree(FCookedDepot & Depot,FString & OutEngineLocalPath,FString & OutGameLocalPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117398)

Комментарий исходника

```
Helper for LoadDepotContentRoots. Finds all of the directories with a "Content" subdirectory.
```

<a id="sym-1112973"></a>

## UDiffCookCommandlet::GetNormalizedLocalDir

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 170 · prototype

```
FString UDiffCookCommandlet::GetNormalizedLocalDir(FStringView Dir)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117402)

Комментарий исходника

```
Normalization functions, like FPathViews::NormalizeDirectoryName, but potentially specific to our
needs.
```

<a id="sym-1112974"></a>

## UDiffCookCommandlet::NormalizeLocalDir

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 171 · prototype

```
void UDiffCookCommandlet::NormalizeLocalDir(FStringBuilderBase & Dir)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117403)

Комментарий исходника

```
Normalization functions, like FPathViews::NormalizeDirectoryName, but potentially specific to our
needs.
```

<a id="sym-1112975"></a>

## UDiffCookCommandlet::GetNormalizedLocalPath

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 172 · prototype

```
FString UDiffCookCommandlet::GetNormalizedLocalPath(FStringView Path)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117404)

<a id="sym-1112976"></a>

## UDiffCookCommandlet::NormalizeLocalPath

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 173 · prototype

```
void UDiffCookCommandlet::NormalizeLocalPath(FStringBuilderBase & Path)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117405)

<a id="sym-1112977"></a>

## UDiffCookCommandlet::GetNormalizedFlexPath

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 174 · prototype

```
FString UDiffCookCommandlet::GetNormalizedFlexPath(FStringView Path)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117406)

<a id="sym-1112978"></a>

## UDiffCookCommandlet::NormalizeFlexPath

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 175 · prototype

```
void UDiffCookCommandlet::NormalizeFlexPath(FStringBuilderBase & Path)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117407)

<a id="sym-1112979"></a>

## UDiffCookCommandlet::ParseDiffVerbosity

Source/Editor/UnrealEd/Classes/Commandlets/DiffCookCommandlet.h, строка 177 · prototype

```
ELogVerbosity::Type UDiffCookCommandlet::ParseDiffVerbosity(const FString & Text)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117408)

<a id="sym-1112980"></a>

## UDiffFilesCommandlet::Initialize

Source/Editor/UnrealEd/Classes/Commandlets/DiffFilesCommandlet.h, строка 38 · prototype

```
bool UDiffFilesCommandlet::Initialize(const TCHAR * Parms)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117416)

Комментарий исходника

```
Parses the command-line and loads the packages being compared.

@param	Parms	the full command-line used to invoke this commandlet

@return	true if all parameters were parsed successfully; false if any of the specified packages couldn't be loaded
		or the parameters were otherwise invalid.
```

<a id="sym-1112981"></a>

## UDiffFilesCommandlet::LoadAndDiff

Source/Editor/UnrealEd/Classes/Commandlets/DiffFilesCommandlet.h, строка 44 · prototype

```
void UDiffFilesCommandlet::LoadAndDiff()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117418)

Комментарий исходника

```
Load the packages in the commandline while loading diff them against eachother to track down where serialization has variation in the two packages
```

<a id="sym-1112982"></a>

## UDiffFilesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DiffFilesCommandlet.h, строка 47 · prototype

```
int32 UDiffFilesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117417)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112983"></a>

## UDumpAssetRegistryCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpAssetRegistryCommandlet.h, строка 17 · prototype

```
int32 UDumpAssetRegistryCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117430)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-1112984"></a>

## UDumpAssetRegistryCommandlet::TryParseArgs

Source/Editor/UnrealEd/Classes/Commandlets/DumpAssetRegistryCommandlet.h, строка 21 · prototype

```
bool UDumpAssetRegistryCommandlet::TryParseArgs()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117431)

<a id="sym-1112985"></a>

## UDumpAssetRegistryCommandlet::TryDumpAssetRegistry

Source/Editor/UnrealEd/Classes/Commandlets/DumpAssetRegistryCommandlet.h, строка 22 · prototype

```
bool UDumpAssetRegistryCommandlet::TryDumpAssetRegistry()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117432)

<a id="sym-1112986"></a>

## UDumpBlueprintsInfoCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpBlueprintsInfoCommandlet.h, строка 17 · prototype

```
int32 UDumpBlueprintsInfoCommandlet::Main(FString const & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117435)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112987"></a>

## UDumpHiddenCategoriesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpHiddenCategoriesCommandlet.h, строка 17 · prototype

```
int32 UDumpHiddenCategoriesCommandlet::Main(FString const & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117443)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112988"></a>

## UDumpLightFunctionMaterialInfoCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpLightFunctionMaterialInfo.h, строка 16 · prototype

```
int32 UDumpLightFunctionMaterialInfoCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117446)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112989"></a>

## UDumpMaterialExpressionInfoCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpMaterialExpressionInfo.h, строка 56 · prototype

```
int32 UDumpMaterialExpressionInfoCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117457)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112990"></a>

## UDumpMaterialExpressionsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpMaterialExpressionsCommandlet.h, строка 16 · prototype

```
int32 UDumpMaterialExpressionsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117467)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112991"></a>

## UDumpMaterialInfoCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpMaterialInfo.h, строка 20 · prototype

```
int32 UDumpMaterialInfoCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117493)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112992"></a>

## UDumpMaterialShaderTypesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/DumpMaterialShaderTypes.h, строка 16 · prototype

```
int32 UDumpMaterialShaderTypesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117536)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112993"></a>

## UEditorDomainSaveCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/EditorDomainSaveCommandlet.h, строка 19 · prototype

```
int32 UEditorDomainSaveCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124961)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112994"></a>

## UExportDialogueScriptCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ExportDialogueScriptCommandlet.h, строка 62 · prototype

```
int32 UExportDialogueScriptCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117547)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1112995"></a>

## UExportDialogueScriptCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/ExportDialogueScriptCommandlet.h, строка 65 · function

```
EGatherTextCommandletPhase UExportDialogueScriptCommandlet::GetPhase() const
```

AST · строки 65–65

```
65 Возвращает EGatherTextCommandletPhase::Export
```

<a id="sym-1112996"></a>

## UExportDialogueScriptCommandlet::GenerateCSVHeader

Source/Editor/UnrealEd/Classes/Commandlets/ExportDialogueScriptCommandlet.h, строка 68 · prototype

```
FString UExportDialogueScriptCommandlet::GenerateCSVHeader()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117550)

<a id="sym-1112997"></a>

## UExportDialogueScriptCommandlet::GenerateCSVRow

Source/Editor/UnrealEd/Classes/Commandlets/ExportDialogueScriptCommandlet.h, строка 69 · prototype

```
FString UExportDialogueScriptCommandlet::GenerateCSVRow(const FDialogueScriptEntry & InDialogueScriptEntry)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117551)

<a id="sym-1112998"></a>

## UExportDialogueScriptCommandlet::PopulateDialogueScriptEntry

Source/Editor/UnrealEd/Classes/Commandlets/ExportDialogueScriptCommandlet.h, строка 71 · prototype

```
void UExportDialogueScriptCommandlet::PopulateDialogueScriptEntry(const UDialogueWave * InDialogueWave,const UDialogueWave * InLocalizedDialogueWave,const FDialogueContextMapping & InPrimaryContext,const TArray<const FDialogueContextMapping * > & InAdditionalContexts,const FString & InLocalizedDialogue,const FString & InLocalizedVoiceActorDirection,FDialogueScriptEntry & OutDialogueScriptEntry)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117552)

<a id="sym-1112999"></a>

## UExportPakDependenciesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ExportPakDependencies.h, строка 15 · prototype

```
int32 UExportPakDependenciesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117566)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113000"></a>

## UExternalActorsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ExternalActorsCommandlet.h, строка 18 · prototype

```
int32 UExternalActorsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117570)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

